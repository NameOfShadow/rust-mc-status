# Advanced usage

[Quick start](README.md) · [Русский](ADVANCED.ru.md)

## Reading results

Bedrock supports RakNet, including the default UDP port 19132. NetherNet-only endpoints are unsupported.

Keep the client between checks to reuse DNS and SRV lookups. If you choose the edition at runtime, call `client.server(addr, edition)`. To reuse successful replies for ten seconds, add `.response_cache(Duration::from_secs(10), 8)` before `.build()`.

A cache hit has `is_cached() == true` and zero latency. Exclude it from timing charts. For freshness, store the time of the last live reply in your application. A timeout leaves the current state unknown. Keep the last good reading and show its age. For a readiness check, use a client without response caching and set an overall deadline in the calling application.

**Serve a bot command.** Use the reported online count for the summary. A Java player sample under `status.raw().data` can be hidden or partial. Never infer joins or departures from a sample difference. Use `favicon()` only when present. Escape server text for the destination even after `motd_clean()`.

**Feed a process.** From this checkout run `cargo run --quiet --example status_json -- 127.0.0.1:25565` against your Java server. Read one JSON object on stdout. Errors go to stderr with a nonzero exit code.

## Moving a bot from 2.x

| 2.x | 3.0.0 / 3.0.1 |
|---|---|
| `McClient::new().with_timeout(d)` | `McClient::builder().timeout(d).build()` |
| `client.ping(addr, edition).await?` | `client.server(addr, edition).await?` |
| `client.cache_stats()` | `client.cache_stats().await` |

