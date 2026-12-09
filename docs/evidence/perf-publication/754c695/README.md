# PERF-02 GPUI geometry and allocation controls

The measured production source was `754c6950fd5ff54d1e7085ac3f9d5931357d8d9b`. PERF-01 production source `87165227fec4bfec7616d21b75007fe9c8a50362` and integrated closure commit `9dff31a4ed73195d73b17e9bba365cebd7929788` have identical application, dependency and test trees. The published baseline measurements use the former SHA. The candidate replay used a fresh archived checkout, the frozen `d0ce0eef5bf83becd4ba88585d92ae904a40170b` full-publication driver, and Rust 1.99.1 on Linux x86-64. [Baseline raw results](../8716522/results.json.gz) · [Run instructions and hash fields](../../../../scripts/perf-oracle/README.md)

All **177 positioned results** across 19 fixture byte streams matched baseline in six ordered field digests, including wrapped glyphs and styles, vertical geometry, source projections, media, table cells and RTL. The 3,592,719 row observations include the tails of the original 4 MiB fixtures. In three fresh tail-control launches, two equal 8,193-row streams matched and a one-byte final glyph change changed the glyph and source digests. The ready-image sequence drew the decoded fixture with up to 18 image widgets. Each of the 38 census or peak processes ran the workspace edit, checkpoint, save, Undo and saved-byte check. The supplementary candidate suites passed 69 workspace navigation tests and 140 editor tests. Exact shipping package and native Windows behavior use separate measurements.

| Quantity | 4 MiB plain | 4 MiB formatted |
|---|---:|---:|
| PERF-01 tagged live peak, bytes | 161,481,236 | 151,581,062 |
| PERF-02 tagged live peak, bytes | 131,113,136 | 122,010,754 |
| PERF-02 tagged peak, MiB | 125.04 | 116.36 |
| PERF-02 live after close, bytes | 2,604,700 | 2,605,128 |
| Initial logical rows for both sources | 171,195 | 171,195 |
| PERF-01 slots per vector | 262,144 | 262,144 |
| PERF-02 slots per vector | 171,195 | 171,195 |
| First-pass push-induced growth across ten vectors, PERF-01 → PERF-02 | 160 → 0 | 160 → 0 |

All ten buffers at first full construction together consumed 46.37 MiB instead of 71.00 MiB. The formatted fixture included 85,593 cached-grid writes and 85,602 ordinary writes. Both census-disabled allocator peaks passed the 145 MiB fixture gate. The source and field values were checked independently of capacity. These allocation measurements count Rust payload and exclude allocator headers. [Raw traces and build receipts](raw.zip) · [All reductions](results.json.gz) · [Baseline/candidate comparison](comparison.json) · [Machine-readable summary](summary.json)

**Retained EOF failure.** The original strict scale-2 assertion still failed at byte 4,194,304 on both candidate structures and on both PERF-01 negative controls. The captured FRAME, DELTA, REJECT and RECEIPT lines were identical across sources for each fixture. The second post-scroll comparison still reported 0.3000183 logical pixels beyond the boundary and the terminal receipt remained Unavailable. The 100 KiB control reached all six destinations on each subject. The EOF driver was `a406b7b20a8688ea2730d486eb8d80a2aef67a16`, with its existing assertion and rendering diagnostics. These results retain the previous P2 for PERF-04. They do not measure physical display scanout. [Strict logs, sample commands and source stamps](strict-replay.zip)
