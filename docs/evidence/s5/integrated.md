# Independent verification of S5 on main

21 December 2026 · Independent reviewer `s5_accept`

**Unconditional PASS for integrated S5 only**, at `30d9d52cfaa1a0ce1e76f247d0f571bb4f78297e`. I found no material S5 issue in engineering, native behavior, storage or the exercised portable footprint. This verdict covers the integrated source and authenticated Windows x64 development package. Existing independent holds and monitoring remain in effect.

## Integration and source identity

I integrated [25d54c3](https://github.com/nxway/nxmd/commit/25d54c3dd4e17912544dbc1a26c306e2701a0f7a) after independent engineering and native acceptance. I verified remote main [30d9d52](https://github.com/nxway/nxmd/commit/30d9d52cfaa1a0ce1e76f247d0f571bb4f78297e), with parents [4843fdc](https://github.com/nxway/nxmd/commit/4843fdcc82faad25e38fe8ccd6b95d0698602a2b) and 25d54c3 in order. The integrated and accepted trees are identical at `9a3fcfee4f193eb229105455a55bfb15f945563c`. The 40 changed files include no temporary drivers. Cargo manifests, lockfile, release workflows, session format, navigation engine, recovery, GPUI platform and permanent validation scripts remain unchanged.

I checked the compiler invocation records and locked Linux logs. The eight integrated test executable fingerprints differ from their candidate counterparts. All 423 passing names and four explicit measurement exclusions, including multiplicities, agree. The Windows build and editor job records report 425 ordinary executions passed plus two release measurements. The original candidate's failed attempts remain separate.

I verified all 18 members of the [integrated Windows x64 archive](https://github.com/nxway/nxmd/actions/runs/50803123948/artifacts/17439781793), Actions repository, head, size and digest, ZIP CRCs, unsigned development manifest, PE headers and the three guides against the integrated source.

- ZIP SHA-256 `d2ca798aa01fce9e006fb1fa7129596dc8018594e4296e47d76d207b5dec5bea`
- EXE SHA-256 `27fb70182cfce2046767a4042aa9cf9a5574ba2d984d7c524cf9532972f1bfe7`

I compared every byte with the [accepted executable](https://github.com/nxway/nxmd/actions/runs/50797699047/artifacts/17436299052). Both are 19,318,272 bytes long. All 24 differences fall within the COFF timestamp, three debug-directory timestamps and the CodeView RSDS GUID. The 14,376,960-byte raw .text section has SHA-256 `ae72a165a67202f9096f89d3275933ae358f4111787cff24d2d471a6826efc12` on both builds. The remaining files match after accounting for these metadata fields, commit and executable references, and manifest member order.

## Native Settings and workspace

[Driver 8060d81](https://github.com/nxway/nxmd/commit/8060d81a1dbc7a442527ed65a6dcfa6bb801b55d) directly descends from 30d9d52. I checked product equivalence and exact reuse of the reviewed desktop, reading and transfer workloads. [Run 50805080100](https://github.com/nxway/nxmd/actions/runs/50805080100) **failed** its additional reading-position check. The original 20 Settings cases and the transfer job each passed. I verified all 538 members of the [desktop artifact](https://github.com/nxway/nxmd/actions/runs/50805080100/artifacts/17439472304) and the separate follow-up below.

The 20 cases cover 834 observations, 31 image-verified launches with clean exits, 122 client frames and 68 recorded color comparisons at 96 DPI on hosted image 20261213.340.1. I examined actual frames and compared all 122 against their candidate counterparts. 106 were identical PNGs. Fourteen differences were confined to disposable path text, one compact Editor frame differed in 13 pixels by at most two channel levels, and one resized workspace frame differed by one green level at each of the two pixels described below.

- The Calibri list closed after Enter and the controls stayed visible. The compact panel leaves its footer available as the preview scrolls. Saved editor values, reset defaults, Find focus, 61 color roles, protected settings, external conflict, and transfer preview and publication matched the file and interaction evidence.
- All four attachment destinations produced exact relative links and 72×48 green PNGs. I counted 3,407 exact green pixels per rendered insertion. Collision, Unicode, BOM/CRLF, Undo and final source checks passed. The BOM fixture retains its prior literal, right-aligned first line.
- Both conflict-veto paths routed the next edit to the newly active document. The external bytes and independent draft digests survived. I checked the v5 session, Explorer, tabs, active note, unchanged secondary source, auxiliary preview retirement and both workspace close decisions.
- All 33 redacted ERROR entries in these 31 application logs followed a Close or final prompt decision by 5–21 ms. Verbose controls associate these sites with invalid handles or a retired window. Individual redacted messages cannot be reconstructed. Warnings were confined to injected publication and note conflicts.

### Original failure and one continuation

The first 1024×720 matched pair failed the strict zero-difference assertion. Of 737,280 pixels, only (524,82) and (553,82) changed. Green was 230 before close and 231 after restoration at both points on the first clipped scanline. I reproduced this exact difference independently. The stored caret was byte 1962, anchor 1203, clip 6628 and geometry 17795084704233849778. The restoration and failure captures were identical to the accepted restoration. The initial assertion stopped this trial before the Q and resize probes. It receives no credit for those probes.

The [single isolated continuation](https://github.com/nxway/nxmd/actions/runs/50806313946/artifacts/17440551487) used the same authenticated package and unchanged first comparison. [Driver 80ea058](https://github.com/nxway/nxmd/commit/80ea0589f58161d5f2f59efcc1ace828b8610502) deferred raising any failure to collect the later observations. I checked all 31 files. All seven frames matched their corresponding [accepted frames](https://github.com/nxway/nxmd/actions/runs/50801697787/artifacts/17437922150) byte for byte. The original scored area x320–560, y82–691 contained 18,472 ink pixels with zero changed pixels. The two other differences between saved and restored clients were in Explorer at y120, outside that area. Both new restarts matched the prior integrated restoration exactly. The same v5 record survived through the third launch. Both Q copy checks passed. No sample substitution or tolerance change.

After an explicit shrink to 998×671 without intervening input, the bottom two lines and caret were cropped. The overlapping text remained identical and the entire resized client matched the integrated 20-case restart. The earlier two color differences remain unexplained. No same-size displacement, caret loss or source corruption appeared. Changing window size can still crop a visible caret.

## Portable footprint and transfer verification

I authenticated the default [CMS originals](https://github.com/nxway/nxmd/actions/runs/50803123948/artifacts/17438739082) and [receipts](https://github.com/nxway/nxmd/actions/runs/50803123948/artifacts/17439808427), and the independent transfer [CMS originals](https://github.com/nxway/nxmd/actions/runs/50805080100/artifacts/17439652380) and [receipts](https://github.com/nxway/nxmd/actions/runs/50805080100/artifacts/17439322111). I replayed both closed PML and CSV pairs in memory against unchanged observer [752b6d5](https://github.com/nxway/nxmd/commit/752b6d552aa5168d9bc6b3ad047996d7ee6949f5). Both Procmon 4.13 distribution and Microsoft signature receipts matched the pinned identities. All three file canaries and the isolated registry canary passed both qualifications.

| Capture | Indexed rows = CSV | Ready | Start–exit | Drain | Terminal | Unindexed actor headers |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Default qualification | 64,473 | 993 | 2,647–59,310 | 60,291 | 64,009 | 0 |
| Default NXMD | 389,156 | 1,437 | 64,467–363,942 | — | 367,277 | 0 |
| Transfer qualification | 123,443 | 1,107 | 3,193–105,614 | 106,541 | 109,286 | 0 |
| Transfer NXMD | 282,408 | 4,583 | 72,012–278,796 | — | 282,136 | 0 |

The required indexed coverage includes all 22 post-exit NXMD rows in each run. I regenerated both supplemental scripts byte for byte. The extra live guards were requested 511.7240 and 503.4586 ms after observing the required terminal. The qualification guard was also indexed. The product guard appeared only in live progress and the unindexed tail. It supplies **no** closed-index credit. The required product terminal is independently present at row 282,136.

- The unchanged filter produced 137 and 159 rows. Portable, fixture vault and NTFS payload counts were 18/22/23 and 22/24/27, with zero unclassified destinations. I checked extended renames and dispositions, both successful filesystem controls in the fixture vault, and all 283 and 355 successful outside file opens for read or traverse access.
- I also read the two binary ETLs in memory. All target provider and event ID counts match the retained projections, covering 4,962 file and 2,061 registry events by default and 8,352 file and 2,136 registry events during transfer. The 88 and 98 write request length distributions agree with Procmon, including unsuccessful requests. I matched seven and ten rename destinations and ten dispositions each by path suffix. Registry set names and sizes corroborate the two Notifications and one BAM set in each recording. The indexed paths determine attribution.
- All 187 expanded actions match the original rows. The trace shows the staged note save, displacement and replacement, preferences creation, explicit new export and preferences replacement in order. Both JSON input extents were read fully. The occupied file survived. I verified the 18 canvas samples and inspected rejection, preview and publication frames.
- All 23 read-only ZoneMap observations, including the modification timestamp and four typed value hashes, agreed. The values were already populated as 1110 in ProxyBypass, IntranetName, UNCAsIntranet and AutoDetect order. Neither target PID had any ZoneMap or network row. The wider transfer projection found no other successful ZoneMap mutation. This evidence covers the exercised paths and observed host. No Windows policy change, restoration of historical preimages or wider allowance follows.

## Windows functional, Find, Search and dialogs

The [standard release workflow](https://github.com/nxway/nxmd/actions/runs/50803123948) passed all 12 applicable jobs on attempt 1. Its decoration-only branch was excluded. I verified the single package, nine downstream authentications, all 196 [functional files](https://github.com/nxway/nxmd/actions/runs/50803123948/artifacts/17440675809) and the separate seven Find and Vault Search archives. Checks covered ZIP integrity, digests, head, receipt data and EXE identity. I decoded the 80 functional frames and visually checked the narrow table wrapping and 850 px table borders.

- Typed LF and CRLF, wrapped Markdown and explicit spaces matched exact clipboard expectations in both directions. The original table reset passed after 900 ms. Fragment identity, link and junction controls, denial before editing, two clean restarts, retained draft, recovery with an externally modified note and clean disk preservation all passed. Japanese preedit, commit, undo, cancellation, six close cycles and search-field receipts agreed with the expected disk and draft state. The image workload indexed 1,500 images and opened 12. Quick Open exercised 20 queries at each of three sizes.
- Find archives 17440226943, 17439237068, 17439951022 and 17439189377 each cover 12 query, reveal and rapid cycles. The marker changed 0→15→0 px with extended label 1→0→1. My initial assumption of the candidate's exact 14 px reveal width was too restrictive. I checked the [existing native assertion](https://github.com/nxway/nxmd/blob/30d9d52cfaa1a0ce1e76f247d0f571bb4f78297e/scripts/windows-find-reveal.ps1), which requires at least 4 px. All four table measurements were exactly 80 px. The gate stayed unchanged.
- Vault Search archives 17439967958, 17439772829 and 17440405319 have the expected sparse, empty and dense counts. The paired, keyboard and serial activations at 250 selected the expected Unicode note, tab and exact text.
- The [standalone dialog run](https://github.com/nxway/nxmd/actions/runs/50807222553/artifacts/17439792719) passed all nine steps on attempt 1. I verified the original release, checkout and executable, all 42 members and 19 frame decodes. Extraction used an unrelated working directory, restricted child PATH and Unicode vault. All six callbacks completed, including cancellation and accepted Open Vault, New note and Save as copy. Exact accepted copy, preservation, recovery and shutdown checks passed. The table reset passed after 936 ms. Theme transfer remains inside GPUI.

## Resource observations

All 13 closed-state frames matched during ten Settings cycles and six- and twenty-second idle checks. Handles held at 363, GDI at 52 and USER at 20. Threads went from 14 to 12 and private commit fell from 59,199,488 to 47,554,560 bytes. The transfer control went from 364 to 363 handles, with 14 threads, 52 GDI and 20 USER. The short hosted observations below report handles/threads. They preserve the original monitoring signals.

| Workload | Start | Intermediate | Last close | Final idle |
| --- | ---: | ---: | ---: | ---: |
| Links | 371/14 | 376/14 | 376/14 | — |
| History | 376/14 | 380/14 | 381/16 | — |
| Quick Open 250 | 581/14 | 583/15 | 583/15 | — |
| Quick Open 1,000 | 581/14 | 581/14 | 583/15 | — |
| Quick Open 10,000 | 581/14 | 581/14 | 581/14 | — |
| Find 10 KiB | 373/14 | 377/16 | 377/16 | — |
| Find 100 KiB | 373/14 | 382/17 | 382/17 | — |
| Find 1,024 KiB | 375/16 | 379/17 | 379/17 | — |
| Find 4,096 KiB | 373/14 | 375/15 | 377/16 | — |
| Vault Search 250 | 512/14 | 514/15 | 516/16 | 516/16 |
| Vault Search 1,000 | 512/14 | 519/16 | 519/16 | 519/14 |
| Vault Search 10,000 | 510/14 | 518/14 | 516/14 | 516/14 |

Quick Open samples are 0, 10 and 20 closes. Find samples are 0, 6 and 12. Vault Search starts at pre-search idle, then first and sixth closes. Three- and six-second idle counts agree in each Vault Search series. There are 21 worker-idle entries per series, with final retirement observed after 58.76, 64.99 and 69.13 ms. Private commit fell across all seven Find and Vault Search series.

The Find 100 KiB +9 handles and +3 threads held between closes 6 and 12. History, Find 10 and 4,096 and Vault Search 250 reached +2 threads. Vault Search 1,000 returned to its original thread count. Vault Search 10,000 reached +8 handles after one close and settled at +6. Keep these observations against the existing +8 handle, +2 thread, +4 GDI and +4 USER investigation thresholds. Find and history lack later idle samples. Worker ownership and retirement code are unchanged. The panel changes expose focus fields. I found no evidence of an unretired worker or demonstrated per-operation accumulation attributable to S5. Individual system object attribution and long-run bounds remain open.

### Historical comparison

The [standard process comparison](https://github.com/nxway/nxmd/blob/30d9d52cfaa1a0ce1e76f247d0f571bb4f78297e/scripts/windows-performance.ps1) alternates Stage 2 `e43335e` and integrated launches. Each variant has three launches per workload with five compound input-and-copy round trips per launch. Figures below give Stage 2 → integrated medians. Last column lists all three per-launch median differences in ms.

| Workload | Window ms | Private MiB | Pooled input and copy ms | Paired differences |
| --- | ---: | ---: | ---: | ---: |
| Short | 182.2 → 260.7 | 37.25 → 36.29 | 183.8 → 242.9 | −3.2, +7.2, +87.3 |
| Formatted | 180.9 → 267.1 | 49.23 → 43.77 | 267.8 → 242.1 | −96.3, −48.4, −51.8 |

I retain the short-text and startup changes for monitoring. Same-key short differences ranged from −114.1 to +137.5 ms. The longest integrated round trip took 300.5 ms, against 332.4 ms historically. The five-second one-core idle CPU samples on the integrated executable were 0.622%, 0.622%, 1.248% short and 0%, 0.624%, 1.249% formatted. Historical samples were 0.623%, 0.937%, 0.937% and 1.249%, 0.622%, 0.624%. No lost edit or two-second stall appeared in this workload.

The [F4 sampling plan](https://github.com/nxway/nxmd/blob/7294c4b9a26c724764819fb044babde851d9dc84/docs/f4-runtime-audit.md) uses ten-minute W0 sampling for a 1% median idle target. W1/W4 require at least 100 acknowledgements per class per replicate and a paired same-host light control to evaluate ordinary p95 of 400 ms and added cost of 100 ms. These short historical comparisons cannot decide those criteria or isolate an S5-specific timing cause.

## Boundaries

The earlier rejection of shell-based theme transfer remains on record. The current explicit JSON path work grants no registry exception. VIEWPORT-VAL-02 and its dependent integration hold remain open for the matching-host Open Vault GDI comparison. The separately isolated placement work still needs physical mixed-DPI evidence. The review leaves PERF-03 deferred and authorizes no release, risk waiver or S6 work.
