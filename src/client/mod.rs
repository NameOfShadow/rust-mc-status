#![cfg_attr(docsrs, feature(doc_cfg))]
pub mod builder;
pub mod facade;

pub use builder::{BedrockPingBuilder, JavaPingBuilder, ServerPingBuilder};
pub use facade::{ping_bedrock, ping_java};

use std::time::Duration;

use crate::core::{
    address,
    cache::{DEFAULT_RESPONSE_CACHE_SIZE, ResponseCache},
    dns::DnsResolver,
};
use crate::error::McError;
use crate::models::*;
use crate::protocol::{
    PingProtocol, ResolvedTarget, bedrock::BedrockProtocol, java_modern::JavaModernProtocol,
};
use crate::proxy::ProxyConfig;
use crate::status::{BedrockServerStatus, JavaServerStatus};

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);
const DEFAULT_MAX_PARALLEL: usize = 10;
const JAVA_DEFAULT_PORT: u16 = 25565;
const BEDROCK_DEFAULT_PORT: u16 = 19132;

// ─── McClient ─────────────────────────────────────────────────────────────────

/// Async client for pinging Minecraft Java and Bedrock servers.
///
/// Constructed via [`McClient::builder()`] — there is no `new()`.
/// Cheaply `Clone`-able — all clones share the same DNS/SRV and response caches.
///
/// # Example
///
/// ```rust,no_run
/// use rust_mc_status::McClient;
/// use std::time::Duration;
///
/// # #[tokio::main] async fn main() -> Result<(), rust_mc_status::McError> {
/// let client = McClient::builder()
///     .timeout(Duration::from_secs(5))
///     .max_parallel(20)
///     .response_cache(Duration::from_secs(30), 256)
///     .build();
///
/// let status = client.java("mc.hypixel.net").await?;
/// # Ok(()) }
/// ```
#[derive(Clone)]
pub struct McClient {
    pub(crate) timeout: Duration,
    pub(crate) max_parallel: usize,
    pub(crate) dns: DnsResolver,
    pub(crate) response_cache: ResponseCache,
    #[cfg(feature = "proxy")]
    pub(crate) proxy: Option<ProxyConfig>,
}

impl McClient {
    /// Return a [`McClientBuilder`] — the only way to construct a [`McClient`].
    pub fn builder() -> McClientBuilder {
        McClientBuilder::new()
    }

    // ─── Accessors ────────────────────────────────────────────────────────────

    /// Returns the configured request timeout.
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// Returns the configured maximum number of concurrent pings in [`ping_many`](Self::ping_many).
    pub fn max_parallel(&self) -> usize {
        self.max_parallel
    }

    // ─── Tower ────────────────────────────────────────────────────────────────

    /// Wrap this client in a [`tower::Service`] to add middleware such as
    /// rate limiting, retries, timeouts, and buffering.
    ///
    /// See [`McService`](crate::service::McService) and the `tower_usage` example
    /// for detailed usage.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use rust_mc_status::{McClient, McRetryPolicy};
    /// use tower::ServiceBuilder;
    /// use std::time::Duration;
    ///
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let svc = ServiceBuilder::new()
    ///     .buffer(64)
    ///     .retry(McRetryPolicy::new(3))
    ///     .service(McClient::builder().build().into_service());
    /// # Ok(()) }
    /// ```
    #[cfg(feature = "tower")]
    #[cfg_attr(docsrs, doc(cfg(feature = "tower")))]
    pub fn into_service(self) -> crate::service::McService {
        crate::service::McService::new(self)
    }

    // ─── Cache control ────────────────────────────────────────────────────────

    /// Clear the DNS and SRV caches.
    ///
    /// The next ping to any host will re-resolve DNS from scratch.
    /// The response cache is unaffected — use [`clear_response_cache`](Self::clear_response_cache)
    /// to clear it separately.
    pub async fn clear_caches(&self) {
        self.dns.clear().await;
    }

    /// Clear the response cache only.
    ///
    /// The next ping to any cached server will perform a live network request.
    /// DNS/SRV caches are unaffected.
    pub async fn clear_response_cache(&self) {
        self.response_cache.clear().await;
    }

    /// Return a snapshot of current cache entry counts.
    ///
    /// Useful for monitoring and debugging — does not block any in-flight pings.
    pub async fn cache_stats(&self) -> CacheStats {
        CacheStats {
            dns_entries: self.dns.dns_len().await,
            srv_entries: self.dns.srv_len().await,
            response_entries: self.response_cache.len().await,
        }
    }

