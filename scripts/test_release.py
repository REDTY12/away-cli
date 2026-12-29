"""Exercise native release packaging and reject stale or mislabeled binaries."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import unittest
import zipfile
from verify_archive import verify

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--binary", type=Path, required=True)
parser.add_argument("--target", required=True)
args = parser.parse_args()
binary = args.binary.resolve()
root = Path(__file__).resolve().parents[1]


def package(target, executable, script=root / "scripts/package.py"):
    return subprocess.run([os.sys.executable, str(script), "--target", target, "--binary", str(executable)], capture_output=True, text=True)


class ReleaseTests(unittest.TestCase):
    def test_rejects_empty_or_unknown_target(self):
        for target in ["", "unknown", "../escape"]:
            self.assertEqual(package(target, binary).returncode, 2)

    def test_rejects_wrong_platform(self):
        different = "x86_64-unknown-linux-gnu" if "windows" in args.target else "x86_64-pc-windows-msvc"
        self.assertEqual(package(different, binary).returncode, 2)

    def test_rejects_nonbinary(self):
        with tempfile.TemporaryDirectory() as temporary:
            text = Path(temporary) / "fake"
            text.write_text("not an executable")
            self.assertEqual(package(args.target, text).returncode, 2)

    def test_rejects_stale_version(self):
        with tempfile.TemporaryDirectory() as temporary:
            checkout = Path(temporary)
            scripts = checkout / "scripts"
            scripts.mkdir()
            for name in ["package.py", "licenses.py"]:
                shutil.copyfile(root / "scripts" / name, scripts / name)
            (checkout / "Cargo.toml").write_text('[package]\nversion = "99.0.0"\n')
            self.assertEqual(package(args.target, binary, scripts / "package.py").returncode, 2)

    def test_archive_checksum_notices_provenance_and_smoke(self):
        result = package(args.target, binary)
        self.assertEqual(result.returncode, 0, result.stderr)
        archive = Path(result.stdout.strip())
        import tomllib
        version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
        verify(archive, version, args.target)
        with archive.open("rb") as source:
            digest = hashlib.file_digest(source, "sha256").hexdigest()
        self.assertEqual(archive.with_suffix(archive.suffix + ".sha256").read_text().split()[0], digest)
        with tempfile.TemporaryDirectory() as temporary:
            destination = Path(temporary).resolve()
            if archive.suffix == ".zip":
                with zipfile.ZipFile(archive) as bundle:
                    self.assertTrue(all((destination / p).resolve().is_relative_to(destination) for p in bundle.namelist()))
                    bundle.extractall(destination)
            else:
                with tarfile.open(archive) as bundle:
                    bundle.extractall(destination, filter="data")
            extracted = next(destination.iterdir())
            info = json.loads((extracted / "build-info.json").read_text())
            executable = extracted / ("away.exe" if "windows" in args.target else "away")
            with executable.open("rb") as source:
                self.assertEqual(info["binary_sha256"], hashlib.file_digest(source, "sha256").hexdigest())
            self.assertEqual(info["target"], args.target)
            self.assertGreater((extracted / "licenses/THIRD-PARTY-NOTICES.txt").stat().st_size, 1000)
            self.assertGreater((extracted / "licenses/RUST-STDLIB-NOTICES.html").stat().st_size, 1000)
            version = subprocess.check_output([str(executable), "--version"], text=True).strip()
            self.assertEqual(version, "away " + info["version"])
            scan = subprocess.run([str(executable), "scan", str(root / "examples/demo"), "--format", "json"], capture_output=True)
            self.assertEqual(scan.returncode, 1)
            self.assertEqual(len(json.loads(scan.stdout)["findings"]), 3)

    def test_rejects_bad_checksum_filename(self):
        result = package(args.target, binary)
        self.assertEqual(result.returncode, 0, result.stderr)
        with tempfile.TemporaryDirectory() as temporary:
            archive = Path(result.stdout.strip())
            copy = Path(temporary) / archive.name
            shutil.copyfile(archive, copy)
            copy.with_suffix('.zip.sha256').write_text('0' * 64 + '  incorrect.zip\n')
            import tomllib
            version = tomllib.loads((root / 'Cargo.toml').read_text(encoding='utf-8'))['package']['version']
            with self.assertRaises(ValueError):
                verify(copy, version, args.target)


unittest.main(argv=[os.sys.argv[0]], verbosity=2)
