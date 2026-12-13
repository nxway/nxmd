# B08 · Session publication only

**Proposed implementation scope · owner approval required.** B08 stays open at P2. This specification concerns the existing portable session file. It authorizes no product change. [Research report](workspace-state-and-session-reliability.md) · [Failure diagnosis](f4-b08-diagnosis.md) · [Corrected interleavings](../lab/workspace/results/retry/independent/README.md)

## Product contract

Restore the latest **successfully published** workspace after restart. A visible tab close or vault change can precede publication. A failed operation must leave the latest desired state available to retry and tell the user which state may reopen. Do not claim a save for an acknowledged older state.

Keep exactly the current representation in `data/profile/session.json` and the existing serializer and reader. The only fields are `vault`, `recent` (ordered), `tabs` (ordered), `active` (index), `sidebar_width` and `sidebar_visible`. Preserve current defaults and path semantics. No durable generation, secondary file, journal, storage migration or session-format change. A crash before publication may restore the previous session. A pending session is not a note checkpoint.

**Current call sites.** At fb2ab66, src/config.rs 26–40 does the read and same-directory tempfile publication. src/ui.rs 151–172, 235–260, 811–854, 890–905, 997–1004, 1222 and 1804–1822 plus src/ui/navigation.rs 459–462 cover close, restore, vault installation, tabs, sidebar, note moves and navigation. The timer that schedules note work does not provide session retry. Reconfirm call sites on the authorized base. S5.2 is still held separately.

## Ownership and ordering

Use one serialized publication owner tied to the existing Portable lease and main workspace lifetime. The installation lock must outlive the writer. Keep only the latest complete immutable desired snapshot, a single in-flight stage, the last published identity and bytes, and at most one scheduled wake. Never capture live editors, document contents, recovery slots or previous vault catalogs in a retry. Preserve existing prompt publication for structural actions. Do not introduce a debounce window for healthy saves under this scope.

- Capture all six fields together after each committed workspace mutation. Allocate a process-local intent generation. Distinguish an identical close request from a new mutation. Replace pending data in place. A vault switch supersedes every older vault state, including active index and recents.
- Give each writer attempt, timer arm and close request a unique identity in the installation epoch. Bind a wake to the latest generation even when its deadline is unchanged. Cancelled timers, duplicate callbacks, prior windows and stale completions must be no-ops.
- Serialize the final ownership check and the filesystem publication. No await or reentrant UI work between them. Keep one writer active through cleanup. If staging goes off-thread, only the current owner can authorize publication. A task may finish staging but cannot independently publish after revocation.
- Complete an older successful replacement into the known on-disk baseline even if a newer request arrived before acknowledgement. Clear pending data only if it is that exact generation. A later write must compare against what actually went to disk.
- At every idle return, unpublished state must either have a live wake or an explicit blocked/conflict decision. During an active write, a newer intent must have a defined successor. Never report retrying with no active writer or timer.

## Failure episode and status

| Transition | Required result |
|---|---|
| Idle or healthy mutation | Request one prompt publication. Mark pending until positive completion. |
| Transient denial | Preserve desired and old baseline. Schedule one bounded delayed retry. Display unsaved workspace and last error. |
| New offer while waiting | Replace snapshot and timer ownership without moving the retry deadline later or replenishing the allowance. |
| New offer while retry staging, before replace | Retire obsolete temp. Preserve the previous error and charge the consumed attempt. Arm the next bounded slot for the latest intent or block visibly on exhaustion. |
| Offer after replace, before completion | Acknowledge only what was replaced. End that denial episode. Preserve the latest snapshot and schedule its own prompt attempt. Clear the resolved error without claiming latest saved. |
| Permanent I/O failure, exhausted budget or cleanup ambiguity | Stop automatic attempts. Retain the newest intent and actionable status. Keep note and recovery errors independently visible. |
| Observed external change or redirect | Refuse overwrite. Preserve foreign bytes or absence. An ordinary Retry must not authorize rebasing onto foreign data. |
| Success for current intent | Advance known baseline, retire timer and pending snapshot, clear prior error, expose saved status. |

Use an installation-local finite attempt cap and elapsed deadline. Count work against the original episode even when the selection changes. Only a confirmed publication or deliberate explicit retry may start a fresh allowance. An expired healthy wake may run on the next serialized turn, never recursively inside the writer. Invalidated work must not create an immediate retry spin. Do not infer a production deadline from the 150 ms debounce, one-second burst cap or four backoff slots in the lab. For a production proposal, measure transient hold duration, wake jitter and UI cost on the packaged executable. Justify and freeze limits before independent retest. Preserve the existing 15-second validation deadline.

**Status must survive incidental UI messages.** Use a distinct workspace warning while outstanding. Suggested copy is “Workspace changes haven’t been saved. Your previous tabs may reopen.” Show retry scheduled versus stopped and distinguish access failure from changed destination. Workspace failure must neither dirty the note nor turn off save, autosave, conflict detection or recovery.

