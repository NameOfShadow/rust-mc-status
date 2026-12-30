# rust-mc-status roadmap

> Reliable, embeddable Minecraft server status SDK for Rust. Compatibility, correctness and predictable resource usage before feature count.

## Release overview

| Release | Status | Focus |
| --- | --- | --- |
| 3.0.0 | Released | Typed async client, builder, Java/Bedrock, cache, proxy and Tower |
| 3.0.1 | In progress, unreleased | Reliability, real user reports and fail-closed proxy behavior |
| 3.0.2 | Planned | DNS/SRV, IPv6, protocol correctness and documentation |
| 3.1.0 | Planned, priority | Modern Bedrock NetherNet + existing RakNet; additive API ergonomics |
| 3.2.0 | Candidate | Monitoring observations and optional Java legacy/Query, only after validation |
| 3.3+ | Candidate | Ecosystem examples, integrations and features requested by actual users |

The earlier changelog reserved Java legacy for 3.1 and Query for 3.2. NetherNet was introduced after the 3.0 release and is now the more urgent compatibility opportunity. Legacy/Query remain candidates, not promises. Keep the 3.x public API compatible; any unavoidable breaking API change requires a separately reviewed major release.

## 3.0.1 — Reliability patch

- [x] Fix compound MOTD loss in [issue #2](https://github.com/NameOfShadow/rust-mc-status/issues/2): nested Java MOTD components, arrays and empty root text with extra. Retain raw JSON and add local component fixtures.
- [x] Compare 3.0.0 with 3.0.1 on a local SRV and TCP fixture. Both accept a valid response without EOF and time out on silence. An inflated frame length causes a timeout on 3.0.0 and a protocol error on 3.0.1.
- [ ] Identify the cause of the specific #2 timeout. Needed from the reporter: minimal caller code with settings and elapsed time, SRV and A/AAAA results and selected destination, plus a redacted trace showing whether TCP connected and which status bytes arrived. Compare with a successful client on the same network.
- [x] Guarantee in-flight cache cleanup on invalid address, DNS error, timeout, cancellation and all other exit paths; waiting callers must not hang. Preserve typed network errors and respect individual request deadlines.
- [x] Stop silently bypassing an opted-in SOCKS5 UDP proxy for Bedrock. Until traffic is actually routed via UDP ASSOCIATE, return explicit unsupported error; never fall back to a direct connection without explicit consent.
- [x] Enforce one overall operation deadline, strict Java frame/VarInt bounds, bounded reads and correct packet boundaries; test fragmented, slow, truncated and malformed responses locally.
- [x] Validate zero capacity/parallelism and ensure batch work cannot hang or silently lose results on task failure.
- [x] Correct invalid README examples (builder, error variants, missing examples, feature flags), clarify declared MSRV and add CI for default/proxy/tower/all-features configurations.
- [x] Reproduce regressions on loopback and replace public-server tests. Check all feature configurations, docs and examples without contacting public Minecraft servers.

## 3.0.2 — DNS and protocol compatibility

- [ ] Honor SRV priority and weighted selection; validate IPv4/IPv6 resolution and controlled fallback across returned addresses.
- [ ] Refresh expired DNS/SRV entries; real expiry and LRU semantics; preserve original virtual hostname separately from the transport destination. Check proxy DNS behavior explicitly.
- [ ] Validate Bedrock pong source, packet ID, header, timestamp and payload length; use appropriate socket family.
- [ ] Review Java handshake protocol version and status/pong timing against current server implementations. Avoid treating full query time or cache lookup time as network RTT.
- [ ] Check Serde roundtrip for Bedrock edition tags, rich MOTD fields and documentation promises. Do not silently change existing JSON schemas.
- [ ] Resolve the real downstream DNS workaround in [MineRStatus](https://github.com/MSCPO/MineRStatus/blob/main/src/status.rs): optional explicitly configured/system DNS resolver, correct SRV expiry and negative cache, shared deadline and original virtual hostname. Preserve current defaults; do not silently enable external DNS-over-HTTPS.
- [ ] Review [legacy SRV PR #1](https://github.com/NameOfShadow/rust-mc-status/pull/1) semantically; old PR conflicts with current architecture. Credit the contributor and retain relevant behavior with tests; no wholesale cherry-pick or auto-merge.

## 3.1.0 — Modern Bedrock

Mojang has moved modern Bedrock connectivity and server-list metadata toward NetherNet. This is a real compatibility issue for monitor libraries that only send RakNet UDP pings.

- [ ] Add a status-only NetherNet transport to the existing protocol layer using the documented server metadata endpoint, without implementing WebRTC gameplay, player login or session negotiation.
- [ ] Preserve RakNet compatibility and add explicit transport mode and controlled auto-detection with a shared deadline. Expose which transport produced the result.
- [ ] Represent unavailable or differently defined fields honestly; do not invent RakNet values for HTTP metadata.
- [ ] Validate HTTPS normally, make HTTP policy explicit, do not disable certificate checks or silently follow unsafe redirects.
- [ ] Prove both transports against local deterministic fixtures and an authorized Bedrock Dedicated Server/Geyser test instance.
- [ ] Demonstrate the same stable Rust API querying Java, legacy Bedrock and modern Bedrock.

Sources: [Mojang protocol guide](https://github.com/Mojang/bedrock-protocol-docs/blob/main/additional_docs/NetherNetOnboardingGuide.md), [Geyser migration](https://geysermc.org/blog/preparing-for-nethernet/), [mcstatus demand](https://github.com/py-mine/mcstatus/issues/1220), [Home Assistant issue](https://github.com/home-assistant/core/issues/189458).

## API usability — an easy start, a powerful SDK (3.0.2–3.1.0)

**Goal:** make the first useful result obvious for a beginner while preserving the full typed, configurable SDK for experienced Rust developers. Keep the existing 3.x API and behavior compatible; improvements that add public API are targeted for 3.1.0, documentation can land earlier in 3.0.2.

| Level | Entry point |
| --- | --- |
| Beginner | Existing `ping_java(address).await?` / `ping_bedrock(address).await?`; display useful status immediately. |
| Everyday use | A default reusable client, simple status accessors, concise batch setup and recognizable error helpers. |
| Advanced | The existing builder, explicit deadlines, caching, proxy, typed errors, Tower and protocol diagnostics. |

- [ ] Add inherent convenience methods on typed status wrappers (for example `display_players()`, `latency_ms()`, `is_online()`, `ip()`, `hostname()` and `port()`) so common operations do not require importing `StatusExt`; retain the trait and identical behavior. Keep the existing inherent `motd_clean()` and `is_cached()` methods.
- [ ] Implement `Default` for `McClient` using the existing builder defaults. Keep the builder as the configuration path; no hidden network operation or changed default policy during construction.
- [ ] Add concise, additive `ServerInfo::java(address)` and `ServerInfo::bedrock(address)` constructors for mixed batches, retaining public fields and one result per input.
- [ ] Add typed Java accessors for protocol version, optional player sample, rich MOTD components and a bounded `favicon_bytes()` decoder without file I/O. Preserve raw fields and distinguish missing/incomplete player samples from a complete player list. Real consumers: [Tauri launcher](https://github.com/CyberCaban/minecraft-server-launcher/blob/master/src-tauri/src/server_tasks/players.rs), [CraftMan](https://github.com/Oreo412/CraftMan/blob/main/craftman-agent/src/mods/query_handler.rs), [Ruze](https://github.com/OscillatingBlock/Ruze/blob/main/src/discord_bot/commands.rs).
- [ ] Provide simple error predicates/classification (such as `is_timeout()` and `is_connection_error()`) without removing the detailed `McError` hierarchy. Document the distinction between an unreachable server, DNS/transport failure, an invalid reply and an actual status; never turn an ambiguous error into a definite offline result.
- [ ] Put a copyable, minimal installation + one-shot example first in both READMEs and crate-level docs. Follow with default client, batch, and advanced recipes; include a local fixture, expected result, cached-latency semantics, common failures and migration examples. Do not require learning advanced architecture to query one server.
- [ ] Test from a separate fresh consumer crate on Rust 1.88 with default features (no hidden imports), then all optional feature sets, doctests and existing 3.x examples. Use explicit local Java and Bedrock fixtures; keep established APIs, JSON schema and error matching working. Check that the same simple workflow supports both editions.
- [ ] Run a small usability experiment with five Rust newcomers: start from the README and a known local fixture. Record elapsed time including dependencies and compile, first blocker, unassisted success and whether they can understand a simulated timeout. Target at least 4/5 successful first queries within five minutes on a standardized ready toolchain (record cold and warm starts separately); do not claim perfect usability before the observation. Invite feedback, improve the highest-friction step, and retest.

## 3.2.0 — Monitoring SDK (validate before committing)

- [ ] Add opt-in observation metadata: DNS/connect/status/pong times, actual transport, observation timestamp, cache age and original measured latency. Keep existing API/serde semantics stable.
- [ ] Make retries/deadlines/backpressure and cache failure behavior predictable for explicitly configured server lists; opt-in readiness/retry helper with interval/backoff, total deadline and cancellation, so [MinecraftHealthCheck](https://github.com/Endkind/MinecraftHealthCheck/blob/master/src/main.rs) and [DrakonixAnvil](https://github.com/meltingscales/DrakonixAnvil) need less polling boilerplate. Keep application-specific Docker checks external.
- [ ] Evaluate explicit opt-in Java/Bedrock auto-detection for one supplied target with shared deadline and both error causes; no implicit scanning. [MineRStatus](https://github.com/MSCPO/MineRStatus/blob/main/src/status.rs) currently performs its own parallel probes. Preserve legacy behavior and handle ambiguity honestly.
- [ ] Evaluate Java Legacy and GameSpy Query separately. Existing public model variants are reserved, but only implement the protocols when real users or comparison fixtures justify them.
- [ ] Provide richer MOTD accessors/format rendering only when requested; preserve raw response and escape any HTML output.
- [ ] Add a small, runnable Axum/Tower example and a Prometheus / explicit allow-listed server monitoring example, rather than a new dashboard or hosted status service.

## Product and distribution experiment

**3.0.1 demo draft, 10 seconds after compilation.** Start with the terminal command `cargo run --quiet --example quickstart`. Show the reconstructed MOTD and the two calls sharing one TCP connection. End with `status_json` for bot and dashboard developers and the 2.x migration link. Track reported successful integrations separately from downloads. The connection count describes this fixture only.

Baseline, 2026-12-30: 10 GitHub stars; 2 forks; open issue #2 and PR #1; 4,887 crates.io download events lifetime, 616 recent (~90 days). These are not unique users. Source audit later on 2026-12-30 verified 9 distinct public downstream repositories with a direct dependency and calls (5 on 2.x and 4 on 3.x), plus a vendored derivative fork. One of the 9 is listed by crates.io reverse dependencies. This is source-level usage, not confirmed deployments or endorsement. See linked examples in the roadmap; prioritize observed integration friction.

Positioning: a local, embeddable, typed Rust status SDK for professional Minecraft monitoring: modern Java/Bedrock compatibility, deadlines, cache / coalescing, Tower and explicit proxy semantics. Not the first NetherNet crate; [mc-motd](https://github.com/BE-Community-Dev/mc-motd) and mature [mcstatus](https://github.com/py-mine/mcstatus) already support it. Compare [rustmc](https://docs.rs/rustmc/latest/rustmc/) and [minecraft-pinger](https://github.com/Flash303/minecraft-pinger) honestly, especially compatibility and deadline behavior. First prove correctness; benchmark only reproducible workloads.

- [ ] Fix external reports; publish an accurate changelog and tested docs once a release is approved.
- [ ] Prepare one 10–30-second genuine demo and a copyable Cargo example for the new protocol.
- [ ] Show the monitoring use case and comparison matrix; ask target developers for voluntary feedback only in approved, relevant communities.
- [ ] Track 7 / 30 days after release and promotion: stars, download events in aligned daily windows, external issues, direct dependent projects, upgrade requests and actual repeated use separately.
- [ ] Compare against the pre-release baseline; do not claim that growth was caused solely by marketing. No artificial stars or mass outreach.

## Scope / technical audit

The published 3.0.0 source and main src/tests match byte-for-byte as of the audit against main fc8158f. Findings are static; a case-specific runtime reproduction and full test suite are required before a bug is marked fixed. Source references: [client](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/client/mod.rs), [cache](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/core/cache.rs), [DNS](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/core/dns.rs), [Java parser](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/models/java.rs), [Java protocol](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/protocol/java_modern.rs), [Bedrock protocol](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/protocol/bedrock.rs).

Do not start a second rewrite. Keep the SDK small and useful; make the next release clearly solve a real developer problem.
