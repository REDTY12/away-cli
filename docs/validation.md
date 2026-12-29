# Local validation record

Host: Windows 11 x86_64, stable Rust 1.100.1, GNU target. The supplied local GNU
linking setup generated crashing test executables. Checks passed when using an
official LLVM dlltool and the Rust toolchain's bundled LLD, without changing
system-wide tools. `scripts/check.ps1 -LlvmDlltool <path>` reproduces the selection.
The LLVM download was checked against the GitHub release asset's SHA-256 digest.

Successful final local checks:

- `cargo fmt --all -- --check`.
- `cargo clippy --locked --all-targets --all-features -- -D warnings`.
- `cargo test --locked --all-features`: 1 unit test plus 45 integration tests;
  46 passed, zero failed, zero ignored.
- `cargo build --locked --release`: successful optimized Windows GNU executable.
- JSON 1.0 and SARIF 2.1.0 schema validation: six actual reports, covering findings
  (exit 1), empty/clean (exit 0) and incomplete input (exit 2) in each format.
- Actual demonstration: three findings from `examples/demo`, exit 1.
- Synthetic 1,010/10,100-file warm-cache benchmark: see `performance.md` and raw data.

The Windows junction test creates an external directory link and a loop and
verifies that neither is followed. Junction creation is prohibited in the local
Codex sandbox, so the final test run used an approved execution outside it. All
fixtures lived in test-owned temporary directories; no test was silently skipped.

Unix-specific integration tests cover invalid entry names, filesystem collisions,
broken/external symlinks, loops and permission errors. They are configured for
native CI but have **not** been run locally. Case-collision grouping and Windows
reserved-name logic are tested independently of host filesystem capabilities.

No native Linux or macOS build/run result is claimed. The GitHub CI matrix is
prepared but has not been executed because this local checkout is not connected
to a published remote workflow. Minimum OS versions beyond this host remain
unverified. Public release readiness is gated by `release.md`.

Final audit: see `audit.md`. Five native packaging regression tests also pass; actionlint 1.7.12 accepts the workflow. The archive includes target dependency notices, Rust standard-library notices and build provenance.

Post-audit Windows-first publication: the MSVC CI run https://github.com/REDTY12/untether-cli/actions/runs/52550838290 passed all checks and supplied the published release assets. The Windows-only v0.1.0 release is https://github.com/REDTY12/untether-cli/releases/tag/v0.1.0. Earlier statements about pending MSVC/publication are historical.
