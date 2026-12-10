# PERF-03 single-channel research

**Recommendation.** Carry the 16-row optional-page prototype into the shipping candidate comparison once PERF-02 completes. A 4 MiB document containing 1,712 dispersed chip rows saved 14.14 MiB at the whole-editor live Rust peak. The simpler lazy-dense alternative saved nothing on that fixture. Both saved 16.98 MiB on each original 4 MiB fixture with zero widget rows. These measurements establish a transient allocation benefit. Windows private commit, native interaction latency, and independent acceptance remain gates.

Baseline `754c6950fd5ff54d1e7085ac3f9d5931357d8d9b` includes exact initial row reservations. Experiments ran on an isolated Linux worktree with the previously frozen publication observer `d0ce0eef5bf83becd4ba88585d92ae904a40170b`, allocator and fixture pins recorded in its manifest. Each peak ran in a separate process with the full publication census disabled. The additional diagnostic controls were applied to all three versions. [Build and replay](../scripts/perf03/README.md) · [Raw receipts](evidence/perf03-widgets/raw.zip) · [Results and executable hashes](evidence/perf03-widgets/results.json)

## Storage and ownership

The existing widget channel stores one 104-byte `Option<Block>` for every logical line until painting consumes the prepaint output. All three writers append in row order, including empty placeholders and cached grid rows. The widget channel has no mutable row backpatch. Fenced-code backgrounds, table extents, and gutter data use their original channels. Painting still creates the original published widget/table booleans and chip metadata used by selection and hit testing.

The paged version keeps a logical length and a directory of optional boxed arrays of 16 actual legacy payload slots. An empty append only increments the length. The first widget in a page allocates that page; the directory can omit its trailing absent pages. An indexed lookup uses integer page/slot arithmetic. The two positive-only image and property-panel hitbox passes iterate allocated pages in original row order. Logical iteration, in-range absence, and out-of-bounds behavior are preserved. No new references survive painting. Lazy-dense allocates the original exact-capacity vector on the first widget in a document and backfills preceding empty slots.

| Fixture | Dense peak, MiB | Paged peak, MiB | Lazy-dense peak, MiB | Paged backing on first publication |
|---|---:|---:|---:|---:|
| Original 100 KiB plain, 4,179 rows | 5.580 | 5.166 | 5.166 | 0 B |
| Original 4 MiB plain, 171,195 rows | 125.039 | 108.060 | 108.060 | 0 B |
| Original 4 MiB formatted, 171,195 rows | 116.359 | 99.379 | 99.379 | 0 B |
| Equal-size 4 MiB with 1% dispersed chips | 126.970 | 112.833 | 126.970 | 2,979,840 B |
| 4,096 empty widget slots | 5.436 | 5.030 | 5.030 | 0 B |
| 41 dispersed chips | 5.473 | 5.134 | 5.473 | 70,784 B |
| 41 consecutive chips | 5.473 | 5.073 | 5.473 | 7,056 B |
| Alternating 2,048 chips | 7.342 | 7.344 | 7.342 | 428,032 B |
| 4,095 chips and one decoded image | 9.490 | 9.492 | 9.490 | 428,032 B |

The 4,096-row dense buffer is 425,984 bytes. The dispersed positive fixture used 41 pages, 656 payload slots and a directory capacity of 320 pointers; the clustered control needed three pages and 48 slots. Fully occupied pages used 256 boxes and 256 pointers. For the 4 MiB dispersed fixture, the dense buffer was 17,804,280 bytes. Pages used 27,392 payload slots and a directory capacity of 16,384 pointers. The backing byte counts include allocation capacities of both directory and payloads and exclude allocator metadata and independently owned nested strings or texture pixels. The measured full-editor peaks include nested Rust allocations. The small property-panel peak was 2.598 MiB dense and 2.724 MiB paged, with only 448 bytes of the difference explained by the row-buffer geometry in its first publication. Its peak differential has no further attribution here.

After painting, settled live bytes on the original plain and formatted documents were 46.23 and 50.17 MiB, respectively, in both implementations. At post-close they were 2.48 MiB. Equal retained memory agrees with temporary ownership of this particular channel. A Linux GPUI test window and Rust-requested live bytes cannot establish shipping Windows private commit or long-term GPU/allocator retirement.

