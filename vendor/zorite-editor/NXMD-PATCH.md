Based on zorite-editor 0.11.3 from crates.io (MIT; LICENSE retained).
Local change: normalize_loaded returns source unchanged. Upstream normalizes
words-attached $$ fences on load, which violates nxmd source preservation.
Review this patch and upstream normalization behavior before upgrading.

Sprint 1 image integration (nxmd):
- `image_embed.rs` recognizes standalone PNG/JPEG/GIF/WebP `![[path]]` images
  without allocating or modifying their source. `image_row` also reuses this
  recognition for list-item images. Non-image embeds retain upstream behavior.
- Image widgets reuse the existing block-image provider, projection and source
  mapping. Wiki-image source is shown on caret/selection, and resize grips are
  disabled so the upstream Markdown width writer cannot rewrite wiki syntax.
- `refresh_images` invalidates presentation after asynchronous loading without
  changing content or undo history.
- Parser regression tests include the exact pure source module in
  `tests/images.rs`; native GUI checks cover raster painting and source undo.
- Inline (mixed-prose) wiki embeds and `|width` sizing are not implemented.

Sprint 2 Live Preview:
- Ordered list projection starts at the first source ordinal at each nesting
  level; nesting keeps decimal markers and the original period/parenthesis.
  Clipboard copy preserves source ordinals rather than renumbering them.
- Formatting markers reveal on the active construct or selection. Active
  formatting uses source-grapheme deletion instead of rich-text marker deletion.
- Triple asterisks project combined bold/italic; inline code uses the mono font.
- The root editor_projection test target compiles the exact vendored scanner
  and its regression suite, without enabling GPUI's separate test platform.
- Table cells share inline-only projected text, styled runs and byte maps for
  measurement, paint, pointer hits, caret placement and row height. Caches are
  bounded and account for selection, caret reveal, font size and viewport width.
- Column sizing uses measured preferred and longest-word widths. Flexible columns
  share available width; genuinely wide tables retain horizontal scrolling. Both
  edge gutters reserve room for controls. Wrapped alignment is shared by paint
  and caret/hit geometry; vertical movement visits wrapped cell lines and never
  lands inside a UTF-8 character.
- Nested asterisk delimiters match runs while skipping escaped punctuation and
  inline code. Arrow navigation determines active syntax from current source,
  avoiding stale-map skips when multiple events arrive before a frame.
- Windows editor smoke tests exercise actual keyboard/clipboard input, source
  edits, undo/redo, tab selection retention and table edits after window resizing.

F3 caches intrinsic table text widths separately from viewport allocation. Published rows share the allocated widths and padding for paint, caret, selection and hit testing. Captured divider gestures persist explicit widths through the editor’s committed replacement path.

### S5 document appearance

`EditorState::set_appearance` accepts the host's validated document settings.
The host sets the maximum width and horizontal padding on the document wrapper.
The editor inherits the default font and size and retains its original 1.45
line-height multiplier. Overrides apply to the existing editor entity. A
change retires stale geometry without editing the source or requesting a scroll.
After Save, the host may request bounded following for a caret that was
already visible and still owns focus. Cancel restores the prior offset.

Paragraph and heading spacing add logical pixels after a nonempty prose line
or top-level heading when another source line follows. Soft wraps, blank
lines, lists, quotes, code, grids and rendered widgets keep their own padding.
Measurement and paint share the resulting row tops. Table hits, wrapped
navigation and IME use the painted line height. A saved v5 view includes
custom appearance in its geometry check. Defaults preserve the prior key.

## Sprint 6 · writing and contextual editing

- Keep source marker ranges addressable through projection. Preserve literal
  code, list item prefixes, line endings and committed input during Enter,
  indentation, selection and Undo. See `writing_tests.rs`.
- `blocks.rs` plans source moves for both keyboard and grip actions.
  `editor_menu.rs` and `table_menu.rs` use contextual targets. Retest
  painted hit regions including clipped grids when updating the editor.
- `addresses.rs` shares link recognition across hit testing and keys.
  Only the application can hand an explicit web action to the OS.
- On Windows, Cut waits for successful native clipboard transfer. Simulated
  GPUI dispatch uses the deterministic platform's own isolated clipboard.
  Verify both paths, including native source bytes and Undo.
- Keep the existing source-navigation contract on resize. Preserve
  presentation-only animated image refresh, selection replacement on valid
  paste and the host's stale paste checks. See [the guide](../../docs/s6.md).

## Reversible editor history

Retain S6's coalescing, caret and selection policies and 256-transaction
limit. Local history exchanges exact UTF-8 ranges. Keep the provisional IME
snapshot separate. Any new source mutation must record its exact range,
reset both stacks or materialize adjacent history first. Retest formatting
while composing, recovery, Undo/Redo direction, coalescence and branch
replacement when rebasing.
