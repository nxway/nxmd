# S5.2 Settings and Custom · corrective submission

**Current status.** [IA-01 and IA-02 closed in revision 150](evidence/s52/corrective-independent/functional/README.md). The [separate integration hold](s5-settings-zonemap.md) remains. The results below describe the earlier build or stage.

**13 December 2026 · Revision 149 · Stage 1 submission record**

Both findings were open at submission. This submission preserves the [independent rejection](s5-settings-independent.md) and [original Stage 1 evidence](s5-settings-validation.md). Work was confined to the two corrections and footprint verification. No change to preference publication, session, recovery or document storage.

| Subject | Identity |
|---|---|
| Unchanged main | `fb2ab6663900d28e6987aeab59255ffeb7099e46` |
| Rejected package source | `c9eaac8323d6b119ffbc38bed9f9a90eb582da69` |
| Rejection and subsequent authorization | `72aa1fc1fdd404aa62fc7fbd94f9b289f9286254` → `c24ec173e6fa5027a5d701def8ee7a5d64146af8` |
| [Product and regression diff](https://github.com/nxway/nxmd/commit/a53ee4fd2d986428f0b269608be2aad2812f911d) | `a53ee4fd2d986428f0b269608be2aad2812f911d` |
| [Corrective source including separate observer changes](https://github.com/nxway/nxmd/commit/20db44feb1e19282c353d400d381d921fbf3989d) | `20db44feb1e19282c353d400d381d921fbf3989d` |
| [Windows x64 ZIP 16652400263](https://github.com/nxway/nxmd/actions/runs/49056082516/artifacts/16652400263) | `e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e` |
| nxmd.exe | `bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5` |

Verified ZIP CRCs, 18 entries, archive digest, x64 PE, commit.txt, package.json and SHA256.txt. The 7,257,868-byte ZIP contains the 18,665,984-byte unsigned executable, version 0.4.0-alpha. Supplemental workflows use this artifact with the original commit stamp and executable digest. The validation branches supply scripts only.

## IA-01 · P1 · wire format

Serde can populate a struct by position and read a unit enum from an object. This made a malformed original appear safe to replace. [The object visitor](../src/theme.rs) now requires a map and forwards its live entries to the existing derived reader. Duplicate keys reach that reader. [The two entry points](../src/ui/settings.rs) require named v1 containers and the palette requires a map even when read separately. String decoding precedes enum conversion. The reader still enforces the original keys, version, 64 KiB limit, required fields and RGB or RGBA forms. The draft is assigned only after full validation.

The seven red cases were settings and theme arrays, each nested palette array, both settings choices as objects and the imported base as an object. On the rejected code, all four settings inputs permitted replacement and all three imports changed the draft. On the candidate, all four files remained protected and all three imports preserved the draft. The other 85 settings and 85 import negatives still passed. New tests include duplicate keys at both levels, full round trips, fallback with and without a launch override, and explicit blocked Save.

[Native controls](https://github.com/nxway/nxmd/actions/runs/49056981898/artifacts/16651744124) used byte-identical copies of the independent failing inputs. The malformed settings file started in Graphite. Selecting Dark and pressing Ctrl+S left the [warning and disabled Save visible](evidence/s52-correction/protected.png). SHA-256 stayed `2c9acb08c21f33c9cfbbe03f4287802b0aa6fb832d20da3e9a982ac462b1e35a`. Escape returned to Graphite. The [failed import](evidence/s52-correction/import.png) kept Custom selected, the Graphite reset base and #171717 preview. A separate export matched the Graphite template on all 61 values, version and base.

## IA-02 · P2 · workspace retirement

The preview installed an application-global palette. Destroying the workspace discarded the panel without restoring that palette. The [close callback](../src/ui.rs) now ends the preview after all dirty-note vetoes have cleared. It uses the same teardown as Cancel and successful Save, reading the effective preferences with any active launch override. There is no implicit preference write. A veto or failed Save retains the draft.

**Simulated.** The original [independent probes](evidence/s52-ia/settings-acceptance.patch) gained one assertion after reporting the surviving disk color. All other checks are unchanged. The identical strengthened patch produced [15 passing, three failing](evidence/s52-correction/rejected.log) on c9eaac8 and [21 passing](evidence/s52-correction/green.log) on 20db44f, including three new regressions. The disk window went from #FAFAFA on rejection to #171717 on correction. With saved Dark and a temporary Bright override, both surviving windows returned to Bright from Graphite. A separate conflict veto retained the preview and draft through rejected close.

**Native.** The [rejected archived executable](https://github.com/nxway/nxmd/actions/runs/49056265661/artifacts/16651438466) reproduced the fault in both real windows. The [same close script](https://github.com/nxway/nxmd/blob/d47978ea4fe235510ec1ec66920c0b37f1eaa7be/scripts/preview-close.ps1) observed separate HWNDs in each process. It opened Disk version on a real conflict, tested a veto, cancelled preview, retained the draft and reloaded external data. It then opened Recovered draft, previewed Bright again and closed the workspace with both auxiliary windows present.

| Startup | Disk after veto | Disk after Escape | Both in preview | Disk after accepted close | Draft after accepted close |
|---|---|---|---|---|---|
| Rejected Graphite | FAFAFA | 171717 | FAFAFA | FAFAFA | FAFAFA |
| Corrected Graphite | FAFAFA | 171717 | FAFAFA | 171717 | 171717 |
| Corrected temporary Dark | FAFAFA | 202020 | FAFAFA | 202020 | 202020 |

All three processes exited cleanly. The exact external note, checkpoint containing `originalx` and absence of settings were checked in each run. The checkpoint digest is compared within a run because metadata varies. A separate review of 24 saved frames confirmed uniform 40 × 20 canvas regions at the expected colors. [Native observations](evidence/s52-correction/native.json).

## Validation

- Linux locked offline runs passed 22 library, 11 image and 10 storage tests with no default features, 14 app, 140 editor library, 66 projection and 82 navigation-enabled app tests. Configurations overlap. Ignored probes are excluded. The six [historical Find failures](https://github.com/nxway/nxmd/actions/runs/48995096240) retain their original assertions and passed. No change to Find.
- [Corrected native job](https://github.com/nxway/nxmd/actions/runs/49056981898/job/150899339017) passed seven controls at 96 DPI. RGB editing persisted #122238 through a fresh process. Denied publication preserved Dark. Japanese IME committed か, rejected the invalid numeric field, restored 23 with Undo and cancelled preedit. The five field and publication controls preserved note SHA-256 `06010e815ab835936a6c2de4bcadb4bce927caf0b2ea7054d431e402f5fdf8b2`.
- [Standalone dialogs](https://github.com/nxway/nxmd/actions/runs/49056986072) passed extraction, unrelated working directory and original smoke checks. [Receipt](https://github.com/nxway/nxmd/actions/runs/49056986072/artifacts/16651827520) matches both source and executable.
- [Windows release 49056082516](https://github.com/nxway/nxmd/actions/runs/49056082516) **FAILED**. Build, locked editor and navigation jobs, app, projection, portability, all four Find jobs and all three Vault Search jobs passed. The [failed receipt](https://github.com/nxway/nxmd/actions/runs/49056082516/artifacts/16652475011) records refusal before editing under split NTFS permissions. After restoring permissions, the first copy on restart returned the preloaded sentinel after 150 ms. One retained draft was counted. This does not identify the text in the restarted editor or establish a change to the original file. The original observation and earlier similar Foundation incidents remain unexplained.
- The [same-package continuation](https://github.com/nxway/nxmd/actions/runs/49057234707/job/150900163678) ran the original ACL script once with the same deadlines. No changes were made to that script or its assertions. The [continuation receipts](https://github.com/nxway/nxmd/actions/runs/49057234707/artifacts/16652341685) show [restart at before](evidence/s52-correction/acl-replay.json), autosave of beforey, two clean restarts and recovery of beforeyz with external bytes and the original pending checkpoint preserved. Keep the [initial sentinel failure](evidence/s52-correction/acl-failure.json). Responsive tables, Quick Open, local links, both junction fragments, multiline selection, process comparison and native Japanese IME passed. The two ignored release-build matcher timing probes skipped in the failed workflow were not repeated as a performance campaign.

## Footprint · separate evidence and decision

### Rejected executable, PID 6740

[Original job](https://github.com/nxway/nxmd/actions/runs/49028809274) · [encrypted trace](https://github.com/nxway/nxmd/actions/runs/49028809274/artifacts/16639514367) · [PID records](https://github.com/nxway/nxmd/actions/runs/49028809274/artifacts/16640216939) · [all 483 occurrences with destination digests](evidence/s52-correction/old-occurrences.csv) · [counts](evidence/s52-correction/rejected-trace.json) · [executable call sites](evidence/s52-correction/rejected-sites.json)

The original 4.13 PML and CSV digests matched their receipt. All 449,526 records were counted. Process start and exit were present. Matched all 1,087 originally filtered events in order. All 483 unclassified events on 119 case-folded paths had matching PID record, sequence, timestamp to 100 ns precision, event class, operation and successful result. Each user-mode address resolved to the archived executable or a Windows-loaded image with Microsoft company metadata. These are capture metadata, not independent signatures of every library. ETW independently counted 316 existing-key opens, 32 creations, 145 sets (including 15 already classified by the original rules) and four deletes.

| Recorded stack, grouped by the first NXMD return address or worker | Existing key opens | New keys | Sets | Deletes | Pipe |
|---|---:|---:|---:|---:|---:|
| Windows.Storage / URLMon via SHCreateItemFromParsingName, +4b449f | 1 | 0 | 8 | 0 | 0 |
| ComDlg32 through vtable +60h, +4b462f | 6 | 2 | 1 | 0 | 0 |
| ComDlg32 through vtable +18h, +48c747 | 161 | 30 | 115 | 4 | 1 |
| ComDlg32 worker | 8 | 0 | 0 | 0 | 0 |
| ExplorerFrame / Windows.Storage worker | 96 | 0 | 1 | 0 | 0 |
| Windows.Storage worker | 42 | 0 | 4 | 0 | 0 |
| CRT exit → Kernel32 → ntdll → KernelBase, +cfd816 | 2 | 0 | 1 | 0 | 0 |
| **Total** | **316** | **32** | **130** | **4** | **1** |

The 329 directly linked events share thread 1400. The archive's PE imports and two COM slots correspond to [constructing the initial folder and setting it](../vendor/gpui-pre-windows/src/platform.rs) and [showing the native dialog](../vendor/gpui-pre-windows/src/dialog.rs). Shell MRUs, folder bags, dialog state and URL zone operations cross this boundary. The 160-byte write to `\Device\NamedPipe\srvsvc` descends through ExplorerFrame, Windows.Storage, ntshrui, srvcli and RPCRT4. It represents IPC. The capture does not establish server-side consequences. The 151 worker stacks identify shell components including five MuiCache sets. There is no NXMD frame on these workers, so assigning each to a particular dialog request would exceed this evidence.

For the last three events, the call preceding +cfd816 jumps through the executable's imported `exit` slot. The two opens and one TIP AggregateResults value set occur on thread 4716 in Windows shutdown processing. This ties them to runtime teardown. It does not identify the producer of every aggregate. Another 23 SetStorageReservedIdInformation operations concern shell icon caches and one SetPipeInformation concerns the pipe. These additional metadata operations are reported separately from the original 483. No application preference registry store or proven prohibited application payload was found. OS-side persistent effects still exist. No destination has been exempted on this basis.

### Validation-only correction

The [independent assertion](s5-settings-independent.md) expected direct same-directory publication. [The actual save](../src/windows_save.rs) stages the flushed vault temporary file into `.nxmd-save-<SHA256 of trace.md>/editor`, moves Trace.md to the sibling displaced file and publishes editor as Trace.md. Both final steps use SetRenameInformationEx. The old qualified filter missed these and ten extended dispositions. The corrected [filter](../scripts/windows-portable-procmon.ps1) includes extended rename, link, hard-link and disposition operations. The [destination check](../scripts/footprint/destinations.py) counts both endpoints of successful transfers and fails closed on missing or ambiguous targets. It still requires positive portable and vault payloads.

[The supplemental check](../scripts/footprint/settings_trace.py) follows this precise journal and checks two settings publications, explicit export and import reads. On the original capture the corrected chain passed with seven input reads. The expanded filter included 1,099 rows, 24 portable and 24 vault writes. Every original unclassified occurrence remained in the same order. The original failed checks stand. [Positive and negative controls](../scripts/footprint/test_settings_trace.py) passed, including missing stages, wrong PID, direct writes, out-of-bounds paths, invalid endpoints in either direction and disallowed registry and pipe events. [Results](evidence/s52-correction/classifier.log).

### Corrective executable

1. [First focused attempt](https://github.com/nxway/nxmd/actions/runs/49056981898/artifacts/16652460703) · [encrypted capture](https://github.com/nxway/nxmd/actions/runs/49056981898/artifacts/16652311454). Qualification failed before application launch. Among 59,826 records, none of the four witnesses appeared. Recorder output ended 1.741 s before the writer exited. The cause of the missing tail is unresolved.
2. [Skipped default step, isolated](https://github.com/nxway/nxmd/actions/runs/49057234707/artifacts/16652057520) · [encrypted capture](https://github.com/nxway/nxmd/actions/runs/49057234707/artifacts/16651733548) · [offline cross-check](evidence/s52-correction/default-trace.json). **Default workload PASS.** Qualification required the writer start and exit in addition to the original assertions. For writer PID 608, all three file witnesses counted twice and one registry witness was present. PML and CSV had 55,766 qualification events. For NXMD PID 9028, both endpoints of the process lifetime were present among 295,939 records. The 162 write-related rows yielded 21 data and 22 vault payloads, 26 NTFS metadata writes, zero unclassified destinations and the expected journal transfers. The expected final bytes were exactly `controlledx`. ETW retained 4,029 file and 2,006 registry events. The next, separate Settings step failed during download of the archived tool. The current Microsoft ZIP did not match the pin. This step never armed a capture.
3. [Preflight and pinned observer](https://github.com/nxway/nxmd/actions/runs/49057485993/artifacts/16651843555) · [encrypted capture](https://github.com/nxway/nxmd/actions/runs/49057485993/artifacts/16652800102). The exact Microsoft-signed 4.13 observer was acquired and rechecked before qualification. The original four canaries passed, but the additional lifetime check found no writer exit. The last event for writer 9912 was 138 ms before exit. The application was not launched. No credit for the Settings workload.
4. [Bounded recorder drain through validation-only code](https://github.com/nxway/nxmd/commit/7efe7e9df515da7e46c37c4949d1574f8a100938) · [PID and witness files](https://github.com/nxway/nxmd/actions/runs/49057714284/artifacts/16652372918) · [encrypted capture](https://github.com/nxway/nxmd/actions/runs/49057714284/artifacts/16652691329). Both earlier incomplete recordings ended before the writer exited. The final control sampled recorder I/O for up to eight seconds after each exit before termination. Neither counter advanced during observation. The interval expired in both cases. This does not establish a cause or a general observer remedy. Qualification is based on actual recorded events. Writer 6268 had one start, one exit, two positive writes to each of the three expected paths and the required registry write. Raw and exported counts matched at 262,713. The preflight finished before NXMD launched.
5. [Corrected Settings trace](evidence/s52-correction/settings-trace.json) · [all 476 occurrences](evidence/s52-correction/new-occurrences.csv) · [caller sites](evidence/s52-correction/settings-sites.json) · [publication chain](evidence/s52-correction/publications.json). **Qualified capture, destination assertion FAIL, overall footprint UNVERIFIED.** PID 8556 started and exited within 440,597 events. Of 1,091 filtered events there were 24 portable and 24 vault writes, both extended journal renames, the expected two settings publications, one explicit export and seven import reads. Both JSON pairs matched on all 61 colors. The second settings file changed canvas to #243728 and selection to #9370EC6A. Final note bytes were exactly `controlledx`.

All 476 events matched PML stacks and CSV outputs. The two captures share exactly the same 119 case-folded paths. This time 310 opens of existing keys, 32 creations, 129 sets, four deletes and one 160-byte pipe operation remained outside the existing classes. All new keys were in HKCU. ETW independently confirms 144 successful sets including the 15 already covered. The distribution was 328 directly linked shell/dialog events, 145 shell worker events and three teardown events through the imported exit routine at return address +cf7b36. The pipe and the additional 23 icon-cache metadata operations and one pipe configuration operation remain visible. Worker attribution, downstream IPC effects and the contents of the Windows teardown aggregate remain limited as above. The default control omits the Settings dialogs. It cannot certify this extended workload.

**Decision needed after independent review.** Retest both open corrections. Evaluate whether the documented shell and runtime side effects satisfy the portable ownership contract or require a separately approved, narrowly tested classification rule or additional evidence. The automatic classifier has no such allowance. This submission neither changes that policy nor makes an executable-specific exception. No further observer attempts or integration.

### Reproduce the checks

Use disposable detached checkouts of the rejected and corrected SHAs. Create the patch once in a checkout containing this report, then run the remaining commands separately in each clean detached checkout. Give the checkouts separate build directories. No patch is needed for the ordinary locked suites.

```sh
python3 docs/evidence/s52-correction/strengthen.py > /tmp/s52-strengthened.patch
git apply /tmp/s52-strengthened.patch
cargo test --locked --offline --features navigation-tests --bin nxmd settings::tests:: -- --nocapture --test-threads=1
```

For offline attribution use Python 3.11+ and GNU objdump. Use only a private scratch directory for authorized decryption. Keep the key and all-process trace outside Git. RAW contains the fixture PML and CSV. RECEIPTS is the extracted PID artifact root, including snapshots and smoke-results. OUT is a private directory for derived events. The analysis is specific to x64 Process Monitor 4.13 PML version 9. It checks hashes, process and event identities and caller addresses against the recorded module ranges. The CSV supplies operation details and paths. It is not a second independent path decoder. The occurrence ledgers use zero-based CSV indexes excluding the header and SHA-256 of exact UTF-8 destination strings.

```sh
python3 scripts/footprint/test_settings_trace.py -v
python3 docs/evidence/s52-correction/attribute.py "$RAW" "$RECEIPTS" "$OUT"
python3 docs/evidence/s52-correction/callsites.py "$EXE" "$RECEIPTS" "$OUT"
python3 scripts/footprint/settings_trace.py "$RAW" "$OUT" "$DATA" "$VAULT" "$PID"
```

Use the supplemental chain only for a Settings trace. The [default policy](../scripts/footprint/destinations.py) remains mandatory. Original raw records remain in their encrypted Actions artifacts under the repository retention policy. Validation-only branches and the archived evidence remain separate from production.

### Continuing limits

Reuse the [unaffected independent results](s5-settings-independent.md) for all roles, source, navigation, focus, history, picker retirement, reset and recovery. No new physical desktop or long-term resource claim. Keep the original +8 handle, +2 thread, +4 USER and +4 GDI investigation conditions. Settings showed 357 → 367 gross handles. First dialog use showed 365 → 695, a short plateau at 719 and 711 after idle. Individual owners and long-term bounds are unresolved. Retain the external-writer race limitation, F4 conditions, B01, B02, B08, EOF, paint, recovery and image observations, other backlog and PERF-03 deferral. No publication or S5.3 work.
