# Measured scan performance

Local measurement: Windows 11 x86_64 (build 26200), AMD64 Family 25 Model 97,
stable Rust 1.100.1, optimized GNU build linked with Rust LLD and LLVM dlltool.
See [raw samples](benchmark-results.json) for exact system information.

| Files scanned | Total source bytes | Median wall time | Peak working set |
| --- | --- | --- | --- |
| 1,010 | 70,260 | 0.125 s | 5.99 MiB |
| 10,100 | 702,600 | 1.193 s | 13.27 MiB |

Five measured process launches per case, following one unmeasured warm-cache run.
Every module has a valid relative import, exercising P003 directory resolution;
all four rules are enabled with `--target all`. There are 100 modules per directory
and one shared utility per directory. Fixture creation and compilation are excluded.
The measurement includes process launch and JSON serialization. Memory is the
maximum Windows `PeakWorkingSetSize` among measured child processes, queried by
`GetProcessMemoryInfo`; the Python harness is not included.

These are synthetic small-file repositories on one machine, not universal targets
or comparative claims. Cold disk caches, antivirus, repository layout, large files
and findings can change results substantially. No Linux/macOS performance is claimed.

Reproduce after building the release executable:

```sh
python scripts/benchmark.py target/release/untether.exe --sizes 1000 10000 --runs 5 --output docs/benchmark-results.json
```

Use the extensionless binary on Unix. On Unix the harness reports the maximum
child-process resident-set high-water mark supplied by `getrusage`; it may include
earlier benchmark runs, rather than a separate high-water mark for each process.
Repository traversal and resolution caches scale with discovered entries;
source files are read one at a time with a configurable size limit. Parallel
scanning is deferred pending evidence that it benefits real workloads.
