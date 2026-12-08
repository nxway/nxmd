# Why a 4 MiB nxmd note can peak near 700 MiB

## Engineering decision

**The dominant cost is the allocation backing the text-decoration list for each independently shaped logical line.** On the 4 MiB plain fixture, cold layout created 171,195 distinct wrapped-line objects. GPUI 0.3.12 reserved 32 decoration records of 92 bytes for each object. This committed the Rust allocator to **480.65 MiB of requested payload for 10.01 MiB of used records**. Equal-byte formatted Markdown used the same number of logical rows, but repeated table rows shared shaped objects. Its decoration vectors requested 240.34 MiB for 2.50 MiB of used records.

**Approximately 471 MiB of plain-text Rust payload is realistically avoidable on this fixture.** A disposable Windows build ran twice with the same executable hash and the same workload. Changing only the initial capacity of the decoration vector reduced its whole-process private peak from **713.7 to 216.6 MiB** and its allocation high-water mark from **625.3 to 154.4 MiB**. Dynamic growth for additional decorations remained enabled. The Windows comparison had one process per fixture and mode. Three independent production processes per fixture establish the shipping reference.

**Recommendation.** Seek separate authorization for a small upstream-compatible decoration-capacity change and a candidate retest. Keep row-vector presizing as a separate, smaller opportunity. This evidence does not justify changing Undo, recovery, Unicode mapping or the rendering architecture. B01 remains relevant to long edit histories. No Undo entry existed at the cold allocation peak.

## Subjects and evidence

| Subject | Identity and use |
|---|---|
| Accepted main | `eaeba7f25ab5582e90d122bec162a4e568f7a470` |
| Shipping x64 package | Source `efaa766fbae47b00841156523f7420143d6d9f7f`. Main differs only in ROADMAP.md. Workflow 47986520110, artifact 16134982776. |
| Shipping hashes | ZIP `0725d0118db6490eab9b89bd9518830b3b5ea7052c6b123ded6942effe29a324` · executable `402585a5b00e46afa61d97ddf068dc336c6aab206c974dfa3dd58230a6aeac13` |
| Starting diagnostic record | `80283d71617217872e0d33121726cc6c9885ab47`. This branch inherits its drivers and preserves that evidence. |
| Windows site-attribution build | Executable `06bf5db4e3c7e851d32adf31b1d19405546b78ad3ccf08addabbc69a93edddbf`, built from a disposable checkout of accepted main. |
| Windows reference/compact experiment | One executable `b3a16e3a7ecb87947e6732af2063780c2e9a31324bfc768e49a51829e520ca92`. A process-start environment switch changed only initial decoration capacity. |
| Dependency identity | Zorite editor 0.11.3, zorite-markdown 0.10.1, gpui-pre 0.3.12, gpui-bidi 0.1.1 and unicode-segmentation 1.13.3. The GPUI registry checksum begins `29db89613527`. |

