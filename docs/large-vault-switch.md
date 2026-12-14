# Large-vault exit delay · Track B

**Similar baseline behavior.** The accepted B08 binary and the Explorer candidate both deferred a real sidebar shortcut for seconds when leaving a vault with 86,000 files under one directory. The old catalog's synchronous shutdown occupied the UI thread in the instrumented controls. The new small vault's worker had already finished. This is a practical scaling limitation. No new Explorer regression was demonstrated. Keep the existing scaling follow-up and F4 monitoring. No product or acceptance-policy change.

[Same-host run 49365420417](https://github.com/nxway/nxmd/actions/runs/49365420417) passed. [Raw evidence 16798286681](https://github.com/nxway/nxmd/actions/runs/49365420417/artifacts/16798286681), SHA-256 `da395676646d85b9de44ddd4c87e23e8c2b816cf67004ea93e02d46829452ca9`. [Validation-only driver](https://github.com/nxway/nxmd/tree/f53debc59444ced717727427b80527ce66fdd1b3/lab/switch) `f53debc59444ced717727427b80527ce66fdd1b3`. Windows Server 2025 Datacenter 10.0.26100, four logical Xeon Platinum 8370C CPUs, 16 GiB, virtual disk, Hyper-V 1024 × 768. These are comparative host observations, with two processes per shipping build and one diagnostic process per source. They do not establish an upper bound or equivalence on physical hardware.

- All eight shipping departures delayed the shortcut. Ctrl+Shift+L to hidden-bar publication measured 3.909–4.749 s for B08 and 4.556–4.739 s for Explorer. Idle re-show publication took 2.58–3.19 ms in the same processes. Screen confirmation took 3.958–4.795 s versus 80–98 ms idle. Dispatch probes timed out 23–28 times on each departure (Win32 error 1460). Each input packet entered the system within 0.82 ms, after the picker closed and before the first switch publication.
- The diagnostic UI waited 4.645–4.832 s in the previous worker's join. Of this wait, 4.285–4.493 s overlapped Z enumeration, filtering and per-entry checks and 327–352 ms overlapped sorting. Only 3.7–7.0 ms remained after the listing returned. No attempt was made to assign the entire listing time to any one filesystem call. The destination worker was ready within 2.16 ms of the picker callback. The shortcut handler ran 6.0–7.3 ms after the join returned. Vault opening, Explorer identity checks, serialization, sync and overall persistence were millisecond-scale or below.
- All six processes completed the three transitions, selected the exact requested paths and exited cleanly. The first large-vault record on E retained both Parent and Parent/Child. A pending epoch 3 never superseded ready epoch 4. On both diagnostic builds the cancelled initial worker reached its own final ready marker during the join, without superseding the new UI state. The end state stayed on the small vault with no open document, two root rows, no inherited expansion and the expected history. Four named note digests and 86,000 empty file names and lengths per process were verified. No recovery or lease file was found in the recovery tree on exit. All six logs contain late invalid-window-handle diagnostics (0x80070578). Retain as unresolved teardown observations. Clean exit does not explain them.

## Question and method

[Original pending receipt](https://github.com/nxway/nxmd/actions/runs/49234835714), PID 5492, measured 4,158.68 and 4,788.31 ms from the native folder-dialog callback log to the first ready destination UI model. It did not time dispatch or paint. The affected source and test harness were kept separate throughout.

* **B** — [integrated B08](https://github.com/nxway/nxmd/actions/runs/49218099605/artifacts/16719693295), source `7bc73a77eb8ac85491798231aef0f7963ece6e83`. Only roadmap and B08 documentation differ at accepted main `5f1c18e18b6849b4d101412f15b25f4d24bd438f`.
* **E** — [Explorer](https://github.com/nxway/nxmd/actions/runs/49233302846/artifacts/16726132275), source `a0b0a9e6b902d672546faaeaddd55431db723081`. The host verified both archived ZIP digests, commit stamps and manifests, then checked executable bytes at each isolated launch. Exact pins are in `lab/switch/pins.json`. B retained its six-field format. E started fresh in protected format. There was no migration in this timing track.
* **Diagnostics only** — [build 49363135620](https://github.com/nxway/nxmd/actions/runs/49363135620/artifacts/16797715156), driver `266a9806359f9a77c457f7838fd802c19aa0055d`. Separate release builds of both pinned sources with timestamp markers added to disposable checkouts. Source diffs, compiler and hashes included. [First preparation failure](https://github.com/nxway/nxmd/actions/runs/49362903021) under `7f7ca4b8297c04c1f5d3c866f2896caf015799f0` occurred during CP1252 decoding, before the measurements. The driver now uses explicit UTF-8 and preserves line endings.
* [Declared plan](https://github.com/nxway/nxmd/blob/7f7ca4b8297c04c1f5d3c866f2896caf015799f0/lab/switch/PLAN.md) — one hosted Windows desktop, fresh installations, one disposable tree, shipping B/E/E/B then diagnostic E/B. A and B here denote large and small vault paths respectively, separate from the build labels. Both roots have Parent/Child/hidden.md and Probe.md with unique byte markers. Large A also contains Z with 86,000 empty Markdown files. No active document. Native Ctrl+O, address clipboard readback and Open vault button in each direction.
* First switch out of A after the initial catalog and Parent/Child clicks. Return to A and promptly leave it after the partial root appears. The two A departures probe different scans. No deliberate large scan delay. Small B is the destination. The unmeasured address-entry and dialog setup time is outside the callback clock.
* The original UI-model readiness milestone exists on E. Compare both builds using the first session rename and separate keyboard and dispatch witnesses. A directory watcher observes atomic publication without polling through the file. The driver verifies exact complete hidden and visible destination payloads, ordering and corresponding screen ink. The observed transaction timestamps include OS notification costs. No claim of power-loss durability or capture of the first rename's precise bytes while an immediate second transaction is pending.
* After observing the callback and main HWND foreground, queue Ctrl+Shift+L once, then observe the hidden sidebar publication and paint. After a quiet interval send the same combination to show it. Contrast with the same window and actual user-input path. The WM_NULL pulse is a separate 125 ms timeout probe with a 35 ms inter-probe wait. Only probes starting from the callback through the hidden publication count. Timeouts measure individual missed responses. They do not measure continuous freeze duration. Keyboard enqueue alone proves no processing. FILETIME correlates clocks across processes. QPC measures pulse durations. Paint observations include polling and desktop capture latency.

## Results

The **lead** column exposes differences in how far the outgoing scan could advance before switching. For after-ready it spans the logged child toggle to callback. For pending it spans the return-to-A callback to the next callback. **Mount write** is callback to first session rename. **Sum** includes the lead. **E ready** is the original callback-to-ready UI model metric, absent from the B08 shipping logs. The key was sent after the callback. Its write and screen delays are relative to that key. The first B launch allowed an extra second of lead. Its shorter callback delay therefore warrants caution. The comparable lead+write totals do not indicate an Explorer-specific seconds-long cost.

Worker, UI and Done in the instrumented table are offsets from the picker callback. Other phase durations overlap, including Join within Assign and Encode/Sync within Persist. The return-to-A row uses the first partial model. The driver deliberately switched away again before full completion. The visible Probe row is separate desktop evidence.

### Archived workloads, milliseconds

| Build | Exit A | Lead | Mount write | Sum | E ready | Key sent | Key → write | Key → hidden | Idle → write | Idle → shown | Missed | Answered |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1-B | after-ready | 2479.23 | 4053.79 | 6533.02 | – | 148.68 | 3908.60 | 3957.88 | 3.19 | 80.82 | 23 | 1 |
| 1-B | pending | 1555.96 | 4663.74 | 6219.70 | – | 136.15 | 4530.81 | 4599.76 | 3.07 | 81.42 | 27 | 1 |
| 2-E | after-ready | 1460.58 | 4857.69 | 6318.27 | 4863.12 | 134.26 | 4727.47 | 4780.89 | 3.05 | 80.46 | 28 | 1 |
| 2-E | pending | 1530.71 | 4652.90 | 6183.62 | 4657.85 | 100.11 | 4556.35 | 4610.08 | 3.01 | 80.54 | 27 | 1 |
| 3-E | after-ready | 1451.65 | 4850.99 | 6302.65 | 4856.32 | 115.41 | 4739.49 | 4780.29 | 2.91 | 81.56 | 28 | 1 |
| 3-E | pending | 1431.20 | 4845.57 | 6276.77 | 4850.37 | 117.18 | 4731.79 | 4785.03 | 3.04 | 97.48 | 28 | 1 |
| 4-B | after-ready | 1476.93 | 4841.87 | 6318.80 | – | 96.41 | 4749.30 | 4794.60 | 2.85 | 81.44 | 28 | 1 |
| 4-B | pending | 1436.32 | 4743.17 | 6179.49 | – | 100.95 | 4644.98 | 4699.29 | 2.58 | 81.30 | 28 | 0 |

### Return to large A, milliseconds

| Build | Mount write | E first model | First Probe ink | Diagnostic join |
|---|---:|---:|---:|---:|
| 1-B | 7.24 | – | 141.29 | – |
| 2-E | 3.55 | 42.32 | 140.16 | – |
| 3-E | 20.95 | 47.38 | 77.25 | – |
| 4-B | 2.43 | – | 127.31 | – |
| 5-E-diag | 3.11 | 12.79 | 63.01 | 0.31 |
| 6-B-diag | 2.46 | – | 125.71 | 0.34 |

### Phase attribution in instrumented processes, milliseconds

| Build | Old scan | Resolve | Assign | Join | B worker | B UI | E identity | E restore | Encode | Sync | Persist | Done |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 5-E-diag | refresh | 0.12 | 4834.82 | 4831.99 | 2.10 | 4842.76 | 0.21 | 0.15 | 0.05 | 0.61 | 2.32 | 4837.60 |
| 5-E-diag | initial | 0.11 | 4689.87 | 4686.77 | 2.16 | 4696.84 | 0.20 | 0.16 | 0.02 | 0.64 | 2.22 | 4692.49 |
| 6-B-diag | refresh | 0.11 | 4832.35 | 4829.51 | 2.03 | 4839.18 | – | – | 0.01 | 0.74 | 2.14 | 4834.70 |
| 6-B-diag | initial | 0.14 | 4647.30 | 4644.61 | 1.94 | 4653.53 | – | – | 0.03 | 0.71 | 2.18 | 4649.71 |

### Old worker overlap and input in instrumented processes, milliseconds

| Build | Old scan | Already listing | Full listing | Full sort | Join listing | Join sorting | Join remainder | Key → handler | After join |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 5-E-diag | refresh | 1330.61 | 5822.32 | 336.83 | 4491.41 | 336.83 | 3.74 | 4730.91 | 7.27 |
| 5-E-diag | initial | 1440.31 | 5793.30 | 327.23 | 4352.64 | 327.23 | 6.90 | 4603.20 | 6.59 |
| 6-B-diag | refresh | 1359.10 | 5851.88 | 333.25 | 4492.51 | 333.25 | 3.75 | 4744.25 | 6.69 |
| 6-B-diag | initial | 1526.27 | 5811.66 | 352.48 | 4285.13 | 352.48 | 7.00 | 4513.49 | 5.99 |

### Ownership path

The Open vault callback calls `install_vault` and only then refreshes and persists (`src/ui.rs:844–860`). The assignment in `src/ui/navigation.rs:209` starts the destination worker and drops the previous catalog on the UI thread. The old catalog sets its stop flag and synchronously joins the worker (`src/catalog.rs:154–161`). A scan checks cancellation before entering each directory. It does not check inside an ongoing `Vault::entries` call. For Z, that means enumeration, filtering, path validation and natural sorting across all 86,000 entries before returning (`src/catalog.rs:169–174`, `src/vault.rs:123–177`). B08 and E share the catalog code. E factors validation out of `resolve` and adds identity and restoration work around mounting.

The initial catalog worker publishes the root before finishing child directories. The current startup also requests a refresh (`src/ui.rs:239,277`). The worker processes refresh messages after its first publication, queues known directories and starts processing when its debounce condition is met (`src/catalog.rs:67–83,116–136`). A previously ready catalog can therefore have another scan in progress. The earlier callback-to-ready observations did not include worker markers, so the exact thread schedule of that historical run cannot be recovered.

### Preserved setup failure

[Run 49364852334](https://github.com/nxway/nxmd/actions/runs/49364852334/artifacts/16795348578), driver `160db98279d14b7529c55c581ee256307ea2fde0`, stopped after both Explorer processes failed to observe the very first Parent toggle within 15 s. Both timeout images show a collapsed tree. The click-return estimates from the setup stopwatch and event clock precede first model publication by approximately 86 and 58 ms. Bright pixels alone were inadequate for readiness. There is no frame at each earlier click, so the exact pixels that satisfied that condition are unknown. This failed run cannot establish switch behavior on E. The one earlier B process did complete. Its observed hotkey-to-publication delays of 5,555/6,647 ms versus idle 2.8/2.4 ms are retained outside the matched series. The revised driver required visible Parent and Probe rows, a dark following row and the first partial model log on E. No original deadline or action assertion was removed.

### Handoff

Keep the existing large-directory switch observation as a shared responsiveness follow-up. If separately prioritized, use both switch positions and a user-input witness to evaluate any bounded cancellation change, alongside stale-epoch isolation and worker retirement. No catalog redesign or automatic policy exception is implied. This evidence does not establish footprint compliance.

The evidence bundle contains both raw acquisition archives, the build-preparation failure, screen frames, the original interval log, diagnostic source diffs, all manifests, the comparison scripts and machine-readable rows. Run `sh reproduce.sh` with Python 3 and unzip in a disposable extracted bundle to recompute the comparison. The raw traces and supplemental diagnostics remain distinct from all shipping executions.
