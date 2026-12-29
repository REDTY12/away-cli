# Windows-first release

Product name: Untether, confirmed by the maintainer. Initial release: 0.1.0, Windows x86_64 only. Linux and macOS host binaries are deferred and do not block this release. Target-platform analysis remains available on Windows.

CLI repository: https://github.com/REDTY12/untether-cli. The separate website remains in its existing private repository and is not modified or disclosed by this release.

The native Windows MSVC job must pass format, Clippy, tests, release build, report schema validation and five packaging tests before its ZIP/checksum are uploaded to GitHub Releases. Local Windows GNU validation is recorded in validation.md.

Packaging includes dependency/Rust notices and build-info and verifies executable format, architecture and version. Bit-for-bit archive reproducibility is not claimed. Current tested host baseline is Windows 11 locally and Windows Server 2022 in CI once successful; older Windows versions are not independently verified.

Crates.io publication remains deferred (`publish = false`). The registry command `cargo install untether` is not advertised. From the repository root, source installation is `cargo install --path . --locked`.

The maintainer has authorized the Windows public release. Those operational gates are complete; the evidence is recorded below.

## Publication completed

Windows-only v0.1.0 is published: https://github.com/REDTY12/untether-cli/releases/tag/v0.1.0

Native Windows MSVC validation and packaging passed: https://github.com/REDTY12/untether-cli/actions/runs/52550838290

Released commit: `f11f6dde7899080a0cbe077b9b909f8d814353f0`. Includes the Windows short-temporary-path test correction and static CRT release build. All 46 Rust tests, report schemas and five packaging tests passed on Windows Server 2022. Private vulnerability reporting is enabled.

The published ZIP was downloaded without authentication, its checksum verified and its extracted executable tested on Windows 11 with system-only PATH. Its DLL imports are Windows system libraries; it does not depend on vcruntime/MSVCP/libgcc DLLs. Naming, Windows-native verification, the private reporting channel and authorization/publication gates for this Windows release are closed. Cross-platform host support and crates.io remain future work.
