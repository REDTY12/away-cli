> Windows-first release follow-up: B1–B4 are closed for the agreed Windows-only v0.1.0 release. See [publication evidence](release.md#publication-completed). The original broader audit below remains a historical record.

> Maintainer decision after this audit: the product name is Untether and the initial public release is Windows x86_64 only. B1 is resolved; B2 is narrowed to the Windows native job. The original five-platform gate below is historical. See release.md for current status.

# Final MVP audit

Audit snapshot: 2026-12-28 UTC. Verdict: the corrected Windows GNU release
candidate passes local checks. A public release claiming all five host targets
is **not yet cleared**. No release or package was published.

## Confirmed defects corrected

| Area | Defect | Correction/evidence |
| --- | --- | --- |
| Ignore loading | WalkBuilder could implicitly read linked ignore files; ignore input was not size-bounded | Explicit non-following discovery, bounded regular-file loading, GitignoreBuilder patterns; invalid input marks the scan incomplete |
| Privacy | Uppercase env-like filenames escaped the secret-name filter | ASCII case-insensitive exclusions, including `.ENV.LOCAL.json` regression |
| Configuration | Content read after metadata was unbounded; direct library calls could bypass validation | Bounded read and validation at the scan API boundary |
| P003 | Dotted directory names did not try index modules; imported binding `from` prematurely ended parsing | Directory-index candidates and brace-aware import clause detection |
| P003 | A folded `.ts` candidate could override a valid exact `.js` candidate | Prefer an exact candidate; use folded matches as conservative fallback |
| P009 | Structurally invalid npm declarations silently looked clean | Validate object/dependency-string structure and report incomplete scans |
| P009 | Literal Cargo paths were percent-decoded; arbitrary tool tables could be mistaken for Cargo dependencies | Decode file URLs only; explicit Cargo dependency scopes |
| P009 | Compact requirements URLs and home-relative dependencies were missed | Accept compact `name@file:` and flag home-/drive-relative machine paths |
| Locations | Repeated values or earlier examples received incorrect P009 coordinates | Borrowed JSON RawValue spans, TOML DeTable spans and requirements expression offsets |
| Lexing | TOML/YAML single-quoted trailing backslashes were treated as escapes | Distinct source syntaxes and literal single-quote handling |
| Unix reporting | Backslashes in actual filenames were rewritten as separators | Normalize path components without rewriting filename characters |
| SARIF | Filename findings carried fictitious text regions | Entry locations omit the SARIF region |
| Distribution | Arbitrary/stale binaries could be mislabeled, notices/provenance were absent | Check native format/architecture/version; include dependency and Rust notices, build-info and checksum; five packaging regression tests |
| CI | Actions used movable version tags; build target was implicit | Verified commit SHA pins and explicit target triples; actionlint accepts workflow |

The first eight Windows audit regressions were run before implementation and all
failed, then passed after correction. The final Windows run has 46 Rust tests
(1 unit + 45 integration), zero failed/ignored, plus five successful packaging
tests. Unix-only tests are prepared, not counted as locally passed.

## Verification

- Format, Clippy with warnings denied, all-feature tests and optimized build pass
  using the documented local GNU/LLVM linker workaround.
- Six actual JSON/SARIF reports validate against the versioned report schema and
  official OASIS SARIF schema: finding, empty and incomplete cases.
- Actionlint 1.7.12 accepts `.github/workflows/ci.yml`.
- Packaging rejects unknown targets, non-binaries, wrong platforms and stale
  versions; an extracted archive passes version and real-demo smoke checks.
- OSV querybatch checked all 63 registry package versions in Cargo.lock and
  returned no known vulnerabilities. Only names/versions were transmitted. This
  is a database snapshot, not proof of vulnerability absence. See
  [OSV API](https://google.github.io/osv.dev/api/) and `audit-dependencies.json`.
- Fresh warm-cache benchmark: 1,010 files median 0.125403 s, 10,100 files median
  1.192862 s; peak working sets 6,283,264 and 13,918,208 bytes. Raw samples are in
  `benchmark-results.json`. There is no cross-platform performance claim.

## Remaining release blockers

| ID | Blocks | Required evidence/action |
| --- | --- | --- |
| B1 | Permanent branding/public package identity | Maintainer decides whether to retain or replace the provisional name after the reported relevant CLI conflict; confirm the intended repository/package identity. This is a naming decision, not a claim that the name is legally unusable. |
| B2 | Release claiming all five host platforms | Connect this checkout to the intended remote and run all five native CI jobs: Windows MSVC, Linux x64/ARM64, macOS Intel/ARM64. Require passing Unix-only filesystem tests, native packaging/notices checks, extracted-binary smoke tests and checksums. Only Windows GNU is verified locally. Record actual tested OS baselines; older OS/glibc compatibility is unverified. |
| B3 | Public security support | Configure a real private vulnerability-reporting channel and replace the conditional security-reporting instructions with the confirmed route. No such channel is verified from this local checkout. |
| B4 | Publication itself | Maintainer approves the final version, notes and exact tested asset set. Then publish those assets and add the real download URLs. Approval to audit does not authorize publication. |

For **crates.io publication specifically**, `publish = false` is intentional and
must be changed after B1; confirm crate ownership, add final repository metadata,
run `cargo package` verification and approve publishing. These steps do not block
an independently approved GitHub binary release. No working registry installation
command is claimed today.

No additional confirmed Windows correctness failure remains in the cases audited.
That statement does not clear the unexecuted native matrix or guarantee absence
of undiscovered bugs. No network-dependent deployment or publication was attempted.

## Accepted scope limitations, not additional MVP blockers

P002/P004/P005/P006/P008/P010 remain deferred. Analysis is lexical, with no full
JS/Python parser, data flow, alias/framework resolver or dynamic import support.
P003 assumes unshadowed static require/import semantics and a Linux case-sensitive
target model. P007 uses ASCII folding, without Unicode normalization or path-length
analysis. P009 does not expand environment variables, follow manifest includes or
analyze symlink dependency targets; it is not a full manifest validator.

Unquoted YAML, multiline TOML/Python strings and encoded Unicode/hex path literals
remain outside P001. Arbitrary secrets in filenames remain visible as paths.
Unsupported/binary files, ignored directories and links are outside content
analysis. Fatal configuration/path errors can return exit 2 with stderr and no
machine report; partial scans produce an incomplete report with exit 2.

There is no protection against a hostile process replacing paths during a scan,
no bounded total-repository memory guarantee independent of entry count, and no
bit-for-bit archive reproducibility claim. These boundaries are documented in
the README, rule reference and security policy. The website is outside this task.
