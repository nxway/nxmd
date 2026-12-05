# S4.2 independent acceptance · FAIL

Reviewed on 2026-12-05. S4.2 is blocked. Two reproducible visibility errors affect the accepted interaction contract. The matcher returned the intended source ranges in both cases. Both failures are visible in the packaged Windows application.

## Scope and provenance

Remote main was `5cf243c2bb3708f63bde4ddb2370a2748b17306c`. The authorization commit `bee720c` precedes the implementation. The reviewed candidate was `f89c4feff06779b5c3097eb23c5cafec40d33ae6`. The submission record `a015255f333347dd0ce0057309984cc45952ee91` is its direct child and changes only ROADMAP.md and the implementation report. The acceptance probes live on a separate test branch. All native probes launched the downloaded executable in disposable vaults and portable profiles.

| Verified property | Value |
|---|---|
| Release workflow and artifact | 47524264814 / 15934248569 |
| Downloaded archive SHA-256 | `7ce16f9c31d2d0d7f0278276b750a86d70da68b38cef7e9ead58161bdc950b54` |
| Extracted executable SHA-256 | `dc8f5999c41e52a1e7829255a3777f6e8e6cec4554119a28726db90fd00ec812` |
| Executable identity | PE machine 0x8664, manifest target x86_64-pc-windows-msvc, candidate commit, unsigned |
| Existing exact-SHA validation | Windows release and separate native dialogs both successful |

