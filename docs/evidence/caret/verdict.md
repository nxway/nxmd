# Independent review · Committed caret restoration

**FAIL · P1 · Hold integration.** The Windows Move workflow published a new active tab path that the application could not read. Two independent processes showed the same mismatch. The physical destination and final note bytes were not captured after either timeout. Neither data loss nor a specific underlying cause is established.

## Reviewed target

- Verified ancestry from `d51b2bb42e6d5e7c142ecb58083ae95bffaf204d` to `26ff6047db0dfb137a2e5f9d4935acb84322372a`, tree `cbc6108076f700d237947d6635119ebadf3b8b09`.
- [Windows build and package 16867152251](https://github.com/nxway/nxmd/actions/runs/49514436059/artifacts/16867152251). Checked run and artifact metadata, ZIP digest, 18 entries, CRCs, source stamp, manifest, checksum and x64 PE32+ header. ZIP SHA-256 `e802a5e4b67f394d012d7627a305b65d18870059fc914a4b23ae3237429af111`. EXE SHA-256 `05dcfc1f5407130151b4147c3f47ae36236f60f62bd2bbe0b55334b69c37a3e4`.
- Reviewed v4 decoding and backup ownership, retained v3 placement data, verified root, file and source identity, coalescing, committed and provisional selections, Stage 3 reveal and the B08 close boundary. Independently reran 42 storage and 84 application/navigation tests on Linux. Two opt-in measurements were ignored.
- Six independent GPUI probes passed on a disposable test-only overlay. These covered v3 consent and a saved edit before upgrade, replacement vault with the same hard-linked file, byte-identical session substitution, pending reveal supersession with Find and cancelled IME, stale discard and dirty veto, and invalid or oversized metadata. My initial pending-jump probe assumed an unpainted startup frame and failed on an absent pending request. The final control verifies the actual restored position and starts and interrupts fresh requests within one dispatch. Both receipts remain available.

## Windows controls

[First run 49516401920](https://github.com/nxway/nxmd/actions/runs/49516401920), validation driver `ae2a1f61af4881d23a05d00a94ef5062b0808024`. I checked artifact digests, pinned executable identities, scripts, event streams and saved state.

- Migration 16867665254 passed 24 cases, including nine exact upgrades, three interruptions, 15 rejections and 30 actual older-reader refusals. The parked window and baseline test executables match their referenced production trees.
- Denial 16866103389 and dirty veto 16866602281 passed. Two transient failures preceded publication of byte 8. Both persistent episodes stopped at six failures. Retry published byte 10 and discard retained it. Native restarts copied i, k and k. Two lease conflicts and exact new draft hashes confirmed note protection.
- B13 16866828517 passed with 86,000 files, three sidebar publication observations of 3.5923, 2.2360 and 2.7686 ms, one live catalog at each settled checkpoint and 755, 757 and 758 gross handles. This is a short control.
- Cost 16865114656 used baseline, candidate, candidate, baseline. Session size was 327 versus 975 bytes. Each 20-key candidate burst produced one publication, observed 385 and 305 ms after the burst. Candidate startup through copied glyph took 383 and 372 ms versus 395 and 389 ms. Tab activation through copied glyph took 190 and 188 ms versus 110 and 125 ms. Only the candidate waited for an explicit Visible receipt. These timings include automation and observation costs.
- Positions 16867152586 timed out opening Alpha.md. The switch-completion observation preceded the ready catalog log by 51.84 ms. Move 16867645286 reported “Cannot move note without replacing destination” and timed out. The OS reason remains unknown.

[Second run 49517083205](https://github.com/nxway/nxmd/actions/runs/49517083205), validation driver `9bd6c641d03f1271b71d2bf9560b656af2b22883`.

- Positions 16866972464 passed with explicit destination catalog and paint witnesses. Seven launches, eight copied glyphs (e, X, a, e, e, l, a, Z) and 12 source hashes cover lazy activation, two same-named notes at bytes 4 and 9 in distinct vaults, Unicode byte 12, saved changes, equal-byte replacement, same-size external edit and removal.
- **Move 16866288255 and paired control 16867530714 failed** on candidate PIDs 496 and 7784. The paired baseline succeeded once at the same path length. Before each candidate action Beta.md was present at byte 12 and Moved.md was absent. The native filename field read back the requested 62 UTF-16 code units. After confirmation the logs recorded completion and one ready catalog row. Both interrupted sessions showed active Moved.md with the old Beta.md caret record. Both failure screenshots showed only Alpha.md in Explorer and “Cannot read Moved.md: The system cannot find the file specified. (os error 2)”. The driver stopped before the post-action directory census. The old caret record alone would not prove a defect. The active path and observed read error establish the workflow failure.
- The initial default footprint attempt failed canary qualification before product launch. Receipts 16866088774 and 16866128698 retain the identity record and encrypted capture. This attempt gives no product destination verdict. Any later qualification must stand separately and cannot clear Move.

## Recommended next step

Keep the affected test stopped. Seek a bounded Windows Move investigation and correction. The unchanged helper [src/note_move.rs](https://github.com/nxway/nxmd/blob/26ff6047db0dfb137a2e5f9d4935acb84322372a/src/note_move.rs#L110-L139) uses 20 header bytes plus 124 name bytes in this case, exactly filling 144 allocated bytes without a trailing UTF-16 zero. [Microsoft's FILE_RENAME_INFO documentation](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_rename_info) describes the length as requiring no terminating null but the name as NUL-terminated. Test explicit termination and adjacent path lengths before assigning causality.

Require a post-action raw directory listing, exact UTF-16 names, original open-handle final path, file IDs, byte hashes and native errors on success and failure. Verify the destination matches the original identity and bytes before retargeting the editor or publishing a replacement tab. Preserve no-clobber, source, Undo, recovery and conflict protections. Require successful real restart at the moved caret and fresh independent review on any new executable.
