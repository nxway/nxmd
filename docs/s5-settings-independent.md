# Settings and Custom · independent acceptance

**Current status.** [IA-01 and IA-02 closed in revision 150](evidence/s52/corrective-independent/functional/README.md). The [separate integration hold](s5-settings-zonemap.md) remains. The results below describe the earlier build or stage.

**Revision 147 · 12 December 2026 · S5.2 BLOCKED**

| Gate | Decision | Evidence |
|---|---|---|
| Engineering | **FAIL** | The v1 reader accepts seven invalid JSON representations. Four bypass protection against replacing malformed settings. |
| Windows native functional | **FAIL** | The archived app accepted both invalid arrays. Save replaced the settings file and Import changed the draft. Numeric editing, Japanese IME and denied publication passed. |
| Portable footprint | **UNVERIFIED** | Observer qualification passed. The original destination gate failed with 483 unclassified occurrences. The extra note publication check also failed. |

**Original request at rejection.** Authorize a narrow schema correction and independent retest of IA-01. Decide whether to include the surviving-window rollback in that correction or defer it as P2. For footprint, first attribute the outstanding events from the retained capture and check the complete note transaction. Require a fully qualified default capture on any corrected executable. No exception, retry, integration, post-integration validation or release occurred.

## Subject and method

- Verified remote main `fb2ab6663900d28e6987aeab59255ffeb7099e46`, authorization `d78d7766baf7f703c21bec6a11ed5786a3a29d95`, candidate `c9eaac8323d6b119ffbc38bed9f9a90eb582da69` and [Stage 1 record](s5-settings-validation.md) `83d117cf76ca60da6f685b173da83cd02ad58dde`. Main is an ancestor. The record adds only roadmap and documentation files. Production and tests match the candidate.
- Retrieved [archive 16624924345](https://github.com/nxway/nxmd/actions/runs/48995404010/artifacts/16624924345) again. The source stamp, manifest, x64 PE, 18 entries, ZIP integrity and checksums agree. Version 0.4.0-alpha, unsigned, 7,269,654-byte ZIP, 18,695,168-byte executable.
- ZIP SHA-256 `813b8d1ef64fa2038e3f4661f110512b545eaec0920bcf8fb75fc0f35d779855`
- EXE SHA-256 `fdc595f947a92d5f0723a17ef0ce2b24504fca5a38b6612c16e43a9036481fb7`
- A separate reviewer inspected the diff, wrote and ran disposable Rust and GPUI probes, reviewed the native test implementation and checked the screenshots, clipboard and file receipts. [Windows run 49028809274](https://github.com/nxway/nxmd/actions/runs/49028809274) used [validation-only code 54fd228](https://github.com/nxway/nxmd/tree/54fd2284209612a33c6433d544d5a80599b50fd7) with separate hosted functional and footprint runners. Both downloaded the same artifact and verified the source stamp and EXE digest. No rebuild or instrumentation of the product. Physical owner testing remains deferred.

## S5.2-IA-01 · P1 · Invalid JSON bypasses publication protection

The [v1 schema](evidence/s52/appearance-v1.schema.json) requires named objects and string choices. The derived Serde readers for `Preferences`, `ThemeFile` and `Palette` also accept fields by position. The unit enums accept one-key objects with null payloads. Denying unknown fields still permits those representations. [Store::load](../src/ui/settings.rs) records the parsed bytes as a valid original. The compare-before-replace guard correctly sees unchanged bytes, so it cannot detect the earlier classification error.

| Independent input | Observed on the candidate |
|---|---|
| Settings array, positional Custom colors, theme as an object, base as an object | 4/4 loaded Custom canvas #123456 and allowed explicit replacement |
| Theme array, positional colors, base as an object | 3/3 accepted and changed the import draft |

**Packaged Windows reproduction** on disposable installations, one run per case, [native receipts](https://github.com/nxway/nxmd/actions/runs/49028809274/artifacts/16640176498).

1. Copy [invalid-settings.json](evidence/s52-ia/native/invalid-settings.json) to a fresh installation's `data/settings.json`. Its top level is a four-item array. Launch with no override. Expect protected Graphite and blocked Save. Instead PID 556 [painted #123456](evidence/s52-ia/native/wire-initial.png). Open Settings, choose Dark, then press Ctrl+S. Original bytes survived startup and preview. **Explicit Save** produced [this replacement](evidence/s52-ia/native/after-save.json). Its stored theme is Dark and the invalid input's colors survived as Custom. No automatic overwrite was observed. A separate GPUI replay used Bright with the same failure.
2. With no settings, select Custom and import [invalid-theme.json](evidence/s52-ia/native/invalid-theme.json). Expect rejection and an unchanged draft. PID 8688 [reported success](evidence/s52-ia/native/import-imported.png) and changed the canvas from #171717 to #123456. A separate explicit [export of the draft](evidence/s52-ia/native/exported-draft.json) confirms all 61 imported values. Escape left preferences absent.

The [receipt](evidence/s52-ia/receipt.json) gives all four hashes and independent schema results. The source note stayed byte-identical across the five functional controls, SHA-256 `06010e815ab835936a6c2de4bcadb4bce927caf0b2ea7054d431e402f5fdf8b2`. No loss of Markdown or recovery data was demonstrated.

**Required retest.** Restrict v1 inputs to objects at both container levels and strings for preset choices. Preserve duplicate-key detection while reading the original bytes. Keep exact keys, complete fields, size, version, RGB and alpha checks. Rejected settings must fall back safely, visibly protect the original against Save and preserve temporary launch overrides. An invalid import must leave the entire draft, base and active preview unchanged. Repeat all seven independent cases and both native gestures on the corrected build. No change to the publication mechanism is indicated by this finding.

## S5.2-IA-02 · P2 · Unsaved preview in a surviving window

A GPUI control kept Disk version open, previewed Bright, exercised the main window close callback and removed the accepted workspace. The surviving disk view still painted #FAFAFA with no settings file. Normal Cancel restores the saved palette. The [workspace close path](../src/ui.rs) does not roll back the application-global preview. A low-contrast draft could affect the surviving view. This is a simulation-only observation. Its reporting test checks survival and absence of a file and prints the actual color. It does not assert successful rollback. No persistent preference or source change was observed.

If approved, restore the pre-preview appearance when the workspace close is accepted. Test a surviving disk and recovery window, a launch override, and a vetoed close that leaves the active preview intact. Check native window survival separately.

## Correctness and native evidence

- [Fresh locked Linux suites](evidence/s52-ia/locked.json) passed. With `cargo test --locked --offline`, no-default-features had 22 library, 11 image and 10 storage passes. The app had 13, editor library 140, editor projection 66 and navigation-enabled app 79. Feature sets overlap. Ignored probes are excluded.
- Preserved [the six initial Find failures](https://github.com/nxway/nxmd/actions/runs/48995096240) on `3225b93`. Default paint moved to application startup. The workspace now substitutes only a different loaded palette. The settings fixture initializes its paint. The original Find assertions are unchanged and all six passed again.
- [Disposable test patch](evidence/s52-ia/settings-acceptance.patch) and [combined output](evidence/s52-ia/settings-acceptance.txt) cover six existing and twelve new Settings tests. **16 passed, 2 failed**, both on IA-01. The first swatch helper confused physical and logical coordinates on a simulated 2× display. The final helper converts coordinates before locating and clicking each visible swatch. Retain the first failed probe separately.
- All 156 S5.1 values matched accepted source and documentation. The nine split roles inherited the 27 expected defaults. The reviewer edited each of 61 distinct painted swatches, verified the resulting color independently, saved the full palette and checked temporary field retirement. For 17 syntax or inherited text inputs, layout presentation was refreshed. The other 44 retained layout. All preserved source revision, row geometry, caret bounds and active Find visibility in the fixture.
- Per-color, group and full resets, selection generation, off-caret scroll, modal wheel isolation, document identity, dirty and checkpoint generations, Back/Forward, Undo/Redo and Quick Open, Find and Vault Search focus passed. Disk and recovery views repainted on preview, Cancel and Save. Session, draft and source bytes survived. Black-on-black controls kept an accessible fallback. These are sampled rendering checks.
- Protected 85 other invalid settings and rejected 85 other invalid imports, including each omitted role. Tested the inclusive 64 KiB boundary, stale and deleted originals, directory substitution, explicit no-clobber export and Unix redirects into data, .obsidian and symlink leaves. The portable owner stages beside the destination, syncs and checks loaded bytes before publication. A third party can still write between comparison and replacement. No stronger concurrency or power-loss claim follows.
- Fresh native RGB rejected 256. Entering 18, 34 and 56 yielded #122238 by clipboard and after restart. A Windows sharing denial [showed error 5](evidence/s52-ia/native/denied-denied.png) and preserved Dark through cancellation. [Japanese IME](evidence/s52-ia/native/ime-preedit.png) composed and committed か in the red field. Invalid Save was blocked, Undo restored 23, a second preedit was cancelled, and Escape returned to the original note selection. No settings publication or new recovery draft was observed in that control.
- The [S5.1 design](s5-visual-foundation.md) is reflected in the [original 27 frames](https://github.com/nxway/nxmd/actions/runs/48996227119/artifacts/16626370478) and 18 new functional frames. The mark stays red across presets. The compact navigation, rectangular inputs, thin borders, readable errors and separate preview agree with the approved direction. Reused the hidden Explorer gear, temporary Bright override, clean restart, small window, valid HEX and alpha import, [standalone dialogs](https://github.com/nxway/nxmd/actions/runs/48996292926) and [interaction evidence](https://github.com/nxway/nxmd/actions/runs/48996439876). Hosted controls ran at 96 DPI. Simulated scales do not establish physical display behavior.

## One qualified footprint attempt · destination gate failed

[PID-scoped evidence](https://github.com/nxway/nxmd/actions/runs/49028809274/artifacts/16640216939) · [encrypted originals](https://github.com/nxway/nxmd/actions/runs/49028809274/artifacts/16639514367) · [unchanged classifier](../scripts/footprint/destinations.py)

The [earlier canary failure](https://github.com/nxway/nxmd/actions/runs/48995404010/artifacts/16625862206) preceded product launch. Preserve its [encrypted originals](https://github.com/nxway/nxmd/actions/runs/48995404010/artifacts/16625762875). This attempt reached a different stage.

1. Microsoft-signed Process Monitor 4.13 passed the existing hash, signer and version checks. Writer PID 6056 produced two successful writes for each of the portable, vault and outside canaries and one registry witness. PML count and CSV rows both equaled 57,881. Qualification finished at 21:31:50.121 UTC before the 21:31:51.478 start of nxmd PID 6740.
2. One product capture contained the original startup, edit, save and close workload plus Settings in the same process before close. PML count and CSV rows both equaled 449,526. The app saved exactly `controlledx` over `controlled`, exited cleanly and created no unexpected isolated local profile. The default positive counts included 24 successful WriteFile rows for data and 24 for the vault. These include cached and paging operations and do not count user gestures.
3. Two write, flush and rename chains published `data/settings.json`. A third published the explicitly selected vault file `explicit.json`. Seven ReadFile rows reference the selected `incoming.json`. The two JSON pairs matched on all 61 values. The first preference snapshot survived through import preview. The second Save committed #243728 and #9370EC6A.
4. **The original assertion failed.** Of 1,087 write-related rows, the classifier reported 483 unclassified occurrences across 119 case-folded paths. The 348 RegCreateKey operations opened 316 existing keys and created 32. There were 130 unclassified RegSetValue, four RegDeleteValue and one 160-byte WriteFile to `\Device\NamedPipe\srvsvc`. That last endpoint is IPC. It is included in the failure count. The PID ETW record contains 19,978 file and 71,386 registry events. The successful registry counts agree, including 145 sets overall with 15 already covered by the original rules.
5. The first unclassified operation follows the first settings publication in the capture. Paths include Explorer ComDlg32, CIDSave, CIDOpen, Shell Bags, Internet Settings and TIP. This timing and naming support a shell-dialog hypothesis. The PID alone cannot establish ultimate ownership. The extended trace includes native dialogs, so it cannot produce a separate full-lifetime verdict for the shorter workload. No allowance was added. Neither a confirmed application-owned out-of-profile write nor complete destination compliance follows from this evidence.
6. **The supplementary note assertion also failed.** The added check incorrectly expected a direct write and same-parent rename to Trace.md. [The actual save contract](../src/windows_save.rs) published the vault temp file through `.nxmd-save-<SHA256 of trace.md>/editor` and then Trace.md. The retained full-CSV extract includes the final SetRenameInformationEx operation. The original filter at [windows-portable-procmon.ps1](../scripts/windows-portable-procmon.ps1) matches Set.*File and misses that operation. Offline checks followed both endpoints and the exact journal identity. This explains the extra note flag only. Both original failures stand.

**Next evidence needed.** With the owner's encrypted capture available, inspect calling modules for the unclassified operations, retain all successful registry and IPC activity and account for extended rename and link endpoints. Preserve both positive-write requirements and the existing destination policy. A future validation should follow the full multi-step journal chain, including source and target checks. No second capture was attempted. The raw artifact has SHA-256 `e23060b49256f499c6b71274db5a39e8f75b2287671d06e2e3cd3df5cb436c04` according to GitHub and expires **11 January 2027 at 21:33 UTC**. The all-process bundle stayed encrypted on Actions. The analysis used the scoped exports and their original hashes. The owner holds the decryption key separately.

## Lifetime and remaining limits

The [Settings counters](evidence/s52/s52-desktop.csv) show 357 handles on restart, 365 after cycle one, and 367 at cycles 10, 20 and 30. The initial interval also includes resizing. Private commit settled from 56.71 MiB at cycle one to 48.17 MiB at cycle 30. There is a +10 gross step over restart, with no further sampled handle growth after cycle ten.

In the [dialog process](evidence/s52/s52-lifetime.csv), the largest increase occurred on the first Save dialog, 365 → 695 handles. The first import reached 706. Pair two reached 718, pairs four, six and eight each measured 719, and 30 seconds idle measured 711. Warm to idle changes were +346 handles, +3 threads, +18 USER, +28 GDI, +4.21 MiB private and +30.18 MiB working set. Retain all F4 investigation thresholds of +8 handles, +2 threads, +4 USER and +4 GDI. A first-use step followed by this short plateau leaves individual ownership and long-term bounds unresolved. No unbounded growth was established. Preserve the separate Stage 1 search observations, Foundation conditions, earlier executable-specific limitations, historical observations, backlog and PERF-03 deferral.

## Reproduction

Run in a disposable checkout at the exact candidate with this evidence directory available separately. The focused run is expected to exit 101 on this submission.

```sh
git apply /path/to/s52-ia/settings-acceptance.patch
cargo test --locked --offline --features navigation-tests --bin nxmd settings::tests:: -- --nocapture --test-threads=1
```

For offline evidence review, extract the native and PID-scoped artifacts into separate directories. From this documentation revision, use Python 3 and jsonschema 4. The resulting [summary](evidence/s52-ia/receipt.json) verifies the historical failures. This command launches neither the application nor the observer.

```sh
python3 docs/evidence/s52-ia/read_receipts.py /path/to/ia-native /path/to/ia-footprint
```
