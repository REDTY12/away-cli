# Security

Scans read local files. They do not use the network, execute analyzed code, install
dependencies, invoke Git, run hooks or modify the scanned project. `init` is the
only CLI command that writes project configuration, using exclusive creation.

By default `.env`, `.env.*` (except `.env.example`, `.env.sample`, `.env.template`),
`*.env`, `*.pem` and `*.key` are excluded before content is read (ASCII case-insensitive names). There is no option
to enable reading secret-bearing files in this release. Secrets can still appear
in arbitrary source files: path/dependency diagnostic values are redacted; full
source lines and manifest parser excerpts are never emitted. Reported filenames
and actual import target names remain visible. Review reports before sharing them.

Terminal control characters in untrusted paths and errors are escaped. JSON and
SARIF use JSON escaping; SARIF file URIs are percent-encoded. Symlinks and junctions
are not followed by discovery or import resolution, apart from an explicitly
selected scan root. Configuration and ignore-file symlinks are rejected. Ignore files are limited to 1 MiB, loaded without following links and parsed with `GitignoreBuilder`; invalid or unreadable ignores mark the scan incomplete. File content reads have
a size limit, and malformed manifests make the scan incomplete. Directory names,
diagnostics and resolver caches use memory proportional to repository size.

The scanner is not an OS sandbox and does not lock the filesystem. Do not scan a
tree being changed by an untrusted process: path replacement races are outside
the protection offered by this version. Parsing and static analysis are limited
to the documented language matrix; a clean scan is not a security or portability
guarantee.

Report vulnerabilities privately through GitHub:
https://github.com/REDTY12/untether-cli/security/advisories/new

Do not include secrets in public issues. This route uses GitHub private vulnerability reporting, which is enabled as part of release setup. Only 0.1.x on Windows x86_64 is in the current support scope.
