"""Validate actual CLI output against the vendored JSON and official SARIF schemas."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
import jsonschema

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", type=Path)
args = parser.parse_args()
binary = args.binary.resolve()
root = Path(__file__).resolve().parents[1]
validator = jsonschema.Draft7Validator
cases = [(root / "examples" / "demo", 1)]
with tempfile.TemporaryDirectory() as temporary:
    empty = Path(temporary) / "empty"
    empty.mkdir()
    cases.append((empty, 0))
    invalid = Path(temporary) / "partial"
    invalid.mkdir()
    (invalid / "broken.ts").write_bytes(b"\xff")
    cases.append((invalid, 2))
    for path, expected_exit in cases:
        for format_name, schema_name in [("json", "report-v1.schema.json"), ("sarif", "sarif-schema-2.1.0.json")]:
            result = subprocess.run([str(binary), "scan", str(path), "--format", format_name], capture_output=True, check=False)
            if result.returncode != expected_exit:
                raise RuntimeError(f"Unexpected exit: {result.returncode}; expected {expected_exit}")
            data = json.loads(result.stdout)
            schema = json.loads((root / "tests" / "schemas" / schema_name).read_text(encoding="utf-8-sig"))
            validator.check_schema(schema)
            validator(schema, format_checker=jsonschema.FormatChecker()).validate(data)
            print(f"Validated {format_name}: {path.name} (exit {result.returncode})")
