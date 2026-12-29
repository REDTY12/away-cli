# Accurate product data for the separate website

- Product name: Untether (confirmed by the maintainer).
- Headline: It works on your machine. Only yours.
- Description: Detect machine-specific assumptions in your code before they become someone else's problem.
- Scope: local static CLI; no telemetry, accounts, network calls during scans or execution of analyzed code.
- Implemented rules: P001 personal absolute paths, P003 JS/TS import casing,
  P007 incompatible names/collisions, P009 external local dependencies.
- Verified source build: `cargo build --release --locked`; local install:
  `cargo install --path . --locked` from the checkout with a working native toolchain.
- Windows binary: `target/release/untether.exe`; Linux/macOS host binaries are deferred.
- Release host: Windows x86_64. Linux/macOS are future work.
- Actual demonstration: `docs/demo.txt`, generated from `examples/demo`.
- Docs: README.md, docs/rules.md, docs/release.md, SECURITY.md.
- Public release/download URLs: unavailable; nothing has been published.
- Registry installation command: unavailable; do not display `cargo install untether`.

This file supplies content only. No website is built by the CLI project.
