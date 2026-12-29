# Away Windows-first release

Product: Away. Repository/package: away-cli. Binary: away.exe. Configuration: away.toml. Release 0.1.1 rebrands the previously published Untether MVP without adding the v0.2 feature work.

Windows x86_64 is the only supported release host. Linux/macOS are deferred. The Windows MSVC release uses static CRT, includes license notices and is gated by native tests, schemas, archive checks and smoke tests.

Rename an existing untether.toml to away.toml. Rule IDs and configuration syntax remain unchanged. Historical audit documents preserve the name and evidence of the original release.

Crate `away` belongs to another project. This package is named `away-cli`; registry publication remains disabled. Source installation: cargo install --path . --locked.

Windows release publication status is updated after native CI succeeds. The existing v0.1.0 release remains available through GitHub redirects for previous users.
