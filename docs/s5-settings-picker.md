# S5.2 · Native Windows picker feasibility

**13 December 2026 · Revision 153 · FAIL for the proposed correction. Keep integration BLOCKED.** Opening either theme picker can overwrite four user settings before a person has chosen a file. Cancellation leaves the overwrite in place. None of the three bounded native alternatives preserved the required contract. The stop condition was reached before production implementation. There is no corrected source, executable, acceptance PASS or new footprint disposition.

**[Independent verdict](evidence/s52/picker/independent/REVIEW.md) · FAIL on all three alternatives.** The reviewer authenticated the original product and reproduced the failure separately, then verified the 18 other job archives and checked the observation repair. This is an adverse feasibility decision. No corrected build was presented for acceptance.

## Decision for the owner

**Recommend keeping the hold and retaining the native contract.** Use the standalone Open and Save controls for a Windows Shell compatibility report and seek supported guidance on preventing ZoneMap initialization during dialog display. Reconsider a production correction only when a specific documented route preserves both the registry preimages and existing picker behavior. No report was sent externally.

Other choices require explicit direction.

1. Defer S5.2 or separately scope a reduced slice that omits theme file transfers. This would change the approved functionality. It would leave other native file operations unqualified for this risk.
2. Consider a recorded-risk disposition for this exact binary and recordings. It would need to acknowledge user settings being changed even on Cancel, the unmeasured policy consequences, and the remaining historical items described below. An attribution to Windows alone is insufficient to say that the user's profile was unchanged. No general allowance or future executable exception follows.

## What was authenticated

