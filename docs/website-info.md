# Accurate product data for the separate website

- Product name: Untether (confirmed by the maintainer).
- Headline: It works on your machine. Only yours.
- Description: Detect machine-specific assumptions in your code before they become someone else's problem.
- Scope: local static CLI; no telemetry, accounts, network calls during scans or execution of analyzed code.
- Implemented rules: P001 personal absolute paths, P003 JS/TS import casing,
  P007 incompatible names/collisions, P009 external local dependencies.
- Verified source build: `cargo build --release --locked`; local install:
  `cargo install --path . --locked` from the checkout with a working native toolchain.
- Published Windows binary: MSVC x86_64 with static CRT. Linux/macOS host binaries are deferred.
- Release host: Windows x86_64. Linux/macOS are future work.
- Actual demonstration: `docs/demo.txt`, generated from `examples/demo`.
- Docs: README.md, docs/rules.md, docs/release.md, SECURITY.md.
- Public Windows release: https://github.com/REDTY12/untether-cli/releases/tag/v0.1.0; direct ZIP: https://github.com/REDTY12/untether-cli/releases/download/v0.1.0/untether-0.1.0-x86_64-pc-windows-msvc.zip.
- Registry installation command: unavailable; do not display `cargo install untether`.

This file supplies content only. No website is built by the CLI project.
