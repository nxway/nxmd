# External drive and small Windows icon corrections

Branch `fix/exfat-vault-and-icons`, based on `a2bd9d3408c06f5ee25160c4c84fedb1a4ada4a1`. All storage trials used temporary installations and synthetic notes. Windows storage trials paired a disposable 256 MiB exFAT virtual disk and local NTFS. No physical removable drive or owner data was used.

## Reproduction

The archived [Sprint 7 executable](s7-validation.md#integrated-build) reproduced **Vault changed. Reopen the vault** on Windows Server 2025, build 26100. In Explorer, select a root note, press Shift+Insert, enter `53. Studio Notes` and press Enter. On exFAT the folder was absent and the unrelated note was intact. The same package on NTFS created the folder, saved and renamed a Unicode note, reopened it and refused a duplicate.

- [Native reproduction and matched Win32 probes](https://github.com/nxway/nxmd/actions/runs/52761613908), [artifact 18245337058](https://github.com/nxway/nxmd/actions/runs/52761613908/artifacts/18245337058). The two earlier validation drivers [stopped on a change-list guard](https://github.com/nxway/nxmd/actions/runs/52761299350) and [an obsolete driver variable](https://github.com/nxway/nxmd/actions/runs/52761425038) before executing the application.
- Every exFAT `FileIdInfo` query in that probe returned Windows error 87. Every NTFS query succeeded. With no initial Explorer identity the old UI presented a replacement warning. No unplug was required. [File probes](https://github.com/nxway/nxmd/actions/runs/52761122111) and the paired reproduction also show why comparing a saved index to a post-rename index fails. The original cross-directory trial changed the entry from 356352 to 381024, with the live handle following the destination.

## Safety and scope

- Keep the existing 128-bit file ID path and existing presentation fingerprints on NTFS. Only the observed unsupported information-class error on a verified local exFAT volume selects the alternate path. Check the volume name and serial, directory entry, creation time, attributes and deletion state. Do not treat inability to identify the vault as permission to write.
- A directory entry can move or be reused. Hold a shared witness for the mounted exFAT root and metadata-only witnesses for bound exFAT notes. Compare the live objects with the current names. Follow the verified rename handle through long names and directory moves. Use the previous key solely when transferring the corresponding committed reading position. Continue to refuse an uncertain destination. A modified note without a witness in a verified exFAT vault requires saving a copy and reopening.
- Follow actual stage handles on image import and session publication. For note saves verify the installed object through the existing Windows journal transaction. Release the correct witness before removing a displaced or refused scratch file. No copy/delete fallback, new workspace schema or additional persistent store.
- An exFAT session keeps its witness until the last checked handoff. Windows refuses to replace even a zero-access open target on these volumes. On refusal recheck ownership, exact old bytes and identity before rearming. A missing witness or conflicting replacement cannot silently become the baseline. Keep the existing retry budget, consent, no-clobber backup and external-change checks.
- A noncooperating writer can still race final OS calls. Entry numbers and timestamps alone do not prove identity across disconnects or process restarts. The live checks apply during a mounted lifetime. Close NXMD before ejecting a drive. No power-loss, hot-removal or other filesystem guarantee.
- Small Windows icons at 16, 24 and 32 pixels now use snapped stems, even X arms and visible center gaps. The approved master and the three larger frames are unchanged. The ICO regression failed on the earlier frames. Differing solid pixels on mirrored right arms fell from 3, 4 and 4 to zero. A physical shell can cache an older icon.

## Trials retained

The first correction `5cf10961275102ecaa4e88262220c3b221a7eaab` is superseded. The [first storage probe](https://github.com/nxway/nxmd/actions/runs/52763656911) caught exFAT session publication denial. Its open-child folder move expectation contradicted the existing refusal rule. The [isolation run](https://github.com/nxway/nxmd/actions/runs/52764039284) verified that veto and the allowed move after close, and separated metadata-only, zero-access and closed replacement targets. The first two cases both returned error 5 on both volumes. The closed case succeeded. The rejected upgrade retained the original session and backup.

The [initial package workflow](https://github.com/nxway/nxmd/actions/runs/52763216078) was superseded by the next push and remains cancelled. [Initial native trials](https://github.com/nxway/nxmd/actions/runs/52764488208) include the failed close of the exFAT-hosted installation. Two additional timeouts on both filesystems came from test expectations. The folder move had preserved the submitted forward slash and published both expansion paths. Check the exact components with Windows slash equivalence. The same-name file swap logged a completed catalog refresh without a changed listing. Check the completed scan and latest ready rows, preserving the original file, draft and refusal assertions.

## Candidate

**[Independent PASS](external-drive-independent.md)** · [Small icon comparison](evidence/maintenance/drive-icons.png) · [Restored exFAT note](evidence/maintenance/drive-restart.png)

`8ebdf6368c10bfc865d241ad099cdb42b71e9e05` passed [seven focused Windows storage checks per volume](https://github.com/nxway/nxmd/actions/runs/52764519420). They included 15 successive workspace updates after protected migration, an identical replacement, refusal and explicit Retry, an open-child veto then closed-folder move, no-overwrite checks, repeated verified renames and 20 standalone saves per filesystem. The five locked Linux suites reported 539 passes and four existing ignores. Counts include overlap between the application and navigation suites.

[Windows x64 ZIP](https://github.com/nxway/nxmd/actions/runs/52765037651/artifacts/18246189149) · [Build and validation](https://github.com/nxway/nxmd/actions/runs/52765037651) · [Native drive checks](https://github.com/nxway/nxmd/actions/runs/52766765751) · [Screenshots and test logs](https://github.com/nxway/nxmd/actions/runs/52766765751/artifacts/18247489179)

| Object | SHA-256 |
| --- | --- |
| 7,763,024-byte unsigned development ZIP | `022be2723a39b6b2e366755169376f33a732e21a6f0f56a0045de71d68820211` |
| nxmd.exe | `fea190ca54f56af05c0aae500a5870005f092fc4c88fd298adc5e17d914c1e25` |
| Native drive evidence | `dbcc5098232cd5dfed581610b8bc2414dfbade28d74d36d416ace62be2d10952` |

The isolated driver `322f360b8a7388bef1496c99b90257fff9446ddb` authenticates the ZIP from the candidate's own run, with no product changes. There were 26 launches, 83 screenshots and five deliberate terminations to verify draft survival. The following observations apply to that exact executable.

| Control | Result |
| --- | --- |
| Explorer on both volumes | New Folder, nested Unicode note, exact save, F2, unseeded restart with both tabs and expansion, duplicate refusal and unchanged unrelated note passed. Both long-name renames and moving a closed folder to a different parent passed through restart. |
| Application and profile on exFAT | Portable install, repeated session publication, clean close and unseeded restart passed. |
| Replacement and denial | On exFAT, a swapped file reused the original entry and creation time with identical bytes. The live original followed the displaced path. F2 refused and the unsaved draft survived. Both filesystems preserved competing versions, blocked unsafe close and recovered from controlled sharing denial without abandoned journal files. |
| Root change | NTFS permitted replacement and NXMD refused the new root. Windows refused the exFAT move while the app was live. It succeeded after exit. Live root substitution on exFAT and a distinct short-name alias were unavailable. |
| Image paste | On each filesystem two clipboard pastes, existing image collision, exact Markdown and decoded PNG contents, Undo, Redo and clean shutdown passed. |
| Icons | The PE contains all six expected resources. Windows extracted 12 sizes over light and dark backgrounds. At 96 DPI the window class icon matched the 32-pixel extraction. Physical taskbar appearance at other scales remains unverified. |

The tests use disposable local volumes. For a manual trial, back up the vault and portable data, close all running copies and extract the complete ZIP into a new writable directory. Launch that copy directly and use Open Vault. Preserve the prior installation and its recovery data. Use the hashes above for this development build. The public beta download remains unchanged.

The [Windows aggregate](https://github.com/nxway/nxmd/actions/runs/52765037651/job/163327500569) passed. This includes Windows locked suites, the native editor and table controls, clipboard, Japanese composition and recovery, process comparison, four Find sizes and three vault-search sizes. The existing conditional decoration-control job was skipped. [Standalone native dialogs](https://github.com/nxway/nxmd/actions/runs/52768781072) authenticated the same successful release run. The nine release consumers, standalone footprint and dialog run each authenticated the same ZIP, EXE and source.

The [default footprint](https://github.com/nxway/nxmd/actions/runs/52765037651/job/163322271483) and [standalone file workload](https://github.com/nxway/nxmd/actions/runs/52767201248) passed. Local verification of the encrypted originals matched the indexed and exported counts, with no unindexed target headers or unclassified destinations. Default qualification and product counts were 69,197 and 155,490. The standalone counts were 68,034 and 186,088. These are separate controlled Windows workloads on the same binary. They do not measure all activity on a physical external disk.
