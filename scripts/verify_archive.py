"""Verify a newly built Away Windows ZIP and its matching checksum; no extraction or execution."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import stat
import struct
import zipfile


def verify(archive: Path, version: str, target: str):
    expected_name = f"away-{version}-{target}.zip"
    if target not in ("x86_64-pc-windows-msvc", "x86_64-pc-windows-gnu") or archive.name != expected_name:
        raise ValueError("unexpected archive name or target")
    if not 0 < archive.stat().st_size <= 64 * 1024 * 1024:
        raise ValueError("archive size outside allowed bounds")
    checksum = archive.with_suffix(".zip.sha256").read_text(encoding="ascii").split()
    with archive.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    if len(checksum) != 2 or checksum != [digest, expected_name]:
        raise ValueError("checksum digest or filename mismatch")
    prefix = f"away-{version}-{target}/"
    with zipfile.ZipFile(archive) as bundle:
        members = bundle.infolist()
        if len(members) > 2000 or sum(m.file_size for m in members) > 128 * 1024 * 1024:
            raise ValueError("archive contents exceed limits")
        names = [m.filename for m in members]
        if len(names) != len(set(names)):
            raise ValueError("duplicate archive members")
        for member in members:
            name = member.filename
            if not name.startswith(prefix) or '\\' in name or ':' in name or '..' in PurePosixPath(name).parts or stat.S_ISLNK(member.external_attr >> 16):
                raise ValueError("unsafe archive member")
        binary = bundle.read(prefix + "away.exe")
        info = json.loads(bundle.read(prefix + "build-info.json"))
        if info["version"] != version or info["target"] != target or info["binary_sha256"] != hashlib.sha256(binary).hexdigest():
            raise ValueError("binary provenance mismatch")
        if binary[:2] != b'MZ':
            raise ValueError("not a Windows executable")
        pe = struct.unpack_from('<I', binary, 0x3c)[0]
        if binary[pe:pe+4] != b'PE\0\0' or struct.unpack_from('<H', binary, pe+4)[0] != 0x8664:
            raise ValueError("not a Windows x86_64 executable")
    return digest


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('archive', type=Path)
    parser.add_argument('--version', required=True)
    parser.add_argument('--target', default='x86_64-pc-windows-msvc')
    args = parser.parse_args()
    print(verify(args.archive, args.version, args.target))
