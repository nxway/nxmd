# PERF-02 · Exact row capacity

**Implementation validation complete.** The candidate cuts median paired private peaks by more than 40 MiB on each original 4 MiB Windows fixture. It meets every specified memory gate and preserves the measured contents of all ten row vectors. Independent engineering acceptance passed this exact candidate. [Independent verdict](perf02-independent.md)

## Shipping measurements

Each cell lists three hosted Windows launch peaks in MiB. The same runner executed each process pair, with the candidate first in the second lane. The original source SHA-256, 1024 × 768 desktop, neutral note, clipboard, restored source bytes and full edit/Undo cycles were checked per large launch. The external sampler requested 10 ms and typically sampled every 16 ms. Shorter spikes can fall between observations. [Frozen workload and raw pairs](https://github.com/nxway/nxmd/actions/runs/48374688273)

| Workload | Integrated PERF-01 | PERF-02 | Median paired saving | Gate |
|---|---:|---:|---:|---|
| 4 MiB plain, whole process | 210.40 / 209.71 / 211.67 | 167.81 / 169.36 / 168.22 | 42.59 MiB | ≤220 each and ≥20 median saving |
| 4 MiB formatted, whole process | 220.55 / 214.82 / 228.63 | 179.34 / 172.85 / 174.88 | 41.98 MiB | ≤220 each and ≥20 median saving |
| 100 KiB plain, increase over same-process neutral | 9.65 / 10.18 / 10.34 | 8.34 / 8.33 / 8.09 | — | ≤32 MiB each |

After 120 seconds open, median whole-process private commit fell from 113.62 to 85.73 MiB for plain text and from 104.24 to 98.71 MiB for formatted Markdown. At 120 seconds after closing, the plain medians were 49.82 and 50.62 MiB and the formatted medians were 52.32 and 50.48 MiB. A smaller peak need not produce a smaller post-close process.

## Native correctness and latency

The exact candidate x64 package carries ZIP SHA-256 `e9f38f844ed41d8b8ca0c0401b67bd94d98bb9e482d9efb7c36433803962788d` and executable SHA-256 `48754c91d499d9d301a04c57c47c9f0f0a586bcb35cf372253fc5a409d4bfd7e`. The PE architecture, executable digest and both internal commit stamps matched. The release ran the Japanese input profile, cancellation, single commit, Undo and draft recovery on a hosted Windows desktop. The separate standalone suite recorded all six dialog callbacks, exact byte restoration, two recovered draft generations and successful shutdown. [Package](https://github.com/nxway/nxmd/actions/runs/48372529925/artifacts/16317009756) · [Release and native validation](https://github.com/nxway/nxmd/actions/runs/48372529925) · [Standalone dialogs](https://github.com/nxway/nxmd/actions/runs/48377582504)

Thirty frozen launches each recorded ten warmups and one hundred measured input acknowledgements. Candidate p95 was 198.3–252.0 ms for the 8 KiB case and 192.7–410.8 ms across the four 4 MiB styles. All frozen deadlines passed. For painted Find results at 4 MiB, the three baseline-to-candidate reveal p95 pairs were 141.8→154.0, 154.8→139.1 and 142.4→127.2 ms. Neither Find percentile triggered a repeated paired investigation.

Three original 4 MiB plain edit processes completed every action, verified final bytes and recorded a successful nxmd exit. The PowerShell measurement host then terminated when its counter thread read a disposed process object. The three incomplete driver receipts remain in the original run. A validation-only change joined that sampler before disposal. The separate three-pair repeat for the affected fixture completed all six processes under the original timings and assertions. One candidate 4 MiB full-copy launch had a p95 of 1,185.9 ms, versus 269.6 ms for its matched baseline. The other candidate lanes measured 249.1 and 255.8 ms. The repeated-pair rule did not trigger. The one-second frozen limit applies specifically to the separate input-acknowledgement workload. [Original measurements](https://github.com/nxway/nxmd/actions/runs/48374688273) · [Observer-only patch](https://github.com/nxway/nxmd/commit/2216b96b363f0413b21e5a7716a02085c4a0ea5d) · [Narrow replay](https://github.com/nxway/nxmd/actions/runs/48376401352)

![Peak private memory by matched Windows launch](evidence/exact-row-capacity/shipping-peaks.png)

## Change and evidence

PERF-01 closed on main at `9dff31a4ed73195d73b17e9bba365cebd7929788`. Its source, dependency and workflow trees match the integrated executable from `33e1bc8fd4ed5d5b91b1ddfbca8f83bbcd198cb5`. The owner accepted the unchanged full dialog replay. The original first-capture failure, twelve successful diagnostic gestures and successful replay remain separate receipts. The original selection-paint anomaly is unresolved. [Closure record](https://github.com/nxway/nxmd/blob/9dff31a4ed73195d73b17e9bba365cebd7929788/docs/perf01-selection-timing.md)

Candidate `754c6950fd5ff54d1e7085ac3f9d5931357d8d9b` reserves each existing row vector in a fresh `ShapedDoc` to the length of the existing logical line-start index. That index includes the last empty row after a trailing newline. The edit adds thirteen lines in one production file. The same code still shapes, appends, projects, publishes and retires the rows. The empty-document placeholder and compatible measurement memo follow their established paths. [Exact production diff](https://github.com/nxway/nxmd/commit/754c6950fd5ff54d1e7085ac3f9d5931357d8d9b)

| Controlled observation | PERF-01 plain / formatted | PERF-02 plain / formatted | Gate |
|---|---:|---:|---|
| Initial backing slots per vector on 171,195 logical rows | 262,144 / 262,144 | 171,195 / 171,195 | Exact row count |
| First-pass growth across ten vectors | 160 / 160 | 0 / 0 | Zero |
| Backing storage of the ten vectors, MiB | 71.00 / 71.00 | 46.37 / 46.37 | Reported separately from whole-process peak |
| Linux tagged live Rust peak, MiB | 154.00 / 144.56 | 125.04 / 116.36 | At most 145 per candidate fixture |
| Windows tagged live Rust peak, MiB | 154.40 / 152.16 | 125.60 / 123.95 | At most 145 per candidate fixture |

All 177 compared publications agreed across 19 fixture streams, covering 3,592,719 row observations. Six ordered digests compared wrapped glyphs and styles, geometry, mappings, media, table projections and bidi information. The last-row mutation control changed the glyph and source digests as expected. The image control observed 18 ready widgets. Measured Linux requested live allocation after close was about 2.49 MiB for each large case. The tagged Windows builds and GUI measurements used separate executable identities. [GPUI oracle and exact byte counts](https://github.com/nxway/nxmd/tree/b93c17ed03c8e017f0dfb39718c0bfbed02dd26c/docs/evidence/perf-publication/754c695) · [Tagged Windows controls](https://github.com/nxway/nxmd/actions/runs/48372645254)

The clean Linux candidate passed 316 distinct locked tests on the first attempt. The 20 application library tests passed again with default features disabled. Three opt-in measurements were excluded from the correctness count. Each invocation matched the integrated PERF-01 test names.

## Historical EOF behavior

The unchanged 2× GPUI probe reproduced the terminal Unavailable receipt at byte 4,194,304 on both large structures on both subjects. The complete geometry and receipt traces matched. All six 100 KiB control destinations were Visible.

On the exact shipping executables at 96 DPI, Ctrl+End on the 4 MiB plain fixture left the tail unpainted at 4, 10 and 17 seconds. One Left keypress painted it. The complete checked editor rectangles matched byte for byte between the two packages at all six observations. Back to the closed source placed the painted caret at x=615, y=306–332 on both. Both copied all 4,194,304 original bytes and returned to Target.md on Forward. These observations retain the historical P2 findings under PERF-04. [Native EOF replay](https://github.com/nxway/nxmd/actions/runs/48374778253)

## Release of document and native resources

The twelve matched retirement launches covered three successive warm closes per process, with observations at 5, 30 and 120 seconds. All 36 settled checkpoints had one native window and zero pending drafts. Candidate first-to-third last-minute median private commit rose by 0.04–0.28 MiB, versus 0.08–1.21 MiB on the baseline. The candidate had 350–358 gross handles across these checkpoints, versus 350–360 on the baseline. Several first-use steps exceeded the existing +8 investigation threshold. By the third close, candidate large-document handles were at or below their first-close values in all three lanes. An ordinary-note lane rose six handles between first and third close. Both versions recorded 8–12 threads, 16–19 USER objects and 46 GDI objects at the settled checkpoints. All byte and tab-ownership checks passed. These comparisons show no new large or recurring per-close accumulation attributable to PERF-02 within the sampled horizon. Individual native-handle owners and longer-term bounds remain unresolved under the existing F4 monitoring conditions.

The aggregate workflow retains its original failed status for the three collector exits. Read the original score and the separate replay together. [All original per-process scores and status records](evidence/exact-row-capacity/original-score.json.gz) · [Collector replay results](evidence/exact-row-capacity/collector-replay.json.gz) · [Locked Linux logs](evidence/exact-row-capacity/locked-linux.zip) · [Shipping private-commit distributions](evidence/exact-row-capacity/shipping-distributions.json)
