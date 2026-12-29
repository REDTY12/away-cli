# Changelog

## 0.1.1 — Away branding migration

- Product Away; package/repository away-cli; executable away.exe.
- Rename untether.toml to away.toml. Rule IDs and configuration syntax are unchanged.
- Updated CLI help, output, SARIF tool name, packaging, notices, documentation and tests.
- Original v0.1.0 audit and release records are preserved as historical evidence.


## 0.1.0 — Unreleased

- Scan repositories with optional configuration, ignore rules and target selection.
- Detect personal absolute paths (P001), relative import casing mismatches (P003),
  incompatible filenames (P007) and external local dependencies (P009).
- Report human-readable diagnostics, versioned JSON and SARIF 2.1.0.
- Provide configurable severity, scoped suppressions and CI exit codes.
- Add fixtures, integration tests, schema validation, benchmark and packaging scripts.

- Final audit: bounded non-following ignore loading, corrected import resolution and manifest source spans, stricter npm dependency validation, literal-vs-URL path handling, case-insensitive secret exclusions, and verified release packaging with notices.

P002, P004, P005, P006, P008 and P010 are deferred. Windows x86_64 ZIP and SHA-256 are published on GitHub Releases. Linux/macOS host binaries and crates.io publication remain deferred.
