# rust-mc-status roadmap

> Reliable, embeddable Minecraft server status SDK for Rust. Compatibility, correctness and predictable resource usage before feature count.

## Release overview

| Release | Status | Focus |
| --- | --- | --- |
| 3.0.0 | Released | Typed async client, builder, Java/Bedrock, cache, proxy and Tower |
| 3.0.1 | In progress, unreleased | Reliability, real user reports and fail-closed proxy behavior |
| 3.0.2 | Planned | DNS/SRV, IPv6, protocol correctness and documentation |
| 3.1.0 | Planned, priority | Modern Bedrock NetherNet + existing RakNet |
| 3.2.0 | Candidate | Monitoring observations and optional Java legacy/Query, only after validation |
| 3.3+ | Candidate | Ecosystem examples, integrations and features requested by actual users |

The earlier changelog reserved Java legacy for 3.1 and Query for 3.2. NetherNet was introduced after the 3.0 release and is now the more urgent compatibility opportunity. Legacy/Query remain candidates, not promises. Keep the 3.x public API compatible; any unavoidable breaking API change requires a separately reviewed major release.

## 3.0.1 — Reliability patch

- [x] Fix compound MOTD loss in [issue #2](https://github.com/NameOfShadow/rust-mc-status/issues/2): nested Java MOTD components, arrays and empty root text with extra. Retain raw JSON and add local component fixtures.
- [ ] Reproduce the separate false timeout reported in #2. The local slow-frame and cache cases do not establish its cause.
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

## 3.2.0 — Monitoring SDK (validate before committing)

- [ ] Add opt-in observation metadata: DNS/connect/status/pong times, actual transport, observation timestamp, cache age and original measured latency. Keep existing API/serde semantics stable.
- [ ] Make retries/deadlines/backpressure and cache failure behavior predictable for large configured server lists; optional metrics and tracing, no implicit scanning.
- [ ] Evaluate Java Legacy and GameSpy Query separately. Existing public model variants are reserved, but only implement the protocols when real users or comparison fixtures justify them.
- [ ] Provide richer MOTD accessors/format rendering only when requested; preserve raw response and escape any HTML output.
- [ ] Add a small, runnable Axum/Tower example and a Prometheus / explicit allow-listed server monitoring example, rather than a new dashboard or hosted status service.

## Product and distribution experiment

Baseline, 2026-12-30: 10 GitHub stars; 2 forks; open issue #2 and PR #1; 4,887 crates.io download events lifetime, 616 recent (~90 days). These are not unique users. Independent downstream integrations not verified yet.

Positioning: a local, embeddable, typed Rust status SDK for professional Minecraft monitoring: modern Java/Bedrock compatibility, deadlines, cache / coalescing, Tower and explicit proxy semantics. Not the first NetherNet crate; [mc-motd](https://github.com/BE-Community-Dev/mc-motd) and mature [mcstatus](https://github.com/py-mine/mcstatus) already support it. Compare [rustmc](https://docs.rs/rustmc/latest/rustmc/) and [minecraft-pinger](https://github.com/Flash303/minecraft-pinger) honestly, especially compatibility and deadline behavior. First prove correctness; benchmark only reproducible workloads.

- [ ] Fix external reports; publish an accurate changelog and tested docs once a release is approved.
- [ ] Prepare one 10–30-second genuine demo and a copyable Cargo example for the new protocol.
- [ ] Show the monitoring use case and comparison matrix; ask target developers for voluntary feedback only in approved, relevant communities.
- [ ] Track 7 / 30 days after release and promotion: stars, download events in aligned daily windows, external issues, direct dependent projects, upgrade requests and actual repeated use separately.
- [ ] Compare against the pre-release baseline; do not claim that growth was caused solely by marketing. No artificial stars or mass outreach.

## Scope / technical audit

The published 3.0.0 source and main src/tests match byte-for-byte as of the audit against main fc8158f. Findings are static; a case-specific runtime reproduction and full test suite are required before a bug is marked fixed. Source references: [client](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/client/mod.rs), [cache](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/core/cache.rs), [DNS](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/core/dns.rs), [Java parser](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/models/java.rs), [Java protocol](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/protocol/java_modern.rs), [Bedrock protocol](https://github.com/NameOfShadow/rust-mc-status/blob/main/src/protocol/bedrock.rs).

Do not start a second rewrite. Keep the SDK small and useful; make the next release clearly solve a real developer problem.
