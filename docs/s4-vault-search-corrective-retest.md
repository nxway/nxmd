# S4.3 independent correction retest

**S4.3-IA-01 — PASS, closed. Overall S4.3 independent acceptance — PASS.** Candidate `6c8392ea301b51688839f319f80398977f3b4320` is ready for owner desktop acceptance. Rapid activation transfers navigation authority to the latest valid choice. Sequential activation still opens both notes. Owner desktop testing and integration remain separate gates.

## Scope and package

Remote main was `d627616d5f8c33cf2eb52947a66eeef4da0ae986`. The branch history preserves rejected candidate `21b22750295f7e7b4a4d9bd42ee7ce74278fac45`, independent rejection `6546b40960e959991d6b246928e1cffb4fc315f7` and correction submission `860e61f276ec743ce91de53adf9196be86fb8d11`. The submission is a direct documentation-only child of the reviewed candidate. The production correction changes activation ownership in the sidebar, keyboard row selection and explicit document navigation. Scanner, matcher, editor projection, recovery and storage implementations retain their accepted source. [Rejection record](s4-vault-search-independent.md) · [Correction submission](s4-vault-search-activation.md)

| Freshly downloaded Windows x64 artifact | Verified identity |
| --- | --- |
| Release run / artifact | `47679514219` / `16001125329` |
| Build commit | `6c8392ea301b51688839f319f80398977f3b4320` |
| ZIP SHA-256, 6,913,597 bytes | `eb0fc2bcbdf375d310e549097f740b217ac5347484de12517b498aec8430030c` |
| nxmd.exe SHA-256, 17,382,400 bytes | `c90330239b930c6c4fde9f6247e88c19f0581092b3e323ee2bf4d5256a96e5f1` |

