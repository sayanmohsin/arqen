# Changelog

## Unreleased

- Upgrade the optional native integration to Thingd 0.96.0.
- Add opt-in access to all native Thingd features and PostgreSQL shadow
  status and restore operations.
- Add stable event pagination across storage adapters and update HTTP queue
  requests for the current Thingd server.
- Refresh dependency locks, documentation tooling, and update automation.

- Upgrade Thingd to `0.93.8`, which avoids logging raw REST errors.
- Refresh workspace dependencies and move the MSRV to Rust `1.100.1`.
- Apply TRPL improvements: add `AppResult<T>` alias (Ch.9 error handling), `let...else` concise control flow in `oenv` (Ch.6.3), and iterator-focused documentation for `filter_objects` (Ch.13), alongside native Thingd integration documentation updates.
- Add runtime-neutral application startup and lifecycle hook facades, generated
  projects that use `arqen dev`/`arqen start`, automatic reload guidance, and
  readiness-aware multi-service supervision with compact, pretty, JSON, and
  raw output modes.
- Make native Thingd an explicit opt-in feature instead of a default Arqen
  dependency, and document native versus HTTP compatibility boundaries.
- Add `HttpThingdBackend::check_compatibility()` for the public Thingd `v1`
  health contract.
- Add a durable Thingd-backed scheduler with interval, cron, one-time,
  lifecycle, pause/resume, deterministic enqueue, and worker reconciliation
  APIs.
- Upgrade the Thingd dependency to `0.86.3`.

## [0.23.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.22.0...arqen-v0.23.0) (2026-12-27)


### Features

