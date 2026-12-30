<div align="center">
  <img src="assets/logo.svg" alt="rust-mc-status logo" width="160" height="160">
  <h1>rust-mc-status</h1>
  <p><strong>Asynchronous Rust library for querying Minecraft Java and Bedrock server status.</strong></p>
  <p>
    <a href="https://crates.io/crates/rust-mc-status"><img alt="crates.io" src="https://img.shields.io/crates/v/rust-mc-status"></a>
    <a href="https://docs.rs/rust-mc-status/3.0.0/rust_mc_status/"><img alt="docs.rs 3.0.0" src="https://docs.rs/rust-mc-status/badge.svg?version=3.0.0"></a>
    <a href="https://github.com/NameOfShadow/rust-mc-status/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/NameOfShadow/rust-mc-status/actions/workflows/ci.yml/badge.svg"></a>
    <a href="Cargo.toml"><img alt="Rust 1.88+" src="https://img.shields.io/badge/rustc-1.88+-ab6000.svg"></a>
    <a href="LICENSE"><img alt="MIT" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
    <a href="https://crates.io/crates/rust-mc-status"><img alt="Downloads" src="https://img.shields.io/crates/d/rust-mc-status.svg"></a>
  </p>
  <p><a href="README.ru.md">Русский</a></p>
</div>

<p align="center">
  <a href="examples/status.rs"><img src="assets/status.gif" width="592" alt="Java status query for Hypixel showing the player count, version and latency"></a>
</p>

## Installation

Requires Rust 1.88 or later.

```sh
cargo add rust-mc-status
cargo add tokio --features macros,rt-multi-thread
```

## Quick start

Query a Java server with a single async call. Paste this into `src/main.rs` and run `cargo run`.

```rust,no_run
use rust_mc_status::{StatusExt, ping_java};

#[tokio::main]
async fn main() -> Result<(), rust_mc_status::McError> {
    let status = ping_java("mc.hypixel.net").await?;
    println!("Players   {}", status.display_players());
    println!("Version   {}", status.version());
    println!("Latency   {:.1} ms", status.latency_ms());
    Ok(())
}
```

For your own server, replace `mc.hypixel.net` with a hostname or `host:port`. Java uses TCP on port `25565` by default. On Unix and Windows, omit the port to discover the Minecraft endpoint through system DNS (SRV). An explicit port, including `25565`, skips SRV discovery.

### Bedrock Edition

Use `ping_bedrock` with a Bedrock address. It uses RakNet over UDP, normally on port `19132`. The typed reply includes `game_mode()` and `motd2_clean()`. Hypixel is Java-only.

## One client for multiple servers

Reuse `McClient` to share DNS and SRV caches. Here both requests run concurrently with a three-second deadline each. If one fails, the other result is still available.

```rust,no_run
use rust_mc_status::{McClient, StatusExt};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let client = McClient::builder().timeout(Duration::from_secs(3)).build();

    let java = async { client.java("127.0.0.1:25565").await };
    let bedrock = async { client.bedrock("127.0.0.1:19132").await };
    let (java, bedrock) = tokio::join!(java, bedrock);

    match java {
        Ok(s) => println!("Java     {} players | {}", s.display_players(), s.version()),
        Err(e) => eprintln!("Java     unknown ({e})"),
    }
    match bedrock {
        Ok(s) => println!(
            "Bedrock  {} players | {}",
            s.display_players(),
            s.game_mode()
        ),
        Err(e) => eprintln!("Bedrock  unknown ({e})"),
    }
}
```

## Query a list of servers

When the list comes from configuration, use `ping_many` to limit concurrent queries. Results arrive in completion order. Each result includes its original address, so one failure can be reported alongside successful replies.

```rust,no_run
use rust_mc_status::{McClient, ServerEdition, ServerInfo};

#[tokio::main]
async fn main() {
    let client = McClient::builder().max_parallel(4).build();
    let servers = [
        ServerInfo { address: "127.0.0.1:25565".into(), edition: ServerEdition::Java },
        ServerInfo { address: "127.0.0.1:19132".into(), edition: ServerEdition::Bedrock },
    ];

    for (server, result) in client.ping_many(&servers).await {
        match result {
            Ok(status) => match status.players() {
                Some((n, max)) => println!("{}: {n}/{max}", server.address),
                None => println!("{}: no player count", server.address),
            },
            Err(e) => eprintln!("{}: {e}", server.address),
        }
    }
}
```

For a single address with an edition chosen at runtime, use `client.server(address, edition).await?`.

## Timeouts and response caching

If several requests ask for the same status, keep one client and enable its response cache. This example stores up to 128 replies for ten seconds each. The second call can reuse the first reply.

```rust,no_run
use rust_mc_status::{McClient, StatusExt};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), rust_mc_status::McError> {
    let client = McClient::builder()
        .timeout(Duration::from_secs(3))
        .response_cache(Duration::from_secs(10), 128)
        .build();

    for _ in 0..2 {
        let status = client.java("127.0.0.1:25565").await?;
        let players = status.display_players();
        if status.is_cached() {
            println!("{players} players (cached)");
        } else {
            println!("{players} players ({:.1} ms)", status.latency_ms());
        }
    }
    Ok(())
}
```

A cache hit reports zero latency. Exclude it from network measurements. For one shorter deadline, use `client.java(address).timeout(Duration::from_secs(1)).await?`. This includes DNS, shared waits and network I/O. A timeout leaves the current server state unknown.

## Export a Java status as JSON

Run `cargo add serde_json` to build a small response for an API. The server may omit its icon. Here the JSON contains only a flag for its presence.

```rust,no_run
use rust_mc_status::ping_java;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let status = ping_java("127.0.0.1:25565").await?;
    let summary = serde_json::json!({
        "motd": status.motd_clean(),
        "online": status.players_online(),
        "max": status.players_max(),
        "has_icon": status.favicon().is_some(),
    });
    println!("{summary}");
    Ok(())
}
```

For a [full JSON record](examples/status_json.rs), use `serde_json::to_string(&status)?`. Serialization skips the favicon and raw Java payload. `motd_clean()` removes Minecraft formatting codes. Escape the text for the destination before displaying it.

## Optional features

Optional features include `tower` for middleware and `proxy` for Java over SOCKS5 or HTTP CONNECT. Enable both with `full`. Bedrock proxy requests return `UdpUnsupported`.

[API reference](https://docs.rs/rust-mc-status/) · [Advanced usage](ADVANCED.md) · [Examples](examples) · [Migration from 2.x](CHANGELOG.md#migration-guide-2x--300) · [MIT](LICENSE)
