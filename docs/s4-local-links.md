# Local Markdown links and wikilinks

Ctrl+click a link, or put the caret inside its source and press Ctrl+Enter. A plain click still places the caret and a drag selects text. The destination tab receives focus. For example, `[plan](../notes/Work%20plan.md#Next%20steps)` opens a sibling folder’s note at its heading. `[[notes/Work plan#Next steps|go to plan]]` resolves the target before the alias separator. Live Preview retains its existing target-and-alias presentation. `[[#Next steps]]` and `[here](#Next%20steps)` stay in the current document.

- Markdown paths start in the referring note’s directory. Wikilinks with a slash start at the vault root. Use `./Plan` for an explicit root-level wikilink. Parent components are collapsed lexically inside the vault. The resulting target must pass the vault’s filesystem containment check. Use forward slashes.
- A bare wiki name matches an exact filename across the current catalog and open notes. An incomplete catalog, duplicate matching paths, or a missing note produces a status message. Specify a path for duplicate names. Other explicit filenames follow the filesystem’s casing rules. A missing extension means `.md`. Only Markdown notes are supported.
- Literal spaces and Unicode are supported. Percent escapes decode as UTF-8 once. Split the raw target at the first literal hash before decoding. Use `%23` in a filename and `%25` for a literal percent. Heading anchors use trimmed, case-insensitive ATX heading source text and spaces, without slug generation. The first matching heading wins. Triple-backtick fenced lines are skipped.
- An anchor is resolved before tab activation. Open notes supply their committed source, including unsaved edits. A closed target supplies a contained file snapshot. Stage 3 validates the source identity and byte offset, places the caret and handles reveal after compatible layout. A missing heading leaves the current selection and document intact.
- Resolution runs on the explicit gesture. Filesystem latency can delay a cold open. There is no link worker, retained result set or navigation history.

## Candidate verification

Candidate `42a6e469331072709363081e6eaedf261b270cdd` is on `feature/s4-local-links`, based on accepted main `8623ce8c7ab1e4fb44e961c9688b5570f1f05971`. The locked Linux application, storage and editor suites passed 303 tests, with three opt-in tests ignored. Windows release and separate native dialogs passed. The GPUI controls exercised an offscreen CRLF heading, first repeated heading, missing and ambiguous targets, containment, unsaved live heading, exact recovery bytes, Undo and an external disk replacement. Additional tests exercised Ctrl+Enter in both directions, preservation of a multiline selection on failure and cancellation of an outstanding reveal.

On the exact packaged executable, the keyboard probe followed an aliased Unicode wikilink to an offscreen heading and copied its exact source. A Ctrl+click exercised the rendered Markdown link. The probe checked persisted active paths, source hashes and absence of new drafts. After 1, 11 and 21 round trips with the same two tabs open, gross handles were 369 / 369 / 370, threads 14 / 14 / 14, and private bytes 40218624 / 40361984 / 40173568. These are short, single-process samples. Existing F4 investigation thresholds and follow-up conditions remain in force.

Windows ZIP SHA-256 `b212f622e3675ce2c2a3a0b8b58eaca711f96a59888ff3b2d04d62e2e5b0a393`. Executable SHA-256 `005289547bee205cb745ba58b59684be71375930fc96f653a59dffe86caac75a`. [Windows validation](https://github.com/nxway/nxmd/actions/runs/47773267252) · [Package](https://github.com/nxway/nxmd/actions/runs/47773267252/artifacts/16039771864) · [Native dialogs](https://github.com/nxway/nxmd/actions/runs/47776406801)

### Desktop acceptance

Use a disposable vault. Follow a nested relative Markdown link with Ctrl+click, then follow an aliased wikilink with Ctrl+Enter. Check a heading below the fold and an unsaved heading in an existing tab. Try a missing heading and two notes with the same basename. Confirm the status message, original selection and note bytes. Check that plain click and drag remain available for editing.
