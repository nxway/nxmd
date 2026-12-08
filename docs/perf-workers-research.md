# Incremental editor work, search and file verification

**Keep the current production paths.** A revision-aware update removed two measured whole-document line-index rebuilds after two edits. It did not deliver a repeatable reduction in time from a committed edit through the next workspace draw. Reusing the line-slice array across five Markdown analyses produced equivalent structural data, with mixed frame costs. A 64 KiB reusable read buffer preserved external conflict detection on the Linux controls and produced no consistent reduction in polling CPU.

These are isolated research decisions for PERF-06A, PERF-06B and PERF-07. The subject branches from remotely verified main `eaeba7f25ab5582e90d122bec162a4e568f7a470`. Experiment source `97dcda77c1d239afa226db46e3d3699d09860b79` built Linux test executable SHA-256 `b1c48105627f9b12e8e81afaab8b5e093a2a684abf7cdba39319ca9e7244738e`. All timing modes used those same bytes. This baseline predates the ordered PERF-01 through PERF-03 production decisions. Independent production acceptance and integration do not apply to these research branches.

## PERF-06A and PERF-06B in the editor

The existing editor discards its LF-start array on every displayed content revision. The isolated alternative takes a populated array during a known single replacement, removes starts corresponding to deleted LF bytes, inserts starts for replacement LF bytes and shifts surviving suffix offsets by the exact byte delta. It reinstalls the array only across the immediately following revision. Undo, Redo, whole-source replacement, composition resolution, unknown multi-step commands and unpopulated indexes retain the lazy full scan. This change uses the existing index and revision counter. A middle edit still shifts every later line start.

A second mode consumes the original revision's `split('\n')` slice array for tables, Mermaid, math, properties and alert folds. Ordered-number and fence calculations already consume those lines. All five analyses still scan the full document. No cross-line invalidation or persistent parser state was introduced. A separate oracle compares all table fields, math regions and source, Mermaid ranges and strings, ordered numbering, fold ranges, properties and fence parity with the original independently split full scans.

Every mode ran four seeded sequences through the actual editor. Each seed checked 601 states spanning insertion, deletion, replacement, Unicode and directional text, CRLF, BOM, Undo, Redo, reset, whole-document splice, IME preedit updates, cancellation and commit. At each state the full byte array of line starts equalled an independent enumeration of LF bytes, the structural data equalled full recomputation, and the transcript captured displayed text, committed text, caret and source revision. Each seed had the same transcript digest in all three modes. In total there were 2,404 equivalent states per mode. These controls use the GPUI native input-handler API on Linux.

The timing probe opened a disposable Markdown tab, drew three settling frames, then alternated adding and removing `x\n` near one-eighth, one-half and seven-eighths of the source. It required a current row publication and exact original bytes after every removal. Each of three fresh process triplets rotated the mode order. The first two of 12 actions per process warmed the path. There were 270 measured actions across 27 processes. The following entries are medians of the three per-process medians in milliseconds. “Frame” includes the committed workspace update, any work it triggers, and one explicit GPUI workspace draw.

| Fixture | Mode | Edit CPU | Frame CPU | Frame elapsed | Frame CPU p95¹ |
|---|---|---:|---:|---:|---:|
| 100 KiB plain | Current | 10.3 | 19.8 | 72.4 | 24.5 |
| | Incremental LF | 10.5 | 19.5 | 83.9 | 24.4 |
| | Shared lines | 9.9 | 19.5 | 90.2 | 51.9 |
| 1 MiB formatted | Current | 53.5 | 84.1 | 357.4 | 110.4 |
| | Incremental LF | 54.0 | 85.3 | 279.9 | 114.6 |
| | Shared lines | 44.2 | 81.6 | 301.8 | 124.0 |
| 4 MiB formatted | Current | 178.3 | 310.5 | 1111.1 | 582.6 |
| | Incremental LF | 189.4 | 323.6 | 1035.2 | 396.8 |
| | Shared lines | 182.2 | 335.4 | 1042.9 | 428.7 |

¹ Median of the per-process nearest-rank p95s, ten measured actions per process. Per-action wall/UI CPU times and complete process distributions are in the raw evidence.

At 4 MiB the within-triplet median UI-thread frame CPU changes for incremental LF were **+13.1, −95.3 and +74.7 ms**. Shared lines changed them by **+36.5, −85.2 and +55.9 ms**. Reference process medians alone ranged from 279.5 to 406.2 ms. At 1 MiB, incremental LF changed frame CPU by +12.9, −1.9 and −0.7 ms. The 100 KiB changes ranged from −0.6 to +3.8 ms. The measured Linux process high-water RSS ranges at 4 MiB were 392.4–402.2 MiB for the current method, 402.2–402.4 MiB for incremental LF and 391.3–402.6 MiB for shared lines. A full transaction's published geometry and frame work dominate these measurements.

