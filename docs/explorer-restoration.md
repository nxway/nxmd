# Per-vault Explorer restoration

> Explorer is CLOSED on main. The contract below remains applicable. The hold and recommendations from revision 148 are historical. See [candidate review](explorer-campaign-review.md) and [independent main verification](explorer-integration-review.md).


## What the upgrade changes

New profiles write the protected format on first publication. A six-field profile keeps legacy behavior until the user [explicitly upgrades](portable.md#remembering-explorer-folders). Paths in the session can reveal local folder names. Store the portable profile and backup accordingly.

The single authoritative file is `data/profile/session.json`. The top level of version 2 requires `version`, `vault`, `recent`, `tabs`, `active`, `sidebar_width` and `sidebar_visible`. The vault field must be an object with `current` (absolute path or null) and `explorer` (an array). Each record contains exactly one canonical absolute `root`, a 64-character lower-case hexadecimal `identity` and an `expanded` list of unique relative directory paths. There is no note content, window position or source offset. This package uses the [workspace study](https://github.com/nxway/nxmd/blob/25d9e58b1da7d27f6a48b94bb511deedddf58b1f/docs/workspace-state-and-session-reliability.md) for scenarios only.

The old reader allows unknown fields. Adding only a marker would permit a destructive rewrite. Instead, the existing typed path field always receives an object, even with no vault. Before implementing migration, [two real Windows readers](https://github.com/nxway/nxmd/actions/runs/49231286441) refused both states. Each showed an invalid map where it expected a path string, then exited 1. Session, note, draft and lease retained their file IDs, timestamps and SHA-256 digests. Both readers opened a legacy control normally. The verification applies to those binaries.

| Reader | Exact source | SHA-256 of nxmd.exe | Populated / empty refusal PIDs |
| --- | --- | --- | --- |
| [v0.4.0-alpha](https://github.com/nxway/nxmd/releases/tag/v0.4.0-alpha) | `e510d16131981ba1e4b456ddcb6e51dac07cf362` | `8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b` | 2844 / 8480 |
| [Integrated B08](https://github.com/nxway/nxmd/actions/runs/49218099605/artifacts/16719693295) | `7bc73a77eb8ac85491798231aef0f7963ece6e83` | `140495fe0e38d47f1f73b45aa857fb465407b98a72d2b01c6e31bb5af7030354` | 2004 / 1992 |

## Bounds and publication

- The reader checks length and limits actual reads to 8 MiB plus one sentinel byte. This provides room for large existing tab and recent lists and the explicit envelope while keeping repeat comparison reads finite. It accepts known legacy omissions with their original defaults. Typed decoding of original bytes rejects escaped duplicates, unknown keys and invalid types. Protected records require named objects and exactly version 2. Invalid, unsupported or oversized input stops startup before publication.
- Optional metadata has a separate 512 KiB compact JSON limit, one sixteenth of the input ceiling. 8,192 path slots allow roughly 64 serialized bytes each at maximum density and bound the work of resolving many very short names. At most 32 vaults allow over three ten-vault recent lists without unbounded growth. These are admission limits for this implementation. The complete pretty-printed file must still fit. No least-recent eviction or shortening of core arrays on upgrade. The existing ten-entry policy for ordinary vault switching remains. A refused folder change is temporary. A missing record keeps default expansion, whereas an explicit empty array records collapse.
- The [B08 publisher](b08-publication.md) owns the full desired session, latest generation, retry episode, conflict checks and close decision. An upgrade requires a saved legacy preimage. It stages, syncs and checks the original bytes, then publishes a no-clobber `session.v1.backup.json` in the same profile. Exact existing evidence can be reused after interruption. The final session stage rechecks the backup, original session, directory and instance ownership and generation. Only a verified session replacement acknowledges a generation. The backup never drives automatic restoration.
- A cooperating instance is excluded by the existing lease. Other writers can still race final checks. These tests cover interrupted processes, without proving power-loss durability. Staging and publication are synchronous and can stall on unusually slow storage.

## Catalog and identity

The root must still resolve to the same canonical directory. The stored fingerprint hashes volume, filesystem object ID and birth time. On Windows this feature uses local drive identities. It grants no filesystem authority. State follows neither relocation to another pathname nor substitution at the original one. Filesystems without a verifiable identity may have temporary expansion only.

Each installation of a vault retires the prior catalog and clears transient expansion and pending paths. Restoration consumes saved paths once from compatible ready snapshots. A click removes its path from pending before toggling, even if a second click reverses the first. A collapsed parent stops tree traversal without clearing the child preference. Incomplete scans cannot prune. A ready error-free scan must also have a root and a missing path confirmed component by component before pruning. Unreadable, filtered and redirected entries alone do not establish deletion. Restoring a tree does not invoke document navigation or create editors, checkpoints or leases.

## Candidate and validation hold · 2026-12-14

**Independent engineering PASS. Focused native functional PASS. Footprint UNVERIFIED. Overall acceptance FAIL. Integration BLOCKED.** The [independent review](explorer-independent.md) covers the exact source and native receipts. Accepted main remains `5f1c18e18b6849b4d101412f15b25f4d24bd438f`. Scope was recorded first at `b89805a0d035157d201bde067311583415907e1a`.

| Identity | Value |
| --- | --- |
| Candidate | [a0b0a9e6b902d672546faaeaddd55431db723081](https://github.com/nxway/nxmd/commit/a0b0a9e6b902d672546faaeaddd55431db723081) |
| [Windows x64 test package](https://github.com/nxway/nxmd/actions/runs/49233302846/artifacts/16726132275) | Artifact 16726132275, unsigned. Version metadata remains 0.4.0-alpha. This is an unpublished feature build. |
| ZIP SHA-256 | `075e78e66abfabfbbe8db788862f30f041054d2c0340d15f34734f5c0973f45b` |
| nxmd.exe SHA-256 | `211675450418a62be1264993c5e4cb20a6d106bd19fb9b065cecae9cdcee50f0` |

### Verification ledger

1. **Locked suites.** Linux Cargo 1.99.1 ran 55 storage, preservation and integration tests with `--no-default-features`, 75 with `--features navigation-tests --bin nxmd`, 140 vendored editor library, nine default binary and 66 editor projection tests. All 345 executions passed. Four ignored benchmark executions remained ignored. Subprocess tests killed the publisher after backup sync, after backup publication, after replacement-stage sync and after replacement. These are instrumented barriers in tests. No production fault switch was added.
2. **[Windows build and checks](https://github.com/nxway/nxmd/actions/runs/49233302846).** 60 filesystem and preservation, ten binary, 66 projection, 140 editor and 71 navigation test executions passed. Packaging, portable relocation, import and split-permission recovery refusal passed. Four Find and three Vault Search jobs succeeded. The build job failed on the default footprint qualification described below.
3. **[Archived executable](https://github.com/nxway/nxmd/actions/runs/49234511169).** Validation-only commit `c0953dd9f724294faba90e8cee41283d0b43492e` checked ZIP and executable hashes, manifest and commit. The [standalone native dialog job](https://github.com/nxway/nxmd/actions/runs/49234511169/job/151466041767) passed, including extraction, native callbacks, conflict protection and recovery. The [eight migration cases](https://github.com/nxway/nxmd/actions/runs/49234511169/job/151466042303) covered populated and no-vault originals, escaped duplicates, unsupported input, malformed and oversized data, a preexisting different backup and a killed upgrade after backup publication with replacement denied. Retry retained the same backup. Both old readers refused all three actual upgraded outputs, with stable session, backup, note, draft and lease fingerprints. Neither driver nor reader repaired the session.
4. **Vault and publication controls.** Matching Parent/Child trees stayed independent through A → B → A and unseeded restarts. Two toggles during transient denial published the latest complete state. A forced exit after publication retained that state. Explicit empty B, absent records, hidden child intent, denied listing then restored access, confirmed absence, root replacement and relocation passed. In both persistent denial cases six failed attempts stopped. Keep open plus a later toggle left that count at six. Retry closed on successful latest publication. Discard left the previous session intact. Dirty conflicts and a denied draft checkpoint vetoed close, both live lease probes returned NTFS lock violation 33 and the original external note bytes survived. After release the latest draft was published.
5. **Retained incomplete observations.** [The original upgrade click](https://github.com/nxway/nxmd/actions/runs/49234511169/job/151466042164) hit the 28 px status bar at client height minus 20. The native prompt timed out. The original 32,000-file scan verified two pre-ready clicks but its third catalog completed 11.0362 ms before the next vault confirmation. Neither observation establishes the missing behavior. The first workflow remains failed.
6. **[Focused supplement](https://github.com/nxway/nxmd/actions/runs/49234835714).** Validation-only `9d6da4bc25814ce0ea3086c7adee5be2a101a636` targeted the middle of the actual 38 px footer above the status bar. Cancel retained the original session. Upgrade preserved its exact preimage, and the next process restored the expanded parent. A bounded 86,000-file scan recorded two clicks while unready, then the intended tree. PID 5492 switched away during the third catalog's partial state. Only the fourth epoch published a ready tree after that switch. Deterministic GPUI probes separately delivered old callbacks. The original executable and timeouts remained unchanged.

### Measured cost

On a disposable Windows Server 2025 runner, the [comparison](https://github.com/nxway/nxmd/actions/runs/49234511169/job/151466042265) ran the accepted B08 binary, candidate twice, then B08 again. Each fresh installation used the same 1,002-note vault, twelve expand and collapse pairs and five seconds of final idle. Startup ends at a foreground window, without waiting for the complete catalog. The two launches per version cannot establish a startup improvement. Toggle figures pool 48 actions per binary, including first use, with nearest-rank p95.

| Measure | Integrated B08 | Explorer candidate |
| --- | ---: | ---: |
| Window startup, both samples (ms) | 158.16, 188.45 | 112.25, 116.43 |
| Internal toggle median / p95 / max (ms) | 0.008 / 0.019 / 0.038 | 2.458 / 2.693 / 3.109 |
| Native click through log observation median / p95 / max (ms) | 0.659 / 1.799 / 6.844 | 3.021 / 3.325 / 3.787 |
| Settled private commit, both processes (MiB) | 37.66, 38.39 | 37.71, 38.35 |
| Start → idle gross handles, respective processes | 357 → 358, 353 → 358 | 357 → 358, 353 → 358 |

The original internal timer covered tree rebuild. The new one includes identity checks, rebuild and synchronous session publication. Click-to-log includes dispatch and observation overhead. Neither measures completed screen presentation. All processes settled at 14 threads, 20 USER and 52 GDI objects. The largest initial-to-idle steps were +5 handles, +2 USER and zero threads or GDI. Short windows cannot establish a long-term bound. Preserve F4 monitoring. The 86,000-file timing fixture recorded 4.159 s and 4.788 s from logged picker completion to the next small tree's ready log. These are unattributed intervals with no matching baseline at this size. They merit caution for large vaults and do not establish a regression. Existing native teardown errors remain recorded.

### Outstanding decision

[Build 151462096877](https://github.com/nxway/nxmd/actions/runs/49233302846/job/151462096877) failed at `scripts/footprint/qualify.ps1:53` at 07:21:45 UTC with “Raw capture did not establish every required canary write”. The composite predicate checks capture count parity, positive writes, all three file destinations and a registry write. The public error does not isolate a particular missing condition. Qualification at line 31 of `windows-portable-trace.ps1` precedes the traced product launch at line 40. [Encrypted raw capture](https://github.com/nxway/nxmd/actions/runs/49233302846/artifacts/16726352634) and [identity and portable results](https://github.com/nxway/nxmd/actions/runs/49233302846/artifacts/16725194718) are preserved.

No destination clearance or product storage fault follows from this failure. No grant from B08, PERF-02 or the prerelease transfers. The downstream build steps for responsive tables, filtering and matcher measurements, Quick Open, links, live fragments, native smoke, selection, comparison metrics and Japanese IME were skipped. The separate dialog and search jobs cover only their own assertions.

Keep the candidate off main. Request an owner decision on a bounded, qualified interactive Windows verification of this same archive and completion of the skipped checks, or continued deferral. Preserve every original assertion. Require new independent review of the missing results before integration and validation of any subsequent main build with its own executable identity and footprint. S5.2 remains blocked, its 476 primary and 24 supplemental observations remain intact, B08 remains closed and PERF-03 remains deferred.
