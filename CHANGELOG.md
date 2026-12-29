# Changelog

## 0.1.1 — Unreleased source candidate

- Product Away; package/repository away-cli; executable away.exe.
- Configuration name away.toml. Rule IDs, configuration syntax, JSON schema and scan commands remain unchanged.
- Prepare GitHub Actions, pre-commit hooks, issue templates and explicit-tag draft release automation.
- Correct release documentation: no v0.1.1 tag or binary is published yet.

## 0.1.0 — Published legacy Windows release

- Original Untether MVP: P001, P003, P007 and P009; configuration, JSON/SARIF, ignore rules and CI exit codes.
- Published ZIP was subsequently renamed to Away-0.1.0-x86_64-pc-windows-msvc.zip, but still contains untether.exe and uses untether.toml.
- The checksum digest matches; its embedded filename still uses the original untether archive name.
- Linux/macOS host binaries and crates.io publication remain deferred.
