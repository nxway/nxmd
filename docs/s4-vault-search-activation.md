# S4.3-IA-01 correction submission

**Status: BLOCKED pending fresh independent acceptance.** The candidate for retest is `6c8392ea301b51688839f319f80398977f3b4320`. Its history includes the independent rejection record `6546b40960e959991d6b246928e1cffb4fc315f7` on the feature branch. Accepted main is `d627616d5f8c33cf2eb52947a66eeef4da0ae986`.

## Original failure and correction

On rejected candidate `21b22750295f7e7b4a4d9bd42ee7ce74278fac45`, the result handler returned early whenever a disk verification occupied the workspace. It discarded a newer valid activation before recording the requested row. The first result could then move focus, place the caret and save the wrong active tab.

Before production edits, the unchanged independent GPUI assertion again expected `right/A.md` and got `left/A.md`. The unmodified independent Windows driver replayed the two original gestures on the rejected executable. Rapid clicks left `A 東京/Notes/План.md` active. Clicking the same two rows serially opened `B café/Notes/План.md`. The original failure and fresh negative replay remain available. [Original rejection](s4-vault-search-independent.md) · [Original Windows receipts](https://github.com/nxway/nxmd/actions/runs/47675392176) · [Pre-correction Windows replay](https://github.com/nxway/nxmd/actions/runs/47676707128)

The sidebar now owns one outstanding activation. Each click or Enter on a valid result creates a distinct identity, including repeat activation of the same row. The workspace holds at most one activation-related disk read. One newer intent can wait for that read and any further activation replaces it. A committed live result can consume its intent immediately. Starting a newer activation retires the earlier projected-range reveal. An older read can finish, but only the owner can focus a tab, move the caret, persist the session, update the decoration or report a verification outcome.

The row belongs to the current query's append-only result list. Query replacement, Refresh, Cancel, dismissal and vault replacement retire the intent. Explicit document navigation also retires it, including a tab switch away and back. Moving the list selection cancels a pending check and leaves activation to Enter. Source revisions, exact-byte fingerprints, contained paths and the shared projection still use the existing navigation checks. [Activation coordinator](https://github.com/nxway/nxmd/blob/6c8392ea301b51688839f319f80398977f3b4320/src/ui/vault_search.rs#L393) · [Focused tests](https://github.com/nxway/nxmd/blob/6c8392ea301b51688839f319f80398977f3b4320/src/ui/vault_search/tests/activation.rs)

The production correction is commit `91cfce65483bf3fa0038d59aaaadd1026d9aed04`. Its first Windows GPUI run reached the correct path, source caret, focus and persisted tab but failed the next assertion by reading the previous query, `strasse`, from the simulated clipboard. On Windows the editor's default Copy writer uses the OS clipboard directly. The GPUI test reader uses a separate in-memory clipboard. The final candidate changes only that test's writer so the reader and writer use the same test clipboard. The original expected payload is retained. The packaged gesture controls read the OS clipboard. [Initial Windows assertion](https://github.com/nxway/nxmd/actions/runs/47677250501/job/146169807898)

## Regression evidence

| Control | Observed outcome |
| --- | --- |
| Unmodified independent assertion | Red on the rejected candidate and green on the correction. |
| A → B → C, repeated activation, and two occurrences in one note | Only the intended tab was created and persisted. The caret matched the original byte offset, editor focus and clipboard agreed, and source bytes and dirty generation were preserved. Weak references confirmed the intermediate token retired before the first read completed and the final tokens retired afterward. |
| Arrow keys and Enter | Changing rows alone cancelled the pending navigation. The following explicit Enter activated the selected result. |
| Disk → dirty live and dirty live → disk | The latest request owned the tab, caret and full-range reveal. Dirty generation, editor identity, recovery record and original disk bytes survived. Undo restored the original live text. |
| Latest target replaced or removed | The unavailable result retained query focus, with zero open tabs, zero new session entries and no fallback to the first result. |
| Query, Refresh, Cancel, dismiss/reopen, vault and tab changes | Pending replacements and read tasks retired. Navigating away and back could not revive the old result. |
| Locked Linux suite | 300 passed, zero failed, three opt-in benchmarks ignored. All six focused tests passed in each of 12 additional test processes. |

## Windows package for independent retest

| Package identity | Verified value |
| --- | --- |
| Source commit | `6c8392ea301b51688839f319f80398977f3b4320` |
| Windows x64 release run / artifact | `47679514219` / `16001125329` |
| ZIP SHA-256 | `eb0fc2bcbdf375d310e549097f740b217ac5347484de12517b498aec8430030c` |
| nxmd.exe SHA-256 | `c90330239b930c6c4fde9f6247e88c19f0581092b3e323ee2bf4d5256a96e5f1` |

The downloaded ZIP is 6,913,597 bytes. Its ZIP checksum matched GitHub’s artifact digest. The extracted 17,382,400-byte executable is an unsigned AMD64 PE. Both the package manifest and commit file name the submitted SHA. Rebuilding the same commit produced a different executable hash, so each package has its own native receipts. [Download the retest artifact](https://github.com/nxway/nxmd/actions/runs/47679514219/artifacts/16001125329)

All nine Windows release jobs passed on the submitted commit. The locked Windows GPUI suites passed 139 editor tests and 52 host tests. The release ran the packaged 250-, 1,000- and 10,000-file Vault Search controls and all four In-note Find sizes. Native Japanese IME confirmed cancel, commit, Undo and crash recovery. Query composition in Quick Open, Find and Vault Search preserved the underlying note. The separate native dialog workflow checked the source identity and executable hash, then passed its fresh-extraction, selection, clipboard, dialog and session checks. [Windows x64 release](https://github.com/nxway/nxmd/actions/runs/47679514219) · [Native dialogs](https://github.com/nxway/nxmd/actions/runs/47681857985) · [Windows smoke and IME receipts](https://github.com/nxway/nxmd/actions/runs/47679514219/artifacts/16001345685)

On this rebuilt package the unmodified original driver recorded the second click returning 0.453 ms after the first. Only the starting tab and B were present, with B active. The serial control opened A then B. The table word painted at 86 px in both cells and the hidden pipe copied exactly. The release's additional paired, serial and keyboard controls each copied `Straße-43 in B café`, verified original note hashes and observed zero drafts. [Original gesture replay on this package](https://github.com/nxway/nxmd/actions/runs/47680561620) · [Native keyboard, clipboard and persistence receipts](https://github.com/nxway/nxmd/actions/runs/47679514219/artifacts/16001211261)

## First build and preserved controls

The original independent Windows gesture scripts ran against the ZIP built from the final candidate. All four replay jobs verified the source and executable hash. Rapid A → B clicks left only Smoke.md and B open, with B active. The serial control retained Smoke.md, A and B, with B active. The paired click calls returned 0.27 ms apart. This measures the test driver's timing on hosted Windows. The fitting table word painted at 86 px in both the reference and overflowing final cells. The hidden structural pipe remained unpainted, and copying at its validated caret returned the exact pipe. [Exact-package replay](https://github.com/nxway/nxmd/actions/runs/47678557368) · [Paired receipt](https://github.com/nxway/nxmd/actions/runs/47678557368/artifacts/15999363557) · [Serial receipt](https://github.com/nxway/nxmd/actions/runs/47678557368/artifacts/16000240659)

| Package identity | Verified value |
| --- | --- |
| Windows x64 release run / artifact | `47677759480` / `15999222908` |
| Build commit | `6c8392ea301b51688839f319f80398977f3b4320` |
| ZIP SHA-256 | `525b57fb5651d3be21c7b9bd6301ec75b6948d76a01806e7a59d3539827a0de1` |
| nxmd.exe SHA-256 | `6518276f317f66be0d6c6a538d79c1a6bb377b862bde0999302937f1179f087e` |

This first ZIP contained 6,913,596 bytes. The extracted 17,382,400-byte executable has the AMD64 PE machine identifier. Package manifest, commit file, downloaded hash and GitHub artifact digest agreed. This is an unsigned test package. [Package](https://github.com/nxway/nxmd/actions/runs/47677759480/artifacts/15999222908)

The retained release run on this first package passed the Windows editor and host navigation suites, all four In-note Find jobs and all three Vault Search jobs. The 250-file native job included rapid mouse, sequential mouse and keyboard activation. Every mode copied the exact OS clipboard payload `Straße-43 in B café`, verified original note hashes and recorded zero recovery drafts. Rapid mouse and keyboard left only Smoke.md and B open, with active index 1. The serial control kept Smoke.md, A and B, with active index 2. [Native receipts](https://github.com/nxway/nxmd/actions/runs/47677759480/artifacts/16000655508)

The broader release run on this package failed its ordinary-editor selection screenshot assertion. The exact Unicode clipboard check passed first. The screenshot sampled for the assertion had zero selection bands. The subsequent failure screenshot showed the band spanning x=307–681, with glyph ink spanning x=308–673 on the same line. This establishes that the selection had painted by the second capture. The delay between clipboard publication and visible paint was not instrumented. The unchanged native GUI and dialog assertions subsequently passed on this exact executable, including the original selection check. Both screenshots and both workflow outcomes are retained. [First Windows build job](https://github.com/nxway/nxmd/actions/runs/47677759480/job/146171434208) · [Failure frames](https://github.com/nxway/nxmd/actions/runs/47677759480/artifacts/15999709609) · [Same-package dialog replay](https://github.com/nxway/nxmd/actions/runs/47679278772)

## Desktop retest

1. Put the same word in two notes with identical basenames under different directories. Activate them rapidly, then sequentially. Check the final relative path, copy from the caret and reopen the saved session.
2. Repeat with Down and Enter, with three result activations, and with two occurrences in a single note. Check which occurrence owns the caret.
3. Include a dirty tab and an externally replaced result. Check that the dirty edit can be undone and that a rejected last result leaves the active document in place.

One blocking filesystem call can delay the newest disk result. The correction bounds queued work and navigation authority. Hosted NTFS and GPUI test windows do not measure physical desktop frequency or worst-case network-storage latency. S4.3-IA-01 remains open for independent retest. Existing F4 monitoring conditions, the historical image-decode observation, the unattributed S4.2 +8 handle step and B12 retain their dispositions.
