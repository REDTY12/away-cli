`report-v1.schema.json` describes Untether JSON schema version `1.0`. Coordinates
are one-based Unicode code-point columns; end positions are exclusive.

`sarif-schema-2.1.0.json` is the unmodified official OASIS SARIF 2.1.0 schema:
https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/schemas/sarif-schema-2.1.0.json

Retrieved for offline conformance testing. The external schema retains its OASIS
provenance and is not authored by Untether. The source specification and notices:
https://docs.oasis-open.org/sarif/sarif/v2.1.0/os/sarif-v2.1.0-os.html

Run `python scripts/validate_reports.py <binary>` to validate findings, clean and
incomplete scans in both formats. No network access is needed for validation.
