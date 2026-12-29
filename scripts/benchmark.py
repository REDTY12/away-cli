"""Measure warm-cache CLI scans of synthetic TypeScript repositories; never executes fixtures."""
import argparse
import ctypes
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import sys
import tempfile
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", type=Path)
parser.add_argument("--sizes", nargs="+", type=int, default=[1000, 10000])
parser.add_argument("--runs", type=int, default=5)
parser.add_argument("--output", type=Path)
args = parser.parse_args()
binary = args.binary.resolve()
if args.runs < 1 or any(size < 1 for size in args.sizes):
    parser.error("sizes and runs must be positive")

def measure(command):
    start = time.perf_counter()
    child = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    peak = None
    if os.name == "nt":
        from ctypes import wintypes
        class Counters(ctypes.Structure):
            _fields_ = [("cb", wintypes.DWORD), ("PageFaultCount", wintypes.DWORD)] + [(name, ctypes.c_size_t) for name in ("PeakWorkingSetSize", "WorkingSetSize", "QuotaPeakPagedPoolUsage", "QuotaPagedPoolUsage", "QuotaPeakNonPagedPoolUsage", "QuotaNonPagedPoolUsage", "PagefileUsage", "PeakPagefileUsage")]
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        psapi = ctypes.WinDLL("psapi", use_last_error=True)
        kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        kernel.OpenProcess.restype = wintypes.HANDLE
        kernel.CloseHandle.argtypes = [wintypes.HANDLE]
        psapi.GetProcessMemoryInfo.argtypes = [wintypes.HANDLE, ctypes.POINTER(Counters), wintypes.DWORD]
        handle = kernel.OpenProcess(0x0400 | 0x0010, False, child.pid)
        output, error = child.communicate()
        if handle:
            try:
                counters = Counters()
                counters.cb = ctypes.sizeof(counters)
                if psapi.GetProcessMemoryInfo(handle, ctypes.byref(counters), counters.cb):
                    peak = counters.PeakWorkingSetSize
            finally:
                kernel.CloseHandle(handle)
    else:
        import resource
        output, error = child.communicate()
        peak = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        if sys.platform != "darwin":
            peak *= 1024
    elapsed = time.perf_counter() - start
    if child.returncode != 0:
        raise RuntimeError(error.decode(errors="replace") or output.decode(errors="replace"))
    report = json.loads(output)
    if report["findings"] or report["incomplete"]:
        raise RuntimeError("benchmark fixture was not clean and complete")
    return elapsed, peak, report["files_scanned"]

results = {"platform": platform.platform(), "python": platform.python_version(), "cpu": platform.processor(), "runs": args.runs, "cache": "warm; one unmeasured scan per size", "cases": []}
with tempfile.TemporaryDirectory(prefix="untether-benchmark-") as temporary:
    for size in args.sizes:
        root = Path(temporary) / str(size)
        root.mkdir()
        for i in range(size):
            folder = root / f"group{i // 100}"
            folder.mkdir(exist_ok=True)
            (folder / "utils.ts").write_text("export const utils = 42;\n", encoding="utf-8")
            (folder / f"module{i}.ts").write_text("import { utils } from './utils';\nexport const data = './data.json';\n", encoding="utf-8")
        command = [str(binary), "scan", str(root), "--format", "json", "--target", "all"]
        measure(command)
        samples = [measure(command) for _ in range(args.runs)]
        peaks = [peak for _, peak, _ in samples if peak is not None]
        case = {"files_scanned": samples[0][2], "source_bytes": sum(p.stat().st_size for p in root.rglob("*.ts")), "seconds": [round(s, 6) for s, _, _ in samples], "median_seconds": round(statistics.median(s for s, _, _ in samples), 6), "peak_memory_bytes": max(peaks) if peaks else None}
        results["cases"].append(case)
text = json.dumps(results, indent=2)
if args.output:
    args.output.write_text(text + "\n", encoding="utf-8")
print(text)