Keep your existing match on `ServerData::Java` when you need the sample. In the [bot example](cookbook/src/bin/bot.rs), a missing list leaves the count intact. Match `McError::Network(NetworkError::Timeout)` separately. The boolean `.is_online().await` discards the reason for failure. Clear DNS and SRV together with `clear_caches().await` and clear responses separately with `clear_response_cache().await`. See the [migration guide](CHANGELOG.md#migration-guide-2x--300).

## Advanced configuration

Default features are empty. Add `serde_json = "1"` for JSON. For Tower, use these dependencies alongside Tokio.

```toml
rust-mc-status = { version = "3.0.1", features = ["tower"] }
tower = { version = "0.5", features = ["full"] }
```

Version 3.0.1 adds `full` as shorthand for `proxy` and `tower`. With crates.io 3.0.0, list both features explicitly.

**Bedrock proxy warning.** Version 3.0.0 can send direct UDP traffic with `socks5_with_udp`. Avoid this configuration. In 3.0.1, every configured proxy returns `ProxyError::UdpUnsupported` for Bedrock before DNS or UDP. Java supports SOCKS5 and HTTP CONNECT.

Zero cache capacities and zero parallelism are treated as one. A zero TTL disables response caching. The request timeout includes waiting for a shared ping, DNS and network I/O.

### Client with custom settings

```rust,no_run
use rust_mc_status::{McClient, StatusExt};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder()
        .timeout(Duration::from_secs(10))
        .max_parallel(20)
        .dns_cache_size(2048)
        .build();

    // Typed Java status
    let java = client.java("127.0.0.1:25565").await?;
    println!("Version : {}", java.version());
    println!("Players : {}", java.display_players());
    println!("Latency : {:.0} ms", java.latency_ms());
    println!("MOTD    : {}", java.motd_clean());

    // Per-request timeout override — client config unchanged
    let fast = client.java("127.0.0.1:25565")
        .timeout(Duration::from_secs(3))
        .await?;
    println!("Fast check: {} ms", fast.latency_ms() as u32);

    // Typed Bedrock status
    let bedrock = client.bedrock("127.0.0.1:19132").await?;
    println!("Edition : {}", bedrock.edition());
    println!("Players : {}", bedrock.display_players());

    Ok(())
}
```

### Batch queries

```rust,no_run
use rust_mc_status::{McClient, ServerEdition, ServerInfo};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    let servers = vec![
        ServerInfo { address: "127.0.0.1:25565".into(), edition: ServerEdition::Java },
        ServerInfo { address: "127.0.0.1:19132".into(), edition: ServerEdition::Bedrock },
    ];

    for (server, result) in client.ping_many(&servers).await {
        match result {
            Ok(s) => println!("{}: online ({:.0} ms)", server.address, s.latency),
            Err(e) => println!("{}: {}", server.address, e),
        }
    }
    Ok(())
}
```

### JSON serialisation

```rust,no_run
use rust_mc_status::McClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    let status = client.java("127.0.0.1:25565").await?;
    let compact = serde_json::to_string(&status)?;         // compact
    let json = serde_json::to_string_pretty(&status)?;  // pretty-printed
    println!("{compact}\n{json}"); // favicon and raw_data are excluded automatically
    Ok(())
}
```

### Runtime edition selection

```rust,no_run
use rust_mc_status::McClient;
use rust_mc_status::ServerEdition;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    let edition: ServerEdition = "java".parse()?;

    // Full status
    let status = client.server("127.0.0.1:25565", edition).await?;

    // Convert the ping result to a boolean
    let online = client.server("127.0.0.1:25565", edition)
        .timeout(Duration::from_secs(3))
        .is_online()
        .await;
    Ok(())
}
```

### Custom address types

```rust,no_run
use rust_mc_status::McClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    struct ServerId(String);
    impl From<ServerId> for String { fn from(s: ServerId) -> Self { s.0 } }

    let status = client.java(ServerId("127.0.0.1:25565".into())).await?;
    Ok(())
}
```

## Tower

Enable `features = ["tower"]` to wrap `McClient` as a `tower::Service<PingRequestTower>`. Use Tower for rate limits, retries, buffering and custom layers. See [tower_usage](examples/tower_usage.rs) for tracing.

```rust,no_run
use tower::{Service, ServiceBuilder, ServiceExt};
use rust_mc_status::{McClient, McRetryPolicy, PingRequestTower};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), tower::BoxError> {
    let mut svc = ServiceBuilder::new()
        .buffer(64)                                      // Clone + concurrent
        .rate_limit(100, Duration::from_secs(1))         // 100 req/s
        .retry(McRetryPolicy::new(3))                    // 3 attempts on timeout/connection error
        .service(McClient::builder().build().into_service());

    svc.ready().await?;
    let resp = svc.call(PingRequestTower::java("127.0.0.1:25565")).await?;
    println!("{:.0} ms", resp.status.latency);
    Ok(())
}
```

### Custom Tower Layer

Implement `tower::Layer` for logging, metrics, or any middleware:

```rust,no_run
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use tower::{Layer, Service, ServiceBuilder};
use rust_mc_status::{McClient, McError, PingRequestTower, PingResponseTower};

#[derive(Clone)]
struct LogLayer;

impl<S> Layer<S> for LogLayer {
    type Service = LogService<S>;
    fn layer(&self, inner: S) -> LogService<S> { LogService { inner } }
}

#[derive(Clone)]
struct LogService<S> { inner: S }

impl<S> Service<PingRequestTower> for LogService<S>
where
    S: Service<PingRequestTower, Response = PingResponseTower, Error = McError> + Send,
    S::Future: Send + 'static,
{
    type Response = PingResponseTower;
    type Error    = McError;
    type Future   = Pin<Box<dyn Future<Output = Result<PingResponseTower, McError>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), McError>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: PingRequestTower) -> Self::Future {
        println!("→ {}", req.address);
        let fut = self.inner.call(req);
        Box::pin(async move {
            let resp = fut.await?;
            println!("{:.0} ms", resp.status.latency);
            Ok(resp)
        })
    }
}

// Usage
fn main() {
    let _svc = ServiceBuilder::new()
        .layer(LogLayer)
        .service(McClient::builder().build().into_service());
}
```

## SRV Record Lookup

When pinging a Java server **without** an explicit port, the library queries `_minecraft._tcp.{hostname}` for SRV records. The SRV cache uses a five-minute TTL. For a known endpoint, specify the port to skip SRV. See [resolver limitations](ROADMAP.md).

```rust,no_run
use rust_mc_status::McClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    // Replace localhost with the host that advertises your SRV record
    let status = client.java("localhost").await?;

    // Explicit port — SRV lookup skipped
    let status = client.java("127.0.0.1:25565").await?;
    Ok(())
}
```

## MOTD Formatting

```rust,no_run
use rust_mc_status::McClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    use rust_mc_status::strip_formatting;

    let raw = "§aHypixel §c[1.8/1.21]";
    println!("{}", strip_formatting(raw)); // "Hypixel [1.8/1.21]"

    // Or via the wrapper method
    let status = client.java("127.0.0.1:25565").await?;
    println!("{}", status.motd_clean()); // same result
    Ok(())
}
```

## Examples

| Example | Description |
|---|---|
| [status](examples/status.rs) | Java player count, version and latency for a supplied address |
| `quickstart` | Local Java fixture and response cache |
| `status_json` | Single JSON record for a supplied Java address |
| `basic_usage` | Core API: facade, typed status, per-request timeout, serialisation |
| `advanced_usage` | Batch queries, plugins, mods, favicon saving |
| `cache_management` | LRU cache stats, warm/cold timing, `clear_caches()` |
| `tower_usage` | Tower middleware: rate limiting, retries, buffer, custom Layer |
| `proxy_usage` | SOCKS5, HTTP CONNECT (`--features proxy`) |

Some older examples include public addresses. Replace them with your own endpoints before running. To check compilation without pinging servers, use the following commands.

```bash
cargo check --examples
cargo check --example tower_usage --features tower
cargo check --example proxy_usage --features proxy
```

## API Reference

### `McClient` builder methods

| Method | Description |
|---|---|
| `McClient::builder().build()` | Default settings (10 s timeout, 10 parallel, 1024 cache) |
| `timeout(Duration)` | Global request timeout |
| `max_parallel(usize)` | Max concurrent pings in `ping_many` |
| `dns_cache_size(usize)` | LRU cache capacity for DNS and SRV |
| `into_service()` *(tower)* | Convert to `McService` for Tower middleware |

### Ping methods

| Method | Returns | Notes |
|---|---|---|
| `client.java(addr)` | `JavaPingBuilder` | Supports `.timeout(d).await` |
| `client.bedrock(addr)` | `BedrockPingBuilder` | Supports `.timeout(d).await` |
| `client.server(addr, edition)` | `ServerPingBuilder` | Runtime edition; `.is_online().await` |
| `client.ping_many(&[ServerInfo])` | `Vec<(ServerInfo, Result<ServerStatus>)>` | Parallel batch |
| `ping_java(addr)` | `Result<JavaServerStatus>` | Global client, no setup needed |
| `ping_bedrock(addr)` | `Result<BedrockServerStatus>` | Global client, no setup needed |

### Tower types *(feature = "tower")*

| Type | Description |
|---|---|
| `McService` | `tower::Service<PingRequestTower>` — wraps `McClient` |
| `McRetryPolicy` | Retries on `Timeout` / `NetworkError::Connection`; configurable attempt count |
| `PingRequestTower` | Request type with `.java(addr)` / `.bedrock(addr)` constructors |
| `PingResponseTower` | Response containing `status: ServerStatus` |

### `JavaServerStatus` methods

`is_cached()`, `motd()`, `motd_clean()`, `version()`, `players_online()`, `players_max()`, `display_players()`, `favicon()`, `save_favicon(path)`, `ip()`, `port()`, `hostname()`, `latency_ms()`, `is_online()`, `raw()`

### `BedrockServerStatus` methods

`is_cached()`, `motd()`, `motd_clean()`, `motd2()`, `motd2_clean()`, `edition()`, `version()`, `players_online()`, `players_max()`, `display_players()`, `game_mode()`, `ip()`, `port()`, `hostname()`, `latency_ms()`, `is_online()`, `raw()`

### Utility functions

| Function | Description |
|---|---|
| `strip_formatting(s)` | Remove Minecraft `§X` codes, collapse whitespace |
| `truncate_str(s, n)` | Truncate to `n` Unicode characters (panic-safe) |

### Cache methods (all `async`)

`cache_stats().await`, `clear_caches().await`, `clear_response_cache().await`

## Error Handling

```rust,no_run
use rust_mc_status::{McClient, McError, NetworkError, StatusExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();

    match client.java("127.0.0.1:25565").await {
        Ok(s) => println!("online: {}", s.display_players()),
        Err(McError::Network(NetworkError::Timeout)) => println!("timed out"),
        Err(McError::Network(NetworkError::Dns(msg))) => println!("DNS: {}", msg),
        Err(McError::Network(NetworkError::Connection(msg))) => println!("connection: {}", msg),
        Err(e) => println!("error: {}", e),
    }
    Ok(())
}
```

## Implementation and license

The client uses TCP_NODELAY for Java, UDP for Bedrock and SmallVec for short player, plugin and mod lists.

[Changelog](CHANGELOG.md) · [Roadmap](ROADMAP.md) · [MIT](LICENSE) © 2026 NameOfShadow
