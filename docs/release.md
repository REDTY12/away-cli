# Windows-first release

Product name: Untether, confirmed by the maintainer. Initial release: 0.1.0, Windows x86_64 only. Linux and macOS host binaries are deferred and do not block this release. Target-platform analysis remains available on Windows.

CLI repository: https://github.com/REDTY12/untether-cli. The separate website remains in its existing private repository and is not modified or disclosed by this release.

The native Windows MSVC job must pass format, Clippy, tests, release build, report schema validation and five packaging tests before its ZIP/checksum are uploaded to GitHub Releases. Local Windows GNU validation is recorded in validation.md.

Packaging includes dependency/Rust notices and build-info and verifies executable format, architecture and version. Bit-for-bit archive reproducibility is not claimed. Current tested host baseline is Windows 11 locally and Windows Server 2022 in CI once successful; older Windows versions are not independently verified.

Crates.io publication remains deferred (`publish = false`). The registry command `cargo install untether` is not advertised. From the repository root, source installation is `cargo install --path . --locked`.

The maintainer has authorized the Windows public release. The remaining operational gates are a successful Windows native workflow, private vulnerability reporting and publishing the exact verified ZIP/checksum. Release status and download links are updated only after those operations succeed.
