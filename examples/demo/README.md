This project intentionally contains portability problems. Do not install dependencies.

Run `away scan examples/demo --target all` from the Away repository.
It should find P001, P003 and P009. P007 Windows-invalid names are covered by
host-independent test cases and by filesystem integration tests on Unix because
Windows cannot create those fixture names.
