# Find bugs that Windows-only development leaves behind.

**Away** scans source and configuration for machine-specific assumptions before someone else clones your project. It runs locally, without executing your code or uploading it.

- A personal path such as `C:\Users\alex\Desktop\project` (P001).
- `import './Utils'` when the real file is `utils.ts` (P003).
- A dependency such as `file:../private-package` outside the repository (P009).

**Host:** Windows x86_64. Linux/macOS **host binaries are deferred**; `--target linux|windows|macos|all` selects analysis assumptions. **No crates.io publication.**

## Start in 30 seconds

From this source checkout, with stable Rust, Visual C++ build tools and Windows SDK:

```powershell
cargo install --path . --locked
away scan . --target all --fail-on error
```

This builds the **0.1.1 source candidate**, which installs `away.exe` and uses `away.toml`. It is not a published binary release yet. `away rules`, `away explain P003` and `away init` provide rule help and optional configuration.

### Prefer a prebuilt binary?

The only published release is [v0.1.0](https://github.com/REDTY12/away-cli/releases/tag/v0.1.0): [Windows ZIP](https://github.com/REDTY12/away-cli/releases/download/v0.1.0/Away-0.1.0-x86_64-pc-windows-msvc.zip) · [SHA-256](https://github.com/REDTY12/away-cli/releases/download/v0.1.0/Away-0.1.0-x86_64-pc-windows-msvc.zip.sha256).

**Legacy naming:** despite the renamed download, that ZIP contains `untether.exe`, reports `untether 0.1.0` and uses `untether.toml`. Extract it and run `untether.exe scan .`. Its SHA file still names the original lowercase archive; compare the hash rather than blindly passing that filename to a checksum tool. There is currently **no published `away.exe` ZIP**. See [verified release state](docs/release.md) before installing.

## A real scan

`away scan examples/demo --target all --color never` produces three findings and exits 1. Excerpt ([full transcript](docs/demo.txt)):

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

Path/dependency values are redacted; the demo contains fabricated paths, not secrets. A clean scan covers only the supported rules and analyzed files.

## GitHub Actions

Windows runners need Rust and the native build tools. From an Away checkout:

```yaml
steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
  - run: cargo install --path . --locked
  - run: away scan . --target all --fail-on error
  - if: always()
    run: away scan . --format sarif --target all
```

In Away's own checkout, the intentional demo can make the scan exit 1; this is expected. For **your own project**, copy the complete [consumer workflow](examples/portability.yml): it fetches pinned Away source outside the scanned tree, installs it, scans your checkout and saves SARIF. No nonexistent registry package or release tag is needed. The composite [Action](action.yml) is prepared locally and **not released**; see [integrations](docs/integrations.md).

## pre-commit

After installing `away` and [pre-commit](https://pre-commit.com/), copy [this configuration](examples/pre-commit-config.yaml) to `.pre-commit-config.yaml`:

```yaml
repos:
  - repo: local
    hooks:
      - id: away
        name: Away portability scan
        entry: away scan . --target all --fail-on error
        language: system
        pass_filenames: false
        always_run: true
```

Run `pre-commit install`, then `pre-commit run away --all-files`. The hook scans the whole project so casing and dependency checks have full context. A Rust-backed [remote hook definition](.pre-commit-hooks.yaml) is prepared, but do not reference it via an unpublished tag.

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
runs. Publication is a separate manual, explicit-tag workflow that creates a draft for review. JSON uses [schema version 1.0](tests/schemas/report-v1.schema.json);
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

## Migration from Untether (source candidate)

The product is now Away, the repository/package is `away-cli`, and the binary is `away.exe`. Rename `untether.toml` to `away.toml`. Existing rule IDs, JSON schema and configuration syntax are unchanged. Historical audit records retain the old name to preserve their evidence.
