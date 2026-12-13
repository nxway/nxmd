# Settings · What changed in the Windows profile?

**13 December 2026 · Revision 151 · Integration hold.** The Settings export path on the tested Windows image can replace four deliberately different user values. Windows Shell parsing alone was sufficient to reproduce that transition. The original extended destination assertion remains **FAIL**, extended compliance **UNVERIFIED**. The default control passed. [IA-01 and IA-02 remain closed](evidence/s52/corrective-independent/functional/README.md).

**Recommendation to the owner.** Keep S5.2 out of main. Do not approve the earlier proposal on an assumption that the ZoneMap calls only refresh equal defaults. An OS component can change a user's stored choices even when NXMD does not use the registry for its own settings. The preferred next decision is whether to authorize a separate, narrow test of avoiding the initial Shell folder parse while retaining native picker, path and cancellation guarantees. This is an investigation proposal only. Other Shell operations might have the same effect. Do not restore registry values from the application or relax the portable policy. If accepting residual risk instead, explicitly acknowledge the possible persistent overwrite on other profiles, unknown effective policy impact and all remaining observations for this exact executable and historical recording. No exception has been issued.

**Subsequent decision.** [Revision 153](s5-settings-picker.md) tested Import and Export independently. Both changed the deliberately different values even on cancellation. None of the three bounded native alternatives qualified. The results below remain the original comparison.

## Subject and controls