    // ─── Ping API ─────────────────────────────────────────────────────────────

    /// Start a Java Edition ping for `address`.
    ///
    /// Returns a [`JavaPingBuilder`] — call `.await` to execute, or chain
    /// `.timeout(Duration)` to override the timeout for this request only.
    ///
    /// # Errors
    ///
    /// The returned future may fail with:
    /// - [`McError::Config`] — if `address` is malformed (bad port, missing `]`).
    /// - [`McError::Network`] — DNS failure, connection refused, or timeout.
    /// - [`McError::Protocol`] — unexpected server response.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use rust_mc_status::{McClient, StatusExt};
    /// use std::time::Duration;
    ///
    /// # #[tokio::main] async fn main() -> Result<(), rust_mc_status::McError> {
    /// let client = McClient::builder().build();
    ///
    /// // Default timeout
    /// let s = client.java("mc.hypixel.net").await?;
    ///
    /// // Per-request timeout
    /// let s = client.java("mc.hypixel.net")
    ///     .timeout(Duration::from_secs(3))
    ///     .await?;
    /// # Ok(()) }
    /// ```
    pub fn java(&self, address: impl Into<String>) -> JavaPingBuilder {
        JavaPingBuilder::new(self.clone(), address)
    }

    /// Start a Bedrock Edition ping for `address`.
    ///
    /// Returns a [`BedrockPingBuilder`] — call `.await` to execute, or chain
    /// `.timeout(Duration)` to override the timeout for this request only.
    ///
    /// # Errors
    ///
    /// The returned future may fail with:
    /// - [`McError::Config`] — if `address` is malformed.
    /// - [`McError::Network`] — DNS failure or timeout.
    /// - [`McError::Io`] — UDP bind, send or receive failure.
    /// - [`McError::Protocol`] — pong packet too short or malformed MOTD.
    /// - `McError::Proxy` — any configured proxy returns `ProxyError::UdpUnsupported`
    ///   before DNS or UDP, including `socks5_with_udp` (feature `proxy`).
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use rust_mc_status::{McClient, StatusExt};
    ///
    /// # #[tokio::main] async fn main() -> Result<(), rust_mc_status::McError> {
    /// let client = McClient::builder().build();
    /// let s = client.bedrock("geo.hivebedrock.network:19132").await?;
    /// println!("{} — {}", s.edition(), s.display_players());
    /// # Ok(()) }
    /// ```
    pub fn bedrock(&self, address: impl Into<String>) -> BedrockPingBuilder {
        BedrockPingBuilder::new(self.clone(), address)
    }

    /// Start a ping where the edition is chosen at runtime.
    ///
    /// Useful when edition comes from user input or a config file.
    /// Returns a [`ServerPingBuilder`] — call `.await` for a raw [`ServerStatus`],
    /// or `.is_online().await` for a simple boolean reachability check.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use rust_mc_status::{McClient, ServerEdition};
    /// use std::time::Duration;
    ///
    /// # #[tokio::main] async fn main() -> Result<(), rust_mc_status::McError> {
    /// let client = McClient::builder().build();
    /// let edition: ServerEdition = "java".parse()?;
    ///
    /// let online = client
    ///     .server("mc.hypixel.net", edition)
    ///     .timeout(Duration::from_secs(5))
    ///     .is_online()
    ///     .await;
    ///
    /// println!("online: {online}");
    /// # Ok(()) }
    /// ```
    pub fn server(&self, address: impl Into<String>, edition: ServerEdition) -> ServerPingBuilder {
        ServerPingBuilder::new(self.clone(), address, edition)
    }

    // ─── Batch ────────────────────────────────────────────────────────────────

    /// Ping multiple servers concurrently with bounded parallelism.
    ///
    /// At most `max_parallel` tasks run at once. Returns one result per input
    /// in completion order, including an I/O error for any failed task.
    pub async fn ping_many(
        &self,
        servers: &[ServerInfo],
    ) -> Vec<(ServerInfo, Result<ServerStatus, McError>)> {
        self.run_batch(servers, |s| {
            self.server(&s.address, s.edition).into_future()
        })
        .await
    }

