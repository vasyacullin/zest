"""Run the release binaries sequentially, or check the recorded samples and print the table."""
import argparse
import csv
import math
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent
ENGINES = ("zest", "gpui", "gpui-fast", "dear-imgui-rs")
CASES = {
    "canvas-1200": "Canvas, 1,200 rectangles",
    "canvas-4800": "Canvas, 4,800 rectangles",
    "buttons-240": "240 buttons, new colors",
    "reflow-240": "240 buttons, changing widths",
    "scroll-240": "240 buttons, advancing one row",
}
BUILDERS = {
    "cargo", "cargo-clippy", "rustc", "rustdoc", "link", "lld-link", "rust-lld",
    "cl", "clang", "clang-cl", "gcc", "g++", "cmake", "ninja", "msbuild",
    "wasm-bindgen", "wasm-opt", "clippy-driver", "cc1", "cc1plus",
}
PERCENTILES = (50, 95, 99)
FIELDS = ["round", "position", "engine", "case", "warmup", "p50_ns", "p95_ns", "p99_ns", "samples_ns"]


def order(trial):
    # Balance both position and immediate predecessor over four rounds.
    rotation = (0, 1, 3, 2)
    if trial >= 4:
        rotation = rotation[::-1]
    return [ENGINES[(trial + i) % 4] for i in rotation]


def building():
    import psutil

    for process in psutil.process_iter(["name"]):
        name = (process.info["name"] or "").lower().removesuffix(".exe")
        if name in BUILDERS:
            return True
    return False


def measure(binary, args, deadline):
    command = [str(binary)] + (["--smoke"] if args.smoke else [])
    flags = subprocess.ABOVE_NORMAL_PRIORITY_CLASS if args.above_normal else 0
    while True:
        if time.monotonic() >= deadline:
            raise TimeoutError("No complete series in the requested interval")
        if args.quiet:
            if building():
                time.sleep(1)
                continue
            time.sleep(0.75)
            if building():
                continue
        overlap = False
        with subprocess.Popen(command, stdout=subprocess.PIPE, text=True, creationflags=flags) as child:
            while True:
                try:
                    output, _ = child.communicate(timeout=0.1)
                    break
                except subprocess.TimeoutExpired:
                    overlap |= args.quiet and building()
            if child.returncode:
                raise subprocess.CalledProcessError(child.returncode, command)
        if not args.quiet or not (overlap or building()):
            return output
        print(f"Discarded {binary.name} trial overlapping a build", file=sys.stderr, flush=True)


def ranks(samples):
    values = sorted(samples)
    if len(values) != 500 or values[0] <= 0:
        raise ValueError("Expected 500 positive frame times")
    return [values[math.ceil(p * len(values) / 100) - 1] for p in PERCENTILES]


def collect(args):
    rows = []
    deadline = time.monotonic() + args.timeout
    for trial in range(1 if args.smoke else 8):
        for index, engine in enumerate(order(trial)):
            binary = args.bin_dir / ("bench-" + engine + (".exe" if sys.platform == "win32" else ""))
            output = measure(binary, args, deadline)
            lines = [line.split(",") for line in output.splitlines() if line.strip()]
            if [line[0] for line in lines] != list(CASES):
                raise ValueError(f"Missing or duplicate cases in {binary.name}")
            for case, warmup, *raw in lines:
                if args.smoke:
                    if warmup != "2" or len(raw) != 4:
                        raise ValueError("Incorrect smoke run")
                    continue
                if warmup != "80":
                    raise ValueError("Incorrect warmup count")
                stats = ranks(list(map(int, raw)))
                rows.append([trial + 1, index + 1, engine, case, warmup, *stats, " ".join(raw)])
            print(f"Round {trial + 1} {engine} OK", file=sys.stderr, flush=True)
    return rows


def report(path):
    results = {(case, engine): [] for case in CASES for engine in ENGINES}
    with path.open(encoding="utf8", newline="") as source:
        reader = csv.DictReader(source)
        if reader.fieldnames != FIELDS:
            raise ValueError("Unexpected result columns")
        for row in reader:
            group = results[row["case"], row["engine"]]
            trial = len(group)
            if (trial >= 8 or int(row["round"]) != trial + 1
                    or int(row["position"]) != order(trial).index(row["engine"]) + 1
                    or int(row["warmup"]) != 80):
                raise ValueError("Unexpected trial order or settings")
            stats = ranks(list(map(int, row["samples_ns"].split())))
            if stats != [int(row[f"p{p}_ns"]) for p in PERCENTILES]:
                raise ValueError("Percentiles do not match the samples")
            group.append(stats)
    if any(len(group) != 8 for group in results.values()):
        raise ValueError("Incomplete comparison")

    print("| CPU frame, µs (p50 / p95) | Zest | GPUI | gpui-fast | dear-imgui-rs |")
    print("| --- | ---: | ---: | ---: | ---: |")
    for case, title in CASES.items():
        cells = []
        for engine in ENGINES:
            group = results[case, engine]
            p50, p95, _ = [statistics.median(col) / 1000 for col in zip(*group)]
            cells.append(f"{p50:.1f} / {p95:.1f}")
        print(f"| {title} | " + " | ".join(cells) + " |")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=ROOT / "target" / "release")
    parser.add_argument("--quiet", action="store_true", help="discard trials overlapping builds (requires psutil)")
    parser.add_argument("--cpu", type=int, help="pin this runner and its children to a logical CPU (requires psutil)")
    parser.add_argument("--above-normal", action="store_true", help="use Windows Above Normal priority for the binaries")
    parser.add_argument("--timeout", type=float, default=3600, help="maximum seconds for the series")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--smoke", action="store_true", help="verify every output without recording results")
    mode.add_argument("--output", type=Path, help="write samples to a new CSV")
    mode.add_argument("--report", type=Path, help="check a CSV and reproduce the Markdown table")
    args = parser.parse_args()
    if args.report:
        report(args.report)
        return
    if args.output and args.output.exists():
        parser.error(f"{args.output} already exists")
    if args.above_normal and sys.platform != "win32":
        parser.error("--above-normal requires Windows")
    if args.cpu is not None:
        import psutil

        # Children inherit the runner's affinity. Other processes are untouched.
        runner = psutil.Process()
        if not hasattr(runner, "cpu_affinity") or args.cpu not in runner.cpu_affinity():
            parser.error(f"Logical CPU {args.cpu} unavailable")
        runner.cpu_affinity([args.cpu])
        if runner.cpu_affinity() != [args.cpu]:
            raise RuntimeError("Failed to set CPU affinity")
        psutil.cpu_percent()
    rows = collect(args)
    if args.cpu is not None:
        print(f"CPU {args.cpu}, host utilization over series: {psutil.cpu_percent()}%", file=sys.stderr)
    if args.output:
        with args.output.open("x", encoding="utf8", newline="") as out:
            writer = csv.writer(out, lineterminator="\n")
            writer.writerow(FIELDS)
            writer.writerows(rows)
        report(args.output)


if __name__ == "__main__":
    main()
