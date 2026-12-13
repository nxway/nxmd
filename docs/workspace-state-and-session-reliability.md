# NXMD · Workspace reliability
Independent S5.2 corrective acceptance and isolated session research · 13 December 2026

## Owner decision

**Hold S5.2 integration.** Both corrective findings close on the reviewed executable. The default footprint passes. The extended Settings recording still fails its destination assertion. A separate owner decision is needed before integration. No owner risk has been accepted here.

| Decision | Verdict | Basis |
|---|---|---|
| IA-01 · strict JSON | PASS · closed | Seven original failures rejected, 170 negatives retained |
| IA-02 · preview ownership | PASS · closed | Both native auxiliary windows and close veto verified |
| Independent engineering | PASS | Corrective scope on 20db44f |
| Native functional | PASS | Eight fresh Windows controls plus retained evidence |
| Default footprint | PASS | 162 classified rows, positive writes and endpoints |
| Extended Settings | UNVERIFIED | Existing assertion FAIL, 476 occurrences assessed |

**Recommended decision.** Keep the hold. On the tested Windows image, exporting a theme can overwrite four deliberately different user ZoneMap settings. Windows Shell parsing alone reproduced the change. These controls do not establish the old recording's preimages or the effective security impact. A new owner decision is needed even if Windows owns the calls.

**Session research.** The accepted executable reproduced B08. A confirmed switch displayed the new note while the previous vault remained on disk and reopened after restart. A second reader could interfere even with delete sharing. The initial prototype handled 500 queued replacements under denial but stranded offers during two retry transitions. An independent replay confirms the isolated correction.

**Recommended next work.** Consider [session reliability only](b08-session-reliability-spec.md). Keep the existing six fields. Require bounded retries, destination checks, a visible warning and explicit close choices. Defer format, migration and restoration work. No production change, new milestone, risk exception, integration or release is included.

