"""Visual cold-start benchmark for every supported image in a directory."""

import argparse
import csv
import ctypes as C
from ctypes import wintypes as W
import json
from pathlib import Path
import subprocess
import time

import numpy as np
from PIL import ImageGrab

USER32 = C.WinDLL("user32", use_last_error=True)
CALLBACK = C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)
USER32.EnumWindows.argtypes = [CALLBACK, W.LPARAM]
USER32.GetWindowThreadProcessId.argtypes = [W.HWND, C.POINTER(W.DWORD)]
USER32.IsWindowVisible.argtypes = [W.HWND]
USER32.GetClientRect.argtypes = [W.HWND, C.POINTER(W.RECT)]
USER32.ClientToScreen.argtypes = [W.HWND, C.POINTER(W.POINT)]
USER32.ShowWindow.argtypes = [W.HWND, C.c_int]
USER32.SetWindowPos.argtypes = [
    W.HWND, W.HWND, C.c_int, C.c_int, C.c_int, C.c_int, W.UINT
]

SUPPORTED_EXTENSIONS = {
    ".jpg", ".jpeg", ".png", ".gif", ".bmp", ".tif", ".tiff",
    ".webp", ".ico", ".svg", ".tga", ".pnm",
}


def windows_for_process(pid):
    found = []

    @CALLBACK
    def visit(hwnd, _):
        owner = W.DWORD()
        USER32.GetWindowThreadProcessId(hwnd, C.byref(owner))
        rect = W.RECT()
        if (
            owner.value == pid
            and USER32.IsWindowVisible(hwnd)
            and USER32.GetClientRect(hwnd, C.byref(rect))
            and rect.right > 200
            and rect.bottom > 100
        ):
            found.append((rect.right * rect.bottom, hwnd))
        return True

    USER32.EnumWindows(visit, 0)
    return [hwnd for _, hwnd in sorted(found, reverse=True)]


def screenshot(hwnd):
    client = W.RECT()
    origin = W.POINT()
    USER32.GetClientRect(hwnd, C.byref(client))
    USER32.ClientToScreen(hwnd, C.byref(origin))
    return ImageGrab.grab(
        bbox=(origin.x, origin.y, origin.x + client.right, origin.y + client.bottom)
    )


def normalize_window(hwnd):
    """Make both applications use the same disposable benchmark geometry."""
    USER32.ShowWindow(hwnd, 9)  # SW_RESTORE
    USER32.SetWindowPos(
        hwnd,
        C.c_void_p(-1),  # HWND_TOPMOST, only for the disposable trial
        70,
        70,
        800,
        650,
        0x0010 | 0x0040,  # SWP_NOACTIVATE | SWP_SHOWWINDOW
    )


def image_visible(image):
    pixels = np.asarray(image)[:, :, :3]
    height, width = pixels.shape[:2]
    crop = pixels[int(height * 0.15):int(height * 0.95),
                  int(width * 0.05):int(width * 0.95)]
    channels = crop.max(axis=2) - crop.min(axis=2)
    colorful = (crop.max(axis=2) > 30) & (channels > 15)
    return int(colorful.sum()) > 1000


def percentile(values, fraction):
    ordered = sorted(values)
    index = max(0, min(len(ordered) - 1, int(np.ceil(len(ordered) * fraction)) - 1))
    return ordered[index]


def measure(executable, path, runs, towavue, timeout):
    samples = []
    for run in range(1, runs + 1):
        arguments = [str(executable)]
        if towavue:
            arguments.append("--")
        arguments.append(str(path))
        process = subprocess.Popen(arguments)
        started = None
        ready = None
        positive_frames = 0
        deadline = time.perf_counter() + timeout
        try:
            while time.perf_counter() < deadline:
                handles = windows_for_process(process.pid)
                if handles:
                    if started is None:
                        normalize_window(handles[0])
                        time.sleep(0.1)
                        started = time.perf_counter()
                    try:
                        visible = image_visible(screenshot(handles[0]))
                    except OSError:
                        visible = False
                    if visible:
                        positive_frames += 1
                        if positive_frames >= 2:
                            ready = round((time.perf_counter() - started) * 1000)
                            break
                    else:
                        positive_frames = 0
                time.sleep(0.05)
        finally:
            if process.poll() is None:
                process.kill()
            process.wait()
        if ready is None:
            raise RuntimeError(f"timeout waiting for image: {executable} / {path}")
        samples.append(ready)
    return samples


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--directory", required=True, type=Path)
    parser.add_argument("--widno", required=True, type=Path)
    parser.add_argument("--towavue", required=True, type=Path)
    parser.add_argument("--runs", required=True, type=int)
    parser.add_argument("--timeout", type=float, default=15)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    files = sorted(
        path for path in args.directory.rglob("*")
        if path.is_file() and path.suffix.lower() in SUPPORTED_EXTENSIONS
    )
    if not files:
        raise SystemExit("No supported images found")

    rows = []
    for path in files:
        for name, executable, towavue in (
            ("Widno", args.widno, False),
            ("Towavue", args.towavue, True),
        ):
            samples = measure(executable, path, args.runs, towavue, args.timeout)
            for run, milliseconds in enumerate(samples, 1):
                rows.append({
                    "application": name,
                    "file": str(path),
                    "run": run,
                    "milliseconds": milliseconds,
                })

    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("w", newline="", encoding="utf-8") as stream:
        writer = csv.DictWriter(
            stream, fieldnames=["application", "file", "run", "milliseconds"]
        )
        writer.writeheader()
        writer.writerows(rows)

    summary = {}
    for application in ("Widno", "Towavue"):
        values = [row["milliseconds"] for row in rows if row["application"] == application]
        by_file = {}
        for path in files:
            samples = [
                row["milliseconds"] for row in rows
                if row["application"] == application and row["file"] == str(path)
            ]
            by_file[str(path)] = {
                "samples": samples,
                "p50_ms": percentile(samples, 0.50),
                "p95_ms": percentile(samples, 0.95),
            }
        summary[application] = {
            "samples": len(values),
            "p50_ms": percentile(values, 0.50),
            "p95_ms": percentile(values, 0.95),
            "per_file": by_file,
        }

    summary_path = args.output.with_suffix(".json")
    summary_path.write_text(json.dumps(summary, indent=2), encoding="utf-8")
    print(json.dumps(summary, indent=2))
    print(f"CSV: {args.output}")
    print(f"Summary: {summary_path}")


if __name__ == "__main__":
    main()
