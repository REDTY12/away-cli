# It works on your machine. Only yours.

Away detects machine-specific assumptions in your code before they become someone else's problem.

Scan local source code for personal paths, import casing mistakes, Windows-incompatible
names and dependencies on files outside the project. Choose a target OS independently
of the computer running the scan. No accounts, telemetry, network calls or code execution.

**Status:** [Away 0.1.1 is released](https://github.com/REDTY12/away-cli/releases/tag/v0.1.1) for Windows x86_64. Linux and macOS host binaries are deferred. Target-platform analysis remains available on Windows.

## Windows download

[Download Windows x86_64 ZIP](https://github.com/REDTY12/away-cli/releases/download/v0.1.1/away-0.1.1-x86_64-pc-windows-msvc.zip) and verify the adjacent [SHA-256 file](https://github.com/REDTY12/away-cli/releases/download/v0.1.1/away-0.1.1-x86_64-pc-windows-msvc.zip.sha256). Extract and run `away.exe scan .`; Rust and Visual C++ Redistributable are not required. The executable uses static CRT and Windows system DLLs. See [the successful Windows native CI](https://github.com/REDTY12/away-cli/actions/runs/52550838290).

## Install from source

Requires stable Rust and a working native linker. From this checkout:

```sh
cargo install --path . --locked
away --version
```

Alternatively, `cargo build --release --locked` creates `target/release/away`
(`away.exe` on Windows). Windows MSVC builds need Visual C++ build tools and
the Windows SDK. See [contributing](CONTRIBUTING.md) for a GNU/LLVM fallback.
Crates.io publication is deferred. Use the Windows download above or install from this checkout.

## Quick start

```sh
away scan .
away scan ./project --target linux
away scan . --target windows --fail-on error
away scan . --format json
away scan . --format sarif
away rules
away explain P003
away init
```

Running `away` without a subcommand scans the current directory. Targets are
`linux`, `windows`, `macos` or `all` (the default). Output is deterministic and paths
are relative to the selected root. ANSI color is detected automatically; `NO_COLOR`
or `--color never` disables it. `--quiet` hides summaries, `--verbose` sends scan
details to stderr. Machine-readable stdout contains only the report.

Real output from `away scan examples/demo --target all --color never`
(excerpt; the [complete transcript](docs/demo.txt) is generated
from the included fixture):

```text
P003 error: Import filename casing mismatch
  src/main.ts:1:23
  Import casing differs from src/utils.ts
  Fix: Match the spelling and casing of every directory and filename in the import.

P001 warning: Machine-specific absolute path
  src/main.ts:2:23
  Machine-specific absolute path literal (value redacted).
  Fix: Resolve paths relative to the project, or accept a configurable data directory.

3 files scanned; 3 potential portability issues.
```

## Implemented rules and languages

| Rule | Checks | Default | Targets | Supported input |
| --- | --- | --- | --- | --- |
| P001 | Personal absolute path literals | Warning, medium confidence | All | JS/TS, Python, quoted JSON/TOML/YAML values |
| P003 | Relative import filename and directory casing | Error, high confidence | Linux | JS/TS static imports, export-from, literal `require()` |
| P007 | Invalid Windows names; case collisions | Error, high confidence | Windows; macOS for collisions | All discovered file and directory names |
| P009 | Absolute or external local dependencies | Warning, high confidence | All | package.json, Cargo.toml, pyproject.toml, requirements.txt |

P003 resolves common JS/TS extensions, `.js` references to TypeScript sources and
directory index files. It compares actual directory entry names on every host.
The Linux target models a case-sensitive filesystem; macOS and Windows volumes
can have different filesystem settings. See [rule details](docs/rules.md) for exact
resolution behavior, the compatibility matrix and limitations.

P002, P004, P005, P006, P008 and P010 are deferred. Source languages outside this
matrix are not analyzed. Filename checks still apply to discovered entries.

## Configuration and scan boundaries

Configuration is optional. `away init` creates `away.toml` without
overwriting an existing file:

```toml
[scan]
targets = ["linux", "windows", "macos"]
exclude = ["vendor/**"]
max_file_size = 1048576

[rules]
P001 = "warning"
P003 = "error"
P007 = "error"
P009 = "warning"

[[suppress]]
rule = "P001"
path = "src/platform/windows.ts"
```

Rule values are `error`, `warning`, `info` or `off`. Unknown keys, IDs and values
are rejected. `--target`, `--max-file-size`, repeated `--exclude` and
`--no-default-excludes` override or extend configuration. Suppression paths use
glob patterns relative to the scan root. See [the complete example](examples/away.toml).

Scans honor nested `.gitignore` and `.ignore` even without a Git repository, and
skip dependency/build directories and `fixtures`/`__fixtures__` by default. Global
and parent ignore files are deliberately excluded for reproducibility. Symlinks,
binary files, unsupported types and secret-bearing environment/key files are
skipped. Secret file contents are never enabled in this release. Excluded entry
counts describe entries visited by the filter, not descendants of pruned directories;
ignored entries are counted separately as `ignored_entries`. Ignore files are read with a 1 MiB limit; links, invalid UTF-8 and read errors make the scan incomplete. See [security](SECURITY.md).

## CI and exit codes

| Code | Meaning |
| --- | --- |
| 0 | Scan complete; no finding meets `--fail-on` |
| 1 | At least one finding meets `--fail-on` (default: warning) |
| 2 | Invalid configuration, execution error or incomplete scan |

Unreadable files, invalid UTF-8, malformed supported manifests and files above the
size limit produce incomplete scans. Intentional ignores, unsupported types,
binary files and symlinks are expected exclusions. Exit 2 takes precedence over
findings. Raise the size limit or explicitly exclude files when appropriate.

After installing a locally built binary, a CI step is simply:

```sh
away scan . --target all --fail-on error
```

The repository's [CI workflow](.github/workflows/ci.yml) builds, tests and packages
on Windows x86_64. It uploads archives and SHA-256 checksums on manual
runs and never publishes a release. JSON uses [schema version 1.0](tests/schemas/report-v1.schema.json);
SARIF 2.1.0 is validated against the official OASIS schema. See
[development checks](CONTRIBUTING.md) for schema validation commands.

## Platforms, limitations and release status

The first release supports Windows x86_64. The local GNU build was tested on Windows 11; CI validates the MSVC build on Windows Server 2022. Older Windows versions have not been independently tested. Linux/macOS host support is deferred. Analysis targets remain independent of the host.

Analysis is lexical and conservative, not a complete language parser or runtime
simulation. There is no data flow, alias/framework resolution, dynamic import
analysis, Unicode case normalization or filesystem length-limit analysis. P001
does not analyze unquoted YAML, Python triple-quoted strings or computed paths.
P009 accepts relative dependencies inside the selected monorepo root. It does not
expand variables or follow manifest includes. Diagnostic path values are redacted.
A clean scan means no supported rule found an issue in the analyzed scope.

Measured performance and reproduction commands are in [benchmarks](docs/performance.md).
See [contributing](CONTRIBUTING.md), [security](SECURITY.md), [changelog](CHANGELOG.md)
and the [MIT license](LICENSE).

## Migration from Untether

The product is now Away, the repository/package is `away-cli`, and the binary is `away.exe`. Rename `untether.toml` to `away.toml`. Existing rule IDs, JSON schema and configuration syntax are unchanged. Historical audit records retain the old name to preserve their evidence.
