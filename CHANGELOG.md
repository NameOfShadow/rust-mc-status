# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [3.0.1] - 2026-12-30

### Release notes

- Fixed a Linux link failure in minimal applications using Hickory 0.26.4. The SDK enables `once_cell/std` directly, so applications using the SDK and Tokio no longer need a separate `once_cell` dependency for this workaround.

- Java MOTDs preserve literal text in arrays and nested `extra` components, including empty roots. The original JSON remains available in `JavaStatus::raw_data`.
- Java hostname lookups now use system DNS servers for SRV discovery on Unix and Windows. An empty Hickory configuration previously skipped working SRV routes and could cause a timeout. An explicit port still bypasses SRV.
- Java reads one bounded status frame. Invalid VarInts, conflicting lengths and truncated packets are rejected. A peer that sends a complete status can keep the connection open.
- A ping's timeout covers DNS, cache waits and network I/O. Cancelling a shared request frees its slot. Waiting callers retain typed network errors and their own timeout limits.
- Batch requests keep one result per input even if a worker fails. Zero parallelism and cache capacities become one. Zero response TTL still disables caching.
- **Proxy behavior change.** In 3.0.0, `socks5_with_udp` could send Bedrock traffic directly. In 3.0.1 any configured proxy causes `ProxyError::UdpUnsupported` before DNS or UDP. Java TCP proxy support is unchanged. UDP ASSOCIATE remains unimplemented.
- `full` enables `proxy` and `tower`. The declared minimum Rust version is 1.88, matching the locked Hickory dependencies. The 3.0 client API is preserved.
- Updated dependencies within the Rust 1.88 limit. The `tower` feature no longer pulls in the unused HTTP middleware and compression stack. `pin-project-lite` remains a transitive dependency.

### Verification and limits

Run `cargo run --example quickstart` for a loopback demonstration of nested MOTD text and response caching. Run `cargo test --lib core::dns::tests` for the local SRV and TCP scenarios.

