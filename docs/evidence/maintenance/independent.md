# H01 and H02 · independent engineering review

Reviewed `99a23266ffcf6edd2f97f542d8c697059eb1b0ee` from `247a523512712beb998e35721693619284218b16`. The latter differs from integrated v5 `770f35aeaa06ed91183f47f980325ebcde69db28` only in ROADMAP and docs. H01 is `51e865721939e1806f83ed8e15f0b92bbaa226a8`. H02 follows separately. No validation driver belongs in main.

## Why this failed

The old Trash callback removed a tab, selected the survivor, refreshed the catalog and published the session. That is insufficient. `ImageStore::next` only starts queued requests for `active`. The callback skipped both `ImageStore::close` and `Workspace::focus_active`. Even a valid image with a correctly persisted tab could stay queued behind the deleted note's ownership. The original viewer and embedded controls below both reproduced this while responsive and foreground. The same images decoded in the preparatory process, on Close and after the next clean restart. That separates active ownership from broken image bytes or a bad survivor in the session.

I checked the following boundaries in the candidate.

- Both commands now call the same narrow `remove_tab` after their own safety and history work. Ordinary Close retains closing history and caret capture. Confirmed Trash still performs the second save/conflict check and recoverable move before forgetting the trashed history target. A cancelled prompt, save veto or refused filesystem operation never reaches removal.
- Neighbor selection uses the existing index policy. Cancellation compares the active editor entity against the pending jump. Retiring the old image keys and activating the surviving path precede the existing caret restore and publication. Last-tab removal clears image ownership and focuses the workspace. The ordinary Move rebind still navigates to the verified new path.
- A vault generation check by itself misses close/reopen of the same key during a decode. The workspace serializes decodes behind `image_task`. While it is occupied a fresh request can only queue. The new completion check requires that generation and the actual Loading entry before logging, changing image state, status or refreshing the editor. A future parallel decoder would need a per-job owner. The current fix relies on the existing single-task contract.
- I inspected the seven production-command tests, red and green receipts and existing navigation controls. The tests distinguish workspace and editor focus, last-tab history, active v5 tabs, checkpoint bytes and lease visibility, external changes before and during a prompt, blocked trash, and a forced same-key reopen within one update. The original failures are retained.

## Independent packaged controls

[Driver and frozen protocol](https://github.com/nxway/nxmd/tree/7a83a46d1ee331d57f97f76c45886dddfa2b9a67/lab/h01). Each package gets four disposable installations, each with a preparatory UI launch, a fresh process for the cold test and a final unseeded restart. No driver writes a session. The driver validates the archived run, source, Actions artifact digest, manifest, x64 executable and per-launch hash. Only the package pin changes between runs.

Require the expected active note by sentinel-backed clipboard, ready catalog, zero fixture pixels and no decode or unavailable log in the fresh process. Send Ctrl+W or use the real Explorer context menu and labelled native confirmation. Require the exact single surviving tab, original bytes at the ordinary or unique trash path, intact PNG and embedding text, no residual recovery files, successful new PID decode and two colored frames. The original stride-four test requires over 150 matches. My separate full-frame readback counts all pixels at x ≥ 264 and y > 58 within 4 levels per channel of RGB (20, 190, 230). On successful presentation, without pointer reactivation, Ctrl+Shift+L must hide and restore the sidebar in viewer cases or Ctrl+A and Ctrl+C must recover the exact Unicode CRLF survivor in embedded cases. The GPUI controls additionally assert precise focus ownership.

| Cold post-action frame | Viewer Close | Viewer Trash | Embed Close | Embed Trash |
|---|---:|---:|---:|---:|
| [Archived v5 baseline](https://github.com/nxway/nxmd/actions/runs/50627032939) | 16,128 | 0 | 16,079 | 0 |
| [Candidate](https://github.com/nxway/nxmd/actions/runs/50628373813) | 16,128 | 16,128 | 16,079 | 16,079 |

All eight cold preimages measured zero. The two failed baseline arms each had 37 observations with neither a decode nor a marker in the bounded seven-second poll, and no marker in the terminal frame. All eight final restarts showed the expected pixels. On both builds all three byte inventories per arm located exactly one original `ABravo.md`. Its SHA-256 stayed `d4586b12fe988457f078a4cddab16b78fa2c7e08c4270373374af8e81cf71a2c`, under a unique vault trash directory only for confirmed Trash. The PNG and embedded note also matched. The hosted desktops shared image 20261213.340.1 and 1024 × 768 presentation. These native controls establish functionality only. Physical-desktop comfort and timing were outside this test.

[Original failure evidence 17366631502](https://github.com/nxway/nxmd/actions/runs/50627032939/artifacts/17366631502) and [candidate evidence 17366987441](https://github.com/nxway/nxmd/actions/runs/50628373813/artifacts/17366987441) contain the source and artifact pins, event streams, captures and application logs. I verified the artifact digests, driver commits and four distinct cold PIDs per build, and compared the extracted guides with the authenticated package.

## Package and hold review

I checked the extracted original notes. They asserted an earlier public executable's footprint disposition and no automatic publication retry. In [candidate archive 17366414618](https://github.com/nxway/nxmd/actions/runs/50627279635/artifacts/17366414618) the three guides describe this test build. I independently checked ZIP integrity, workflow provenance, source stamp and source links, x64 identity, manifest, executable, local link targets and coverage of the v5 consent and backup path, rollback constraints, bounded retry and close semantics, recovery and verification instructions. The embedded license and redistribution files remain. The regression check compares the extracted guides with generated expectations. The public release notes file and H02's historical reference stay separate.

- ZIP SHA-256 `7e07542b43f7626f2ad3661a2c2a2bcc5155d96942474fedbac43eff446fddd8`
- EXE SHA-256 `7f3d6d0fda960367f9b6a5d0542111385c635050c11c4e18f07458393a920b13`

The changes operate on tab retirement, serialized image delivery and packaged text. No session schema or capture code, storage transaction, viewport placement algorithm, Windows picker, catalog retirement, resource threshold or mandatory acceptance policy changed. Both v5 presentation paths exercise the same existing caret restoration entry after a successful removal. These controls do not establish GDI ownership, exercise a matching historical image or supersede any original failure. VIEWPORT-VAL-02 and dependent integration remain blocked. No exception carries forward.

## Independent verdict · PASS

I reviewed the exact candidate Linux locked results (379 passes, four ignored entries), [Windows release 50627279635](https://github.com/nxway/nxmd/actions/runs/50627279635), all seven new tests in both OS suites, and successful native interaction, process comparison and Japanese IME evidence. All nine Windows package consumer logs match the tested source, artifact and hashes. The public recipient was valid before capture. The default observer qualified with 56,001 rows and positive file and registry canaries. Exact bytes and destination checks passed with no unclassified events for this interval. The private evidence custodian verified the encrypted capture integrity. [Standalone dialogs 50629573601](https://github.com/nxway/nxmd/actions/runs/50629573601) successfully authenticated the same package and rechecked the guides after extraction. The dedicated decoration job and larger-size repeats of the small-fixture-only comparison steps remain inapplicable as specified by CI.

**Independent engineering and native acceptance PASS** for H01 and H02 at `99a23266ffcf6edd2f97f542d8c697059eb1b0ee`. No material deviation or waiver. Eligible for reviewer-only integration after the final ancestry and equivalence check. Closure requires the separate integrated run and authentication of its own package.
