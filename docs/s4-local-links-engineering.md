# S4.4 independent engineering acceptance

**FAIL · S4.4-IA-01 · P2 · blocks integration.** Reviewed production commit `42a6e469331072709363081e6eaedf261b270cdd`. The branch through desktop record `f121410029a0449dc5fa55dd72920d74a29af95b` differs only in the roadmap and local-links documentation. The accepted main baseline is `8623ce8c7ab1e4fb44e961c9688b5570f1f05971`.

## Same-document navigation can switch documents

1. Open a note with `[[#Here]]` and a heading named Here. Verify Ctrl+Enter reaches its heading.
2. While the editor remains open, rename its parent directory and put an NTFS junction at the old name pointing to a different directory in the same disposable vault. That directory has another same-named note with its own Here heading.
3. Append distinguishable text to the original live editor and wait for its recovery checkpoint. Return to the link and press Ctrl+Enter.
4. The Windows package opened a second tab. The persisted active path became `Targets/Smoke.md`. Select All and Copy returned the alternate file's text. The original and alternate disk contents survived and the original draft digest remained identical. Subsequent keyboard actions would target the wrong note. [Exact-package Windows reproduction](https://github.com/nxway/nxmd/actions/runs/47801848065)

An independent Linux GPUI test also compared editor entities. With the original directory moved and its old name missing, the fragment stayed in the live editor and reached the correct offset. With a symlink at the old directory name, the same request opened a second editor. This requires neither a concurrent timing race nor a vault escape.

The resolver turns an empty filename into the origin pathname, canonicalizes it on disk, then looks for an editor at the resulting path. Stage 3 receives the alternate identity and correctly navigates to it. Resolve fragment-only links against the originating live editor’s committed text and live revision token. Submit that token to the existing Stage 3 jump and reveal operation. Preserve containment for named file targets. Retest both Markdown and wiki fragments with a moved, missing or redirected path, dirty live edits, absent headings, correct caret and selection, tab identity, recovery and session state. [Resolver at the reviewed SHA](https://github.com/nxway/nxmd/blob/42a6e469331072709363081e6eaedf261b270cdd/src/ui/navigation/local_links.rs#L76-L145)

## Other evidence and limits

- Fresh locked Linux suites passed 303 tests, with three opt-in tests ignored. Existing controls covered ambiguity, repeated headings, percent-encoded Unicode paths, an outside-vault alias, failed activation, source bytes, conflict, Undo and recovery. The resolver uses the catalog for bare names, splits fragments before UTF-8 percent decoding, finds the first matching heading and delegates revision validation and geometry to Stage 3.
- Both accepted native checklist receipts retain their PASS. They checked packaged Ctrl+click and Ctrl+Enter, a nested relative link, a dirty offscreen heading, failure messages, exact selection, bytes and checkpoint preservation. [Desktop run one](https://github.com/nxway/nxmd/actions/runs/47786149869) · [Desktop run two](https://github.com/nxway/nxmd/actions/runs/47786487269)
- Rechecked artifact 16039771864. ZIP SHA-256 `b212f622e3675ce2c2a3a0b8b58eaca711f96a59888ff3b2d04d62e2e5b0a393`, executable SHA-256 `005289547bee205cb745ba58b59684be71375930fc96f653a59dffe86caac75a`. The fresh junction driver verified the extracted executable and source stamp. [Release validation](https://github.com/nxway/nxmd/actions/runs/47773267252) · [Native dialogs](https://github.com/nxway/nxmd/actions/runs/47776406801)
- Repeated-activation measurements on the candidate used two tabs. At 1, 11 and 21 round trips the process had 369, 369 and 370 handles, 14 threads throughout and 40,218,624, 40,361,984 and 40,173,568 private bytes. Resolution runs synchronously per gesture. Slow cold filesystem reads remain a responsiveness limitation. These short observations establish no indefinite resource bound.
- The previous session access denial is consistent with the known B08 failed-publication limitation. Its original denying handle and cause remain unknown. The new finding independently persisted the wrong navigation successfully. [Historical denied publication](https://github.com/nxway/nxmd/actions/runs/47785907947)
- Physical testing is deferred. Discoverability, status-line prominence and physical pointer comfort remain subjective follow-ups. The completed functional desktop checklist stands.
