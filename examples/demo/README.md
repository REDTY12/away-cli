This project intentionally contains portability problems. Do not install dependencies.

Run `untether scan examples/demo --target all` from the Untether repository.
It should find P001, P003 and P009. P007 Windows-invalid names are covered by
host-independent test cases and by filesystem integration tests on Unix because
Windows cannot create those fixture names.
