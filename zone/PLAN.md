# Prospective four-value matrix · 13 December 2026

This branch is validation only. One disposable GitHub-hosted Windows x64 VM per cell. No persistent runner, personal data or policy changes. Original archived 20db44f binary only. Each cell snapshots the pristine user state, then prepares one of the following vectors in HKCU Software/Microsoft/Windows/CurrentVersion/Internet Settings/ZoneMap. Fixed order throughout is ProxyBypass, IntranetName, UNCAsIntranet, AutoDetect.

| User state | Launch and exit without dialogs | Same archive, Settings export then import |
|---|---|---|
| All four missing, key can exist | 1 | 1 |
| Matching historical DWORDs 1,1,1,0 | 1 | 1 |
| Complement DWORDs 0,0,0,1 | 1 | 1 |

A seeded profile is distinct from the original profile. “Absent” tests missing values, without assuming Windows effective defaults. Report original state as found. Check policy sources in HKCU and HKLM for these names and the machine-only switch. Report exact DWORD existence, type and full data immediately before launch, after startup, before and after each relevant dialog, and after exit. Disallow unexpected fixture kinds. Check clean exit and source bytes. Preserve the earlier native dialog payload assertions. Use the same caller and staging path as the original portable control. Controls share the launch fixture but do not edit or open a dialog.

Observe key last-write and a short target-PID registry ETW window, filtered at enable for create/open, set and close only, for the four-name write question after launch. Decode only these targets, matching opens and close-delimited key objects. No file trace, Process Monitor, network diagnostics or broad ETW fallback. No raw ETL upload. Snapshots remain separately valid if write attribution is unavailable. A before/after equality alone cannot establish equal rewrites. A key timestamp alone cannot identify a named value. Preserve trace filter/loss errors.

One additional minimal standalone Shell parsing control per informative seed pattern may be used if the paired data indicate initialization, rewrite or overwrite confined to the dialog path. Maximum three such cells. Do not retry to obtain a desired result. Distinguish the prior capture from all new observations. No policy waiver or compliance adjudication.

## Supplemental plan after run 49149658219

Both missing and both complementary samples changed before the product process start time, including the no-dialog controls. The launcher path confounds the before-launch preimage. Corrected write attribution also needs the trailing separator stripped from the open event's relative path. One witness stop returned 4201. Keep all six cells.

Use exactly three further paired profiles, one per original vector. Use direct process launch without ShellExecute and retain fresh snapshots. Sample before any intervention at export. Set the assigned HKCU vector after Settings opens, then independently check it is still present before the click. Read immediately after export, after subsequent import and after exit without further changes. Confine the optional PID witness to the export interval, discard all other events, never treat trace failure as zero writes. Timing or snapshot failures are incomplete cells. No further attempts.

In each same disposable profile run a separate minimal STA Shell process after product exit. Start the new process before seeding. Apply the same vector, verify a quiet pre-call observation and read immediately after COM FileSaveDialog creation and SHCreateItemFromParsingName on the same local directory. No NXMD code or network paths in this comparator. Restore original values. This pair checks whether the Windows parsing path is sufficient. It is not a full dialog equivalence claim.
