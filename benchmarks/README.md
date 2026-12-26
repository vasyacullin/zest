# CPU frame comparison for Zest, GPUI, gpui-fast and dear-imgui-rs

[Zest](../README.md) · [Documentation](../docs/index.md) · **English** · [Русский](../docs/ru/benchmarks.md) · [简体中文](../docs/zh-CN/benchmarks.md) · [Español](../docs/es/benchmarks.md) · [日本語](../docs/ja/benchmarks.md) · [Português (Brasil)](../docs/pt-BR/benchmarks.md)

**On this page** · [Reproduce the published table](#reproduce-the-published-table) · [Run it](#run-it) · [What the cases do](#what-the-cases-do) · [Timing and interpretation](#timing-and-interpretation)

The four release binaries consume the same [scene generator](src/lib.rs).
The comparison has [its own Cargo workspace](Cargo.toml) and lockfile so
installing Zest adds no benchmark dependencies. GPUI and gpui-fast compile
the [same adapter](src/gpui.rs) against different crates.

## Reproduce the published table

The [Windows results](../README.md#cpu-frame-benchmarks) use the checked-in
[raw samples](windows-x64.csv). You only need Python to recalculate the
table or check it against the README.

```sh
python benchmarks/run.py --report benchmarks/windows-x64.csv
python -B benchmarks/test_report.py
```

## Run it

From the repository root, use a recent stable Rust toolchain, Python 3.11+
and a C++ compiler. The Dear ImGui binding builds its native library from
source. On Windows use the MSVC toolchain. The benchmark dependencies can
require a newer Rust version than Zest itself.

```sh
cargo build --manifest-path benchmarks/Cargo.toml --workspace --release --locked
cargo test --manifest-path benchmarks/Cargo.toml -p frame-bench --locked
python benchmarks/run.py --smoke
python -m pip install psutil
python benchmarks/run.py --cpu 10 --above-normal --output local.csv
python benchmarks/run.py --report local.csv
```

With a custom Cargo target directory, pass `--bin-dir <target>/release`
to the smoke and measurement commands.

The recorded Windows run used the options above. `--cpu 10` pins the runner
and all four programs to logical processor 10 (zero-based) on a 10-core,
20-thread i7-6950X. `--above-normal` starts just the benchmark binaries
with Windows Above Normal priority. Other builds ran throughout the test.
Pinning limits migration between cores. It still allows contention for
the same physical core, cache and memory. Small differences can vary from
run to run.

Choose an available processor on your machine, or omit `--cpu` for normal
scheduling. Omit `--above-normal` on other operating systems. For a run
without concurrent builds, use `python benchmarks/run.py --quiet --output idle.csv`.
This mode checks for compiler, build and linker processes every 100 ms
during execution and discards an overlapping trial. Sampling can miss short
processes. Use `--timeout` to change the one-hour limit in seconds.
Only `--cpu` and `--quiet` need psutil. No option changes other processes.

## What the cases do

Each scene covers 800 × 600 logical pixels at scale 1. All cells are opaque.
The pointer is idle. There are no labels, icons, transitions or shadows.

| Case | Work per frame |
| --- | --- |
| `canvas-1200` | Draw 40 × 30 squares, each 20 × 20 pixels. Change every color. |
| `canvas-4800` | Draw 80 × 60 squares, each 10 × 10 pixels. Change every color. |
| `buttons-240` | Lay out 12 rows of 20 clickable swatches, each 40 × 50 pixels. Change every color and keep the same keys. |
| `reflow-240` | Keep the same keys. Swap 32 and 48 pixel column widths and change every color. |
| `scroll-240` | Advance a 12-row window by one row. Preserve 220 cell keys and colors, remove 20 and add 20. The generator supplies only the visible range. |

The two drawing cases exercise a single canvas or draw list. For the
clickable cells, [Zest](src/zest.rs) uses keyed regions with button semantics,
GPUI uses flex rows of keyed divs with click handlers and
[dear-imgui-rs](src/imgui.rs) uses the native cursor layout, numeric IDs and
invisible buttons with filled rectangles. The cases measure idle input
registration. They do not time clicks, wheel handling or a list virtualizer.

The harness checks the actual rectangle count, geometry and color against the
generator on two warmup frames and a separate frame after measurement.
It inspects Zest's display list, painted GPUI quads and Dear ImGui's vertices
and index count. `--smoke` validates every frame and writes no timing data.

## Timing and interpretation

A wall-clock timer surrounds the full CPU adapter call, including application code,
layout, drawing and any end-of-frame cleanup in that call. Startup, window
creation, validation and printing happen outside the timed samples.

- Zest calls `Context::frame` and drops the returned snapshot.
- Both GPUI builds use `test-support`, a test window, `Window::refresh`,
  `Window::draw` and the required arena cleanup. Validation reads
  `painted_quads()` outside the timer.
- Dear ImGui calls `Context::frame` and `render_legacy` with its font atlas
  initialized up front. The output already contains vertices and indices.

These endpoints have different internal costs. Zest produces an owned
display list and maintains a semantic tree. GPUI retains a scene. Dear
ImGui builds triangle data. The test windows use a stub font system, so
the scenes omit text on every backend. GPU work, presentation, input latency
and idle redraw policies are outside this comparison. See the
[Zest frame benchmark](../docs/performance.md) for text and scrolling workloads.

Each binary runs all five cases in order. Each case gets 80 warmup frames
and 500 measured frames. There are eight rounds. Every binary runs twice
in each position and each ordered pair of neighbors occurs equally often.
The CSV stores all measured frame times in nanoseconds, in order, and each
trial's nearest-rank p50, p95 and p99. The report verifies the ranks, order
and sample counts before printing the median of the eight p50 values and
the median of the eight p95 values in microseconds. Lower times mean less
CPU time for the measured work on that machine.
