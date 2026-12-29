# Integrations (local preparation)

The complete consumer workflow is examples/portability.yml. It builds public source at a verified commit on Windows, outside the project being scanned. It neither relies on crates.io nor claims a v0.1.1 binary exists. Review/update that source pin deliberately.

The local pre-commit template examples/pre-commit-config.yaml uses an installed away command. Install away first from source and ensure its bin directory is on PATH. The remote .pre-commit-hooks.yaml uses language: rust, builds the checked-out hook source and scans the whole project (pass_filenames: false). This remote definition is not usable until approved files are uploaded; no nonexistent remote tag is advertised.

The root action.yml is a separate, unreleased composite Action. It supports Windows hosts, builds this exact action checkout with Cargo.lock, and preserves scan exit codes. Inputs are passed through environment variables rather than interpolated into shell code. Rust/MSVC build tools are prerequisites. It can be exercised locally in a GitHub workflow with `uses: ./` after checking out this prepared source; do not advertise `REDTY12/away-cli@v0.1.1` until a reviewed action ref exists. Releasing this Action requires explicit owner confirmation.

Example after checking out this prepared source:

```yaml
- uses: ./
  with:
    path: .
    target: all
    fail-on: error
    format: sarif
    report: away.sarif
```

For real projects, warnings may be intentional. Do not silently force successful exit codes; exit 1 means findings meet the threshold, exit 2 means invalid config/execution/incomplete scan. SARIF/JSON stdout contains the report only. Never include secrets in shared reports.

Repository metadata proposals are in docs/github-metadata.json; nothing was applied. Discussions remain disabled. See docs/release.md for manual-only publication and the legacy binary warning.
