# Untether 0.1.0 — Windows x86_64

Find machine-specific paths, filename casing mismatches, incompatible filenames and external local dependencies before sharing a project.

Includes P001/P003/P007/P009, optional configuration, ignore rules, JSON/SARIF, configurable CI exit codes and secret-safe diagnostic values.

Download the Windows x86_64 ZIP, verify its `.sha256` file, extract and run `untether.exe scan .`. No Rust installation is needed for the prebuilt binary.

Host scope: Windows x86_64 only. Windows 11 was tested locally; the release MSVC build is validated on Windows Server 2022. Older Windows releases are not independently verified. Linux/macOS binaries are deferred. Analysis targets `linux`, `windows`, `macos` and `all` remain available on Windows.

Analysis is conservative and lexical. Dynamic imports, custom aliases, full Unicode filename normalization, manifest includes and hostile concurrent filesystem changes are outside this version. Six additional rules are deferred.

Archives contain dependency licenses and build provenance. Report security issues through the repository's private vulnerability reporting channel.
