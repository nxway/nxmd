# SEC-01 · focused dependency correction

1 January 2027 · **Independent PASS for the development build** · [Windows x64 development ZIP](https://github.com/nxway/nxmd/actions/runs/53155143567/artifacts/18409225022) · [Measurements and hashes](sec01-results.json)

The owner authorized a dependency correction, rebuild and independent Windows verification. Main and the published beta remain unchanged. Preserve all previous acceptance decisions and unrelated holds. The unsigned portable archive is a development build. Extract it into a fresh writable folder and verify its SHA-256 before use.

| Identity | Value |
|---|---|
| Product and packaged source | [`d32a0bcfa421a0929a910f34998791b5a271b8f3`](https://github.com/nxway/nxmd/commit/d32a0bcfa421a0929a910f34998791b5a271b8f3) |
| Build | [53155143567, attempt 1](https://github.com/nxway/nxmd/actions/runs/53155143567/attempts/1), job 164602966301, artifact 18409225022, 7,760,833 bytes |
| ZIP SHA-256 | `97e5fd58749237ef59590fcb3c8ddb4b84de3216eaeffc630d075ce163e1a10b` |
| nxmd.exe SHA-256 | `5a373408a183991dd6ce426a0113d34479f2e71dee8c000b8d645313cdba34e3` |
| Cargo.lock SHA-256, LF | `ed2397610be9673a9e1bf46e16252a2c8554f879d0f80e6ecd771a157705b17b` |

## Dependency results

Based on [the 31 December results](external-drive-checks.md) at [d683db7d](https://github.com/nxway/nxmd/commit/d683db7df7bca157daf66bcbb8ca98324618c8a4), descended from the [reviewed exFAT and icon build](external-drive-independent.md) at [8ebdf636](https://github.com/nxway/nxmd/commit/8ebdf6368c10bfc865d241ad099cdb42b71e9e05). The [only build input change](https://github.com/nxway/nxmd/compare/67aa9421f3d532ddff8a02bee9585383381ff1f7...d32a0bcfa421a0929a910f34998791b5a271b8f3) was the workspace lockfile. No manifest, vendor, application, packaging, workflow or test change. The resolver's unrelated winapi-util edge change was discarded. Locked builds retained its existing windows-sys 0.61.2.

- Windows normal graph, 281 package/version pairs. Updated serde_json 1.0.154 → 1.0.157, url 2.5.8 → 2.5.9, form_urlencoded 1.2.2 → 1.2.3, heapless 0.9.3 → 0.9.4, pin-project-lite 0.2.17 → 0.2.19, and serde, serde_core and serde_derive 1.0.229 → 1.0.230.
- Other targets. Updated zbus 5.19.0 → 5.19.3 and 6.2.1 → 6.12.0, zvariant 5.15.1 → 5.15.2 and required dependencies. [RUSTSEC-2026-0752](https://rustsec.org/advisories/RUSTSEC-2026-0752.html) increased the patch floors after the first audit. The 718-entry lock keeps 698 prior package/version pairs. All 20 newly resolved versions matched official checksums in independent review.
- [Same-database comparison](https://github.com/nxway/nxmd/actions/runs/53155266820/artifacts/18407083825), driver [40ea426a](https://github.com/nxway/nxmd/commit/40ea426aa7a1c817e769a9ae6ea5f47e0f330133). Cargo Audit 0.23.0 with [RustSec bd8e9a53](https://github.com/RustSec/advisory-db/tree/bd8e9a5389d07533b1467deb732f839417655237) reported 11 vulnerability matches across eight IDs before, zero after. Unsoundness warnings went from nine to zero and yanked versions from four to zero. The next database commit added two notices for rootcause, absent here.
- Seven maintenance warnings remain. Windows uses chrono, rustybuzz and ttf-parser. The others concern paste, zbus_names, zvariant and zvariant_derive. Replacement or architectural upgrades are outside this correction. These checks cover known advisories and package identity. They cannot establish freedom from unknown vulnerabilities or past exploitability.

## Package validation

| Evidence | Outcome |
|---|---|
| [Linux](https://github.com/nxway/nxmd/actions/runs/53155266820/job/164603358250) | All five locked invocations passed, 539 passes with overlap and four existing ignores. |
| [Windows](https://github.com/nxway/nxmd/actions/runs/53155143567) | 549 ordinary passes across locked suites and two explicit timing controls. The optional decoration experiment remains inapplicable. All 12 archives across both attempts passed digest and ZIP integrity checks. |
| [Functional continuation](https://github.com/nxway/nxmd/actions/runs/53155143567/job/164610108040) | Successful on the same package. Coverage includes native tables, selection and Unicode clipboard, navigation, Quick Open, Japanese IME, conflict and recovery. Four Find sizes and three vault-search sizes passed on attempt 1. Missing historical baseline permitted the process comparison skip. |
| [Standalone dialogs](https://github.com/nxway/nxmd/actions/runs/53158348297/artifacts/18409571053) | Authenticated the successful run on the identical source SHA and archive. Six callbacks, selection, editing and recovery controls passed. |
| [Mounted exFAT and NTFS](https://github.com/nxway/nxmd/actions/runs/53158394358/artifacts/18408912920) | [3174d091](https://github.com/nxway/nxmd/commit/3174d0915de5efbdaf6c5f681f1e276b480fdc33) repeated the earlier native challenges across 26 launches, including folder creation, Unicode paths, replacement and lock refusals, recovery, clipboard images and portable state. The independent reviewer checked 83 frame hashes and all 26 native icon hashes. |
| [PE and scan](https://github.com/nxway/nxmd/actions/runs/53158535107/artifacts/18409741133) | [9f8d3d12](https://github.com/nxway/nxmd/commit/9f8d3d12cfd2530af833a4a7c4930541d1827015) confirmed unsigned x64, ASLR, high-entropy VA, NX, no executable writable section, no CFG flag. ClamAV 1.5.5 database 28228 scanned all 18 files with zero detections. No signer or Microsoft endorsement is implied. |

The initial [scan job](https://github.com/nxway/nxmd/actions/runs/53158372622/job/164613044803) stopped before scanning because a validation helper still looked for `originalConclusion`. The separate scan verified the successful attempt 2 aggregate and the original attempt 1 package explicitly. The initial workflow retains the failure.

## Recording integrity

Before capture the custodian verified the unchanged recipient through 28 February 2027 00:09:20 UTC and completed a local CMS round trip. Only public material went to CI. The original encrypted archives were retained and rechecked under restricted custody. Both closed recordings passed the existing offline verifier, including both qualifications, matching PML and CSV counts, three registry mutations reconciled per recording, post-exit terminal evidence, positive file writes, saved bytes and no unclassified destinations under the default policy.

| Recording | Qualification rows | Product rows | Exit row | Terminal row |
|---|---:|---:|---:|---:|
| [Default](https://github.com/nxway/nxmd/actions/runs/53155143567/artifacts/18409300546) | 94,755 | 183,889 | 174,878 | 178,471 |
| [Standalone supplement](https://github.com/nxway/nxmd/actions/runs/53156820995/artifacts/18409061513) | 63,257 | 151,645 | 147,959 | 151,632 |

The standalone case checked 10,000 siblings, unpublished and reviewed text, process termination and lease transitions. The results apply to the observed workloads only.

## Retained first-frame failure

[Attempt 1](https://github.com/nxway/nxmd/actions/runs/53155143567/artifacts/18409380046) passed the Unicode clipboard assertion, then failed the immediate first selection screenshot at [line 134](../scripts/windows-selection-smoke.ps1#L134). There were zero qualifying pixels. The exception capture had 7,448. All 12,452 changed pixels were confined to x 307–801, y 153–178. The selection-row crops match the corresponding [EFF-VAL-03](efficiency.md) frames. The later selected row matches the previous exFAT build. No claim of whole-screen equivalence.

The [single failed-jobs-only continuation](https://github.com/nxway/nxmd/actions/runs/53155143567/artifacts/18408602827) passed the original assertion and all subsequent applicable checks. Neither the executable nor the scorer changed. The [paired replay](https://github.com/nxway/nxmd/actions/runs/53158413225), driver [a9dfe66e](https://github.com/nxway/nxmd/commit/a9dfe66e43fb661ce857ff6d4f9bc67744b1c49e), used the existing timing hooks in both launch orders. Eight gestures per build passed first and settled checks. All 32 selection crops matched. Across the 319 supplementary samples no selected-to-unselected reversal occurred. The reviewer observed a supplementary zero-band frame whose capture interval overlapped clipboard observation and the passing first sample. The original timing and capture-versus-presentation attribution remain unresolved. Keep the historical observation and immediate assertion.

## Targeted resource checks

[Native and resource jobs](https://github.com/nxway/nxmd/actions/runs/53158372622) used driver [cd59a7c4](https://github.com/nxway/nxmd/commit/cd59a7c4d07a6c03c41420f4672cb8f589d95091). The ten Windows jobs completed successfully. The separate scanner error and continuation are documented above. Fourteen additional editing and safety controls covered identity, recovery, failed publication, concurrent ownership, workspace transitions and Replace.

The original same-host ABBA runs compared two launches per build, with two warmups and eight timed actions per launch. Prior means 8ebdf63. CPU percentages below refer to one logical core. Sample times include automation and observation costs.

| Median | Prior | SEC-01 |
|---|---:|---:|
| Private commit, MiB | 35.45 | 35.30 |
| Working set, MiB | 47.79 | 47.20 |
| Type, select and verify exact copy, ms | 252.38 | 250.27 |
| Find to highlight, ms | 85.63 | 85.74 |
| Window detected, ms | 189.24 | 232.22 |
| Startup through verified copy, ms | 1,892.93 | 1,671.11 |

The conflicting startup signals prompted [one eight-pair follow-up](https://github.com/nxway/nxmd/actions/runs/53159683630) on fresh profiles. Two ABBA BAAB rounds with the same window and clipboard checks gave 182.68 vs 180.64 ms for window detection and 1,637.74 vs 1,635.04 ms through verified copy. Three of eight paired window deltas and four of eight copy deltas were positive. These observations show no consistent slowdown. The 70 ms poll cannot resolve frame time.

### Idle on mounted exFAT

Three hosted Windows systems ran a focused one-note vault for ten minutes after two minutes of initial settling. Each provided 301 samples at two-second spacing. No process write bytes or changes to note and session timestamps. The final-minute private medians were 34.54, 35.16 and 35.14 MiB. CPU medians were 0.782%, 0% and 0%, within the 1% median gate. Time-weighted means were 1.107%, 0.505% and 0.521%. The higher mean on the first worker persisted across minutes. The runners had different processors. The difference remains unattributed.

### Document retirement

Three exFAT volumes and one NTFS control each exercised 10 warmups and 50 measured Unicode open, edit, save and close cycles. At warm and every tenth close, the process returned to the original vault tab and settled for two minutes. Compare the last minute of each interval. Memory is in MiB. Object deltas are final minus warm.

| Worker | Warm private | Final private | Largest private increase | Δ handles | Δ threads | Δ USER | Δ GDI |
|---|---:|---:|---:|---:|---:|---:|---:|
| [external1](https://github.com/nxway/nxmd/actions/runs/53158372622/job/164613045161) | 41.266 | 42.098 | 0.84 | -6 | -2 | -1 | 0 |
| [external2](https://github.com/nxway/nxmd/actions/runs/53158372622/job/164613045427) | 41.969 | 41.949 | 0.027 | -4 | -1 | 0 | 0 |
| [external3](https://github.com/nxway/nxmd/actions/runs/53158372622/job/164613045223) | 42.133 | 42.211 | 0.078 | -5 | -1 | 0 | 0 |
| [local](https://github.com/nxway/nxmd/actions/runs/53158372622/job/164613045382) | 41.066 | 42.07 | 1.004 | -2 | 0 | 1 | 0 |

No settled measurement crossed the existing F4 thresholds. Largest positive deltas were 1.004 MiB private and one USER object. None of the 24 censuses resolved a file or directory handle in the retired folder. The post-edit settling intervals each recorded 697 process write bytes on exFAT or 769 on NTFS. These counters do not identify their destinations. The zero-write result applies only to the uninterrupted idle controls.

The additional 50-close loop without edits reached +7 handles, +1 thread, +3 USER, unchanged GDI and +7.48 MiB private at its largest sampled deltas. After 90 seconds, private commit was still 6.50 MiB above the start. Two extra font handles and one additional unidentified object remained. Nine censuses found zero resolved handles to the retired folder. Retain the observation without assigning all memory to caching or ruling out slower growth.

## Independent disposition

A separate engineering reviewer returned **PASS** for SEC-01 at `d32a0bcfa421a0929a910f34998791b5a271b8f3`, Windows artifact `18409225022`. The reviewer checked the source and dependency diff, package and notices, authenticated consumers, ZIP contents, both footprint receipts, standalone dialogs, native frames, paired selection and resource controls. This included recalculation of the 24 settled checkpoints from 1,464 raw observations. The first selection miss, separate scanner correction, unavailable historical comparison, seven maintenance notices and higher idle mean remain recorded.

The F4 thresholds and existing holds still apply. Physical removal, live root replacement when exFAT denies the operation, power loss, all-day growth, GPU behavior and displayed icon caching on a personal desktop remain outside this evidence. No release, integration or waiver. Actions links depend on GitHub access and retention.