We repeated the entire rotating order after competing builds retired, adding 27 fresh processes and 270 measured actions. Only 2 of 553 CPU quota periods were throttled across this follow-up. At 100 KiB, the three process-median frame CPU values aggregated to 13.11 ms current, 13.06 ms incremental LF and 13.40 ms shared lines. At 1 MiB they were 63.28, 61.15 and 61.53 ms. At 4 MiB they were 283.44, 264.22 and 255.90 ms. Thus both alternatives improved the large-fixture median in this cohort. Within-triplet 4 MiB frame CPU differences were **+13.24 / −18.58 / −34.36 ms** for incremental LF and **+2.83 / −25.15 / −27.54 ms** for shared lines. The corresponding medians of the per-process p95s were **336.91 / 472.80 / 453.86 ms** for current / incremental LF / shared lines. One 1 MiB shared-lines cohort also showed an elevated p95. With ten retained actions, that per-process p95 is the slowest observed sample. The slowest actions occurred at different offsets and in different edit/draw phases. The favorable follow-up medians and the variable tails both matter. The two cohorts do not establish a sufficiently repeatable end-to-end benefit for promotion.

Separate phase logs demonstrate that the intervention ran. On the 4 MiB two-edit control, the reference rebuilt the index once on open and once after each source mutation. The incremental mode recorded one open-time rebuild and two splice updates. Every mode rebuilt all structural data exactly three times, once per revision. Seven of eight prepaints reused their compatible measured geometry. One prepaint took the fallback shaping path. Unchanged repaints reused the structural scan and index. These observations identify bounded reuse and full-revision work without assigning all shaping time to parsing. The alternative sharing line slices changes temporary allocation lifetimes. Exact requested heap impact was not measured.

## PERF-06B in the catalog and search workers

Three independent disposable vaults each contained 512 notes across 32 subdirectories. The real catalog worker installed filesystem watches and published a ready snapshot. Each process scanned the catalog 12 times with the production bounded disk worker. Every run read 512 files, counted 1,024 matches for `STRASSE` against `Straße`, and exactly matched paths, original UTF-8 byte ranges, line numbers and snippet ink for all 500 displayed rows against the fixture oracle. The visible-row cap did not stop counting remaining matches.

| Phase in the complete scan | Process 1 median | Process 2 median | Process 3 median |
|---|---:|---:|---:|
| Complete worker, ms | 79.0 | 91.9 | 71.8 |
| Containment, identity and reading, ms | 68.8 | 43.8 | 34.9 |
| Exact source SHA-256, ms | 4.1 | 5.7 | 23.5 |
| Unicode literal matching, ms | 3.7 | 11.1 | 7.1 |
| Clone directory map for iteration, ms | 0.006 | 0.006 | 0.006 |

These are separate wall-time medians for the last ten scans of each process. The phase medians need not sum to the total median. Reading and pathname/handle verification were measured together. This warm, small-file corpus does not decompose the historical 50,000-note result or establish a safe filesystem shortcut. A single-directory update shared 32 of 33 entry arrays with the preceding immutable snapshot in all three runs. Actual catalog publication, including image index rebuild and map clone, took 20–50 µs on these 33-directory snapshots. Each addition of one Markdown file replaced the image index, even though its contents were empty. No measurement here justifies a new persistent catalog or fingerprint cache.

The live Find control searched 84,000 bytes for `STRASSE`, `👩` and `zz`. Every query published 3,500 exact source ranges, including full graphemes for partial emoji matches. All three background queries shared the same immutable source allocation for that revision. Editing the note created a new allocation and produced 3,501 matches for the active query. The read-only probe retained the previous allocation long enough to compare identities. Three fresh processes verified the same ownership transitions. Existing Find, navigation and vault-search suites cover cancellation, alias changes, dirty authority, vault lifetimes, IME and result activation.

### Retained search assertion

The first existing vault-search suite on the experimental binary's reference mode passed 14/15. During a remove/recreate sequence, the expected three matches for `strasse` temporarily read as one. In five fresh processes the original assertion passed on that binary. A full unchanged retry passed all 15 vault-search, 11 Find and 31 navigation controls. Each experimental editor mode also passed those same 57 controls. The original, uninstrumented S4.5 acceptance executable passed 16/17 isolated repetitions of that test. The one failure checked for the transient “unavailable” message after result activation, a different assertion. The S4.5 binary was built at `efaa766fbae47b00841156523f7420143d6d9f7f`, which differs from the verified main only in ROADMAP.md. Its original locked suite also passed this test.