    async fn run_batch<F>(
        &self,
        servers: &[ServerInfo],
        request: impl Fn(&ServerInfo) -> F,
    ) -> Vec<(ServerInfo, Result<ServerStatus, McError>)>
    where
        F: Future<Output = Result<ServerStatus, McError>> + Send + 'static,
    {
        use std::collections::HashMap;
        use tokio::task::JoinSet;

        let mut tasks = JoinSet::new();
        let mut pending = HashMap::new();
        let mut servers_iter = servers.iter();
        let mut out = Vec::with_capacity(servers.len());
        loop {
            while tasks.len() < self.max_parallel {
                let Some(server) = servers_iter.next() else {
                    break;
                };
                let handle = tasks.spawn(request(server));
                pending.insert(handle.id(), server);
            }
            let Some(joined) = tasks.join_next_with_id().await else {
                break;
            };
            let (id, result) = match joined {
                Ok(pair) => pair,
                Err(err) => (err.id(), Err(std::io::Error::other(err).into())),
            };
            let server = pending.remove(&id).expect("registered task");
            out.push((server.clone(), result));
        }
        out
    }

    // ─── Internal ─────────────────────────────────────────────────────────────

    #[inline]
    fn proxy_ref(&self) -> Option<&ProxyConfig> {
        #[cfg(feature = "proxy")]
        return self.proxy.as_ref();
        #[cfg(not(feature = "proxy"))]
        return None;
    }

    pub(crate) async fn ping_java_inner(&self, address: &str) -> Result<JavaServerStatus, McError> {
        let s = self
            .ping_with(address, JAVA_DEFAULT_PORT, &JavaModernProtocol, true)
            .await?;
        Ok(JavaServerStatus(s))
    }

    pub(crate) async fn ping_bedrock_inner(
        &self,
        address: &str,
    ) -> Result<BedrockServerStatus, McError> {
        #[cfg(feature = "proxy")]
        if let Some(proxy) = self.proxy_ref() {
            return Err(McError::proxy_udp_unsupported(proxy.addr().to_string()));
        }
        let s = self
            .ping_with(address, BEDROCK_DEFAULT_PORT, &BedrockProtocol, false)
            .await?;
        Ok(BedrockServerStatus(s))
    }

    pub(crate) async fn ping_with<P: PingProtocol>(
        &self,
        addr: &str,
        default_port: u16,
        protocol: &P,
        try_srv: bool,
    ) -> Result<ServerStatus, McError> {
        if self.timeout.is_zero() {
            return Err(McError::timeout());
        }
        let deadline = tokio::time::Instant::now()
            .checked_add(self.timeout)
            .ok_or_else(McError::timeout)?;
        let run = || async {
            tokio::time::timeout_at(
                deadline,
                self.do_ping(addr, default_port, protocol, try_srv),
            )
            .await
            .unwrap_or_else(|_| Err(McError::timeout()))
        };
        if !self.response_cache.is_enabled() {
            return run().await;
        }
        let cache = &self.response_cache;
        let key = format!("{}:{}", protocol.name(), addr);
        tokio::time::timeout_at(deadline, async {
            loop {
                if let Some(status) = cache.get(&key).await {
                    return Ok(status);
                }
                match cache.claim(&key) {
                    Err(waiter) => {
                        // A cancelled leader closes the channel. Re-elect one
                        // caller within the original deadline.
                        if let Some(result) = waiter.receive().await {
                            return result;
                        }
                    }
                    Ok(_leader) => {
                        // A previous leader may have finished between get and claim.
                        if let Some(status) = cache.get(&key).await {
                            cache.notify(&key, status.clone());
                            return Ok(status);
                        }
                        let result = run().await;
                        match &result {
                            Ok(status) => cache.insert(key.clone(), status.clone()).await,
                            Err(err) => cache.insert_error(&key, err).await,
                        }
                        return result;
                    }
                }
            }
        })
        .await
        .map_err(|_| McError::timeout())?
    }

    async fn do_ping<P: PingProtocol>(
        &self,
        addr: &str,
        default_port: u16,
        protocol: &P,
        try_srv: bool,
    ) -> Result<ServerStatus, McError> {
        let (host, port, explicit_port) = address::parse(addr, default_port)?;

        let (actual_host, actual_port) = if try_srv && !explicit_port {
            self.dns
                .lookup_srv(host, self.timeout)
                .await
                .unwrap_or_else(|| (host.to_string(), port))
        } else {
            (host.to_string(), port)
        };

        let (resolved_addr, dns_info) = self.dns.resolve(&actual_host, actual_port).await?;

        let target = ResolvedTarget {
            addr: resolved_addr,
            hostname: host.to_string(),
            dns_info,
        };

        let result = protocol
            .ping(&target, self.timeout, self.proxy_ref())
            .await?;
        Ok(ServerStatus {
            online: true,
            ip: resolved_addr.ip().to_string(),
            port: resolved_addr.port(),
            hostname: host.to_string(),
            latency: result.latency,
            dns: Some(target.dns_info),
            data: result.data,
            cached: false,
            meta: result.meta,
        })
    }
}

