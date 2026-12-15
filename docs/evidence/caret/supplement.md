# Independent supplement · Exact-package Windows checks

**Overall verdict unchanged · FAIL, P1 Move blocker.** This note supplements the initial review of `26ff6047db0dfb137a2e5f9d4935acb84322372a`. No additional application runs or private-key access were used for this review.

## Default footprint · PASS on the second acquisition only

I verified that [attempt 1](https://github.com/nxway/nxmd/actions/runs/49514436059/attempts/1) retained the failed footprint and aggregate outcomes. Its sanitized receipt records 32,636 rows, zero matches for the three required file canaries and zero required registry canary writes. Identity record 16866088774 confirms the failure occurred before the application workload.

[Attempt 2](https://github.com/nxway/nxmd/actions/runs/49514436059/attempts/2) passed footprint job 152451595457 and aggregate 152452179055. All nine consumer receipts identify the original artifact 16867152251. I rechecked the source, ZIP and executable hashes, capture-archive digests and ZIP integrity. The encrypted archive is 16868975032. I used the sanitized qualification summary for the 58,057 rows, file witnesses of 2/2/2 and one registry witness. I did not independently decrypt the raw capture.

In 16867263973 I verified Process Monitor 4.13, PID 8584, matching image path and executable SHA-256 `05dcfc1f5407130151b4147c3f47ae36236f60f62bd2bbe0b55334b69c37a3e4`, recorded exit, and exact change from `controlled` to `controlledx`. I reran the unchanged destination classifier in memory on the recorded CSV. The 137 PID-scoped operations plus five successful rename destinations yielded 142 classifications. The counts agree with the receipt, including 18 portable and 22 vault payload writes and zero unclassified destinations under the default policy. This is interval-specific evidence only.

## Standalone dialogs · Original failure retained

[Run 49518777559](https://github.com/nxway/nxmd/actions/runs/49518777559) failed in job 152452399236. I verified the digest and source/extraction linkage for artifact 16868271206. The immediate `ReadAllText` check could not find `Z-copy.md`. The later failure screenshot shows the tab and Explorer row for that filename and the log shows a ready three-row catalog. The callback logs completion before performing the requested operation. The driver waits for dialog closure, callback parity, foreground and a fixed delay before reading the destination. A read-before-publication race is plausible, but the original write timing and exact resulting bytes are unproven. This Save Copy check is distinct from the separate Move blocker.

## Standalone dialogs · Separate replay PASS

[Run 49519147666](https://github.com/nxway/nxmd/actions/runs/49519147666) passed job 152453742124. I checked archive 16867763118 (SHA-256 `2aff29ea39a5dcd4803014644fa9d3d6c4b182afefdface8880547ee861b5daf`), its CRCs, release run 49514436059, identical test and executable commits, and the extracted executable digest. The unchanged standalone assertions passed, including the accepted copy payload, editor, images, stabilization, protected recovery, retention and a different Move fixture that rejects an external replacement and retries successfully. This confirms those controls on the archived package. It does not explain the first Save Copy failure or cover the failed 62-code-unit Move case. Integration remains blocked.
