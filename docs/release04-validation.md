# v0.4.0-alpha · Release decision

**CONDITIONAL PASS — owner-accepted, portable footprint verification deferred.**

On 12 December 2026 the owner authorized integration and prerelease publication of [artifact 16565860012](https://github.com/nxway/nxmd/actions/runs/48864761607/artifacts/16565860012) from `e510d16131981ba1e4b456ddcb6e51dac07cf362` after reviewing [revision 137](https://github.com/nxway/nxmd/commit/cbbe4ce2dfe42e93e763372384e9d78809a4e053). The authorization covers only nxmd.exe SHA-256 `8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b`. All completed functional, storage, recovery, native and memory results stand.

**Portable footprint UNVERIFIED.** The observer failed before the traced workload. The failure neither demonstrates a storage regression nor establishes complete filesystem and registry destination compliance. An interactive VM is unavailable. Verification remains deferred pending separately authorized capture on a suitable Windows desktop. No additional observer campaign is authorized. The original workflow remains failed. The default gate still applies to every future executable. No PERF-02 waiver carries forward.

## Publication verification

[GitHub prerelease](https://github.com/nxway/nxmd/releases/tag/v0.4.0-alpha) published 2026-12-12 at 11:54:09 UTC. Main fast-forwarded to `446bbcf2268011a243391baf192a89ec789ba003`, retaining the validation history. The annotated tag object `ce0288affac4b16c598269488fe4d571040d971b` resolves to the build commit `e510d16131981ba1e4b456ddcb6e51dac07cf362`. Only Markdown documentation differs between the source and integrated tree.

Direct upload authentication failed before either asset was attached. The [isolated staging job](https://github.com/nxway/nxmd/actions/runs/48971060491) verified the draft, tag, artifact and hashes and attached the unchanged archived ZIP and checksum file. Its workflow is outside main. The automatic [tag push run](https://github.com/nxway/nxmd/actions/runs/48970938953) was cancelled before footprint testing. It provided no release evidence. No rebuilt executable was used.

Both public assets were downloaded without credentials. The [ZIP](https://github.com/nxway/nxmd/releases/download/v0.4.0-alpha/nxmd-v0.4.0-alpha-windows-x64.zip) exactly matched the archived bytes and passed integrity checks on all 18 members. The x64 PE, package.json, source stamp, version, executable hash and notice files were checked. [SHA256SUMS.txt](https://github.com/nxway/nxmd/releases/download/v0.4.0-alpha/SHA256SUMS.txt) exactly matched both digests. Its own SHA-256 is `d63cf5adcc3b4664c2f7c17225349f194896d27bbb31ba739ba69f0eecf1e666`. The two prior prereleases retained their asset IDs, sizes and digests.

## Historical validation and holds

**HOLD · 11 December 2026.** The owner authorized separate validation and a private desktop kit. No integration or publication. The [original release job](https://github.com/nxway/nxmd/actions/runs/48864761607/job/150264919773) remains failed. The desktop footprint is UNVERIFIED. The [single replacement pair](#single-formatted-replay) completed the memory gate. The original failed reference is retained below.

## Identity and method

- Source `e510d16131981ba1e4b456ddcb6e51dac07cf362` from accepted main `8d2c176cdfd0835c8361f6fad31bf1759844c664`. [Original hold](https://github.com/nxway/nxmd/commit/e755ada2e198fca39972121fa3990f85a07dbf7a) and [artifact 16565860012](https://github.com/nxway/nxmd/actions/runs/48864761607/artifacts/16565860012).
- ZIP SHA-256 `221555e9acf7d23bbdc7318b830f6be3653fb891b1197b4fc0c76191bc28d542`. Unsigned x64 nxmd.exe SHA-256 `8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b`.
- [Validation-only workflow](https://github.com/nxway/nxmd/blob/1836236f42354daa22dc315f94d540ce81ff1ce7/.github/workflows/windows.yml) authenticated the original run, archive, source stamp, manifest, executable and disposable launch copies. The standalone job used a fresh extraction. The history job used the [original S4.5 driver](https://github.com/nxway/nxmd/commit/ac0d27fae2396b30c7ce80233e60be9d1c5fc6ae). The two skipped Cargo measurements compiled only test harnesses. No rebuilt application ran. No validation-only workflow belongs on main.

## Functional results

[Continuation 48868887118](https://github.com/nxway/nxmd/actions/runs/48868887118) passed all four jobs. The original locked results remain 316 distinct Linux tests and 326 Windows test executions. Physical owner testing remains deferred.

| Control | Result |
|---|---|
| [Native smoke](https://github.com/nxway/nxmd/actions/runs/48868887118/artifacts/16567142255) | PASS. Editing, image operations, startup, shutdown and process comparison completed. |
| Responsive tables and selection | PASS. Seven table fixtures including span, RTL and overflow. LF/CRLF drag in both directions, spaces, wrapping, cut and Unicode clipboard. |
| Quick Open | PASS at 250, 1,000 and 10,000 files. |
| Local links | PASS. Mouse, keyboard and both redirected fragment controls. |
| [History](https://github.com/nxway/nxmd/actions/runs/48868887118/artifacts/16565742575) | PASS. Toolbar, 16 keyboard round trips, Forward truncation and same-note headings. Draft and source hashes preserved. Gross handles 370 / 371 / 371 and threads 14 / 14 / 14 at rounds 1 / 8 / 16. Short observation only. |
| Native Japanese IME | PASS. Hosted composition, cancellation, single commit, Undo, query fields, close and crash recovery. |
| Save, Undo/Redo and crash recovery | PASS. Exact BOM/CRLF/YAML reopen, failed-save protection, three forced terminations, two draft generations, restore and independent copy. |
| [Standalone dialogs](https://github.com/nxway/nxmd/actions/runs/48868887118/artifacts/16566399129) | PASS. Unrelated working directory, portable restart state, all six callbacks, accepted targets, cancellations and original bytes. |
| [Optimized test harnesses](https://github.com/nxway/nxmd/actions/runs/48868887118/job/150279674305) | PASS. Catalog filtering and Find matcher. |

## Original controlled memory gates

[Paired workflow 48868643634](https://github.com/nxway/nxmd/actions/runs/48868643634) **FAIL**. The unchanged [scorer](https://github.com/nxway/nxmd/blob/2216b96b363f0413b21e5a7716a02085c4a0ea5d/scripts/paired/score.py) produced the identical [result](https://github.com/nxway/nxmd/actions/runs/48868643634/artifacts/16566369276) locally from all three hash-verified raw archives. Reference was integrated PERF-01 `33e1bc8fd4ed5d5b91b1ddfbca8f83bbcd198cb5`, artifact 16204512557. The second lane ran the release first. Measurements are sampled private commit in MiB on the original verified fixtures at 1024 × 768. No incomplete launch contributes to a paired verdict.

| Measurement | Release lanes 1 / 2 / 3 | Decision |
|---|---|---|
| 4 MiB plain whole-process peak | 168.23 / 176.08 / 167.88 | PASS each ≤220 and ≤260 |
| 4 MiB formatted whole-process peak | 176.99 / 177.70 / 175.86 | PASS each ≤220 and ≤260 |
| 100 KiB plain increase above neutral | 8.28 / 9.11 / 8.46 | PASS each ≤32 |
| Paired plain savings | 44.29 / 40.74 / 52.27 | PASS median 44.29 ≥20 |
| Paired formatted savings | incomplete / 39.21 / 46.99 | INCOMPLETE. Three pairs required. |
| [Earlier tagged allocation checks](https://github.com/nxway/nxmd/actions/runs/48864948607) | 125.60 plain / 123.95 formatted | PASS each ≤145 and ≤180. Separate instrumented builds. |

**Reference-only observation · acceptance impact unresolved.** In [lane 1](https://github.com/nxway/nxmd/actions/runs/48868643634/artifacts/16567569613), open the original formatted fixture, complete three exact edit/autosave/Undo cycles, copy all, close, wait through the 120-second sample and switch to the disposable alternate vault. The PERF-01 process was responding at the 15-second `switch persisted` timeout. The clipboard held the requested alternate path. Both the screenshot and session showed the runner's Documents directory. Original source SHA-256 was intact. One of three formatted references failed, zero of three release processes failed. This does not identify a cause, establish B08 or demonstrate a release regression. Preserve the failure. A complete matched reference and candidate pair with the original vault assertion is still needed for a three-pair decision. [Lane 2](https://github.com/nxway/nxmd/actions/runs/48868643634/artifacts/16567089017) · [Lane 3](https://github.com/nxway/nxmd/actions/runs/48868643634/artifacts/16567826783)

## Original private desktop route (superseded)

[Kit and instructions](https://github.com/nxway/nxmd/tree/86373a690f233970ce50bce677ed03feff3153cc/scripts/release04-desktop) · kit SHA-256 `a43110784305ddf81994413cb4db784ecb42b86e832e0d3d1db84b9dcc0911b9`. The private handoff includes the unchanged inner ZIP. Use a disposable interactive VM. Microsoft Process Monitor 4.13 must be separately acquired and verified. The current Microsoft ZIP supplied 4.21 in the preparation environment and the archive mirror returned HTTP 503. Supply the pinned tool locally if needed. No alternate version qualifies automatically.

The kit requires a separate qualification, then an uninterrupted capture with before and after file and registry witnesses, process exit, exact source checks, full exports, both rename endpoints, positive data and vault writes and supplemental ETW records. Preserve the private raw directory. Share the reviewed summary first. Offline analysis passed 15 synthetic controls, rejected the original 43,921-event failed preflight and checked the marker reader against a prior capture. PowerShell syntax and C# compilation were checked on Linux. No Windows kit execution or hosted observer retry was performed. No footprint waiver transfers. F4 monitoring, historical failures, PERF-03 deferral, production suspension and backlog remain unchanged.

## Single formatted replay

**Memory PASS. Release HOLD.** The owner authorized one complete replacement pair for the formatted 4 MiB comparison and a desktop kit update. No other workload was repeated. [Run 48885602237](https://github.com/nxway/nxmd/actions/runs/48885602237) at `7bc11ddbf91864a723d9795af85e1bf047e853c7` changed workflow selection only relative to the original lab. It ran the unchanged archived PERF-01 and release packages at 1024 x 768. No rebuild. [Replacement receipt](https://github.com/nxway/nxmd/actions/runs/48885602237/artifacts/16572919266) and [combined score](https://github.com/nxway/nxmd/actions/runs/48885602237/artifacts/16572979237).

The three driver manifests matched byte for byte. The formatted fixture SHA-256 was `2465c3c18783311b3e4ec292bc6727f5dfed08144c9c0b4a2037779e8e83b76e` on all six scored launches. The same deadlines, source and clipboard checks, durable edit/Undo cycles, close and vault replacement assertions applied. Neither member of the original incomplete lane 1 enters this comparison. The previous failure and its unresolved cause stand.

| Complete pair | PERF-01 private peak MiB | Release private peak MiB | Reduction MiB |
|---|---:|---:|---:|
| Replacement 1 | 222.48 | 177.04 | 45.44 |
| Original 2 | 216.91 | 177.70 | 39.21 |
| Original 3 | 222.84 | 175.86 | 46.99 |

All three release peaks met the 220 and 260 MiB ceilings. Median paired savings were 45.44 MiB against a 20 MiB minimum. The unchanged scorer produced identical JSON locally from digest-checked artifacts. No failures, paired investigations or retirement triggers occurred in this score. The earlier plain, ordinary and instrumented measurements stand. Private evidence bundle SHA-256 `e7615a2a3d11c1a469987a8bd4fe92ea34cfd99297f669dbee1ca16d8ea68cc1`.

### Private desktop kit for Microsoft Process Monitor 4.21

This [updated verifier](https://github.com/nxway/nxmd/tree/956a5764c2e96fc93809da3a72cca1daab9ddbbf/scripts/release04-desktop) supersedes the earlier 4.13 handoff. Outer kit SHA-256 `c8816c8ef61a1290cf4155b348cf496827ac4ad757143ec304757a0e04331b2e`. The inner release ZIP is unchanged. The kit retrieves [Process Monitor directly from Microsoft](https://download.sysinternals.com/files/ProcessMonitor.zip) or takes an unchanged copy of that ZIP alongside Run.cmd. No mirrored fallback. [Windows Authenticode receipt](https://github.com/nxway/nxmd/actions/runs/48885602237/artifacts/16574198449) verified Sysinternals Procmon 4.21, Microsoft Corporation, status Valid. The kit rechecks the signature, certificate thumbprint, version and hashes before use.

- Microsoft ZIP SHA-256 `f4156a80f127f65d40decdcedc7c50720f7bdbc9f81dce34e3a2f8d9737b561f`.
- Procmon64.exe SHA-256 `29d4969de9fe274c1b89147612ecf7cf1df5e5ee3cb54daad6641fa9a64ff54f`.

**Offline validation only.** Linux PowerShell compiled the helper, parsed the extracted scripts and passed 27 synthetic cases. The PML v9 x64 index and seven-column quoted UTF-8 CSV reconciled on five archived traces (38,957 / 43,921 / 62,383 / 65,140 / 135,718 events). The last archive included two out-of-order offsets. Physical record positions are checked for overlap independently of event order. Its product PID yielded 21 data and 22 vault writes, with zero unclassified destinations. It lacked the new surrounding witnesses and could not qualify. The 4.2 zero-event capture and the release's incomplete 43,921-event qualification were rejected.

**Footprint UNVERIFIED.** Only static Microsoft file verification ran on hosted Windows. No 4.21 capture was executed. Its export and backing-file compatibility must be established locally before nxmd runs. The analyzer checks the binary index independently and relies on the complete Procmon CSV for event semantics. Unsupported formats or missing evidence stop qualification.

In a clean interactive Windows x64 VM follow README.txt and run Run.cmd elevated. Require separate qualification, then a continuous workload capture with ordered file, registry and cross-directory rename witnesses before launch and after clean exit. Require exact autosave and final bytes, positive writes under data and vault, attributed mutations including rename endpoints and registry operations, and supplementary PID-scoped ETW. Retain the private raw directory and return the reviewed summary first. No hosted observer retry, transferred exception, integration, or publication.
