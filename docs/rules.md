# Rule reference

The CLI's `rules` and `explain <ID>` describe only implemented rules. Severity
represents potential impact; confidence represents the strength of the evidence.
Findings are potential portability problems, not promises of runtime failure.

## P001 — Machine-specific absolute paths

Default: warning, medium confidence, all targets.

Detects quoted path literals under `/home/<user>`, `/Users/<user>`, `/workspace`,
`/projects`, `/development`, and fixed Windows drive paths. Common Windows system
locations and Unix/container paths such as `/usr`, `/etc`, `/app`, `/workspaces`
are exempt. URLs, comments, incomplete strings, interpolated JS templates and
Python f-strings are skipped. Backslash escaping and escaped slashes are recognized.

Remediation: use project-relative paths or a configurable application data path.
Evidence identifies the literal's source range but redacts the value entirely.

Limitations: lexical literals only, no data flow; no UNC-share detection; no
Unicode/hex escape expansion; no unquoted YAML, TOML multiline or Python
triple-quoted strings. The latter are conservatively excluded because docstrings
and examples often use them. A deliberate fixed drive is still a heuristic
warning. Fixture directories are excluded unless explicitly enabled.

## P003 — Filename casing mismatch

Default: error, high confidence, Linux target.

Analyzes relative static ES imports (including side-effect imports), export-from
and literal `require('...')` calls in JS/TS. Actual names are read from directories,
cached per scan and compared component by component. Host existence checks are
not used to infer casing. Exact matches take precedence over a unique ASCII-folded
match. An exact candidate wins over a folded candidate with a different extension; ambiguous matches are skipped and may be reported by P007 instead.

Resolution checks the literal filename, then `.ts`, `.tsx`, `.js`, `.jsx`, `.mts`,
`.cts`, `.mjs`, `.cjs`, `.json`, then `index` with the source extensions. Explicit
`.js`/`.jsx` references also try `.ts`/`.tsx`, `.mjs` tries `.mts`, and `.cjs` tries
`.cts`. Extensions are substituted, not treated as casing errors. The evidence
shows the actual relative target name.

Remediation: match actual spelling of every directory and filename. Rename files
carefully on case-insensitive filesystems, using an intermediate name if needed.

Limitations: no dynamic imports, concatenated requires, aliases, package exports,
custom resolvers, `tsconfig` paths, query/hash suffixes, backslash imports or
non-ASCII case folding. Missing imports are not reported by this rule. Links are
not followed. Linux models a case-sensitive filesystem; macOS case-sensitive
volumes are not modeled separately. The lexer cannot resolve shadowed `require`
bindings or all JavaScript regex/JSX grammar ambiguities.

## P007 — Incompatible filenames

Default: error, high confidence. Windows checks include reserved device names
(`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, superscript variants,
`CONIN$`, `CONOUT$`), forbidden characters, control characters, trailing spaces and
periods. Rules apply to names with extensions as well as directories. Both Windows
and macOS targets report ASCII case-insensitive collisions of discovered paths,
including parent directories. The same logic runs on every host.

Remediation: rename entries to portable names and update their references.
JSON locations are entry-level placeholders at line 1, column 1. SARIF omits the text region for entry-level diagnostics.

Limitations: no Unicode normalization, full Unicode case folding, path-length
limits or per-volume capabilities. Ignores remove entries from this analysis,
so collisions involving ignored entries are not reported. Case-sensitive macOS
volumes may intentionally contain names this default target model flags.

## P009 — Local dependency references

Default: warning, high confidence, all targets.

Checks absolute paths (including foreign Windows syntax), `file:`/`link:` sources,
percent-encoded path components and parent traversal outside the selected root.
Relative dependency paths within a monorepo are accepted, including `../core`
from a nested package. Registry, Git and `workspace:` dependency declarations are
not local path findings. Missing internal dependencies are outside this rule.

| Manifest | Supported declarations |
| --- | --- |
| package.json | dependencies, devDependencies, optionalDependencies, peerDependencies; `file:` and `link:` |
| Cargo.toml | dependencies/dev/build-dependencies, workspace dependencies, target sections, patch/replace paths |
| pyproject.toml | PEP 508 file references in project/optional/group dependencies, Poetry paths and groups, uv source paths |
| requirements.txt | bare relative/absolute paths, `-e`, `--editable`, `name @ file:` references |

Remediation: use registry or pinned Git dependencies, keep workspace packages
inside the repository, or select the monorepo root as the scan root.

Limitations: no variable expansion, includes, pip options beyond those listed,
custom package managers or symlink-target dependency analysis. Home-relative `~/` and drive-relative paths are treated as machine-specific. Percent decoding applies to file URLs, not literal Cargo/Poetry/uv paths.
Manifest values are redacted. JSON and TOML retain parser source spans; requirements use the actual dependency expression range. Invalid JSON dependency structures and malformed JSON/TOML mark the scan incomplete. This is not a full package-manager manifest validator.

## Language compatibility matrix

| Input | P001 | P003 | P007 | P009 |
| --- | --- | --- | --- | --- |
| JS/TS source extensions listed above | Quoted/static literals | Static relative imports | Entry names | — |
| Python `.py` | Single-line quoted literals | — | Entry names | — |
| JSON/TOML/YAML | Quoted literals | — | Entry names | Named supported manifests |
| requirements.txt | — | — | Entry names | Listed static dependency forms |
| Other discovered file types/directories | — | — | Entry names | — |

P002, P004, P005, P006, P008 and P010 are deferred to future versions.
