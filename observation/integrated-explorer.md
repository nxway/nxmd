# Integrated Explorer footprint

**Default footprint PASS for the measured integrated package.** The original workflow remains failed. The final permitted recording passed after a separate preflight and independent offline verification. No fourth diagnostic recording was requested.

[Source package](https://github.com/nxway/nxmd/actions/runs/49366789550/artifacts/16797954438) at `e61423f8a260535303d30b469e0a33235d1667a9`, Windows x64, unsigned 0.4.0-alpha. ZIP `40f8d7112f88e53628a1ad14dbc0c40a4a73d9e92e3e781127eacf9d0cd11027`, executable `17f998b386ddce45a750fb1d10bc96f00ca86917f57df78df5b52671b3dec69a`. Archive integrity, per-file hashes, package manifest, commit stamp and prelaunch executable hashes agreed. No substitute build or manifest edit.

## Original failed qualification

[Original 49366789550, encrypted artifact 16798229339](https://github.com/nxway/nxmd/actions/runs/49366789550/artifacts/16798229339) SHA-256 `1980e73daa1a8acbf6b8e3494f78e26c1c57edae956c8cfeff7a80eca6ae0b64`. The PML index and full CSV agreed at 3,694 rows. PID 1796 had 40 indexed events, including one BAM registry write. The three file witnesses and registry canary each had zero successful events. Their paths were absent across all PIDs. No writer exit was recorded. The index ended 3.1685478 s before the writer exited. Another 2,832 plausible unindexed headers extend only 68.8878 ms later and none belong to the writer. Thus attribution failed upstream of filtering. The underlying reason for the missing tail is uncertain. This traced workload never launched NXMD.

## Measured continuation

This [separate Windows run 49368787141](https://github.com/nxway/nxmd/actions/runs/49368787141) used [driver dd1aaaa](https://github.com/nxway/nxmd/commit/dd1aaaa36cf5644c5619e5bd3174d1ef81c9015b). The only changes from reviewed `c01e39e5714c6618fed6e2109b900ff61766e96b` were the validation branch trigger and pinned archive. All 19 runner component hashes match those sources after Windows line-ending conversion. Microsoft-signed Process Monitor 4.13 SHA-256 `aa0b10e936feea464348695f8a85a2dcafd2cb3dabd1d47d8a57e7594783b27b` on runner 20261207.335.1. The raw backing-file marker wait protects against stopping immediately after the writer exits. Qualification still requires the closed recording, positive writes, paths, process lifetimes, losses and unmodified portable policy.

The verified [original archive 16796499158](https://github.com/nxway/nxmd/actions/runs/49368787141/artifacts/16796499158) SHA-256 is `719fd0e5f927b8fadb416b47e1f52bd3355c702e003647cad0a78a30eb1645f4`. Its encrypted envelope yielded raw ZIP `2726fb731ebb8487161f3fb0bdc16b813662fc7bcce9735d4aa91a2a595226a7` through authorized custody. Only encrypted all-process originals are shared.

Qualification completed at 19:08:54.1290012 UTC, before continuous recording armed at 19:08:54.1307230 on 2026-12-14. Each of PIDs 4628, 3128 and 3528 generated two successful writes per expected file path, one successful registry witness, correct observed values, complete process bounds and a separate post-exit controller marker. PID 8892 performed the edit, migration and folder change. PID 8244 performed the argument-free restart. Both exited cleanly before the final witness.

| Measurement | Result |
|---|---|
| Prior closed synthetic check | 61,437 indexed rows matching complete CSV |
| Measured recording | 343,653 rows. Contiguous 64,862 through 408,511 ordinary IDs and three unrelated class-5 network IDs. No PID, timestamp or stream gap. |
| Independent raw PML decode | All 40,353 selected lifetime and write-related rows agreed with CSV by PID, operation, result and path. |
| Supplemental ETW | 185 buffers, zero events and buffers lost. File/registry provider counts matched exports at 7,661/2,378 and 4,795/1,894. |
| Native save | `controlled` → `controlledx` in 1.8831 s within the original 12 s. Temp write at row 227,122, flush 227,124, journal/editor rename 227,206, displacement 227,349, publication 227,360. Hidden note stayed byte-identical. |
| Migration | Legacy bytes unchanged until explicit upgrade. Exact 134-byte backup at 235,695, 252-byte initial v2 at 236,064. Native Nested click published 494-byte expanded state at 238,605. |
| Unseeded restart | Three visible rows, one expansion, correct root, verified identity, Trace.md active, unchanged six core fields, byte-identical final session and backup. All five session writes had earlier same-PID writes and flushes before publication. |
| Original policy | 255 mutation-related rows plus 14 additional rename endpoints. 127 portable data, 34 vault, 48 NTFS metadata, 10 registry handle tags, four Windows registry operations, 46 unsuccessful. Positive payloads 45 portable data and 16 vault. Zero unclassified endpoints. |

Both post-exit BAM records remain visible at rows 240,238 and 270,719. These fit existing policy, with no new destination allowance or attribution claim for historical events. The diagnostic tail count in the scorer is bounded at 9,999. A separate complete scan found 3,392 and 11,097 plausible extra headers respectively, all after the measured indexed obligations and none belonging to the actors. Unindexed data is never credited toward a gate. The evidence cannot prove activity outside these captures or clear a different build.

## Offline verification

Verify the archive hashes before using the established private decryption path. Work only in a restricted directory. Preserve the resulting raw.zip next to its extracted files. Run `python observation/replay.py PRIVATE_DIRECTORY ARCHIVE/results` from driver dd1aaaa. The auxiliary `check-mail.py PRIVATE_DIRECTORY` independently decodes PML and ETL with procmon_parser 0.4.0 and dissect.etl 3.14. Run `review-prior.py PATH/qualification` on the earlier default attempt. The public JSON summaries omit unrelated file paths and registry values.

The independent reviewer returned PASS after recomputing the attribution and witness controls, scanning every apparent trailer header, and directly checking all actor process indexes beyond the final indexed event. This receipt is specific to the defined integrated workload.
