<div align="center">
  <img src="assets/logo.svg" alt="rust-mc-status logo" width="160" height="160">
  <h1>rust-mc-status</h1>
  <p>
    <strong>High-performance, async Minecraft server status client for Rust — Java &amp; Bedrock Edition.</strong>
  </p>
  <p>

<!-- prettier-ignore-start -->

[![crates.io](https://img.shields.io/crates/v/rust-mc-status?label=latest)](https://crates.io/crates/rust-mc-status)
[![Documentation](https://docs.rs/rust-mc-status/badge.svg?version=3.0.0)](https://docs.rs/rust-mc-status/3.0.0)
![MSRV](https://img.shields.io/badge/rustc-1.88+-ab6000.svg)
![MIT licensed](https://img.shields.io/crates/l/rust-mc-status.svg)
[![Dependency Status](https://deps.rs/crate/rust-mc-status/3.0.0/status.svg)](https://deps.rs/crate/rust-mc-status/3.0.0)
<br />
![downloads](https://img.shields.io/crates/d/rust-mc-status.svg)

<!-- prettier-ignore-end -->

  </p>
</div>

---

**Documentation**: [https://docs.rs/rust-mc-status](https://docs.rs/rust-mc-status/3.0.0)

**Source Code**: [https://github.com/NameOfShadow/rust-mc-status](https://github.com/NameOfShadow/rust-mc-status)

---

## Try 3.0.1 locally (unreleased)

From this checkout, run one command. The demo starts its own Java status fixture on loopback, reconstructs a compound MOTD, then shuts down the listener before querying the same address again.

```sh
cargo run --quiet --example quickstart
```

```text
Hello Rust | 3/8 players | 2 calls, 1 TCP connection
```

The second call uses the response cache. A cache hit reports zero latency, so use `is_cached()` to exclude it from network timing.

**Integrate with a bot or dashboard.** Run `cargo run --quiet --example status_json -- 127.0.0.1:25565` with your Java server address. Read one JSON object from stdout on success. On failure the process exits nonzero and writes to stderr. For a long-running service, reuse an `McClient` and enable Tower if you need retry or rate-limit middleware.

**Migrating from 2.x?** Replace `McClient::new().with_timeout(d)` with `McClient::builder().timeout(d).build()`. Change `client.ping(addr, edition).await?` to `client.server(addr, edition).await?` to keep the same result type. Match `McError::Network(NetworkError::Timeout)` for timeouts. See the [migration guide](CHANGELOG.md#migration-guide-2x--300) and [3.0.1 notes](CHANGELOG.md#301-unreleased).

## Features

- **Dual Protocol Support** — ping both Java Edition (port `25565`) and Bedrock Edition (port `19132`)
- **Ergonomic Builder API** — `client.java("addr").timeout(Duration::from_secs(3)).await?` with per-request timeout override
- **Typed Status Wrappers** — `JavaServerStatus` and `BedrockServerStatus` with edition-specific methods
- **Facade Functions** — `ping_java("addr").await?` without creating a client
- **Tower Middleware** *(optional feature)* — rate limiting, retries, buffering, tracing via the Tower ecosystem
- **Async/Await** — built on Tokio for non-blocking, high-concurrency operation
- **Batch Queries** — ping multiple servers in parallel with configurable concurrency
- **LRU DNS Cache** — DNS and SRV lookups cached with automatic eviction (default 1024 entries)
- **SRV Record Support** — automatic SRV lookup for Java servers
- **JSON Serialisation** — all status types implement `serde::Serialize`; favicon and raw data excluded automatically
- **MOTD Formatting** — `motd_clean()` strips Minecraft `§`-color codes; `truncate_str()` safely slices Unicode
- **SmallVec Optimisation** — player sample, plugins, and mods use stack allocation for small lists

## Installation

Requires Rust 1.88 or later (Rust 2024 and Hickory 0.26).

```toml
[dependencies]
rust-mc-status = "3"
tokio = { version = "1", features = ["full"] }
```

To enable Tower middleware (rate limiting, retries, buffering, tracing):

```toml
rust-mc-status = { version = "3", features = ["tower"] }
tower = { version = "0.5", features = ["full"] }
```

The development branch adds `full` as shorthand for `proxy` and `tower`. With crates.io 3.0.0, list both features explicitly. Add `serde_json = "1"` for the JSON example.

**Bedrock proxy warning.** Version 3.0.0 can send direct UDP traffic with `socks5_with_udp`. Avoid this configuration. On this branch, every configured proxy returns `ProxyError::UdpUnsupported` for Bedrock before DNS or UDP. Java supports SOCKS5 and HTTP CONNECT.

Zero cache capacities and zero parallelism are treated as one. A zero TTL disables response caching. The request timeout includes waiting for a shared ping, DNS and network I/O.

## Quick Start

### One-liner (no client needed)

```rust,no_run
use rust_mc_status::{ping_java, StatusExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let status = ping_java("127.0.0.1:25565").await?;
    println!("{}", status);
    println!("{}", status.display_players());
    println!("{}", status.motd_clean());       // MOTD without §-codes
    Ok(())
}
```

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

## Tower Middleware

Enable with `features = ["tower"]`. Converts `McClient` into a standard `tower::Service` that works with the entire Tower ecosystem — rate limiting, retries, buffering, `tower-http` tracing, and any custom `tower::Layer`.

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

When pinging a Java server **without** an explicit port, the library queries `_minecraft._tcp.{hostname}` for SRV records. Results are cached for 5 minutes.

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

`motd()`, `motd_clean()`, `version()`, `players_online()`, `players_max()`, `display_players()`, `favicon()`, `save_favicon(path)`, `ip()`, `port()`, `hostname()`, `latency_ms()`, `is_online()`, `raw()`

### `BedrockServerStatus` methods

`motd()`, `motd_clean()`, `motd2()`, `motd2_clean()`, `edition()`, `version()`, `players_online()`, `players_max()`, `display_players()`, `game_mode()`, `ip()`, `port()`, `hostname()`, `latency_ms()`, `is_online()`, `raw()`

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

## Performance Notes

- `tokio::sync::RwLock` allows concurrent readers with minimal contention
- `SmallVec` for player sample (≤ 12), plugins (≤ 8), and mods (≤ 8) — stack-allocated for common case
- Per-request `.timeout()` reduces tail latency in batch scenarios without touching the client
- `ping_bedrock` uses UDP; `ping_java` uses TCP with `TCP_NODELAY`

## License

MIT — see [LICENSE](LICENSE).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## Version

Latest published version **3.0.0** (released 2026-07-01) — see [CHANGELOG.md](CHANGELOG.md) for full history and migration guide.