* upgrade optional Thingd integration and refresh dependencies ([c4cf520](https://github.com/sayanmohsin/arqen/commit/c4cf520807138a4de70bb514f9e7af9f784dcafc))


### Bug Fixes

* **deps:** refresh dependencies and Rust toolchain ([a9ef5f5](https://github.com/sayanmohsin/arqen/commit/a9ef5f5ded19cb6dc1022b6c4c3bd9e0fd380467))
* **deps:** upgrade thingd to 0.93.8 ([baa3ea8](https://github.com/sayanmohsin/arqen/commit/baa3ea888515919836b548ad39551178ac1fd86e))
* **docs:** update Thingd compatibility range ([85bb89b](https://github.com/sayanmohsin/arqen/commit/85bb89b7047b766d02741fd78b588c15b3eabbe4))

## [0.22.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.21.0...arqen-v0.22.0) (2026-10-13)


### Features

* complete Arqen Phase 18 adapter hardening ([2d6bcc2](https://github.com/sayanmohsin/arqen/commit/2d6bcc2d063ede3ae030f702d1104921e7280f38))

## [0.21.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.20.2...arqen-v0.21.0) (2026-10-02)


### Features

* **storage:** add ThingDB backend selection and upgrade dependencies ([3715c3b](https://github.com/sayanmohsin/arqen/commit/3715c3b720e7b6d54fc4c522c96b9c5d28a42884))

## [0.20.2](https://github.com/sayanmohsin/arqen/compare/arqen-v0.20.1...arqen-v0.20.2) (2026-09-15)


### Bug Fixes

* satisfy workspace clippy ([dbb2cad](https://github.com/sayanmohsin/arqen/commit/dbb2cad2d54ff10c43a38d5b449fe0afeaa0fd42))
* support package-only clippy ([2a303c1](https://github.com/sayanmohsin/arqen/commit/2a303c1aad8b80c7da8da212ffdaf90de46a4d59))

## [0.20.1](https://github.com/sayanmohsin/arqen/compare/arqen-v0.20.0...arqen-v0.20.1) (2026-09-07)


### Bug Fixes

* use open-envault 0.3.2 ([16bd2fa](https://github.com/sayanmohsin/arqen/commit/16bd2fafb505d639bd4c400ccaa57cf246f28349))

## [0.20.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.19.0...arqen-v0.20.0) (2026-09-07)


### Features

* upgrade dependencies and add open-envault integration ([809175b](https://github.com/sayanmohsin/arqen/commit/809175be287dfc631cfba10eb80a151041df7f01))

## [0.19.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.18.0...arqen-v0.19.0) (2026-09-05)


### Features

* keep CLI lightweight and harden development startup ([976ceb6](https://github.com/sayanmohsin/arqen/commit/976ceb6671bd5563e7b3508bf622dc0c0208235a))

## [0.18.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.17.0...arqen-v0.18.0) (2026-09-04)


### Features

* structured request logging + hot reload docs + thingd 0.86.4 ([ada2d1e](https://github.com/sayanmohsin/arqen/commit/ada2d1e914fda90c03b34b8f25542ba28b1821a6))

## [0.17.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.16.0...arqen-v0.17.0) (2026-09-04)


### Features

* add full dev lifecycle toolchain (lint, format, test, build, doc) ([062a58f](https://github.com/sayanmohsin/arqen/commit/062a58fd1e085c494aa8cc030f6876902ad7fcc3))
* add native RocksDB build toolchain docs and upgrade thingd to 0.86.3 ([a86c1cf](https://github.com/sayanmohsin/arqen/commit/a86c1cf978a449951e2a6386ce1ebb681ebc752c))
* add native Thingd 0.78 replication ([fcefcdd](https://github.com/sayanmohsin/arqen/commit/fcefcdd51987c9bd2514dd3c14c04a38d35386a8))
* add native Thingd 0.78 replication ([#35](https://github.com/sayanmohsin/arqen/issues/35)) ([deee00a](https://github.com/sayanmohsin/arqen/commit/deee00ab012e2aca09442a095b3cc44e595751f2))
* add native Thingd migration support ([47ec629](https://github.com/sayanmohsin/arqen/commit/47ec629928ec33ecd2c574c7378106e9259939dc))
* add public arqen facade crate ([5ea19ac](https://github.com/sayanmohsin/arqen/commit/5ea19ac5bba666d26b28f44089db0f4772125d44))
* **agent:** add tool execution boundary with invoke endpoint ([18d1c32](https://github.com/sayanmohsin/arqen/commit/18d1c3279155aee64001f9b9da1c44d4115872ff)), closes [#18](https://github.com/sayanmohsin/arqen/issues/18)
* **arqen:** add durable Thingd scheduler ([#47](https://github.com/sayanmohsin/arqen/issues/47)) ([59f7a5a](https://github.com/sayanmohsin/arqen/commit/59f7a5a8622c0d422bc83502534cef3479107e12))
* **arqen:** complete production hardening gaps ([7630f25](https://github.com/sayanmohsin/arqen/commit/7630f2539be90c8ea17cc6bd464c28cf021daaeb))
* **arqen:** publish Thingd compatibility boundary release ([e206cb6](https://github.com/sayanmohsin/arqen/commit/e206cb67d8b947ed5935699a86fdb375eb03908c))
* **auth:** add pluggable authentication with adapters ([d720a7a](https://github.com/sayanmohsin/arqen/commit/d720a7ae6e1fcc89c31ed2cf89095e62526d15f2))
* **auth:** real JWT, constant-time API keys, SHA-256 hashing ([e2d01a7](https://github.com/sayanmohsin/arqen/commit/e2d01a7b265b30758fcdeab8a7ef2699af6b048b))
* **cli:** add `arqen up` to run and supervise dev services ([3d5999b](https://github.com/sayanmohsin/arqen/commit/3d5999b21d14da4400eea8b136e79d61ea431f8e)), closes [#21](https://github.com/sayanmohsin/arqen/issues/21)
* **cli:** modernize development console output ([961b694](https://github.com/sayanmohsin/arqen/commit/961b6944495fe10cb4fefe6cfcadb7e59c24f041))
* **config:** add env var parsing for all config fields ([a6b9c0d](https://github.com/sayanmohsin/arqen/commit/a6b9c0ddc5141d9253a68e716419a9454c0a20f3))
* **config:** add layered loading and production settings ([83cf810](https://github.com/sayanmohsin/arqen/commit/83cf810a9220278a70507ce3342929278574020f))
* **config:** add typed configuration and AppState builder ([8410ec6](https://github.com/sayanmohsin/arqen/commit/8410ec6d65a115adf707779706bb1b0b216693d7))
* **config:** change default server port from 3000 to 8888 ([a78d2ad](https://github.com/sayanmohsin/arqen/commit/a78d2adb1ea82a1f2735f38b37037cefc25882ef))
* **error:** add stable error contracts with correlation IDs ([fce7c54](https://github.com/sayanmohsin/arqen/commit/fce7c54c35d2d179282ec42f6bc69387d21c2bbc))
* **error:** add timeout/dependency errors and more From impls ([5282102](https://github.com/sayanmohsin/arqen/commit/5282102cb7dec67ddd03a80871ad79a1019a45aa))
* finalize Arqen beta hardening ([64119f1](https://github.com/sayanmohsin/arqen/commit/64119f14367dbe35a9b30213431ea15f347359c1))
* harden Arqen performance for 0.10 ([#40](https://github.com/sayanmohsin/arqen/issues/40)) ([459c0c2](https://github.com/sayanmohsin/arqen/commit/459c0c201faf1a08c1a6ba41542fc3b13accd85a))
* harden runtime-neutral application platform ([0b07ba5](https://github.com/sayanmohsin/arqen/commit/0b07ba5cf08197b66f9c24f5057b8ae1392b5dd9))
* **health:** add health and readiness checks ([fb5365d](https://github.com/sayanmohsin/arqen/commit/fb5365d3dfd8318ffb11deb28e6661d544ed5467))
* **health:** parallel checks, liveness/readiness probes, HTTP status codes ([85fdfde](https://github.com/sayanmohsin/arqen/commit/85fdfde7b2e605bc8ea6766e05e3317dac66a08f))
* **http:** add auth middleware and Authenticated extractor ([036bc96](https://github.com/sayanmohsin/arqen/commit/036bc96e395c9bb933338f874052d12dd1bae3ba)), closes [#12](https://github.com/sayanmohsin/arqen/issues/12)
* **http:** add builtin_routes for composing built-in routes with custom state ([22cd9da](https://github.com/sayanmohsin/arqen/commit/22cd9da9adf698f461ee78ab45695d687e53d1db)), closes [#15](https://github.com/sayanmohsin/arqen/issues/15)
* **http:** add CORS middleware with permissive defaults ([cdd3fd2](https://github.com/sayanmohsin/arqen/commit/cdd3fd2ecabf244a2744a6ea232ca409b16063a2))
* **http:** add RequireAuth extractor and require_auth_middleware guard ([ff894e3](https://github.com/sayanmohsin/arqen/commit/ff894e3e195465ed890879c992a57cfb4a4daa70)), closes [#20](https://github.com/sayanmohsin/arqen/issues/20)
* **http:** add router composition API for application routes ([3d664f5](https://github.com/sayanmohsin/arqen/commit/3d664f5e73b7ce26c70da6835cd7e53105c50486)), closes [#11](https://github.com/sayanmohsin/arqen/issues/11)
* **http:** wire config values into router (request_timeout, max_body_size) ([c903ada](https://github.com/sayanmohsin/arqen/commit/c903ada71f0b09f9b6b238c13046d4e1412dae70))
* **http:** wire HealthRegistry into /health and /ready endpoints ([3993294](https://github.com/sayanmohsin/arqen/commit/3993294ddaea1d13e9c449df647711dc57ccd6a2)), closes [#13](https://github.com/sayanmohsin/arqen/issues/13)
* improve project generator and documentation ([4593d9e](https://github.com/sayanmohsin/arqen/commit/4593d9e5f496debc8e38338ca84f4033b41ce153))
* integrate Thingd 0.77 storage and sync ([316b46f](https://github.com/sayanmohsin/arqen/commit/316b46f70bc8935e6dd1c88414a73a68d73f9fce))
* **jobs:** metrics, concurrency config, structured logging ([6ad3a95](https://github.com/sayanmohsin/arqen/commit/6ad3a95153c4c3bd4426ced60e1f9ff7afc12d35))
* merge CLI into single arqen package ([05d3b54](https://github.com/sayanmohsin/arqen/commit/05d3b54e37b29deb8ae9338d68a654dd8e0d956a))
* **module:** add explicit module composition and scaffolding ([e7c43f0](https://github.com/sayanmohsin/arqen/commit/e7c43f086dd27c86a6b36a0c25e40d1578db9545))
* **module:** add module composition system ([7d4629a](https://github.com/sayanmohsin/arqen/commit/7d4629a46870bfe198a3b05e6dda06a474231496))
* **module:** lifecycle hooks, dependencies, health checks ([18b8660](https://github.com/sayanmohsin/arqen/commit/18b86603572ff2381dd38c273aa9335c9f5cffe5))
* **observability:** add request metrics and monitoring ([2bf5b5b](https://github.com/sayanmohsin/arqen/commit/2bf5b5b19146971b547308937fb62ef5f579cb52))
* **observability:** percentiles, uptime, error rate, by-status ([62fc993](https://github.com/sayanmohsin/arqen/commit/62fc9937758b6a9ff5a704118cf8136dde710ed8))
* **openapi:** add OpenAPI spec generation ([2d5699a](https://github.com/sayanmohsin/arqen/commit/2d5699a94ad141faa19b64476861324d7cce7ac5))
* **openapi:** add put/delete/patch builders to OpenApiGenerator ([c0b8328](https://github.com/sayanmohsin/arqen/commit/c0b83281682f003e88012f1107ba0db4d5f09ddb)), closes [#14](https://github.com/sayanmohsin/arqen/issues/14)
* **openapi:** proper 3.0 spec, security schemes, Swagger UI ([40ff00d](https://github.com/sayanmohsin/arqen/commit/40ff00d7d2ca92f38be31299720901c9c5ff954f))
* **phase-17:** developer experience, performance, and agent onboarding ([e55b4d5](https://github.com/sayanmohsin/arqen/commit/e55b4d50ebc996e18d10c41f28b9506a8d311ca7))
* **state:** unify RuntimeInfo into AppState ([6d3d721](https://github.com/sayanmohsin/arqen/commit/6d3d721beea31a43e13dfc7e2702d1b382b40d0a))
* **testutil:** add testing utilities ([0a694b6](https://github.com/sayanmohsin/arqen/commit/0a694b656feb3a2957f5f235ffdd861c0acb2d9f))
* **testutil:** request builders, response readers, fixture helpers ([9b62d38](https://github.com/sayanmohsin/arqen/commit/9b62d38367dab0a43549b112d15d66752039f852))
* **thingd:** add QueryOptions with conjunctive filters and pagination ([89f944e](https://github.com/sayanmohsin/arqen/commit/89f944ef2011df6a9da48fe1e0a34ddfa2d07dc0)), closes [#17](https://github.com/sayanmohsin/arqen/issues/17)
* upgrade Arqen Thingd integration ([#54](https://github.com/sayanmohsin/arqen/issues/54)) ([65c448d](https://github.com/sayanmohsin/arqen/commit/65c448dc7fe1721d061a46f33cb34c843449ca12))
* **validation:** add request validation extractors ([15bb8bc](https://github.com/sayanmohsin/arqen/commit/15bb8bce8b2dd7dc85d784a0e0e2d3586fcaf14c))


### Bug Fixes

* address all audit gaps (critical, high, medium) ([1ab44df](https://github.com/sayanmohsin/arqen/commit/1ab44df82cbde77a730f3ba67ddca4d0479f2621))
* align thingd HTTP adapter with public REST contract ([4a9dec5](https://github.com/sayanmohsin/arqen/commit/4a9dec5be1d290b762c532981e537b5b446471a2))
* apply Thingd search filters consistently ([c00a734](https://github.com/sayanmohsin/arqen/commit/c00a734145d559963bf1a355651495517c87a65b))
* **arqen:** publish Thingd 0.83.1 integration ([f2b36d8](https://github.com/sayanmohsin/arqen/commit/f2b36d8f8d33a8fbc73308667664c344ee605905))
* **auth,validation:** feature-gate axum-dependent modules behind http-server ([4d66382](https://github.com/sayanmohsin/arqen/commit/4d66382772b6fd7e684869edad99b3021d35cc0b))
* gate native replication helper ([726b168](https://github.com/sayanmohsin/arqen/commit/726b16876794e9d5c2e2d939d607c9e2f82961fb))
* harden deployment with Thingd 0.79.1 ([fac7272](https://github.com/sayanmohsin/arqen/commit/fac7272f3f9d8f9e7e5f976acf381fb55633dcf2))
* **http:** propagate request correlation ID into error responses ([5bdb859](https://github.com/sayanmohsin/arqen/commit/5bdb859a793d31625a7e28b81b14d6c307e1b792)), closes [#16](https://github.com/sayanmohsin/arqen/issues/16)
* remaining production gaps (CLI, examples, docs) ([47ef934](https://github.com/sayanmohsin/arqen/commit/47ef93447885b79d763ceba0e581771f2a10b18a))
* repair release and docker smoke checks ([c150e64](https://github.com/sayanmohsin/arqen/commit/c150e646b66689fa25f9061cc00d16b59aac6182))
* support Thingd 0.85.0 ([749c453](https://github.com/sayanmohsin/arqen/commit/749c453aa6832dcd3520b5ce54ca458c8543136e))
* synchronize module composition docs and errors ([2783c97](https://github.com/sayanmohsin/arqen/commit/2783c97a9ae776c887cb97a11b0f1dac450997ae))
* **thingd:** add /v1 prefix to HttpThingdBackend for sidecar compatibility ([f9c3fb2](https://github.com/sayanmohsin/arqen/commit/f9c3fb243d8bc347e35629ea92842d42deb2b783))
* track latest Thingd release ([2370feb](https://github.com/sayanmohsin/arqen/commit/2370feb5460b9ce3fa427652a712a34feff84ab0))
* upgrade Arqen Thingd dependency ([3cc3c99](https://github.com/sayanmohsin/arqen/commit/3cc3c999a08cf43c20304a9d8f87d5087ef34124))
* upgrade Arqen to Thingd 0.83 ([929f0c9](https://github.com/sayanmohsin/arqen/commit/929f0c9dcbdff911de68000f643c5d8b4333bfc9))
* use literal version strings in crate Cargo.toml ([7340693](https://github.com/sayanmohsin/arqen/commit/7340693e9108a2247336234f59e13456d223bbce))
* use literal version strings in crate Cargo.toml for Release Please ([1467a58](https://github.com/sayanmohsin/arqen/commit/1467a58b3398b8a07f45591be5c6340043044f30))

## [0.16.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.15.0...arqen-v0.16.0) (2026-09-03)


### Features

* harden runtime-neutral application platform ([0b07ba5](https://github.com/sayanmohsin/arqen/commit/0b07ba5cf08197b66f9c24f5057b8ae1392b5dd9))


### Bug Fixes

* repair release and docker smoke checks ([c150e64](https://github.com/sayanmohsin/arqen/commit/c150e646b66689fa25f9061cc00d16b59aac6182))

## [0.15.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.14.0...arqen-v0.15.0) (2026-09-02)


### Features

* add native RocksDB build toolchain docs and upgrade thingd to 0.86.3 ([a86c1cf](https://github.com/sayanmohsin/arqen/commit/a86c1cf978a449951e2a6386ce1ebb681ebc752c))
* improve project generator and documentation ([4593d9e](https://github.com/sayanmohsin/arqen/commit/4593d9e5f496debc8e38338ca84f4033b41ce153))


### Bug Fixes

* support Thingd 0.85.0 ([749c453](https://github.com/sayanmohsin/arqen/commit/749c453aa6832dcd3520b5ce54ca458c8543136e))

## [0.14.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.13.0...arqen-v0.14.0) (2026-08-23)


### Features

* upgrade Arqen Thingd integration ([#54](https://github.com/sayanmohsin/arqen/issues/54)) ([65c448d](https://github.com/sayanmohsin/arqen/commit/65c448dc7fe1721d061a46f33cb34c843449ca12))

## [0.13.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.12.0...arqen-v0.13.0) (2026-08-16)


### Features

* **arqen:** publish Thingd compatibility boundary release ([e206cb6](https://github.com/sayanmohsin/arqen/commit/e206cb67d8b947ed5935699a86fdb375eb03908c))

## [0.12.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.11.5...arqen-v0.12.0) (2026-08-15)


### Features

* **arqen:** add durable Thingd scheduler ([#47](https://github.com/sayanmohsin/arqen/issues/47)) ([59f7a5a](https://github.com/sayanmohsin/arqen/commit/59f7a5a8622c0d422bc83502534cef3479107e12))

## [0.11.5](https://github.com/sayanmohsin/arqen/compare/arqen-v0.11.4...arqen-v0.11.5) (2026-08-14)


### Bug Fixes

* **arqen:** publish Thingd 0.83.1 integration ([f2b36d8](https://github.com/sayanmohsin/arqen/commit/f2b36d8f8d33a8fbc73308667664c344ee605905))

## [0.11.4](https://github.com/sayanmohsin/arqen/compare/arqen-v0.11.3...arqen-v0.11.4) (2026-08-14)


### Bug Fixes

* upgrade Arqen to Thingd 0.83 ([929f0c9](https://github.com/sayanmohsin/arqen/commit/929f0c9dcbdff911de68000f643c5d8b4333bfc9))

## [0.11.3](https://github.com/sayanmohsin/arqen/compare/arqen-v0.11.2...arqen-v0.11.3) (2026-08-14)


### Bug Fixes

* track latest Thingd release ([2370feb](https://github.com/sayanmohsin/arqen/commit/2370feb5460b9ce3fa427652a712a34feff84ab0))

## [0.11.2](https://github.com/sayanmohsin/arqen/compare/arqen-v0.11.1...arqen-v0.11.2) (2026-08-14)


### Bug Fixes

* upgrade Arqen Thingd dependency ([3cc3c99](https://github.com/sayanmohsin/arqen/commit/3cc3c999a08cf43c20304a9d8f87d5087ef34124))

## [0.11.1](https://github.com/sayanmohsin/arqen/compare/arqen-v0.11.0...arqen-v0.11.1) (2026-08-13)


### Bug Fixes

* gate native replication helper ([726b168](https://github.com/sayanmohsin/arqen/commit/726b16876794e9d5c2e2d939d607c9e2f82961fb))

## [0.11.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.10.0...arqen-v0.11.0) (2026-08-13)


### Features

* add full dev lifecycle toolchain (lint, format, test, build, doc) ([062a58f](https://github.com/sayanmohsin/arqen/commit/062a58fd1e085c494aa8cc030f6876902ad7fcc3))
* add native Thingd 0.78 replication ([fcefcdd](https://github.com/sayanmohsin/arqen/commit/fcefcdd51987c9bd2514dd3c14c04a38d35386a8))
* add native Thingd 0.78 replication ([#35](https://github.com/sayanmohsin/arqen/issues/35)) ([deee00a](https://github.com/sayanmohsin/arqen/commit/deee00ab012e2aca09442a095b3cc44e595751f2))
* add native Thingd migration support ([47ec629](https://github.com/sayanmohsin/arqen/commit/47ec629928ec33ecd2c574c7378106e9259939dc))
* add public arqen facade crate ([5ea19ac](https://github.com/sayanmohsin/arqen/commit/5ea19ac5bba666d26b28f44089db0f4772125d44))
* **agent:** add tool execution boundary with invoke endpoint ([18d1c32](https://github.com/sayanmohsin/arqen/commit/18d1c3279155aee64001f9b9da1c44d4115872ff)), closes [#18](https://github.com/sayanmohsin/arqen/issues/18)
* **arqen:** complete production hardening gaps ([7630f25](https://github.com/sayanmohsin/arqen/commit/7630f2539be90c8ea17cc6bd464c28cf021daaeb))
* **auth:** add pluggable authentication with adapters ([d720a7a](https://github.com/sayanmohsin/arqen/commit/d720a7ae6e1fcc89c31ed2cf89095e62526d15f2))
* **auth:** real JWT, constant-time API keys, SHA-256 hashing ([e2d01a7](https://github.com/sayanmohsin/arqen/commit/e2d01a7b265b30758fcdeab8a7ef2699af6b048b))
* **cli:** add `arqen up` to run and supervise dev services ([3d5999b](https://github.com/sayanmohsin/arqen/commit/3d5999b21d14da4400eea8b136e79d61ea431f8e)), closes [#21](https://github.com/sayanmohsin/arqen/issues/21)
* **cli:** modernize development console output ([961b694](https://github.com/sayanmohsin/arqen/commit/961b6944495fe10cb4fefe6cfcadb7e59c24f041))
* **config:** add env var parsing for all config fields ([a6b9c0d](https://github.com/sayanmohsin/arqen/commit/a6b9c0ddc5141d9253a68e716419a9454c0a20f3))
* **config:** add layered loading and production settings ([83cf810](https://github.com/sayanmohsin/arqen/commit/83cf810a9220278a70507ce3342929278574020f))
* **config:** add typed configuration and AppState builder ([8410ec6](https://github.com/sayanmohsin/arqen/commit/8410ec6d65a115adf707779706bb1b0b216693d7))
* **config:** change default server port from 3000 to 8888 ([a78d2ad](https://github.com/sayanmohsin/arqen/commit/a78d2adb1ea82a1f2735f38b37037cefc25882ef))
* **error:** add stable error contracts with correlation IDs ([fce7c54](https://github.com/sayanmohsin/arqen/commit/fce7c54c35d2d179282ec42f6bc69387d21c2bbc))
* **error:** add timeout/dependency errors and more From impls ([5282102](https://github.com/sayanmohsin/arqen/commit/5282102cb7dec67ddd03a80871ad79a1019a45aa))
* finalize Arqen beta hardening ([64119f1](https://github.com/sayanmohsin/arqen/commit/64119f14367dbe35a9b30213431ea15f347359c1))
* harden Arqen performance for 0.10 ([#40](https://github.com/sayanmohsin/arqen/issues/40)) ([459c0c2](https://github.com/sayanmohsin/arqen/commit/459c0c201faf1a08c1a6ba41542fc3b13accd85a))
* **health:** add health and readiness checks ([fb5365d](https://github.com/sayanmohsin/arqen/commit/fb5365d3dfd8318ffb11deb28e6661d544ed5467))
* **health:** parallel checks, liveness/readiness probes, HTTP status codes ([85fdfde](https://github.com/sayanmohsin/arqen/commit/85fdfde7b2e605bc8ea6766e05e3317dac66a08f))
* **http:** add auth middleware and Authenticated extractor ([036bc96](https://github.com/sayanmohsin/arqen/commit/036bc96e395c9bb933338f874052d12dd1bae3ba)), closes [#12](https://github.com/sayanmohsin/arqen/issues/12)
* **http:** add builtin_routes for composing built-in routes with custom state ([22cd9da](https://github.com/sayanmohsin/arqen/commit/22cd9da9adf698f461ee78ab45695d687e53d1db)), closes [#15](https://github.com/sayanmohsin/arqen/issues/15)
* **http:** add CORS middleware with permissive defaults ([cdd3fd2](https://github.com/sayanmohsin/arqen/commit/cdd3fd2ecabf244a2744a6ea232ca409b16063a2))
* **http:** add RequireAuth extractor and require_auth_middleware guard ([ff894e3](https://github.com/sayanmohsin/arqen/commit/ff894e3e195465ed890879c992a57cfb4a4daa70)), closes [#20](https://github.com/sayanmohsin/arqen/issues/20)
* **http:** add router composition API for application routes ([3d664f5](https://github.com/sayanmohsin/arqen/commit/3d664f5e73b7ce26c70da6835cd7e53105c50486)), closes [#11](https://github.com/sayanmohsin/arqen/issues/11)
* **http:** wire config values into router (request_timeout, max_body_size) ([c903ada](https://github.com/sayanmohsin/arqen/commit/c903ada71f0b09f9b6b238c13046d4e1412dae70))
* **http:** wire HealthRegistry into /health and /ready endpoints ([3993294](https://github.com/sayanmohsin/arqen/commit/3993294ddaea1d13e9c449df647711dc57ccd6a2)), closes [#13](https://github.com/sayanmohsin/arqen/issues/13)
* integrate Thingd 0.77 storage and sync ([316b46f](https://github.com/sayanmohsin/arqen/commit/316b46f70bc8935e6dd1c88414a73a68d73f9fce))
* **jobs:** metrics, concurrency config, structured logging ([6ad3a95](https://github.com/sayanmohsin/arqen/commit/6ad3a95153c4c3bd4426ced60e1f9ff7afc12d35))
* merge CLI into single arqen package ([05d3b54](https://github.com/sayanmohsin/arqen/commit/05d3b54e37b29deb8ae9338d68a654dd8e0d956a))
* **module:** add explicit module composition and scaffolding ([e7c43f0](https://github.com/sayanmohsin/arqen/commit/e7c43f086dd27c86a6b36a0c25e40d1578db9545))
* **module:** add module composition system ([7d4629a](https://github.com/sayanmohsin/arqen/commit/7d4629a46870bfe198a3b05e6dda06a474231496))
* **module:** lifecycle hooks, dependencies, health checks ([18b8660](https://github.com/sayanmohsin/arqen/commit/18b86603572ff2381dd38c273aa9335c9f5cffe5))
* **observability:** add request metrics and monitoring ([2bf5b5b](https://github.com/sayanmohsin/arqen/commit/2bf5b5b19146971b547308937fb62ef5f579cb52))
* **observability:** percentiles, uptime, error rate, by-status ([62fc993](https://github.com/sayanmohsin/arqen/commit/62fc9937758b6a9ff5a704118cf8136dde710ed8))
* **openapi:** add OpenAPI spec generation ([2d5699a](https://github.com/sayanmohsin/arqen/commit/2d5699a94ad141faa19b64476861324d7cce7ac5))
* **openapi:** add put/delete/patch builders to OpenApiGenerator ([c0b8328](https://github.com/sayanmohsin/arqen/commit/c0b83281682f003e88012f1107ba0db4d5f09ddb)), closes [#14](https://github.com/sayanmohsin/arqen/issues/14)
* **openapi:** proper 3.0 spec, security schemes, Swagger UI ([40ff00d](https://github.com/sayanmohsin/arqen/commit/40ff00d7d2ca92f38be31299720901c9c5ff954f))
* **phase-17:** developer experience, performance, and agent onboarding ([e55b4d5](https://github.com/sayanmohsin/arqen/commit/e55b4d50ebc996e18d10c41f28b9506a8d311ca7))
* **state:** unify RuntimeInfo into AppState ([6d3d721](https://github.com/sayanmohsin/arqen/commit/6d3d721beea31a43e13dfc7e2702d1b382b40d0a))
* **testutil:** add testing utilities ([0a694b6](https://github.com/sayanmohsin/arqen/commit/0a694b656feb3a2957f5f235ffdd861c0acb2d9f))
* **testutil:** request builders, response readers, fixture helpers ([9b62d38](https://github.com/sayanmohsin/arqen/commit/9b62d38367dab0a43549b112d15d66752039f852))
* **thingd:** add QueryOptions with conjunctive filters and pagination ([89f944e](https://github.com/sayanmohsin/arqen/commit/89f944ef2011df6a9da48fe1e0a34ddfa2d07dc0)), closes [#17](https://github.com/sayanmohsin/arqen/issues/17)
* **validation:** add request validation extractors ([15bb8bc](https://github.com/sayanmohsin/arqen/commit/15bb8bce8b2dd7dc85d784a0e0e2d3586fcaf14c))


### Bug Fixes

* address all audit gaps (critical, high, medium) ([1ab44df](https://github.com/sayanmohsin/arqen/commit/1ab44df82cbde77a730f3ba67ddca4d0479f2621))
* align thingd HTTP adapter with public REST contract ([4a9dec5](https://github.com/sayanmohsin/arqen/commit/4a9dec5be1d290b762c532981e537b5b446471a2))
* apply Thingd search filters consistently ([c00a734](https://github.com/sayanmohsin/arqen/commit/c00a734145d559963bf1a355651495517c87a65b))
* **auth,validation:** feature-gate axum-dependent modules behind http-server ([4d66382](https://github.com/sayanmohsin/arqen/commit/4d66382772b6fd7e684869edad99b3021d35cc0b))
* harden deployment with Thingd 0.79.1 ([fac7272](https://github.com/sayanmohsin/arqen/commit/fac7272f3f9d8f9e7e5f976acf381fb55633dcf2))
* **http:** propagate request correlation ID into error responses ([5bdb859](https://github.com/sayanmohsin/arqen/commit/5bdb859a793d31625a7e28b81b14d6c307e1b792)), closes [#16](https://github.com/sayanmohsin/arqen/issues/16)
* remaining production gaps (CLI, examples, docs) ([47ef934](https://github.com/sayanmohsin/arqen/commit/47ef93447885b79d763ceba0e581771f2a10b18a))
* synchronize module composition docs and errors ([2783c97](https://github.com/sayanmohsin/arqen/commit/2783c97a9ae776c887cb97a11b0f1dac450997ae))
* **thingd:** add /v1 prefix to HttpThingdBackend for sidecar compatibility ([f9c3fb2](https://github.com/sayanmohsin/arqen/commit/f9c3fb243d8bc347e35629ea92842d42deb2b783))
* use literal version strings in crate Cargo.toml ([7340693](https://github.com/sayanmohsin/arqen/commit/7340693e9108a2247336234f59e13456d223bbce))
* use literal version strings in crate Cargo.toml for Release Please ([1467a58](https://github.com/sayanmohsin/arqen/commit/1467a58b3398b8a07f45591be5c6340043044f30))

## [0.9.1](https://github.com/sayanmohsin/arqen/compare/arqen-v0.9.0...arqen-v0.9.1) (2026-08-12)


### Bug Fixes

* apply Thingd search filters consistently ([c00a734](https://github.com/sayanmohsin/arqen/commit/c00a734145d559963bf1a355651495517c87a65b))

## [0.9.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.8.1...arqen-v0.9.0) (2026-08-12)


### Features

* add native Thingd migration support ([47ec629](https://github.com/sayanmohsin/arqen/commit/47ec629928ec33ecd2c574c7378106e9259939dc))

## [0.8.1](https://github.com/sayanmohsin/arqen/compare/arqen-v0.8.0...arqen-v0.8.1) (2026-08-11)


### Bug Fixes

* harden deployment with Thingd 0.79.1 ([fac7272](https://github.com/sayanmohsin/arqen/commit/fac7272f3f9d8f9e7e5f976acf381fb55633dcf2))

## [0.8.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.7.0...arqen-v0.8.0) (2026-08-10)


### Features

* add native Thingd 0.78 replication ([#35](https://github.com/sayanmohsin/arqen/issues/35)) ([deee00a](https://github.com/sayanmohsin/arqen/commit/deee00ab012e2aca09442a095b3cc44e595751f2))

## [0.7.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.6.0...arqen-v0.7.0) (2026-08-09)


### Features

* integrate Thingd 0.77 storage and sync ([316b46f](https://github.com/sayanmohsin/arqen/commit/316b46f70bc8935e6dd1c88414a73a68d73f9fce))


### Bug Fixes

* align thingd HTTP adapter with public REST contract ([4a9dec5](https://github.com/sayanmohsin/arqen/commit/4a9dec5be1d290b762c532981e537b5b446471a2))

## [0.6.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.5.0...arqen-v0.6.0) (2026-08-08)


### Features

* finalize Arqen beta hardening ([64119f1](https://github.com/sayanmohsin/arqen/commit/64119f14367dbe35a9b30213431ea15f347359c1))

## [0.5.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.4.0...arqen-v0.5.0) (2026-08-06)


### Features

* add full dev lifecycle toolchain (lint, format, test, build, doc) ([062a58f](https://github.com/sayanmohsin/arqen/commit/062a58fd1e085c494aa8cc030f6876902ad7fcc3))
* **phase-17:** developer experience, performance, and agent onboarding ([e55b4d5](https://github.com/sayanmohsin/arqen/commit/e55b4d50ebc996e18d10c41f28b9506a8d311ca7))

## [0.4.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.3.0...arqen-v0.4.0) (2026-08-05)


### Features

* **agent:** add tool execution boundary with invoke endpoint ([18d1c32](https://github.com/sayanmohsin/arqen/commit/18d1c3279155aee64001f9b9da1c44d4115872ff)), closes [#18](https://github.com/sayanmohsin/arqen/issues/18)
* **arqen:** complete production hardening gaps ([7630f25](https://github.com/sayanmohsin/arqen/commit/7630f2539be90c8ea17cc6bd464c28cf021daaeb))
* **auth:** real JWT, constant-time API keys, SHA-256 hashing ([e2d01a7](https://github.com/sayanmohsin/arqen/commit/e2d01a7b265b30758fcdeab8a7ef2699af6b048b))
* **cli:** add `arqen up` to run and supervise dev services ([3d5999b](https://github.com/sayanmohsin/arqen/commit/3d5999b21d14da4400eea8b136e79d61ea431f8e)), closes [#21](https://github.com/sayanmohsin/arqen/issues/21)
* **config:** add env var parsing for all config fields ([a6b9c0d](https://github.com/sayanmohsin/arqen/commit/a6b9c0ddc5141d9253a68e716419a9454c0a20f3))
* **config:** add layered loading and production settings ([83cf810](https://github.com/sayanmohsin/arqen/commit/83cf810a9220278a70507ce3342929278574020f))
* **config:** change default server port from 3000 to 8888 ([a78d2ad](https://github.com/sayanmohsin/arqen/commit/a78d2adb1ea82a1f2735f38b37037cefc25882ef))
* **error:** add timeout/dependency errors and more From impls ([5282102](https://github.com/sayanmohsin/arqen/commit/5282102cb7dec67ddd03a80871ad79a1019a45aa))
* **health:** parallel checks, liveness/readiness probes, HTTP status codes ([85fdfde](https://github.com/sayanmohsin/arqen/commit/85fdfde7b2e605bc8ea6766e05e3317dac66a08f))
* **http:** add auth middleware and Authenticated extractor ([036bc96](https://github.com/sayanmohsin/arqen/commit/036bc96e395c9bb933338f874052d12dd1bae3ba)), closes [#12](https://github.com/sayanmohsin/arqen/issues/12)
* **http:** add builtin_routes for composing built-in routes with custom state ([22cd9da](https://github.com/sayanmohsin/arqen/commit/22cd9da9adf698f461ee78ab45695d687e53d1db)), closes [#15](https://github.com/sayanmohsin/arqen/issues/15)
* **http:** add CORS middleware with permissive defaults ([cdd3fd2](https://github.com/sayanmohsin/arqen/commit/cdd3fd2ecabf244a2744a6ea232ca409b16063a2))
* **http:** add RequireAuth extractor and require_auth_middleware guard ([ff894e3](https://github.com/sayanmohsin/arqen/commit/ff894e3e195465ed890879c992a57cfb4a4daa70)), closes [#20](https://github.com/sayanmohsin/arqen/issues/20)
* **http:** add router composition API for application routes ([3d664f5](https://github.com/sayanmohsin/arqen/commit/3d664f5e73b7ce26c70da6835cd7e53105c50486)), closes [#11](https://github.com/sayanmohsin/arqen/issues/11)
* **http:** wire config values into router (request_timeout, max_body_size) ([c903ada](https://github.com/sayanmohsin/arqen/commit/c903ada71f0b09f9b6b238c13046d4e1412dae70))
* **http:** wire HealthRegistry into /health and /ready endpoints ([3993294](https://github.com/sayanmohsin/arqen/commit/3993294ddaea1d13e9c449df647711dc57ccd6a2)), closes [#13](https://github.com/sayanmohsin/arqen/issues/13)
* **jobs:** metrics, concurrency config, structured logging ([6ad3a95](https://github.com/sayanmohsin/arqen/commit/6ad3a95153c4c3bd4426ced60e1f9ff7afc12d35))
* merge CLI into single arqen package ([05d3b54](https://github.com/sayanmohsin/arqen/commit/05d3b54e37b29deb8ae9338d68a654dd8e0d956a))
* **module:** add explicit module composition and scaffolding ([e7c43f0](https://github.com/sayanmohsin/arqen/commit/e7c43f086dd27c86a6b36a0c25e40d1578db9545))
* **module:** lifecycle hooks, dependencies, health checks ([18b8660](https://github.com/sayanmohsin/arqen/commit/18b86603572ff2381dd38c273aa9335c9f5cffe5))
* **observability:** percentiles, uptime, error rate, by-status ([62fc993](https://github.com/sayanmohsin/arqen/commit/62fc9937758b6a9ff5a704118cf8136dde710ed8))
* **openapi:** add put/delete/patch builders to OpenApiGenerator ([c0b8328](https://github.com/sayanmohsin/arqen/commit/c0b83281682f003e88012f1107ba0db4d5f09ddb)), closes [#14](https://github.com/sayanmohsin/arqen/issues/14)
* **openapi:** proper 3.0 spec, security schemes, Swagger UI ([40ff00d](https://github.com/sayanmohsin/arqen/commit/40ff00d7d2ca92f38be31299720901c9c5ff954f))
* **state:** unify RuntimeInfo into AppState ([6d3d721](https://github.com/sayanmohsin/arqen/commit/6d3d721beea31a43e13dfc7e2702d1b382b40d0a))
* **testutil:** request builders, response readers, fixture helpers ([9b62d38](https://github.com/sayanmohsin/arqen/commit/9b62d38367dab0a43549b112d15d66752039f852))
* **thingd:** add QueryOptions with conjunctive filters and pagination ([89f944e](https://github.com/sayanmohsin/arqen/commit/89f944ef2011df6a9da48fe1e0a34ddfa2d07dc0)), closes [#17](https://github.com/sayanmohsin/arqen/issues/17)


### Bug Fixes

* **auth,validation:** feature-gate axum-dependent modules behind http-server ([4d66382](https://github.com/sayanmohsin/arqen/commit/4d66382772b6fd7e684869edad99b3021d35cc0b))
* **http:** propagate request correlation ID into error responses ([5bdb859](https://github.com/sayanmohsin/arqen/commit/5bdb859a793d31625a7e28b81b14d6c307e1b792)), closes [#16](https://github.com/sayanmohsin/arqen/issues/16)
* synchronize module composition docs and errors ([2783c97](https://github.com/sayanmohsin/arqen/commit/2783c97a9ae776c887cb97a11b0f1dac450997ae))
* **thingd:** add /v1 prefix to HttpThingdBackend for sidecar compatibility ([f9c3fb2](https://github.com/sayanmohsin/arqen/commit/f9c3fb243d8bc347e35629ea92842d42deb2b783))

## [0.3.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.2.0...arqen-v0.3.0) (2026-08-03)


### Features

* **auth:** add pluggable authentication with adapters ([d720a7a](https://github.com/sayanmohsin/arqen/commit/d720a7ae6e1fcc89c31ed2cf89095e62526d15f2))
* **config:** add typed configuration and AppState builder ([8410ec6](https://github.com/sayanmohsin/arqen/commit/8410ec6d65a115adf707779706bb1b0b216693d7))
* **error:** add stable error contracts with correlation IDs ([fce7c54](https://github.com/sayanmohsin/arqen/commit/fce7c54c35d2d179282ec42f6bc69387d21c2bbc))
* **health:** add health and readiness checks ([fb5365d](https://github.com/sayanmohsin/arqen/commit/fb5365d3dfd8318ffb11deb28e6661d544ed5467))
* **module:** add module composition system ([7d4629a](https://github.com/sayanmohsin/arqen/commit/7d4629a46870bfe198a3b05e6dda06a474231496))
* **observability:** add request metrics and monitoring ([2bf5b5b](https://github.com/sayanmohsin/arqen/commit/2bf5b5b19146971b547308937fb62ef5f579cb52))
* **openapi:** add OpenAPI spec generation ([2d5699a](https://github.com/sayanmohsin/arqen/commit/2d5699a94ad141faa19b64476861324d7cce7ac5))
* **testutil:** add testing utilities ([0a694b6](https://github.com/sayanmohsin/arqen/commit/0a694b656feb3a2957f5f235ffdd861c0acb2d9f))
* **validation:** add request validation extractors ([15bb8bc](https://github.com/sayanmohsin/arqen/commit/15bb8bce8b2dd7dc85d784a0e0e2d3586fcaf14c))


### Bug Fixes

* address all audit gaps (critical, high, medium) ([1ab44df](https://github.com/sayanmohsin/arqen/commit/1ab44df82cbde77a730f3ba67ddca4d0479f2621))
* remaining production gaps (CLI, examples, docs) ([47ef934](https://github.com/sayanmohsin/arqen/commit/47ef93447885b79d763ceba0e581771f2a10b18a))

## [0.2.0](https://github.com/sayanmohsin/arqen/compare/arqen-v0.1.1...arqen-v0.2.0) (2026-08-02)


### Features

* add public arqen facade crate ([5ea19ac](https://github.com/sayanmohsin/arqen/commit/5ea19ac5bba666d26b28f44089db0f4772125d44))


### Bug Fixes

* use literal version strings in crate Cargo.toml ([7340693](https://github.com/sayanmohsin/arqen/commit/7340693e9108a2247336234f59e13456d223bbce))
* use literal version strings in crate Cargo.toml for Release Please ([1467a58](https://github.com/sayanmohsin/arqen/commit/1467a58b3398b8a07f45591be5c6340043044f30))
