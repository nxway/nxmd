# Open Vault independent corrective acceptance

**Open Vault Section retention — PASS** on `9c473f5f63c2b1ca4a824c40fbd91e57a16d188e`. **W2 remains under investigation.** No production change was made during this review.

## Subject and scope

Remote main was `08a4182de24df0bf46e21bf09e2decec8b00b8a2` and the audit branch was at evidence record `7d89310516cf0f79fab1b4b8607fa8929e182870` before independent testing. The candidate descends from the accepted persistent-STA change. The evidence record matches its production tree. The independently downloaded shipping ZIP had SHA-256 `9b1b2cfdd5f4423785d4f1ba10995828d1432c6ab0ff03ac6b6ae8ed1267ef67`. Its commit receipt named the candidate, and nxmd.exe hashed to `74793c81e808b9c5b210d3af247eb68dfac699d521558478671df0d4f3df023f`. The control executable came from commit `00c1a07bf666a1c7a60f827564259a11ec1e6a36` and hashed to `4729e49aea2b83dda1e7ed37cc4e0908ce7ef4ed8214249f3b5936cf9a6cc6a5`. [Shipping package](https://github.com/nxway/nxmd/actions/runs/46942505461/artifacts/15638193453) · [Control package](https://github.com/nxway/nxmd/actions/runs/46921412835/artifacts/15631120811)

The only production delta adds four lines in the pinned Windows backend. A single directory-only request sets the Recent Documents suppression flag. The only matching production caller is Open Vault. File-open retains its original mask, Save As has a separate implementation, and picker ownership and session writes are unchanged. The retained native two-owner receipt shows the expected Unicode file-open and Save As paths, folder cancellation and two balanced worker shutdowns. This is source review and earlier native evidence for those other picker modes. [Backend](https://github.com/nxway/nxmd/blob/9c473f5f63c2b1ca4a824c40fbd91e57a16d188e/vendor/gpui-pre-windows/src/platform.rs#L1615) · [Caller](https://github.com/nxway/nxmd/blob/9c473f5f63c2b1ca4a824c40fbd91e57a16d188e/src/ui.rs#L752) · [Two-owner control](https://github.com/nxway/nxmd/actions/runs/46942505454/artifacts/15640422465)

## Fresh shipping controls

Two disposable standard-account NTFS processes used the same field-verified gesture. Each returned the requested vault on all 42 confirmations (two warmup and 40 measured), kept the same tab, bytes and window at equivalent checkpoints, and reopened the retained session. Each cell below gives warmup followed by five checkpoints. Section counts cover independently enumerable anonymous 4 KiB SEC_COMMIT handles. Gross totals include every process handle.

| Package | Anonymous Sections | Common Controls directory handles | Gross median handles |
|---|---|---|---|
| Prior | 2, 10, 18, 26, 34, 42 | 10 throughout | 806, 806, 832, 846, 854, 850 |
| Corrected | 0 throughout | 10 throughout | 804, 804, 828, 828, 828, 811 |

Total enumerable Sections were 39, 48, 56, 64, 72, 80 on the prior package and 37, 38, 38, 38, 38, 38 on the candidate. A stable Windows file-backed mapping accounts for the first-block increment on the candidate. The one-per-confirmation pattern discriminates the two executables. [Prior raw census](https://github.com/nxway/nxmd/actions/runs/46956218210/artifacts/15645538748) · [Corrected raw census](https://github.com/nxway/nxmd/actions/runs/46956218210/artifacts/15647905414)

On freshly allocated, logged-in desktops, the prior package created two vault shortcuts. The saved binary shortcuts each contained the exact UTF-16 fixture path. The corrected package created zero. Both observers then detected an explicitly registered, unique file shortcut. Both shipping packages confirmed the native Unicode address on three selections, preserved the A/B portable recency ordering and deduplication through cancellation and revisiting B, and reopened the correct note bytes and session on two unseeded launches. [Prior shortcuts and events](https://github.com/nxway/nxmd/actions/runs/46955982395/artifacts/15644404525) · [Corrected history and events](https://github.com/nxway/nxmd/actions/runs/46955982395/artifacts/15646616380)
