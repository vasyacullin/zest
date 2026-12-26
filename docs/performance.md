# Zest performance tests for CPU frames, text and GPU rendering

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/performance.md) · [简体中文](zh-CN/performance.md) · [Español](es/performance.md) · [日本語](ja/performance.md) · [Português (Brasil)](pt-BR/performance.md)

**On this page** · [Comparing four UI libraries](#comparing-four-ui-libraries) · [Widget frames](#widget-frames) · [GPU checks](#gpu-checks)

## Comparing four UI libraries

The [comparison workspace](../benchmarks/README.md) measures the same
CPU scenes in Zest, GPUI, gpui-fast and dear-imgui-rs. See the
[results](../README.md#cpu-frame-benchmarks) and the reproducible table
in that workspace. The four adapters use a scale of 1 and omit text.
The Zest-only benchmark below uses 125% DPI, text shaping and real input.
Its times describe different work.

## Scene declarations

Run `cargo bench -p zest-core --bench reconciliation --locked` to measure
complete declarations of 1,000 and 10,000 buttons, including key and label
construction. The [benchmark](../crates/zest-core/benches/reconciliation.rs)
checks unchanged lists, a complete reversal, a single label change, adding
or removing the last item, and full versus partial sidebar updates.

`Scene::update` and widget frames reuse the declaration buffers automatically.
When a builder needs to read the previous scene, start it with
`Scene::begin_update()` and pass it to `Scene::commit`. Matching keys, roles,
scopes and parents reuse the previous identities. Only a complete match
against the same scene revision can skip rebuilding the hierarchy. Changes
to labels and semantics still apply. A reordered, partial, independent or
outdated declaration takes the full validation path for its scope.

Stored identity hints are weak so removing a subtree can release its key
strings immediately. Call `Scene::trim_memory()` or `Context::trim_memory()`
to drop reusable storage without disturbing interaction state. Building
owned keys, labels, overlays and semantic properties can still allocate.

Compare the `Unchanged` and `Borrowed` rows of the benchmark. In the low-level
scene builder, `button_ref`, `leaf_ref`, `container_ref`, `region_with_ref` and
`push_id_ref` accept existing strings. Borrowed labels are packed into one
reusable UTF-8 buffer. Unchanged labels stay in the scene, and edits reuse
each existing label's capacity. After warmup a fixed list of buttons can be
redeclared without heap allocations. Growing labels, new identities or
hierarchy changes can allocate. The widget API uses this path for control
labels automatically. A complete frame also builds layout and paint data.

## Retained layout synchronization

Run `cargo bench -p zest-layout --bench sync --locked` to measure the CPU
cost of projecting an existing scene into a retained layout tree. The
[benchmark](../crates/zest-layout/benches/sync.rs) builds 16 or 256 groups of
16 controls. It measures 250 passes after warmup, with either stable inputs
or one changing scroll offset. It checks callback counts and sync statistics
outside the timer. Scene declaration, geometry computation and painting are
excluded. Use `-- --smoke` for a short correctness run.

`Scene::structure_revision()` changes on insertion, removal and reordering.
For the same revision, layout walks the retained order and stages only
changed inputs in reusable storage. Every style callback still runs once
per widget. A label can change text metrics without changing the hierarchy.
When all inputs match, sync allocates no internal storage and computing at
the same viewport reuses the previous snapshot.

## Scroll projection

Run `cargo bench -p zest-layout --bench projection --locked` to isolate
`LayoutTree::compute` after sync. The [benchmark](../crates/zest-layout/benches/projection.rs)
retains the previous snapshot while moving one scroll offset in scenes of
272 and 4,352 nodes. A second case toggles child clipping each frame. Both
verify the scroll range, projected position and zero leaf measurements.

Snapshots share one immutable ID index for a stable tree. Each retained
entry points to its parent by position. After layout or a clipping change,
a reverse pass computes all positive overflow in one reusable array.
The forward pass clamps offsets and projects geometry. Scrolling, changing
corner radii or moving a transform only needs the forward pass. A transformed
clip affects painting and hit tests while scroll ranges stay in layout space.

The tree keeps the current snapshot and at most one spare. This lets the
host retain the previous frame during projection. Boxes, hierarchy links,
scrollports and rounded clip chains can all reuse their storage. A saved
snapshot or separate mask handle remains immutable. Keeping more frames,
growing the tree or changing mask depths can require fresh allocations.
Use `LayoutTree::trim_memory()` or `Context::trim_memory()` under memory
pressure to release spare storage without invalidating the current layout.

## Keyboard focus

Run `cargo bench -p zest-layout --bench focus --locked` for 250 alternating
Tab and Shift+Tab traversals over 256 and 4,096 buttons in nested scroll
containers. The [benchmark](../crates/zest-layout/benches/focus.rs) checks
the candidate count and focus change on each pass. It excludes scene
construction, layout, applying the final scroll offsets and drawing.

`Scene::focus_next` walks enabled controls in preorder, bounded by the
current modal scope. Use `|id| snapshot.can_reveal(id)` to include controls
that scrolling can bring into view. The snapshot records the reachable
part of each clipping ancestor once. The predicate visits only enclosing
clips and the traversal needs no temporary vectors. Call `reveal_plan`
for the destination to obtain any required scroll adjustments. Both APIs
work in logical layout coordinates, independently of rounded paint masks.

## Grapheme navigation

Run `cargo bench -p zest-text --bench navigation --locked` to compare short
and roughly 64 KiB documents with ASCII, multilingual text and CRLF endings.
The [benchmark](../crates/zest-text/benches/navigation.rs) reports the time
for one cycle of moving back and forward at the end of a document, then
placing the caret at the start and end. Each sample averages 32 cycles.
It excludes document creation, shaping and painting.

The editor starts a Unicode grapheme cursor at the requested byte offset.
It keeps the whole string available as context. Most queries read only
nearby scalars, though some rules, such as pairing regional indicators in
flags, can require a longer look back. Word segmentation still uses the
whole document to preserve punctuation and combining-mark context.

## Repeated text measurements

Run `cargo bench -p zest-text --features raster --bench measurement --locked`.
The [benchmark](../crates/zest-text/benches/measurement.rs) measures one
min-content, one max-content and two definite widths per pass. Fixed widths
test reuse. The resize case changes both definite widths by a quarter of a
logical pixel on every pass. It includes fresh line breaking and excludes
font registration, shaping, bitmap generation and GPU work.

Each `ShapedText` stores the two intrinsic sizes and two positive physical
widths with their results. Zero width shares the min-content entry. Positive
widths use exact equality so a small resize near a line break gets the correct
height. Entries are local to one shape, including its fonts, weight and DPI.
Only the numeric measurements are retained. The wrapped entries use a
nonblocking lock, released before line breaking. Concurrent misses may do
the same work independently. A new width can still allocate to reflow the text.

## Variable row heights

Run `cargo bench -p zest-widgets --bench row_heights --locked` to compare
rebuilding a static prefix index and updating a dynamic list. The
[benchmark](../crates/zest-widgets/benches/row_heights.rs) times one
expansion or collapse, locating the row and computing the visible range
among 10,000, 100,000 and 1,000,000 rows. It excludes initial construction,
widget declarations and rendering.

`ListLayout::fixed` uses constant storage. `ListLayout::variable` stores
one cumulative height per boundary. `ListLayout::dynamic` stores the row
heights as contiguous `f32` values and a segment tree over blocks of 32
rows. An update recomputes one block and its ancestors without allocating.
The index checks that `f64` can represent every prefix exactly using the
spacing at the smallest row height. It conservatively rejects extreme
height ratios. Display geometry still has the layout engine's `f32` precision.

## Plot frames

Run `cargo bench -p zest-extras --bench plot --locked` to compare 300,
108,000 and one million samples in a 720 × 320 logical viewport at scale 1.
The [benchmark](../crates/zest-extras/benches/plot.rs) reports index setup
separately from median and p95 CPU frame time. The frame includes the UI
closure, layout and display list generation. It excludes GPU submission and
presentation. Use `-- --smoke` for a short run.

The plot builds a hierarchy starting at 64 samples per group. Each coarser
level combines two neighbors. Small groups are scanned directly within
the visible range. Painting uses at most four line samples or two signed
bars per group, plus the selected reading. This trades retained memory for
bounded drawing work on long series. The [plot guide](extras.md#dense-plots)
describes the selection and gap semantics.

## Recording paint commands

Use `DisplayList::rebuild` to replace a mutable list while keeping space for
rectangles, images, shapes, gradient tables, order and rounded clip spans.
Every recording starts with an identity transform and no clip. A failed
recording leaves an empty list. To keep a previous list until a replacement
succeeds, use `DisplayList::build` and swap it in after success.

`Context` alternates two command buffers so one frame can be presented
while the next is recorded. A buffer with another strong or weak reference
gets a fresh replacement. Previously published snapshots remain immutable.
The context can own a second strong reference to a frame's display list.
Use `Context::trim_memory()` to release the two cached references. Images
in the command stream are IDs. The frame continues to own its textures.

## GPU batch preparation

Each renderer keeps CPU space for packed instances (88 bytes each), layer
passes, draw commands, the nesting stack and offscreen target descriptions.
Only passes used by the current frame can submit draws. An empty frame
retains the capacity of previous layers, so hiding and showing a panel can
reuse those buffers. The CPU storage is shared by presentation and capture.
Prepared render bundles have independent storage and can be replayed in
any order. Call `Renderer::trim_memory()` under memory pressure or after
closing a large scene to release the retained space.

Rounded clips and multi-stop gradients share a CPU buffer. Its capacity and
the hash tables for repeated masks and color stops are reused. Each new
display list rebuilds its own mask links and stop addresses. Frames without
these effects upload no table. The `clip_bytes` and `gradient_bytes` counters
report the two parts of the upload separately.

The GPU still alternates two instance buffers. `FrameStats::uploaded_bytes`
measures the current payload and `vertex_capacity` reports GPU capacity
for the active slot. Neither value measures CPU allocation traffic.

## Widget frames

[Repeating the comparison without background builds](#repeating-the-comparison-without-background-builds) · [Example results](#example-results) · [Scroll without background builds](#scroll-without-background-builds)

`Context` reuses empty node, layer, image and animation maps. It builds
paragraphs in a second map and swaps them in after successful painting.
This preserves the last completed text geometry during declaration. Scratch
storage never owns a canvas callback between frames. Call
`Context::trim_memory()` to discard these buffers under memory pressure.
Previously returned frames still own their display lists and textures.

When a frame is dropped it releases its texture references, then offers
its empty lookup table back to the context. The context keeps at most one
table and takes it on the first CPU texture in a new frame. Frames with
no CPU textures leave the spare untouched. Both operations use a
nonblocking lock. If the slot is busy, a new frame can allocate its own
table and an old frame can free its storage. Trimming or dropping the
context detaches previously returned frames from the pool.

Run `cargo bench -p zest-widgets --bench allocations --locked` for mean
heap allocation counts, reallocations and requested bytes per pass. The
[allocation benchmark](../crates/zest-widgets/benches/allocations.rs) uses
a counting allocator in its own process. Bytes include positive growth
from reallocations. Use a memory profiler to measure peak and resident
memory. Timing benchmarks run separately with the normal allocator.

The first case checks zero heap allocations for a warmed low-level scene
of 256 borrowed buttons. The same bound applies to marking, checking and
acknowledging one dirty widget on a stable tree and to recording 10,000
quads again. The scroll case checks zero allocations for sync and projection
of 256 rows with nested rounded clips and the previous snapshot alive.
The text measurement case checks that repeating two intrinsic and two
definite widths on a warmed shape requires no heap allocations.
The virtual list case holds its viewport in the middle of 100,000 dynamic
rows. It mounts 27 rows including overscan, plus four pins. With numeric
keys, borrowed labels and `show_keyed_ref`, the warmed declaration, paint
and release of the previous frame must allocate zero times. Scrolling to
new records can still allocate for new identities and text layouts.
The other cases measure whole CPU frames while
holding the previous frame alive. They use 256 labels, buttons or panels,
or a clipped column of 256 buttons in a 530-pixel viewport. They check
that repeated frames reuse layout and text. Both panel cases check for
zero allocations, using borrowed keys or a separate scope for each
automatically keyed panel. Automatic keys up to 128 bytes fit on the
stack. Longer source locations use the full string on the heap and skip
the automatic-key allocation assertion. Use `-- --smoke` to reduce the
measured frames from 72 to four.

The text cases compare owned and borrowed captions and include 256
distinct borrowed strings. The borrowed label and button cases and a
frame with 256 distinct CPU images must allocate zero times after warmup.
The benchmark also checks that dropping the previous frame allocates
nothing. Borrowed captions share a reusable UTF-8
buffer for measurement and positioning. Owned strings move into the frame.
When `single_line()` or `ellipsize()` replaces a hard break, normalization
creates a new string. The low-level scene stores accessible names
separately. `Context::trim_memory` releases the shared text buffer.

Natural text measurement, menu sizing and painting use the same shape
cache. Lookup borrows the label and includes font size and weight. A scale
change clears the cache. Wrapped and ellipsized paragraphs retain separate
layouts per width. Only entries used in the current frame survive the sweep.
Short labels keep a single bitmap handle inline. Large paragraphs visit
only tiles intersecting the local clip, in row order. The cache owns the
pixels, so cloning a short canvas label does not copy its bitmap or allocate
a vector of handles.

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

### Repeating the comparison without background builds

On Windows, first build the benchmark and copy the path of the printed
`frames-*.exe`. Run the [measurement script](../crates/zest-widgets/benches/quiet.ps1)
with that executable after the build finishes.

```powershell
cargo bench --locked -p zest-widgets --bench frames --no-run
.\crates\zest-widgets\benches\quiet.ps1 -Executable "<path to frames.exe>" -MaxWaitSeconds 1200
```

The script waits for Cargo, compiler and linker processes to exit. It checks
again after a quiet interval, samples activity every 100 ms during each
trial and discards trials that overlap a detected build. It runs the cache
off, on, on, off, off, on and reports the median of three values for each
percentile in milliseconds. A timeout invalidates the incomplete series.
The script never pauses or interrupts another process.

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
this sample. See the [repeat measurement](#scroll-without-background-builds) below.

The work counters were identical across runs for each setting. Redraw and
Animate reused layout and all text pixels. Edit and Scroll each shaped and
rasterized one label per frame. Jump shaped 18 and rasterized 14. Of 30,800
glyph requests during Jump, 30,792 hit the mask cache. The masks used
12 KiB rounded up and the peak frame held 215 KiB of text pixels. These
short labels share many glyphs. Large fonts and varied scripts can yield
different hit rates. See [memory management](widgets.md#memory-pressure).

### Scroll without background builds

On 2026-12-13, two series on the same Windows i7-6950X setup used Rust
1.100.1 and the High Performance power plan. Both used one optimized
`frames` executable. The [script](../crates/zest-widgets/benches/quiet.ps1)
discarded one trial in the first series when another build started. All
12 accepted trials ran without detected build activity. Each row summarizes
three runs of 200 measured frames after 24 warmup frames. Times are in
milliseconds. The last three columns are medians of the per-run percentiles.

| Series | Cache | Individual p95 values | p50 | p95 | p99 |
| --- | --- | --- | ---: | ---: | ---: |
| 1 | Off | 0.417, 0.396, 0.395 | 0.379 | 0.396 | 0.424 |
| 1 | On | 0.347, 0.333, 0.329 | 0.311 | 0.333 | 0.350 |
| 2 | Off | 0.397, 0.402, 0.395 | 0.379 | 0.397 | 0.421 |
| 2 | On | 0.330, 0.334, 0.342 | 0.311 | 0.334 | 0.360 |

The cache reduced scroll p95 by about 16% in both series. Each frame still
shaped and rasterized one new label. With caching, 2,192 of 2,200 glyph
requests per run hit the mask cache. The earlier slowdown did not recur,
so the scrolling code was left unchanged. These results apply to this
list and font configuration. They do not establish what caused the
earlier spike.

## GPU checks

Run the hardware tests explicitly. These cover nested clipping under
rotation, translated controls, blur, atlas previews, multi-stop gradients,
isolated layers, custom WESL images and timestamp readback. See [profiling](devtools.md#reading-the-graphs) for
the meaning of each timing and the limits of the GPU percentage.

```sh
cargo test --locked -p zest-gpu --all-features --test effects --test gradients --test layers --test material --test profile -- --ignored --nocapture
```

Run the interactive examples in smoke mode with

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
