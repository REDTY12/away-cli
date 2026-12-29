"""Collect license texts for the locked target dependency graph and Rust standard library."""
import json
from pathlib import Path
import subprocess


def collect(root: Path, target: str, destination: Path):
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--offline", "--locked", "--format-version", "1",
        "--filter-platform", target,
    ], cwd=root))
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    pending = [metadata["resolve"]["root"]]
    reached = set()
    while pending:
        package_id = pending.pop()
        if package_id in reached:
            continue
        reached.add(package_id)
        for dependency in nodes[package_id]["deps"]:
            if any(kind["kind"] != "dev" for kind in dependency["dep_kinds"]):
                pending.append(dependency["pkg"])
    sections = ["Third-party crate license texts from the locked target graph.\n"
                "Development-only packages are excluded. Alternative license texts are retained as supplied.\n"]
    for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if package["id"] not in reached or not package.get("source"):
            continue
        directory = Path(package["manifest_path"]).parent
        texts = sorted(p for p in directory.iterdir() if p.is_file() and any(
            term in p.name.upper() for term in ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "AUTHORS")))
        if not texts:
            raise RuntimeError(f"Missing license texts: {package['name']} {package['version']}")
        sections.append(f"\n{'=' * 72}\n{package['name']} {package['version']}\nSPDX: {package['license']}\n")
        for path in texts:
            sections.append(f"\n--- {path.name} ---\n{path.read_text(encoding='utf-8')}\n")
    destination.mkdir(parents=True, exist_ok=True)
    notices = destination / "THIRD-PARTY-NOTICES.txt"
    notices.write_text("".join(sections), encoding="utf-8")
    sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    library_notices = sysroot / "share/doc/rust/COPYRIGHT-library.html"
    if not library_notices.is_file():
        raise RuntimeError("Rust standard-library notices missing; install the rust-docs component before packaging")
    standard_library = destination / "RUST-STDLIB-NOTICES.html"
    standard_library.write_bytes(library_notices.read_bytes())
    return [notices, standard_library]