The downloaded ZIP matched the GitHub artifact digest. The executable matched the package manifest and had an AMD64 PE header. The commit file, manifest and release run agreed. Each corrected native test checked its extracted executable before launch. The earlier build of the same commit used artifact `15999222908`, ZIP `525b57fb5651d3be21c7b9bd6301ec75b6948d76a01806e7a59d3539827a0de1` and executable `6518276f317f66be0d6c6a538d79c1a6bb377b862bde0999302937f1179f087e`. [Retest package](https://github.com/nxway/nxmd/actions/runs/47679514219/artifacts/16001125329) · [Existing release validation](https://github.com/nxway/nxmd/actions/runs/47679514219) · [Existing exact-package dialog validation](https://github.com/nxway/nxmd/actions/runs/47681857985)

## Original failure and fresh native controls

The GPUI assertion was taken verbatim from the independent rejection patch. It failed again on the rejected implementation with `left/A.md` active when `right/A.md` was expected, and passed unchanged on the corrected implementation. The original packaged mouse drivers were identical across the two test refs. Only workflow configuration and package provenance differed.

| Gesture on hosted Windows | Rejected package, fresh replay | Final package, fresh replay |
| --- | --- | --- |
| Rapid mouse A → B | A active. Persisted tabs were Smoke, A. Original assertion failed. | B active. Persisted tabs were Smoke, B. The two click calls returned 0.360 ms apart. |
| Sequential mouse A → B | A opened first. B then became active. | A opened first. Persisted tabs were Smoke, A, B with active index 2. |
| Rapid Enter, Down, Enter | Outside the negative control | B active at index 1. Only Smoke and B were present. |

The two files shared the basename `План.md`. A was under `A 東京/Notes`, B under `B café/Notes`. Separate mouse and keyboard checks seeded the OS clipboard, extended the selection from the resulting caret and copied exactly `Straße-43 in B café` in all three modes. Each checked the Markdown file hashes and zero recovery drafts. The click interval is the driver’s elapsed time between calls. [Fresh negative control](https://github.com/nxway/nxmd/actions/runs/47687622608) · [Original gestures on the corrected package](https://github.com/nxway/nxmd/actions/runs/47687597685) · [Keyboard, clipboard, persistence and IME](https://github.com/nxway/nxmd/actions/runs/47687691313)

## Ownership under overlap and cancellation

The foreground workspace holds a single disk-verification task. Each explicit activation creates a distinct identity. The sidebar holds only its latest intent. A completing read compares identity after synchronizing search state, then checks the originating document and editor before navigation. A superseded read can start verification of the latest disk target. A live target can complete while the old read drains. The shared navigator retains its source revision, fingerprint, vault and containment checks. [Activation coordinator](https://github.com/nxway/nxmd/blob/6c8392ea301b51688839f319f80398977f3b4320/src/ui/vault_search.rs#L395) · [Explicit document navigation](https://github.com/nxway/nxmd/blob/6c8392ea301b51688839f319f80398977f3b4320/src/ui/navigation.rs#L392)

| Fresh GPUI control | Observed result |
| --- | --- |
| 261 explicit activations across three files, including repeated last activations and two occurrences in the final file | While the executor was held, only the in-flight and latest identities survived. After settling, all retired. Only the final document opened. Its second occurrence owned the caret, visible decoration and editor focus. The clipboard held `Straße newest`, the session contained just that document, and its original CRLF bytes were intact. |
| Physical file opens during the same burst | Linux inotify watched all three disposable files after the scan settled. For the all-readable control, the first, intermediate and final targets recorded **1, 0, 1** opens. Three fresh process repetitions produced the same counts. With the original target removed before its read, its failure could not overwrite the final target’s successful status. |
| Older query ticket delivered after Refresh | The old callback could neither replace a current intent nor clear an explicit Cancel. Focus, caret, decoration, status and session agreed with the newer action. |
| Explicit tab navigation away and back before a read completed | The active editor retained its separately placed caret at byte 204 and its focus. Session bytes stayed identical to the explicit navigation snapshot, and the cancelled status persisted without a stale decoration. |
| Live/disk in either order, invalid latest targets and lifecycle changes | The retained production-path regressions passed. Dirty editor identity, generation, recovery-record bytes, disk bytes and Undo survived. Replaced and deleted latest targets left the query focused with an unavailable status and no fallback. Arrow movement alone, query replacement, Refresh, Cancel, dismissal/reopen and vault replacement retired pending authority. |

The clean candidate’s locked Linux workspace suite passed **300 tests**, with three opt-in benchmarks ignored. A disposable test-only build ran **17 focused tests**. All 17 passed in each of three further processes. Exact source offsets were checked in GPUI, while the shipping executable was observed through native clipboard, painted output and persisted session. The file-open observer measured this isolated Linux workload. It gives no worst-case Windows disk latency bound.

## Preserved behavior and historical observations

- The final-column match painted at **86 px**, equal to the fully visible reference cell. The native hidden-pipe frame showed “Match could not be revealed” and copying returned the exact pipe. The original projection control distinguished a readable table-rule match from the source-only structural pipe. [Painted extent](https://github.com/nxway/nxmd/actions/runs/47687597685/artifacts/16002754944) · [Hidden status](https://github.com/nxway/nxmd/actions/runs/47687597685/artifacts/16004160829)
- Native Japanese IME committed か, cancelled composition and restored the original bytes with Undo in the editor control. Query composition left the underlying note at `Original 選択` and created zero drafts. [Fresh IME receipt](https://github.com/nxway/nxmd/actions/runs/47687691313/artifacts/16003747871)
- The earlier GPUI clipboard assertion read `strasse` from a simulated clipboard while the Windows writer targeted the OS clipboard. The final candidate’s seven-line test-only change pairs the test writer and reader and retains the original expected payload. Fresh packaged tests read the actual OS clipboard. [Historical failed assertion](https://github.com/nxway/nxmd/actions/runs/47677250501/job/146169807898) · [Fresh keyboard receipt](https://github.com/nxway/nxmd/actions/runs/47687691313/artifacts/16004300177)
- Both ordinary-editor screenshots and the unchanged passing replay are retained. The assertion frame contained zero selection-tint pixels in the sampled document region. The later failure frame contained 7,448. The clipboard assertion had already succeeded. These observations establish the order of captures. The original paint timing remains unexplained. [Historical failure frames](https://github.com/nxway/nxmd/actions/runs/47677759480/artifacts/15999709609) · [Same-package passing replay](https://github.com/nxway/nxmd/actions/runs/47679278772)

Hosted Windows and disposable GPUI windows cover the tested input and storage conditions. A blocked OS read may delay the latest disk target. Physical desktop timing, stalled network storage and indefinite native-resource bounds remain outside this retest. Existing F4 monitoring conditions, the historical image-decode observation, the unattributed S4.2 +8 handle step and B12 retain their dispositions.

## Owner desktop check

1. Rapidly click two results with the same basename. Check the last relative path, copy from the caret, and reopen the saved session. Repeat with a pause between clicks and confirm that both tabs open.
2. Repeat with Enter, Down, Enter and with two occurrences in one note. Confirm the selected occurrence owns the caret.
3. Include a dirty note and a removed result. Check that Undo preserves the dirty edit history and that an unavailable final target leaves the current document in place.
