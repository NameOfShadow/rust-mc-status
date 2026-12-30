# Working on rust-mc-status

This repository provides an async Minecraft status client for Tokio. Read `Cargo.toml`, `src/lib.rs`, the relevant tests and `CHANGELOG.md` before changing behavior. Use Rust 2024 and keep Rust 1.88 support. Check the working tree first and preserve unrelated edits.

## Where changes belong

- `src/lib.rs` defines public re-exports. `src/client/` owns the shared one-shot facade, `McClient`, request builders and batch scheduling. Construct clients with `McClient::builder().build()`. Await `.java()` and `.bedrock()` for typed wrappers or `.server(address, edition)` for `ServerStatus`.
- `src/status/` exposes typed accessors, `StatusExt` and formatting. `src/models/` holds payloads and serialization. Preserve 3.x method signatures, enum semantics, JSON field names and omissions. Java samples can be missing or partial. Keep favicon and raw Java data out of serialized status.
- `src/protocol/` implements Java Server List Ping over TCP and Bedrock RakNet over UDP. Parse one bounded Java frame without waiting for EOF. Check lengths and VarInts before allocation. Preserve nested MOTD text and the raw JSON.
- `src/core/` owns address parsing, DNS, shared requests and caches. `src/error.rs` defines `McError` and sub-errors. Keep errors typed. A timeout alone cannot establish that a server is offline.
- `src/proxy/` handles proxy configuration and tunnels. `src/service.rs` provides optional Tower integration. Keep dependencies and exports behind their existing feature gates.

## Behavioral contracts

1. Keep network work async. Avoid blocking I/O and locks held across network awaits. Each ping has one deadline covering DNS, waiting for shared work and transport. A request timeout override applies only to that call.
2. Client clones share caches. With response caching enabled, callers for the same protocol and address can share a request. A cancelled leader must release only its own registration. Waiters retain their deadlines and can elect a replacement. Preserve typed network failures.
3. Cache successful responses only. A zero response TTL disables caching. Cached and shared waiter replies report zero latency and a cached flag. Clear DNS and SRV with `clear_caches()`, responses with `clear_response_cache()`. Use OS-configured DNS servers for Java SRV discovery on Unix and Windows (Hickory system-config); if system configuration is missing, fall back to ordinary host resolution without panicking. An explicit port bypasses SRV. Preserve the original Java handshake hostname.
4. `ping_many` bounds concurrency and returns one result per input in completion order, including worker failures. Normalize zero parallelism and capacities to one.
5. Java supports SOCKS5 and HTTP CONNECT. Every configured proxy must reject Bedrock with `UdpUnsupported` before DNS or UDP, even with `socks5_with_udp`. Never silently fall back to direct UDP.

## Tests and examples

Use loopback only for network tests. Keep remote examples in Rustdoc marked `no_run`. Do not execute public addresses from README snippets or legacy examples. `tests/` contains integration tests for parsing, errors, proxies, caches and reliability. Unit tests live alongside code, including the private DNS/SRV authority in `src/core/dns/tests.rs`.

Run from the repository root. The first three commands use self-contained fixtures. The final two use the Python 3 harness on loopback ports 25565/TCP and 19132/UDP. Run these serially.

```sh
cargo test --locked --test reliability
cargo test --locked --lib core::dns::tests
cargo run --locked --quiet --example quickstart
python3 cookbook/local.py cargo run --locked --quiet --example status -- 127.0.0.1:25565
python3 cookbook/local.py cargo run --manifest-path cookbook/Cargo.toml --locked --quiet --bin servers
```

`examples/` contains the Cargo examples, including `status_json`. `cookbook/src/bin/` belongs to a separate consumer package. Its feature graph can differ from the library tests.

## Verification before handoff

Default features are empty. `proxy` enables proxy transport, `tower` enables middleware and `full` enables both. Mirror `.github/workflows/ci.yml` in Bash. Use stable Rust with rustfmt and Clippy, plus the 1.88.0 toolchain for the MSRV check.

```bash
set -e
cargo fmt --all -- --check
for flags in '' '--features proxy' '--features tower' '--all-features'; do
    cargo clippy --locked --all-targets $flags -- -D warnings
    cargo test --locked --lib --tests $flags
    cargo check --locked --examples $flags
    cargo test --locked --doc $flags
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps $flags
done
cargo +1.88.0 check --locked --lib --all-features
```

### Independent link check

A standalone binary catches missing features hidden by dev-dependency unification. Hickory 0.26.4 needs the direct `once_cell/std` feature edge in the SDK for this minimal build. Keep that edge until a clean consumer links without it. Run the executable as well as building it.

```sh
(
    set -e
    sdk="$PWD"
    cd "$(mktemp -d)"
    cargo new --vcs none consumer
    cd consumer
    cargo add --path "$sdk"
    cargo add tokio@1 --features macros,rt-multi-thread,net,io-util
    cp "$sdk/examples/quickstart.rs" src/main.rs
    cargo build --locked
    cargo run --locked
)
```

## Scope and review

- Follow nearby Rust style, use rustfmt and add focused regression tests. Keep dependency updates scoped and review the lockfile diff. Match the existing feature matrix when adding examples.
- Sync `README.md` with `README.ru.md` and `ADVANCED.md` with `ADVANCED.ru.md`. Update Rustdoc and the changelog when behavior changes. All-feature doctests include both READMEs. Check advanced snippets separately.
- Treat `ROADMAP.md` and `ROADMAP.ru.md` as plans. Weighted SRV selection, NetherNet and richer cache observations are outside the 3.0.1 API. Verify the current source before documenting a planned feature.
- Inspect the final diff. Report exact checks, skipped platforms and remaining risks. Obtain explicit approval before committing, pushing, tagging, publishing a crate or creating a release.
