# VIEWPORT-VAL-02 · Open Vault and Windows GDI ownership

**Independent verdict · BLOCKED.** The bounded investigation is complete. The original process gained ten GDI objects per pair on a December 13 runner image. All complete matched controls ran on the December 7 image. On that image v4 and v5 reached 78 after initial picker use and stayed there. The standalone picker showed a separate first-use increase. The original progressive increase remains unattributed. Keep viewport closure and dependent integration on hold. [Owner options](#disposition).

## Evidence and bounds

The owner authorized one bounded attribution study at [r169](https://github.com/nxway/nxmd/commit/fd2ebc314695dcb5d9e11deeab4f9e2f24e84712). The [protocol](https://github.com/nxway/nxmd/blob/d82ba3bbab0cc255534444648085b4c979f86fd2/lab/plan.md) and [independent review](evidence/viewport/gdi-review.md) cover unmodified archived programs. The validation branches are separate from product history. Only generated vaults, empty tabs and isolated portable profiles were used.

| Authenticated source and Actions artifact | ZIP SHA-256 | Executable SHA-256 |
|---|---|---|
| v4 [0239c2301da831cd9a5a9533caf7d5610f9ae757](https://github.com/nxway/nxmd/actions/runs/49539334830/artifacts/16880470113) | `0c0c0855499328e7eca4771da6b369100d41e6849d88a76090633d76908753fe` | `e77dc64c46280a976ff67f0be4792e387664a3ad1ebf9be54aa87e9129b399cd` |
| v5 [770f35aeaa06ed91183f47f980325ebcde69db28](https://github.com/nxway/nxmd/actions/runs/49559950229/artifacts/16893180036) | `16be67778de75be6fc141cc4e4dfd0eed690a02f155378086f3dcdf9fc8ef1bc` | `b1b16d51421e2f6c43d51c23e9b748fa6b59bf0b4adb1eb1c926c5b3fee66fa4` |

Checked archive metadata, CRCs, source stamps, package manifests, x64 identity and executable digests. The driver pins the expected session version from the authenticated role and compares the entire session, including Explorer, null window and empty carets. Every process has its own identity and start record. V denotes v4, C denotes v5.

| Prior v5 evidence | Driver | Completed callbacks at samples | Process GDI |
|---|---|---|---|
| [49562196450 / 16893015514](https://github.com/nxway/nxmd/actions/runs/49562196450/artifacts/16893015514) | `fd5e0fbbc094f59205e31541d33ea8570e568bb2` | 3, 5, 5 | 78, 78, 78 |
| [49740087733 / 16972300992](https://github.com/nxway/nxmd/actions/runs/49740087733/artifacts/16972300992) | `c8cc96863fc231653e0d7dc7357c68815fc78be6` | 3, 5, 7, 9, 11, 13, 13 | 93, 103, 113, 123, 133, 143, 143 |

Both reviewers independently aligned log FILETIME completions with UTC settled events. The [original resource series](evidence/viewport/val01-review.md#focused-f4-review) fits 78 + 5n at all seven points. The last point was six seconds idle. The intercept was extrapolated. Pairwise sampling could not identify a single contributing action.

## How to read the controls

The [Open Vault callback](../src/ui.rs#L875) logs completion before processing the result. A successful confirmation calls [install_vault](../src/ui/navigation.rs#L202) even for the same path. A cancelled dialog avoids both catalog replacement and publication. The [Windows backend](../vendor/gpui-pre-windows/src/platform.rs#L1609) uses a native folder dialog on a picker worker. None of the tested sessions restored a document.

The raw archives include host and DLL versions, per-process `res.id`, `res.csv` and `res.pulse`, plus request, decision, callback, rename notification, readiness and retirement evidence. Align precise UTC FILETIMEs. A rename notification timestamps observation. The precise internal commit can precede it. A callback observed by the driver can already include subsequent application work. Compare named checkpoints with the bracketing pulse samples. Avoid ordering events closer than the sampling interval.

For object classes the x64 diagnostic reads the local view of the shared GDI table. This undocumented layout is specific to the tested hosts. Check HWND ownership, PID, no ambiguous low PID at attachment, known object handles and public types. Use unique IDs only when the scan count and both surrounding GetGuiResources totals agree. Keep gross totals on mismatch. The same handle value across observations can reflect reuse. The table does not supply allocation stacks. Kernel handles, GDI objects and USER objects have separate counters.

## Same-host application and standalone controls

[Driver d82ba3bbab0cc255534444648085b4c979f86fd2](https://github.com/nxway/nxmd/commit/d82ba3bbab0cc255534444648085b4c979f86fd2) · [run 49747020674 / 16975637065](https://github.com/nxway/nxmd/actions/runs/49747020674/artifacts/16975637065) · SHA-256 `c3aa96eef47ceedfb5cd402405046da3709f8d4835a034004c4fd3fa60aef605`.

Windows Server 2025 image 20261207.335.1, 26100.33828, EPYC 9V45, four logical processors, Microsoft Hyper-V Video 10.0.26100.1150, 1024 × 768, 96 DPI. Both versions ran on this desktop. The previous positive series used image 20261213.340.1. Use `host.json` and the loaded-module inventories for component provenance.

### Retained 86,000-file control

Each process began at 52 before its first dialog during refresh. Every one of 26 foreground callback observations measured 78. While open the recorded range was 143–176 and after folder navigation 179–182. Pulses reached 195 and 187 in v4 and v5. These transient counts are separate from the matched observations below. Small B was ready, with one active catalog and all prior jobs retired, at each checkpoint after 3, 5, 7, 9, 11, 13 and 13 confirmations. The last observation follows six more seconds idle.

| Role, PID | GDI at every checkpoint | Kernel handles | Threads / USER | Private commit range, MiB |
|---|---:|---|---|---|
| v4 1996 | 78 | 756, 765, 769, 770, 771, 771, 771 | 24 / 46 | 43.0–43.6 |
| v5 8752 | 78 | 756, 756, 757, 761, 761, 762, 762 | 23 / 40 | 42.1–44.9 |

The v4 +9 first step triggers [F4](backlog.md#runtime-monitoring). The final +15 comprises six Shell Bags keys, five thread handles and four events. The v5 +6 comprises four thread handles and two events. One live thread identity turned over per process. Type index 55 stayed at 252 / 253 with unresolved attribution. No increase in file handles. The short plateaus do not establish longer bounds.

One departure during refresh and six during initial enumeration per process retained the original assertions. Across the two processes the twelve returns to A were deliberately interrupted before readiness. Each product log records 14 catalogs created and retired. Per build the drivers verified 23 full sessions, 27 publication notifications in measured operations, original note bytes, bulk contents and empty recovery records. Maximum input-to-rename was 14.5293 / 2.3435 ms and input-to-hidden observation 95.6819 / 98.9327 ms.

### Small fixtures and attribution controls

All four initial settled counts were 52. Idle, twenty extra scans and a kernel census, three sequences of path and sentinel clipboard round trips without the dialog, three screen/ink captures and six sidebar commands each left them at 52. The clipboard-only control exercises the system clipboard outside a picker edit field. The independent smaller observer omitted the census and screenshots. Sidebar changes produced the expected six publications per process.

Order A was immediate Escape ×2, navigate and Cancel ×2, confirm current vault ×2, alternate A/B ×4. Order B ran confirmations before cancellations. Each action settled for 1.5 s. Additional idle was cumulative 6, 15 and 30 s.

| Build, PID, order | GDI after each operation | GDI all three idles | Handles / threads / USER / private MiB at 30 s |
|---|---|---:|---|
| v4 7144 A | 74, 78, 78, 78, 78, 78, 78, 78, 78, 78 | 78 | 750 / 19 / 38 / 42.8 |
| v5 9832 A | 74, 74, 78, 78, 78, 78, 78, 78, 78, 78 | 78 | 751 / 19 / 38 / 42.9 |
| v5 5492 B | 78, 78, 78, 78, 78, 78, 78, 78, 78, 78 | 78 | 749 / 19 / 38 / 42.8 |
| v4 8264 B | 78, 78, 78, 78, 78, 78, 78, 78, 78, 78 | 78 | 745 / 18 / 37 / 42.8 |

GDI reached 141–179 on opening and 179–182 after navigation. In the 16 cancellations there was no publication or catalog replacement. Each of eight same-root and sixteen cross-root confirmations created one new catalog and one publication. All 28 catalog lifetimes retired, including final shutdown. The 92 exact session comparisons passed. Median times from decision marker were 41.40 ms to logged callback across all actions, and for confirmations 42.00 ms to new catalog initial, 42.07 ms to outgoing retirement, 42.87 ms to catalog ready and 44.00 ms to rename notification. These medians describe separate event streams. They cannot resolve the allocation order inside one sampling interval.

Initial handles / threads / USER were 353–355 / 14 / 18–19, private commit 36.9–37.0 MiB. The first use crosses the monitoring triggers. From the last action to 30 s each lost ten handles, four threads and two USER objects. Short idle did not return the processes to pre-dialog cost. The observer stayed at three GDI under separate PIDs. Median time inside the resource bracket across processes ranged from 0.077 to 0.096 ms, maximum 2.720 ms. Typical polling was 12–16 ms with a maximum gap of 46.016 ms. This measures the bracket and cadence only.

### Native picker without NXMD

Helper PID 6748 used a separate STA and pumping owner with the same class, flags and label. It omitted GPUI's worker pool, cancellation machinery, target navigation and acceptance. Four configure/release operations without showing stayed at 11. Eight Show/Escape operations each settled at 71, which persisted after COM teardown, a ten-second wait and thread join. The helper establishes first-use cost outside NXMD on this image.

All seven known types calibrated. **Zero of 703 external scans reconciled**. Typically the helper saw 8 of 11 then 60 of 71 and NXMD saw 43 of 52 then 61 of 78. In the helper alone, public GetObjectType identified 19 brushes, 16 memory DCs, 15 bitmaps, eight regions and two fonts among the 60 enumerated at join. Eleven objects remained outside that subset. No full class census, class-specific NXMD attribution or creation stack is claimed.

## Final allocation and independent reproduction

[Driver f93f9d5dfd1a3c91f6573e31b6b164287e248b71](https://github.com/nxway/nxmd/commit/f93f9d5dfd1a3c91f6573e31b6b164287e248b71) · [run 49748439942 / 16975409556](https://github.com/nxway/nxmd/actions/runs/49748439942/artifacts/16975409556) · SHA-256 `6bba1f02b5a40a033b020b3d4fe81afd70cf6aa04ffbfbd91d5dcac04a9a8c36`.

The first image differed from the one with the original slope. The predeclared last allocation repeated only the small and standalone controls. The CPU changed to EPYC 9V74 but the image, component inventory, DPI and display were unchanged. All five pre-dialog controls again settled at 52.

| Build, PID, order | GDI after each operation | GDI all three idles | Handles / threads / USER / private MiB at 30 s |
|---|---|---:|---|
| v4 5680 A | 74, 74, 78, 78, 78, 78, 78, 78, 78, 78 | 78 | 762 / 21 / 45 / 43.0 |
| v5 6340 A | 78, 78, 78, 78, 78, 78, 78, 78, 78, 78 | 78 | 749 / 19 / 38 / 41.9 |
| v5 9156 B | 78, 78, 78, 78, 78, 78, 78, 78, 78, 78 | 78 | 750 / 19 / 38 / 42.8 |
| v4 4456 B | 78, 78, 78, 78, 78, 78, 78, 78, 78, 78 | 78 | 751 / 19 / 38 / 40.9 |

The same publication, retirement, source and session checks passed. GDI during opening ranged from 143 to 175 and after navigation from 173 to 182. Retain the 994.88 ms decision-marker to callback outlier on PID 5680's second navigated cancellation. It produced no publication or replacement. The 40-action median was 53.69 ms. The observer remained at three. The longest pulse gap was 65.07 ms. Helper PID 5276 repeated 11 through setup and 71 after each Show, including idle after release. None of the 529 further scans reconciled.

Across both primary acquisitions, 27 of 80 first dialog-disappearance samples exceeded their eventual settled value. All 80 driver observations after callback agreed with the respective 1.5 s sample. From the start of the tenth settled observation to monitor stop, all 7,738 and 7,783 pulses read 78. The primary small-fixture kernel counts from first to sixth confirmation rose by 10–21 handles across the eight processes. Some counts continued increasing during switching, including 761 → 772 on PID 5680. The final idle recovered ten handles from each last-action count. The small controls have no full per-action kernel census. Keep these changes under F4 monitoring. The matched large census cannot assign every small-fixture owner.

The [independent acquisition](evidence/viewport/gdi-review.md#independent-acquisition) on [image 20261213.340.1](https://github.com/nxway/nxmd/actions/runs/49746472179/artifacts/16974677976) recorded 26100.34034 and v5 PID 5576 at 52 → 74 → 77 on two immediate cancellations. Escape in the navigated edit left the dialog open until timeout. Preserve the screenshot and failure. There was no third completion. Using the verified Cancel button after navigation, the [independent control](https://github.com/nxway/nxmd/actions/runs/49746812132/artifacts/16974009355) completed 24 operations in v5/v4/v4/v5 order on 26100.33828. All four ended at 78 through 15 seconds idle. The image change prevents attributing this difference to the driver correction.

The two reviewer hosts reported explorerframe.dll 10.0.26100.34029 and 10.0.26100.33296 respectively. Both reported shell32 33438, comdlg32 32860 and gdi32full 33822. The version differences alone cannot identify the responsible component. The original resource receipt does not independently pin every DLL or update revision.

## Disposition

- First-use GDI growth needs neither vault replacement nor an NXMD document. Showing and cancelling the native helper is sufficient for its own step. Repeated actions on 26100.33828 did not reproduce the original progression on either build.
- The 93 → 143 progression is real within the original measured interval. There is no way to assign +5 to each interaction from pair endpoints alone. Whether it requires confirmation, replacement, a Windows environment difference or some other interaction remains unknown. Evidence establishes neither an indefinite leak nor a general bound.
- No incremental viewport contribution was observed in the comparable runs. The tests with no documents isolate the reported switch workflow. They do not measure active document rendering or clear v5 on the original image. The responsible component and product severity remain undetermined. No production change is justified.
- **Recommended owner decision** · Keep the hold. If a matching 20261213.340.1 environment is available, separately authorize a pinned comparison with both archives, the same cancellation and confirmation split, the standalone control and reliable create/release tracing or reconciled class counts. Require matched post-release idles, catalog retirement and independent verification. Otherwise defer. There is no basis for another random runner allocation. Closure while this evidence is missing would require a separate explicit risk disposition. None was granted here.

Preserve [VIEWPORT-VAL-01](document-viewport.md#bounded-continuation), the original failed frame, the unchanged successful continuation and the dedicated v5 acceptance and completed gates. The F4 gross thresholds of +8 handles, +2 threads, +4 USER and +4 GDI remain in force. No product, picker, gate, exception or other milestone changed.
