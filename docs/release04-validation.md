# v0.4.0-alpha · Archived package continuation

**HOLD · 11 December 2026.** The owner authorized separate validation and a private desktop kit. No integration or publication. The [original release job](https://github.com/nxway/nxmd/actions/runs/48864761607/job/150264919773) remains failed. The desktop footprint is UNVERIFIED. One required reference launch failed in the separate private-memory comparison.

## Identity and method

- Source `e510d16131981ba1e4b456ddcb6e51dac07cf362` from accepted main `8d2c176cdfd0835c8361f6fad31bf1759844c664`. [Original hold](https://github.com/nxway/nxmd/commit/e755ada2e198fca39972121fa3990f85a07dbf7a) and [artifact 16565860012](https://github.com/nxway/nxmd/actions/runs/48864761607/artifacts/16565860012).
- ZIP SHA-256 `221555e9acf7d23bbdc7318b830f6be3653fb891b1197b4fc0c76191bc28d542`. Unsigned x64 nxmd.exe SHA-256 `8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b`.
- [Validation-only workflow](https://github.com/nxway/nxmd/blob/1836236f42354daa22dc315f94d540ce81ff1ce7/.github/workflows/windows.yml) authenticated the original run, archive, source stamp, manifest, executable and disposable launch copies. The standalone job used a fresh extraction. The history job used the [original S4.5 driver](https://github.com/nxway/nxmd/commit/ac0d27fae2396b30c7ce80233e60be9d1c5fc6ae). The two skipped Cargo measurements compiled only test harnesses. No rebuilt application ran. No validation-only workflow belongs on main.

## Functional results

[Continuation 48868887118](https://github.com/nxway/nxmd/actions/runs/48868887118) passed all four jobs. The original locked results remain 316 distinct Linux tests and 326 Windows test executions. Physical owner testing remains deferred.

| Control | Result |
|---|---|
| [Native smoke](https://github.com/nxway/nxmd/actions/runs/48868887118/artifacts/16567142255) | PASS. Editing, image operations, startup, shutdown and process comparison completed. |
| Responsive tables and selection | PASS. Seven table fixtures including span, RTL and overflow. LF/CRLF drag in both directions, spaces, wrapping, cut and Unicode clipboard. |
| Quick Open | PASS at 250, 1,000 and 10,000 files. |
| Local links | PASS. Mouse, keyboard and both redirected fragment controls. |
| [History](https://github.com/nxway/nxmd/actions/runs/48868887118/artifacts/16565742575) | PASS. Toolbar, 16 keyboard round trips, Forward truncation and same-note headings. Draft and source hashes preserved. Gross handles 370 / 371 / 371 and threads 14 / 14 / 14 at rounds 1 / 8 / 16. Short observation only. |
| Native Japanese IME | PASS. Hosted composition, cancellation, single commit, Undo, query fields, close and crash recovery. |
| Save, Undo/Redo and crash recovery | PASS. Exact BOM/CRLF/YAML reopen, failed-save protection, three forced terminations, two draft generations, restore and independent copy. |
| [Standalone dialogs](https://github.com/nxway/nxmd/actions/runs/48868887118/artifacts/16566399129) | PASS. Unrelated working directory, portable restart state, all six callbacks, accepted targets, cancellations and original bytes. |
| [Optimized test harnesses](https://github.com/nxway/nxmd/actions/runs/48868887118/job/150279674305) | PASS. Catalog filtering and Find matcher. |

## Controlled memory gates

[Paired workflow 48868643634](https://github.com/nxway/nxmd/actions/runs/48868643634) **FAIL**. The unchanged [scorer](https://github.com/nxway/nxmd/blob/2216b96b363f0413b21e5a7716a02085c4a0ea5d/scripts/paired/score.py) produced the identical [result](https://github.com/nxway/nxmd/actions/runs/48868643634/artifacts/16566369276) locally from all three hash-verified raw archives. Reference was integrated PERF-01 `33e1bc8fd4ed5d5b91b1ddfbca8f83bbcd198cb5`, artifact 16204512557. The second lane ran the release first. Measurements are sampled private commit in MiB on the original verified fixtures at 1024 × 768. No incomplete launch contributes to a paired verdict.

| Measurement | Release lanes 1 / 2 / 3 | Decision |
|---|---|---|
| 4 MiB plain whole-process peak | 168.23 / 176.08 / 167.88 | PASS each ≤220 and ≤260 |
| 4 MiB formatted whole-process peak | 176.99 / 177.70 / 175.86 | PASS each ≤220 and ≤260 |
| 100 KiB plain increase above neutral | 8.28 / 9.11 / 8.46 | PASS each ≤32 |
| Paired plain savings | 44.29 / 40.74 / 52.27 | PASS median 44.29 ≥20 |
| Paired formatted savings | incomplete / 39.21 / 46.99 | INCOMPLETE. Three pairs required. |
| [Earlier tagged allocation checks](https://github.com/nxway/nxmd/actions/runs/48864948607) | 125.60 plain / 123.95 formatted | PASS each ≤145 and ≤180. Separate instrumented builds. |

**Reference-only observation · acceptance impact unresolved.** In [lane 1](https://github.com/nxway/nxmd/actions/runs/48868643634/artifacts/16567569613), open the original formatted fixture, complete three exact edit/autosave/Undo cycles, copy all, close, wait through the 120-second sample and switch to the disposable alternate vault. The PERF-01 process was responding at the 15-second `switch persisted` timeout. The clipboard held the requested alternate path. Both the screenshot and session showed the runner's Documents directory. Original source SHA-256 was intact. One of three formatted references failed, zero of three release processes failed. This does not identify a cause, establish B08 or demonstrate a release regression. Preserve the failure. A complete matched reference and candidate pair with the original vault assertion is still needed for a three-pair decision. [Lane 2](https://github.com/nxway/nxmd/actions/runs/48868643634/artifacts/16567089017) · [Lane 3](https://github.com/nxway/nxmd/actions/runs/48868643634/artifacts/16567826783)

## Private desktop route

[Kit and instructions](https://github.com/nxway/nxmd/tree/86373a690f233970ce50bce677ed03feff3153cc/scripts/release04-desktop) · kit SHA-256 `a43110784305ddf81994413cb4db784ecb42b86e832e0d3d1db84b9dcc0911b9`. The private handoff includes the unchanged inner ZIP. Use a disposable interactive VM. Microsoft Process Monitor 4.13 must be separately acquired and verified. The current Microsoft ZIP supplied 4.21 in the preparation environment and the archive mirror returned HTTP 503. Supply the pinned tool locally if needed. No alternate version qualifies automatically.

The kit requires a separate qualification, then an uninterrupted capture with before and after file and registry witnesses, process exit, exact source checks, full exports, both rename endpoints, positive data and vault writes and supplemental ETW records. Preserve the private raw directory. Share the reviewed summary first. Offline analysis passed 15 synthetic controls, rejected the original 43,921-event failed preflight and checked the marker reader against a prior capture. PowerShell syntax and C# compilation were checked on Linux. No Windows kit execution or hosted observer retry was performed. No footprint waiver transfers. F4 monitoring, historical failures, PERF-03 deferral, production suspension and backlog remain unchanged.