[Acceptance record](https://github.com/nxway/nxmd/commit/63f484a1cc041a0f67f52eac4ec7fee8ac6682ef) · [Research materials](../lab/workspace/README.md) · [Portable contract](portable.md)

## Independent corrective evidence

**Reviewed source** `20db44feb1e19282c353d400d381d921fbf3989d` on feature/s5-settings-and-custom. Review began at evidence record `d169eec386e68a44841255f626c7720983fa7ff8`. The corrective production change is a53ee4f. The next commit changes validation. Only documentation separates candidate and submission. Both accepted main and rejected c9eaac8 are ancestors.

[Windows artifact 16652400263](https://github.com/nxway/nxmd/actions/runs/49056082516/artifacts/16652400263) · 18 entries, CRC, PE x64, manifest, source stamp and checksum verified. Unsigned 0.4.0-alpha.

- ZIP SHA-256 `e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e`
- EXE SHA-256 `bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5`

**Strict JSON.** The retained rejection patch produced 15 passes and three failures on c9eaac8. The corrected build passed all 21 focused tests. Four bad settings and three bad imports now fail safely. The original 85 + 85 negatives still reject. A further 142 settings and 134 import mutations overlap these classes and cover 129 equivalent escaped duplicate keys, missing fields, wrong RGB/RGBA widths and non-string choices. All 12 choice/base combinations round-tripped. Malformed files survived explicit Save, failed imports retained the complete draft and stale external bytes survived. Clean navigation-enabled suite 82 passed, two ignored. Counts overlap.

**Preview lifetime.** [Windows replay](https://github.com/nxway/nxmd/actions/runs/49144902566/job/151178171903) used the archive directly. Both real Disk and Recovered draft windows returned to the effective palette after accepted closure across default Graphite, temporary Dark, saved Dark and Graphite overriding saved Dark. A veto kept Bright. Cancel restored the effective choice. The external source stayed “external” and the retained checkpoint stayed “originalx”. Failed Save showed error 5. RGB 256 was refused, then #122238 survived Save and restart. No implicit Save. Checked 63 frame records and 32 auxiliary samples of 80 × 40 pixels at 96 DPI. Retained all 61 role checks, 156 built-in values, native IME and the six historical Find assertions.

**Separate failure.** [ACL restart](https://github.com/nxway/nxmd/actions/runs/49056082516/artifacts/16652475011) saw a seeded clipboard sentinel at 150 ms after permission restoration, with one retained draft. [Unchanged replay](https://github.com/nxway/nxmd/actions/runs/49057234707/job/150900163678) succeeded. The cause and editor contents at the first observation remain unknown. No loss or fix is inferred. [Detailed controls](https://github.com/nxway/nxmd/tree/63f484a1cc041a0f67f52eac4ec7fee8ac6682ef/docs/evidence/s52/corrective-independent/functional)

## Footprint evidence and accounting

The independent review replayed authorized PID-derived records and checked both archived executable import tables, call sites and COM offsets. No new capture or all-process trace was needed. Original extraction and stack resolution remain dependencies. Module paths and recorded publishers cannot authenticate every DLL or establish intent.

| Recording | Events | Examined rows | Portable / vault writes | Residual |
|---|---|---|---|---|
| Default PID 9028 | 295,939 | 162 | 21 / 22 | 0 |
| Original PID 6740 | 449,526 | 1,099 expanded | 24 / 24 | 483 |
| Corrected PID 8556 | 440,597 | 1,091 | 24 / 24 | 476 |

**Positive chains.** All eight default and eleven extended transfers were checked on both endpoints. Journal editor and displaced files lead to Trace.md. Both extended traces include staged write, flush and rename for two settings saves and explicit.json. Corrected incoming.json reads cover 1,830 bytes. Both settings/theme pairs match on all 61 roles. Corrected notes end at “controlledx”. Earlier direct-note, canary, pin, exit and drain failures remain separate.

| Corrected context | Opened | Created | Set | Deleted | IPC | Total |
|---|---|---|---|---|---|---|
| Initial folder parse | 1 | 0 | 8 | 0 | 0 | 9 |
| SetFolder | 6 | 2 | 1 | 0 | 0 | 9 |
| Show · export path | 129 | 21 | 67 | 2 | 1 | 220 |
| Show · import path | 32 | 9 | 47 | 2 | 0 | 90 |
| Shell workers | 140 | 0 | 5 | 0 | 0 | 145 |
| CRT exit | 2 | 0 | 1 | 0 | 0 | 3 |
| Total | 310 | 32 | 129 | 4 | 1 | 476 |

The 165 successful registry mutations count operations. Prior values may have been identical. PID ETW corroborated 342 create/open dispositions, 144 set suffix/type/size sequences including 15 preclassified sets, and four delete suffixes. Of 342 relative names, 164 were blank. No preimages or set payloads came from ETW. Both builds share 119 case-folded destinations. Repetition alone does not authorize them.

[Default](https://github.com/nxway/nxmd/actions/runs/49057234707/artifacts/16652057520) · [Original](https://github.com/nxway/nxmd/actions/runs/49028809274/artifacts/16640216939) · [Corrected](https://github.com/nxway/nxmd/actions/runs/49057714284/artifacts/16652372918)

## Exact scope of the outstanding decision

**No rule change.** Retain the failed assertion. The only proposed discretionary disposition is for the sealed ledger, PID 8556 in run 49057714284 and the exact 20db44f executable. It would confer no permission on another PID, recording, build, path prefix or Windows component.

**310 opens.** An existing-key disposition establishes no creation or value mutation by that operation. Requested write access alone is insufficient. Evaluate later writes independently.

**150 directly linked HKCU operations.** The file-dialog stack and destinations support classifying 31 creations, 115 sets and four deletes as native folder and dialog data. Bags/BagMRU account for 104, ComDlg32 26, CIDSave/CIDOpen 11, NavPane seven and localized MuiCache two. Deletes were CIDSizeMRU value 0. Windows may retain paths and history after NXMD is removed. Of 86 residual binary sets, 28 show only a 16-byte prefix, including 27 here.

**16 residual observations requiring explicit judgment.**

- One Explorer RunMRU key creation during Show. No captured value write there and no evidence of a startup entry.
- Eight HKCU Internet Settings ZoneMap sets during URLMon parsing. ProxyBypass=1, IntranetName=1, UNCAsIntranet=1 and AutoDetect=0, twice each. No previous values or effective policy. The evidence cannot exclude a change with security implications.
- Five asynchronous MuiCache strings match localized shell resources. The worker stacks support attribution, but do not establish which request queued them.
- One 160-byte srvsvc named-pipe write during Show. IPC was observed. Request contents, remote activity and any downstream persistence are unknown.
- One 2,520-byte HKLM TIP AggregateResults data set following CRT exit. Shutdown context is established. Producer and complete payload remain unknown.

**24 additional records.** Include 23 icon-cache storage-reservation metadata operations and one pipe configuration operation in the decision. There is no proof of an icon payload write from those events.

[Evidence and proposed disposition](https://github.com/nxway/nxmd/tree/63f484a1cc041a0f67f52eac4ec7fee8ac6682ef/docs/evidence/s52/corrective-independent/footprint) include 31 rejected counterexamples. An app registry key on a dialog stack, a changed ZoneMap set, another pipe, dropped row or escaping rename must still fail. Two different binary bodies can share a preview. Require stronger evidence if these residuals are unacceptable. No unapproved storage owner has been established.

## ZoneMap · controlled before and after

**Supplement R2.** [Detailed methods and receipts](https://github.com/nxway/nxmd/blob/43b8941fa54c48121e64502044c97517e60d413e/docs/s5-settings-zonemap.md). Nine disposable Windows x64 VMs, build 26100, image 20261207.335.1. Same verified archive 16652400263, no rebuild. Values below are HKCU ZoneMap in order ProxyBypass, IntranetName, UNCAsIntranet, AutoDetect. Each digit is one complete REG_DWORD with value zero or one. Dashes mean absent. The key existed. The pristine state was 1110 in every cell.

**Launcher control.** In [six initial profiles](https://github.com/nxway/nxmd/actions/runs/49149658219), both nonmatching vectors changed to 1110 before the process start time, including the no-dialog controls. Key time cannot identify the writer. These cells do not isolate the effect of Settings. The initial join missed a trailing key separator. One stop failed with ControlTrace 4201.

**Direct launch.** [Three supplemental profiles](https://github.com/nxway/nxmd/actions/runs/49150009197) retained the assigned vector from before launch through a verified pre-click observation. Each received the same real export then import. No further seeds between operations.

| Starting state | Pre-export | After export | After import | After exit |
|---|---|---|---|---|
| Missing | ---- | 1110 | 1110 | 1110 |
| Matching | 1110 | 1110 | 1110 | 1110 |
| Deliberately different | 0001 | 1110 | 1110 | 1110 |

**Observed risk.** The path initialized absent values and replaced all four different values through exit. Eight successful DWORD sets per direct PID were positively linked to export, twice per name even with matching endpoints. That trace supplies no prior or new payload bytes. The missing-value trace stop failed with 4201 despite the positive events. The other two reported zero loss. Import alone and intermediate values remain unproven.

**Windows comparator.** A separate STA process per profile retained the seeds across FileSaveDialog creation, then read 1110 after parsing the same local folder with SHCreateItemFromParsingName. No NXMD code or Show. No matching policy overrides were found in the targeted checks. Effective zone behavior is unknown.

**Disposition.** Retain the original failed gate and all 476 plus 24 observations. Recommend a separately authorized test of avoiding that parse, subject to native behavior checks. A risk decision would have to cover actual stored-value changes as well as incomplete attribution. No allowlist change or automatic exception.

## Persistence map on accepted main

**Research baseline** `fb2ab6663900d28e6987aeab59255ffeb7099e46`. The branch starts here. S5.2 is absent. All source references on these pages refer to this baseline unless marked candidate. [Architecture](architecture.md) · [Portable storage](portable.md)

| Owner | Created and retired | Survives restart |
|---|---|---|
| Installation | main.rs 34–105 holds Portable through the GPUI loop. portable.rs 9–134 checks data directories and takes the exclusive instance.lock file lock. | Executable-relative data, bounded logs, profile. The lock file can remain while ownership ends at handle drop. |
| Session | config.rs 4–39 loads six fields. ui.rs 251–260 reconstructs the snapshot synchronously. | Last published data/profile/session.json. Missing file uses defaults. Read/parse failures propagate at startup. |
| Vault and recents | main.rs 71–79 prefers explicit path. ui.rs 811–854 installs the picker result after save checks. navigation.rs 197–217 replaces the vault ID, catalog and image state. | Canonical active root and up to ten most recent picker paths. Picker spelling is deduplicated by path equality. Automatic startup is separate. |
| Workspace tabs | ui.rs 184–249, 890–905. navigation.rs 311–465 opens or reuses. Only restore tabs when canonical roots agree. | Ordered relative paths and active index. Invalid opens are skipped. The last successful original index at or before active wins, otherwise the first available tab. Startup republishes with a vault. |
| Explorer | ui.rs 212–218, 273–307, 997–1004, 1241–1315, 1804–1822. Sidebar toggles and completed drags publish. | Width clamped to 190–380 logical px and visibility. Defaults 256 and visible. Expanded set, scroll, filter and catalog snapshot are transient. |
| Native window | main.rs 81–104 creates centered 1100 × 760 window. ui.rs 151–172 handles close. | No saved monitor, bounds or maximize state. |

**Session publication.** The writer creates a same-directory NamedTempFile, serializes pretty JSON, writes, syncs and persists. A publication error sets a status string. There is no session queue, generation, durable acknowledgement to the caller, comparison with an external edit, directory sync guarantee or failure veto on the session write. The next unrelated persist may publish a newer snapshot.

## Editor and transaction boundaries

**Document ownership.** ui.rs 337–390 gives each Markdown tab an editor entity, committed-source subscription, document baseline, dirty generation and optional recovery slot. A Changed event increments that tab's generation. The host shares a document ScrollHandle across the active viewport (ui.rs 123, 348, 1699). A stored vertical offset cannot safely be inferred from whichever tab is active after a switch. Capture before rebinding. Image tabs have no text offset.

**Temporary navigation.** ui/navigation.rs 18–105, 311–465 and 555–623 hold a process-local vault ID, live editor/revision or file digest and reveal progress. ui/navigation/history.rs 1–150 and the traversal methods keep 128 bounded entries, no source buffers. Anchored history commits on successful reveal. Vault replacement retires history and transient Search, Find, Quick Open and reveal requests. Nothing here reconstructs Undo, selection, caret or scroll after process restart.

**Draft and note safety.** ui.rs 398–565 scans recovery candidates and publishes snapshots independently of the session. A dirty tab gets a leased slot. recovery.rs 35–147 and 202 onward manage ownership, checked text, durable and retired generation floors, candidate discovery and cleanup. The scheduler admits one checkpoint at a time, checking editor identity on completion. Retained recovery data under data/profile/recovery-v1 is authoritative only within its own safety contract. It is never a session journal.

The 100 ms workspace tick checks autosave after 900 ms and verifies external files at two-second intervals (ui.rs 172–183, 565–597). Close and vault replacement honor dirty-note save vetoes first. Accepted main then tries to persist the session on orderly close before disconnecting subscriptions. Failure can leave the old tab list even after a safe note save.

**Settings boundary, S5.2 candidate only.** At 20db44f, src/ui/settings.rs 108–181, 216–318 owns loading, draft, launch override, preview and explicit Save. src/portable/preferences.rs 9–110 owns data/settings.json, the 64 KiB input bound, prior-byte checks, same-directory publication and no-clobber export. The preview retires only on accepted closure. Malformed files are protected. A final external-writer race remains. Accepted main has launch palettes only.

**Non-goals.** No persistence of IME preedit, pending jumps, Undo, selection extension, query text, temporary previews or auxiliary window state. Restoring a workspace never approves recovery, erases conflicts or commits an edit.

## B08 on the shipping executable

[Windows run 49144975792](https://github.com/nxway/nxmd/actions/runs/49144975792) used the accepted S5.1 archive in isolated portable roots. No product rebuild. All four jobs passed their own assertions, including those requiring reproduction of stale state. B08 remains a confirmed P2 defect.

**Tab control.** The original two-tab session had 00.md and 01.md with index 1. Ctrl+W and exact copy established the remaining visible 00.md. A correct persisted result has just 00.md, index 0. Captured snapshots included vault, ordered recents, both sidebar fields, tabs and active index. The test restarted without rewriting the session.

| Destination reader | Quiet ms | Session after Ctrl+W | Actual restart |
|---|---|---|---|
| None | 16,015 | New | 00.md |
| Read/write/delete sharing, then released | 16,016 | Old | 01.md |
| Read/write sharing, then released | 16,031 | Old | 01.md |
| Released before gesture | 16,000 | New | 00.md |
| Held through orderly exit | 16,016 | Old | 01.md |

The first four processes were terminated after the quiet observation. The final process closed normally with the denial still active. The three stale sessions stayed byte-identical to their originals. A later writable close-tab action in each fresh process published correctly. Waiting did not retry. Each row is a controlled single trial.

**Vault control.** Two Unicode vault roots contained the same filename Probe.md and distinct text. Both selected addresses matched the requested native picker destination. Both new workspaces copied “new vault source”. With no hold the publication receipt arrived about 203 ms after address verification. The new note reopened after clean exit. Under denial, the unchanged 15 s predicate failed, the old six fields survived opening the new note, and clean exit plus restart yielded “old vault source”. A visible switch alone is insufficient.

All seven controls preserved synthetic originals, draft content, generation 17, record hashes and lease bytes. These are fixtures, not a full live crash-recovery qualification. The [historical instrumented diagnosis](f4-b08-diagnosis.md) locates error 5 at replacement after successful sync. Current shipping observations establish the consequence. They cannot identify who denied any historical request or explain unrelated picker anomalies.

## A bounded publication protocol

**Original experiment R1.** [The original publisher](https://github.com/nxway/nxmd/blob/b1120392c04d173fc7412caf271b4aec1a032af3/lab/workspace/publisher.py) serializes ownership using one monotonic virtual clock and real local files. One complete latest desired state, one active temporary and one replaceable timer suffice. The initial prototype uses process-local sequence numbers. A versioned store would resume from the last generation and pair it with the current installation lease epoch.

![Publication states](../lab/workspace/figures/publish.png)

1. Accept a complete immutable intent. Replace any pending intent. Use a 150 ms quiet period with a one-second maximum burst age in this model. A new gesture must never reset a persistent failure's retry allowance.
2. Before staging, compare directory identity plus target identity and bytes against the last accepted snapshot. Create one exclusive random sibling, write, flush and sync. Check parent, prior snapshot, temporary content and current generation again before replacement.
3. Reject an obsolete stage before replace. The owner serializes the final check and publication. A real external process may race this interval. If a newer intent arrives after replacement, the old completion may acknowledge only the older publication. It cannot consume the later state. Timer and completion tickets are single-use.
4. Retry a likely transient access error at +100, +350, +1,000 and +3,000 ms from the preceding failure. Five attempts total. No more scheduled writes after exhaustion. Unexpected I/O failure enters a visible blocked state. Conflict requires reconciliation and cannot be bypassed with Retry.

**Trade-off.** Per-gesture publication narrows the unsaved window but repeats I/O. In two counterbalanced local trials of 1,000 changes at simulated 10 ms intervals, immediate publication wrote 1,000 snapshots and 144,226 bytes per trial. Coalescing wrote ten and 1,444 bytes. Both ended at the exact same state. Wall times were 754–928 ms versus 19–21 ms excluding virtual waits. This synthetic sequence has no bearing on the required note-save cadence.

Production should preserve prompt publication for structural changes and coalesce presentation churn. Avoid encoding a large workspace on each offer. Keep the latest typed state and serialize at dispatch. No separate store or journal is justified by these trials.

## Retry ownership · independent replay

**Failure preserved before correction.** [Original receipts](../lab/workspace/results/retry/original.json) on b112039, captured at 3f7ecc9. Start at value 0, offer 1 at time 0 and inject PermissionError(13) at replace at 150 ms. At 250 ms the timer consumed its deadline but left status at retry. An offer of 2 during the active attempt therefore assumed a wake was still armed. Both schedules remained at retry with no wake through 10,000 ms. Close vetoed and explicit Retry saved 2, leaving an obsolete error on the original.

| Offer inside retry | Original disk / ACK | Corrected disk / ACK at 250 ms | Automatic save of 2 |
|---|---|---|---|
| After sync, before replace | 0 / 0 | 0 / 0 | 600 ms |
| After replace, before ACK | 1 / 1 | 1 / 1 | 400 ms |

![Retry transitions](../lab/workspace/figures/retry.png)

**Correction d10724d.** [The isolated publisher](../lab/workspace/publisher.py) distinguishes an armed retry from an active publication. Each wake has a unique ticket. Supersession while waiting transfers the deadline. After sync the obsolete stage retires and spends the slot. After replacement the old acknowledgement ends the denial episode but preserves the newer pending offer. Only a current success reports saved. The two corrected runs end with no error or wake.

**Independent PASS for these two schedules.** [Independent replay](../lab/workspace/results/retry/independent/README.md) reproduced both failures and matched the [corrected receipts](../lab/workspace/results/retry/corrected.json) byte for byte. All four retry depths, ten focused controls and the 20-case Linux fault suite were exercised. Persistent denial and repeated pre-replacement supersession stopped after five attempts. A further 200 offers and repeated closes added no writes. Manual Retry saved generation 265. Explicit discard left disk at 0 in a separate run.

**Limits.** Real temporary files on Linux, virtual clock and injected denial. These timings are test inputs. The following fault and NTFS results are the original R1 experiments. No corrected Windows publisher or production B08 fix was tested.

## Fault matrix and crash boundaries

[NTFS verification](https://github.com/nxway/nxmd/actions/runs/49146116434) passed 22 controls. Linux passed 20. Both use a disposable Python publisher, fixture lock, note, draft, lease and settings canaries. NTFS used Windows Server build 26100 and Python 3.12.10. Linux sharing cases inject the fault. All API timing in this model uses virtual milliseconds. The harness asserts complete target contents, prior bytes on rejection, canaries and lock transfer.

| Failure or interleaving | Observed outcome |
|---|---|
| Actual NTFS held readers with or without delete sharing | Both replacements returned Windows error 5. Release then next scheduled attempt published the desired state. |
| Deny create in one fresh NTFS directory | Independent CreateFileW returned 5. Writer reported permission denied. Restoring access permitted publication. |
| Inject create, flush or replace failure | Old state survived. Explicit Retry succeeded. Flush fault injected before sync, with no claim about physical device failure. |
| Persistent denial plus 500 offers | Five attempts, latest generation 501 retained, close veto. Manual retry published 501. Separate explicit discard left original file intact. |
| External modification, deletion or same bytes at a new identity | Conflict preserved the external state. A mid-stage change after sync also prevented replacement. |
| Replaced directory, NTFS junction or symlink, hard link | Rejected. No write to alternate target. |
| Supersession and late ACK | Old staged generation did not publish. If already published it acknowledged only itself. Stale timer and duplicate callback rejected. |
| 1,000 mixed tab/vault updates | Ten writes including final close. No live pending ticket. |

**Forced termination.** Parent killed the child at four pipe barriers. Before kill the rival lock acquisition failed, and after exit the new owner acquired it. On NTFS, created and buffered-write boundaries each left a zero-byte orphan. Sync left a 142-byte orphan. All three kept the original session. After replacement before acknowledgement, restart saw the complete new session with no orphan. These are OS process deaths, not power cuts. Never promote an orphan automatically. Only reclaim proven private staging files after exclusive ownership checks.

**Retained failure.** [First NTFS run](https://github.com/nxway/nxmd/actions/runs/49145483778) completed 21 controls then timed out inside CPython mkstemp under the denied-create ACL. A cleanup sharing error followed cancellation. The lab moved to one random exclusive create with an explicit OS witness. Both receipts remain. This is diagnostic harness behavior.

## Proposed session format and migration

**Recommendation.** Keep one authoritative session replacement with backward-readable core fields and a versioned extension. A separate workspace sidecar could limit frequently written bytes and protect extras on downgrade, but would create split-generation and recovery problems across files. The lab needed no second store. A one-time protected migration backup, if authorized, must never compete as a live writer.

[Draft 2020-12 schema](../lab/workspace/session.schema.json) · [Legacy example](../lab/workspace/legacy.example.json) · [Versioned example](../lab/workspace/v2.example.json) · [Semantic checker](../lab/workspace/model.py)

| Field group | Proposed contract |
|---|---|
| Six compatible core fields | vault or null, ordered recent roots, ordered relative tabs and zero-based active, sidebar_width and sidebar_visible. Only the current vault owns this tab set. No second tab authority. |
| version and generation | Exactly integer 2. Bounded increasing generation per installation, never an editor revision. Stop safely at overflow. |
| window | Optional normal rectangle relative to a work area in logical units, display selector, maximized flag. Never store minimized as startup intent. |
| workspaces | Up to ten MRU vault identities with root locators, expanded paths and remembered location lists. Newest first. Empty expanded set means collapsed. |
| Location | Vault-relative path, verified file identity, exact byte SHA-256, UTF-8 caret and logical top anchor, signed logical offsets dx and dy, layout signature. No note text. |

**Read policy.** Limit input before allocation. Reject duplicate keys before ordinary object decoding. Apply defaults only to known legacy input. Validate shape, paths, finite numbers, totals, unique vaults and references, active index and version before publishing anything. Legacy missing fields use None, empty lists, 0, 256 and true. Normalize legacy tab separators in memory. An invalid, oversized, unsupported or unfamiliar file must remain byte-identical. Offer a protected session-disabled launch or explicit recovery, never an automatic reset.

**Downgrade is lossy today.** The current Rust reader accepted a versioned fixture, restored the two tabs and sidebar, then startup republished only the six familiar fields. An old binary cannot promise round-trip preservation. Present a downgrade warning and require backup or separate profile before rollout. Migration must be explicit, compare the original again and never overwrite a backup. Existing unusual valid sessions that exceed proposed bounds require review, never silent truncation.

## Identity, bounds and eviction

**Isolation.** The installation owns global recents, one active workspace and the main window. Root strings are locators. A session must not grant access. Reopen through Portable::open_vault and the existing vault boundary on each launch. Require stable volume and directory identity for reusing vault presentation. A vault ID or editor entity from a previous process has no authority.

**Relocation.** Moving the portable installation with its data retains absolute vault locators when those vaults stay put. A changed drive letter, moved vault or copied filesystem requires an explicit user-confirmed root. Never search the disk for matching names. Revalidate containment against the current data directory. With no trustworthy identity, open normally if authorized and skip old positions. Treat network roots, ambiguous device names, reparse redirections and inaccessible paths conservatively.

**Relative references.** Require normalized relative components beneath the verified root. Disallow absolute paths, dot components, alternate streams, device aliases and redirects. Unicode is retained without rewriting the spelling. The simulator uses a conservative case-folded collision check. Production must use canonical platform identity, including filesystem case behavior and handle-level verification. The JSON schema alone cannot certify that.

**Proposed lab ceilings.** 4 MiB serialized, ten vault records, 1,000 remembered positions and 10,000 expanded paths total, with path strings up to 1,024 characters. The synthetic reader also quarantines more than 4,096 tabs. These are research bounds on metadata, never limits on supported note or catalog size. Validate the existing tab envelope separately before adoption.

**Retirement.** Evict least recently used optional locations first, then inactive vault presentation. Preserve the active tab set and recents. If the required core cannot fit, report it and keep the last valid file. Release obsolete snapshots, waiters and maps after vault replacement. Do not retain GPUI entities inside an installation-wide store.

**Move rules.** After a successful in-app move, transfer the path only with the verified post-move identity, digest and owning generation. Remap descendants component by component. An external rename is a missing reference until reconfirmed. Never infer identity from basename, equivalent bytes alone, or a stale byte position. A replacement at the same path invalidates the position even when its text matches.

## Caret and viewport restoration

![Restore states](../lab/workspace/figures/restore.png)

**Authority.** Capture only a stable committed Markdown location and its exact bytes. Preserve BOM, CRLF and Unicode spelling. Require a matching vault, canonical target, file identity, baseline digest and committed source. During preedit or with dirty/conflicted edits, defer or skip. A recovered draft must never inherit an unrelated saved file offset. Open image tabs without text locations.

**Activation.** Keep normal Restore opens for the existing ordered tabs. Apply the stored location only to the intended current editor. Construct a fresh request within the new vault lifetime. Preserve the saved digest as Revision::File. Revalidate live editor ID, source revision, selection generation and focus immediately before applying. Any deliberate user navigation wins. Do not stage a history transition. The existing editor accepts only valid UTF-8 and grapheme boundaries with no preedit (vendor/zorite-editor/src/source_navigation.rs 119–152).

**Viewport.** After compatible publication and a Visible receipt, clamp the saved viewport to content bounds. Require matching viewport dimensions, scale, font metrics, wrap policy, projection, table widths, media dimensions and style inputs. Recheck the caret rectangle after applying it when the saved caret was visible. Reuse Stage 3 if geometry changed. Discard old physical offsets. If available, use the stored top source anchor only after the editor validates its boundary and exposes compatible geometry. Do not force the caret into view when the user explicitly scrolled away unless that fallback is disclosed.

**Limits.** The code exercised compatible vertical restoration and width-change reveal. It did not implement arbitrary top-anchor reconstruction, horizontal per-table scroll replay or a policy for offscreen saved carets. A paint-only theme switch may reuse geometry only when compatibility is proven. Async image changes, hidden projections or unavailable receipts must end in bounded fallback, never an endless recenter loop or false Visible claim.

**Ownership.** Cancel on edit, preedit, user scroll, selection change, explicit tab change, close, vault replacement or newer navigation. A terminal Unavailable receipt is not a successful anchor restoration. Capture nothing provisional while the restore is in flight. No new mapper or editor is needed.

## Stage 3 experiments

[GPUI probe](../lab/workspace/restore_probe.rs) · [Workspace recreation](../lab/workspace/restart.rs) · [Raw geometry](../lab/workspace/results/gpui.txt) · [Recreation result](../lab/workspace/results/restart.txt)

**Actual baseline methods in disposable Linux test builds.** A nested test module called the existing restore open and private open_destination path without the history-staging wrapper. Each probe required a Visible receipt within six paint cycles, a contained caret center, original committed text, unchanged source revision, generation zero, no history in either direction and exact disk bytes. The scroll replay moved to zero first and restored the original viewport and caret center exactly.

**28 cases.** Eighteen body controls and ten shape controls passed. Repeated BOM/CRLF and emoji text, bidi text, a table cell, a note with local image references and an exact short-note EOF were exercised at a fixed size and with a resize from 780 × 360 to 560 × 320 during reveal. Image references do not establish native texture readiness. The current editor supplied all coordinates. No instrumented search, selection or source mapper was introduced.

**A useful failed attempt.** Carrying the old FileSnapshot request into the next GPUI workspace returned PreviousVault. The boundary worked. The retained negative now requires that exact outcome. A new request with the archived digest restored byte 1,795 and y = −6,834.5 px in a fresh workspace, including a deliberate three-pixel difference from default placement. A same-length external edit caused Stale and left the new caret at zero. Both tabs remained clean and slot-free. This is window reconstruction in one test process. Actual process restarts were separately tested on Windows for existing session behavior.

| Body bytes | Immediate median ms | First paint then reveal ms | Pairs |
|---|---|---|---|
| 10,192 | 23.9 | 31.3 | 3 |
| 102,368 | 105.7 | 123.0 | 3 |
| 1,048,544 | 1,063.2 | 1,152.6 | 3 |

Timing includes snapshot read, restore open and paint to Visible. Counterbalanced Linux debug GPUI, no native frame or release claim. A forced extra paint showed no median benefit here. Keep prior [4 MiB EOF observations](perf02-exact-row-capacity.md) open. At 2×, byte 4,194,304 was Unavailable in both historical structures. Windows Ctrl+End left the tail unpainted at 4, 10 and 17 seconds until Left. These tests do not revise that record.

## Explorer and native window model

**Directory lifecycle.** Capture canonical vault-relative expanded paths per vault. Absence means collapsed. Record the expansion of a child independently of whether a parent is currently collapsed. An explicit collapse must suppress display of descendants until the parent is reopened. Mounted UI state takes precedence over a delayed restore.

The current catalog has an immutable snapshot with revision, readiness, unreadable directories and errors (src/catalog.rs 20–42, 147–164, 243 onward). Attach a single pending set to the current vault epoch. Apply it immediately if complete or wait for the compatible publication. Merge only confirmed directories and preserve paths the user changed while waiting. A partial, unreadable or failed scan cannot prove deletion. On a later complete scan, prune confirmed missing entries. A new vault replaces the old pending set, never appends another subscriber.

**Measured model.** 500 rapid switches isolated identical path names under different identities. Stale and incomplete results were ignored. The final matching snapshot applied once. A changed identity reused no expansions. Toggling a path twice before readiness kept it closed. A renamed or deleted entry was absent, and a 10,000-entry ready tree restored the expected count. Internal folder moves require verified component-wise rebinding. The lab models exact sets, without native watcher timing or physical Explorer gestures.

**Window contract.** Save the normal work-area-relative rectangle and the last intended maximize state. Convert from logical units using current monitor scale. Prefer a verified display selector, else primary. Bound width and height to the available work area, respecting a proposed 480 × 320 logical minimum where possible. Clamp both axes, including title-bar access. Restore the normal rectangle before maximizing. Do not persist transient minimized, modal or recovery-window bounds.

**Simulation.** With a work area beginning at (−1,920, −120), 150% scaling converted a 920 × 680 normal rectangle to 1,380 × 1,020. The correct y is −60 after clamping. The first hand calculation expected +30, which would extend beyond the work area. That assertion was corrected. Disconnecting the monitor placed the window at (120, 48) on the 1,366 × 728 primary. Twelve additional combinations covered 100%, 125%, 150% and 200% plus three offscreen inputs.

The [model](../lab/workspace/model.py) passed 77 checks overall. Multi-monitor hardware, per-monitor DPI events, taskbar repositioning, maximize gestures, real typography transitions and GPU behavior remain unverified.

## Startup on the accepted executable

[Exact Windows probes](../lab/workspace/shipping.ps1) · [Retained semantic snapshots](../lab/workspace/results/shipping.json) · [Independent receipt checks](../lab/workspace/verify.py)

**Shipping package.** Build source `1fde5d41b045b2d3ab277cf43a7e2f88d8262f7f` differs from research main only in documentation. [Archive 16620961616](https://github.com/nxway/nxmd/actions/runs/48983521923/artifacts/16620961616) was downloaded, source-stamped and hash-checked. No S5.2 preferences, editor modification or performance change was included.

- ZIP SHA-256 `46a11364ddc4cd6dd644857f680fc343359712503a9f2362f76025eb779bc302`
- EXE SHA-256 `4428d0445e823557635f4bdb2aaddc2f9093f6759733ce8c75be4efbe49cdc08`

![Shipping startup measurements](../lab/workspace/figures/startup.png)

| Exact bytes | HWND ms | Usable ms | Private MiB | WS MiB | Handles / threads |
|---|---|---|---|---|---|
| 10,194 | 151 | 323 | 39.7 | 49.2 | 346 / 14 |
| 102,385 | 114 | 284 | 44.8 | 53.0 | 348 / 14 |
| 1,048,541 | 152 | 358 | 97.9 | 101.6 | 348 / 14 |
| 4,194,236 | 138 | 1,000 | 188.3 | 192.7 | 350 / 14 |

Medians of three fresh processes per size. Points show individual trials. The one-note fixture repeats a heading, formatted prose, link and table. Each start uses a known session. From process launch, measure foreground HWND, then Ctrl+Home, Shift+End and exact first-line copy with a sentinel. Unique PIDs, hashes and the published session were checked. This is an input-ready upper observation including automation, not the first pixel or full catalog readiness.

Windows Server 2025 build 26100, four logical EPYC 7763 CPUs, about 16 GiB RAM, Hyper-V video, 1024 × 768. No tail percentiles for n=3. Private bytes and working set were sampled at acknowledgement. No incremental v2 release cost can be inferred from these v1 launches.

## Metadata and restoration costs

[Raw samples](../lab/workspace/results/metadata.json) · [Measurement harness](../lab/workspace/measure.py) · [Publication traces](../lab/workspace/results/policies.json)

Linux EPYC 9V74, Python 3.12.14, warm local temporary filesystem. Five Unicode vaults, one active tab, ten directory entries per remembered location, immutable digests already available. No editor fan-out. Two warmups, 30 trials per stage and 20 timed publications. Timings are separate from tracemalloc. Median / nearest-rank p95 in ms.

![Metadata scale](../lab/workspace/figures/metadata.png)

| Stage | 10 / 100 | 100 / 1,000 | 1,000 / 10,000 |
|---|---|---|---|
| Compact bytes | 6,281 | 56,011 | 554,211 |
| Capture typed fields | 0.011 / 0.037 | 0.197 / 0.385 | 2.86 / 3.58 |
| Encode | 0.026 / 0.136 | 0.288 / 0.702 | 2.37 / 2.77 |
| Read and validate | 0.53 / 0.86 | 4.63 / 5.58 | 42.49 / 58.61 |
| Stage, sync, check, replace | 0.92 / 1.34 | 1.05 / 1.28 | 1.97 / 2.13 |
| Direct load, all maps | 0.56 / 0.77 | 4.62 / 8.50 | 42.64 / 48.27 |
| Load, active map only | 0.52 / 0.67 | 4.65 / 5.67 | 40.43 / 55.59 |

At the largest size, decode alone took 2.50 ms median. Full validation dominates. Map materialization took 0.67 ms for all and 0.12 for active only. Corresponding retained map payloads were 1,404,440 and 290,496 bytes. Both full loads peaked at 4,930,806 traced bytes. The complete decoded object retained 1,825,427 bytes. Deferred maps alone do little for parsing. Discarding inactive data would lose state on the next save. Keep one authoritative bounded snapshot.

One read per load. The safety prototype reads prior bytes twice and staged bytes once per successful publish, plus one sibling write, sync and replace. Counts are logical, not physical I/O. One thread throughout, no worker spawned. Publisher weak references expired. No native leak conclusion follows.

## Noninterfering observation

**Four different facts.** A requested path, the live workspace, the persisted snapshot and the next process are separate observations. A timestamp, a notification, a closed dialog or a matching vault alone cannot stand in for all four.

1. Before the gesture, derive the expected full session from the known previous state and the action. Only legacy seeds receive defaults. Put identical filenames with different note bodies in the disposable roots. Record request, process and dialog identities.
2. Enter the canonical path, navigate and read the selected address back with a fresh sentinel. Check the native confirmation label. Arm the parent directory watcher immediately before confirmation. Require correct foreground and dialog retirement. The address is independent evidence of navigation, not a COM return-value trace.
3. Consume an exact destination rename. Watch errors fail closed. Read one short-lived complete snapshot only after notification. Compare all six required fields, types and array order under the original 15 s deadline. The controlled driver polls the event flag at 35 ms intervals. It never keeps session.json open across confirmation.
4. Force a distinct visible-source observation through the only Quick Open target and exact copy. Check the consequent tab publication separately. Exit normally and relaunch with no seed or vault argument. Verify active text, full session, original hashes, recovery and lease again.

**Native differential controls.** Correct publication accepted in 83 ms. Wrong vault 15,031 ms, stale tabs 15,000, stale active 15,006, stale recents 15,003, wrong width 15,032, wrong visibility 15,006, incomplete fields 15,033 and unrelated rename 15,004 all failed. The last case already had matching content. Slight overshoot reflects polling. No deadline extension was granted.

**Future negative controls.** The offline versioned observer in policies.py rejected 18 further mutations including overflow, old epoch, stale generation, duplicate member, wrong target, unchanged file identity and stale caret. Bind events to a fresh transaction, prior file identity and the expected generation. Multiple simultaneous publishers, same-content replacements, unobserved timing and notification loss must yield uncertainty, never automatic PASS.

The follow-up read can itself interfere with the next overlapping publication. Keep the stream closed between observations and prohibit an observer from queuing the next gesture until its handle retires. Do not assign historic picker timeouts, an extra input character or failed captures to B08 without causal evidence.

## Close policy and implementation packages

**Recommended close policy.** Keep the last published session readable. Display a persistent, specific workspace warning while retry is scheduled. Preserve the existing dirty-note veto and recovery checks first. If publication still fails, keep the workspace open by default. Offer Retry, Keep open and Close without saving workspace. Explain which vault and tabs may reopen. Never label the entire workspace saved merely because a note saved.

| Alternative | Advantage | Cost and disposition |
|---|---|---|
| Close after transient status | Minimal friction | Reproduced surprise restoration. Reject as a default. |
| Always veto | Never intentionally abandon pending state | A persistently inaccessible profile traps the user. Reject unbounded waiting. |
| Prompt after bounded attempts | User can repair access or discard workspace alone | Recommended. Coalesce prompts. Retry revalidates ownership. Explicit discard never bypasses a note veto. |
| Maintain a second journal | Might survive a crash while pending | No supporting need measured. Adds split ownership and storage complexity. Defer. |

**Implementation order for owner consideration.** Each package requires separate scope and independent evidence. These are engineering dependencies, not assigned sprint numbers.

1. **[Session reliability only](b08-session-reliability-spec.md).** Keep the six-field store. Retire a Settings preview only on final close acceptance. Add one owner, one pending latest intent, guarded publication, visible errors, bounded retries and explicit exit. Test actual Windows sharing, interrupted replacement, save veto, repeated close, new-vault supersession and process exit. Never detach an unowned writer.
2. **Protected format.** Freeze identity types, bounds, privacy and downgrade policy. Build a strict reader first. Require byte-preserving failure, backups by explicit authorization, relocation controls, unknown-version protection and no writes from a read-only launch.
3. **Explorer and window.** Gate on the correct ready catalog and current user intent. Prove disconnected-monitor rescue and native DPI behavior on Windows. Do not open hidden documents just to restore directories.
4. **Committed caret.** Require verified file and revision identity, cancel interrupted work, bypass history staging and assert exact source and recovery invariants. Test inactive tabs lazily at first activation.
5. **Viewport.** Only after proving stable geometry and media readiness. Require compatible replay, deliberate offscreen scroll handling, a bounded fallback and the historical EOF probes. Defer horizontal table state until its identity and volatility are specified.

## Technical appendix · budgets and limits

**Proposed targets for future measurement only.** Retain all original gates. The following are engineering hypotheses based on this lab, not approved budgets or Windows predictions.

- Aim for metadata capture below 1 ms p95 at 100 locations and below 5 ms at 1,000 on the reference fixtures. The model measured 0.385 and 3.58 ms. Record incremental changes without eager whole-session serialization per caret gesture.
- Use 10 ms p95 for the ordinary load experiment and 75 ms for the largest metadata decode and validation control, against observed 5.58 and 58.61 ms. Target under 6 MiB temporary traced metadata at the largest size against 4.70 MiB here. Measure Rust allocations and native private commit separately. If exceeded, characterize before changing representation.
- Keep one latest state, one writer, at most one wake and zero obsolete publications. Five attempts and a one-second burst cap are lab parameters only. Justify and freeze any production bounds from actual Windows measurements. Preserve existing storage safeguards.
- Before accepting startup cost, compare matched release binaries on the same host over independent launches. Separate first-copy, first frame, catalog and exact reveal. No end-to-end v2 latency claim is justified by this model. SHA-256 of synthetic 10, 100, 1,024 and 4,096 KiB buffers took 0.006, 0.057, 0.593 and 2.541 ms median. Reuse verified digest ownership. Avoid body reads per scroll.

**Preserved constraints.** [Frozen F4](f4-runtime-audit.md) and [conditional closure](f4-hosted-completion.md) stand. At matched live state keep +8 handles, +2 threads, +4 GDI and +4 USER investigation thresholds. Retain the 50-cycle private bound of max(16 MiB, 10%), W6 robust slope limit of 4 MiB/hour and end limit of max(24 MiB, 10%) over block two. Reassess progressive growth, nonretiring owners or backend changes. The accepted deviations, original +8 observation, paint, image, EOF and clipboard anomalies remain on record.

**No broader decision.** B01 and B02 remain measured debt. B08 stays open P2. All other backlog dispositions, PERF-03 deferral, suspended performance work and executable-specific PERF-02 and release footprint limitations stand. No new exemption, production migration, audit, milestone assignment or publication. Fresh native post-integration validation is still required if S5.2 is later cleared.

[Replay commands and artifacts](../lab/workspace/README.md) · [Original B08 diagnosis](f4-b08-diagnosis.md) · [S5.2 recording decision](https://github.com/nxway/nxmd/blob/63f484a1cc041a0f67f52eac4ec7fee8ac6682ef/docs/evidence/s52/corrective-independent/footprint/README.md)
