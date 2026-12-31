# NXMD · Issues, limits and decisions

[Roadmap](../ROADMAP.md) sets priorities. This ledger carries unresolved conditions forward. Link to it instead of copying the inventory into each work order. Historical findings describe the cited build unless verified more recently.

## External drives and Windows icons

**SEC-01 · Dependency audit failed · hold promotion.** The [31 December results](external-drive-checks.md) on `8ebdf63` identify four RustSec advisories in the Windows graph and five additional package/version matches on other targets. The lockfile is unchanged from Sprint 7. Treat remediation as a release priority. Application reachability and impact remain unverified. Address the affected dependencies, repeat the audit and independently verify the new package. Preserve the earlier scoped approval and all other holds.

[Candidate evidence](external-drive.md). Sprint 7 can reject New Folder on a connected local exFAT drive when its identity query is unsupported. The correction also follows verified file moves and aligns the small Windows icon frames. Keep the public ZIP and main distinct from the tested branch. Physical shell caching, abrupt drive removal and external writers racing a final OS call remain outside the demonstrated guarantees.

## Confirmed defects and measured debt

| ID | Classification and evidence | Disposition and check |
| --- | --- | --- |
| Large EOF | **Two P2 observations.** [2× scale receipt](https://github.com/nxway/nxmd/blob/a406b7b20a8688ea2730d486eb8d80a2aef67a16/docs/perf04-eof.md) failed on snapped adjacent coordinates. At 96 DPI Ctrl+End on a 4 MiB plain fixture could leave the head painted after 17 s until Left. | Keep the strict assertion and [native paint comparison](perf02-exact-row-capacity.md#historical-eof-behavior) separate. Neither is resolved by the allocation changes. Recheck on affected packages before scheduling. |
| B01 | [Local history corrected](efficiency.md#results) on 3085097. 256 exact transactions, reversible local splices. [Snapshot baseline](f4-resumed-audit-results.md) retained. | Large replacements and IME can still hold whole values. No total byte cap. Preserve source, selection, Undo and IME oracles. |
| B02 | [Reduced metadata work](efficiency.md#results). One Windows recursive subscription per catalog. Eligible bytes still checked every two seconds. | Keep conflict protection. The 100-tab pair both read 44.53 MiB in 120 seconds. [Historical evidence](f4-resumed-audit-results.md). |
| B03 | Legacy edit paths and optional vendor overlays | Reproduce an actual contract failure before scheduling changes. |
| B09 | P3 vendor example build debt on Linux. Missing `os_spellcheck` import at demo.rs:16 on `08a4182` and `d33f638`. | Recheck with `cargo test --locked --no-run -p zorite-editor --example demo`. Separate from application and editor library results. |

## Held decisions

### Main window

[Branch f1d660c](https://github.com/nxway/nxmd/blob/f1d660cecc7c179d2eb7c1466e293e903a865ac4/docs/window-restoration.md) contains the [reviewed ed4f700 build](https://github.com/nxway/nxmd/blob/f1d660cecc7c179d2eb7c1466e293e903a865ac4/docs/window-independent.md) and reconciles the Explorer checkpoint. Engineering, hosted functional and both footprint controls passed on that candidate. Hosted evidence covers one 96-DPI display only. Integration remains BLOCKED.

Use the pinned desktop kit and original ZIP on two physical displays at unequal DPI. Record movement across displays, negative origins, cold restart on secondary, maximized close and restart, Restore Down and repeat for drift. Separately check missing display and changed work area. Capture actual DPI, bounds, maximization and complete session. Review gaps independently. Preserve consent, protected v3 migration, distinct backup safety and actual old-reader refusal. Require alignment with current main and fresh integrated-package checks. Otherwise defer.

### Settings and Custom

**S5 complete. Historical Shell transfer route remains rejected.** The [independent functional review](https://github.com/nxway/nxmd/blob/d60cca44554cbc0d66584c9533cdbae77d391a2e/docs/evidence/s52/corrective-independent/functional/README.md) closed IA-01 (invalid JSON) and IA-02 (surviving preview) on `20db44f`. Preserve the [approved scope](https://github.com/nxway/nxmd/blob/d60cca44554cbc0d66584c9533cdbae77d391a2e/docs/s5-settings.md), 61 roles, protected preferences and six Find paint assertions. A veto must keep preview alive until final close acceptance.

- [Default control PASS, extended assertion FAIL, extended compliance UNVERIFIED](https://github.com/nxway/nxmd/blob/d60cca44554cbc0d66584c9533cdbae77d391a2e/docs/evidence/s52/corrective-independent/footprint/README.md). Preserve 476 primary (310 existing opens, 150 direct dialog operations, 16 residual) and 24 supplemental observations, incomplete payloads, RunMRU, ZoneMap, MuiCache, IPC, TIP, worker/downstream uncertainty and interrupted captures.
- [Bounded investigation complete](https://github.com/nxway/nxmd/blob/d60cca44554cbc0d66584c9533cdbae77d391a2e/docs/s5-settings-picker.md). On Windows build 26100, hosted image 20261207.335.1, opening Import or Export initialized absent HKCU ZoneMap values or changed `0001` to `1110` before confirmation. Matching `1110` ended equal. Order is ProxyBypass, IntranetName, UNCAsIntranet, AutoDetect. Cancel and exit retained changes. All three native alternatives failed preservation. Historical preimages, wider policy effects and security consequences remain unknown.
- The owner superseded the native theme-transfer requirement only. [Settings](s5-settings.md) uses local path fields for JSON. [Independent controls](s5-completion.md#corrected-candidate) verified the replacement, protected storage and closure of IA-03 through IA-05 on the accepted product. Any recording-specific risk decision is separate. No implicit exception, registry repair, policy change, allowlist expansion or new picker trial without a specific hypothesis or supported guidance. The Windows Shell support draft stays private and unsent.

### Performance

[Efficiency campaign and F4 review](efficiency.md#results) · EFF-IA-01 closed. Retain the +8 Semaphore step, one unidentified net object per long run, a late +5 handle change, matched thread thresholds, CRLF Undo CPU, loading labels, redacted workspace warnings, two-pixel Dark variation and original mixed preview failure. No retroactive explanation of earlier observations. Whole-value rewrites, large scans and dense visible media remain costly. No change to F4 conditions, acceptance policy or independent holds.

**PERF-03 DEFERRED**, with production suspended across packages. [Native evidence](performance-program-report.md) retains the one-pixel geometry differences, incomplete matched launches, two clipboard threshold crossings, zero complete replay pairs and all 13 resource flags. Preserve the savings, publication equivalence, release, footprint and dialog evidence on that candidate. [Reactivation conditions](../ROADMAP.md#reactivation-conditions) require a qualified environment, exact geometry, complete paired timings and independent acceptance. No automatic successor.

## Enhancements and coverage

| ID | Retained issue | Next check if scoped |
| --- | --- | --- |
| B04 | [S6 playback and paste](images.md) cover GIF/WebP playback and selection replacement. | Keep physical Explorer file-drop coverage open. Preserve bounded decode, malformed input, retirement and attachment-byte checks. |
| B05 | [S6 Explorer and tabs](s6.md#tabs-and-explorer) include recoverable folder changes, reordering and recent vaults. | Keep no-overwrite, references, watcher lifetime, live editor identity and bulk-close veto checks. [Folder limits](s6.md#before-moving-or-deleting-a-folder) apply. |
| B06 | [S6 writing and menus](s6.md#writing) cover marker selection, list continuation, contextual tables, block movement, feedback and initial heading spacing. | Preserve source, keyboard, hit-test and resize assertions. Pointer comfort and accessibility beyond demonstrated controls remain unverified. |
| B07 | Clean-machine Windows runtime, notices, broader DPI, IME and OS coverage | Check each release's [requirements](windows-release.md). Hosted evidence covers only the tested environment. |
| B10 | P3 physical rapid typing on `5718e2f` briefly outran caret following | Monitor sustained input and catch-up on physical desktops. |
| B11 | Open Vault rejects ancestors of portable data, possibly the drive root | Keep containment until separate protected-subtree design and validation. |
| B12 | Temporary reveal of hidden delimiters while stepping through Find | Enhancement only. Accepted source-only behavior remains valid. |

Physical follow-ups include S4.3 query focus, S4.4 discoverability, status prominence and pointer comfort, S4.5 navigation and v0.4 desktop coverage. Preserve hosted results without claiming physical approval. B08 Retry label spacing remains P3.

The [candidate dialog receipts](document-caret.md#consolidated-windows-validation) retain a missing Save as Copy read and a separate unchanged replay PASS. The original file and timing discrepancy is unresolved.

## Sprint 6 observations

[Build history](s6-acceptance.md#earlier-builds-and-retained-failures) retains the image-poll timing observation, S5 and S6 two-pixel comparisons, stale-root rebind, bulk-save wording, clipped caret, rejected bounds shortcut, table byte-column and task marker failures, grip and recent-vault contrast, and both [premature selection samples](s6-acceptance.md#selection-presentation-on-windows). See the [interactive resize regression](s6-acceptance.md#resize-correction) and [measured F4 follow-up](s6-acceptance.md#resource-observations). [Integrated follow-up](evidence/s6/integrated.md) retains the measured resource windows, variable first-window timing and transient reflow on external attachment replacement. No change to the viewport hold or B10.

## Runtime monitoring

[Sprint 7 observations](s7-validation.md#matched-windows-observations) · The accepted candidate stayed under the investigation thresholds. Preserve the early lifecycle handle threshold crossings, limited idle periods and unidentified objects. Keep the existing F4 rules. The two pointer focus corrections and the inspection-frame sampling evidence remain with the failed package's record.

[0.5 Beta observations](beta/validation.md#resource-controls) · Preserve the original protected New Note refusal, redacted history messages, +11 handle step and [search thread counts](beta/validation.md#search-thread-observations). The focused idle totals fell to or below initial for threads. Specific ownership and long-term bounds remain unverified. Keep the same monitoring triggers.

[Frozen F4 protocol and all budgets](https://github.com/nxway/nxmd/blob/7294c4b9a26c724764819fb044babde851d9dc84/docs/f4-runtime-audit.md) · [W0–W6 ledger](f4-hosted-completion.md) · [Owner conditions](../ROADMAP-152.md#owner-decision-on-w2-and-w6--2026-12-03)

- Investigate gross changes of **+8 process handles, +2 threads, +4 USER or +4 GDI** at equal settled state. Keep every count. Check owner, repetition and idle recovery. Reinvestigate progressive growth, per-operation accumulation, nonretiring owners, correctness regressions and relevant Windows backend changes.
- Preserve W2 private growth ≤ max(16 MiB, 10% warm) after 50 cycles. W6 slope ≤4 MiB/hour and final within max(24 MiB, 10%) of block two. Keep all other frozen CPU, latency, memory, I/O, task, safety and stop rules.
- F4 CONDITIONAL PASS applies to `9c473f5` and its measured workload only. W2 handle deviation accepted as P2. Both uninterrupted W6 runs included a first-use step, ending +370 hosted / +401.5 standard handles, +14 USER and +26 GDI. Hosted handles rose another 11 between blocks one and eight. Individual ETW, semaphore and event attribution, longer bounds, GPU residency and physical timing remain open.
- Keep the original Find +8 step, S5.1 +9/+3, [Explorer resource series](explorer-integration.md#observations-to-retain) including 1,000-file Vault Search +8 handles/+3 threads and [window Find +8/+12](https://github.com/nxway/nxmd/blob/f1d660cecc7c179d2eb7c1466e293e903a865ac4/docs/window-independent.md). Short plateaus do not prove indefinite safety. Do not repeat F4 without relevant evidence.
- Retain the [S5 short lifecycle and Find/Search series](s5-completion.md#resource-context), including the repeated 1,000-note trigger, redacted teardown errors and limited idle windows. [Integrated observations](s5-completion.md#integrated-resource-observations) retain Find +9 handles and +3 threads, slower observed window appearance and variable clipboard timings. No change to attribution or monitoring thresholds.

## Historical test and driver limitations

- [S5 validation](s5-completion.md#windows-receipts-and-continuations) preserves a denied Windows clipboard open during a table fixture reset, a tool acquisition failure and an unindexed terminal in a separate preflight. The shorter table stayed intact and the clipboard lock owner is unknown. A single-paste check and both original checks subsequently passed. No clipboard correction is claimed. A client resize after restoration can crop the last visible row. See the [matched-size control](s5-completion.md#corrected-candidate). The [integrated first pair](s5-completion.md#reading-position-and-first-frame-evidence) differed by one green level at two pixels on the first clipped scanline. Preserve the failed comparison and its strict passing continuation. The cause remains unknown.
- [Full-system campaign](https://github.com/nxway/nxmd/blob/80283d71617217872e0d33121726cc6c9885ab47/docs/full-system-torture-test.md). P3 pending-image observation depends on watcher scheduling in controlled tests. Decode, reveal and source passed. The original Windows failure has no matching trace. Keep the 15-second missed row click and the separate installed-vault versus session discrepancy. Neither original cause was proved.
- [Search controls](https://github.com/nxway/nxmd/blob/0f0b2140eb39439d2512c48cf1b6a81f2d273341/docs/perf-workers-research.md#retained-search-assertion). Remove/recreate ordering reproduced one match before catalog republication and three afterward. The separate transient unavailable-status assertion remains distinct. Preserve both.
- [B13 measurements](b13-catalog-retirement.md). Retain the pre-callback folder timeout, first-row caret in the parked explicit-spaces frame, acquisition HTTP 429, late HWND messages and gross +9/+12 in the incomplete series. In the complete comparison +11 main and +8 candidate reached the investigation threshold. Preserve thread-handle and event attribution limits and all separate search measurements.
- [B13 setup](large-vault-switch.md#preserved-setup-failure). Retain first-toggle timeouts outside the matched series. Bright pixels alone did not establish a ready row. Keep the original assertion and distinguish driver readiness from command response.

## Footprint exceptions

Only these integrated or released binaries received owner risk acceptance. Their portable footprints remain **UNVERIFIED**. Failed captures neither demonstrate a product regression nor prove compliance. Preserve all original failures. A later successful trace belongs to its own binary and measured interval.

| Decision | Source and artifact | nxmd.exe SHA-256 |
| --- | --- | --- |
| [PERF-02 integrated only](perf02-integration.md#executable-specific-owner-disposition) | `aad4cfaa1894ff76eba6467b14f970ea6b651587` · 16428252217 | `af8143a5b54ab044f200695213c1511f79d00f0a9eac79fc170fa373c5900a0c` |
| [v0.4.0-alpha only](release04-validation.md) | `e510d16131981ba1e4b456ddcb6e51dac07cf362` · 16565860012 | `8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b` |

Retain the interactive Windows verification requirement and original kits. All future builds keep the default gate. Capture readiness, encrypted raw evidence access, delivery lifetimes and complete attribution are separate from exact saved-byte verification. A synthetic qualification on another host cannot clear a recording.

The [r156 CI checks](repository.md#r156-verification) passed the default gate. Retain the main recording’s early indexed cutoff, three incompletely attributed late registry events and short resource series. No new exception.

## Closed findings and unresolved observations

- **[H01 and H02](h01-h02.md) · P2 each, CLOSED.** Reproduced on `770f35a`, corrected on `99a2326`, integrated `c002deb`. [Independent verification](evidence/maintenance/footprint-review.md) covers the original integrated executable. Both prior product recordings missed shutdown despite matching export counts. Preserve the [qualification failure, continuation and new acquisition](evidence/maintenance/footprint.md). Future default traces require positive indexed completion for both actors. No new destination exception or clearance for other builds.

- **CARET-IA-01 CLOSED.** P1 [rejected 26ff6047](document-caret.md#caret-ia-01-windows-move). The two original false successes lack physical after-images. Subsequent 62-unit probes on both old production trees left the original file ID and bytes under an unintended longer name. [Correction and integrated independent PASS](windows-move-safety.md#integrated-main) cover terminated input, no-overwrite rename, verified identity, bytes, live editor, session and moved-caret restart. On an uncertain result preserve the editor and draft. Keep all failed workflow and pre-confirmation observations separate from their continuations.
- **B08 CLOSED.** [Historical denial](f4-b08-diagnosis.md) affected workspace publication. [Independent integrated PASS](b08-integration.md) on `7bc73a7` verified bounded latest-intent retries and explicit close decisions. Preserve default footprint PASS and incomplete extended attribution including the 24-byte registry event. Original denying handles, oversized-table startup failure and prompted-exit HWND diagnostics remain unresolved. Keep the failed job and authenticated continuation separate. Synchronous I/O can stall, external writers can race final checks and power-loss durability is unverified.
- **B13 CLOSED.** [Synchronous retirement stall](large-vault-switch.md) on the 86,000-file fixture. [Main verification](b13-catalog-retirement.md) covers pending and refresh departures, not arbitrary storage stalls. Retain all failed attempts, F4 flags and callback ownership limits.
- **Explorer CLOSED.** [Independent main review](explorer-integration-review.md) includes actual protected upgrade, backup, downgrade refusal, folder changes, restart, exact-package dialogs and qualified footprint. Keep both original candidate failures and the failed integrated default recording. No exemption.
- F2 recovery, F3 geometry and F4-IN-01, RS-01, LC-01, LC-02 and Open Vault corrections stay closed. Retain the [historical decisions](../ROADMAP-152.md), clipboard sentinel, unexpected picker character, focus/timeouts, row-selection and native teardown observations.
- S4.2 IA-01/02 closed. The historical JumpReceipt assertion was superseded for live visibility only. Retain [the failed assertion](s4-in-note-find-corrective-retest.md) and [UA-01](s4-find-owner-selection.md), closed NOT REPRODUCED / owner retest PASS with no production fix or established clipboard cause.
- [S4.3](s4-vault-search-corrective-retest.md), [S4.4](s4-local-links-engineering.md) and [S4.5](s4-history-independent.md) IA-01 closures stand. Keep the simulated clipboard correction separate from the unexplained selection paint discrepancy, both screenshots and unchanged replay. Preserve the white-client startup and pending image-decode assertion failures and passing replays.
- [PERF-01](perf01-selection-timing.md) closed with 12 diagnostic gestures and an unchanged standalone replay. The first selection-paint anomaly remains unexplained. [S5.1](s5-visual-independent.md) independently qualified the distinct gutter-grip observation. Do not transfer that explanation.

## Change control

- **EFF-VAL-04 · copy close observation** · [Standalone session sample](efficiency.md#integrated-verification) at 3085097. Copy payloads correct. First saved-state read still selected Z-copy. Later frame showed the two expected tabs with Smoke active. No second read in the failing process. Four matched controls preserved all first and later checks. Original cause and final disk state unknown. Keep the 300 ms assertion.
- **EFF-VAL-03 · selection timing retained** · [First standalone failure and matched review](efficiency.md#integrated-verification) at 3085097. Clipboard exact, first frame 0 qualifying pixels, exception frame 7,448. No recurrence in 16 sampled gestures or separate standalone continuation. Cause and original latency unresolved. Preserve the immediate assertion and the earlier [PERF-01 record](perf01-selection-timing.md).
- **EFF-VAL-02 · original IME deadline retained** · [Main verification](efficiency.md#integrated-verification) at 3085097. Exact か in editor and draft but original bytes on disk at the 1.8 s post-Enter observation. First attempt remains failed. The paired diagnostic, independent check and unchanged full continuation passed. Cause and eventual publication in the first process unknown. Retain the original deadline and trace through retirement on recurrence.

For a new issue record ID, observed behavior, severity, affected SHA and milestone, reproduction or uncertainty, impact, decision and acceptance test. Verify current behavior before scheduling. Preserve evidence and return to interrupted work only after blocker acceptance.

- **VIEWPORT-VAL-01 · original failure retained** · Mandatory post-integration validation failure on [770f35a](document-viewport.md#post-integration-hold). Product severity undetermined. The first 850 px table screenshot shows one qualifying border and a white upper client. The subsequent exception capture shows five. Cause and duration unknown. The [bounded continuation](document-viewport.md#bounded-continuation) passed, including aggregate and dialogs. Saved view restoration was ineligible. No recurrence in the new samples. Keep the existing white-client observations separate.
- **VIEWPORT-VAL-02 · BLOCKED** · New F4 investigation trigger on [archived 770f35a](evidence/viewport/val01-review.md#focused-f4-review). GDI objects rose 93 → 143 in five matched vault-switch pairs and held through six seconds idle. Kernel handles settled. [Bounded controls](viewport-gdi.md) on 26100.33828 reached 78 on both builds. A first-use step occurred even on cancellation. The original image lacked a complete paired comparison. The partial class census cannot establish ownership. [Independent verdict BLOCKED](evidence/viewport/gdi-review.md#final-host-and-verdict). Keep the +4 trigger, the separate kernel-handle observations and the hold on closure and dependent integration. [Owner disposition](viewport-gdi.md#disposition) · attribution deferred until an appropriate matching environment is available. No waiver.

- **P0** Data loss, corruption or serious containment/security failure. Stop affected work immediately, notify owner and require correction and retest.
- **P1** Reproducible crash, broken essential workflow, serious unbounded growth or milestone-contract breach. Block the affected milestone or release and prioritize a narrow regression-backed correction.
- **P2** Localized defect, measurable noncritical degradation or maintainability problem. Schedule separately unless required for the current gate.
- **P3** Cosmetic or optional improvement. Backlog by default.

Record owner-approved scope or sequence changes before proceeding, or promptly document an emergency interruption. Never infer closure from a code change or a passing retry alone.