[Package](https://github.com/nxway/nxmd/actions/runs/47524264814/artifacts/15934248569) · [Candidate release CI](https://github.com/nxway/nxmd/actions/runs/47524264814) · [Candidate dialogs](https://github.com/nxway/nxmd/actions/runs/47524929657)

## Findings and correction gates

**S4.2-IA-01 · P1 · an ordinary table hit can be unreadable after a successful jump.** In a 900 × 680 Windows window with the sidebar open, use the following note. Collapse the selection at the beginning, press Ctrl+F, enter `FindAlpha`, then press Enter. The counter advances to 2 / 2. At the right edge of the table, only one pixel column of amber is visible and the letters are outside the clip. Shift+Enter returns to a readable first hit. The selected word fits comfortably within the viewport.

```markdown
First FindAlpha here.

<!-- table:grid cols=300,300,300 -->
| left | middle | right |
| --- | --- | --- |
| one | two | FindAlpha |
```

In the native far frame the active fill was exactly 26 pixels at x=829, y=271–296. In the first and reverse frames it spanned x=345–424, or 80 pixels across. The GPUI oracle independently moved the identical cell content between the last and first columns. Both receipts were Visible. Their painted widths were 2 and 194 scaled pixels. The table projection publishes a zero-width anchor at most one logical pixel inside the band. Horizontal reveal scrolls that point into the clip and acknowledges it, even when the remaining range is outside. The existing positive-intersection assertion permits this. [Native original-size frames](https://github.com/nxway/nxmd/actions/runs/47527379993/artifacts/15935418148) · [Projection](https://github.com/nxway/nxmd/blob/f89c4feff06779b5c3097eb23c5cafec40d33ae6/vendor/zorite-editor/src/element.rs#L1179-L1197) · [Reveal acknowledgement](https://github.com/nxway/nxmd/blob/f89c4feff06779b5c3097eb23c5cafec40d33ae6/vendor/zorite-editor/src/source_navigation.rs#L260-L272)

Retest a fitting ordinary word from both directions against its painted extent in the same fully visible cell. A wider-than-viewport or multiline hit needs a readable, reachable portion and terminating reveal. Retain the query focus, original selection, valid published layout and exact source bytes.

**S4.2-IA-02 · P2 · the panel can label painted Markdown delimiters “source only”.** Use three lines containing `start`, `**Formatted**` and `end`. With the caret on the first line, search for `**`. Both occurrences count, the first is hidden and the label is correct. Move the document caret to the beginning of the formatted line while Find remains open. The active delimiters appear in amber. The native panel still says “1 / 2 · source only”. The GPUI receipt likewise stayed Unavailable while the active band measured 43 × 52 scaled pixels. The host reuses the last reveal outcome when only projection changes. Its version guard keys on source and query revisions. The label reads the old receipt. [Native before/after frames](https://github.com/nxway/nxmd/actions/runs/47527601808/artifacts/15936400070) · [Version guard](https://github.com/nxway/nxmd/blob/f89c4feff06779b5c3097eb23c5cafec40d33ae6/src/ui/find.rs#L113-L123) · [Status label](https://github.com/nxway/nxmd/blob/f89c4feff06779b5c3097eb23c5cafec40d33ae6/src/ui/find.rs#L229-L246)

Retest hidden → visible → hidden after caret or reveal-state changes with zero source edits. The status should describe current projection. This is a localized error in an explicit S4.2 acceptance requirement.

## Correctness and lifetime evidence

- The fresh locked Linux suite passed **283 tests**, with two separately selectable measurements ignored by default. It exercised the complete workspace keymap, note reload, note move, tab close, vault and image transitions, dirty conflicts, Undo/Redo, projection, clipboard and persistence. The two independent failing assertions are additional tests outside that suite.
- A separate reference scanner constructed a folded string and source-grapheme map, then used successive substring searches. Across **1,220** source/query combinations, counts and every nonoverlapping UTF-8 range agreed with the production streaming matcher. **248,300** interval comparisons exercised the compact start/last-byte indexes, including dense runs and 64-byte block boundaries. Cases included partial folds, Cyrillic, Japanese, accents, combining marks, emoji/ZWJ, flags and CRLF. Matching preserves whole source graphemes, retains accents and performs no canonical normalization. Both implementations use the pinned Unicode tables.
- The host binds asynchronous results to field identity, both committed revisions, vault lifetime, active tab path and editor identity. A fresh production-path test edited the note during one pending scan and closed the panel during the replacement scan. Both cancellation flags were set. After draining work, weak references to both source snapshots and the query entity expired. The panel and pending navigation were gone. Exactly the real edit advanced the tab generation. Painting reuses selection geometry with visible source intervals. Ordinary long wrapped navigation in both directions passed. Hidden separator and image-source controls returned no active ink.
- The exact Windows package passed immediate typing, clipboard, keyboard and mouse stepping, reverse and forward wraparound and Escape with the original selected bytes restored. At 640 × 520 the long absent query showed “No matches” and the separator query showed “1 / 3 · source only”. Hosted Microsoft Japanese IME exercised preedit and commit in Find, preserved note/draft bytes and restored the original selection. Keep the earlier failed Escape assertion and its ordinary-input replay. [Fresh native controls](https://github.com/nxway/nxmd/actions/runs/47526949037) · [Original Escape failure](https://github.com/nxway/nxmd/actions/runs/47522294321) · [Earlier package replay](https://github.com/nxway/nxmd/actions/runs/47524080864)
- A fresh conflict control verified exact autosaved Undo and Redo contents with Find open, found the live-only suffix and excluded the external-only text. Disk contents, editor clipboard and the existing draft hash survived the queries. Native tab switch, Quick Open, image tab, native note move and vault replacement passed in the completed lifetime control. The prior lifetime attempt timed out after selecting the whole note. Its frame shows an amber hit composited with the retained text selection, outside the observer’s single-color predicate. The replay explicitly collapsed that selection for its separate transition check. The original selection restoration assertions were retained in the edge and narrow jobs. [Conflict and retained timeout](https://github.com/nxway/nxmd/actions/runs/47527379993) · [Completed transitions](https://github.com/nxway/nxmd/actions/runs/47527601808)
- The historical pending-image-decode failure remains open as an observation. The unchanged assertion passed in the new locked suite and in the candidate’s Windows suite. Its original timing and cause remain unresolved. [Original job](https://github.com/nxway/nxmd/actions/runs/47400111389/job/145275958913)

[Independent test sources and Windows harness history](https://github.com/nxway/nxmd/tree/9be44b73e55dea7535a8258f7574fb85d7be52ab)

The GPUI reproduction uses the production workspace and editor. Run `cargo test --locked --features navigation-tests --bin nxmd ui::find::tests::ia_ -- --nocapture` in the independent-test checkout. The expected outcome on this candidate is three controls passing and both new visibility assertions failing. The reference scanner runs with `cargo test --release --locked --manifest-path acceptance/s42-oracle/Cargo.toml independent_folded_text_oracle`.

## Performance and resources

Recomputing the four submitted native cells from their individual samples reproduced the submitted medians, nearest-rank p95s and handle counts. Fresh same-package runs used two warmups and 12 samples per timed cell. Query runs from native paste to first observed amber ink. Reveal measures Enter through a readable cell in the timing fixture. Burst includes three query replacements. Results include screen observation. With 12 observations p95 is the sample maximum. Edit and frequent Unicode hit are single observations.

| Mixed note | Query p50 / p95 ms | Reveal p50 / p95 ms | Burst p50 / p95 ms | Edit ms | Frequent hit ms |
|---|---:|---:|---:|---:|---:|
| 10 KiB | 69.2 / 85.1 | 92.3 / 122.2 | 345.5 / 397.7 | 65.0 | 164.7 |
| 4 MiB | 227.5 / 321.0 | 109.8 / 139.1 | 483.7 / 534.1 | 194.6 | 258.6 |

Fresh optimized Linux matcher-only medians in milliseconds, using two warmups and eight timed scans:

| Size | Prose | Mixed Markdown | Tables | Dense |
|---|---:|---:|---:|---:|
| 10 KiB | 0.044 | 0.225 | 0.204 | 0.065 |
| 100 KiB | 0.454 | 2.445 | 2.118 | 0.685 |
| 1 MiB | 4.962 | 25.607 | 23.543 | 7.968 |
| 4 MiB | 23.975 | 110.798 | 93.652 | 30.035 |

**100 KiB handle investigation.** The submitted process moved 369 → 377 → 377 handles from warm baseline to cycles 6 and 12. In the independent control two fresh processes each completed four warm search cycles. One continued for 69 additional open/filter/navigate/dismiss cycles. The other idled. Both were sampled with the panel closed, including a final ten-second settle. Each repeated cycle checked saved bytes. Gross measurements follow. Memory values are MiB.

| Checkpoint | Active handles / threads | Active private / working | Idle handles / threads | Idle private / working |
|---|---:|---:|---:|---:|
| Warm | 369 / 14 | 34.3 / 48.0 | 371 / 15 | 36.1 / 48.2 |
| 15 | 369 / 14 | 36.0 / 48.1 | 371 / 15 | 36.1 / 48.2 |
| 27 | 369 / 14 | 36.0 / 48.1 | 371 / 15 | 36.1 / 48.2 |
| 39 | 369 / 14 | 36.0 / 48.1 | 371 / 13 | 36.1 / 48.3 |
| 51 | 369 / 12 | 35.2 / 48.1 | 371 / 13 | 36.1 / 48.3 |
| 63 | 369 / 12 | 36.0 / 48.1 | 371 / 13 | 36.1 / 48.2 |
| 72 | 369 / 12 | 36.0 / 48.1 | 371 / 13 | 36.0 / 48.1 |
| Final settle | 369 / 12 | 36.0 / 48.1 | 367 / 12 | 36.1 / 48.2 |

The +8 first step did not recur. Repeated searches showed no progressive accumulation in this control; the independent weak-reference checks also verified search-owner retirement. The original eight handles remain individually unattributed. Idle and active processes had different elapsed times. Neither control establishes indefinite bounds or physical display/GPU latency. Retain the F4 investigation threshold and monitoring conditions. [Active raw samples](https://github.com/nxway/nxmd/actions/runs/47526949037/artifacts/15935980521) · [Idle raw samples](https://github.com/nxway/nxmd/actions/runs/47526949037/artifacts/15935278027)

## Owner desktop checklist for the correction

1. Reproduce the final-column example at ordinary and narrow widths. Scroll the table in each direction and repeat forward and backward Find. Read the actual word at each stop.
2. Run the delimiter example. Move the caret into and out of the formatted text while Find is open. Compare the label with what is painted.
3. Select several lines in a disposable note, find using a Japanese or folded query, and press Escape. Verify the restored clipboard selection. Edit, Undo, save and reopen the same note.

Return for independent retest on an identified corrected package before integration. Owner physical-desktop acceptance remains pending.