## Correctness

Six geometry digests and the source digest matched for 16 fixtures, 156 publications per variant, including edits, checkpoint, durable save, Undo and closure. Nine unaffected arrays kept their exact capacity and zero growth at all measured non-placeholder publications. The widget slot in the former growth counter explicitly measures paged directory capacity. The accompanying physical census records logical rows, box count, physical payload slots, directory slots and backing bytes. It never substitutes logical row count for capacity.

The formatted reference reached 85,596 cached-grid append rows. The code-fence/property/table control produced a real property panel. Real decoding changed the dedicated ready-media fixture from no published block images to 18. Another fixture achieved literal 100% occupancy with 4,095 chips and one decoded image. The test provider accepted only the recognized `=` math formula and returned an 11 × 7 equals-sign raster. The editor published one display-math image and one inline math payload alongside a chip. The provider tests the vendored editor contract; nxmd does not install a formula rasterizer in this build. Positive types, ordering, coordinates, image bytes, text runs, source maps and grid fields matched. The ordinary navigation tests include hit-testing a painted caret after decode, oversized images, hidden text and table reveal. Each version recorded 69 passes with two unrelated, explicitly ignored scaling tests.

## Interaction and lookup costs

Each of three counterbalanced process groups per fixture and variant ran two warmups and 20 measured reveal/selection-copy/edit/Undo cycles at 1,024 rows. The controls alternated head/tail anchors using production Stage 3 receipts, checked the painted caret and exact UTF-16 hit-test index, checked copied text and Undo source, and verified saved file bytes. All 36 processes passed. Only the vendored editor was compiled with optimization level 2 for these GPUI and lookup timings. The surrounding test binary and observer affect absolute measurements.

Median of the three per-process p95s, in ms, for reveal / selection-copy / edit-draw / Undo-draw:

| Occupancy in the 1,022 middle rows | Dense | Paged | Lazy-dense |
|---|---|---|---|
| 0% | 21.87 / 13.39 / 14.46 / 13.55 | 12.63 / 8.38 / 8.72 / 9.33 | 12.33 / 8.74 / 8.41 / 9.23 |
| ≈1% | 12.79 / 8.08 / 8.19 / 8.68 | 24.72 / 11.95 / 10.73 / 13.08 | 13.19 / 8.21 / 8.76 / 8.40 |
| 50% | 32.65 / 18.36 / 18.21 / 18.96 | 35.29 / 19.95 / 23.98 / 23.59 | 29.57 / 17.91 / 16.17 / 18.53 |
| 100%, excluding two ordinary anchors | 40.76 / 22.78 / 23.19 / 26.02 | 41.09 / 26.11 / 24.92 / 22.59 | 41.95 / 23.40 / 23.97 / 23.26 |

Four single-pair paged slowdowns exceeded `max(15 ms, 10%)`. In the third 1% pair, reveal rose from 12.786 to 30.957 ms, edit from 7.526 to 26.734, and Undo from 7.594 to 24.488. In the second full-chip pair reveal rose from 40.759 to 57.382. No operation on a given occupancy crossed in two pairs. All original observations are retained. The candidate needs matched native timing, particularly on sparse and dense widget documents.

Each lookup sample reads 524,288 actual widget slots sequentially or via a deterministic permuted sweep, with nine samples per optimized diagnostic process. On 50% occupancy, median sequential/random ns per lookup were 0.79/1.28 dense, 1.28/2.00 paged and 0.76/1.40 lazy-dense. All permutations agreed on positive counts. The small per-read overhead merits keeping the change specific to widgets. The measurements do not support generalizing the representation across all row channels.

A preliminary shared-target build had identical executable hashes because Cargo reused an output across checkout paths. It was rejected before measuring either version. Fresh source timestamps plus freezing under the Cargo lock produced distinct dense, paged and lazy binaries; runtime physical-slot and payload assertions distinguish their actual behavior. The diagnostic work preserves the existing F4 monitoring conditions and the historical EOF/selection observations.
