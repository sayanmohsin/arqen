# Thingd dependency refresh

The native integration targets Thingd 0.96.0. Default builds keep native
Thingd disabled. Applications can select `thingd-full` or narrower features
and use the matching public Rust API through `arqen::thingd::native::engine`.
See the [integration guide](./thingd-integration.md) for event pages and
shadow recovery.

## Validation

- Run `cargo test -p arqen --all-features --locked` and strict Clippy with
  the platform's LLVM and libclang configured.
- Run the ignored HTTP contract tests with `ARQEN_THINGD_TEST_URL` pointing
  to an isolated Thingd server and `ARQEN_THINGD_AUTH_TOKEN` set when required.
- Run the ignored native shadow test with `ARQEN_TEST_SHADOW_POSTGRES`
  pointing to an isolated PostgreSQL database. Restore uses a fresh directory.
- Check the lightweight dependency graph, independent Cargo projects,
  documentation build, release-doc audit, dependency audits, and full source
  scan before release.

The Rust audit reports unmaintained `chrono` and `basic-toml` advisories.
Track upstream replacements and rerun the audit when dependencies change.
Shadow recovery can lose the unsynchronized tail. Keep independent backups.