In the loopback fixture an outer frame length one byte too large produced a timeout on 3.0.0 and now produces `ProtocolError::InvalidResponse`. The hostname timeout in [#2](https://github.com/NameOfShadow/rust-mc-status/issues/2) was reproduced with an empty resolver configuration. Using system DNS restored the status response in the December retest. The July network trace is unavailable.

---

## [3.0.0] - 2026-07-01

### Breaking Changes

- **`McClient::new()` removed** — `McClient::builder().build()` is now the
  only constructor. Configure the former `with_timeout` and `with_max_parallel` options
  through `McClientBuilder`.

- **Cache methods are now asynchronous** — `clear_caches()`,
  `clear_response_cache()`, and `cache_stats()` now return `Future` and must
  be awaited.

- **Cache clear methods unified** — `clear_dns_cache()`, `clear_srv_cache()`,
  `clear_all_caches()` replaced by `clear_caches().await` (DNS + SRV) and
  `clear_response_cache().await` (response cache only).

- **Underlying cache implementation changed** — Replaced `DashMap` with
  `tokio::sync::RwLock<LruCache>` for better memory control and automatic
  LRU eviction.

- **`McClient::ping()` / `ping_java()` / `ping_bedrock()` replaced by builder
  API** — Use `client.java("...")` and `client.bedrock("...")` which return
  builders implementing `IntoFuture`. Use `.await` after the new method name.
  Import `StatusExt` for common accessors such as `display_players()`.

- **`ServerEdition` enum no longer required for typed pings** —
  `client.ping(address, ServerEdition::Java)` → `client.java(address)`.
  Runtime-edition use case is covered by `client.server(address, edition)`.

- **`BedrockStatus` field types changed** — `online_players` and `max_players`
  are now `u32` instead of `String`. `port_ipv4` and `port_ipv6` are now
  `Option<u16>` instead of `String`. Any code calling `.parse()` on these
  fields must be updated.

- **`JavaPlayers::sample`, `JavaStatus::plugins`, `JavaStatus::mods` changed
  to `SmallVec`** — Now `Option<SmallVec<[T; N]>>` instead of `Option<Vec<T>>`.
  Iteration, indexing, and serde serialisation are unaffected; direct
  construction must use `smallvec![]`.

- **`McError` is now a two-level hierarchy** — The flat `McError` enum is
  replaced by sub-error types:
  ```
  McError
  ├── Network(NetworkError)   — Timeout, Dns, Connection
  ├── Protocol(ProtocolError) — InvalidResponse, Json, Utf8, Base64
  ├── Config(ConfigError)     — InvalidAddress, InvalidPort, InvalidEdition
  ├── Io(std::io::Error)
  └── Proxy(ProxyError)       — feature = "proxy"
  ```
  Old patterns like `McError::Timeout`, `McError::DnsError`,
  `McError::InvalidResponse` must be updated to the new hierarchy.

- **Exhaustive matches and struct literals** — Handle the reserved
  `ServerData::Legacy` and `ServerData::Query` variants when matching
  `ServerData`. Add `cached` and `meta` when constructing `ServerStatus`,
  and `response_entries` when constructing `CacheStats`.

---

### Added

#### Client & Builder

- **`McClient::builder()`** — New `McClientBuilder` replacing `McClient::new()`.
  Available options:

  | Method | Default | Description |
  |--------|---------|-------------|
  | `.timeout(Duration)` | 10 s | Request timeout |
  | `.max_parallel(usize)` | 10 | Concurrency cap in `ping_many` |
  | `.dns_cache_size(usize)` | 1024 | LRU capacity for DNS/SRV caches |
  | `.response_cache(ttl, size)` | disabled | Enable response cache |
  | `.response_cache_ttl(ttl)` | disabled | Enable with default capacity |
  | `.proxy(cfg)` | none | SOCKS5 / HTTP proxy *(feature = "proxy")* |

- **`client.server(address, edition)`** — `ServerPingBuilder` for
  runtime-edition selection. Supports `.timeout()` and `.is_online().await`.

- **`Into<String>` address acceptance** — All ping methods accept `&str`,
  `String`, or any `From<T> for String` type.

- **`McClient::ping_many(&[ServerInfo])`** — Concurrent batch ping using
  `tokio::sync::Semaphore`. Slow or timed-out servers no longer block the
  rest. Results stream back in completion order.

#### Response cache *(new in 3.0.0)*

- **`McClientBuilder::response_cache(ttl, size)`** — Enable LRU + TTL response
  cache. Cached responses return instantly (`latency = 0`, `is_cached() = true`).

- **In-flight deduplication (thundering herd protection)** — When many tasks
  simultaneously miss the cache for the same key, only one real ping is made.
  The rest subscribe via `tokio::sync::broadcast` and receive the result as
  soon as it arrives.

- **`ServerStatus::cached`** — `bool` field, `true` for cached responses.

- **`JavaServerStatus::is_cached()` / `BedrockServerStatus::is_cached()`** —
  Typed accessor for the `cached` flag without going through `.raw()`.

- **`McClient::clear_response_cache().await`** — Clear response cache only,
  leaving DNS/SRV caches untouched.

- **`CacheStats::response_entries`** — New field alongside `dns_entries` and
  `srv_entries`.

#### Proxy support *(feature = "proxy")*

- **`ProxyConfig::socks5(addr)`** — Anonymous SOCKS5 proxy (Java/TCP only).
- **`ProxyConfig::socks5_with_udp(addr)`** — Declared UDP capability only. **Avoid this configuration for Bedrock on 3.0.0** due to direct UDP fallback.
- **`ProxyConfig::http(addr)`** — HTTP CONNECT proxy (Squid, Nginx, HAProxy,
  corporate firewalls). TCP-only. Implemented without extra dependencies —
  plain TCP + `CONNECT` handshake.
- **`.with_auth(user, pass)`** — Credentials: RFC 1929 for SOCKS5,
  `Proxy-Authorization: Basic` for HTTP.
- **`ProxyKind` enum** — `Socks5` / `Http`.
- **`UdpSupport` enum** — `Yes` / `No`.
- **`McError::Proxy(ProxyError::UdpUnsupported)`** — Returned immediately
  (without any network attempt) when Bedrock is used with a TCP-only proxy.
- **`tokio-socks`** — New optional dependency, only pulled in with
  `features = ["proxy"]`.

#### Error hierarchy

- **`NetworkError`** — `Timeout`, `Dns(String)`, `Connection(String)`.
- **`ProtocolError`** — `InvalidResponse(String)`, `Json`, `Utf8`, `Base64`.
- **`ConfigError`** — `InvalidEdition(String)`, `InvalidPort(String)`,
  `InvalidAddress(String)`.
- **`ProxyError`** *(feature = "proxy")* — `Connection(String)`,
  `UdpUnsupported(String)`.
- All sub-types implement `From` into `McError` for ergonomic `?` propagation.
- Internal convenience constructors (`McError::timeout()`, `McError::dns()`,
  etc.) replace verbose `.into()` chains throughout the codebase.

#### Protocol abstraction layer

- **`PingProtocol` trait** — Returns `PingResult { data, latency, meta }`.
  `meta: HashMap<String, String>` is a forward-compatibility escape hatch for
  protocol-specific fields not yet modelled in `ServerData`.
- **`PingResult::new(data, latency)`** — Convenience constructor with empty `meta`.
- **`PingResult::with_meta(data, latency, meta)`** — For protocols with extra
  fields not yet in `ServerData`.
- **`ServerData::Legacy(LegacyData)`** — Placeholder for pre-1.7 Java ping
  (planned 3.1.0). Skipped in serde.
- **`ServerData::Query(QueryData)`** — Placeholder for UDP Query API
  (planned 3.2.0). Skipped in serde.
- **`ServerData::is_java()` / `is_bedrock()`** — Edition predicates.
- **`LegacyData`** — Stub model: `protocol_version`, `minecraft_version`,
  `motd`, `online_players`, `max_players`.
- **`QueryData`** — Stub model: full player list, plugin list, map, game type.

#### Models

- **`ServerStatus::meta`** — `HashMap<String, String>` forwarded from
  `PingResult::meta`. Skipped in serialisation when empty.
- **`DnsInfo`** — Attached to every `ServerStatus`: `a_records`, `cname`, `ttl`.

#### Status wrappers

- **`JavaServerStatus`** — `motd()`, `motd_clean()`, `version()`,
  `players_online()`, `players_max()`, `favicon()`, `save_favicon()`,
  `is_cached()`, `raw()`.
- **`BedrockServerStatus`** — `motd()`, `motd_clean()`, `motd2()`,
  `motd2_clean()`, `edition()`, `version()`, `players_online()`,
  `players_max()`, `game_mode()`, `is_cached()`, `raw()`.
- **`StatusExt` trait** — `latency_ms()`, `ip()`, `hostname()`, `port()`,
  `is_online()`, `display_players()`.
- **`Display` + `Debug`** on both wrappers.
- **`serde::Serialize`** via `#[serde(transparent)]` — serialises identically
  to the inner `ServerStatus`. `favicon` and `raw_data` excluded automatically.

#### Utilities

- **`strip_formatting(s)`** — Strip Minecraft `§X` codes and normalise
  whitespace. Re-exported as `rust_mc_status::strip_formatting`.
- **`truncate_str(s, max_chars)`** — Unicode-safe truncation on character
  boundaries (safe for Cyrillic, CJK, emoji).

#### Facade functions

- **`ping_java(address)`** / **`ping_bedrock(address)`** — One-shot pings
  using a lazily-initialised process-global `McClient` with default settings.

#### Tower integration *(feature = "tower")*

- **`McService`** — Implements `tower::Service<PingRequestTower>`.
- **`McRetryPolicy`** — Retries on `NetworkError::Timeout` and
  `NetworkError::Connection` only; does not retry DNS or protocol errors.
- **`PingRequestTower`** — `java(addr)` / `bedrock(addr)` constructors.
- **`PingResponseTower`** — Wraps `ServerStatus`.
- **`McClient::into_service()`** — Convert client to `McService`.
- **`full = ["proxy", "tower"]`** — Convenience feature enabling all optional
  features at once.

#### Project structure

- **Layer-based `src/` layout** — `client/`, `core/`, `models/`, `protocol/`,
  `proxy/`, `status/` subdirectories.
- **`core/address.rs`** — `parse_address` extracted from client into its own
  module.
- **`core/cache.rs`** — Response cache (was `response_cache.rs`).
- **`core/dns.rs`** — DNS/SRV resolver (extracted from `client.rs`).
- **`core/fmt.rs`** — `strip_formatting`, `truncate_str`.
- **`core/time.rs`** — `start_timer()` / `elapsed_ms()` using
  `tokio::time::Instant`.
- **`models/java.rs`** / **`models/bedrock.rs`** / **`models/common.rs`** —
  Models split by edition.
- **`protocol/mod.rs`** — `PingProtocol` trait + `ResolvedTarget`.
- **`protocol/java_modern.rs`** — Java 1.7+ handshake.
- **`protocol/bedrock.rs`** — RakNet UDP Unconnected Ping/Pong.
- **`proxy/socks5.rs`** / **`proxy/http.rs`** — Proxy config + implementations.
- **`status/java.rs`** / **`status/bedrock.rs`** / **`status/ext.rs`** —
  Status wrappers split by edition.

#### Documentation

- Full crate-level doc in `lib.rs` with quick start, batch pings, error
  matching, feature table, and module overview.
- Every public field, method, and type documented with `///` comments.
- `# Errors` sections on all fallible public methods.
- `#[doc(cfg(feature = "..."))]` on all feature-gated items for docs.rs.
- `#[cfg_attr(docsrs, feature(doc_cfg))]` enabled.

#### Tests

- **8 integration test files** in `tests/` — 149 tests total:

  | File | Tests | Coverage |
  |------|-------|----------|
  | `address_parse.rs` | 15 | IPv4, IPv6, hostname, error cases |
  | `strip_formatting.rs` | 24 | §-codes, Unicode, whitespace |
  | `bedrock_parse.rs` | 12 | Real pong strings, error cases, `"unlimited"` handling |
  | `java_from_json.rs` | 15 | description variants, optional fields |
  | `error_hierarchy.rs` | 21 | From conversions, constructors, Display |
  | `http_proxy.rs` | 11 | HTTP CONNECT response validation |
  | `response_cache.rs` | 20 | TTL, LRU, clone sharing, in-flight |
  | `proxy_config.rs` | 31 | ProxyAddr, socks5/http, auth, UDP guard |

---

### Changed

- **`ping_many` concurrency model** — Replaced chunk-based parallelism with
  `tokio::sync::Semaphore`. All tasks spawn immediately; the semaphore caps
  active pings at `max_parallel`.

- **Latency measurement** — Switched from `std::time::SystemTime` to
  `tokio::time::Instant` (monotonic clock). `elapsed_ms` no longer returns
  `Result` — monotonic clocks never go backwards.

- **`JavaStatus::from_json` moved** — Extracted from `protocol/java_modern.rs`
  into `models/java.rs` where it logically belongs.

- **`BedrockStatus::parse` moved** — Extracted from `protocol/bedrock.rs`
  into `models/bedrock.rs`.

- **Cache statistics** — `cache_stats()` now returns `CacheStats` with
  `dns_entries`, `srv_entries`, and `response_entries`.

- **Internal locks** — `tokio::sync::RwLock` throughout for async-friendly
  concurrent access.

- **DNS resolver** — Migrated from deprecated `trust-dns-resolver` to
  `hickory-resolver 0.26`.

- **Per-instance caches** — DNS and SRV caches moved from global statics to
  `McClient` fields. Cloning a client shares its caches; separate clients are
  fully isolated.

- **`parse_java_json`** — Manual `json["key"].as_str().unwrap_or(...)` chains
  replaced with typed `serde_json::from_value()`.

- **Module structure** — Flat `src/` expanded into subdirectories
  (`client/`, `core/`, `models/`, `protocol/`, `proxy/`, `status/`).

- **`McRetryPolicy` error matching** — Updated to new error hierarchy:
  `NetworkError::Timeout` and `NetworkError::Connection` are retried;
  all others are not.

---

### Fixed

- **`resolve_dns` no longer blocks the async runtime** — `to_socket_addrs()`
  now runs inside `tokio::task::spawn_blocking`.

- **`create_bedrock_ping_packet` no longer panics on bad system clocks** —
  `.unwrap()` on `SystemTime::duration_since(UNIX_EPOCH)` replaced with
  `.unwrap_or_default()`.

- **`ServerStatus::players()` no longer duplicates logic** — Delegates to
  `self.data.players()`.

- **`STATUS_REQUEST_PACKET` double-length bug** — Was `&[0x01, 0x00]`
  (length prefix + packet id); `send_packet` prepends length automatically,
  so the server received `[0x02, 0x01, 0x00]` and dropped the connection.
  Fixed to `&[0x00]` (packet id only).

- **`read_java_response` no longer panics on truncated packets** — A
  server-supplied `json_len` larger than the received buffer now returns
  `McError::Protocol(ProtocolError::InvalidResponse)` instead of a slice panic.

- **HTTP CONNECT EOF handling** — When a proxy closes the connection before
  sending a complete `\r\n\r\n` header terminator, the error now includes the
  partial response and byte count for easier debugging.

---

### Performance

- **Semaphore-based `ping_many`** — No more "stalled chunks": a single
  slow server never delays an entire batch.
- **In-flight deduplication** — Under high concurrency, duplicate pings to
  the same server are collapsed into one network request.
- **Monotonic latency** — `tokio::time::Instant` eliminates the `?` on
  `elapsed()` and is immune to NTP clock corrections.
- **Zero-size protocol structs** — `JavaModernProtocol` and `BedrockProtocol`
  are ZSTs; dispatching a ping allocates nothing.
- **Proxy by reference** — `Option<&ProxyConfig>` in `PingProtocol::ping` —
  no `Clone` per call.
- **LRU eviction** — Fixed-size caches prevent memory growth under sustained
  load.
- **Per-request timeout** — Tight deadlines on individual pings without
  touching the shared client.
- **Lazy global client** — Facade functions reuse one `McClient` instance for
  the process lifetime.
- **SmallVec** — No heap allocation for player sample (≤ 12), plugins (≤ 8),
  mods (≤ 8).
- **Zero-cost without optional features** — Default build adds no tower,
  tokio-socks, or pin-project dependencies.

---

### Dependencies

**Added:**
```toml
smallvec    = { version = "1", features = ["serde"] }
lru         = "0.18"

# Optional — feature = "proxy"
tokio-socks = { version = "0.5.2", optional = true }

# Optional — feature = "tower"
tower            = { version = "0.5", features = ["full"], optional = true }
tower-http       = { version = "0.7", features = ["full"], optional = true }
pin-project-lite = { version = "0.2", optional = true }
```

**Removed:**
```toml
async-trait = "0.1"   # native async fn in traits (Rust 1.75+) used instead
dashmap     = "..."   # replaced by tokio::sync::RwLock<LruCache>
```

---

### Migration Guide (2.x → 3.0.0)

The same client migration applies to 3.0.1. To keep the 2.x `ServerStatus` return type, use
`client.server(address, edition).await?`. Typed Java and Bedrock wrappers expose the underlying status by reference through `.raw()`. Import `rust_mc_status::StatusExt` for shared methods. DNS and SRV are cleared together. Clear the optional response cache separately with `client.clear_response_cache().await`.

**Client construction:**
```rust
// Before (2.x)
let client = McClient::new()
    .with_timeout(Duration::from_secs(10))
    .with_max_parallel(10);

// After (3.0.0)
let client = McClient::builder()
    .timeout(Duration::from_secs(10))
    .max_parallel(10)
    .build();
```

**Cache method calls:**
```rust
// Before (2.x)
client.clear_dns_cache();
client.clear_all_caches();
let stats = client.cache_stats();

// After (3.0.0)
client.clear_caches().await;
let stats = client.cache_stats().await;
```

**`BedrockStatus` field access:**
```rust
// Before (2.x)
let online: i64 = bedrock.online_players.parse().unwrap();
let port: u16   = bedrock.port_ipv4.parse().unwrap();

// After (3.0.0)
let online: u32       = bedrock.online_players;
let port: Option<u16> = bedrock.port_ipv4;
```

**Typed ping methods:**
```rust
// Before (2.x)
let status = client.ping("127.0.0.1:25565", ServerEdition::Java).await?;
if let Some((online, max)) = status.players() { println!("{}/{}", online, max); }

// After (3.0.0)
let status = client.java("127.0.0.1:25565").await?;
println!("{}", status.display_players());
println!("{}", status.motd_clean());      // MOTD without §-codes
println!("{}", status.is_cached());       // false on first call
```

**Per-request timeout:**
```rust
let status = client.java("127.0.0.1:25565")
    .timeout(Duration::from_secs(3))
    .await?;
```

**Runtime edition selection:**
```rust
let edition: ServerEdition = "java".parse()?;
client.server(address, edition).await?;
client.server(address, edition).is_online().await;
```

**Error matching:**
```rust
// Before (2.x)
match err {
    McError::Timeout => eprintln!("timeout"),
    McError::DnsError(msg) => eprintln!("DNS: {msg}"),
    McError::InvalidResponse(msg) => eprintln!("invalid response: {msg}"),
    other => eprintln!("{other}"),
}

// After (3.0.0)
use rust_mc_status::error::{NetworkError, ProtocolError};
match err {
    McError::Network(NetworkError::Timeout) => eprintln!("timeout"),
    McError::Network(NetworkError::Dns(msg)) => eprintln!("DNS: {msg}"),
    McError::Protocol(ProtocolError::InvalidResponse(msg)) => eprintln!("invalid response: {msg}"),
    other => eprintln!("{other}"),
}
```

**Response cache:**
```rust
let client = McClient::builder()
    .response_cache(Duration::from_secs(30), 256)
    .build();

let s = client.java("127.0.0.1:25565").await?; // live ping
let s = client.java("127.0.0.1:25565").await?; // instant, cached
assert!(s.is_cached());
```

**SOCKS5 / HTTP proxy:**
```rust
// SOCKS5
let client = McClient::builder()
    .proxy(ProxyConfig::socks5("127.0.0.1:1080"))
    .build();

// HTTP CONNECT (corporate proxy, Squid, etc.)
let client = McClient::builder()
    .proxy(ProxyConfig::http("squid.corp.example.com:3128")
        .with_auth("user", "pass"))
    .build();
```

**One-liner facade:**
```rust
let status = rust_mc_status::ping_java("127.0.0.1:25565").await?;
println!("{}", status);
```

**JSON serialisation:**
```rust
let json = serde_json::to_string(&status)?;
let json = serde_json::to_string_pretty(&status)?;
// favicon and raw_data excluded automatically
// cached field included (default: false)
```

**Tower middleware:**
```rust
// Requires features = ["tower"]
use tower::ServiceBuilder;
use rust_mc_status::{McClient, McRetryPolicy, PingRequestTower};

let svc = ServiceBuilder::new()
    .buffer(64)
    .rate_limit(100, Duration::from_secs(1))
    .retry(McRetryPolicy::new(3))
    .service(McClient::builder().build().into_service());
```

**SmallVec fields:**
```rust
// Iteration — unchanged
for player in java.players.sample.iter().flatten() {
    println!("{}", player.name);
}
// Construction in tests
use smallvec::{smallvec, SmallVec};
let sample: SmallVec<[JavaPlayer; 12]> = smallvec![
    JavaPlayer { name: "Player1".into(), id: "uuid".into() },
];
```

---

## [2.0.0] - 2025-11-09

### Major Release

All changes are backward compatible — no breaking changes from version 1.1.1.

### Added
- **SRV DNS Lookup Support** — Queries `_minecraft._tcp.{hostname}`, caches
  for 5 minutes, skips when port is explicit.
- **Performance Optimizations** — Global cached DNS resolver, pre-allocated
  buffers.
- **Enhanced Documentation** — Comprehensive English docs, usage examples in
  all doc comments.
- **New Examples** — `basic_usage.rs`, `advanced_usage.rs`,
  `srv_lookup_example.rs`, `performance_test.rs`, `cache_management.rs`.
- **New Helper Methods** — `ServerStatus::players()`, `ServerData::players()`,
  `McClient::max_parallel()`, `McClient::timeout()`, `McClient::clear_dns_cache()`,
  `McClient::clear_srv_cache()`, `McClient::clear_all_caches()`,
  `McClient::cache_stats()`, `McClient::resolve_dns_timed()`,
  `McClient::is_online()`.
- **New Types** — `CacheStats`.
- **CHANGELOG.md**.

### Changed
- Improved error messages, constants for all magic numbers, updated README.

### Performance
- DNS resolver cached globally and reused. SRV lookup results cached for
  5 minutes.

---

## [1.1.1] - 2025-11-09

### Added
- SRV DNS Lookup Support, Performance Optimizations, Enhanced Documentation.

---

## [1.0.3] - Previous Version

Initial release with dual protocol support, async/await, batch queries, DNS
caching, serde serialization, and favicon handling.

---

For future plans see the [roadmap](ROADMAP.md).

---

## Version History

| Version | Date       | Summary |
|---------|------------|---------|
| 3.0.0   | 2026-07-01 | Builder API, LRU + response cache, two-level errors, proxy support, Tower feature, protocol abstraction, layer-based structure, full docs + tests |
| 2.0.0   | 2025-11-09 | SRV lookup, performance optimizations, enhanced documentation |
| 1.1.1   | 2025-11-09 | SRV lookup, performance optimizations |
| 1.0.3   | —          | Initial release |

---

## Links

- [GitHub Repository](https://github.com/NameOfShadow/rust-mc-status)
- [Crates.io](https://crates.io/crates/rust-mc-status)
- [Documentation](https://docs.rs/rust-mc-status)