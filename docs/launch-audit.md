# Read-only launch audit and local preparation

No GitHub writes, metadata edits, pushes, tags or releases were performed for this task.

## Confirmed mismatches

1. README claimed v0.1.1 was released and linked its assets; GitHub lists only v0.1.0 and the v0.1.1 page returns 404.
2. Published ZIP has uppercase Away in its asset name, while docs used lowercase away.
3. The published ZIP contains untether.exe / untether 0.1.0, despite its renamed asset. The local source is away-cli 0.1.1 / away.exe.
4. SHA digest matches, but the SHA file still names the original lowercase untether archive. Actual download was verified before execution.
5. CHANGELOG called v0.1.0 Unreleased, while it is public; website-info linked an away-0.1.0 ZIP that does not exist.
6. README's successful CI link referred to the historical Untether build, not a published Away v0.1.1 release. Build success is not proof of publication.
7. Metadata is public, homepage empty, topics away/cli/python/rust, Discussions disabled. Python parsing support does not make this a Python implementation. Desired metadata is proposed, not applied.
8. CI packages artifacts but had no explicit-tag, human-reviewed release path. Action/hook templates and issue forms were absent.

## Evidence

Public API endpoints: https://api.github.com/repos/REDTY12/away-cli, /releases, /tags and /actions/runs. Snapshot main SHA: 8f4042eecc7444f596a4b4ed9530aa1f19db7ab4. Download/version/demo evidence is preserved in published-release-audit.json. The real published binary returned exit 1 and three findings on examples/demo. Website returned HTTP 200. No source was uploaded during audit; only public content was fetched.

## Scope

Prepare v0.1.1 without claiming it is published. Preserve public v0.1.0 and explain its legacy naming. Only documentation, onboarding, integration and packaging/release checks change. Rule IDs, CLI, schemas and existing configuration behavior are preserved. The pre-existing LICENSE working-tree change is left untouched. Historical audit records are historical, not current download guidance.

## Local validation after preparation

- 46 Rust tests (1 unit + 45 integration), zero failed/ignored; format, strict Clippy and optimized build passed with the documented local GNU/LLVM linker selection.
- Six actual JSON/SARIF reports validated against the schemas.
- Six packaging tests passed, including bad checksum filenames, stale versions, mismatched OS and extracted-binary smoke tests. Archive verification also checks size, member safety, PE x86_64 architecture and build-info binary digest.
- Source installation was exercised with cargo install --path . --locked --offline --root target/launch-audit/install (local toolchain flags only, no source changes).
- pre-commit 4.7.0 validates the manifest/config and an isolated fixture verifies clean exit 0, P003 exit 1 and saved SARIF. No hook was installed in the user's repository.
- Composite Action and issue form YAML parsed; actionlint 1.7.12 accepted CI, manual release and consumer workflow.
- No GitHub workflow was executed for these new files; remote publication remains explicitly unapproved. No analysis implementation, Cargo dependencies, rule IDs or configuration format changed. Existing LICENSE working-tree difference remains untouched.

Manual publication commands and the default-branch workflow prerequisite are in release.md. The new Action and remote hook cannot be referenced remotely until approved files are uploaded. The public legacy ZIP is not presented as an Away 0.1.1 binary.

Final link check: all four external Markdown links in the updated launch documents returned HTTP 200; local Markdown targets exist. Separate API/HTTP checks confirmed the missing v0.1.1 release, the public repository, the existing website and the pinned consumer source commit. No links to a nonexistent v0.1.1 release or lowercase away-0.1.0 asset remain in current launch guidance.
