# F4 runtime audit upon resumption

**Recommendation — FAIL.** Three independent Windows processes accumulated 415–417 MiB of private committed memory after 50 lifecycle cycles. At each checkpoint the same process had one visible window, one open note and the same retained recovery record. Every ten-cycle block raised the settled plateau again. F4-LC-01 is open at P1. The frozen correctness gate withheld both four-hour soaks.

| Audit identity | Verified value |
|---|---|
| Production source | `ad24c14e5d4cad080c8ae57bc89b947b3d6c3250` |
| Windows executable SHA-256 | `272c48ae5dbd72e87e018a9fb294a1cf533fda94c922caefa126297867ad30c2` |
| Release ZIP SHA-256 | `0350935a4115b292e7a01ff566a8e164710b46c6fc003648d1745de183ec9a35` |
| Main baseline | `08a4182de24df0bf46e21bf09e2decec8b00b8a2` |
| Independent corrective acceptance | `bee779192b1b36c32b1cb2abe7ab97b8081b4541` |
| Frozen methodology | `7294c4b9a26c724764819fb044babde851d9dc84` |
| Pre-measurement authorization | `25dc2c212ccd63f06b6473ec3e363e193be76095` |

Every native measurement copied the accepted package into a disposable portable installation, checked its executable digest and embedded commit, and used its own vault and local profile. Production counters came from the nxmd PID and process start time. The Linux diagnostic worktree added test-only ownership counters. [Windows package](https://github.com/nxway/nxmd/actions/runs/46821829163/artifacts/15576221234) · [Frozen plan](https://github.com/nxway/nxmd/blob/7294c4b9a26c724764819fb044babde851d9dc84/docs/f4-runtime-audit.md)

## Blocking finding

After ten warmup edit/save/close cycles, a recovery window and a round trip to a 10,000-note vault, the driver measured a two-minute quiescence. Each subsequent block performed ten edit/save/Undo/close cycles, four A↔B vault round trips, four recovery review open/close operations and one cancelled picker. Every measurement below is the median of the final 60 one-second samples. Before comparing resources the driver verified process identity, vault, tab order, active tab, visible HWND count and SHA-256 of both the note and retained draft. Each run finished with ten independent clean restarts, verifying the portable session and reading the active editor without reseeding it.

| W2 launch | Warm → five successive private plateaus (MiB) | Handle change | Working-set change | CPU median / weighted mean / peak (% of one core) |
|---|---|---:|---:|---|
| 1 | 63.35 → 146.96 → 231.00 → 313.02 → 396.40 → 480.52 | +253 | +15.25 MiB | 0 / 20.80 / 385.41 |
| 2 | 63.96 → 147.93 → 230.38 → 313.47 → 398.32 → 479.34 | +213 | +12.60 MiB | 0 / 21.00 / 377.32 |
| 3 | 64.17 → 146.87 → 230.87 → 313.51 → 396.02 → 479.87 | +252 | +15.50 MiB | 0 / 20.74 / 369.48 |

At these warm plateaus the private-growth limit was 16 MiB. All five consecutive block-to-block increases were about 82–85 MiB on each host. The handle investigation threshold was +8. Thread and GDI deltas were zero, USER changed by −1, and the final working sets stayed within the 32 MiB residency threshold. A lower resident cost can coexist with growing private commit. The three jobs’ green exit receipts establish that their source and session assertions completed. The independent reduction of their raw counters establishes the numerical failure. [Launch 1](https://github.com/nxway/nxmd/actions/runs/46839612019/artifacts/15585960000) · [Launch 2](https://github.com/nxway/nxmd/actions/runs/46839612019/artifacts/15583983463) · [Launch 3](https://github.com/nxway/nxmd/actions/runs/46839612019/artifacts/15585092789)

### Isolating the operation

| Single-operation control | Repetitions per process | Settled private change, two launches | Handle change, two launches |
|---|---:|---|---|
| Edit/save/Undo/close one disposable note | 50 | +1.88 / +2.50 MiB | −2 / −1 |
| Tiny vault ↔ tiny vault | 20 round trips | −0.03 / +0.79 MiB | +48 / +48 |
| Tiny vault ↔ 10,000-note vault | 20 round trips | +1.72 / +1.03 MiB | +41 / +57 |
| Open review, copy the exact retained draft, close its HWND | 20 | +416.16 / +417.04 MiB | +164 / +166 |

The last row reproduces essentially the entire private-commit increase without either editing notes or switching vaults. Read-only address-space queries found +413.71 / +414.65 MiB of committed private read/write regions. Each PID retained 60 additional mapped allocations of exactly 3,072,000 bytes. After successive blocks of four reviews, the signed Sysinternals Handle tool counted **6 → 18 → 30 → 42 → 54 → 66** graphics-kernel shared-resource handles and **18 → 30 → 42 → 54 → 66 → 78** section handles in each process. The count continued to rise after the application returned to its single visible workspace. The source path opens a native GPUI window for each review, and its DirectX renderer configures a three-buffer swap chain. The observed three mappings per review are consistent with that code path. Windows window disposal schedules teardown, including a wait for owned dialogs followed by `DestroyWindow`. These measurements identify a graphics/window-lifetime problem triggered by review. Locating the retaining owner calls for a teardown trace through GPUI, DirectX and the hosted graphics runtime. Map sizes, named handle counts and process private commit measure different things and cannot be added.

Vault switching also crossed the handle investigation threshold, with little private-memory growth in isolation. Keep this as a separate observation within the lifecycle retest. The cancel-only diagnostic ended before two valid cost estimates were available. Initial modal observations used a process-wide lazy main-HWND lookup. One timeout screenshot showed the requested review already visible. A second driver clicked empty editor space and failed its clipboard precondition. The final review controls pinned the primary HWND and focused the note using W2’s production sidebar action. Both completed. Rapid isolated picker-cancellation runs still stopped at folder-opening or return-to-focus assertions. Their causes remain unresolved. All original failures and images remain separately identified in the archive. [Edit and vault controls](https://github.com/nxway/nxmd/actions/runs/46843599735) · [Unsuccessful focus control](https://github.com/nxway/nxmd/actions/runs/46846348602) · [Review launch 1](https://github.com/nxway/nxmd/actions/runs/46848966873/artifacts/15588880516) · [Review launch 2](https://github.com/nxway/nxmd/actions/runs/46848966873/artifacts/15586944136) · [Review ownership](https://github.com/nxway/nxmd/blob/ad24c14e5d4cad080c8ae57bc89b947b3d6c3250/src/review.rs#L49) · [Windows disposal](https://github.com/nxway/nxmd/blob/ad24c14e5d4cad080c8ae57bc89b947b3d6c3250/vendor/gpui-pre-windows/src/window.rs#L613)

[Renderer buffer count](https://github.com/nxway/nxmd/blob/ad24c14e5d4cad080c8ae57bc89b947b3d6c3250/vendor/gpui-pre-windows/src/directx_renderer.rs#L1695)

Two further review-only controls used disposable nonadministrator accounts on local NTFS. Each recorded an effective non-elevated token on the interactive desktop, the same source package, exact recovered text and a real post-test restart. Settled private growth was +416.18 / +414.36 MiB, working-set growth +183.28 / +185.18 MiB, and handle growth +166 / +162. All five checkpoints retained **exactly the same four HWND identities**, including the three hidden platform and IME windows. Accumulating visible or hidden editor windows therefore cannot account for this reproduction. A limited scheduled-task attempt still had an elevated token, and the runner offered no Basic User trust level to RUNAS. Both preflight failures were retained. Two full mixed W2 attempts with genuine standard accounts timed out during folder selection before establishing a matched plateau. Their saved sessions named the 10,000-note catalog. The picker-free controls then isolated the resource defect on NTFS. Attribution of those two picker outcomes remains open. [Standard-account review controls](https://github.com/nxway/nxmd/actions/runs/46859446794) · [Standard-account picker attempts](https://github.com/nxway/nxmd/actions/runs/46856768896) · [Token qualification](https://github.com/nxway/nxmd/actions/runs/46851659336) · [Trust-level qualification](https://github.com/nxway/nxmd/actions/runs/46854406419)

## Idle, foreground input and polling

W0 collected 601 samples in each of nine ten-minute windows. The worst adjacent timestamp gap was 1.043 s. Each run recorded zero process write bytes after settling. Across all three launches, median CPU was 0% for the empty, one-note focused and one-note unfocused conditions. The corresponding time-weighted mean ranges were 0.22–0.61%, 0.33–0.61% and 0.39–0.64% of one core. Peaks were 6.34%, 6.33% and 7.69%. The frozen median budget was 1%. [W0/W1 and foreground evidence](https://github.com/nxway/nxmd/actions/runs/46835348594)

W1 covered every catalog/tab combination, the flat 10,000-note control, a ten-tab set with one large active document, and four large documents. All idle cells recorded zero process write bytes. The untraced 100-tab idle medians passed the 3% threshold. For the 250-note and 10,000-note catalogs, the median estimates for the three neighboring tab bands were respectively 87/48/59 and 56/77/52 KiB per extra tab. At 1,000 notes the initial low-band estimate of 18 KiB/tab gave a greater-than-twofold adjacent-band flag. Two further independent launches put the five-launch band estimates at 59/73/66 KiB/tab. Across the original matrix the 250→1,000-note catalog increment was 0.65–2.42 MiB per additional 1,000 notes, and the 1,000→10,000-note increment was 0.45–0.52 MiB. The fixture adds one directory per 50 notes. The flat control used about 46.2 MiB versus 48.9–49.1 MiB for the nested 10,000-note, ten-tab set. Cross-process allocator variation is material in the smallest bands. [Two uncertainty launches](https://github.com/nxway/nxmd/actions/runs/46841536336)

The 1/10/50/100-tab foreground matrix acknowledged 1,200 ordinary edit/select/copy operations across three independently allocated hosts. Launch p95 ranged from 184.7 to 279.5 ms. The largest individual interval was 307.8 ms. Added p95 against the same-host one-tab control ranged from −16.0 to +12.5 ms. All original source digests survived Undo and save. Previously accepted corrective measurements covered 80 fresh large/ordinary launches at this same SHA and every launch p95 met its budget. Individual stress operations above one second remain in those records. [Independent corrective acceptance](https://github.com/nxway/nxmd/blob/bee779192b1b36c32b1cb2abe7ab97b8081b4541/ROADMAP.md)

**B02 — measurable polling cost.** Five paired, path-attributed Windows captures yielded 61–62 full-file sweeps of the 100 × 8 KiB set and 59–60 of the 4 × 1 MiB set per 125 s. All eligible paths appeared and the unopened control had zero body reads. Those counts equal 390.4–396.8 KiB/s and 1,933.3–1,966.1 KiB/s. The lower/upper thresholds were 43,171,840 / 60,293,120 bytes and 221,039,821 / 308,700,774 bytes respectively. Process Monitor raised the 100-tab median CPU to 3.06–3.17% in four of five captures. The foreground and idle budgets use the untraced package measurements. Retain B02 as scaling debt and preserve byte verification. The two initial broad-capture failures hit the 600 MiB collector reservation. Their partial receipts and the successful broad capture remain in the evidence bundle. All five replacements retained every nxmd operation, path and result at capture time, with the original cap. [Five B02 controls](https://github.com/nxway/nxmd/actions/runs/46837246079)

## Undo history and retirement

The primary W3 drivers completed all 30 cases across three replicates and 13,632 noncoalescing committed edits. Each case acknowledged the last marker, saved the complete source, exercised the retained Undo depth, redid the changes, and branched after Undo to verify that Redo had cleared. An ordinary typing stream still coalesced. The matched neutral tab and its original contents survived close. Two additional replicates of each 4 MiB format retained the original stress observations. [Primary W3 receipts](https://github.com/nxway/nxmd/actions/runs/46839612019) · [4 MiB confirmation and repeated-close controls](https://github.com/nxway/nxmd/actions/runs/46848967103)

**B01 — bounded snapshot count, material live cost.** The 1 MiB single-owner and four-owner 256 KiB cases both passed the frozen 384 MiB incremental private-memory envelope. Across all saturated owners, the last 64 edits stayed inside the greater of 8 MiB and 10% of saturated logical payload. A separately built Linux control counted real snapshot strings after 320 equal-byte 256 KiB edits. Both plain text and formatted Markdown retained 256 snapshots, 67,206,912 bytes of length and the same capacity. The 1.25×-payload-plus-1-MiB diagnostic threshold was clear. Larger source strings and additional open editors can increase retained bytes beyond these observations. Preserve B01 as backlog.

¹ The last-64 column compares process observations after edits 256 and 320. Individual process measurements include allocator, layout and other work. Each four-owner live delta uses the observation just after the first document opened as its baseline. For 4 MiB, initial selection/copy can temporarily raise that baseline enough to produce a negative final delta. Absolute peaks and post-close plateaus carry separate meaning.

With the complete 4 MiB Undo/Redo/branch sequence, the private plateau after the first close exceeded cold neutral by 18.4–22.4 MiB across five launches per format. A separate same-PID control ran three successive 4 MiB open/32-edit/Undo/clean-close cycles per launch. Relative to the first warm close, the third plateau changed by −0.70 / −0.38 MiB on formatted notes and +0.15 / −0.71 MiB on plain notes. This bounds observed repeat growth for that control and preserves the first-close cost of the fuller sequence as a distinct observation. The frozen 50-cycle W2 comparison measures a different lifetime.

| KiB / format / owners | Launches | Live private change at final edit (MiB) | Final 64 edits Δ (MiB)¹ | Private peak / post-close change (MiB) | Edit acknowledgement p95 (ms) |
|---|---:|---|---|---|---|
| 8 / formatted / 1 | 3 | 6.9–8.0 | 1.7–2.5 | 53.7 / 8.7–9.4 | 219.7–235.5 |
| 8 / plain / 1 | 3 | 6.6–7.5 | 1.3–2.1 | 53.5 / 6.9–9.5 | 222.5–265.2 |
| 256 / formatted / 1 | 3 | 53.9–56.6 | 1.3–1.8 | 132.7 / 8.5–10.0 | 253.1–271.6 |
| 256 / plain / 1 | 3 | 54.2–57.2 | 1.7–3.9 | 132.6 / 8.7–10.6 | 234.9–275.4 |
| 256 / formatted / 4 | 3 | 269.6–272.4 | -1.8–2.8 | 348.6 / 10.8–12.1 | 221.7–296.5 |
| 256 / plain / 4 | 3 | 271.9–273.5 | -1.4–3.8 | 346.4 / 11.0–11.7 | 224.4–271.3 |
| 1024 / formatted / 1 | 3 | 198.9–218.7 | -4.6–10.1 | 378.3 / 11.1–12.8 | 217.6–224.1 |
| 1024 / plain / 1 | 3 | 234.0–294.1 | -7.3–12.5 | 379.2 / 10.7–13.4 | 223.9–237.1 |
| 4096 / formatted / 1 | 5 | -168.7–91.4 | — | 468.0 / 18.4–20.5 | 241.9–393.7 |
| 4096 / plain / 1 | 5 | -113.6–166.4 | — | 617.2 / 20.5–22.4 | 281.7–517.3 |

## Images, layout and native resources

W4 completed three Windows replicates with 0, 8 and 32 tables. In each cell, each of three blocks issued 100 alternating resizes and 200 wheel events, then checked the exact copied source. Each cell timed 100 edit/select/copy acknowledgements. Table-free p95 was 192.0–220.5 ms, eight-table p95 was 192.8–217.1 ms, and 32-table p95 was 200.5–220.1 ms. The largest added p95 against the same-host light control was 13.8 ms. The complete results include source-preserving save and the separate exercise, overflow, span and RTL native controls. All same-fixture block CPU costs stayed within the frozen 2× multiplier. Across light and table workloads, CPU cost was 28.4–49.8 ms per issued action. [W4 package controls](https://github.com/nxway/nxmd/actions/runs/46856769085)

The graphics timing coverage is narrower. PresentMon exited successfully and produced no application presentation CSV on the hosted Hyper-V display. The first three attempts stopped when the collector tried to import the missing CSV. Their partial measurements remain available. On three fresh launches, direct DXGI tracing registered the exact nxmd PID, both observed client widths, 120 native Present start/stop pairs per fixture and zero reported ETW buffer losses. Across the nine cells the p95 Present API call took 0.191–0.276 ms. The driver deliberately spaced resizes by 100 ms. Its p95 intervals between Present starts were 111.6–118.4 ms. Scanout timing and the 50 ms frame gate on a measured 60 Hz desktop remain unverified. The GPU process counters stayed zero through the image positive control, leaving adapter residency unqualified. [Original attempts](https://github.com/nxway/nxmd/actions/runs/46839612019) · [DXGI receipts and ETLs](https://github.com/nxway/nxmd/actions/runs/46856769085)

The package peaked at 126.8 MiB private and 151.3 MiB resident in the image series. The plain/eight-table/32-table layout runs peaked at 86.1/86.2/80.4 MiB private. The per-PID ledger records active CPU median, time-weighted mean and peak for each. The image runs visited individual previews, canonical aliases, the over-budget all-images note, broken bytes and 129 missing references. Source diagnostics separately verified the 32 MiB logical pixel budget, shared decoded ownership and discard of a closed in-flight request. Fifty weak editor references expired on tab close. Internal Rust ownership receipts cover those objects specifically. The review-window graphics resource growth remained observable in the native process.

## External changes, task drainage and recovery

W5 made 20 same-size changes per host while restoring the previous modification timestamp. The original three ordinary-note p95s were 1,735.6, 158.4 and 2,158.7 ms. The four-open-1 MiB stress p95s were 2,191.6, 2,185.0 and 2,170.8 ms. All acknowledged the conflict and preserved the writer’s bytes. The frozen limits are 3 s ordinary and 5 s under stress. The wide ordinary range triggered two further same-host comparisons in reversed order under the original 15 s watchdog. Their ordinary p95s were 142.2 and 158.2 ms and their stress p95s were 2,164.6 and 2,170.0 ms. All 100 changes at each size were detected across the five launches. Every launch met the original limit. The spread in ordinary results remains visible. [Paired uncertainty controls](https://github.com/nxway/nxmd/actions/runs/46862001829) Per-host system disk-read medians were zero during the supplemental 125 s idle windows. Host-wide mean read throughput ranged from 2.57 to 11.03 MiB/s. Those counters include other processes. PID/path-attributed ReadFile totals establish the B02 logical I/O result.

Deletion and exclusive sharing denial produced durable drafts and vetoed unsafe closes. Restoring access allowed exact save, Undo and draft retirement. Each of three full native recovery suites then used three forced terminations, checked two draft generations, reopened in a fresh process, saved an independent copy and compared the original disk bytes. Ten create/rename/delete bursts per replicate finished at the expected file manifest. The production Windows storm test included explicit F5 refresh. In the separate test-only catalog instrumentation, ten exact published manifests converged in 228–231 ms, and controlled watcher-construction failure converged automatically in 5.006 s without manual refresh. The measured storm worker joined with 90 messages accepted, 90 consumed, zero overflow, and estimated high-water six on that run. The channel capacity was 512. The direct forced-failure and queue high-water evidence comes from the test build. [Windows W5](https://github.com/nxway/nxmd/actions/runs/46856769085)

### Portable footprint

Six Microsoft-signed Process Monitor captures covered 7 nxmd PIDs per portability replicate and 11 per broad native-smoke replicate. Capture retained nxmd operations across all paths and result codes. The reduction counts successful payload writes separately from namespace and registry operations. Test-vault writes resolved to the six explicitly selected vaults for notes, images, editor controls, stabilization, captured gestures and recovery. The supplement includes operation types, registry keys, process start/end records, path counts and the original PID-filtered CSVs.

| Scenario, launches 1 / 2 / 3 | Portable WriteFile | Vault WriteFile | Volume metadata | Pipe | RegSetValue |
|---|---|---|---|---|---|
| Portability, explicit synthetic legacy migration and shutdown | 69 / 67 / 68 | 0 / 0 / 0 | 0 / 54 / 54 | 10 / 14 / 6 | 6 / 9 / 6 |
| Native editing, import, conflict and recovery | 615 / 616 / 615 | 2,164 / 2,164 / 2,164 | 0 / 1,129 / 1,121 | 7 / 4 / 4 | 853 / 855 / 852 |

The broad runs also saw 42 / 62 / 33 successful new registry keys and 38 / 37 / 38 value deletes. Destinations were Windows shell Common Dialog, Explorer navigation/MRU and typed paths, Shell Bags, Notifications, BAM, ZoneMap and TIP families. Together with the explicit picker scenarios and earlier F2 trace evidence these account for observed system registry activity. Per-write call stacks are unavailable for a stronger attribution. The capture contains no nxmd settings hive or unexplained file-write destination. Reporter, tracer and fixture-writer output belonged to separate PIDs. The traces establish an interval-specific footprint.

Tracing increased paired broad-smoke elapsed time by 4.9%, 14.8% and 6.6%. The three short portability controls rose by 79.5%, 249.7% and 51.7%, including capture lifecycle overhead. Traced timings above the 5% instrumentation flag serve for attribution. The foreground latency verdict uses untraced controls. [Fresh package captures](https://github.com/nxway/nxmd/actions/runs/46856769085)

Across the three broad native traces, the production process created and removed exactly 108 same-directory save journals per run across 12 paths. Reconstructing the ordered successful creation and delete dispositions left a zero balance at every journal path. Three separate short production ETW traces retained 5,837, 5,864 and 5,885 subject events and corroborating Process Monitor write-related counts of 78, 133 and 153. Temporary installation and vault locations in these fixtures were explicitly selected by the harness. The traced locations correspond to those explicit selections.

## Measurement quality

Use the archived PID/start-time series for each independent launch. One logical core equals 100%. A multicore peak may exceed 100%. CPU median and peak use adjacent cumulative CPU/time deltas. The time-weighted mean uses the whole elapsed interval. Plateaus use the final 60 s of prescribed quiescence. Private commit and resident working set are reported separately. The evidence ledger includes CPU median, weighted mean and peak, private/working-set plateaus and peaks, GDI/USER/handle/thread counts, sample counts, elapsed span, largest gap, logical bytes and operation distributions. Global committed memory and available-memory guard readings are retained in the raw events. All nine W0 periods have exactly 601 samples. The initial sampling pilot measured a −0.32% difference between sampled and unsampled median operation times. Tracer overhead was larger and is reported separately. [Pilot](https://github.com/nxway/nxmd/actions/runs/46655323296)

The 10,000-resample paired bootstrap uses seed 419 and the independent launch as the unit. For W2 the median private increase was 415.70 MiB, with a descriptive 95% interval of 415.38–417.17 MiB. For W1, the 100-minus-one-tab median p95 difference was −3.51 ms (−16.04 to +12.47). For W4, 32 tables minus the light control was −0.40 ms (−2.84 to +11.35). The machine-level results remain in the ledger. Retirement conclusions use equivalent live owners across repeated settled checkpoints.

Most full-suite trials used the hosted runner account and ReFS workspace. The targeted standard-account confirmation used NTFS. All used Server 2025, a hosted 1 Hz Hyper-V display and disposable data. Native source and recovery receipts, process counters and qualified DXGI API timings apply within those conditions. Physical Windows desktops, hardware scanout, other graphics drivers and power failure remain outside the evidence. The internal instrumentation ran in a separate Linux test build and never contributed process-memory or UI latency samples.

## Outstanding work and decision

| Gate | Disposition |
|---|---|
| W0 startup and idle | Three complete replicates on the accepted executable. Idle CPU and quiescent writes met the frozen limits. |
| W1 catalog, open tabs and input | Complete 250/1,000/10,000 × 1/10/50/100 matrix. Triggered two extra 1,000-note trials. Exact-byte input and attributed polling controls met their budgets. |
| W2 lifecycle and native resources | **FAIL, P1 F4-LC-01.** The 30 persisted-session restarts passed. The same-process private and handle plateaus failed. |
| W3 Undo/Redo | All ordinary depth, branch, byte and live-memory controls passed. The first large history close leaves a measured private-memory step. B01 remains backlog. |
| W4 images and layout | Native interaction, relative CPU/action and retained table controls passed. GPU residency and physical 60 Hz presentation remain unqualified. |
| W5 queues, conflict, recovery and footprint | The reported detection, durability, watcher reconciliation and trace intervals support the bounded cases. Full production-internal task counts are available only in the diagnostic controls described above. |
| W6 continuous lifetime | **0 of 2 four-hour soaks.** The W2 failure withheld both launches. The short qualification exercised the conflict, checkpoint retirement and actual restart in one abbreviated block. There is no four-hour memory slope, final plateau, CPU distribution, handle trend or long-duration storage result. [Qualification](https://github.com/nxway/nxmd/actions/runs/46839612164) |

**Historical observations.** B08 stays in the P2 backlog. Its established reproduction denies session replacement and restores a stale tab on restart. The 30 successful W2 restarts used the real saved session without reseeding. The historical recovery-restart clipboard sentinel still has an unresolved cause, as does the historical vault-picker timeout. Keep the failed receipts, successful same-package replays and independent restart controls separate. An incidental build of the audit harness ref also had a Windows Forms clipboard-read exception during multiline cut. That build carried a different executable identity. Its job log records the observer exception. [B08 restart](https://github.com/nxway/nxmd/actions/runs/46777441547/artifacts/15554194191) · [Historical recovery failure](https://github.com/nxway/nxmd/actions/runs/46786423452) · [Recovery replay](https://github.com/nxway/nxmd/actions/runs/46787949778) · [Historical picker failure](https://github.com/nxway/nxmd/actions/runs/46823977289) · [Picker replay](https://github.com/nxway/nxmd/actions/runs/46828495033) · [Independent restart verification](https://github.com/nxway/nxmd/actions/runs/46832466351) · [Separate build’s clipboard exception](https://github.com/nxway/nxmd/actions/runs/46839612031/job/143316567486)

**Minimum retest.** Authorize diagnosis of native review-window graphics resource ownership and retirement. Retain the five original matched W2 plateaus, the two review-only controls and the vault-only handle observations. A corrective candidate should retire obsolete allocations at the same live state, meet the original private/handle budgets or account for an identified fixed pool, and preserve draft leases, exact recovered bytes, vetoed closes and actual restart. Independent corrective retest comes before the two uninterrupted soaks. F4-IN-01 and F4-RS-01 remain closed. F4 stays blocked for the owner’s decision, with F5 planned.

## Appendix — W0 and W1 live-set measurements

The ranges below are across independent launches. Private and working-set peaks use the largest observed sample for the cell. The 1,000-note ordinary rows include the two uncertainty launches.

| Cell | Launches | CPU median / weighted mean / peak (% of one core) | Private plateau / maximum peak (MiB) | Working set plateau / maximum peak (MiB) | Logical reads (KiB/s) | Δ write bytes |
|---|---:|---|---|---|---:|---:|
| B02-four-1MiB | 3 | 0.00–0.00 / 0.62–0.89 / 3.21–6.24 | 67.2–68.2 / 69.3 | 29.5–30.8 / 69.1 | 1945.5–1945.6 | 0–0 |
| catalog-1000-tabs-1 | 5 | 0.00–0.00 / 0.53–0.66 / 3.16–6.33 | 43.1–44.8 / 44.9 | 18.2–22.3 / 47.2 | 3.8–3.9 | 0–0 |
| catalog-1000-tabs-10 | 5 | 0.00–0.00 / 0.53–0.78 / 3.10–4.69 | 44.2–44.6 / 44.7 | 19.2–22.7 / 45.6 | 38.0–38.7 | 0–0 |
| catalog-1000-tabs-100 | 5 | 0.00–1.50 / 0.85–1.16 / 3.22–6.34 | 50.3–50.6 / 50.8 | 21.4–23.3 / 50.6 | 380.0–393.4 | 0–0 |
| catalog-1000-tabs-50 | 5 | 0.00–1.48 / 0.83–0.96 / 3.26–6.25 | 47.1–47.4 / 47.5 | 20.2–22.4 / 48.9 | 190.0–190.0 | 0–0 |
| catalog-10000-tabs-1 | 3 | 0.00–0.00 / 0.53–0.95 / 3.19–7.78 | 48.4–48.4 / 48.6 | 21.1–24.6 / 49.8 | 3.8–3.9 | 0–0 |
| catalog-10000-tabs-10 | 3 | 0.00–0.00 / 0.29–0.87 / 3.20–6.23 | 48.9–49.1 / 49.2 | 21.4–23.3 / 52.2 | 38.0–38.7 | 0–0 |
| catalog-10000-tabs-100 | 3 | 0.00–1.48 / 0.52–1.24 / 6.23–6.31 | 54.2–55.1 / 55.3 | 26.4–27.3 / 58.3 | 380.0–380.0 | 0–0 |
| catalog-10000-tabs-50 | 3 | 0.00–0.00 / 0.16–0.91 / 3.11–4.72 | 51.1–52.4 / 52.5 | 23.7–25.2 / 54.3 | 190.0–193.4 | 0–0 |
| catalog-250-tabs-1 | 3 | 0.00–0.00 / 0.48–0.89 / 3.22–6.21 | 42.3–43.8 / 43.9 | 18.0–21.7 / 44.4 | 3.8–3.9 | 0–0 |
| catalog-250-tabs-10 | 3 | 0.00–0.00 / 0.66–0.77 / 4.55–4.72 | 42.9–44.4 / 44.5 | 19.1–19.8 / 45.0 | 38.0–38.1 | 0–0 |
| catalog-250-tabs-100 | 3 | 0.00–1.48 / 0.81–1.07 / 6.13–6.28 | 48.0–48.8 / 48.9 | 21.9–23.0 / 50.8 | 380.0–380.0 | 0–0 |
| catalog-250-tabs-50 | 3 | 0.00–0.00 / 0.70–1.03 / 4.73–4.73 | 45.1–45.8 / 45.9 | 20.1–22.7 / 46.8 | 190.0–190.1 | 0–0 |
| empty-focused | 3 | 0.00–0.00 / 0.22–0.61 / 4.70–6.34 | 36.0–36.9 / 37.0 | 16.2–16.3 / 40.7 | 0.0–0.0 | 0–0 |
| flat-10000-tabs-10 | 3 | 0.00–0.00 / 0.29–0.94 / 4.70–4.73 | 46.2–46.3 / 46.4 | 19.6–20.1 / 45.3 | 38.0–38.0 | 0–0 |
| one-focused | 3 | 0.00–0.00 / 0.33–0.61 / 4.64–6.33 | 42.8–43.7 / 43.9 | 16.3–16.3 / 47.0 | 3.8–3.8 | 0–0 |
| one-unfocused | 3 | 0.00–0.00 / 0.39–0.64 / 3.21–7.69 | 42.8–43.7 / 43.8 | 16.2–16.3 / 28.5 | 3.8–3.9 | 0–0 |
| ten-256 | 3 | 0.00–0.00 / 0.55–0.81 / 3.17–6.31 | 47.4–47.7 / 48.0 | 21.1–21.2 / 47.8 | 155.8–155.8 | 0–0 |
| ten-4096 | 3 | 0.00–0.00 / 0.64–0.76 / 4.69–6.31 | 106.0–107.0 / 111.0 | 40.4–41.6 / 94.4 | 1979.9–2014.7 | 0–0 |
