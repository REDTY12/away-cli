# Verified website facts

- Product: Away; package/repository: away-cli; source candidate command: away.
- Public repository: https://github.com/REDTY12/away-cli.
- Website responds HTTP 200: https://away-redty12.pages.dev/ (content/release claims need separate website review; no website edits in this task).
- Only public release: v0.1.0. ZIP and SHA links are in docs/release.md; preserve the uppercase `Away` in the published asset name.
- That legacy ZIP contains untether.exe and reports untether 0.1.0; it uses untether.toml. Do not advertise a downloadable away.exe yet.
- Source builds away.exe 0.1.1; install from a checkout with cargo install --path . --locked. No crates.io publication.
- Windows x86_64 host only. Linux/macOS host binaries are deferred. Analysis targets remain selectable on Windows.
- Rules: P001, P003, P007, P009. Supported input and limitations: docs/rules.md.
- Demo: examples/demo and docs/demo.txt. No fake screenshots, benchmarks or universal language claims.
- v0.1.1 binary/download URLs must be added only after actual publication and verification.