[Windows x64 artifact 16652400263](https://github.com/nxway/nxmd/actions/runs/49056082516/artifacts/16652400263) from [20db44feb1e19282c353d400d381d921fbf3989d](https://github.com/nxway/nxmd/commit/20db44feb1e19282c353d400d381d921fbf3989d) was used unchanged. The feature branch began at 43b8941, with only documentation and evidence after that production source. [Revision 152](https://github.com/nxway/nxmd/commit/461eb3e8e3a05545ed3a8a4ca1c2117356f4b381) recorded the scope. Validation scripts live on separate branches.

| Reference | SHA-256 |
|---|---|
| Archived ZIP | `e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e` |
| nxmd.exe | `bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5` |

An independent reviewer verified the GitHub artifact, ZIP digest and CRCs, source stamp, package manifest, x64 PE and executable checksum. The reviewer also [reproduced the overwrite](https://github.com/nxway/nxmd/actions/runs/49159097906) in a separate disposable profile with [an independent driver](https://github.com/nxway/nxmd/tree/f7b730a7cdc43a207638c0cef0a4e28f9d7637c2/zone). PID 7164 had 0001 at the export mouse press, 1110 at the modal before pasting a path and 1110 after exit. All 61 roles and the exact edited note passed that control. [Independent evidence](evidence/s52/picker/independent/verified.txt).

## Original package · 12 independent first actions

[Predeclared bound](https://github.com/nxway/nxmd/blob/bf49af773ef637b13fc12a5e95167d6720960985/zone/BOUNDS.md) · [Initial two cells](https://github.com/nxway/nxmd/actions/runs/49159246981) · [Other ten](https://github.com/nxway/nxmd/actions/runs/49159503328) · [Machine-readable results](evidence/s52/picker/summary.json).

One fresh hosted Windows x64 VM per action, seed and outcome. Build 26100, image 20261207.335.1, URLMon 11.00.26100.33296. Direct process launch and executable checks before interaction. Only the four disposable user values were seeded once, before launch. No registry repair, policy change or reseeding after launch. No second picker in these twelve cells. Reading each value captured presence, type, complete unsigned data and hexadecimal representation, with a surrounding key-time consistency check.

The key is `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Internet Settings\ZoneMap`. Vectors use **ProxyBypass, IntranetName, UNCAsIntranet, AutoDetect**. Each digit denotes an existing REG_DWORD with full data 0x00000000 or 0x00000001. A dash means absent. Each key initially existed with 1110. The assigned vector survived launch and entry to Settings and was checked again immediately before mouse down. Rows show paired independent processes. “First modal” is the first observed foreground dialog HWND. “Before fields” follows dialog initialization and the screenshot, before the driver interrogated the name or address controls.

| First picker | Confirm PID | Cancel PID | Pre-click | First modal | Before fields | After navigating | After either decision | After exit |
|---|---:|---:|---|---|---|---|---|---|
| Export | 6916 | 7976 | `----` | 1110 | 1110 | 1110 | 1110 | 1110 |
| Export | 9460 | 4744 | 1110 | 1110 | 1110 | 1110 | 1110 | 1110 |
| Export | 10208 | 4788 | 0001 | 1110 | 1110 | 1110 | 1110 | 1110 |
| Import | 8468 | 7468 | `----` | `----` | 1110 | 1110 | 1110 | 1110 |
| Import | 1176 | 7368 | 1110 | 1110 | 1110 | 1110 | 1110 | 1110 |
| Import | 3352 | 7140 | 0001 | 0001 | 1110 | 1110 | 1110 | 1110 |

All four missing profiles initialized the values, all four deliberately different profiles overwrote them, and all four matching profiles retained equal observed endpoints. This matrix sampled values and cannot count equal writes. The [earlier export witness](s5-settings-zonemap.md) separately established repeated sets. For nonmatching Import, the change fell between first modal detection and the pre-field sample 797–834 ms later. This is an observation interval, not a latency measurement or a stack attribution. The generic Open route has no explicit initial-folder parse. Removing the Save helper's parse alone cannot satisfy both directions.

**Functional evidence.** Every original run checked the disabled modal owner, navigation address, filename, return to that owner, choice, unchanged input file, expected settings bytes and clean exit with exact `controlledx` note bytes. The three confirmed exports matched all 61 roles. The three confirmed imports preserved settings until Save and verified the changed palette and canvas. The six cancellations left no export or preference change. Registry mutation persisted independently of file selection. These single-invocation controls do not establish long-term resource bounds.

**Failed reference assertion retained.** PID 10208 failed after clean exit on an assumption about the visible name. [The application](../src/ui/settings.rs#L339) supplies `NXMD-theme.json`. All six reference saves showed the correct installation folder and `NXMD-theme` in the native field. The first screenshot and edit-field read agree. The literal full-suffix assertion remains false. Subsequent observations separately compare the actual displayed baseline and keep the literal check. An explicitly entered `explicit.json` succeeded. The exact return if the user accepts the untouched suggestion is unverified. No product change, hidden-extension explanation or retroactive green result is claimed.

## Bounded alternatives · native STA, no NXMD

All three screens used fresh 0001 profiles, a real owner, the Windows SDK and the original choice of system dialog. The probe captured complete DWORDs around each COM operation. The driver checked the initial native fields, navigated to the disposable test vault and confirmed a file. Only a surviving route would warrant additional vectors and cancellation coverage. The disqualifying overwrite was already present before field inspection in each case.

| Route and PID | Last observed 0001 | First observed 1110 | Initial folder and field | Decision |
|---|---|---|---|---|
| Save via SHParseDisplayName, SHCreateItemFromIDList and SetFolder, 8108 | Before SHParseDisplayName | Immediately after parse | Correct folder, NXMD-theme | Reject |
| Save via SetFileName with the full absolute destination, 8668 | Before Show | First visible modal | Documents and an entire path in the filename field | Reject on both criteria |
| Open with FOS_FILEMUSTEXIST plus FOS_FORCEFILESYSTEM and FOS_NOCHANGEDIR, 4312 | First visible modal | Before field reads during Show | Documents, Shell default | Reject |

All three returned the exact requested filesystem path, re-enabled the owner and left 1110 through process exit. The successful workflow status records completed observation, **not acceptance**. The absolute-name route also violates the starting-directory contract. The STA probes do not replace GPUI or verify its full concurrency behavior.

[Initial failures](https://github.com/nxway/nxmd/actions/runs/49159601393) · [single observer repair](https://github.com/nxway/nxmd/commit/7c9516ed78ffcea7027ff760812d72ccbc63b9fb) · [completed screens](https://github.com/nxway/nxmd/actions/runs/49159723352) · [native source](https://github.com/nxway/nxmd/blob/7c9516ed78ffcea7027ff760812d72ccbc63b9fb/zone/probe.cpp). PowerShell treated the optional zero IntPtr as true. The three interrupted probes had correctly disabled owner HWNDs equal to the C++ owner records, but the placeholder comparison failed. The only replay changed that condition to an explicit zero comparison. It retained the positive owner checks, and all six jobs used the same Windows source digest. The initial incomplete trials do not count as successful dialogs.

**Contract boundary.** SetDefaultFolder may defer to previous folder history. Legacy common-dialog calls lack the [active IFileDialog cancellation path](../vendor/gpui-pre-windows/src/dialog.rs#L229). Neither is a transparent substitute. The [shared backend](../vendor/gpui-pre-windows/src/platform.rs#L1609), per-owner admission and cancellation, existing validation, no-clobber checks and recent-item rules remain unchanged. No new test package was built. New Note, New Folder, Save Copy, Move, recovery Save as copy and theme export would all be required for a changed helper. The shared helper did not change. No conclusion about ZoneMap on those other operations follows. Preserve the [independently accepted IA-01 and IA-02 controls](evidence/s52/corrective-independent/functional/README.md).

## Footprint and evidence limits

For **the archived executable only**, the default control remains PASS, the extended destination assertion remains FAIL and extended compliance remains UNVERIFIED. The [original PID 8556 decision record](evidence/s52/corrective-independent/footprint/README.md) retains 476 primary observations (310 existing opens, 150 direct dialog operations and 16 residual items) and 24 supplemental metadata operations. Preserve the RunMRU creation, eight ZoneMap sets, five asynchronous MuiCache observations, srvsvc IPC, shutdown TIP set, 28 incomplete binary payloads, worker and downstream uncertainty, and prior witness failures. These trials cannot recover the old preimages. They supply no new broad footprint trace.

No targeted policy values or machine-only overrides were present in the completed profiles. These samples do not establish effective policy, network or security consequences, exact writers on every path, or general behavior across Windows versions, domains and Shell configurations. There is no basis to restore foreign user state from the application. No allowlist or risk decision has changed.

[Evidence manifest](evidence/s52/picker/manifest.json) · [Independent replay](evidence/s52/picker/independent/) · [All original ZIPs](evidence/s52/picker/archives/). Run `python3 -B docs/evidence/s52/picker/verify.py` from this branch to validate the retained results offline. A successful replay confirms that the adverse evidence matches, without changing its verdict.
