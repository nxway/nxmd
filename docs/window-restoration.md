# Main workspace window contract

## Owner scope and acceptance plan · 2026-12-14

This separate candidate depends on [per-vault Explorer](explorer-restoration.md) at `a0b0a9e` and the revision 149 campaign authorization. The [workspace research](https://github.com/nxway/nxmd/blob/25d9e58b1da7d27f6a48b94bb511deedddf58b1f/docs/workspace-state-and-session-reliability.md) supplies test scenarios. No research or Settings implementation is included.

- One application-wide Windows workspace placement survives vault changes. Store only the normal outer rectangle relative to the monitor work area in 96-DPI units, a bounded display selector and a separate maximize flag. Restore normal bounds first and maximize second. Minimized shutdown retains the last non-minimized intent. Never launch minimized. No modal, recovery, inspection or other auxiliary window writes placement.
- Resolve a current display by Windows device name, falling back to primary. Convert with its current effective DPI, allow negative monitor origins and clamp the full rectangle including the title bar to the current work area. Respect the system minimum tracking size, with a useful restore floor of 480 × 320 logical pixels where space permits. An unavailable display or coordinate API falls back safely to normal launch. Do not copy startup transients into saved bounds.
- New sessions use version 3. Retain the six core values, protected vault object and every Explorer record. Require a top-level `window` key, null for no placement, otherwise exactly `display`, `x`, `y`, `width`, `height`, `maximized`. Reject structurally invalid input without rewriting it. Clamp sensible but obsolete or off-screen geometry. Reject unknown schema versions and duplicate keys. Keep v1 and v2 in their existing modes until explicit confirmation or `--upgrade-session`. Use the same no-clobber migration protocol with a separate exact `session.v2.backup.json` for v2. Never replace the v1 backup. Prove refusal with actual archived readers, including the v2 binary.
- The B08 publisher remains the only writer. Coalesce movement into one latest value with a bounded delay, combine it with the current workspace at publication and sample again on close. A moved or edited workspace invalidates an obsolete close decision. Preserve retry limits, external change checks, warning and explicit close choices, dirty note and recovery vetoes.
- Test geometry independently of native coverage. Require exact-package move, resize, maximize and restore, minimize and close, unseeded restart, vault and folder interleaving, denial, Retry, discard, conflict, recovery and migration checks. Measure publications and input responsiveness. Report physical multi-monitor and DPI limits explicitly. Require locked checks, native Windows validation, this executable's footprint, independent acceptance and validated Explorer integration before dependent integration. No release.

## Candidate and operating limits

[Windows x64 source ed4f700](https://github.com/nxway/nxmd/commit/ed4f700924216b4a1459d912dbbbc6a8b105dc50) · [Unsigned test ZIP 16797631061](https://github.com/nxway/nxmd/actions/runs/49364341770/artifacts/16797631061) · [Focused native validation](window-native.md). Verified the run, archive digest and size, ZIP integrity, manifest, AMD64 PE, executable digest and source stamp independently of the test drivers. The ZIP is the tested archive. Its bundled documentation predates this follow-up guide.

| SHA-256 | Value |
|---|---|
| Archive | `9e5c0655337295df8f6e8db0371e50ff409333387d3558252dd5c6ddbb96eff1` |
| nxmd.exe | `d1eed0b12f93e9dc27fe39bbba0f73eb8dfbf906cdeae33c13d6faab3f427bd1` |

### Placement and publication

The root workspace observes native bounds only after the initial normal placement and optional maximize. A failed native lookup or placement leaves startup under platform control. On a non-tool Windows window, the normal rectangle uses workspace coordinates. The work-area inset affects the available span and is applied once by Windows. Subtract the monitor origin to save the relative offset. Scale to 96-DPI units and back using nearest integer arithmetic, with signed intermediate values. The stored device name is a preference. It does not identify a physical panel permanently. If missing, use the primary monitor. The current work area bounds the result, even if it is smaller than the normal minimum size. Ignore minimized samples and retain the separate maximize flag from the last usable sample.

One latest placement sample feeds the existing 100 ms workspace tick. The publisher keeps the latest complete session and no queue of stale snapshots. Wait for 350 ms of quiet, capped at 2 s from the start of the burst. A tab, vault, sidebar or folder change may flush earlier. Close samples again after protecting dirty tabs and before honoring a prompted decision. Changing the generation makes an old decision unusable. Denied writes retain B08 retry limits. Slow synchronous I/O or a blocked UI thread can delay a tick. The coalescing interval is not a durability guarantee.

On the archived executable the short burst collapsed 37 moves to a single observed rename. The longer, 41-move sequence published twice during motion and once after settling. The final notifications arrived 457 and 534 ms after the last motion. Both sequences had zero subsequent notifications over 2.5 seconds idle. This supports the chosen settlement interval for short gestures and the cap for sustained drags. See [measurements and resource samples](window-native.md#publication-and-interaction-costs) for cadence, actual input observations and sampling limits.

### Format and verification

Version 3 keeps the required vault object even for a no-vault installation. That prevents older six-field readers from loading it. The additional required window field and version check separate it from v2. The presence of a version number alone provides no downgrade guarantee. Rejected sessions remain intact. Migration is explicit and compares the active file and its separately named backup at publication. The older backup is neither an alternate live session nor an automatic rollback. No note bytes, caret, viewport, selection or Undo are added to the session. Noncooperating external writers can still race final checks. Power-loss durability is unverified.

Five locked Linux invocations at the exact candidate completed with 355 passes and four ignored tests across storage and preservation (38 + 11 + 10), navigation (78), editor (140), binary (12) and projection (66). The [independent review](window-independent.md) includes process-interruption barriers and simulated topology. The [native receipts](window-native.md) include real v1 and v2 upgrades, no-overwrite checks, cancellation, 18 actual old-reader refusals, recovery leases, conflict, failed publication, retry and close decisions. Preserve the initial live-lease observer failure separately.

**Physical display gate outstanding.** Native evidence covers one hosted display at 96 DPI, 1024 × 768 with 1024 × 720 usable. Simulated tests cover 96, 120, 144, 168 and 192 DPI, negative origins, work-area changes and clamping. They cannot establish actual cross-monitor handling of WM_DPICHANGED. On a disposable physical two-display desktop with differing DPI, place the normal window on the secondary, verify a cold restart, maximize and close, verify restart and Restore Down, then restart again to check for drift. Include negative origins, unavailable-display fallback and changes to usable area. Record actual normal bounds, work area, DPI, maximization and complete session data. Hold integration until review of this evidence and validated Explorer main. The exact integrated window build would still require its own full validation.

## Release-workflow and resource evidence

All nine applicable jobs in [Windows release 49364341770](https://github.com/nxway/nxmd/actions/runs/49364341770) passed. The performance-branch decoration control did not apply. This includes the native IME profile, table and clipboard checks, real fragment redirects, Find, Search and process comparison. The [default portable gate](https://github.com/nxway/nxmd/actions/runs/49364341770/artifacts/16798331792) exercised its legacy fixture. The [additional closed-recording review](window-footprint.md) verified the v3 paths including the new placement write and restart on this executable. The archived functional driver and acquisition driver were independent of the product source.

Two immediate Find closure series crossed F4 investigation thresholds. [Driver 1230fe8](https://github.com/nxway/nxmd/commit/1230fe8aa518d9cc5587ffa4270fc5b9fa6661a3) pinned the original archive, kept every gesture and extended only those two workloads to 36 cycles. It checked the source hash at each supplemental checkpoint. The original measurements remain separate.

| Fixture | Original handles / threads at cycles 0, 6, 12 | Extended run, start → 12 → 12 + 30 s idle → 36 + 30 s idle |
|---|---|---|
| [10 KiB](https://github.com/nxway/nxmd/actions/runs/49369203313/artifacts/16796274296) | 373/14 → 375/16 → 381/18 | 373/14 → 377/16 → 377/14 → 375/14 |
| [1 MiB](https://github.com/nxway/nxmd/actions/runs/49369203313/artifacts/16796369218) | 373/14 → 379/14 → 385/17 | 373/14 → 377/16 → 377/14 → 373/14 |

The [two follow-ups](https://github.com/nxway/nxmd/actions/runs/49369203313) ended with 35.8 and 39.4 MiB private respectively. No persistent per-cycle escalation was demonstrated in these processes. Initial work, thread and handle ownership is incomplete. Keep the original spikes, historical S4.2 +8, image-decode, EOF, paint and teardown observations, F4 thresholds and long-term monitoring. B13 remains the separate shared large-vault stall. No performance work was resumed.

## Physical follow-up

Use the separate `NXMD-ed4f700-display-kit.zip` (SHA-256 `5bc56c4ecffd55dcbe913f77f340a95f28c717fe21eb6b96cfcee7c2fbb13dbc`) with the unchanged application ZIP named `nxmd-ed4f700-windows-x64-test.zip`. Extract only the kit and follow its README on a physical extended desktop with two differently scaled displays. The script creates an isolated installation, records current display, DPI, workspace geometry and restart receipts, and does not change host display settings. Offline checks on this kit are separate from physical evidence. A reviewer must check the actual output and any unexercised topology conditions.

## Branch reconciliation

The [Explorer main closure](https://github.com/nxway/nxmd/commit/748928160f6d6c7f4bf2d5b7c6f491b39cdd5b18) contains the same production sources, test corpus and packaging logic as the original Explorer dependency. The window branch incorporated only its documentation and evidence since the common ancestor. All files outside documentation and the roadmap match the tested `ed4f700` tree exactly. Use that archived package for the outstanding native check. The reconciliation did not create an accepted integrated window executable.
