# F4 Windows runtime audit

**Recommendation: FAIL. F4 is blocked by F4-RS-01 (P1).** On two separately allocated Windows runners, moving to the start of the plan’s 4 MiB table-dense document and typing one character left the main window unable to service probe messages for over 17 seconds. The expected saved byte never appeared within the 15-second watchdog. The frozen plan explicitly identifies serious repeatable UI starvation as a blocker. Both independent runs used the accepted production executable. The stop rule interrupted W1 and withheld the dependent W2–W6 sequence. This report covers completed observations, interrupted cells and unmeasured budgets.

## Subject and authorization

| Record | Exact identity |
| --- | --- |
| Packaged production source on main | `08a4182de24df0bf46e21bf09e2decec8b00b8a2` |
| Approved plan and fixed budgets | `7294c4b9a26c724764819fb044babde851d9dc84` |
| Owner authorization | Roadmap revision 15 at `666f0391a154c6d09864681b0c3ad0e6f5b59e43`, written before the first measurement |
| Production package | Artifact `15485128433`, ZIP SHA-256 `e2631d2a7880e596a9b939d04b10714b022a1109d07511d14529285b16b95137` |
| Executable used by native harness | SHA-256 `52577375405c3f6eeaf9e551df0f1b1a4d194b70e0af8f1823323537bb6b51cd`, checked alongside packaged commit.txt before launch |
| Reproduction code | `100f055` initial, `ec85321` two independent confirmations, `29d98b3` density controls, on `foundation/f4-runtime-audit` |

