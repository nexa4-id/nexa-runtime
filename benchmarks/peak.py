"""Measure child peak resident memory in separate, untimed processes."""
import csv
import ctypes
import os
import statistics
import subprocess
import sys


def peak(command, result, log):
    if os.name == "nt":
        from ctypes import wintypes

        class Counters(ctypes.Structure):
            _fields_ = [("cb", wintypes.DWORD), ("faults", wintypes.DWORD),
                        ("peak", ctypes.c_size_t), ("rest", ctypes.c_size_t * 7)]

        query = ctypes.WinDLL("psapi", use_last_error=True).GetProcessMemoryInfo
        query.argtypes = [wintypes.HANDLE, ctypes.POINTER(Counters), wintypes.DWORD]
        data = Counters()
        data.cb = ctypes.sizeof(data)
        with subprocess.Popen([command], stdout=subprocess.PIPE, text=True) as proc:
            try:
                output, _ = proc.communicate(timeout=30)
            except subprocess.TimeoutExpired:
                proc.kill()
                raise
            if proc.returncode:
                raise ValueError("process failed")
            if not query(int(proc._handle), ctypes.byref(data), data.cb):
                raise ctypes.WinError(ctypes.get_last_error())
            kib = data.peak / 1024
    elif sys.platform.startswith("linux"):
        output = subprocess.check_output(["/usr/bin/time", "-f", "%M", "-o", log, command],
                                         timeout=30, text=True)
        kib = int(log.read_text().strip())
    else:
        raise ValueError("Peak memory sampling supports Windows and Linux")
    if output.strip() != result:
        raise ValueError("Incorrect output during memory measurement")
    return kib


def measure(root, commands, expected):
    rows = ["", "## Peak resident memory", "",
            "Eleven separate runs per executable. Windows uses peak working set. "
            "Linux uses GNU time maximum RSS. Zero indicates unavailable accounting.",
            "", "| Engine | Median KiB | Executable bytes |", "|---|---:|---:|"]
    with (root / "memory.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["sample", "engine", "peak_kib", "bytes"])
        for name, command in commands.items():
            size = command.stat().st_size
            samples = []
            for i in range(11):
                kib = peak(command, expected, root / "rss.txt")
                writer.writerow([i+1, name, kib, size])
                samples.append(kib)
            median = statistics.median(samples)
            value = f"{median:.0f}" if median else "unavailable"
            rows.append(f"| {name.replace('Cpp', 'C++')} | {value} | {size} |")
    return rows
