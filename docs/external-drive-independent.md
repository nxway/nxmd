# Independent review of the external-drive and Windows icon fix

**Independent verdict — PASS** for the exact development candidate below. My review found no remaining blocker for the scoped corrections. No integration, publication or waiver.

- Baseline `a2bd9d3408c06f5ee25160c4c84fedb1a4ada4a1`, reviewed source `8ebdf6368c10bfc865d241ad099cdb42b71e9e05`.
- Windows x64 [run 52765037651, artifact 18246189149](https://github.com/nxway/nxmd/actions/runs/52765037651/artifacts/18246189149). I verified the ZIP structure, CRCs, source manifest and unsigned AMD64 PE against the retained archive.
- ZIP SHA-256 `022be2723a39b6b2e366755169376f33a732e21a6f0f56a0045de71d68820211`
- EXE SHA-256 `fea190ca54f56af05c0aae500a5870005f092fc4c88fd298adc5e17d914c1e25`

## Reproduction and correction

[The original Sprint 7 package](https://github.com/nxway/nxmd/actions/runs/52761613908) reproduced the warning on a mounted exFAT VHD. I verified the original image, file evidence and matching NTFS control. Windows returned error 87 for all 53 exFAT FileIdInfo requests and succeeded on all 53 NTFS requests. The missing initial identity previously looked like a changed vault. I reviewed the diff including the local exFAT restriction, volume and deletion checks, per-object witnesses, current entry at verified rename, original-key retirement, stage publication and close/error handling. A cross-parent move changed an exFAT entry from 356352 to 381024 on both the live and named handles.

The first fix `5cf1096` failed publication. Keeping an open target through Windows replacement caused error 5. The final change releases the session witness at the checked handoff, rearming only against matching original bytes and identity on refusal. A modified note lacking its witness on a verified exFAT mount is refused. I retain the failed publication and two earlier validation errors. The reviewed driver checks exact folder components with Windows slash equivalence and requires a completed refresh plus the current ready listing for a same-name swap. A listing that remained identical did not emit another UI revision.

## Independent challenges

I authored the challenge controls separately. [Windows driver 322f360](https://github.com/nxway/nxmd/actions/runs/52766765751/artifacts/18247489179) ran the exact package on disposable exFAT and NTFS. I checked the identity, operation and state receipts for 26 launches, validated all 83 frame hashes and visually checked representative native frames. New Folder, Unicode notes, long renames, duplicate refusal, nested folder moves and expansion, clean restarts, exFAT-hosted portable state, clipboard images, Undo and Redo preserved the expected bytes and state.

- On exFAT I displaced the live source to another folder and substituted identical bytes at the same path with the same creation time. The replacement even reused the same volume, entry and timestamp tuple. The live original now had a different entry. NXMD refused Move, kept both files untouched, vetoed the dirty close and preserved an exact recovery draft through forced exit.
- On both volumes a locked target remained intact, a later Save succeeded after release, and a replaced standalone file was protected after two saves and a restart. NTFS live vault replacement triggered the expected veto. Windows denied the exFAT root rename until exit, so an application response to successful live root replacement on that volume remains unobserved.
- All six PE icon payloads match the ICO. The larger three were unchanged. At 16, 24 and 32 px the upper/lower right-arm intensity differences fell from 295, 514 and 715 to 12, 24 and 32 in my raster comparison. Native extraction and the GPUI class icon matched at 32 px.

## Validation

Five local locked invocations reported 539 passed and four existing ignores, including overlap. [Windows storage trials](https://github.com/nxway/nxmd/actions/runs/52764519420) passed seven checks on each volume. The [Windows aggregate](https://github.com/nxway/nxmd/actions/runs/52765037651) passed. I verified all 11 release artifact digests and archive CRCs, all nine release consumer bindings, both additional package consumers and the [standalone dialog archive](https://github.com/nxway/nxmd/actions/runs/52768781072). This includes Japanese IME, clipboard and selection, tables, links, Quick Open, Find, Vault Search, recovery, Move, process comparison and all six dialog callbacks. The optional decoration experiment was skipped. No skipped required gate was counted as a pass.

The [default footprint](https://github.com/nxway/nxmd/actions/runs/52765037651) passed my independent checks with 155,490 indexed rows, exit at 147,558 and terminal at 149,710. [Supplemental capture](https://github.com/nxway/nxmd/actions/runs/52767201248) passed my destination, identity and lifecycle checks with 186,088 indexed rows, exit at 177,513 and terminal at 181,589. Both recordings have PML/CSV parity, three ETW-matched registry writes, exact saved bytes, indexed post-exit witnesses and no unclassified destinations under the existing policy. I checked the retained encrypted-archive hashes and re-scored closed-recording and write receipts. Private key use remained with the custodian. The supplemental standalone control included 10,000 siblings.

## Limits

Windows Server 2025 at 96 DPI, virtual exFAT storage and local NTFS. No physical removable drive, unplug, power-loss, persistent shell cache or distinct 8.3 alias test. A noncooperating writer can still race final OS operations. Entry numbers and creation times do not prove global identity across disconnects or restarts. Protected footprint checks concern their recorded workloads. Existing holds remain in force.
