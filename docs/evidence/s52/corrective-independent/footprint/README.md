# S5.2 independent footprint review

**Default portable workload PASS. Extended Settings destination assertion FAIL. Extended compliance UNVERIFIED. Hold integration pending an owner decision.** No prohibited application preference store was demonstrated. The evidence supports a narrow finding of native dialog state and identifies additional operations that still require explicit disposition.

This review covers x64 artifact [16652400263](https://github.com/nxway/nxmd/actions/runs/49056082516/artifacts/16652400263) at `20db44feb1e19282c353d400d381d921fbf3989d`, executable SHA-256 `bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5`. It compares the rejected `c9eaac8323d6b119ffbc38bed9f9a90eb582da69` executable, SHA-256 `fdc595f947a92d5f0723a17ef0ce2b24504fca5a38b6612c16e43a9036481fb7`. The reference [evidence record](https://github.com/nxway/nxmd/tree/d169eec386e68a44841255f626c7720983fa7ff8/docs/evidence/s52-correction) includes the occurrence ledgers and prior observer failures.

## Independent checks

I used the two archived PE files, authorized PID-derived events and module records, published ledgers, and the retained corrected PID and qualification receipts. No new capture, decryption or use of all-process traces. The PML/CSV hashes, process lifetimes and frame resolution originate in the retained extraction. I checked them against the available receipts and bounds. I did not independently decode the raw events, authenticate each DLL or observe activity in other processes.

| Workload and PID receipt | Preflight rows | Recorded events | Filtered rows | Portable / vault WriteFile | Unclassified |
|---|---:|---:|---:|---:|---:|
| [Default 9028](https://github.com/nxway/nxmd/actions/runs/49057234707/artifacts/16652057520) | 55,766 | 295,939 | 162 | 21 / 22 | 0 |
| [Rejected extended 6740](https://github.com/nxway/nxmd/actions/runs/49028809274/artifacts/16640216939) | prior qualification | 449,526 | 1,087 originally, 1,099 expanded | 24 / 24 | 483 |
| [Corrected extended 8556](https://github.com/nxway/nxmd/actions/runs/49057714284/artifacts/16652372918) | 262,713 | 440,597 | 1,091 | 24 / 24 | 476 |

Both corrected 4.13 qualifications recorded writer start and exit, two positive writes to each of three control paths and one registry witness before product launch. Both target lifetimes were present. The default had 26 NTFS metadata writes, three registry handle tags and three sets covered by existing policy. Its separate PASS is limited to that process and interval. The old missing-canary run, corrected missing-canary run, failed tool pin, missing writer exit and inconclusive bounded drain retain their original dispositions. Success here rests on recorded witnesses.

The independent endpoint pass checked every expanded row, both sides of all eight default and eleven extended transfers per case, and the positive payload requirements. The note went through the hashed journal's `editor`, `displaced`, then `Trace.md`, including both extended renames. The historical direct-note assertion failure stands. Both extended traces include staged write, flush and rename for two `data/settings.json` publications and the explicitly requested `explicit.json`. Corrected receipts also show seven consecutive `incoming.json` reads covering 1,830 bytes. Both saved/theme pairs agree on 61 roles. The changed colors were canvas `#243728` and selection `#9370EC6A`. Both corrected note receipts end at `controlledx`. Counts include cache and paging activity.

The [storage contract](https://github.com/nxway/nxmd/blob/d169eec386e68a44841255f626c7720983fa7ff8/docs/portable.md) separates installation data, vault files, explicit export and OS-managed traces. `src/portable/preferences.rs:40–110` owns portable settings and explicit theme I/O. `src/ui/settings.rs:339–355` requests native dialogs. `vendor/gpui-pre-windows/src/platform.rs:1609–1699` retains file picker history and limits `FOS_DONTADDTORECENT` to Open Vault. `dialog.rs:229–234` shows the dialog. No source path examined requests an NXMD registry store.

## Complete event accounting

The script independently correlated operation, disposition, PID, event order, reported time, destination digest, detail and thread, checked module-relative offsets, derived the boundary from ordered frames, and parsed x64 call instructions and import slots from both executables. The DLL checks establish matching Windows paths and recorded company strings only. The two captures share all 119 case-folded destinations (121 literal spellings per capture).

| Corrected primary rows | Existing key | Created key | Value set | Value deleted | Pipe | Total |
|---|---:|---:|---:|---:|---:|---:|
| Initial folder parse | 1 | 0 | 8 | 0 | 0 | 9 |
| SetFolder | 6 | 2 | 1 | 0 | 0 | 9 |
| Show, consistent with export | 129 | 21 | 67 | 2 | 1 | 220 |
| Show, consistent with import | 32 | 9 | 47 | 2 | 0 | 90 |
| Shell workers | 140 | 0 | 5 | 0 | 0 | 145 |
| Runtime exit | 2 | 0 | 1 | 0 | 0 | 3 |
| **Corrected** | **310** | **32** | **129** | **4** | **1** | **476** |
| Rejected | 316 | 32 | 130 | 4 | 1 | 483 |

The 328 direct calls share thread 8404. Return `+4b449f` resolves via the PE import for `SHCreateItemFromParsingName`. `+4b462f` and `+48c747` follow COM vtable slots `0x60` and `0x18`, consistent with SetFolder and Show. Both `+4b490d` and `+4b3b9a` return from calls to `+48c6c0`. Their placement before export publication and before import reads supports the two Show labels. Virtual slot identity is inferred with source and surrounding frames. The rejected trace has 329 direct, 151 worker and three exit events.

The corrected PID ETW export contains 20,082 file and 71,835 registry rows. Within each successful registry operation sequence I matched all 342 create/open dispositions, all 144 set name suffixes, types and sizes, and all four delete name suffixes. Fifteen sets already fall under the original policy. Of 342 create/open events, 178 supplied matching nonempty relative names after normalization and 164 supplied none. ETW retained no set bytes or prior value bytes. It corroborates event classes and selected fields, without independently proving every full path or payload. Default ETW has 4,029 file and 2,006 registry events including the three matching sets. For the rejected trace the ETW cross-check remains the earlier receipt.

## Exact proposal for owner decision

Retain the existing automated failure and rules. For **only** the corrected executable, [run 49057714284](https://github.com/nxway/nxmd/actions/runs/49057714284), PID 8556, the matching qualified recording and the sealed rows in this directory, consider the following retrospective adjudication. It cannot certify a later build, another recording, an arbitrary Windows call or a destination prefix.

1. Record **310 opens** of existing keys as no demonstrated creation or value mutation by that operation. Requested access can include write permission. Keep any later mutations separate.
2. Attribute **150 directly linked HKCU mutations** to normal file-dialog state. These comprise 31 new keys, 115 sets and four deletes. BagMRU and Bags account for 104 mutations, ComDlg32 for 26, CIDSave and CIDOpen for 11, NavPane for seven and localized MuiCache entries for two. All deletes target `CIDSizeMRU\0`. Native history and folder data may persist after moving or removing the application. Of 86 unclassified REG_BINARY sets, 28 show only 16-byte prefixes, including 27 here and one on exit. This is ownership evidence with incomplete payload visibility.
3. Decide explicitly whether to accept the remaining **16 observations** and their uncertainty. None is covered merely by a Microsoft DLL name.
   - **One** HKCU Explorer `RunMRU` key creation in Show, with no captured value write there. This is distinct from a Run startup entry.
   - **Eight** HKCU Internet Settings `ZoneMap` DWORD sets under URLMon during initial-folder parsing, twice each for `ProxyBypass=1`, `IntranetName=1`, `UNCAsIntranet=1`, `AutoDetect=0`. Both builds show the same values. These settings may affect zone behavior. The previous and effective values are unknown. Treat this as a separate potential OS configuration effect.
   - **Five** MuiCache strings on workers, matching localized Gallery, Contacts, This PC, Libraries and Network resources. The remaining 140 worker events are opens counted above. Windows.Storage and SHCore frames, other shell frames and timing support shell work. No NXMD frame establishes which request scheduled it.
   - **One** 160-byte `\Device\NamedPipe\srvsvc` write through ExplorerFrame, Windows.Storage, ntshrui, srvcli and RPCRT4 during Show. This is IPC. The request payload, server activity and downstream persistence are unknown.
   - **One** 2,520-byte HKLM `SYSTEM\Software\Microsoft\TIP\AggregateResults\data` set on thread 8560 following imported CRT `exit` at `+cf7b36`. The rejected build shows 2,568 bytes at `+cfd816`. The shutdown chain identifies execution context only. Aggregate producers and full contents remain unknown.
4. Acknowledge **24 supplemental operations** outside the primary 476. There were 23 `SetStorageReservedIdInformation` operations on the three Explorer icon-cache databases via Thumbcache (two direct, 21 worker), plus one `SetPipeInformation` on the same pipe. These are metadata or configuration operations. No icon-cache payload write is established by those events. Include them in the scope of any decision.

That yields 165 successful registry mutation operations, without assuming that each changed the prior value. If the owner accepts the stated residual risks, record an executable- and recording-specific conditional disposition with the automated failure preserved. Otherwise maintain the hold. A focused future decision could authorize isolated before/after checks of ZoneMap and targeted attribution of ambiguous payloads. No new capture or policy change was made. Prior executable-specific exceptions, F4 thresholds and historical failures remain unchanged.

## Replay

Python 3.11+ standard library, no optimized mode. Run from this directory. The first command needs only the supplied files. The second additionally checks the published occurrence ledgers in an evidence checkout at `d169eec386e68a44841255f626c7720983fa7ff8`.

```sh
python3 -B review.py
python3 -B review.py --ledger "$EVIDENCE_CHECKOUT"
```

`rows.csv.gz` contains digests and classifications for both builds in original occurrence order, with supplemental rows `S1` to `S24` following each build. Destination and detail digests hash the exact UTF-8 strings. Stack digests hash newline-joined module-relative frames. `results.json` contains counts and evidence checks. Public replay verifies the pinned files, recounts the observations and exercises **31 rejected counterexamples**, including a valid dialog caller writing an application key, changed ZoneMap data, another pipe, a discarded row, missing positive payloads and an escaping transfer. A separate synthetic example demonstrates indistinguishable 16-byte previews of two different 2,520-byte values. A match never issues PASS or changes policy.

The additional private replay was run using only authorized derived folders (`RESULTS/{base,old,new}`), corrected PID receipt roots and the two archived PEs. It recomputes the public projection and compares it byte for byte. It requires no all-process trace. These private inputs are excluded from the bundle.

```sh
python3 -B review.py --derive "$EVIDENCE_CHECKOUT" "$RESULTS" "$DEFAULT_RECEIPTS" "$FOCUSED_RECEIPTS" "$OLD_EXE" "$NEW_EXE"
```