The [archived Windows x64 package](https://github.com/nxway/nxmd/actions/runs/49056082516/artifacts/16652400263) is from `20db44feb1e19282c353d400d381d921fbf3989d`. Each product cell verified provenance and used that archive unchanged. SHA-256 digests are `e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e` for the ZIP and `bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5` for nxmd.exe. No production rebuild. The validation branch is separate from the product and session research.

- [Six-cell plan](https://github.com/nxway/nxmd/blob/f934d78b22fc8372a4b7a67101c13ea94a8bdd07/zone/PLAN.md) · [run 49149658219](https://github.com/nxway/nxmd/actions/runs/49149658219) · [first harness](https://github.com/nxway/nxmd/tree/e1dcc7c6aa3c82ce0187d378d49b3f35afdac05f/zone). Three starting vectors, each with a no-dialog launch/exit control and a separate real Settings export followed by import.
- [Three-profile limit and supplemental procedure](https://github.com/nxway/nxmd/blob/605e604e0c2d6c565e04124830f406f668341923/zone/PLAN.md) · [run 49150009197](https://github.com/nxway/nxmd/actions/runs/49150009197) · [direct harness and comparator](https://github.com/nxway/nxmd/tree/7270e18fe6c9f49d2fb1fc03fe754b0ff72664ac/zone). The first launcher disturbed the intended preimages. Each additional VM paired direct launch with a separate STA Shell control after product exit. One trial per cell. No later attempts.
- All nine disposable GitHub-hosted VMs used image `20261207.335.1`, OS `10.0.26100.0`, URLMon `11.00.26100.33296`, PowerShell 7.6.10. Only the four HKCU fixture values were seeded and restored. Every observed initial vector was 1110. Accounts with other policies, actual personal profiles, other Windows builds and other initial paths were not tested.

## Exact observations

Key under test is `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Internet Settings\ZoneMap`. **Every vector** uses the order **ProxyBypass, IntranetName, UNCAsIntranet, AutoDetect**. Each digit denotes an existing **REG_DWORD** with complete data 0 = `0x00000000`, 1 = `0x00000001`. A dash means the named value was absent, with no type or data. The user key existed. Absence does not specify Windows defaults. [Detailed receipts](evidence/s52/zonemap/) include existence, type, unsigned data, full hex, UTC observations and key last-write times.

### First launcher

| Initial condition | No dialog PID | Dialog PID | Before launch, both | Launched, both | Pre-export | After export | After import | After exit, both |
|---|---:|---:|---|---|---|---|---|---|
| Missing | 2724 | 2740 | `----` | 1110 | 1110 | 1110 | 1110 | 1110 |
| Matching | 3380 | 1596 | 1110 | 1110 | 1110 | 1110 | 1110 | 1110 |
| Different | 1088 | 7080 | 0001 | 1110 | 1110 | 1110 | 1110 | 1110 |

All four nonmatching profiles had a changed key time **before** the recorded product process start, including both no-dialog launches via Start-Process. These timings do not identify the earlier writer. The first path comparison did not trim a trailing key separator. Eight named sets in each of two dialog traces therefore lacked positive key joins. PID 7080 returned ControlTrace 4201 with no usable witness. No missing write can be inferred from these trace limitations.

### Direct process creation

| PID | Prelaunch | Started | Before Settings | Immediately before Export | Export complete | Before Import | Import complete | After exit |
|---|---|---|---|---|---|---|---|---|
| 5612 | `----` | `----` | `----` | `----` | 1110 | 1110 | 1110 | 1110 |
| 8320 | 1110 | 1110 | 1110 | 1110 | 1110 | 1110 | 1110 | 1110 |
| 9796 | 0001 | 0001 | 0001 | 0001 | 1110 | 1110 | 1110 | 1110 |

With UseShellExecute disabled, each assigned state survived launch, note save and entry to Settings. The unassisted pre-export snapshot, the prepared snapshot and the verified pre-click snapshot after a quiet interval agreed, including the key timestamp. The export path **initialized missing values** and **overwrote all four different values**. Both effects remained after exit. Import began with 1110 every time. These observations cannot establish what an import alone would do to other preimages. All nine exit codes were zero. The controls retained exact note bytes `controlled`, all six dialog runs retained `controlledx` and passed the original 61-color export and changed import checks.

**Equal values.** PID 8320 retained 1110 and an unchanged key timestamp. Eight successful DWORD set operations occurred on those names within its verified export interval, twice per name. This is evidence of repeated set calls with equal observed endpoints. It does not show a durable change for the matching profile or independently recover each call's payload. Equality of snapshots alone would not have established the calls.

**Targeted write evidence.** The short Microsoft-Windows-Kernel-Registry witness requested the product PID and create/open, set and close events. The direct harness normalized both key separators, joined successful opens to close-delimited key objects and retained named sets on the same thread in the click interval. Each direct PID yielded eight positive rows with status 0, type 4 and length 4. No prior or new data bytes were available from ETW. The provider also delivered other PIDs, rejected locally before retention. Counts are recorded. Raw ephemeral ETLs were not retained under this narrow design. PIDs 8320 and 9796 reported zero loss during export. PID 5612 yielded positive rows but ControlTrace 4201 at stop, so the count is a lower bound and loss is unknown. Neither witness failure invalidates the independent value reads. This is not a footprint recertification.

### Separate native comparator

| STA PID | Before COM | After FileSaveDialog creation | After local folder parse | After release |
|---|---|---|---|---|
| 6532 | `----` | `----` | 1110 | 1110 |
| 3588 | 1110 | 1110 | 1110 | 1110 |
| 4256 | 0001 | 0001 | 1110 | 1110 |

A fresh PowerShell STA process on each direct VM seeded the values after process startup and invoked `SHCreateItemFromParsingName` on the same local installation directory. All three calls returned S_OK. No NXMD code or dialog Show was needed. This isolates a sufficient Windows path consistent with the earlier stack at [GPUI's native Save dialog](../vendor/gpui-pre-windows/src/platform.rs#L1660) requested by [Settings](../src/ui/settings.rs#L339). It does not prove that every historical write had this cause.

**Policy limits.** Before and after each of the nine product and three comparator runs, the four corresponding names were absent under HKCU and HKLM `SOFTWARE\Policies\Microsoft\Windows\CurrentVersion\Internet Settings\ZoneMap`. Security_HKLM_only was absent at both policy and ordinary Internet Settings roots in both hives. The ordinary HKLM ZoneMap vector was `--00`. These targeted checks do not determine effective policy, URL classification, security or network consequences.

## Evidence boundary

The [original extended trace](https://github.com/nxway/nxmd/actions/runs/49057714284) for PID 8556 still has [476 primary and 24 supplemental observations](evidence/s52/corrective-independent/footprint/README.md). Preserve all 310 existing-key opens, 150 direct dialog mutations and 16 remaining observations (one RunMRU creation, eight ZoneMap sets, five asynchronous MuiCache observations, one srvsvc pipe write and one shutdown TIP set). Preserve the supplemental 23 cache metadata operations and one pipe configuration operation. Binary visibility remains incomplete for 28 payloads. Worker ownership, IPC effects, shutdown producers and the historical ZoneMap preimages remain unresolved. No change to attribution rules, F4 conditions, backlog, validation history or exceptions.

[Offline verifier](evidence/s52/zonemap/verify.py) · [Checked results](evidence/s52/zonemap/summary.json) · [Archive identities](evidence/s52/zonemap/archives.json). Run `python3 -B docs/evidence/s52/zonemap/verify.py` from the branch root. Optionally supply the directory of the nine downloaded ZIPs named by archive name to verify SHA-256, CRCs and every extracted member. The script does no Windows work.
