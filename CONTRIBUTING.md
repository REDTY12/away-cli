# Contributing

Use stable Rust with a working native linker. From the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --locked --release
```

On Windows, prefer the MSVC Rust toolchain with the Visual C++ build tools and
Windows SDK. For a GNU installation with a broken/old import-library tool or
linker, use a verified LLVM dlltool and the bundled Rust LLD:

```powershell
./scripts/check.ps1 -LlvmDlltool path/to/llvm-dlltool.exe
```

This selects tools for that process only. The script does not install or download
anything. On ordinary installations, `./scripts/check.ps1` runs the standard checks.

For schema checks, Python 3.11+ is needed only for development:

```sh
python -m pip install jsonschema==4.26.0
python scripts/validate_reports.py target/release/untether
```

Use `untether.exe` on Windows. The official SARIF schema is vendored in
`tests/schemas` for offline validation; see `tests/schemas/README.md` for its source.

Each rule change needs a real failing example, a valid non-problem, edge cases and
an explanation of limitations. Prefer conservative analysis over speculative
findings. Keep rule IDs stable, keep evidence free of secrets, and update the
language matrix when behavior changes. Unit tests for invalid Windows names are
host-independent; Unix-only tests create names Windows cannot represent and test
permissions and symlinks. Those run in CI, not on Windows.

Traversal, lexical analysis, filesystem resolution, rules and output have separate
modules. Avoid adding parser frameworks or concurrency without measured benefit.

Native packaging checks (Python 3.12+; Rust `rust-docs` component supplies standard-library notices):

```sh
python scripts/test_release.py --target x86_64-pc-windows-gnu --binary target/release/untether.exe
```

Use the actual native target/binary on other hosts. Packaging verifies the executable format, architecture and version, and collects locked non-development dependency license files.