A separate accepted-source observer retained the exact assertions and logged the search plan revision, disk bytes, catalog membership and current results. In 12 ordinary observer runs it passed. A controlled ordering then allowed the real watcher to publish the prior rename before the next write recreated the file. The three ordinary controls passed. All three delayed runs reproduced the original one-versus-three assertion. The file existed with the expected bytes, the search plan correctly represented catalog revision 3 with no `left/A.md` entry, and the UI reported one match from `right/A.md`. Six separate convergence probes observed the restored path in revision 4 after 201–207 ms and returned all three matches. Three additional probes kept the query unchanged and called the normal workspace tick. The active results automatically returned to three after 205, 209 and 205 ms of watcher republication. The initial failing process did not log its catalog revision. The experiment demonstrates a real ordering that produces its result and the subsequent catalog recovery. The separate “unavailable” message failure remains a timing observation, with no tab opened in that run.

## PERF-07 during a periodic workspace tick

The alternative keeps one 64 KiB buffer per workspace. The ordinary and experimental paths both resolve the vault-relative target, preserve the Windows pending-transaction check, read through EOF, compare all baseline bytes and signal errors through the existing tab conflict state. Only the polling branch selects the reusable slab. Saves, rechecks before commit, file moves, journaling and recovery retain their original code. The comparison uses the full workspace tick, including its other polling and scheduling work.

Each of three fresh process pairs performed six warmup sweeps and 30 measured sweeps. Tests forced a due tick on the same thread, without waiting two seconds between samples. These are warm-cache application CPU measurements. They do not measure physical disk throughput, live notification latency, Windows sharing or steady native handle counts.

| Open notes | Current UI CPU medians, ms | Scratch UI CPU medians, ms | Current wall medians, ms | Scratch wall medians, ms |
|---|---|---|---|---|
| 100 × 8 KiB | 0.944 / 0.789 / 0.757 | 1.040 / 0.795 / 0.914 | 3.222 / 1.260 / 0.887 | 1.544 / 1.050 / 1.283 |
| 4 × 1 MiB | 0.368 / 0.357 / 0.427 | 0.562 / 0.758 / 0.310 | 0.417 / 0.435 / 0.536 | 0.747 / 2.275 / 0.359 |

The lower-load follow-up repeated all 12 processes. For 100 × 8 KiB, scratch improved median sweep CPU in each pair, from 1.814 / 1.670 / 1.577 to 1.241 / 1.189 / 0.735 ms. Its largest saving was 0.842 ms per nominal two-second sweep. For 4 × 1 MiB, scratch increased median CPU in every pair, from 0.257 / 0.308 / 0.352 to 0.330 / 0.323 / 0.377 ms. Across the two cohorts, the small-note improvement depended on conditions, and five of six large-note pairs used more CPU with scratch.

All 24 launches detected first/last-byte substitution, truncation, extension, atomic same-length replacement, empty and missing files, and a symlink outside the vault pointing to identical bytes. Six changed-file cases explicitly restored and checked the original modification timestamp. Each restoration cleared the test issue and passed a fresh, complete application check. Sampled Linux process high-water RSS during the 4 × 1 MiB scenario ranged from 122.2 to 123.3 MiB for the current path and 123.0 to 123.3 MiB for the reusable slab. Those readings include opening and rendering notes. The experiment bounds the read buffer but did not demonstrate useful savings for the running application.

## Platform and evidence

All experiments used Linux x86-64 on an AMD EPYC 9V74, a shared two-CPU quota and an 8 GiB cgroup. Rust 1.99.1 built locked dependencies, with opt-level 2 for nxmd and zorite-editor and the normal test profile for dependencies. The GPUI workspace measured 780 × 360 in the edit probe. CPU contention affected elapsed times. The main measurement driver enforced a 240-second deadline and a 2,000,000 KiB RSS guard per process. Isolated search-assertion replays had a 60-second timeout. The resource samples record Linux VmHWM and have different semantics from Windows private commit, allocator live payload and native GPU resources. The original 4 MiB formatted fixture SHA-256 is `2465c3c18783311b3e4ec292bc6727f5dfed08144c9c0b4a2037779e8e83b76e`. Other fixture digests, executable hashes and parameters appear in the raw run receipts. This research provides no new shipping Windows budget, physical IME or F4 monitoring result.

[Replay scripts](../scripts/perf-workers/README.md) · [Per-process summaries](evidence/perf-workers/summary.json) · [Full logs, attempts and manifests](evidence/perf-workers/raw.zip)
