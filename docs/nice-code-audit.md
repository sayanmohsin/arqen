# Nice Code audit

Arqen runs [Nice Code](https://github.com/sayanmohsin/nice-code) through
`scripts/check-nice-code.sh`. The wrapper and CI use the same pinned release;
`NICE_CODE_DIR` can select a local checkout for development.

The full `v0.4.1` scan on 2026-12-05 reported PASS with no findings or blocked
checks. Review findings are advisory; critical findings and failed native
checks remain actionable in CI. Exceptions in `.nice-code.json` document the
two intentional output and metadata cases.

Nice Code 0.4 adds security guidance and release safeguards, while 0.3.3
hardens scans. Arqen runs a full scan in CI with review findings included;
baselines and new-only filtering are unnecessary for the current clean scan.

The optional `oenv` feature uses the published `open-envault` 0.4.1 release.
Its updated cryptography dependencies resolve RUSTSEC-2026-0387 and
RUSTSEC-2026-0620. The Rust dependency audit reports no vulnerabilities;
it still reports unmaintained `chrono` and `basic-toml` dependencies.
