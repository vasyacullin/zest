# Measuring Zest

## Widget frames

Run the [CPU benchmark](../crates/zest-widgets/benches/frames.rs) from the
workspace root. Both commands use the same optimized executable.

```sh
cargo bench -p zest-widgets --bench frames --locked
cargo bench -p zest-widgets --bench frames --locked -- --no-glyph-cache
```

Each case builds a complete 800 × 700 logical window at 125% DPI. The timer
starts before any input and stops after `Context::frame` produces the layout,
paint list and visible text pixels. This includes the application closure,
scene update, layout work, text shaping, rasterization and painting. Initial
setup, assertions, snapshot destruction, GPU work, presentation and waiting
for events are outside the measurement.

- **Redraw** forces a redraw of the same form. The form requests no timer.
- **Animate** drives a spring on a progress bar using a 16 ms simulation step.
- **Edit** inserts and removes a Cyrillic letter in a mixed-script field.
- **Scroll** advances one 30-pixel row in a 100,000-row list.
- **Jump** advances by 709 rows, wrapping within the list. A 420-pixel
  viewport has 14 visible rows and two extra rows at either end.

Each run warms up for 24 frames, then measures 200. `--smoke` uses 2 warmup
frames and 14 measured frames for CI. It checks cache behavior, focus, text
input, scroll offsets, scene size and layout reuse. There is no timing gate.

### Example results

On Windows x86-64 with an Intel Core i7-6950X, the High Performance power plan
and Rust 1.100.1, three runs per configuration produced the following
nearest-rank percentiles in milliseconds. Each cell is the median of the
three corresponding percentiles. The order was off, on, on, off, off, on.

| Workload | Cache | p50 | p95 | p99 |
| --- | --- | ---: | ---: | ---: |
| Redraw | Off | 0.054 | 0.078 | 0.328 |
| Redraw | On | 0.052 | 0.063 | 0.151 |
| Animate | Off | 0.056 | 0.084 | 0.277 |
| Animate | On | 0.058 | 0.067 | 0.258 |
| Edit | Off | 0.334 | 0.458 | 0.933 |
| Edit | On | 0.184 | 0.345 | 0.642 |
| Scroll | Off | 0.599 | 0.733 | 1.244 |
| Scroll | On | 0.522 | 1.169 | 2.676 |
| Jump | Off | 2.639 | 3.197 | 3.821 |
| Jump | On | 1.286 | 2.035 | 3.988 |

The machine also ran background builds. The cache reduced the typical cost
of editing and jumping through this list. Scroll p95 and p99 increased in
this sample. Repeat on an idle machine before estimating frame budgets.

The work counters were identical across runs for each setting. Redraw and
Animate reused layout and all text pixels. Edit and Scroll each shaped and
rasterized one label per frame. Jump shaped 18 and rasterized 14. Of 30,800
glyph requests during Jump, 30,792 hit the mask cache. The masks used
12 KiB rounded up and the peak frame held 215 KiB of text pixels. These
short labels share many glyphs. Large fonts and varied scripts can yield
different hit rates. See [memory management](widgets.md#memory-pressure).

## GPU checks

```sh
cargo run -p zest-gallery --locked -- --smoke
cargo run -p zest-workbench --locked -- --smoke
cargo run -p zest-adaptive --locked -- --smoke
cargo run -p zest-quad --locked -- --smoke
```

Pass `--backend dx12` or `--backend vulkan` after `--` on Windows. The
gallery's [atlas test](../demos/gallery/src/gpu_checks.rs) renders 20
clipped labels at 125% DPI with and without packing. The same pixels use
one UI draw with packing and 20 without it. It also checks eviction, memory
trimming and replaying an old render bundle. The material editor measures
viewport reuse. The low-level quad demo checks shape edges, gradients,
nested rounded clips, shadows, upload-ring reuse and surface resizing.

The journal compares snapshots before and after a resize and a memory
trim. On an RTX 5060 using DX12, repeating the same 4× MSAA pass could
change a few edge colors by one 8-bit step. This test allows that difference
in at most 0.01% of pixels for DX12 with four samples. Alpha must match.
Other configurations and the gallery atlas comparisons require exact pixels.
The readback checks deliberately synchronize the GPU. Use `render` or
`bundle` for normal frames and measure presentation separately.
