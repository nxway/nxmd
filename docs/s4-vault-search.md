# Vault-wide Search

Press Ctrl+Shift+F or choose Search in the sidebar. Type or paste a literal query. Up and Down select a result. Enter or a click opens its note, moves the source caret to the match, and asks the editor to reveal the matched range. The sidebar stays open. Ctrl+Shift+F refocuses its input. Escape from the field returns to Explorer and focuses the current document. Switching tabs preserves the result list. Opening Quick Open or Find, hiding the sidebar, choosing Explorer, or changing vaults retires the search.

## Search and freshness

Search uses the In-note Find matcher. Unicode default case folding matches Straße with STRASSE. Accents remain significant. There is no normalization. A match covering part of a fold, CRLF or extended grapheme spans the whole original grapheme, once. Matches are nonoverlapping and include hidden Markdown syntax. Snippets show source text. A hit can exist without visible ink. If the editor cannot reveal the range in the current projection, the sidebar reports that outcome.

A query scans one catalog snapshot. Catalog changes and dirty-note revisions supersede earlier work. Refresh also rereads note bodies when an external edit left the directory listing unchanged. Results can become obsolete while displayed. Opening a disk result checks the canonical target and exact-byte fingerprint again on a worker. Dirty notes, including conflicted or deleted-on-disk notes, contribute their committed in-memory content with editor identity and revision. A composing note is skipped and reported until its committed revision becomes available. The query also waits for composition to end. Activation uses the existing document opener, focus rules, range decoration and published-layout receipt.

## Work and bounds

One serial job per workspace holds the catalog's shared per-directory entries. It reads or copies one eligible note at a time. At most one replacement scan plan and one partial publication wait for the UI. Query changes invalidate the old ticket immediately. The next plan waits 80 ms to coalesce typing. An in-progress filesystem call can finish after cancellation. Old tickets cannot publish or navigate. Result activation can independently verify one selected file. Search writes no index, query history, note content or recovery data. Opening a tab uses normal session persistence.

The scanner retains up to 500 result snippets and counts matches beyond that limit. It shows the retained-row count when truncated. Each snippet contains at most 12 preceding, 56 matched and 32 following Unicode scalar values plus a truncation mark. A selected group includes its relative path. Per-note input is limited to 8 MiB and query input for matching to 4 KiB. Invalid UTF-8, unavailable notes and oversized notes contribute to the skipped count. Inaccessible catalog subtrees produce an incomplete-catalog indication. Images, unsupported files, hidden metadata, trash and external targets are excluded. Results are published after at most 64 scanned files or after a file finishes beyond the 32 ms publication interval.

## Desktop acceptance

Use a disposable vault with two notes of the same name in different folders.

1. Search for STRASSE in notes containing Straße. Check each group, relative path, line number and highlighted snippet.
2. Open results with the mouse and keyboard. Check the original source caret and final table column. Search for a hidden delimiter and inspect the reveal status.
3. Edit a note, search for the new text and verify Undo still restores the original. Replace a closed note externally, try its old result, then refresh.
4. Supersede or cancel a large scan, switch vaults and reopen Search. Check that results belong to the current query and vault.
5. Compose Japanese text in the query, copy it and dismiss Search. Check document focus, clipboard and exact note bytes.
