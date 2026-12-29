"""Package an already-built, locally tested binary. Does not publish anything."""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import tarfile
import tomllib
import zipfile
from licenses import collect

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--target", required=True, help="Rust target triple")
parser.add_argument("--binary", type=Path, required=True)
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
targets = {
    "x86_64-pc-windows-gnu": ("pe", 0x8664),
    "x86_64-pc-windows-msvc": ("pe", 0x8664),
    "x86_64-unknown-linux-gnu": ("elf", 62),
    "aarch64-unknown-linux-gnu": ("elf", 183),
    "x86_64-apple-darwin": ("macho", 0x01000007),
    "aarch64-apple-darwin": ("macho", 0x0100000C),
}
if args.target not in targets:
    parser.error("invalid target triple")
if not args.binary.is_file() or args.binary.is_symlink():
    parser.error("binary does not exist; build and test it first")
with args.binary.open("rb") as binary:
    header = binary.read(4096)
try:
    if header.startswith(b"MZ"):
        offset = struct.unpack_from("<I", header, 0x3C)[0]
        if header[offset:offset + 4] != b"PE\0\0":
            raise ValueError("bad PE signature")
        actual = ("pe", struct.unpack_from("<H", header, offset + 4)[0])
    elif header.startswith(b"\x7fELF\x02\x01"):
        actual = ("elf", struct.unpack_from("<H", header, 18)[0])
    elif header.startswith(b"\xcf\xfa\xed\xfe"):
        actual = ("macho", struct.unpack_from("<I", header, 4)[0])
    else:
        raise ValueError("unrecognized executable format")
    if actual != targets[args.target]:
        raise ValueError("binary OS/architecture differs from requested target")
except (struct.error, ValueError) as error:
    parser.error(str(error))
try:
    actual_version = subprocess.check_output([str(args.binary.resolve()), "--version"], text=True, timeout=15).strip()
except (OSError, subprocess.SubprocessError) as error:
    parser.error(f"cannot smoke-test native binary: {error}")
if actual_version != f"untether {version}":
    parser.error("binary version differs from Cargo.toml; rebuild before packaging")
destination = root / "target" / "release-artifacts"
destination.mkdir(parents=True, exist_ok=True)
stem = f"untether-{version}-{args.target}"
files = [(args.binary, "untether.exe" if "windows" in args.target else "untether")]
files.extend((root / name, name) for name in ("README.md", "LICENSE", "CHANGELOG.md"))
files.extend((root / name, name) for name in ("SECURITY.md", "CONTRIBUTING.md"))
files.extend((path, f"licenses/{path.name}") for path in collect(root, args.target, destination / "notices"))
build_info = destination / "build-info.json"
with args.binary.open("rb") as binary:
    binary_hash = hashlib.file_digest(binary, "sha256").hexdigest()
build_info.write_text(json.dumps({"version": version, "target": args.target, "binary_sha256": binary_hash,
    "rustc": subprocess.check_output(["rustc", "-vV"], text=True).strip()}, indent=2) + "\n", encoding="utf-8")
files.append((build_info, "build-info.json"))
if "windows" in args.target:
    archive = destination / f"{stem}.zip"
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
        for source, name in files:
            bundle.write(source, f"{stem}/{name}")
else:
    archive = destination / f"{stem}.tar.gz"
    with tarfile.open(archive, "w:gz") as bundle:
        for source, name in files:
            bundle.add(source, arcname=f"{stem}/{name}", recursive=False)
with archive.open("rb") as source:
    checksum = hashlib.file_digest(source, "sha256").hexdigest()
archive.with_suffix(archive.suffix + ".sha256").write_text(f"{checksum}  {archive.name}\n", encoding="ascii")
print(archive)