[Approved plan](https://github.com/nxway/nxmd/blob/7294c4b9a26c724764819fb044babde851d9dc84/docs/f4-runtime-audit.md) · [Production package](https://github.com/nxway/nxmd/actions/runs/46640688322/artifacts/15485128433) · [Baseline native dialogs](https://github.com/nxway/nxmd/actions/runs/46643266185)

## F4-RS-01 reproduction and controls

1. Generate the frozen fixtures with `python scripts/audit/f4-fixtures.py <new-directory> --count 250`. In a disposable vault, place a neutral `00.md` and copy `media/size-4096.md` as `01.md`. The latter contains 4,194,304 bytes, 171,195 lines and 28,532 small tables. Its SHA-256 is `2465c3c18783311b3e4ec292bc6727f5dfed08144c9c0b4a2037779e8e83b76e`.
2. Run the package from an unrelated directory. Verify the neutral note via clipboard, then open `01.md` from its real explorer row. In the first reproduction, select-all/copy never acknowledged the exact source within 15 s. The screenshot identifies the intended tab. Across the 19.0 s sample, CPU averaged **98.1%** of one core (median 100.2%, peak 103.4%). Private commit peaked at **1,275 MiB**. A high transient peak does not establish a leak.
3. For independent confirmation, open the same note, wait **120 s**, send Ctrl+Home, wait **2 s**, then type `x` without any select-all or clipboard request. Observe the actual note length and exact contents through autosave. A separate process sends WM_NULL to the pinned main HWND with a 200 ms timeout and a 50 ms interval between attempts. Reverse the order of plain/formatted runs on the second host.
4. Both packaged instances accepted key injection in under 30 ms, but neither acknowledged the changed file length before the watchdog. Consecutive unsuccessful window probes spanned **17.453 s** on runner `1000000293` (PID 8564) and **17.104 s** on `1000000294` (PID 1708). These are first-probe-start to last-timeout spans, with brief gaps between probes. They started after Ctrl+Home and before the character was sent. This experiment establishes unresponsiveness of the navigation-plus-typing sequence. It does not isolate a particular Rust function, establish data loss, or determine eventual save latency after the watchdog terminated the disposable process.

| Matched control | Native result |
| --- | --- |
| 4 MiB plain text, same bytes in length, newline positions and Unicode | Cold open/select/copy took 843 ms. Five edit/select/copy samples took 370–599 ms. Across the paired heartbeat runs, five verified single-character autosaves took 956–1,037 ms including the 900 ms debounce. One plain trial’s observer encountered a transient missing path during observation and has no timing result. |
| 4 MiB source with 32 tables, other formatting and line structure preserved | Two native launches acknowledged open/select/copy in 663 and 1,158 ms. Both completed five edit/select/copy/Undo checks. The respective maxima were 571 and 854 ms. |
| 1 MiB dense Markdown (7,133 tables) | Five original compound input samples took 2,598–3,508 ms (median 2,872). On two settled launches, all six single-character autosaves succeeded in 934–1,415 ms. Longest consecutive failed main-window probe span was 798 ms. The two operations measure different things. |
| 1 MiB with 32 tables / 1 MiB plain | Two 32-table launches had 202 and 235 ms maximum input times. Plain input peaked at 172 ms in the initial transition control. |
| 256 KiB dense / plain | Both opened and passed five reversible edits. Maximum compound acknowledgement was 195 ms for each. |

The large dense fixture is an intentionally bounded stress case. These measurements do not support extending the finding to all 4 MiB files or to ordinary exercise tables. The release executable, exact source bytes, controls, action ledger, process series, independent heartbeat CSVs and watchdog screenshots make the failure independently reproducible. The samples of five are reported as observed values, without p95 claims. Two independent 15 s watchdog failures activated the stop rule.

[Initial native runs](https://github.com/nxway/nxmd/actions/runs/46660918076) · [Paired main-window and durable-byte probes](https://github.com/nxway/nxmd/actions/runs/46662785896) · [32-table controls](https://github.com/nxway/nxmd/actions/runs/46663125792)

## Pilot and measurement quality

The hosted image was Windows Server 2025 build 26100, runner image `20261123.321.1`, with four logical processors, about 16 GiB RAM and a 1024×768 interactive desktop. Hyper-V Video reported 1 Hz. This environment cannot establish a physical 60 Hz presentation budget, mixed-DPI behavior or discrete GPU residency. Hostnames repeat on the runner image. GitHub runner IDs, native PID and start timestamps distinguish allocations and launches.

The external sampler used monotonic elapsed time and cumulative Windows process CPU, I/O, working set, private commit, threads, handles, GDI and USER counts. CPU percentages use one logical core as 100%. The time-weighted mean is the difference of cumulative CPU divided by the full elapsed interval. Median and peak use individual interval rates. All nine W0 periods returned 601 samples over approximately 600 s. Maximum observed W0 gap was 1,031 ms. In the pilot, 31 samples covered 30 s at 979–1,012 ms spacing. Cross-checks matched private bytes, working set, handles and threads at the endpoint. GDI and USER gave positive controls. CPU quantization can produce zero medians during light periodic work.

Across eight counterbalanced blocks of 32 native edit/select/copy operations, the median of block medians was 158.76 ms sampled and 159.27 ms unsampled (−0.32%, inside 5%). Process Monitor raised total broad native-smoke driver time by 12.1% and 13.0%. The short portability driver showed +80% and +226% including tracer-side monitoring and control overhead. These exceed the 5% instrumentation flag. Traced timings serve attribution only. Raw trace counts do not measure physical disk traffic. The audit used disposable portable installations, vaults, helper PIDs and isolated profile paths. The trace runs used the hosted runner’s elevated identity.

[Pilot receipts](https://github.com/nxway/nxmd/actions/runs/46655323296) · [Paired Process Monitor controls](https://github.com/nxway/nxmd/actions/runs/46660010595)

## W0 idle and W1 live sets

Each entry below is **median / time-weighted mean / peak CPU**, in percent of one core. Each sample window is ten minutes. All nine meet the frozen ≤1% W0 median budget. Each recorded zero process write bytes. The one-note windows averaged 3.80–3.85 KiB/s of process-wide reads.

| W0 replicate | Empty, focused | One note, focused | One note, unfocused |
| --- | ---: | ---: | ---: |
| 1 | 0 / 0.615 / 4.71 | 0 / 0.583 / 3.21 | 0 / 0.594 / 4.64 |
| 2 | 0 / 0.654 / 4.78 | 0 / 0.680 / 6.23 | 0 / 0.716 / 4.72 |
| 3 | 0 / 0.221 / 6.32 | 0 / 0.383 / 6.40 | 0 / 0.344 / 6.39 |

Fresh-process time to a main HWND was 134–174 ms; warm same-install launches were 73–115 ms. These timings end at the native window. Empty private plateaus were 36.0–36.9 MiB. One-note private plateaus were 44.8–44.9 MiB. The corresponding working-set plateaus across these cases were 16.1–16.4 MiB.

Six W1 idle cells finished their full observation windows before cancellation. Mean/median/peak below use the same definitions as W0. Sums include all process reads, with no claim about paths from these counters alone.

| Catalog / tabs | Time-weighted CPU | Median CPU | Peak CPU | Private plateau, MiB | Read KiB/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| 250 / 1 | 0.56% | 0% | 4.71% | 43.0 | 3.8 |
| 250 / 10 | 0.59% | 0% | 3.21% | 43.7 | 38.0 |
| 1,000 / 10 | 0.66% | 0% | 4.73% | 44.8 | 38.0 |
| 1,000 / 50 | 1.05% | 1.48% | 4.66% | 47.7 | 190.0 |
| 10,000 / 50 | 0.40% | 0% | 6.21% | 52.6 | 193.3 |
| 10,000 / 100 | 0.69% | 0% | 6.28% | 55.4 | 380.0 |

The completed 100-tab cell met the ≤3% idle median budget. The interrupted matrix cannot support three-launch catalog scaling estimates. The cancelled workflow retained the completed W0 and partial W1 archives from all three runners. [W0/W1 evidence](https://github.com/nxway/nxmd/actions/runs/46655861699)

## B01, object lifetimes and storage durability

**B01 remains open.** In disposable test builds of the exact source, both Windows and Linux counted actual saved string lengths and capacities at 32-edit boundaries. For equal-byte 256 KiB fixtures after 320 committed replacements, both formats retained 256 snapshots totaling 67,206,912 bytes; capacity equaled length. At edit 256 the payload was 67,174,144 bytes. The extra 64 edits increased payload by 32 KiB. This meets the payload attribution check (≤1.25× length + 1 MiB) for this probe. It does not demonstrate the production 384 MiB incremental private budget at 1 MiB or with four saturated histories, the production private plateau from 256 to 320 edits, or a fleet-wide history byte bound. In the short native history qualification, real paste, Undo, Redo and a new branch were checked. Full W3 saturation and close budgets remain open. The reproduced stall predates accumulated Undo history.

In Windows and Linux test builds all weak editor references expired in each of 50 open/close cycles. Ten Windows watcher bursts converged to the exact 1,001-entry published catalog in 248–270 ms after explicit refresh. Three image-store tests passed on each platform (budget, shared pixels/retirement, closed in-flight request), as did stale recovery-generation retirement. These are isolated ownership receipts; the packaged process-level W2 and W6 plateau budgets still require measurement. A shortened native lifecycle and soak qualification validated the PID, visible-window count, ordered tabs, active path, hashes, vault and draft state at checkpoints. The shortened run cannot substitute for either four-hour soak.

[Isolated Windows ownership diagnostics](https://github.com/nxway/nxmd/actions/runs/46659489449) · [Native history qualification](https://github.com/nxway/nxmd/actions/runs/46656615481) · [Native vault and recovery-review qualification](https://github.com/nxway/nxmd/actions/runs/46656277070) · [Image, table and soak driver qualification](https://github.com/nxway/nxmd/actions/runs/46657685894)

## Footprint and conflict controls

Four complementary signed Process Monitor 4.13 captures covered portable startup, lease/refusal, relocation, explicit legacy import, native dialogs, image import, editing, forced termination, recovery and shutdown. Raw PID-filtered operations include failures and reads. The table counts only successful **WriteFile** operations. Registry value writes are a separate operation class. Native-smoke receipts also checked conflict-vetoed close, two recovered generations, a separately saved copy and preservation of original bytes.

| Capture | nxmd PIDs | Portable data | Selected vaults | NTFS metadata | Named pipe | Registry value writes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Portability, rep 1 | 7 | 69 | 0 | 55 | 6 | 6 |
| Portability, rep 2 | 7 | 67 | 0 | 53 | 14 | 9 |
| Broad native, rep 3 | 11 | 616 | 2,164 | 1,127 | 4 | 838 |
| Broad native, rep 4 | 11 | 613 | 2,164 | 1,117 | 4 | 856 |

The 2,164 writes per broad run sorted into six disposable vaults, including transactional journals, attachments and recovery scenarios. Successful file payload writes outside the expected application and vault roots resolved to volume metadata or IPC. Registry activity included Windows BAM, Notifications, Explorer/Common Dialog MRU, Shell Bags, Internet Settings ZoneMap and TIP aggregate telemetry. Handle tags and opens are separately visible in the raw rows. Prior F2 evidence and native dialog controls support OS attribution for these families. The exported CSV lacks per-write call stacks; classification from path, operation and scenario does not prove a system-wide absence of writes. Tracer backing files, driver activity and the observer’s CSVs belong to the harness. The footprint result applies to the captured intervals. The full repeated storage-growth and ETW loss-accounting gates remain open.

A qualification probe initially sampled the wrong screen region. Its timeout screenshot showed the conflict action strip correctly painted at the bottom. The corrected probe positively identified the strip after same-size changes with the original mtime restored (94 and 1,273 ms). It also verified deletion and exclusive-sharing detection, durable draft bytes, close veto and restored saving. Two detection samples do not establish p95 or the full W5 stress gate. [Corrected native controls](https://github.com/nxway/nxmd/actions/runs/46658283186)

## B02 polling and attribution

**B02 is a measured scaling cost. These cells do not establish a separate polling blocker.** After a two-minute settle, three independent traced launches per set inspected every successful non-paging ReadFile on the eligible note paths over a fixed 125 s interval. Every target appeared. No note-body reads hit the unopened control. No paging reads or undecodable length fields required exclusion on these paths. These are logical reads and can be served entirely from cache.

| Live set | Reps 1 / 2 / 3, equivalent full sweeps | Attributed bytes per 125 s | Approved byte band | Observed rate |
| --- | --- | ---: | ---: | --- |
| 100 × 8 KiB | 62 / 61 / 61 | 49,971,200–50,790,400 | 43,171,840–60,293,120 | 390.4–396.8 KiB/s |
| 4 × 1 MiB | 59 / 60 / 60 | 247,463,936–251,658,240 | 221,039,821–308,700,774 | 1,933.3–1,966.1 KiB/s |

Both sets met the frozen file-I/O budget in all three launches. With the tracer on, 100-tab CPU medians were 3.05%, 1.53%, 3.07%; weighted means 2.48%, 1.72%, 2.54%; peaks 9.32%, 12.66%, 7.91%. Four-large medians were 1.48%, 0%, 0%; means 1.05%, 0.70%, 0.75%; peaks 4.66%, 7.82%, 4.65%. Two traced medians were just above the 3% ordinary **untraced** idle budget. The tracer calibration exceeded the observer-overhead limit. The completed untraced 100-tab matrix cell had a 0% median. This is insufficient to pass or fail the three-launch production CPU gate. On resumption, complete the untraced matrix and use five matched launches for the near-boundary traced comparison. The same-mtime, deletion and denial controls support conflict detection. A stress-detection p95 and the full repeated recovery/queue-drain checks remain open. No change to full-byte conflict verification is supported by these results. [Three attributed W1 comparisons](https://github.com/nxway/nxmd/actions/runs/46663212765)

## Foreground input during ordinary polling

Three independent hosts each performed 100 native edit/select/copy/Undo cycles at each tab count on a 1,000-note catalog. Each acknowledged the real clipboard and restored and checked the original file hash. The 1,200 measurements met both ordinary input budgets: p95 ≤400 ms and added same-host p95 ≤100 ms. The maximum individual operation was 315 ms. These measurements cover the 8 KiB active document.

| Tabs | p95 ms, reps 1 / 2 / 3 | Median ms across individual launch medians | Paired p95 change against one tab, range (ms) |
| ---: | --- | ---: | --- |
| 1 | 190.5 / 190.4 / 277.6 | 158.3 | reference |
| 10 | 223.4 / 188.8 / 266.9 | 156.9 | −10.7 to +32.9 |
| 50 | 185.4 / 200.5 / 208.3 | 156.9 | −69.3 to +10.1 |
| 100 | 191.9 / 187.2 / 192.6 | 157.9 | −85.1 to +1.3 |

The descriptive 95% paired bootstrap intervals for the median difference (10,000 resamples of the three launch pairs, seed 419) span those same endpoints. The controls show variation between launches and no consistent latency increase in this workload. [Native foreground acknowledgements](https://github.com/nxway/nxmd/actions/runs/46660238595)

## Budget and execution ledger

| Gate | Decision supported by the evidence |
| --- | --- |
| W0 startup and idle | Three complete replicates. Median CPU and quiescent writes met the stated limits. |
| W1 live sets and responsiveness | Partial matrix, three complete ordinary active-input controls, three complete attributed two-size polling controls. **FAIL on F4-RS-01**. Six idle cells have full 120 s observations. The matrix did not finish in triplicate. |
| W2 matched lifecycle | Native driver qualified real edit/save/Undo, vault switches, dialog cancellation and child-window closure. The warmed and final one-tab states had one visible HWND and the same retained draft hash. Full 10+50-cycle private growth ≤max(16 MiB, 10%), working-set growth, +8 handles / +2 threads / +4 GDI / +4 USER and ten restarts are unassessed. |
| W3 live history | Test-only 256 KiB payload check met the capacity limit. The packaged qualification checked four separate pastes, Undo, Redo, branch replacement and coalesced typing on the small fixtures. Full W3 saturation, 384 MiB incremental private and final-64-edit growth ≤max(8 MiB, 10%) remain unassessed. |
| W4 native layout, image and GPU | Production driver qualification exercised real images, errors, 129 distinct references and a 300-action scroll/resize cycle with 0, 8 and 32 tables. CPU cost was 25.57, 29.01 and 29.74 ms per injected action on that launch. The ≤2× cost rule requires **repetition of the same fixture**. Repeated cycles, the >max(32 MiB, 15%) GPU residency check and p95 ≤50 ms on a measured 60 Hz desktop remain unverified. A zero GPU counter on the virtual adapter is inconclusive. |
| W5 queues, I/O, persistence | W1 attributed polling passed. Test-only Windows watcher convergence after explicit refresh met the 30 s bound. Successful native recovery and footprint controls support durability for their recorded cases. Full W5 detection distributions, physical reads, native watcher failure/fallback, per-task high-water marks and repeated disk-retention budgets remain open. |
| W6 uninterrupted lifetime | **0 of 2 four-hour soaks.** The short driver qualification returned to the same ten-note live set in the same PID, with a matching vault, selection of active tab, source hashes and zero user drafts. No evidence exists for the ≤4 MiB/hour slope, final plateau ≤max(24 MiB, 10%) of block 2, native resources after four hours, or background progress over that interval. |

The approved ordering gates did their job. The stopped W1 workflow preserved partial archives. The W2–W5 sequence and both soak jobs skipped after their prerequisite failed. The separately running ordinary input and attributed polling controls finished. No stage is credited for a skipped job or shortened qualification. [Short-suite gate](https://github.com/nxway/nxmd/actions/runs/46658764542) · [Soak gate](https://github.com/nxway/nxmd/actions/runs/46659404682)

## Retest and disposition

F4 remains **BLOCKED**. F4-RS-01 is the single confirmed milestone blocker. The observed cold and settled failures, distinct host allocations, precise input ledger, equal-byte plain controls and reduced-density controls justify stopping the affected work. They do not determine the minimum corrective code change. Owner authorization is required for a production correction.

For a correction, repeat the original transition and settled Ctrl+Home/typing probes on the packaged SHA. Verify correct clipboard bytes, timely message-pump progress, exact committed/autosaved text and Undo restoration. Run equivalent 32-table and equal-byte plain controls. Collect enough acknowledged operations for the frozen stress latency budget. Preserve safety and sample-loss checks. Once the blocker passes independent retest, resume the outstanding short-suite cells and both real four-hour processes under the existing budgets. B01 and B02 stay on the roadmap. The audit makes no F5 or release decision.

The evidence bundle contains the original GitHub artifacts, an artifact digest manifest, Linux diagnostic output, analysis data and reproduction commands. Raw counters retain native units; a bundled reduction reports CPU median, time-weighted mean and peak for each sampled PID and condition, including qualifications. Descriptive statistics are grouped by independent process/host. The production binary and source were untouched throughout.
