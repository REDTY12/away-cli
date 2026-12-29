# Scope, research and acceptance

The starting repository contained only `Promt.md`. The agreed release candidate
scope is Milestone 1 infrastructure, P001/P003/P007/P009, structured output,
tests, documentation and release build preparation. Six remaining rules and the
website are excluded from this version.

## Naming and adjacent tools

Checked during implementation on 2026-12-28:

- [littlebearapps/untether](https://github.com/littlebearapps/untether) already uses
  the name for a developer CLI connected to coding agents. This is a relevant
  naming conflict, though its functionality differs. The maintainer subsequently confirmed Untether as the final product name.
- `cargo search untether --limit 5` returned no exact crate result. Search is not
  a reservation or guarantee that publication is possible.
- npm's `https://registry.npmjs.org/untether/latest` returned `Not Found`.
  The existing developer CLI documents a PyPI `untether` package. No registry
  package was claimed, and Cargo publication is disabled in this checkout.
- [pre-commit-hooks](https://github.com/pre-commit/pre-commit-hooks) includes
  case-conflict and illegal-Windows-name checks. These overlap directly with P007.
- [ShellCheck](https://github.com/koalaman/shellcheck) analyzes shell portability
  and script correctness. It is adjacent to the deferred P006, rather than a
  replacement for source-import or local-dependency analysis.
- Language-specific linters/resolvers overlap with parts of P003. No exhaustive
  market survey or uniqueness claim is made.

The intended differentiation is a local, target-aware workflow combining these
specific portability diagnostics across source and manifests without configuring
a separate language linter for each project.

## Dependency verification

APIs were checked against maintained documentation and then compiled/tested with
the exact resolved versions in Cargo.lock:

- [clap derive](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html): subcommands and value enums.
- [ignore](https://docs.rs/ignore/latest/ignore/): GitignoreBuilder parses bounded, prechecked ignore content; filesystem discovery itself uses non-following directory entries. The initial WalkBuilder traversal was replaced during the final audit to prevent implicit reads through linked ignore files.
- [globset](https://docs.rs/globset/latest/globset/): exclusions and scoped suppression patterns.
- [toml](https://docs.rs/toml/latest/toml/fn.from_str.html): typed configuration and structured manifests; current 1.x parser.
- serde/serde_json: typed reports and JSON manifests; anstream: terminal output.

The initial cached TOML 0.5 dependency was replaced with current TOML 1.x. No
parser framework or parallel rule execution is needed for this small rule set.

## Implementation plan and acceptance

1. Establish CLI, typed reports, optional strict configuration and bounded file reads.
2. Implement actual-directory casing resolution and four tested rules.
3. Add deterministic JSON/SARIF, threshold exit codes and schema validation.
4. Run checks, measure representative synthetic scans, prepare native CI archives.
5. Document supported scope and complete the public-launch checklist separately.

Acceptance requires one-command scanning without Git or configuration, useful
positive/negative fixtures, host-independent target selection, actionable evidence,
no source execution/modification/network activity during scans, working ignore
rules, explicit incomplete scans and passing automated checks. Local results are
recorded in `docs/validation.md`; publication additionally requires the native CI
matrix and naming decision in `docs/release.md`.