Each shipping job hashed the downloaded archive, source stamp and actual executable before launch. The package and all fixture paths were disposable. The Windows runners used four logical processors, about 16 GiB RAM, Server 2025 build 26100 and a virtual Hyper-V display. The source-attribution binaries used locked dependencies and rustc 1.100.1 on Windows. The Linux GPUI test backend used rustc 1.99.1 and glibc. All units below are binary MiB unless specified. [Package](https://github.com/nxway/nxmd/actions/runs/47986520110/artifacts/16134982776) · [Original stress report](full-system-torture-test.md)

## Reproduction on the shipping executable

Both files contain exactly 4,194,304 bytes, 171,195 logical lines and 3,880,450 extended graphemes. The original generator mixes LF, CRLF, CJK, a combining sequence and emoji. The plain control replaces only the ASCII characters `#*|` with `x`. The two SHA-256 values are `2465c3c18783311b3e4ec292bc6727f5dfed08144c9c0b4a2037779e8e83b76e` (formatted) and `4f6acdee298e24de088a12646bd976210d9bea637a63bad5f4e758a1604c2cee` (plain).

Each launch started on a neutral note, opened the large note through Explorer, settled 120 seconds, sent Ctrl+Home, waited two seconds and completed three character/autosave/Undo cycles. It then selected all, copied the entire source, closed the tab, waited 120 seconds and replaced the vault. Each save and Undo had an exact-byte oracle. Each clipboard comparison required the entire expected string.

The previous one-second sampler observed **619.9 MiB** on plain text 120.01 seconds into the series, about two seconds before the first typed character. It already observed about 596 MiB in the first second. The older trace does not resolve the exact Ctrl+Home boundary. The fresh external sampler recorded private commit, working set and virtual bytes with median gaps of 13–16 ms. It found higher peaks on **all six successful runs**. Paint and session acknowledgment were timed separately. The operating system's internal sampling and the observed maximum gap of 105 ms can still hide a short peak.

| Shipping phase | 4 MiB plain, three launches | 4 MiB formatted, three launches |
|---|---:|---:|
| Neutral note, before open | 36.8–39.4 | 35.7–38.1 |
| Target accepted into the session | 60.7–66.2 | 62.0–69.7 |
| Whole-process private peak | **694.9 / 697.4 / 702.3** | **443.6 / 445.2 / 462.0** |
| Open, idle at 120 s | 97.0 / 97.6 / 595.9 | 346.1–348.0 |
| Two seconds after Ctrl+Home, before edit | 97.9–102.1 | 98.6–99.5 |
| First character sent | 120.7–124.4 | 125.9–128.1 |
| First autosave observed | 154.5–206.1 | 160.2–199.8 |
| First Undo durably restored original | 145.3–201.7 | 142.2–208.7 |
| Full selection / exact copy | 147.5–202.2 / 150.5–159.4 | 131.4–156.9 / 123.9–173.6 |
| Tab closed, first observation | 76.0–87.0 | 97.4–102.8 |
| Closed at 5 / 30 / 120 s (medians) | 57.0 / 57.0 / 56.9 | 54.7 / 54.7 / 54.5 |
| Another vault installed, +5 s | 53.7–55.4 | 51.5–52.2 |

The maximum came from publishing/replacing layout before editing. In two plain runs it was reached directly after open. In one plain and three formatted runs it occurred in the interval from the 120-second sample through the Ctrl+Home redraw. A first fully shaped publication and its subsequent reduced publication briefly coexist. Idle wall-clock time alone does not ensure another compatible frame has replaced the first publication. The release executable exposes no callbacks for file decode, editor creation or shape completion. Those finer boundaries come from isolated builds. [Six shipping runs](https://github.com/nxway/nxmd/actions/runs/48062347474)

![Private commitment across six native executions](evidence/memory-ownership/shipping-timeline.png)

## Allocation ownership and call path

The application opens a target through `Workspace::open_destination`. `Document::from_bytes` retains baseline bytes and a UTF-8 string for transactional storage. `Workspace::make_tab` initializes the live editor. Tagged Windows measurements reached **14.7 MiB total live Rust payload** at the end of tab creation, including the rest of the process. The large increase followed that boundary.

1. `EditorElement` requests measured layout. On the first pass, the viewport band or cached row heights are unavailable. `shape_document` walks the logical rows to establish exact heights, wrap counts and source projections.
2. Ordinary source rows follow `shape_runs → WindowTextSystem::shape_text → process_line`. The pinned GPUI code creates a `Vec<DecorationRun>` with capacity 32 and moves it into the returned `WrappedLine`. Its capacity is independent of the text length, actual decoration count and GPUI's cache for the underlying glyph layout.
3. For this formatted fixture, equivalent table rows share glyph objects. The measured first pass held **85,602** distinct wrapped lines versus **171,195** plain. The two files have equal byte, line and grapheme counts. The first-pass capacity and the measured loss of 240 MiB when table sharing applies explain most of the structure difference.
4. Prepaint and publication retain the geometry required for caret, selection, hit testing, bidi and navigation. Once a viewport band and cached heights exist, offscreen text can use an empty placeholder with the correct height. On subsequent controlled Linux frames this fixture used **35 distinct wrapped lines for plain and 20 for formatted**. The first publication remains reachable until replaced. Large per-row arrays still exist on the smaller publication.

[Workspace opening](../src/ui/navigation.rs) · [Document representation](../src/vault.rs) · [Editor shaping, measurement and publication](../vendor/zorite-editor/src/element.rs) · [Pinned GPUI shape_text, line 734](https://docs.rs/crate/gpui-pre/0.3.12/source/src/text_system.rs#734) · [WrappedLine and DecorationRun](https://docs.rs/crate/gpui-pre/0.3.12/source/src/text_system/line.rs)

| Allocation site or owner | Plain / formatted at a near-high-water snapshot, MiB | Interpretation |
|---|---:|---|
| Text shaping, including decoration vectors | 480.8 / 240.4 | Direct per-object census identified 480.65 / 240.34 MiB of reserved decoration payload and 10.01 / 2.50 MiB of populated records. |
| Row-array allocation sites | 85.3 / 85.3 | Includes overlapping publications. One newly grown set of ten arrays occupied 71 MiB for 171,195 rows at capacity 262,144. |
| Prepaint / paint-publication allocations | 19.6 + 5.4 / 20.3 + 5.4 | Per-line transforms and published data. Shape outputs are moved into publication where the code uses `mem::take`. |
| Wrapped-line reference-counted owners | 11.8 / 5.9 | Outer wrapped-line allocation. Each object contains 56 bytes before reference counts and allocator overhead. |
| Storage-open and editor-source sites | 8.0 + 4.0 / 8.0 + 4.0 | The baseline, decoded text and editor string account for about three source-sized buffers here. |
| Structural scan / line index | 2.8 + 2.0 / 5.7 + 2.0 | Real row indexes and Markdown regions. Formatted has more scan data and lower total peak. |
| Other shaping / uncategorized Rust sites | 2.6 + 2.9 / 2.8 + 3.0 | Includes pass-local work and framework allocations outside an annotated call. |
| Undo/Redo, Find, recovery serialization and clipboard | 0 at this cold peak | One edit added a 4 MiB snapshot. The tagged Linux one-edit/checkpoint/save/Undo run recorded 8 MiB cumulative snapshot growth and 40.0 MiB cumulative growth at persistence sites. These bytes were allocated at different times. |
| Images, textures, native backend and operating system | No note image requests in these fixtures | The virtual GPU process counters returned zero dedicated and shared bytes at sampled checkpoints. Native COM, DirectWrite/DirectX, heaps and driver allocations are outside the Rust tagger. |

The row-array census measured 26 MiB for optional widgets, 12 for optional marks, 8 for optional bidi state, 6 each for backgrounds, table rows and inline-math vectors, 2 each for wrapped references, maps and wrap counts, and 1 for heights. A vector of mostly empty options still occupies storage for each row. This is a separate cost from the 32-entry decoration allocation. The raw ledger includes allocation counts, site payloads at each boundary, and **cumulative positive allocation growth** including realloc growth. Cumulative growth is neither peak nor simultaneous ownership.

For the repeated formatted Linux control, measured table-cell, column-metric and block-construction sites had gross growth of 1,296, 11,639 and 552 bytes respectively, with other table-related allocations in structural scans and shaped rows. Distinct content changes cache reuse. At 1 MiB, the repeated-edit native control observed 255.7 MiB after copying the distinct-row fixture versus 93.4 MiB for the repeated-row fixture. These measurements do not support removing immutable block reuse.

**Independent production heap evidence.** A PID-filtered Windows heap ETW session captured a 100 KiB plain open/copy/close control for 9.17 seconds with zero lost buffers or events reported. Of 29,764 allocation events, **4,686 requested exactly 2,944 bytes**, the size independently measured for 32 decoration records. Their cumulative requested size was 13.16 MiB. Size alone cannot identify each call site. The native trace, direct per-object census and isolated capacity experiment provide complementary evidence. The raw ETL retains stack-walk events. No source-symbolized claim is made for stripped release addresses. [ETW capture](https://github.com/nxway/nxmd/actions/runs/48063003596) · [Decoded provider events](https://github.com/nxway/nxmd/actions/runs/48064135974) · [Windows allocation-site build](https://github.com/nxway/nxmd/actions/runs/48061880940)

## Allocation, commit and retirement

Tags are set at actual Rust allocation sites and carried in a prefix until free. A reallocation keeps the original allocation's tag. Cross-thread frees charge back to that tag. Nested scopes take precedence. Counts cover requested payloads, excluding heap rounding, allocator metadata, the tag prefix and native allocations. Concurrent totals and category snapshots have a small sampling skew. The category vector is recorded at roughly 256 KiB increases, alongside the exact global payload high-water mark. The unmodified Windows release is measured externally.

At a tagged Windows prepaint/paint boundary, the plain process had **617.3 MiB** live payload and **711.3 MiB** private commit sampled 2.8 ms earlier. **94.0 MiB** was outside that payload ledger at the paired sample, including **2.63 MiB** live instrumentation prefixes. The corresponding formatted pair was **375.7 / 452.3 MiB**, separated by 1.4 ms, leaving **76.6 MiB**, including **1.54 MiB** of prefixes. The remainder includes native allocations, heap slack, code/data attribution differences and asynchronous sampling. Its breakdown is unresolved. A target-process private counter cannot tell which bytes are still reachable by editor objects.

The tagged Windows plain run peaked at 711.3 MiB private compared with 694.9–702.3 MiB across shipping runs. This bounds the observed difference for these executions. Prefix overhead, heap rounding, compiler configuration and runner variation prevent interpreting the entire difference as instrumentation cost.

In the shipping plain cohort at 120 seconds after closure, median private commit was **56.9 MiB**, working set **35.1 MiB**, total virtual size **5,201 MiB**, and reserved-only regions **4,979 MiB**. `VirtualQueryEx` classified about 52.5 MiB committed private-type regions, 69.3 MiB mapped and 101.1 MiB image. Region mapping totals and process private charge measure different things and must not be added as independent private owners. Native mapped image pages include shared mappings. [Shipping lifecycle and checkpoint receipts](https://github.com/nxway/nxmd/actions/runs/48062769332)

In a single shipping process, three successive opens of 4 MiB plain produced **57.6, 56.8 and 56.8 MiB** five seconds after each close. The final replacement vault was at **55.5 / 55.4 / 54.9 MiB** after 5 / 30 / 120 seconds. On the first open the observer detected changed pixels in the document body at 703.1 MiB. On subsequent opens it observed the corresponding frame at 622.4 and 708.6 MiB. The native session and source hash were checked separately. Two edits in that process had verified published draft text, autosaved bytes and exact Undo restoration.

The Linux matched control independently measured editor retirement. After a plain close and a drained GPUI frame, live Rust payload was **2.5 MiB**, essentially the 2.4 MiB warm state. Anonymous resident pages were still **574.2 MiB**. A diagnostic-only `malloc_trim(0)` after that checkpoint reduced anonymous residency to **3.6 MiB**. For formatted the corresponding sequence was **2.5 MiB live / 321.6 MiB resident / 31.4 MiB after trim**. This demonstrates substantial reclaimable allocator retention on this Linux run. The shipping Windows process was never trimmed. The original 157/151 MiB pre-exit samples cannot be interpreted as retained editor ownership.

A final Windows diagnostic kept sampling live allocation ownership every 100 ms through three real tab closes and the replacement-vault idle period. The last close settled at **3.05 MiB of live Rust payload** after five seconds. At 120 seconds after vault replacement, **3.06 MiB was live versus 54.49 MiB private commit**. The neutral process had 2.69 MiB live versus 39.29 MiB private. The net increase in reachable Rust payload was about **0.37 MiB**. The post-replacement **51.4 MiB** outside counted Rust payload includes the pre-existing platform baseline. Its exact division among native heaps, allocator slack and other process-private pages remains unknown. Category-tagged document, history and shaping allocations retired to below 0.1 MiB per category at that checkpoint. The reducer preserves the allocation samples on both sides of each OS measurement. Rapid edit and close transitions cannot be assigned a residual by blindly subtracting the nearest sample. Diagnostic executable SHA-256 `c4d53e1ce9adfc491c9efcaaed83bda9bbabd4e4f4e9fb7546803a8311bf1d21`. [Windows allocation retirement](https://github.com/nxway/nxmd/actions/runs/48063761006)

## Scaling and workload separation

![Scaling by size and equal-byte structures](evidence/memory-ownership/scaling.png)

| F4 plain source | 10 KiB | 100 KiB | 256 KiB | 512 KiB | 1 MiB | 2 MiB | 4 MiB | 6 MiB | 8 MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Shipping incremental peak above neutral (MiB) | 7.2 | 22.2 | 47.0 | 88.5 | 168.0 | 332.6 | 658.2 | 933.2 | 1,297.5 |

The 4 MiB column uses the median **paired** difference of the three original-replay processes. Other size cells are single launches of a controlled open/idle/close sequence. The peak covers the whole interval, which can include a frame requested by closure. At 4 MiB the paired median peak increment was about 165 times source size. This amplification includes allocations with a logical-row cost. Per-phase samples are available in the raw ledger. The 8 MiB fixture reached 1,336.4 MiB gross private. This is a characterization of the tested line structure, not a document size limit.

At **256 KiB**, the shipping increments were 2.5 MiB for long paragraphs (167 lines), 16.3 for mixed Markdown (6,049), 21.9 for a single ultra-long line, 47.0 for the original plain control (10,701), 32.4 for repeated tables at the same line count, 48.5 for distinct table contents, 70.8 for heading-dense text (18,079) and 131.9 for short lines (32,769). Combining/emoji text (2,260 lines) added 15.8 MiB. Mixed RTL (2,081) added 23.9 MiB. An unbroken 100 KiB line added 8.0 MiB. Lines and independently materialized decorations dominate the original case. For a single long line, shaping and per-glyph work matter even with one row. The design varied several content properties deliberately; individual Unicode effects cannot be extracted from these single cells. [Shipping scale controls](https://github.com/nxway/nxmd/actions/runs/48061501894)

Other workloads isolate different owners. For a 4 MiB long-paragraph note, successive shipping samples were **39.1 MiB warm, 57.7 open, 73.4 after select/copy, 96.4 after eight separate edits and explicit saves, 92.4 after Undo, 96.6 after Redo, 101.9 after Find navigation/dismissal, 97.7 with two open notes and 40.5 after closing both**. A two-byte paste was used to make each edit a separate Undo transaction. Search had a literal query and repeated Enter actions. Its process delta includes concurrent layout changes. The test did not attribute every search worker allocation. A full UTF-16 clipboard payload for the original plain fixture is 7.62 MiB including the terminator, before transfer buffers and OS ownership. [Separated edit, Undo, Find, multi-tab and reopen control](https://github.com/nxway/nxmd/actions/runs/48062347481)

B01 has a different lifetime. A full-text snapshot is retained with the Undo/Redo state while its editor is open. The accepted F4 control measured 256 snapshots totaling 67,206,912 payload bytes at 256 KiB. Eight independent 4 MiB edits can add roughly 32 MiB of source snapshots, before capacity and other state. One 4 MiB edit in our instrumented control added 4 MiB at the snapshot site. Coalescence and branch truncation affect the actual count. The cold peak preceded all of these edits. [F4 W3 and backlog disposition](f4-hosted-completion.md)

## Optimization feasibility and proposed targets

![Paired Windows capacity experiment and Linux retirement](evidence/memory-ownership/causality.png)

| 4 MiB case | Windows private peak, reference → compact | Windows live Rust high water, reference → compact |
|---|---:|---:|
| Plain | 713.7 → 216.6 | 625.3 → 154.4 |
| Formatted | 458.8 → 221.4 | 382.9 → 152.2 |

**1 · Right-size per-line decoration storage.** The experiment initially requests one slot for a nonempty line and zero for an empty one. The vector still grows for genuinely multi-style text. Every record, ordering rule, style and UTF-8 boundary is preserved. The same Windows executable passed exact source, clipboard, save and Undo oracles in both modes. The compact configuration also passed 316 existing Linux application, storage, projection, image and editor tests. Allocation reduction transfers directly into a smaller working set on the measured host. The first measured whole-document shape on Windows took 467 ms reference versus 180 ms compact for plain, and 155 versus 96 ms for formatted. These are single instrumented observations with an object census. The extra reallocation cost for unusually decoration-dense lines needs a dedicated latency comparison before adoption. A production proposal should prefer an upstream GPUI change or a narrowly documented vendored delta, and explicitly retest IME, selections, formatting, RTL, tables and navigation with the final binary.

**2 · Pre-size existing row arrays.** In a second Linux-only experiment, the ten vectors were reserved to the editor's known logical-line count. For 4 MiB plain their backing capacities fell from **71.0 to 46.4 MiB**. On top of compact decorations this reduced whole-workload payload peak from **154.0 to 125.0 MiB**. Formatted fell from **144.6 to 116.4 MiB**. The saved objects were spare vector capacity. The vectors retained the same entries and the source and Undo controls still passed. Risk is upfront allocation in contexts that would otherwise exit early. Native Windows latency and benefit for this second change remain unverified.

**3 · Defer larger representation changes.** Sparse widget/mark channels or viewport-bounded first shaping might reduce more memory. They would affect the exact global heights and mappings consumed by selection, tables, scrolling, hit testing, bidi, IME and navigation. This campaign measured their current allocation, not an achievable saving from a different design. The same evidence offers little justification for deduplicating the 4 MiB storage baseline or reworking recovery. Long-lived Undo byte budgeting remains a separate B01 decision.

**Proposed future validation targets, subject to owner approval.** For the 100 KiB ordinary F4 control, use **≤32 MiB incremental private peak above a matched neutral tab** as an initial no-regression target. The shipping control observed +22.2 MiB and the compact Linux control peaked at 6.8 MiB total Rust payload. For both original 4 MiB fixtures, propose **≤260 MiB whole-process private peak** under the specified clean runner and **≤180 MiB live Rust peak** in the diagnostic build. These allow headroom over the observed 207–221 MiB compact Windows peaks and 152–155 MiB payload. Validate in at least three fresh processes per fixture, with the original and a decoration-dense control, identical viewport, 10–16 ms sampling, exact-byte oracles and latency monitoring. These are engineering targets for a future candidate. They do not revise the accepted F4 limits or apply to arbitrary long-line files or saturated Undo histories. [Paired Windows experiment](https://github.com/nxway/nxmd/actions/runs/48062529507)

## Limits and replay

The six primary processes used one shipping hash. The extra workloads and implementation counterfactuals have fewer launches. Windows VM counters describe the hosted machine. Native allocator fragmentation, reserved address ranges, WDDM residency, clipboard service memory, process startup before the first sample, and per-instruction durable publication remain only partly observable. Physical GPU/display behavior was outside this campaign. No sustained-growth or data-loss defect was established. The prior 37.4 and 44.2 MiB measurements describe different matched workspace states and are not subtracted from these windows.

All original failing observer receipts are retained. The first replay omitted the original file-observer allowance for the briefly absent destination during transactional replacement. Some attempts stopped during save. Restoring that observer option preserved the deadline and exact length, text and hash checks and all six new cases completed. The first repeated-edit driver assumed that eight single-grapheme pastes created eight distinct Undo positions. The two-byte control explicitly establishes separate transactions. The first xperf invocation rejected a singular process-list option. The corrected PID-list invocation produced the retained ETL. A first experimental Linux integration-test build needed the tag API re-exported in a test crate that includes the syntax module by source path. These attempts are kept separately from successful measurements.

For replay, check out the diagnostic branch. Use a fresh disposable clone of accepted main for each instrumented configuration. Never inject into a live checkout or installed application. The original reference generator, fixture manifests, machine-readable phase and owner ledgers, all failed attempts, raw ETL, event logs, sampling traces and graphs accompany this report. [Replay instructions](../scripts/memory/README.md) · [Machine-readable ledger](evidence/memory-ownership/summary.json) · [Retained raw evidence](evidence/memory-ownership/raw-evidence.zip)
