# Release state and manual publication

## Verified public state

Read-only GitHub audit: the repository is public; only tag/release `v0.1.0` exists. The `v0.1.1` release page returns HTTP 404. See [audit evidence](launch-audit.md).

Published [v0.1.0](https://github.com/REDTY12/away-cli/releases/tag/v0.1.0) assets:

- [Away-0.1.0-x86_64-pc-windows-msvc.zip](https://github.com/REDTY12/away-cli/releases/download/v0.1.0/Away-0.1.0-x86_64-pc-windows-msvc.zip), 1,265,546 bytes.
- [Away-0.1.0-x86_64-pc-windows-msvc.zip.sha256](https://github.com/REDTY12/away-cli/releases/download/v0.1.0/Away-0.1.0-x86_64-pc-windows-msvc.zip.sha256).

The ZIP contains `untether.exe`, not `away.exe`, and reports `untether 0.1.0`. It uses `untether.toml`. The checksum digest matches the downloaded ZIP, but its filename column is the original `untether-0.1.0-x86_64-pc-windows-msvc.zip`. Do not rename the executable and imply that it becomes the new Away version.

The current source builds `away 0.1.1`, executable `away.exe`, with `away.toml`. This is an **unreleased candidate**. Rule IDs and config syntax are unchanged. Existing legacy users can keep the v0.1.0 binary/config; source users must deliberately rename config when migrating. No new analysis rules are part of launch preparation.

## Prepared automation (not uploaded or executed remotely)

`ci.yml` tests/builds/packages Windows x86_64 on push/PR/manual invocation and cannot publish releases. `release.yml` is a separate workflow with **only workflow_dispatch**, requiring an explicit unused tag exactly matching Cargo.toml. It runs native CI, downloads its artifact, verifies ZIP size/name, SHA digest and filename, PE x86_64 architecture, binary provenance and package smoke tests, then creates a **draft**. A human must inspect and publish that draft. Nothing is published by ordinary pushes.

The candidate asset names will be `away-0.1.1-x86_64-pc-windows-msvc.zip` and the same name plus `.sha256`; these are planned names, not working download links. Archives contain notices and build-info. Tests include `--version` and `scan examples/demo` after extraction. Windows MSVC release uses static CRT. Linux/macOS host support and crates.io remain deferred. The new composite Action is also unreleased.

## Manual commands after approving the local diff

Do not run these until the owner explicitly approves uploading the changes. First create a local commit containing only the reviewed launch files; do not stage the pre-existing LICENSE change or use git add . blindly. First push a reviewed branch, review/merge it into main, and only then dispatch the workflow on main. The workflow packages exactly that run's commit.

```powershell
git push origin HEAD:launch-readiness
# Review and merge launch-readiness into main before the next command.
gh workflow run release.yml --repo REDTY12/away-cli --ref main -f tag=v0.1.1
gh run list --repo REDTY12/away-cli --workflow release.yml
```

After the run succeeds, inspect the draft asset names, checksum, binary version, notes and CI evidence. Only then:

```powershell
gh release edit v0.1.1 --repo REDTY12/away-cli --draft=false
```

Update README/download links to the actual v0.1.1 assets only after public download verification. Do not overwrite or delete v0.1.0. Signing, older Windows compatibility, registry publication and non-Windows host binaries are not claimed. A new workflow must first exist on the default branch before workflow_dispatch can be invoked; review/merge the approved launch-readiness branch before the command above.