## Destination and external writers

Establish the baseline from the successfully read document and identity at load, including explicit absence. Pin and recheck the expected portable root, profile directory, lock ownership and regular-file identity. Reuse existing containment and reject observed link, reparse, hard-link or directory substitution. Check before staging and again immediately before publication. Compare the complete prior bytes, not just timestamps. Reject deletion of a known file, unexpected creation, changed bytes and same-byte replacement at a different identity. Never treat a read error as missing. Preserve malformed and unsupported input. No silent schema normalization, repair or overwrite of an observed conflict.

Create one exclusive random sibling, write complete bytes and sync. Preserve an expected-absent destination with no-clobber publication where available. Replace only the checked existing target. Retire only a staging entry demonstrably owned by this attempt. Ambiguous success requires re-observation and a protected state. Test lookup failure, identity reuse and directory substitution during cleanup. Never follow a redirected path to delete a foreign file. The lock coordinates NXMD instances only. Checks do not eliminate a noncooperating writer racing the final comparison and replace, guarantee survival of power failure or justify a durability claim beyond the existing store.

## Close transaction

1. Coalesce repeated close gestures. Recheck the live window, composition, dirty documents, pending note saves and recovery vetoes first. Preserve existing dirty-note save refusal. Workspace discard cannot dismiss a note prompt, waive a checkpoint failure or retire a draft.
2. Hold native close while a publication is outstanding or a decision is needed. Avoid blocking the UI loop. Present one dialog per current close transaction. Revalidate the latest six fields and document generations after asynchronous work and immediately before accepting a close. A deliberate user action invalidates any stale prompt or close continuation.
3. **Retry** rechecks ownership, compares prior bytes, and attempts the latest complete state. A persistent permission error keeps the warning and choices. Refuse conflict overwrite even after Retry. **Keep open** is the safe default and Escape action. It cancels the close request while preserving pending state and the Settings preview. **Close without saving workspace** requires explicit confirmation that the old vault/tabs may return. Discard only the still-current session intent after all other vetoes clear and an active writer can no longer publish.
4. Only after an irrevocable accepted decision retire the Settings preview to the effective saved or launch-overridden choice, disconnect the final editor subscriptions, invalidate timers and release the owner after writer retirement. No implicit settings Save. On the S5.2 candidate src/ui.rs currently calls end_settings_preview before best-effort persist. A future vetoable session path must move the retirement to the final accepted branch, never the first close attempt. Preserve both surviving auxiliary windows, unsaved draft fields, focus and explicit Cancel/Save semantics. On a base without Settings, keep that integration check pending.

## Required independent Windows gates

Test the exact locked and packaged candidate in a disposable portable installation. Compare it with the unchanged accepted reference. Preserve executable hash, source stamp, script SHA, timestamps, requested and read-back picker address, foreground identity, visible note via sentinel and exact copy, complete session bytes, source and recovery hashes, leases and unseeded restart PID. Freeze expectations before input. Use a directory notification followed by a short-lived complete snapshot read. Never keep a reader open across publication except the explicit denial fixture. A matching path, stale receipt or rename alone cannot pass.

| Control | Required evidence |
|---|---|
| Writable, transient and persistent NTFS denial | Original tab and switch probes including read/write holders with and without delete sharing. Preserve the first failure. After release converge automatically if allowance remains, otherwise only after explicit Retry. Real restart checks all six fields. |
| Ownership races | Barrier at sync and after replacement on each retry depth, including final slot. A → B → C vault/tab changes, same-deadline stale timer, duplicate completion, reentrant close and unrelated UI status. No late overwrite, obsolete ACK or renewed budget on offer. |
| Repeated close, Retry, Keep open and discard | One prompt, no premature window removal or preview retirement. Persistence failures and repeated gestures cannot discard new state. Vetoed dirty save and recovery safety always take precedence. |
| Concurrent note and Settings activity | Real dirty conflict, denied checkpoint, exact recovered draft, pending IME and note Undo. Unsaved preview and both real auxiliaries survive every veto. Accepted close alone restores saved or overridden colors. No new settings writes. |
| External mutation and fault injection | Create denial, write/flush/replace faults, altered or deleted file, same-byte substitution, redirected root/parent and stale temp cleanup. Verify foreign bytes and prior session independently. |
| Forced exit and restart | Kill at create, buffered write, sync, replacement and before ACK. Observe previous or complete replacement under tested conditions. Never promote orphan temps. Verify lock reacquisition and actual restart without a seed. |

Use deterministic barriers only in disposable tests. Repeat user-visible actions on the shipping binary. Require locked Rust suites, exact-package native dialogs and the default footprint policy. Retain F4 conditions, S5.2 footprint hold and all original negative evidence. No automatic exception, integration, Explorer expansion, window placement, caret or viewport work is part of this package.