// ─── McClientBuilder ──────────────────────────────────────────────────────────

/// Builder for [`McClient`].
///
/// Obtain via [`McClient::builder()`].
///
/// All fields are optional — unset fields use sensible defaults.
///
/// # Defaults
///
/// | Field              | Default  |
/// |--------------------|----------|
/// | `timeout`          | 10 s     |
/// | `max_parallel`     | 10       |
/// | `dns_cache_size`   | 1024     |
/// | `response_cache`   | disabled |
/// | `proxy`            | none     |
#[must_use = "call .build() to create the McClient"]
pub struct McClientBuilder {
    timeout: Duration,
    max_parallel: usize,
    dns_cache_size: Option<usize>,
    response_cache_ttl: Option<Duration>,
    response_cache_size: usize,
    #[cfg(feature = "proxy")]
    proxy: Option<ProxyConfig>,
}

impl Default for McClientBuilder {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_TIMEOUT,
            max_parallel: DEFAULT_MAX_PARALLEL,
            dns_cache_size: None,
            response_cache_ttl: None,
            response_cache_size: DEFAULT_RESPONSE_CACHE_SIZE,
            #[cfg(feature = "proxy")]
            proxy: None,
        }
    }
}

impl McClientBuilder {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Maximum time to wait for a single ping (default: 10 s).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Maximum number of concurrent pings in [`McClient::ping_many`] (default: 10).
    /// Zero is normalized to one for this limit.
    pub fn max_parallel(mut self, n: usize) -> Self {
        self.max_parallel = n.max(1);
        self
    }

    /// LRU capacity for the DNS/SRV cache (default: 1024).
    /// Zero is normalized to one for this limit.
    pub fn dns_cache_size(mut self, size: usize) -> Self {
        self.dns_cache_size = Some(size);
        self
    }

    /// Enable the response cache with the given TTL and LRU capacity.
    ///
    /// A cached response is returned instantly with `latency = 0` and
    /// `is_cached() = true`.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use rust_mc_status::McClient;
    /// use std::time::Duration;
    ///
    /// let client = McClient::builder()
    ///     .response_cache(Duration::from_secs(30), 100)
    ///     .build();
    /// ```
    /// Zero is normalized to one for this limit.
    pub fn response_cache(mut self, ttl: Duration, size: usize) -> Self {
        self.response_cache_ttl = Some(ttl);
        self.response_cache_size = size;
        self
    }

    /// Enable the response cache with only a TTL (capacity defaults to 256).
    pub fn response_cache_ttl(mut self, ttl: Duration) -> Self {
        self.response_cache_ttl = Some(ttl);
        self
    }

    /// Route Java pings through SOCKS5 or HTTP CONNECT.
    ///
    /// Java Edition (TCP) is fully supported.
    /// Bedrock returns `UdpUnsupported` for every configured proxy.
    #[cfg(feature = "proxy")]
    #[cfg_attr(docsrs, doc(cfg(feature = "proxy")))]
    pub fn proxy(mut self, proxy: ProxyConfig) -> Self {
        self.proxy = Some(proxy);
        self
    }

    /// Consume the builder and return a configured [`McClient`].
    pub fn build(self) -> McClient {
        let dns = match self.dns_cache_size {
            Some(size) => DnsResolver::with_cache_size(size),
            None => DnsResolver::new(),
        };
        let response_cache = match self.response_cache_ttl {
            Some(ttl) => ResponseCache::new(ttl, self.response_cache_size),
            None => ResponseCache::disabled(),
        };
        McClient {
            timeout: self.timeout,
            max_parallel: self.max_parallel,
            dns,
            response_cache,
            #[cfg(feature = "proxy")]
            proxy: self.proxy,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn failed_task_preserves_its_address_and_remaining_results() {
        let client = McClient::builder().max_parallel(1).build();
        let servers = ["first", "second"].map(|address| ServerInfo {
            address: address.into(),
            edition: ServerEdition::Java,
        });
        let results = client
            .run_batch(&servers, |s| {
                let fail = s.address == "first";
                async move {
                    assert!(!fail, "synthetic task failure");
                    Err(McError::timeout())
                }
            })
            .await;
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].0.address, "first");
        assert!(matches!(results[0].1, Err(McError::Io(_))));
        assert_eq!(results[1].0.address, "second");
        assert!(matches!(results[1].1, Err(McError::Network(_))));
    }
}
