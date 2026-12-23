//! The editor's render element: layout, prepaint geometry, and paint — split
//! from `lib.rs`.

use super::*;

/// The custom element that lays out + paints the editor's wrapped lines, cursor,
/// and selection, and wires the input handler. Height is content-driven via a
/// measured layout (it depends on the resolved width once soft-wrap is applied).
pub(crate) struct EditorElement {
    pub(crate) editor: Entity<EditorState>,
}

pub(crate) struct PrepaintState {
    stamp: LayoutStamp,
    line_insets: Vec<Pixels>,
    wrapped: Vec<std::rc::Rc<WrappedLine>>,
    /// Per-line wrap-row count (see [`PublishedLayout::wrap_rows`]).
    wrap_rows: Vec<usize>,
    /// The hovered line's gutter drag grip (line, rect) + its cursor hitbox.
    grip: Option<(usize, Bounds<Pixels>)>,
    grip_hb: Option<Hitbox>,
    /// Top offset of each logical line relative to the editor's top.
    line_tops: Vec<Pixels>,
    /// Per-logical-line wrap-row height (variable for headings + images).
    line_heights: Vec<Pixels>,
    /// `Some` for a line painted as an inline image instead of its source text.
    widgets: Vec<Option<Block>>,
    /// Per-line fenced-code-block background (rounded full-width box).
    backgrounds: Vec<Option<CodeBg>>,
    /// `Some` for a line painted as a table-grid row instead of source.
    tables: Vec<Option<TableRow>>,
    /// Per-line display→source byte map for marker-hidden rows (W6).
    maps: Vec<Option<std::rc::Rc<Vec<usize>>>>,
    /// Per-line gutter decoration (blockquote / list / checkbox).
    marks: Vec<Option<LineMark>>,
    /// Per-line right-to-left geometry (#66); `None` on LTR rows. Committed to
    /// [`PublishedLayout::rtl_rows`] in paint, like `line_insets`.
    rtl: Vec<Option<RtlRow>>,
    /// Per-line inline `$…$` formulas (image + display offset + source range), painted over
    /// their spacers in the shaped text.
    inline_maths: Vec<Vec<InlineMath>>,
    /// Corner-grip hitbox for each painted inline image, in `widgets` order — so
    /// paint can set the resize cursor over each (hitboxes must be inserted in
    /// prepaint). Parallels the images paint walks, indexed by image count.
    image_grips: Vec<Hitbox>,
    /// Pointer-cursor hitboxes (`(line, hitbox)`) for clickable gutter checkboxes
    /// and file chips, so the cursor flips to a hand over them (like the image
    /// grips' resize cursor). Set in paint via `set_cursor_style`.
    checkbox_grips: Vec<(usize, Hitbox)>,
    /// Per-code-block chrome (lang tag + Copy), laid out here so paint and the
    /// click rects agree. Hover-revealed: only the hovered card's chips.
    code_chips: Vec<CodeChip>,
    /// Every code card's full bounds (`(first body line, rect)`), committed for
    /// the hover tracking in `on_mouse_move`.
    code_card_rects: Vec<(usize, Bounds<Pixels>)>,
    chip_grips: Vec<(usize, Hitbox)>,
    /// Pointer-cursor hitboxes over foldable-callout chevrons, keyed by line.
    alert_fold_grips: Vec<(usize, Hitbox)>,
    /// Heading fold chevrons to paint: `(line, folded, x)` — x is line-local,
    /// past the heading text. Only hovered or already-folded headings get one.
    heading_chevrons: Vec<(usize, bool, Pixels)>,
    /// Pointer-cursor hitboxes over heading fold chevrons, keyed by line.
    heading_fold_grips: Vec<(usize, Hitbox)>,
    /// Window-space bounds of every heading's first visual row, for
    /// `on_mouse_move`'s hover tracking (committed to the editor in paint).
    heading_row_rects: Vec<(usize, Bounds<Pixels>)>,
    /// Pointer-cursor hitboxes over inline links (`[[wiki]]` / `#tag` /
    /// `[text](url)`), so hovering a clickable link shows a hand.
    link_grips: Vec<Hitbox>,
    /// The links' boxes + targets, committed to the editor for hover → `HoverLink`.
    link_rects: Vec<(Bounds<Pixels>, zorite_markdown::syntax::LinkHit)>,
    /// Pointer-cursor hitboxes over clickable property-panel pills, so hovering
    /// a pill shows a hand (like `link_grips`).
    prop_pill_grips: Vec<Hitbox>,
    /// Pointer-cursor hitboxes over inline images (they open a preview on
    /// click, so hovering shows a hand rather than the text caret).
    inline_image_grips: Vec<Hitbox>,
    /// Icon asset paths for alert marker lines, cloned from the style so the
    /// paint can draw them next to the labels.
    alert_icons: Option<markdown_syntax::AlertIcons>,
    /// Per-table hover zones (grid and gutters) — repaint gating.
    table_zones: Vec<(Bounds<Pixels>, usize)>,
    table_thumbs: Vec<(TableThumb, Hitbox)>,
    /// Contextual menus use existing gutters and never change layout.
    table_preview: Option<table_menu::TablePreview>,
    row_aff: Option<TableAffordance>,
    col_aff: Option<TableAffordance>,
    /// The caret's cell, outlined in the accent color (Cditor-style).
    caret_cell: Option<(Bounds<Pixels>, Hsla)>,
    /// Column-resize grip bands over the hovered table's vertical borders:
    /// `(band, hitbox, header row, column, current width, border x, table top,
    /// table bottom, accent)`.
    col_resize_grips: Vec<ColResizeGrip>,
    active_line: Option<PaintQuad>,
    cursor: Option<PaintQuad>,
    selections: Vec<PaintQuad>,
    /// Find-match highlight quads, painted beneath the selection.
    search: Vec<PaintQuad>,
    find_projection: Option<FindProjection>,
    /// The underline under IME marked text (a composition still in progress).
    marked: Vec<PaintQuad>,
}

impl IntoElement for EditorElement {
    type Element = Self;
    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for EditorElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        // Height depends on the resolved width (soft-wrap), so measure it: shape
        // the content at the available width and count wrapped rows.
        let editor = self.editor.clone();
        // Capture the ambient text style NOW, while the host wrapper's style is
        // on the window's style stack (gpui's Text element does the same). The
        // measure closure runs later, in the layout pass, where the stack is
        // unwound and `text_style()` reverts to the root size — measuring at a
        // different size than paint leaves the element shorter than its painted
        // text (days/pages overlapped at >16px text sizes).
        let text_style = editor.read(cx).appearance.text_style(window);
        let font_size = text_style.font_size.to_pixels(window.rem_size());
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let id = window.request_measured_layout(style, move |known, available, window, cx| {
            let editor = editor.read(cx);
            let base_lh = font_size * editor.appearance.ratio();
            let wrap_width = match available.width {
                AvailableSpace::Definite(w) => Some(w),
                _ => known.width,
            };
            // Scroll anchoring: set when an async height change lands above
            // the viewport (see below); called after the borrow of `editor`
            // ends, before returning.
            let mut compensate: Option<(ScrollCompensatorFn, Pixels)> = None;
            let height = if editor.content.is_empty() {
                // Placeholder rows at the base size.
                let rows = shape_all(
                    window,
                    &editor.placeholder,
                    font_size,
                    text_style.font(),
                    text_style.color,
                    wrap_width,
                )
                .iter()
                .map(|line| line.wrap_boundaries().len() + 1)
                .sum::<usize>()
                .max(1);
                base_lh * rows as f32
            } else {
                // Sum of per-line (variable) heights × each line's wrap rows.
                // Reveal-on-caret applies only while focused (matches prepaint).
                let focused = editor.focus_handle.is_focused(window);
                let caret_row = focused.then(|| editor.row_col(editor.cursor_offset()).0);
                let selection = if focused {
                    (editor.selected_range.start, editor.selected_range.end)
                } else {
                    (usize::MAX, usize::MAX)
                };
                let sf = window.scale_factor();
                let scan = editor.scan_data();
                let shaped = shape_document(
                    window,
                    editor,
                    &text_style.font(),
                    text_style.color,
                    font_size,
                    &editor.diagnostics,
                    editor.markdown_style.as_ref(),
                    wrap_width,
                    caret_row,
                    editor.block_image.as_ref(),
                    editor.block_chip.as_ref(),
                    editor.embed_view.as_ref(),
                    editor.block_mermaid.as_ref(),
                    editor.block_math.as_ref(),
                    editor.code_highlight.as_ref(),
                    editor.tab_indent,
                    editor.block_math_em,
                    editor.editing_block.as_ref().map(|eb| {
                        let sr = editor.row_col(eb.range.start).0;
                        let er = editor
                            .row_col(eb.range.end.saturating_sub(1).max(eb.range.start))
                            .0;
                        (sr, er, eb.height)
                    }),
                    sf,
                    selection,
                    editor.image_resize(),
                    editor.table_col_resize(),
                    &scan,
                    &editor.shape_caches,
                    editor.shape_band.get().map(|(a, b)| (px(a), px(b))),
                    &editor.folded_headings,
                );
                let new_tops = &shaped.line_tops;
                let total = shaped.layout_height;
                // Scroll anchoring (Cditor's anchor-restore): the SAME content
                // generation as the last paint means no edit happened — so a
                // height difference here is an ASYNC change (a math/mermaid/
                // image raster arriving, collapsing raw lines to a rendered
                // block). If the first changed row sits above the window's
                // viewport, everything the user is reading would shift; hand
                // the delta to the host NOW (this measure runs before the
                // scroll container places its children) so its scroll offset
                // absorbs it in the same frame.
                // ONLY at the real, final width: taffy also measures at
                // intrinsic (None / min-content) widths, whose unwrapped
                // heights diverge wildly from the wrapped layout at a narrow
                // window — a compensation from one of those yanks the scroll
                // offset by thousands of px and fights the user's scrolling.
                if let (Some(f), Some(last)) = (&editor.scroll_compensator, editor.layout.last_bounds)
                    && editor.layout.stamp.is_some_and(|s| s.display_revision == editor.content_gen)
                    && !editor.layout.line_tops.is_empty()
                    && wrap_width.is_some_and(|w| (w - last.size.width).abs() < px(1.))
                {
                    let delta = total - last.size.height;
                    // Layout rounds the painted bounds to device pixels, so
                    // `last` can differ from `total` by just under one device
                    // px with nothing changed (seen: 0.9998 at 1x). Compensating
                    // that noise on every re-render crept the feed (#122);
                    // 1.5 device px leaves margin over it.
                    if delta.abs() >= px(1.5 / sf) {
                        let n = new_tops.len().min(editor.layout.line_tops.len());
                        let j = (0..n)
                            .find(|&k| (new_tops[k] - editor.layout.line_tops[k]).abs() > px(0.5))
                            .unwrap_or(n);
                        // Debug tap (ZORITE_WINDOW_DEBUG=1): a height change
                        // with NO edit and NO width change means a cache
                        // mismatch or an async raster — log which line moved.
                        if std::env::var_os("ZORITE_WINDOW_DEBUG").is_some() {
                            let line_txt = editor
                                .content
                                .split('\n')
                                .nth(j)
                                .unwrap_or("")
                                .chars()
                                .take(60)
                                .collect::<String>();
                            eprintln!(
                                "[wdbg] gen={} delta={:?} first_changed_row={} old_top={:?} new_top={:?} line={:?}",
                                editor.content_gen,
                                delta,
                                j,
                                editor.layout.line_tops.get(j),
                                new_tops.get(j),
                                line_txt
                            );
                        }
                        let changed_y =
                            editor.layout.line_tops.get(j).copied().unwrap_or(last.size.height);
                        if last.origin.y + changed_y < px(0.) && !editor.compensated.get() {
                            editor.compensated.set(true);
                            compensate = Some((f.clone(), delta));
                        }
                    }
                }
                // Hand the shaping to this frame's prepaint (see ShapeMemo).
                *editor.shape_memo.borrow_mut() = Some(ShapeMemo {
                    stamp: editor.layout_stamp(window),
                    font: text_style.font(),
                    color: text_style.color,
                    wrap_width,
                    caret_row,
                    selection,
                    font_size,
                    shaped,
                });
                total
            };
            let width = wrap_width.or(known.width).unwrap_or(px(0.));
            if let Some((f, delta)) = compensate {
                f(delta, window, cx);
            }
            size(width, height)
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> PrepaintState {
        let paint = cx.try_global::<EditorPaint>().copied();
        let editor = self.editor.read(cx);
        // Reveal-on-caret (markers, raw-on-caret widgets, per-construct reveal)
        // applies only while the editor is focused. An unfocused editor — always
        // shown in WYSIWYG mode but not being edited — renders fully, like a
        // reading view. `caret_row = None` + a no-match selection do that.
        let focused = editor.focus_handle.is_focused(window);
        // The active image-resize drag (if any), so a dragged image's grip hitbox
        // tracks its live preview size (copied out — `editor` stays borrowed below).
        let image_resize = editor.image_resize();
        let style = editor.appearance.text_style(window);
        let font = style.font();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let ratio = editor.appearance.ratio();
        let base_lh = font_size * ratio;
        let wrap_width = Some(bounds.size.width);
        let text_color = style.color;

        // Placeholder (uniform) when empty; else shape per line so headings get
        // their own taller rows (W2) and image lines render inline (W4).
        let caret_row = focused.then(|| editor.row_col(editor.cursor_offset()).0);
        let selection = if focused {
            (editor.selected_range.start, editor.selected_range.end)
        } else {
            (usize::MAX, usize::MAX)
        };
        let sf = window.scale_factor();
        // The measure pass already shaped these exact inputs this frame — use
        // its result instead of shaping the whole document a second time.
        // Measure may have used a cached band from before a large scroll.
        // Use the actual viewport for prepaint before accepting its row shapes.
        let vh = f32::from(window.viewport_size().height).max(1.);
        let top = -f32::from(bounds.top());
        let band = (
            (((top - vh) / 512.).floor() * 512.).max(0.),
            ((top + 2. * vh) / 512.).ceil() * 512.,
        );
        let measured_band = editor.shape_band.replace(Some(band));
        let memo = editor.shape_memo.borrow_mut().take().filter(|m| {
            (measured_band.is_none() || measured_band == Some(band))
                && m.stamp == editor.layout_stamp(window)
                && m.font == font
                && m.color == text_color
                && m.wrap_width == wrap_width
                && m.caret_row == caret_row
                && m.selection == selection
                && m.font_size == font_size
        });
        let ShapedDoc {
            line_tops,
            layout_height: _,
            placeholder_index: _,
            wrapped,
            heights: line_heights,
            widgets,
            backgrounds,
            tables,
            maps,
            marks,
            inline_maths,
            wrap_rows,
            rtl_rows: rtl_layout,
        } = if let Some(m) = memo {
            m.shaped
        } else if editor.content.is_empty() {
            let w = shape_all(
                window,
                &editor.placeholder,
                font_size,
                font.clone(),
                paint.map_or(hsla(0., 0., 0.5, 0.5), |p| p.placeholder),
                wrap_width,
            );
            let n = w.len();
            let rows: Vec<usize> = w.iter().map(|l| l.wrap_boundaries().len() + 1).collect();
            ShapedDoc {
                wrapped: w.into_iter().map(std::rc::Rc::new).collect(),
                heights: vec![base_lh; n],
                widgets: vec![None; n],
                backgrounds: vec![None; n],
                tables: vec![None; n],
                maps: vec![None; n],
                marks: vec![None; n],
                inline_maths: vec![Vec::new(); n],
                wrap_rows: rows,
                // The placeholder is the host's own string; no RTL layout.
                rtl_rows: (0..n).map(|_| None).collect(),
                ..Default::default()
            }
            .position_rows(base_lh, Vec::new())
        } else {
            shape_document(
                window,
                editor,
                &font,
                text_color,
                font_size,
                &editor.diagnostics,
                editor.markdown_style.as_ref(),
                wrap_width,
                caret_row,
                editor.block_image.as_ref(),
                editor.block_chip.as_ref(),
                editor.embed_view.as_ref(),
                editor.block_mermaid.as_ref(),
                editor.block_math.as_ref(),
                editor.code_highlight.as_ref(),
                editor.tab_indent,
                editor.block_math_em,
                editor.editing_block.as_ref().map(|eb| {
                    let sr = editor.row_col(eb.range.start).0;
                    let er = editor
                        .row_col(eb.range.end.saturating_sub(1).max(eb.range.start))
                        .0;
                    (sr, er, eb.height)
                }),
                sf,
                selection,
                editor.image_resize(),
                editor.table_col_resize(),
                &editor.scan_data(),
                &editor.shape_caches,
                editor.shape_band.get().map(|(a, b)| (px(a), px(b))),
                &editor.folded_headings,
            )
        };

        // Include the row straddling the viewport top (it may be wrapped).
        let first_visible = line_tops
            .partition_point(|y| *y < -bounds.top())
            .saturating_sub(1);
        let past_visible =
            line_tops.partition_point(|y| *y <= window.viewport_size().height - bounds.top());
        let visible = first_visible..past_visible;

        // Right-to-left rows (#66): direction from the SOURCE line — the same
        // `base_direction` the reader uses, so the two views can never disagree
        // about which lines are RTL (markdown markers, digits and whitespace
        // are neutral under UAX #9, so `- سلام` reads RTL). Only plain text
        // rows qualify: a code block is LTR by convention, and a table/image
        // widget row paints its own geometry (flipping those is a follow-up).
        // An all-LTR document leaves every entry `None` and pays nothing.
        // The RTL layout computed while shaping (that is where the row COUNT
        // had to be decided), turned into per-row right-align shifts. Rows are
        // shifted individually: a short last row sits further right than a full
        // one, which is what right-aligned text means.
        let line_insets: Vec<_> = backgrounds
            .iter()
            .zip(&marks)
            .map(|(bg, mark)| row_inset(*bg, *mark))
            .collect();
        let rtl: Vec<Option<RtlRow>> = rtl_layout
            .into_iter()
            .enumerate()
            .map(|(i, entry)| {
                let (base_rtl, rows) = entry?;
                let inset = line_insets[i];
                let shifts = rows
                    .iter()
                    .map(|r| {
                        if base_rtl {
                            rtl_shift(bounds.size.width, inset, r.width)
                        } else {
                            // Reads left-to-right; it only needed the mapping.
                            px(0.)
                        }
                    })
                    .collect();
                Some(RtlRow {
                    rows,
                    shifts,
                    base_rtl,
                })
            })
            .collect();
        let bidi = |row: usize| rtl.get(row).and_then(Option::as_ref);
        let row_x = |row: usize| line_insets[row] + first_wrap_shift(bidi(row));

        // Corner-grip hitboxes for each inline image, in `widgets` order (matching
        // the order paint walks them) — hitboxes must be inserted during prepaint,
        // but the resize cursor is set during paint via these. Mirrors the paint's
        // image-bounds math (row inset + IMG_ROW_PAD, live drag size) exactly so
        // the grip pins to the painted corner (incl. list-item images, which inset
        // past their bullet).
        let mut image_grips = Vec::new();
        for (i, w) in widgets.iter().enumerate() {
            if let Some(Block::Image(img)) = w
                && img.resizable
            {
                let inset = line_insets[i];
                let (img_w, img_h) = image_display_size(img, image_resize, i);
                let img_bounds = Bounds::new(
                    point(
                        bounds.origin.x + inset,
                        bounds.origin.y + line_tops[i] + px(IMG_ROW_PAD / 2.),
                    ),
                    size(img_w, img_h),
                );
                let grip = EditorState::image_grip(img_bounds);
                image_grips.push(window.insert_hitbox(grip, HitboxBehavior::Normal));
            }
        }

        // Pointer-cursor hitboxes for clickable gutter checkboxes + file chips, so
        // the cursor flips to a hand over them. Bounds mirror the paint math; keyed
        // by line so paint sets the cursor on each (see `set_cursor_style`).
        let mut checkbox_grips = Vec::new();
        let mut chip_grips = Vec::new();
        let mut alert_fold_grips = Vec::new();
        for (i, lh) in line_heights.iter().enumerate() {
            if let Some(LineMark::Check { bullet_x, .. }) = marks.get(i).copied().flatten() {
                let sz = font_size * CHECKBOX_SCALE;
                let pad = px(4.);
                let is_rtl = rtl.get(i).and_then(Option::as_ref).is_some();
                let bx = bounds.origin.x + checkbox_x(bullet_x, sz, bounds.size.width, is_rtl);
                let by = bounds.origin.y + line_tops[i] + (*lh - sz) / 2.;
                let hit = Bounds::new(
                    point(bx - pad, by - pad),
                    size(sz + pad * 2., sz + pad * 2.),
                );
                checkbox_grips.push((i, window.insert_hitbox(hit, HitboxBehavior::Normal)));
            }
            if let Some(LineMark::Alert {
                fold: Some(_),
                chevron_x,
                ..
            }) = marks.get(i).copied().flatten()
            {
                // A generous box around the chevron (its glyph is ~an em wide).
                let pad = px(4.);
                let hit = Bounds::new(
                    point(
                        bounds.origin.x + chevron_x - pad,
                        bounds.origin.y + line_tops[i],
                    ),
                    size(font_size + pad * 2., *lh),
                );
                alert_fold_grips.push((i, window.insert_hitbox(hit, HitboxBehavior::Normal)));
            }
            if matches!(
                widgets.get(i).and_then(Option::as_ref),
                Some(Block::Chip { .. })
            ) {
                let hit = Bounds::new(
                    point(bounds.origin.x, bounds.origin.y + line_tops[i]),
                    size(bounds.size.width, *lh),
                );
                chip_grips.push((i, window.insert_hitbox(hit, HitboxBehavior::Normal)));
            }
        }

        // Code-card chrome (Cditor-inspired, issue #16): a language tag + Copy
        // button at each code block's top-right, inside the padded box. Laid
        // out here (paint draws at these bounds; hitboxes flip the cursor).
        let mut code_chips = Vec::new();
        let mut code_card_rects = Vec::new();
        if let Some(st) = editor
            .markdown_style
            .as_ref()
            .filter(|_| !editor.content.is_empty())
        {
            let starts = editor.line_starts();
            let chip_fs = px(13.);
            let chip_h = px(20.);
            let shape = |window: &mut Window, text: &SharedString, color: Hsla| {
                let run = TextRun {
                    len: text.len(),
                    font: font.clone(),
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                window
                    .text_system()
                    .shape_line(text.clone(), chip_fs, &[run], None)
                    .width()
            };
            for (i, bg) in backgrounds.iter().enumerate() {
                let Some(cb) = bg.as_ref().filter(|cb| cb.top) else {
                    continue;
                };
                // The card's full bounds (for hover tracking): first body line's
                // padded top through the last block line's padded bottom.
                let mut last = i;
                while last + 1 < backgrounds.len() && backgrounds[last + 1].is_some() {
                    last += 1;
                    if backgrounds[last].as_ref().is_some_and(|b| b.bottom) {
                        break;
                    }
                }
                let (top_pad, _) = code_pads(Some(*cb));
                let (_, last_bot_pad) = code_pads(backgrounds[last]);
                let card_top = bounds.origin.y + line_tops[i] - top_pad;
                let card_bottom = bounds.origin.y
                    + line_tops[last]
                    + line_heights[last] * wrap_rows[last] as f32
                    + last_bot_pad;
                let card = Bounds::new(
                    point(bounds.origin.x, card_top),
                    size(cb.width, card_bottom - card_top),
                );
                code_card_rects.push((i, card));
                // The chrome itself is hover-revealed: only the hovered card
                // lays out (and hit-tests) its chips.
                if editor.code_chip_hover != Some(i) {
                    continue;
                }
                // The opening fence row: this row if the fence is revealed, else
                // the nearest ``` row above (hidden fences collapse to height 0).
                let Some(fence_row) = (0..=i).rev().find(|&r| {
                    starts.get(r).is_some_and(|&s| {
                        editor.content[s..editor.line_end(r)]
                            .trim_start()
                            .starts_with("```")
                    })
                }) else {
                    continue;
                };
                let lang = editor
                    .code_block_at(fence_row)
                    .map(|(l, _)| l)
                    .unwrap_or_default();
                let label = if lang.is_empty() { "text" } else { &lang };
                let lang_text: SharedString = if editor.code_langs.is_empty() {
                    label.to_owned().into()
                } else {
                    format!("{label} ▾").into()
                };
                let copy_text: SharedString = editor.labels.code_copy.clone();
                let lang_w = shape(window, &lang_text, st.quote) + px(12.);
                let copy_w = shape(window, &copy_text, st.quote) + px(12.);
                let right = bounds.origin.x + cb.width - px(6.);
                let y = bounds.origin.y + line_tops[i] - top_pad + px(3.);
                let copy_bounds = Bounds::new(point(right - copy_w, y), size(copy_w, chip_h));
                let lang_bounds = Bounds::new(
                    point(right - copy_w - px(4.) - lang_w, y),
                    size(lang_w, chip_h),
                );
                let lang_hb = (!editor.code_langs.is_empty())
                    .then(|| window.insert_hitbox(lang_bounds, HitboxBehavior::Normal));
                let copy_hb = window.insert_hitbox(copy_bounds, HitboxBehavior::Normal);
                code_chips.push(CodeChip {
                    lang_text,
                    copy_text,
                    lang_bounds,
                    copy_bounds,
                    fence_row,
                    // The popover surface (opaque) — the card tint is
                    // translucent, and the labels must cover the code text.
                    bg: st.popover_bg,
                    fg: st.quote,
                    lang_hb,
                    copy_hb,
                });
            }
        }

        // Heading fold chevrons: every heading row gets a hover-tracking rect;
        // a chevron (+ its hand-cursor hitbox) only when that row is hovered
        // or already folded — one on every heading would clutter.
        let mut heading_chevrons = Vec::new();
        let mut heading_fold_grips = Vec::new();
        let mut heading_row_rects = Vec::new();
        if editor.markdown_style.is_some() && !editor.content.is_empty() {
            let starts = editor.line_starts();
            for (i, line_shaped) in wrapped
                .iter()
                .enumerate()
                .take(visible.end)
                .skip(visible.start)
            {
                // A fence's `# comment` line isn't a heading; folded rows
                // (height 0, inside an outer fold) can't anchor a chevron.
                if backgrounds.get(i).and_then(Option::as_ref).is_some() {
                    continue;
                }
                let (Some(&start), Some(&lh)) = (starts.get(i), line_heights.get(i)) else {
                    continue;
                };
                let line = &editor.content[start..editor.line_end(i)];
                if markdown_syntax::line_heading_level(line).is_none() || lh == px(0.) {
                    continue;
                }
                let top = bounds.origin.y + line_tops[i];
                heading_row_rects.push((
                    i,
                    Bounds::new(point(bounds.origin.x, top), size(bounds.size.width, lh)),
                ));
                let folded = editor.folded_headings.contains(line.trim());
                if !folded && editor.heading_hover_row != Some(i) {
                    continue;
                }
                // Past the heading text (its mark inset + shaped width), capped
                // inside the right edge for a wrapped heading.
                let inset = marks
                    .get(i)
                    .copied()
                    .flatten()
                    .map_or(px(0.), LineMark::inset);
                let x = (inset + line_shaped.width() + px(10.)).min(bounds.size.width - px(20.));
                heading_chevrons.push((i, folded, x));
                let hit = Bounds::new(
                    point(bounds.origin.x + x - px(4.), top),
                    size(font_size + px(8.), lh),
                );
                heading_fold_grips.push((i, window.insert_hitbox(hit, HitboxBehavior::Normal)));
            }
        }

        // Pointer-cursor hitboxes over inline links (`[[wiki]]` / `#tag` /
        // `[text](url)`), so hovering shows a hand like the reading view.
        // Geometry from this frame's shaping: source range → display cols (the
        // row's offset map) → kerned x via position_for_index. A link that
        // crosses a wrap boundary gets a box per end (the rare middle rows of
        // a 3+-row link are skipped). Widget/code/table rows carry no inline
        // links (images and chips have their own machinery).
        let mut link_grips = Vec::new();
        let mut link_rects: Vec<(Bounds<Pixels>, zorite_markdown::syntax::LinkHit)> = Vec::new();
        let mut inline_image_grips = Vec::new();
        if editor.markdown_style.is_some() && !editor.content.is_empty() {
            let link_scan = editor.explicit_links.then(|| editor.scan_data());
            let starts = editor.line_starts();
            for (i, line_shaped) in wrapped
                .iter()
                .enumerate()
                .take(visible.end)
                .skip(visible.start)
            {
                if widgets.get(i).and_then(Option::as_ref).is_some()
                    || backgrounds.get(i).and_then(Option::as_ref).is_some()
                    || tables.get(i).and_then(Option::as_ref).is_some()
                {
                    continue;
                }
                let (Some(&start), Some(lh)) = (starts.get(i), line_heights.get(i)) else {
                    continue;
                };
                let line = &editor.content[start..editor.line_end(i)];
                if let Some(scan) = &link_scan
                    && (scan.fence_odd[i] || line_edit::fence_marker(line).is_some())
                {
                    continue;
                }
                let inset = row_x(i);
                // The reference-count badge over a hidden ` ^id` anchor is
                // clickable too (skipped on the caret's line, where the raw
                // anchor is revealed for editing).
                let badge = editor
                    .markdown_style
                    .as_ref()
                    .and_then(|st| st.block_ref_count.as_ref())
                    .filter(|_| editor.row_col(editor.selected_range.start).0 != i)
                    .and_then(|f| {
                        zorite_markdown::syntax::block_id(line)
                            .filter(|(_, id)| f(id) > 0)
                            .map(|(at, _)| at..line.len())
                    });
                // `None` = the badge (clickable, but not a link to preview).
                for (range, hit) in addresses::interactable(line,editor.explicit_links)
                    .into_iter()
                    .map(|(r, h)| (r, Some(h)))
                    .chain(badge.map(|r| (r, None)))
                {
                    let map = maps.get(i).and_then(Option::as_ref);
                    let d1 = display_col_in(map, range.start);
                    let d2 = display_col_in(map, range.end);
                    let (Some(p1), Some(p2)) = (
                        line_pos(line_shaped, bidi(i), d1, *lh),
                        line_pos(line_shaped, bidi(i), d2, *lh),
                    ) else {
                        continue;
                    };
                    if d1 >= d2 {
                        continue; // fully hidden (e.g. collapsed markers)
                    }
                    let origin = point(bounds.origin.x + inset, bounds.origin.y + line_tops[i]);
                    let hit_ref = hit;
                    if p1.y == p2.y {
                        // An RTL link ends to the LEFT of where it starts, so
                        // the box spans min→max x rather than p1→p2.
                        let hit = Bounds::new(
                            point(origin.x + p1.x.min(p2.x), origin.y + p1.y),
                            size((p2.x - p1.x).abs(), *lh),
                        );
                        link_grips.push(window.insert_hitbox(hit, HitboxBehavior::Normal));
                        if let Some(h) = hit_target(&hit_ref) {
                            link_rects.push((hit, h));
                        }
                    } else {
                        // Wrapped: head runs to the row's end, tail from its row's start.
                        let head = Bounds::new(
                            point(origin.x + p1.x, origin.y + p1.y),
                            size((line_shaped.width() - p1.x).max(px(0.)), *lh),
                        );
                        let tail = Bounds::new(point(origin.x, origin.y + p2.y), size(p2.x, *lh));
                        link_grips.push(window.insert_hitbox(head, HitboxBehavior::Normal));
                        link_grips.push(window.insert_hitbox(tail, HitboxBehavior::Normal));
                        if p2.y > p1.y + *lh {
                            let middle = Bounds::new(
                                point(origin.x, origin.y + p1.y + *lh),
                                size(line_shaped.width(), p2.y - p1.y - *lh),
                            );
                            link_grips.push(window.insert_hitbox(middle,HitboxBehavior::Normal));
                            if let Some(h) = hit_target(&hit_ref) {
                                link_rects.push((middle,h));
                            }
                        }
                        if let Some(h) = hit_target(&hit_ref) {
                            link_rects.push((head, h.clone()));
                            link_rects.push((tail, h));
                        }
                    }
                }
                // Inline images on this line get a pointer-cursor hitbox (they
                // open a preview) — bounds mirror the paint math (inset + the
                // spacer's wrap-row position, centered in the row).
                for im in inline_maths.get(i).into_iter().flatten() {
                    if !im.latex.is_empty() {
                        continue; // a `$…$` formula, not an image
                    }
                    if let Some(p) = line_shaped.position_for_index(im.display_off, *lh) {
                        let hit = Bounds::new(
                            point(
                                bounds.origin.x + inset + p.x,
                                bounds.origin.y + line_tops[i] + p.y + (*lh - im.height) / 2.,
                            ),
                            size(im.width, im.height),
                        );
                        inline_image_grips.push(window.insert_hitbox(hit, HitboxBehavior::Normal));
                    }
                }
            }
        }

        // Pointer cursor over property-panel pills: a panel is a widget on its
        // region's first line, so measure each pill (the same x-advance paint
        // uses) and insert a hitbox — the cursor is set during paint.
        let mut prop_pill_grips = Vec::new();
        for (i, w) in widgets.iter().enumerate() {
            if let Some(Block::Properties(p)) = w.as_ref() {
                let origin = point(bounds.origin.x, bounds.origin.y + line_tops[i]);
                for b in prop_pill_bounds(p, origin, &font, font_size, base_lh, window) {
                    prop_pill_grips.push(window.insert_hitbox(b, HitboxBehavior::Normal));
                }
            }
        }

        // Gutter drag grip (block reorder): hovering a
        // line reveals a six-dot handle in the left margin; pressing it grabs
        // the line's block (see `begin_block_drag`). Skipped while a drag is
        // live — the grip would chase the pointer.
        let mouse = window.mouse_position();
        let mut grip: Option<(usize, Bounds<Pixels>)> = None;
        let mut grip_hb: Option<Hitbox> = None;
        // While a drag is live, a viewport-sized hitbox (inserted after the
        // editor's own, so it sits on top) keeps the closed-hand cursor
        // everywhere — otherwise the text I-beam takes over mid-drag.
        if editor.line_drag.is_some() {
            let all = Bounds::new(gpui::Point::default(), window.viewport_size());
            grip_hb = Some(window.insert_hitbox(all, HitboxBehavior::Normal));
        }
        let gl = grip_left(bounds.origin.x, editor.grip_inset);
        if editor.markdown_style.is_some()
            && editor.line_drag.is_none()
            && mouse.x >= gl - px(4.)
            && mouse.x <= bounds.origin.x + bounds.size.width
        {
            let y = mouse.y - bounds.origin.y;
            let row = line_tops.partition_point(|&top| top <= y).checked_sub(1).filter(|&i| {
                let h = line_heights[i] * wrap_rows[i] as f32;
                h > px(0.5) && y >= line_tops[i] && y < line_tops[i] + h
            });
            if let Some(row) = row {
                let sz = px(18.);
                let rect = Bounds::new(
                    point(
                        gl - px(2.),
                        bounds.origin.y + line_tops[row] + (line_heights[row] - sz) / 2.,
                    ),
                    size(sz, sz),
                );
                grip_hb = Some(window.insert_hitbox(rect, HitboxBehavior::Normal));
                grip = Some((row, rect));
            }
        }

        // Contextual table handles and resize grips use this frame's geometry.
        let mut table_preview = None;
        let table_hover = editor.table_menu.is_none()
            && editor.menu.is_none()
            && editor.line_drag.is_none()
            && editor.selection_pointer.is_none()
            && editor.horizontal_drag.is_none()
            && !window.last_input_was_keyboard();
        let clip = window.content_mask().bounds.intersect(&bounds);
        let mut table_zones: Vec<(Bounds<Pixels>, usize)> = Vec::new();
        let mut table_thumbs: Vec<(TableThumb, Hitbox)> = Vec::new();
        let mut row_aff: Option<TableAffordance> = None;
        let mut col_aff: Option<TableAffordance> = None;
        let mut col_resize_grips: Vec<ColResizeGrip> = Vec::new();
        let dragging_col = editor.table_col_resize();
        let mut caret_cell: Option<(Bounds<Pixels>, Hsla)> = None;
        let caret_pos = editor.caret_table_cell_pos();
        let mut tbl_top: Option<Pixels> = None;
        let mut tbl_header = 0usize;
        for (i, slot) in tables.iter().enumerate() {
            let Some(t) = slot else { continue };
            if t.is_header {
                tbl_top = Some(bounds.origin.y + line_tops[i]);
                tbl_header = i;
            }
            if t.is_last && !t.col_widths.is_empty() {
                let top = tbl_top.unwrap_or(bounds.origin.y + line_tops[i]);
                let bottom = bounds.origin.y + line_tops[i] + line_heights[i];
                let width: Pixels = t.col_widths.iter().copied().sum();
                let (visible_l, visible_r) = table_visible_band(bounds.left(), bounds.size.width);
                // A scrolled wide table shifts every affordance with its content.
                let left = editor.table_left(t, i, &bounds);
                let accent = editor.markdown_style.as_ref().map_or(t.border, |s| s.link);
                let accent = paint.map_or(accent, |p| p.grid_control);
                let g = px(TABLE_GUTTER);
                let zone = Bounds::new(
                    point(left - g, top - g),
                    size(width + g * 2., (bottom - top) + g * 2.),
                );
                // Clip to the viewport: a scrolled wide table's CONTENT rect
                // slides left with its scroll offset, but the visible grid
                // stays put — hover and the wheel target what's on screen.
                if zone.intersects(&clip) {
                    table_zones.push((zone.intersect(&clip), tbl_header));
                }
                let grid = Bounds::new(point(left, top), size(width, bottom - top));
                if let Some(menu) = editor.table_menu {
                    let danger = editor.markdown_style.as_ref().map_or(accent, |s| s.popover_danger);
                    if let Some(preview) = menu.preview(
                        tbl_header, grid, (&line_tops, &line_heights), t, accent, danger,
                    ) {
                        table_preview = Some(preview);
                    }
                }
                let hovered = table_hover && zone.contains(&mouse) && clip.contains(&mouse);

                // The scroll thumb under a wide table: geometry + a
                // hand-cursor hitbox here; paint draws it and mouse-down
                // drags it (see `on_mouse_down`).
                let avail = bounds.size.width - px(TABLE_GUTTER * 2.);
                let overflow = table_overflow(width, avail);
                if overflow > px(0.) && avail > px(0.) {
                    let th_w = (avail / f32::from(width) * f32::from(avail))
                        .max(px(24.))
                        .min(avail);
                    let range = f32::from(overflow);
                    let sx = editor.table_sx(tbl_header, width, avail);
                    // Track left is FIXED (the gutter edge) — `left` is the
                    // scrolled content edge and would drift the thumb. An RTL
                    // table's band sits on the other side and its scroll runs
                    // the other way, so the thumb starts at the track's right.
                    let (track, _) = table_visible_band(bounds.origin.x, bounds.size.width);
                    let frac = f32::from(sx) / range;
                    let frac = if t.rtl { 1. - frac } else { frac };
                    let th_x = track + (avail - th_w) * frac;
                    let mut th_c = t.border;
                    th_c.a = (th_c.a * 1.5).min(0.8);
                    let rect = Bounds::new(point(th_x, bottom - px(4.)), size(th_w, px(3.)));
                    let grab = Bounds::new(
                        rect.origin - point(px(4.), px(6.)),
                        rect.size + size(px(8.), px(12.)),
                    );
                    table_thumbs.push((
                        TableThumb {
                            rect,
                            grab,
                            header: tbl_header,
                            // Negative on RTL: the thumb runs against the
                            // scroll offset there (see `frac` above), so a
                            // drag right must decrease it.
                            factor: range / f32::from(avail - th_w).max(1.)
                                * if t.rtl { -1. } else { 1. },
                            color: paint.map_or(th_c, |p| p.scroll_thumb),
                        },
                        window.insert_hitbox(grab, HitboxBehavior::Normal),
                    ));
                }

                // The caret's cell (this table only), outlined like Cditor's.
                if let Some((crow, ccell, _)) = caret_pos
                    && crow >= tbl_header
                    && crow <= i
                    && let Some(rt) = tables.get(crow).and_then(Option::as_ref)
                    && !rt.col_widths.is_empty()
                {
                    let cc = ccell.min(rt.col_widths.len() - 1);
                    let x: Pixels = left + col_offset(&rt.col_widths, rt.projected.len(), cc, rt.rtl);
                    let rect = Bounds::new(
                        point(x, bounds.origin.y + line_tops[crow]),
                        size(
                            cell_span_width(&rt.col_widths, rt.projected.len(), cc),
                            line_heights[crow],
                        ),
                    );
                    caret_cell = Some((rect, accent));
                }

                let hovered_row = (hovered && mouse.y >= top && mouse.y < bottom).then(|| {
                    let y = mouse.y - bounds.top();
                    line_tops[tbl_header..=i].partition_point(|&v| v <= y)
                        .saturating_sub(1) + tbl_header
                });
                // A short row spans its trailing columns. Invisible dividers
                // inside that cell must not steal text clicks or selection.
                let visible_cells = hovered_row.and_then(|r| tables[r].as_ref())
                    .map_or(t.col_widths.len(), |row| row.projected.len());
                if hovered || dragging_col.is_some_and(|r| r.header_row == tbl_header)
                {
                    let mut before = px(0.);
                    for (col, &cw) in t.col_widths.iter().enumerate() {
                        before += cw;
                        if col + 1 >= visible_cells && col + 1 < t.col_widths.len() && dragging_col.is_none() {
                            continue;
                        }
                        let xacc = if t.rtl { left + width - before } else { left + before };
                        if xacc < visible_l || xacc > visible_r {
                            continue;
                        }
                        let band = Bounds::new(point(xacc - px(3.), top), size(px(6.), bottom - top));
                        col_resize_grips.push(ColResizeGrip {
                            band,
                            hit: window.insert_hitbox(band, HitboxBehavior::Normal),
                            header_row: tbl_header,
                            col,
                            width: f32::from(cw),
                            x: xacc,
                            top,
                            bottom,
                            accent,
                        });
                    }
                }
                if hovered && bottom > top {
                    // The row handle stays in the leading gutter even when the
                    // table scrolls horizontally. Center it on the visible part
                    // of a tall wrapped row and never cover text or grid lines.
                    let edge = if t.rtl { visible_r } else { visible_l };
                    let grid_left = left.max(visible_l);
                    let grid_right = (left + width).min(visible_r);
                    let side = if t.rtl { mouse.x >= edge } else { mouse.x < edge };
                    let inside = mouse.x >= grid_left && mouse.x < grid_right;
                    if (side || inside) && let Some(line) = hovered_row {
                        let row_top = bounds.top() + line_tops[line];
                        let outline = Bounds::new(point(grid_left, row_top),
                            size(grid_right - grid_left, line_heights[line]));
                        let visible = outline.intersect(&clip);
                        if visible.size.height >= px(16.) {
                            let h = g.min(visible.size.height);
                            let x = if t.rtl { edge } else { edge - g };
                            let rect = Bounds::new(point(x, visible.center().y - h / 2.), size(g, h));
                            let start = if t.rtl { grid_right - px(0.5) } else { grid_left + px(0.5) };
                            let col = grid_column_at(t, left, start).unwrap_or(0);
                            row_aff = Some(TableAffordance {
                                target: TableHandle { bounds: rect, row: line, col, scope: table_menu::Scope::Row },
                                outline, accent, hit: window.insert_hitbox(rect, HitboxBehavior::Normal),
                            });
                        }
                    }
                    if inside && mouse.y < bottom && top - clip.top() >= px(16.)
                        && let Some(col) = grid_column_at(t, left, mouse.x)
                    {
                        let x = left + col_offset(&t.col_widths, t.col_widths.len(), col, t.rtl);
                        let lo = x.max(visible_l);
                        let hi = (x + t.col_widths[col]).min(visible_r);
                        if hi - lo >= px(16.) {
                            let w = g.min(hi - lo);
                            let h = g.min(top - clip.top());
                            let rect = Bounds::new(point((lo + hi - w) / 2., top - h), size(w, h));
                            col_aff = Some(TableAffordance {
                                target: TableHandle { bounds: rect, row: tbl_header, col, scope: table_menu::Scope::Column },
                                outline: Bounds::new(point(x, top), size(t.col_widths[col], bottom - top)),
                                accent, hit: window.insert_hitbox(rect, HitboxBehavior::Normal),
                            });
                        }
                    }
                }
                tbl_top = None;
            }
        }
        // A border drag (or the pointer on a resize band) owns the interaction —
        // keep the menu handles out of its way.
        if dragging_col.is_some() || col_resize_grips.iter().any(|gr| gr.band.contains(&mouse)) {
            row_aff = None;
            col_aff = None;
        }

        // Map a (line-relative) point to a screen point. Captures `bounds` (Copy)
        // only, so `line_tops` stays free to move into the prepaint state.
        let to_screen =
            |top: Pixels, p: Point<Pixels>| point(bounds.left() + p.x, bounds.top() + top + p.y);

        // Caret/selection positioning must use THIS frame's fresh per-row data —
        // `editor.layout.offset_maps`/`line_insets` aren't committed until paint, so the
        // method forms would lag a frame (a one-frame caret jump after an edit
        // that hides/reveals markers).
        let disp_col =
            |row: usize, sc: usize| display_col_in(maps.get(row).and_then(Option::as_ref), sc);

        // Quads covering source range `s..e`, one per wrap row — the
        // selection's multi-row geometry, shared with the find-match
        // highlights (which paint the same shapes in other colors).
        let range_quads = |s: usize,
                           e: usize,
                           color: Hsla,
                           show_breaks: bool,
                           mut bands: Option<&mut Option<FindBands>>,
                           window: &mut Window|
         -> Vec<PaintQuad> {
            let screen_height = window.viewport_size().height;
            let starts = editor.line_starts();
            let (s_row, _) = editor.row_col(s);
            let (e_row, _) = editor.row_col(e);
            let mut sels = Vec::new();
            for row in s_row.max(visible.start)..(e_row + 1).min(visible.end) {
                let Some(line) = wrapped.get(row) else {
                    continue;
                };
                let lh = line_heights.get(row).copied().unwrap_or(base_lh);
                // A collapsed row (hidden marker/fence line, the table's
                // `|---|` separator, a folded body) has no visible text —
                // painting its quad would smear a band over its neighbors.
                if lh <= px(0.5) {
                    continue;
                }
                let top = line_tops[row];
                let screen_y = bounds.top() + top;
                if bands.is_none()
                    && (screen_y > window.viewport_size().height
                        || screen_y + lh * wrap_rows[row] < px(0.))
                {
                    continue;
                }
                let line_start = starts[row];
                let a = s.max(line_start) - line_start;
                let end = editor.line_end(row);
                let b = e.min(end) - line_start;
                if show_breaks && s <= end && starts.get(row + 1).is_some_and(|next| e >= *next)
                    && tables[row].is_none() && widgets[row].is_none()
                    && let Some(mut mark) = projected_caret_bounds(line, bidi(row),
                        disp_col(row, end - line_start), to_screen(top, point(row_x(row), px(0.))), lh, ratio)
                {
                    mark.size.width = px(4.);
                    sels.push(fill(mark, color));
                }
                if b <= a {
                    continue;
                }
                if let Some(t) = tables.get(row).and_then(Option::as_ref) {
                    let left = editor.table_left(t, row, &bounds);
                    let (vis_l, vis_r) =
                        table_visible_band(bounds.left(), bounds.size.width);
                    let pad = t.pad;
                    for (cell, range) in t.cell_ranges.iter().enumerate() {
                        let start = a.max(range.start);
                        let end = b.min(range.end);
                        if start >= end {
                            continue;
                        }
                        let Some(content) = t.projected.get(cell) else {
                            continue;
                        };
                        let display = display_col_in(Some(&content.map), start - range.start)
                            ..display_col_in(Some(&content.map), end - range.start);
                        let avail = (cell_span_width(&t.col_widths, t.projected.len(), cell) - pad * 2.)
                            .max(px(8.));
                        let Some(wl) = shape_cell(window, content, font_size, Some(avail)) else {
                            continue;
                        };
                        let x = left + col_offset(&t.col_widths, t.projected.len(), cell, t.rtl) + pad;
                        let mut paint = |k: usize, l: Pixels, r: Pixels| {
                            let dy = base_lh * k;
                            let origin = x + cell_alignment_offset(
                                &wl,
                                dy,
                                base_lh,
                                avail,
                                cell_alignment(t, cell),
                            );
                            let y = bounds.top() + top + px(6.) + dy;
                            if let Some(slot) = bands.as_deref_mut() {
                                FindBands::include(
                                    slot,
                                    row,
                                    Bounds::new(point(origin + l, y), size(r - l, base_lh)),
                                );
                            }
                            let lo = (origin + l).max(vis_l);
                            let hi = (origin + r).min(vis_r);
                            if hi > lo && y + base_lh >= px(0.) && y <= screen_height {
                                sels.push(fill(
                                    Bounds::from_corners(point(lo, y), point(hi, y + base_lh)),
                                    color,
                                ));
                            }
                        };
                        if wl.wrap_boundaries().is_empty()
                            && zorite_markdown::syntax::contains_rtl(&content.text)
                        {
                            for (l, r) in gpui_bidi::shaped::map_of_wrapped(&wl, content.text.len())
                                .rects_for_range(display)
                            {
                                paint(0, px(l), px(r));
                            }
                        } else {
                            crate::table_layout::selection_bands(&wl, display, paint);
                        }
                    }
                    continue;
                }
                // Keep list geometry stable across a multiblock selection
                // while making the included source marker visibly selected.
                // Partial marker selections reveal their literal source.
                if show_breaks
                    && a == 0
                    && let Some(
                        LineMark::List {
                            bullet_x,
                            text_inset,
                            ..
                        }
                        | LineMark::Check {
                            bullet_x,
                            text_inset,
                            ..
                        },
                    ) = marks[row]
                {
                    let x = if bidi(row).is_some() {
                        bounds.size.width - text_inset
                    } else {
                        bullet_x
                    };
                    // Task markers paint as a centered checkbox. Match that
                    // cap height so its empty upper/lower gutter stays clear
                    // even when a descender reaches below the check.
                    let marker_height = if matches!(marks[row], Some(LineMark::Check { .. })) {
                        font_size * CHECKBOX_SCALE
                    } else {
                        lh
                    };
                    sels.push(fill(
                        Bounds::new(
                            to_screen(top, point(x, (lh - marker_height) / 2.)),
                            size(text_inset - bullet_x, marker_height),
                        ),
                        color,
                    ));
                }
                let inset = row_x(row);
                let display = disp_col(row, a)..disp_col(row, b);
                let mut paint = |k: usize, l: Pixels, r: Pixels| {
                    let y = lh * k;
                    if let Some(slot) = bands.as_deref_mut() {
                        FindBands::include(
                            slot,
                            row,
                            Bounds::new(to_screen(top, point(inset + l, y)), size(r - l, lh)),
                        );
                    }
                    if screen_y + y + lh < px(0.) || screen_y + y > screen_height {
                        return;
                    }
                    sels.push(fill(
                        Bounds::from_corners(
                            to_screen(top, point(inset + l, y)),
                            to_screen(top, point(inset + r, y + lh)),
                        ),
                        color,
                    ));
                };
                if let Some(rtl) = bidi(row) {
                    for (k, rr) in rtl.rows.iter().enumerate() {
                        let start = display.start.saturating_sub(rr.start).min(rr.len);
                        let end = display.end.saturating_sub(rr.start).min(rr.len);
                        for (l, r) in rr.map.rects_for_range(start..end) {
                            paint(k, rtl.shift_delta(k) + px(l), rtl.shift_delta(k) + px(r));
                        }
                    }
                } else {
                    crate::table_layout::selection_bands(line, display, paint);
                }
            }
            sels
        };

        let mut search = Vec::new();
        let mut find_projection = None;
        if let Some(matches) = editor.search.as_ref() {
            let starts = editor.line_starts();
            // The active range has its own paint receipt, including the case
            // where the projection produces no glyphs. The unclipped extent
            // lets the shared reveal path scroll a table horizontally.
            let (muted, current) = match (paint, &matches.ranges) {
                (Some(p), SearchRanges::Literal(_)) => p.find,
                (Some(p), SearchRanges::Custom { .. }) => p.jump,
                (None, _) => {
                    let (muted, current) = match matches.ranges {
                        SearchRanges::Literal(_) => (0x9cae634f, 0xd8ad5ba8),
                        SearchRanges::Custom { .. } => (0xFFD60055, 0xFF9500DD),
                    };
                    (rgba(muted).into(), rgba(current).into())
                }
            };
            let active = matches.active_range();
            for row in visible.clone() {
                let start = starts[row];
                let end = starts.get(row + 1).copied().unwrap_or(editor.content.len());
                let mut source = start..end;
                // Limit ordinary wrapped rows to the display bytes at this
                // viewport. Map wrap boundaries back through the same offset map.
                if tables[row].is_none()
                    && bidi(row).is_none()
                    && !wrapped[row].wrap_boundaries().is_empty()
                {
                    let line = &wrapped[row];
                    let breaks = line.wrap_boundaries();
                    let lh = f32::from(line_heights[row]).max(1.);
                    let y = f32::from(bounds.top() + line_tops[row]);
                    let col = |k: usize| {
                        if k == 0 {
                            0
                        } else {
                            breaks
                                .get(k - 1)
                                .map(|b| {
                                    line.unwrapped_layout.runs[b.run_ix].glyphs[b.glyph_ix].index
                                })
                                .unwrap_or(line.unwrapped_layout.len)
                        }
                    };
                    let from = col(((-y / lh).floor().max(0.)) as usize);
                    let to = col(((f32::from(window.viewport_size().height) - y) / lh)
                        .ceil()
                        .max(0.) as usize
                        + 1);
                    let map = maps[row].as_ref();
                    let original = |display: usize| {
                        map.map_or(display, |m| m.get(display).copied().unwrap_or(end - start))
                    };
                    source = (start + original(from)).min(end)..(start + original(to)).min(end);
                }
                let mut hits = matches
                    .visible(source)
                    .filter(|(i, _)| Some(*i) != matches.active)
                    .peekable();
                while let Some((_, mut range)) = hits.next() {
                    while hits.peek().is_some_and(|(_, next)| next.start == range.end) {
                        range.end = hits.next().unwrap().1.end;
                    }
                    search.extend(range_quads(
                        range.start.max(start),
                        range.end.min(end),
                        muted,
                        false,
                        None,
                        window,
                    ));
                }
            }
            if let Some(r) = active {
                let mut bands = None;
                search.extend(range_quads(
                    r.start,
                    r.end,
                    current,
                    false,
                    Some(&mut bands),
                    window,
                ));
                let (first, _) = editor.row_col(r.start);
                let (last, _) = editor.row_col(r.end.saturating_sub(1));
                // No bands for an unexamined offscreen row is not evidence of hidden syntax.
                let inspected = visible.contains(&first) && visible.contains(&last);
                let collapsed = first == last && line_heights[first] <= px(0.5);
                find_projection = Some(FindProjection {
                    range: r,
                    bands,
                    source_only: bands.is_none() && (inspected || collapsed),
                });
            }
        }

        // IME composition: underline the marked text, as native text fields
        // do. Without it an unfinished composition looks committed — and the
        // arrow keys the input method keeps for itself seem to stick (#119).
        let marked: Vec<PaintQuad> = editor
            .marked_range
            .as_ref()
            .map(|m| {
                range_quads(m.start, m.end, text_color, false, None, window)
                    .into_iter()
                    .map(|q| {
                        let b = q.bounds;
                        fill(
                            Bounds::new(
                                point(b.left(), b.bottom() - px(3.)),
                                size(b.size.width, px(1.5)),
                            ),
                            text_color,
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();

        let caret_ink = paint.map_or(text_color, |p| p.caret);
        let (cursor, selections) = if editor.content.is_empty() {
            let c = fill(
                Bounds::new(
                    point(bounds.left(), bounds.top()),
                    size(px(CARET_WIDTH), base_lh),
                ),
                caret_ink,
            );
            (Some(c), Vec::new())
        } else if editor.selected_range.is_empty() {
            let (row, col) = editor.row_col(editor.cursor_offset());
            let lh = line_heights.get(row).copied().unwrap_or(base_lh);
            let top = line_tops.get(row).copied().unwrap_or(px(0.));
            // Caret on an image row: the picture stays rendered (a Word-style
            // atomic object), so paint an image-height caret parked at its edge
            // — before the picture at the line's start, after it anywhere else —
            // instead of a text caret placed by the hidden source glyphs.
            if let Some(Block::Image(img)) = widgets.get(row).and_then(Option::as_ref) {
                let inset = row_x(row);
                let (img_w, img_h) = image_display_size(img, image_resize, row);
                let x = bounds.left() + inset + if col == 0 { px(-3.) } else { img_w + px(3.) };
                let c = fill(
                    Bounds::new(
                        point(x, bounds.top() + top + px(IMG_ROW_PAD / 2.)),
                        size(px(CARET_WIDTH), img_h),
                    ),
                    caret_ink,
                );
                (Some(c), Vec::new())
            } else if let Some(t) = tables.get(row).and_then(Option::as_ref)
                && let Some((x, y_off, _, _)) = table_caret_pos(
                    t,
                    col,
                    editor.table_left(t, row, &bounds),
                    font_size,
                    base_lh,
                    window,
                )
            {
                // Top pad + the wrap row's y (0 for unwrapped cells).
                let y = bounds.top() + top + px(6.) + y_off;
                let c = fill(
                    Bounds::new(point(x, y), size(px(CARET_WIDTH), base_lh)),
                    caret_ink,
                );
                (Some(c), Vec::new())
            } else {
                let caret = wrapped
                    .get(row)
                    .and_then(|line| {
                        projected_caret_bounds(
                            line,
                            bidi(row),
                            disp_col(row, col),
                            to_screen(top, point(row_x(row), px(0.))),
                            lh,
                            ratio,
                        )
                    })
                    .map(|mut b| {
                        b.size.width = px(CARET_WIDTH);
                        fill(b, caret_ink)
                    });
                (caret, Vec::new())
            }
        } else {
            // Selection tint = the theme accent at low alpha (fallback: a fixed blue).
            let color = editor
                .markdown_style
                .as_ref()
                .map_or(rgba(0x3b82f640).into(), |s| {
                    let mut c = s.link;
                    c.a = 0.25;
                    c
                });
            (
                None,
                range_quads(
                    editor.selected_range.start,
                    editor.selected_range.end,
                    paint.map_or(color, |p| p.selection),
                    true,
                    None,
                    window,
                ),
            )
        };

        let row = editor.row_col(editor.cursor_offset()).0;
        let active_line = cursor.as_ref().filter(|_| editor.focus_handle.is_focused(window)
            && tables.get(row).is_none_or(Option::is_none)
            && widgets.get(row).is_none_or(Option::is_none)).map(|caret| {
                let mut tint = text_color;
                tint.a = 0.035;
                fill(Bounds::new(point(bounds.left(), caret.bounds.top()),
                    size(bounds.size.width, caret.bounds.size.height)), paint.map_or(tint, |p| p.active_line))
            });
        PrepaintState {
            active_line,
            stamp: editor.layout_stamp(window),
            line_insets,
            wrapped,
            wrap_rows,
            grip,
            grip_hb,
            line_tops,
            line_heights,
            widgets,
            backgrounds,
            tables,
            maps,
            marks,
            rtl,
            inline_maths,
            image_grips,
            checkbox_grips,
            code_chips,
            code_card_rects,
            chip_grips,
            alert_fold_grips,
            heading_chevrons,
            heading_fold_grips,
            heading_row_rects,
            link_grips,
            link_rects,
            prop_pill_grips,
            inline_image_grips,
            alert_icons: editor
                .markdown_style
                .as_ref()
                .and_then(|st| st.alert_icons.clone()),
            table_zones,
            table_preview,
            table_thumbs,
            row_aff,
            col_aff,
            caret_cell,
            col_resize_grips,
            cursor,
            selections,
            search,
            find_projection,
            marked,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        prepaint: &mut PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let paint = cx.try_global::<EditorPaint>().copied();
        let focus = self.editor.read(cx).focus_handle.clone();
        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.editor.clone()),
            cx,
        );

        if let Some(line) = prepaint.active_line.take() { window.paint_quad(line); }
        for quad in prepaint.search.drain(..) {
            window.paint_quad(quad);
        }
        for sel in prepaint.selections.drain(..) {
            window.paint_quad(sel);
        }
        for underline in prepaint.marked.drain(..) {
            window.paint_quad(underline);
        }

        let appearance = &self.editor.read(cx).appearance;
        let style = appearance.text_style(window);
        let font = style.font();
        let text_color = style.color;
        let font_size = style.font_size.to_pixels(window.rem_size());
        let base_lh = font_size * appearance.ratio();
        // Inline-image resize: the accent color for the corner grips, and the
        // active drag (if any) so the dragged image paints at its live width.
        let grip_color = self
            .editor
            .read(cx)
            .markdown_style
            .as_ref()
            .map_or(text_color, |s| s.link);
        let grip_color = paint.map_or(grip_color, |p| p.grip);
        let image_resize = self.editor.read(cx).image_resize();
        // Window-space bounds of each painted image + its logical line, collected
        // for the next frame's grip hit-testing (committed below).
        let mut image_rects: Vec<(usize, Bounds<Pixels>)> = Vec::new();
        let mut visible_images = Vec::new();
        // Window-space bounds of each inline `$…$` formula + its absolute range and LaTeX, for
        // the next frame's click-to-edit hit-testing + seating the structural editor.
        let mut inline_math_rects: Vec<(Range<usize>, SharedString, Bounds<Pixels>)> = Vec::new();
        // Property-panel pill bounds + targets (click-to-open) and row bounds
        // (hover change-detection), committed for the next frame's handlers.
        let mut prop_pill_rects: Vec<(Bounds<Pixels>, zorite_markdown::syntax::LinkHit)> =
            Vec::new();
        let mut prop_row_rects: Vec<(Bounds<Pixels>, usize)> = Vec::new();
        // The span being structurally edited (if any): skip painting its raster — the seated
        // editor overlays its spot.
        let editing_inline = self
            .editor
            .read(cx)
            .editing_inline
            .as_ref()
            .map(|e| e.range.clone());
        // Window-space box bounds of each painted task checkbox + its line, for the
        // next frame's click-to-toggle hit-testing (committed below).
        let mut checkbox_rects: Vec<(usize, Bounds<Pixels>)> = Vec::new();
        let mut marker_indents = Vec::new();
        // A foldable callout's chevron bounds (from this paint), so a click can
        // flip its fold char — the checkbox-toggle pattern.
        let mut alert_fold_rects: Vec<(usize, Bounds<Pixels>)> = Vec::new();
        let mut heading_fold_rects: Vec<(usize, Bounds<Pixels>)> = Vec::new();
        // Logseq-style list nesting guides: `outline` holds the bullet x of each
        // active ancestor level, so a faint vertical line can drop from each down
        // through its descendants. Popped on dedent, reset off the list.
        let mut outline: Vec<Pixels> = Vec::new();
        let viewport_h = window.viewport_size().height;
        for (i, ((line, top), lh)) in prepaint
            .wrapped
            .iter()
            .zip(prepaint.line_tops.iter())
            .zip(prepaint.line_heights.iter())
            .enumerate()
        {
            let origin = point(bounds.origin.x, bounds.origin.y + *top);
            // Right-to-left row (#66): its text right-aligns by `shift`, and
            // every gutter decoration mirrors to the other side so the markers
            // sit where the text now starts — matching the reader.
            let rtl = prepaint.rtl.get(i).and_then(Option::as_ref);
            // Row 0's shift: the gutter decorations mirror against the line as
            // a whole, and the per-row shifts only move the text.
            let shift = rtl
                .and_then(|r| r.shifts.first().copied())
                .unwrap_or(px(0.));
            let content_w = bounds.size.width;
            // Nesting guides for a list/task row: a thin vertical line at each
            // ancestor bullet's x, spanning this row (contiguous rows stack into a
            // continuous guide).
            match prepaint.marks.get(i).copied().flatten() {
                Some(LineMark::List {
                    bullet_x, color, ..
                })
                | Some(LineMark::Check {
                    bullet_x, color, ..
                }) => {
                    while outline.last().is_some_and(|&x| x >= bullet_x) {
                        outline.pop();
                    }
                    let guide = Hsla {
                        a: color.a * 0.5,
                        ..color
                    };
                    for &gx in &outline {
                        let g = gx + px(3.);
                        let g = if rtl.is_some() {
                            rtl_marker_x(content_w, g, px(1.))
                        } else {
                            g
                        };
                        window.paint_quad(fill(
                            Bounds::new(point(origin.x + g, origin.y), size(px(1.), *lh)),
                            guide,
                        ));
                    }
                    outline.push(bullet_x);
                }
                _ => outline.clear(),
            }
            // The header owns a frame around the entire table. Cull that frame
            // by its own extent before deciding whether to skip the header text.
            if let Some(t) = prepaint.tables[i]
                .as_ref()
                .filter(|t| t.is_header && matches!(t.style, markdown_syntax::TableStyle::Grid))
            {
                let mut total_h = px(0.);
                for j in i..prepaint.tables.len() {
                    match prepaint.tables[j].as_ref() {
                        Some(tr) => {
                            total_h += prepaint.line_heights[j];
                            if tr.is_last {
                                break;
                            }
                        }
                        None => break,
                    }
                }
                if origin.y + total_h >= px(0.) && origin.y <= viewport_h {
                    let content_left = self.editor.read(cx).table_left(t, i, &bounds);
                    let table_w: Pixels = t.col_widths.iter().copied().sum();
                    window.with_content_mask(Some(table_content_mask(bounds)), |window| {
                        window.paint_quad(PaintQuad {
                            bounds: Bounds::new(
                                point(content_left, origin.y),
                                size(table_w, total_h),
                            ),
                            corner_radii: Corners::all(px(1.)),
                            background: hsla(0., 0., 0., 0.).into(),
                            border_widths: Edges::all(px(1.)),
                            border_color: t.border,
                            border_style: BorderStyle::Solid,
                        });
                    });
                }
            }
            // Windowed paint: a line fully outside the window's viewport paints
            // nothing. The guide bookkeeping above still runs — a visible list
            // row's ancestor guides can start above the viewport. The slack
            // covers code-box pads and table affordances that overhang the row.
            let advance = *lh * prepaint.wrap_rows.get(i).copied().unwrap_or(1) as f32;
            if origin.y + advance + px(64.) < px(0.) || origin.y - px(64.) > viewport_h {
                continue;
            }
            // Fenced code block: one rounded, content-fit box (sized to the
            // widest line, like a table). The first line rounds + pads the top, the
            // last rounds + pads the bottom; the pad fills the layout gap reserved
            // for it (see `code_pads`), so the caret geometry stays text-height and
            // the box never overlaps an adjacent line.
            if let Some(cb) = prepaint.backgrounds.get(i).copied().flatten() {
                let r = px(6.);
                let z = px(0.);
                let (top_pad, bot_pad) = code_pads(Some(cb));
                let corners = Corners {
                    top_left: if cb.top { r } else { z },
                    top_right: if cb.top { r } else { z },
                    bottom_left: if cb.bottom { r } else { z },
                    bottom_right: if cb.bottom { r } else { z },
                };
                let box_origin = point(origin.x, origin.y - top_pad);
                let box_size = size(cb.width, *lh + top_pad + bot_pad);
                window.paint_quad(
                    fill(Bounds::new(box_origin, box_size), cb.color).corner_radii(corners),
                );
            }
            // Blockquote: a muted 2px left border down the line (the body is inset
            // past it by QUOTE_INSET).
            if let Some(LineMark::Quote { bar, .. }) = prepaint.marks.get(i).copied().flatten() {
                // RTL: the rule belongs on the right, where the text starts —
                // the reader's `border_r_2` (see `zorite-markdown`'s blockquote).
                let bx = origin.x + rtl.map_or(px(0.), |_| content_w - px(2.));
                window.paint_quad(fill(
                    Bounds::new(point(bx, origin.y), size(px(2.), *lh)),
                    bar,
                ));
            }
            // Heading fold chevron (hovered or folded headings only): painted
            // past the heading text, muted; clicking toggles the fold (rects
            // committed for on_mouse_down, like the callout chevron).
            if let Some(&(_, folded, cx0)) =
                prepaint.heading_chevrons.iter().find(|(r, _, _)| *r == i)
            {
                let glyph: SharedString = if folded { "▸" } else { "▾" }.into();
                let mut muted = text_color;
                muted.a *= 0.45;
                let run = TextRun {
                    len: glyph.len(),
                    font: font.clone(),
                    color: muted,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window
                    .text_system()
                    .shape_line(glyph, font_size, &[run], None);
                let gx = origin.x + cx0;
                let _ = shaped.paint(
                    point(gx, origin.y),
                    *lh,
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                heading_fold_rects.push((
                    i,
                    Bounds::new(point(gx, origin.y), size(shaped.width(), *lh)),
                ));
                if let Some(hb) = prepaint
                    .heading_fold_grips
                    .iter()
                    .find_map(|(l, hb)| (*l == i).then_some(hb))
                {
                    window.set_cursor_style(CursorStyle::PointingHand, hb);
                }
            }
            // Alert marker line: the colored bar plus a bold label ("Note", …)
            // where the hidden `[!NOTE]` marker was.
            if let Some(LineMark::Alert {
                bar,
                label,
                kind,
                fold,
                chevron_x,
                ..
            }) = prepaint.marks.get(i).copied().flatten()
            {
                // An RTL callout mirrors like the rest of the row: the rule on
                // the right, then the icon, then the label running leftward.
                // Each box is reflected on its own, which reverses their order
                // exactly as intended.
                let amirror = |x: Pixels, w: Pixels| {
                    if rtl.is_some() {
                        origin.x + content_w - (x - origin.x) - w
                    } else {
                        x
                    }
                };
                window.paint_quad(fill(
                    Bounds::new(
                        point(amirror(origin.x, px(2.)), origin.y),
                        size(px(2.), *lh),
                    ),
                    bar,
                ));
                // Foldable callout: a chevron after the label; clicking it flips
                // the `-`/`+` in the source (rects committed for on_mouse_down).
                if let Some(folded) = fold {
                    let glyph: SharedString = if folded { "▸" } else { "▾" }.into();
                    let run = TextRun {
                        len: glyph.len(),
                        font: font.clone(),
                        color: bar,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let shaped = window
                        .text_system()
                        .shape_line(glyph, font_size, &[run], None);
                    let cx0 = amirror(origin.x + chevron_x, shaped.width());
                    let _ = shaped.paint(
                        point(cx0, origin.y),
                        *lh,
                        gpui::TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                    alert_fold_rects.push((
                        i,
                        Bounds::new(point(cx0, origin.y), size(shaped.width(), *lh)),
                    ));
                    if let Some(hb) = prepaint
                        .alert_fold_grips
                        .iter()
                        .find_map(|(l, hb)| (*l == i).then_some(hb))
                    {
                        window.set_cursor_style(CursorStyle::PointingHand, hb);
                    }
                }
                // Icon (when the host supplies asset paths), then the bold label.
                let mut label_x = origin.x + px(QUOTE_INSET);
                if let Some(icons) = &prepaint.alert_icons {
                    let sz = font_size;
                    let icon_bounds = Bounds::new(
                        point(amirror(label_x, sz), origin.y + (*lh - sz) / 2.),
                        size(sz, sz),
                    );
                    let _ = window.paint_svg(
                        icon_bounds,
                        icons.get(kind),
                        None,
                        gpui::TransformationMatrix::unit(),
                        bar,
                        cx,
                    );
                    label_x += sz + px(6.);
                }
                let label_font = Font {
                    weight: FontWeight::BOLD,
                    ..font.clone()
                };
                let run = TextRun {
                    len: label.len(),
                    font: label_font,
                    color: bar,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window
                    .text_system()
                    .shape_line(label.into(), font_size, &[run], None);
                let _ = shaped.paint(
                    point(amirror(label_x, shaped.width()), origin.y),
                    *lh,
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
            // Thematic break: a 1px full-width divider centered in the row.
            if let Some(LineMark::Rule(c)) = prepaint.marks.get(i).copied().flatten() {
                let y = origin.y + (*lh - px(1.)) / 2.;
                let w = bounds.size.width;
                window.paint_quad(fill(Bounds::new(point(origin.x, y), size(w, px(1.))), c));
            }
            // List item: a muted bullet (`•`) or number (`N.`) glyph where the
            // hidden source marker began (`bullet_x`); the body is inset to the
            // measured prefix width so it lines up with the raw line.
            if let Some(LineMark::List {
                bullet_x,
                ordered,
                num,
                delimiter,
                color,
                ..
            }) = prepaint.marks.get(i).copied().flatten()
            {
                marker_indents.push((i, bullet_x));
                let glyph: SharedString = if ordered {
                    format!("{num}{delimiter}").into()
                } else {
                    "•".into()
                };
                let run = TextRun {
                    len: glyph.len(),
                    font: font.clone(),
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window
                    .text_system()
                    .shape_line(glyph, font_size, &[run], None);
                let bx = if rtl.is_some() {
                    rtl_marker_x(content_w, bullet_x, shaped.width())
                } else {
                    bullet_x
                };
                let _ = shaped.paint(
                    point(origin.x + bx, origin.y),
                    *lh,
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
            // Task item: a crisp cap-height box (custom-drawn, not a font glyph so
            // it reads at the text's size) with a checkmark when done.
            if let Some(LineMark::Check {
                bullet_x,
                checked,
                color,
                accent,
                ..
            }) = prepaint.marks.get(i).copied().flatten()
            {
                let sz = font_size * CHECKBOX_SCALE;
                let bx = origin.x + checkbox_x(bullet_x, sz, content_w, rtl.is_some());
                let by = origin.y + (*lh - sz) / 2.; // vertically centered on the line
                let box_bounds = Bounds::new(point(bx, by), size(sz, sz));
                marker_indents.push((i, bullet_x));
                checkbox_rects.push((i, box_bounds));
                if let Some(hb) = prepaint
                    .checkbox_grips
                    .iter()
                    .find_map(|(l, hb)| (*l == i).then_some(hb))
                {
                    window.set_cursor_style(CursorStyle::PointingHand, hb);
                }
                let accent = paint.map_or(accent, |p| p.control);
                // Open: an empty outline.
                window.paint_quad(PaintQuad {
                    bounds: box_bounds,
                    corner_radii: Corners::all(px(1.)),
                    background: if checked {
                        accent.into()
                    } else {
                        hsla(0., 0., 0., 0.).into()
                    },
                    border_widths: Edges::all(px(1.5)),
                    border_color: if checked { accent } else { color },
                    border_style: BorderStyle::Solid,
                });
                if checked {
                    let s = f32::from(sz);
                    let mut pb = PathBuilder::stroke(px(1.6));
                    pb.move_to(point(bx + px(s * 0.24), by + px(s * 0.52)));
                    pb.line_to(point(bx + px(s * 0.42), by + px(s * 0.70)));
                    pb.line_to(point(bx + px(s * 0.76), by + px(s * 0.28)));
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, paint.map_or(gpui::white(), |p| p.on_control));
                    }
                }
            }
            if let Some(t) = prepaint.tables.get(i).and_then(Option::as_ref) {
                // A wide table keeps natural columns, scrolled by sx and
                // clipped to the viewport — rows paint shifted under a mask.
                let content_left = self.editor.read(cx).table_left(t, i, &bounds);
                window.with_content_mask(Some(table_content_mask(bounds)), |window| {
                    paint_table_row(
                        t,
                        point(content_left, origin.y),
                        *lh,
                        &font,
                        font_size,
                        base_lh,
                        text_color,
                        window,
                        cx,
                    );
                });
            } else if let Some(Block::Image(w)) = prepaint.widgets.get(i).and_then(Option::as_ref) {
                // Inline image (W4a): paint the decoded image instead of source,
                // inset to the row's gutter so a list-item image sits past its
                // bullet (painted above, like any list row).
                let inset = prepaint.line_insets[i];
                // While this image's grip is being dragged, preview the live width
                // (aspect-preserved from the saved size) instead of the saved
                // `{width=N}` — the source isn't rewritten until release.
                let (img_w, img_h) = image_display_size(w, image_resize, i);
                // Honor the block's horizontal alignment within the content width. Display math
                // centers by default; left/right come from its `<!-- math:ALIGN -->` marker. A
                // real image is always `Left` (it sits at the row's inset).
                let slack = bounds.size.width - img_w;
                let img_x = match w.align {
                    _ if slack <= px(0.) => origin.x + inset,
                    MathAlign::Left => origin.x + inset,
                    MathAlign::Center => origin.x + px(f32::from(slack) / 2.0),
                    MathAlign::Right => origin.x + slack,
                };
                let img_bounds = Bounds::new(
                    point(img_x, origin.y + px(IMG_ROW_PAD / 2.)),
                    size(img_w, img_h),
                );
                if img_bounds.intersects(&window.content_mask().bounds) {
                    visible_images.push(w.img.id);
                }
                let _ = window.paint_image(
                    img_bounds,
                    img_bounds,
                    Corners::default(),
                    w.img.clone(),
                    0,
                    false,
                );
                // A draggable corner grip (accent square) + the resize cursor over it,
                // via the hitbox inserted in prepaint. Recorded in `image_rects` for the
                // next frame's grip hit-testing. Skipped for non-resizable blocks (math),
                // keeping `image_grips` parallel to `image_rects`.
                if w.resizable {
                    let grip = EditorState::image_grip(img_bounds);
                    window.paint_quad(fill(grip, grip_color).corner_radii(Corners::all(px(1.))));
                    if let Some(hitbox) = prepaint.image_grips.get(image_rects.len()) {
                        window.set_cursor_style(CursorStyle::ResizeLeftRight, hitbox);
                    }
                    image_rects.push((i, img_bounds));
                }
            } else if let Some(Block::Chip {
                label,
                link,
                bg,
                border,
                ..
            }) = prepaint.widgets.get(i).and_then(Option::as_ref)
            {
                // File chip (e.g. a PDF embed): a rounded button with the label.
                paint_chip(
                    label, *link, *bg, *border, origin, *lh, &font, font_size, base_lh, window, cx,
                );
                if let Some(hb) = prepaint
                    .chip_grips
                    .iter()
                    .find_map(|(l, hb)| (*l == i).then_some(hb))
                {
                    window.set_cursor_style(CursorStyle::PointingHand, hb);
                }
            } else if let Some(Block::Properties(p)) =
                prepaint.widgets.get(i).and_then(Option::as_ref)
            {
                paint_prop_panel(
                    p,
                    origin,
                    content_w,
                    &font,
                    font_size,
                    base_lh,
                    window,
                    cx,
                    &mut prop_pill_rects,
                    &mut prop_row_rects,
                    i,
                );
            } else {
                // Code blocks + gutter marks inset their text (kept in sync with
                // `EditorState::line_inset` / the fresh prepaint inset).
                let inset = prepaint.line_insets[i];
                let text_origin = point(origin.x + inset + shift, origin.y);
                if let Some(r) = rtl {
                    // Our own rows, painted in reading order — gpui's wrapping
                    // is not used for this line at all (#66). Each row is
                    // right-aligned on its own, so a short last row sits
                    // further right than a full one. `paint_row` draws the run
                    // backgrounds (the inline-code tint) too.
                    for (k, row) in r.rows.iter().enumerate() {
                        gpui_bidi::paragraph::paint_row(
                            row,
                            point(
                                origin.x + inset + r.shifts.get(k).copied().unwrap_or(px(0.)),
                                origin.y + *lh * k,
                            ),
                            *lh,
                            window,
                            cx,
                        );
                    }
                } else {
                    // Run backgrounds (the inline-code highlight) paint separately from
                    // the glyphs — `paint` alone wouldn't show them.
                    let _ = line.paint_background(
                        text_origin,
                        *lh,
                        gpui::TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                    let _ = line.paint(text_origin, *lh, gpui::TextAlign::Left, None, window, cx);
                }
                // Inline `$…$` formulas: paint each typeset raster over its spacer, centered on
                // the text row. Record each formula's window bounds for click-to-edit; the one
                // being edited shows the seated editor instead of its raster.
                for im in prepaint.inline_maths.get(i).into_iter().flatten() {
                    // The spacer's LEFT edge and which row it landed on. On an
                    // RTL row `display_off` is its RIGHT edge — anchoring there
                    // paints the formula over the words beside it and leaves
                    // the reserved gap empty — so the row's map gives the
                    // spacer's actual visual box instead.
                    let seat = match rtl {
                        Some(r) => {
                            let (k, local) = r.row_of(im.display_off);
                            r.rows.get(k).and_then(|rr| {
                                let end = local + im.len;
                                rr.map.rects_for_range(local..end).first().map(|&(x0, _)| {
                                    (
                                        inset + r.shifts.get(k).copied().unwrap_or(px(0.)) + px(x0),
                                        *lh * k,
                                    )
                                })
                            })
                        }
                        None => line
                            .position_for_index(im.display_off, *lh)
                            .map(|p| (inset + p.x, p.y)),
                    };
                    if let Some((x, row_y)) = seat {
                        let x = origin.x + x;
                        // Center the formula in the (grown-to-fit) wrap row.
                        let y = origin.y + row_y + (*lh - im.height) / 2.0;
                        let b = Bounds::new(point(x, y), size(im.width, im.height));
                        inline_math_rects.push((im.source.clone(), im.latex.clone(), b));
                        if editing_inline.as_ref() != Some(&im.source) {
                            if b.intersects(&window.content_mask().bounds) {
                                visible_images.push(im.img.id);
                            }
                            let _ = window.paint_image(
                                b,
                                b,
                                Corners::default(),
                                im.img.clone(),
                                0,
                                false,
                            );
                        }
                    }
                }
            }
        }

        let painted_caret = prepaint.cursor.as_ref().map(|q| {
            let mut bounds = q.bounds;
            bounds.size.width = px(0.);
            (self.editor.read(cx).cursor_offset(), bounds)
        });
        if focus.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            let editor = self.editor.read(cx);
            let row = editor.row_col(editor.cursor_offset()).0;
            if prepaint.tables.get(row).is_some_and(Option::is_some) {
                window.with_content_mask(Some(table_content_mask(bounds)), |window| {
                    window.paint_quad(cursor);
                });
            } else {
                window.paint_quad(cursor);
            }
        }

        let mouse = window.mouse_position();
        let table_hover_zones = std::mem::take(&mut prepaint.table_zones);
        let mut table_handles = Vec::new();
        // The caret's cell: a quiet accent outline (under the hover outlines).
        let draw_outline = |rect, color, window: &mut Window| {
            window.with_content_mask(Some(table_content_mask(bounds)), |window| {
                paint_table_outline(rect, color, window);
            });
        };
        if let Some((rect, accent)) = prepaint.caret_cell {
            let mut c = accent;
            c.a *= 0.55;
            draw_outline(rect, paint.map_or(c, |p| p.outline), window);
        }
        for handle in [&prepaint.row_aff, &prepaint.col_aff].into_iter().flatten() {
            if handle.hit.is_hovered(window) {
                draw_outline(handle.outline, handle.accent, window);
            }
            handle.paint(paint, window);
            table_handles.push(handle.target);
        }
        match prepaint.table_preview {
            Some(table_menu::TablePreview::Line(rect, color)) => {
                window.with_content_mask(Some(table_content_mask(bounds)), |window| {
                    window.paint_quad(fill(rect, color));
                });
            }
            Some(table_menu::TablePreview::Outline(rect, color)) => draw_outline(rect, color, window),
            None => {}
        }
        // Column-resize grips: a resize cursor over each border band; the
        // hovered/dragged border draws in the accent color.
        let mut table_col_resize_rects: Vec<(Bounds<Pixels>, usize, usize, f32)> = Vec::new();
        let dragging = self.editor.read(cx).table_col_resize();
        for gr in &prepaint.col_resize_grips {
            window.set_cursor_style(CursorStyle::ResizeLeftRight, &gr.hit);
            table_col_resize_rects.push((gr.band, gr.header_row, gr.col, gr.width));
            let active = dragging.is_some_and(|d| d.header_row == gr.header_row && d.col == gr.col)
                || (dragging.is_none() && gr.band.contains(&mouse));
            if active {
                window.paint_quad(fill(
                    Bounds::new(
                        point(gr.x - px(1.), gr.top),
                        size(px(2.), gr.bottom - gr.top),
                    ),
                    gr.accent,
                ));
            }
        }

        // Wide-table scroll thumbs (from prepaint): the slim track under a
        // wide table's last row, with a hand cursor over its grab band —
        // draggable (see `on_mouse_down`).
        for (thumb, hb) in &prepaint.table_thumbs {
            window.paint_quad(fill(thumb.rect, thumb.color).corner_radii(Corners::all(px(1.5))));
            window.set_cursor_style(CursorStyle::PointingHand, hb);
        }
        // Compact ridges over a fixed gutter target. While a drag
        // is live, a full-width accent bar marks the drop boundary instead.
        {
            let ed = self.editor.read(cx);
            let accent = ed.markdown_style.as_ref().map_or(text_color, |s| s.link);
            // Keep the configured grip color intact even off the hit target.
            // These one-pixel ridges already have very little visual weight.
            let marker = ed.markdown_style.as_ref().map_or(text_color, |s| s.marker);
            let dot_c = paint.map_or(marker, |p| p.row_grip);
            if let Some((bs, be, t)) = ed.line_drag {
                let y = prepaint.line_tops.get(t).copied().unwrap_or_else(|| {
                    let i = prepaint.line_tops.len().saturating_sub(1);
                    prepaint.line_tops.last().copied().unwrap_or(px(0.))
                        + prepaint.line_heights.get(i).copied().unwrap_or(px(0.))
                            * prepaint.wrap_rows.get(i).copied().unwrap_or(1) as f32
                });
                // No bar when the boundary is a no-op (inside the block).
                if ed.grab.as_ref().is_some_and(|g| g.dragging) && !(t >= bs && t <= be + 1) {
                    window.paint_quad(fill(
                        Bounds::new(
                            point(bounds.origin.x, bounds.origin.y + y - px(1.)),
                            size(bounds.size.width, px(2.)),
                        ),
                        accent,
                    ));
                }
                if let Some(hb) = &prepaint.grip_hb {
                    window.set_cursor_style(CursorStyle::ClosedHand, hb);
                }
            } else if let Some((_, rect)) = prepaint.grip {
                let scale = window.scale_factor();
                let snap = |v: Pixels| px((f32::from(v) * scale).round() / scale);
                let hot = prepaint.grip_hb.as_ref().is_some_and(|hb| hb.is_hovered(window));
                if hot {
                    let mut tint = accent;
                    tint.a *= 0.14;
                    window.paint_quad(fill(rect, tint).corner_radii(Corners::all(px(2.))));
                }
                for dy in [-3., 0., 3.] {
                    let bar = Bounds::new(
                        point(snap(rect.center().x - px(4.)), snap(rect.center().y + px(dy))),
                        size(snap(px(8.)), snap(px(1.))),
                    );
                    window.paint_quad(fill(bar, if hot {accent} else {dot_c}));
                }
                if let Some(hb) = &prepaint.grip_hb {
                    window.set_cursor_style(CursorStyle::OpenHand, hb);
                }
            }
        }
        // The grip sits OUTSIDE the editor div's bounds, so the div's own
        // mouse listeners never see a press on it — start the drag from a
        // window-level listener instead, gated on the grip's HITBOX (not the
        // bare rect): is_hovered respects occlusion, so a dialog/menu/popover
        // covering the gutter blocks the drag from starting through it.
        if let (Some((row, _)), Some(hb)) = (prepaint.grip, prepaint.grip_hb.clone()) {
            let editor = self.editor.clone();
            window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Bubble
                    && e.button == MouseButton::Left
                    && hb.is_hovered(window)
                {
                    editor.update(cx, |ed, cx| {
                        if ed.displayed_layout(window).is_none() {
                            return;
                        }
                        ed.begin_block_drag(row, e.position, window, cx);
                    });
                    cx.stop_propagation();
                }
            });
        }
        // Track the hovered grip row from a window-level listener — the
        // gutter sits outside the div, so its own on_mouse_move never fires
        // there. Every editor's listener sees every pointer move, so the
        // common miss (pointer nowhere near this editor) must stay cheap: a
        // read-only check first (grip_hover_row_at bails on the x band and
        // y range in O(1)), entity update only on an actual change — and no
        // listener at all for raw-view editors.
        if self.editor.read(cx).markdown_style.is_some() {
            let editor = self.editor.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, _w, cx| {
                if phase == gpui::DispatchPhase::Bubble {
                    let ed = editor.read(cx);
                    let gr = ed
                        .displayed_layout(_w)
                        .is_some()
                        .then(|| ed.grip_hover_row_at(e.position))
                        .flatten();
                    if gr != ed.grip_hover_row {
                        editor.update(cx, |ed, cx| {
                            ed.grip_hover_row = gr;
                            cx.notify();
                        });
                    }
                }
            });
        }
        // While a drag is live the pointer usually travels down the GUTTER —
        // still outside the div, where its on_mouse_move / on_mouse_up never
        // fire — so track the boundary and land the drop from window-level
        // listeners too (the div's own handlers cover in-bounds travel; both
        // paths take/compare the same state, so double delivery is a no-op).
        if self.editor.read(cx).line_drag.is_some() {
            let editor = self.editor.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, _w, cx| {
                if phase == gpui::DispatchPhase::Bubble {
                    editor.update(cx, |ed, cx| {
                        ed.track_block_drag(e, _w, cx);
                    });
                }
            });
            let editor = self.editor.clone();
            window.on_mouse_event(move |e: &MouseUpEvent, phase, _w, cx| {
                if phase == gpui::DispatchPhase::Bubble && e.button == MouseButton::Left {
                    editor.update(cx, |ed, cx| {
                        ed.finish_block_drag(e.position, _w, cx);
                    });
                }
            });
        }

        let wrapped = std::mem::take(&mut prepaint.wrapped);
        let line_tops = std::mem::take(&mut prepaint.line_tops);
        let line_heights = std::mem::take(&mut prepaint.line_heights);
        let offset_maps = std::mem::take(&mut prepaint.maps);
        let widget_rows: Vec<bool> = prepaint
            .widgets
            .iter()
            .enumerate()
            .map(|(i, w)| w.is_some() || prepaint.tables.get(i).is_some_and(Option::is_some))
            .collect();
        let table_rows = std::mem::take(&mut prepaint.tables);
        let line_insets = std::mem::take(&mut prepaint.line_insets);
        let chip_rows: Vec<Option<(SharedString, bool)>> = prepaint
            .widgets
            .iter()
            .map(|w| match w {
                Some(Block::Chip { src, wiki, .. }) => Some((src.clone(), *wiki)),
                _ => None,
            })
            .collect();
        // Code-card chrome: the language tag + Copy button laid out in prepaint.
        // Each label sits on an opaque pill of the card color so it stays
        // readable over a long first line; hover brightens it.
        let mut code_chip_rects = Vec::new();
        for chip in &prepaint.code_chips {
            for (bounds_, text, hb) in [
                (chip.lang_bounds, &chip.lang_text, chip.lang_hb.as_ref()),
                (chip.copy_bounds, &chip.copy_text, Some(&chip.copy_hb)),
            ] {
                let hovered = hb.is_some_and(|h| h.is_hovered(window));
                window.paint_quad(PaintQuad {
                    bounds: bounds_,
                    corner_radii: Corners::all(px(1.)),
                    background: chip.bg.into(),
                    border_widths: Edges::all(px(0.)),
                    border_color: chip.fg,
                    border_style: BorderStyle::Solid,
                });
                let color = if hovered { text_color } else { chip.fg };
                let run = TextRun {
                    len: text.len(),
                    font: font.clone(),
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window
                    .text_system()
                    .shape_line(text.clone(), px(13.), &[run], None);
                let _ = shaped.paint(
                    point(
                        bounds_.origin.x + (bounds_.size.width - shaped.width()) / 2.,
                        bounds_.origin.y + px(1.),
                    ),
                    bounds_.size.height - px(2.),
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                if let Some(hb) = hb {
                    window.set_cursor_style(CursorStyle::PointingHand, hb);
                }
            }
            code_chip_rects.push(CodeChipHit {
                lang: chip.lang_bounds,
                copy: chip.copy_bounds,
                fence_row: chip.fence_row,
            });
        }

        // Hovering an inline link shows a hand, like the reading view (the
        // hitboxes come from prepaint; cursor styles must be set during paint).
        for hb in &prepaint.link_grips {
            window.set_cursor_style(CursorStyle::PointingHand, hb);
        }
        for hb in &prepaint.prop_pill_grips {
            window.set_cursor_style(CursorStyle::PointingHand, hb);
        }
        for hb in &prepaint.inline_image_grips {
            window.set_cursor_style(CursorStyle::PointingHand, hb);
        }
        self.editor.update(cx, |editor, cx| {
            editor.compensated.set(false);
            if let Some(observer) = &editor.visible_images {
                if !window.is_visible() {
                    visible_images.clear();
                }
                observer(&visible_images, cx);
            }
            let available = bounds.size.width - px(2. * TABLE_GUTTER);
            editor.table_scroll_x.retain(|header, sx| {
                let Some(t) = table_rows
                    .get(*header)
                    .and_then(Option::as_ref)
                    .filter(|t| t.is_header)
                else {
                    return false;
                };
                let max = table_overflow(t.col_widths.iter().copied().sum(), available);
                *sx = sx.clamp(0., f32::from(max));
                *sx > 0.
            });
            let previous_ink = editor.find_ink(window);
            let resized = editor.layout.stamp.is_some_and(|previous| {
                previous.viewport != prepaint.stamp.viewport
            });
            editor.layout = PublishedLayout {
                find_projection: prepaint.find_projection.take(),
                stamp: Some(prepaint.stamp),
                caret: painted_caret,
                wrapped,
                line_tops,
                line_heights,
                wrap_rows: std::mem::take(&mut prepaint.wrap_rows),
                widget_rows,
                offset_maps,
                chip_rows,
                line_insets,
                rtl_rows: std::mem::take(&mut prepaint.rtl),
                table_rows,
                image_rects,
                inline_math_rects,
                prop_pill_rects,
                link_rects: std::mem::take(&mut prepaint.link_rects),
                prop_row_rects,
                checkbox_rects,
                marker_indents,
                table_thumbs: prepaint.table_thumbs.iter().map(|(t, _)| *t).collect(),
                code_chip_rects,
                table_col_resize_rects,
                code_card_rects: std::mem::take(&mut prepaint.code_card_rects),
                alert_fold_rects,
                heading_fold_rects,
                heading_row_rects: std::mem::take(&mut prepaint.heading_row_rects),
                table_handles,
                table_hover_zones,
                last_bounds: Some(bounds),
                line_height: base_lh,
                font_size,
                paint_font: Some(font.clone()),
            };
            if previous_ink != editor.find_ink(window) {
                // Parent rendered before this publication. Refresh its status once.
                window.defer(cx, |w, _| w.refresh());
            }
            if let Some(before) = editor.resize_follow.take()
                && resized
                && editor.follow_caret.is_none()
                && editor
                    .viewport_scroll
                    .as_ref()
                    .is_some_and(|s| s.offset() == before)
            {
                editor.follow_caret = Some(RevealProgress::default());
            }
            if let Some(mut progress) = editor.follow_caret.take()
                && editor.reveal_active_endpoint(&mut progress, window, cx)
                    == RevealResult::AwaitPaint
            {
                editor.follow_caret = Some(progress);
            }
        });
    }
}

/// Shape `text` into wrapped lines at `wrap_width` (one [`WrappedLine`] per
/// logical line, each carrying its own wrap boundaries). Empty on a shaping
/// error, so the editor degrades to blank rather than panicking.
fn shape_all(
    window: &mut Window,
    text: &SharedString,
    font_size: Pixels,
    font: Font,
    color: Hsla,
    wrap_width: Option<Pixels>,
) -> Vec<WrappedLine> {
    let run = TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let runs: &[TextRun] = if text.is_empty() {
        &[]
    } else {
        std::slice::from_ref(&run)
    };
    window
        .text_system()
        .shape_text(text.clone(), font_size, runs, wrap_width, None)
        .map(|lines| lines.into_vec())
        .unwrap_or_default()
}

/// Fit-to-width display size for an inline image from its natural (device) size:
/// cap to the content width (or an explicit `{width=N}`), preserving aspect.
fn block_img(
    img: Arc<RenderImage>,
    width_attr: Option<f32>,
    wrap_width: Option<Pixels>,
    scale_factor: f32,
) -> Option<BlockImg> {
    let dev = img.size(0);
    let (dw, dh) = (dev.width.0 as f32, dev.height.0 as f32);
    if dw <= 0. || dh <= 0. || scale_factor <= 0. {
        return None;
    }
    let natural_w = dw / scale_factor;
    let avail = wrap_width.map_or(natural_w, f32::from);
    let target_w = width_attr.unwrap_or(natural_w).min(avail).max(1.);
    Some(BlockImg {
        img,
        width: px(target_w),
        height: px(target_w * dh / dw),
        resizable: true,
        align: MathAlign::Left, // images stay left; math overrides with its marker
    })
}

/// An inline image's painted size: the saved `BlockImg` size, unless its grip is
/// being dragged (`resize.line == line`), in which case the live drag width wins
/// and the height scales with it (aspect preserved). Used by both the prepaint
/// (grip hitbox) and the paint (image + grip), so the preview stays consistent.
fn image_display_size(w: &BlockImg, resize: Option<ImageResize>, line: usize) -> (Pixels, Pixels) {
    match resize {
        Some(r) if r.line == line => (px(r.width), w.height * (r.width / f32::from(w.width))),
        _ => (w.width, w.height),
    }
}

/// Horizontal text inset for a row from its decorations: [`CODE_INSET`] inside a
/// fenced code block, else the gutter mark's inset (blockquote/list), else zero.
/// At most one applies per line.
fn row_inset(bg: Option<CodeBg>, mark: Option<LineMark>) -> Pixels {
    if bg.is_some() {
        px(CODE_INSET)
    } else {
        mark.map_or(px(0.), LineMark::inset)
    }
}

/// The reserved vertical gap above (`.0`) and below (`.1`) a row, from its
/// code-block background: [`CODE_PAD`] above the block's first line and below its
/// last. Added to the line tops + total height so the padded box has real layout
/// space and never overlaps adjacent lines.
fn code_pads(bg: Option<CodeBg>) -> (Pixels, Pixels) {
    match bg {
        Some(cb) => (
            if cb.top { px(CODE_PAD) } else { px(0.) },
            if cb.bottom { px(CODE_PAD) } else { px(0.) },
        ),
        None => (px(0.), px(0.)),
    }
}

/// A row's full reserved gap above (`.0`) and below (`.1`): the code-block pads
/// plus a table's gutter rows (above the header for the column "−" handles,
/// below the last row for the add-row "+" strip). ONE function shared by the
/// measured layout and prepaint so they can never disagree — when they did
/// (measure missed the table gutters), the element laid out ~2×TABLE_GUTTER
/// shorter per table than it painted, and clicks over the shortfall never
/// reached the editor (the add-row "+" strip's dead bottom half).
fn line_pads(bg: Option<CodeBg>, table: Option<&TableRow>) -> (Pixels, Pixels) {
    let (mut top, mut bot) = code_pads(bg);
    if let Some(t) = table {
        if t.is_header {
            top += px(TABLE_GUTTER);
        }
        if t.is_last {
            bot += px(TABLE_GUTTER);
        }
    }
    (top, bot)
}

/// Splice inline `$…$` spacers into one line's shaped output. For each formula whose raster is
/// ready (`block_math`) and that the caret isn't inside (left raw for editing), reserve a spacer
/// of whole spaces ≥ the raster's text-em width and record where to paint it. The raster is
/// rasterized at `em`; scaling by `fs/em` puts it at this line's text size. Returns the
/// (possibly unchanged) display/runs/map plus the line's formula placements.
#[allow(clippy::too_many_arguments)]
fn shape_inline_math(
    window: &mut Window,
    line: &str,
    line_start: usize,
    disp: String,
    runs: Vec<TextRun>,
    map: Vec<usize>,
    caret_col: Option<usize>,
    base_font: &Font,
    fs: Pixels,
    block_math: &BlockMathFn,
    em: f32,
) -> (String, Vec<TextRun>, Vec<usize>, Vec<InlineMath>) {
    let spans = markdown_syntax::inline_math_spans(line);
    if spans.is_empty() || em <= 0. {
        return (disp, runs, map, Vec::new());
    }
    let space_w = f32::from(measure_width(window, " ", base_font, fs)).max(1.);
    let scale = f32::from(fs) / em;
    let mut formulas: Vec<(Range<usize>, usize)> = Vec::new();
    let mut imgs: Vec<(Arc<RenderImage>, Pixels, Pixels, SharedString)> = Vec::new();
    for span in spans {
        // A caret STRICTLY inside the span keeps it raw (a fallback — normally arrowing/clicking
        // into a formula opens its structural editor before the caret lands here). A caret AT a
        // boundary (just before/after the `$…$`, e.g. after exiting the editor) leaves it
        // rendered, so sitting beside a formula doesn't flip it to raw.
        if caret_col.is_some_and(|c| span.start < c && c < span.end) {
            continue;
        }
        let latex = markdown_syntax::inline_math_latex(line, &span);
        let Some((img, lw, lh)) = block_math(latex) else {
            continue; // not yet rasterized — leave the raw source until it lands
        };
        if lw <= 0. || lh <= 0. {
            continue;
        }
        // The provider's logical size, scaled from the typeset em down to text
        // size — no window-scale-factor division (see [`BlockMathFn`]).
        let (w, h) = (lw * scale, lh * scale);
        let n = ((w / space_w).ceil() as usize).max(1);
        let latex: SharedString = latex.to_string().into();
        formulas.push((span, n));
        imgs.push((img, px(w), px(h), latex));
    }
    if formulas.is_empty() {
        return (disp, runs, map, Vec::new());
    }
    let gap = TextRun {
        len: 0,
        font: base_font.clone(),
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let (nd, nr, nm, places) =
        markdown_syntax::splice_inline_math(&disp, &runs, &map, &formulas, &gap);
    debug_assert_eq!(places.len(), imgs.len());
    let inline = places
        .into_iter()
        .zip(imgs)
        .map(|(p, (img, width, height, latex))| InlineMath {
            display_off: p.display_off,
            len: p.len,
            // Absolute byte range in the document, for hit-test / seating / commit.
            source: line_start + p.source.start..line_start + p.source.end,
            latex,
            img,
            width,
            height,
        })
        .collect();
    (nd, nr, nm, inline)
}

/// Inline `![](src)` images: swap each ready image's glyphs for a spacer to
/// paint the raster over, reusing the inline-math machinery — the returned
/// [`InlineMath`] entries carry an empty `latex` (so the click-to-edit path
/// treats them as images, not formulas). A caret strictly inside an image's
/// `![…](…)` leaves it raw for editing. Sizing matches the reader: ~40px tall,
/// capped 240px wide, aspect from the raster's pixels.
#[allow(clippy::too_many_arguments)]
fn shape_inline_images(
    window: &mut Window,
    line: &str,
    line_start: usize,
    disp: String,
    runs: Vec<TextRun>,
    map: Vec<usize>,
    caret_col: Option<usize>,
    base_font: &Font,
    fs: Pixels,
    block_image: &BlockImageFn,
) -> (String, Vec<TextRun>, Vec<usize>, Vec<InlineMath>) {
    let spans = markdown_syntax::inline_image_spans(line);
    if spans.is_empty() {
        return (disp, runs, map, Vec::new());
    }
    let space_w = f32::from(measure_width(window, " ", base_font, fs)).max(1.);
    let mut places: Vec<(Range<usize>, usize)> = Vec::new();
    let mut imgs: Vec<(Arc<RenderImage>, Pixels, Pixels)> = Vec::new();
    for (full, src) in spans {
        if caret_col.is_some_and(|c| full.start < c && c < full.end) {
            continue; // editing the raw `![](src)`
        }
        let Some(img) = block_image(&line[src]) else {
            continue; // remote / PDF / not-yet-decoded → leave raw
        };
        let sz = img.size(0);
        let (pw, ph) = (sz.width.0 as f32, sz.height.0 as f32);
        if pw <= 0. || ph <= 0. {
            continue;
        }
        let mut h = 40.0_f32;
        let mut w = h * pw / ph;
        if w > 240. {
            let s = 240. / w;
            w *= s;
            h *= s;
        }
        let n = ((w / space_w).ceil() as usize).max(1);
        places.push((full, n));
        imgs.push((img, px(w), px(h)));
    }
    if places.is_empty() {
        return (disp, runs, map, Vec::new());
    }
    let gap = TextRun {
        len: 0,
        font: base_font.clone(),
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let (nd, nr, nm, placed) =
        markdown_syntax::splice_inline_math(&disp, &runs, &map, &places, &gap);
    let inline = placed
        .into_iter()
        .zip(imgs)
        .map(|(p, (img, width, height))| InlineMath {
            display_off: p.display_off,
            len: p.len,
            source: line_start + p.source.start..line_start + p.source.end,
            latex: SharedString::default(), // empty = image, not a formula
            img,
            width,
            height,
        })
        .collect();
    (nd, nr, nm, inline)
}

/// The WYSIWYG layout pass: shape `content` line-by-line so each logical line
/// can use its own font size (headings are larger — W2) and a standalone image
/// line can render as the image (W4). Returns, per logical line: the shaped
/// source [`WrappedLine`], its row height, and `Some(BlockImg)` when it paints
/// as an image. `md` drives the per-line size + inline styling (`None` = the
/// raw view: base size, no widgets); `diagnostics` are clipped + shifted to
/// each line. The caret's line (`caret_row`) always shows source, so an image
/// stays editable ("raw on caret"). A single line always shapes to one wrapped
/// line (incl. empty), so the counts match the logical lines and blank rows
/// stay positionable.
#[allow(clippy::too_many_arguments)]
fn shape_document(
    window: &mut Window,
    editor: &EditorState,
    base_font: &Font,
    base_color: Hsla,
    base_font_size: Pixels,
    diagnostics: &[Diagnostic],
    md: Option<&SyntaxStyle>,
    wrap_width: Option<Pixels>,
    caret_row: Option<usize>,
    block_image: Option<&BlockImageFn>,
    block_chip: Option<&BlockChipFn>,
    embed_view: Option<&EmbedViewFn>,
    block_mermaid: Option<&BlockMermaidFn>,
    block_math: Option<&BlockMathFn>,
    code_highlight: Option<&CodeHighlightFn>,
    tab_indent: usize,
    // The em the `block_math` provider rasterizes at, so inline `$…$` formulas can reuse those
    // rasters scaled to text size. `None` disables inline math.
    block_math_em: Option<f32>,
    editing_math: Option<(usize, usize, Pixels)>,
    scale_factor: f32,
    // The selected byte range; a line it touches keeps full source (markers
    // shown), the rest hide their markers (W6, reveal-on-caret).
    selection: (usize, usize),
    // An in-progress grip resize: the dragged image is *sized* to its live width
    // here (driving its row height) so the layout reflows live, rather than the
    // image painting over a stale, saved-size row.
    resize: Option<ImageResize>,
    // An in-progress column-border drag: that column takes the live width.
    col_resize: Option<TableColResize>,
    // The content's cached structural scans (see [`ScanData`]).
    scan: &ScanData,
    // Cross-frame shaping caches (see [`ShapeCaches`]).
    caches: &ShapeCaches,
    // The shaping window, in element-local y (quantized, one frame stale):
    // plain lines wholly outside it may skip shaping when their height is
    // cached. `None` = shape everything (first frame, raw view).
    band: Option<(Pixels, Pixels)>,
    // Collapsed headings (trimmed source lines) — their section lines fold to
    // height 0 like a folded callout's body.
    folded_headings: &std::collections::HashSet<String>,
) -> ShapedDoc {
    let mut out = ShapedDoc::default();
    let appearance = &editor.appearance;
    let ratio = appearance.ratio();
    let base_lh = base_font_size * ratio;
    // Grid rows still publish their real, unwrapped source geometry. Within this
    // shaping pass the window, font and palette are fixed. Identical raw rows
    // with equivalent shaping runs can share that immutable GPUI allocation.
    let mut grid_lines = std::collections::HashMap::new();
    let content = &editor.content;
    let starts = editor.line_starts();
    // Each logical row contributes one entry to every row vector, including a trailing empty row.
    let row_count = starts.len();
    // Only custom spacing needs a gap per source row during shaping. Reuse
    // this allocation for the published tops after the block pads are known.
    let mut gaps = if md.is_some() && appearance.has_spacing() {
        vec![px(0.); row_count]
    } else {
        Vec::new()
    };
    out.wrapped.reserve_exact(row_count);
    out.heights.reserve_exact(row_count);
    out.widgets.reserve_exact(row_count);
    out.backgrounds.reserve_exact(row_count);
    out.tables.reserve_exact(row_count);
    out.maps.reserve_exact(row_count);
    out.marks.reserve_exact(row_count);
    out.inline_maths.reserve_exact(row_count);
    out.wrap_rows.reserve_exact(row_count);
    out.rtl_rows.reserve_exact(row_count);

    // Ordered items paint their computed CommonMark position, not their
    // literal source digits (the reader renumbers the same way).
    let ordered_nums = &scan.ordered;
    // Rows a (non-empty) selection touches. A selected block reveals its raw
    // source just like the caret's block does, so what's highlighted is what a
    // copy carries — the per-line pass below already reveals inline markers on
    // selected lines; rendered BLOCKS (math, mermaid, panels, fences) need the
    // same region-wide, or a sweep silently selects invisible `$$`/fence text.
    let sel_rows: Option<Range<usize>> = (selection.0 != selection.1).then(|| {
        let (a, b) = (
            selection.0.min(selection.1).min(content.len()),
            selection.0.max(selection.1).min(content.len()),
        );
        let row_of = |off: usize| editor.row_col(off).0;
        row_of(a)..row_of(b) + 1
    });
    let sel_hits = |r: &Range<usize>| {
        sel_rows
            .as_ref()
            .is_some_and(|s| s.start < r.end && r.start < s.end)
    };
    // ```mermaid blocks ready to render as a diagram: the caret is outside the
    // block and the host has a rendered bitmap. The diagram paints on the block's
    // first line; the rest collapse. Caret inside / still rendering → raw code.
    let mermaid: Vec<(Range<usize>, BlockImg)> = match block_mermaid.filter(|_| md.is_some()) {
        Some(f) => scan
            .mermaid
            .iter()
            .filter(|(range, _)| {
                caret_row.is_none_or(|cr| !range.contains(&cr)) && !sel_hits(range)
            })
            .cloned()
            .filter_map(|(range, source)| {
                // Sized by the provider's logical dimensions, like math below —
                // never texture pixels ÷ window scale factor.
                let (img, lw, lh) = f(&source)?;
                if lw <= 0. || lh <= 0. {
                    return None;
                }
                let w = lw.min(wrap_width.map_or(lw, f32::from)).max(1.);
                Some((
                    range,
                    BlockImg {
                        img,
                        width: px(w),
                        height: px(w * lh / lw),
                        // No grip: there's no `{width=N}` to persist on a fence
                        // line (the old grip silently no-oped on release).
                        resizable: false,
                        align: MathAlign::Left,
                    },
                ))
            })
            .collect(),
        None => Vec::new(),
    };
    // $$…$$ math blocks ready to render: caret outside + a typeset bitmap ready. Like
    // mermaid, the equation paints on the block's first line, the rest collapse.
    let math: Vec<(Range<usize>, BlockImg)> = match block_math.filter(|_| md.is_some()) {
        Some(f) => scan
            .math
            .iter()
            .filter(|r| caret_row.is_none_or(|cr| !r.range.contains(&cr)) && !sel_hits(&r.range))
            .cloned()
            .filter_map(|r| {
                // Sized by the provider's logical dimensions — NOT texture pixels
                // ÷ window scale factor (see [`BlockMathFn`]: the raster's density
                // is fixed, so that division is only correct on a 2× display).
                let (img, lw, lh) = f(&r.source)?;
                if lw <= 0. || lh <= 0. {
                    return None;
                }
                let w = lw.min(wrap_width.map_or(lw, f32::from)).max(1.);
                // Math renders at its natural typeset size — no resize grip (nothing to
                // persist a width to, and it goes inline eventually). It carries its
                // horizontal alignment (centered by default) for the paint to honor.
                Some((
                    r.range,
                    BlockImg {
                        img,
                        width: px(w),
                        height: px(w * lh / lw),
                        resizable: false,
                        align: r.align,
                    },
                ))
            })
            .collect(),
        None => Vec::new(),
    };
    // `key:: value` property runs → two-column panels (reader parity). Like a
    // math block, the panel paints on the region's first line and the rest of
    // its lines collapse; the caret entering the region is filtered out here so
    // the raw source shows for editing.
    let props: Vec<(Range<usize>, PropPanel)> = match md {
        Some(st) => scan
            .props
            .iter()
            .filter(|r| caret_row.is_none_or(|cr| !r.contains(&cr)) && !sel_hits(r))
            .cloned()
            .map(|r| {
                let panel = build_prop_panel(
                    editor,
                    &r,
                    window,
                    base_font,
                    base_font_size,
                    st.marker,
                    base_color,
                    st.tag,
                    st.link,
                    st.property_icon.as_ref(),
                );
                (r, panel)
            })
            .collect(),
        None => Vec::new(),
    };
    // Folded callouts (`> [!NOTE]-`): each region's BODY lines collapse (the
    // marker line stays, painting the label + chevron) unless the caret is
    // inside the region — reveal-on-caret, so arrowing in unfolds for editing.
    let mut alert_folds: Vec<Range<usize>> = if md.is_some() {
        scan.alert_folds
            .iter()
            .filter(|(r, folded)| *folded && caret_row.is_none_or(|cr| !r.contains(&cr)))
            .map(|(r, _)| r.clone())
            .collect()
    } else {
        Vec::new()
    };
    // Collapsed heading sections fold the same way: the heading line stays
    // (its chevron paints there), the section's lines go to height 0, and the
    // caret STRICTLY INSIDE THE BODY reveals — the fold state itself is
    // view-local (`EditorState::folded_headings`), not in the source. Unlike a
    // callout (whose marker line reveals its body — that's how you reach the
    // fold char), the caret sitting on the heading line itself must not
    // reveal: it's exactly where the caret lands after clicking around a
    // section you then fold.
    if md.is_some() && !folded_headings.is_empty() {
        alert_folds.extend(
            markdown_syntax::heading_fold_regions(content, folded_headings)
                .into_iter()
                .filter(|r| caret_row.is_none_or(|cr| cr <= r.start || cr >= r.end)),
        );
    }
    // `<!-- math:ALIGN -->` marker lines to hide (revealed only when the caret lands on them),
    // like table style markers.
    let math_marker_lines: Vec<usize> = if md.is_some() {
        scan.math.iter().filter_map(|r| r.marker_line).collect()
    } else {
        Vec::new()
    };
    // Table regions (W4c); content-fit column widths shared by each region's rows.
    let regions: &[markdown_syntax::TableRegion] = if md.is_some() { &scan.tables } else { &[] };
    // Shared component of the per-line run-cache key (see `CachedLineRuns`).
    let run_epoch = line_run_epoch(base_font, base_color, md);
    // A plain 8 KiB line already owns a 64 KiB usize map on x64. The
    // ordinary entry-count limit can otherwise retain dozens of these per
    // logical row, even when only the caret moved.
    const LONG_ROW: usize = 8 * 1024;
    // Per-row content-key memo, valid for this (scan generation, epoch).
    let row_keys_epoch = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        scan.generation.hash(&mut h);
        run_epoch.hash(&mut h);
        Some(h.finish())
    };
    {
        let mut rk = caches.row_keys.borrow_mut();
        if rk.0 != row_keys_epoch || rk.1.len() != starts.len() {
            *rk = (row_keys_epoch, vec![None; starts.len()]);
            let mut runs = caches.line_runs.borrow_mut();
            caches.long_runs.borrow_mut().retain(|&row, key| {
                let bytes = starts.get(row).map_or(0, |from| {
                    starts.get(row + 1).copied().unwrap_or(content.len()) - *from
                });
                if bytes < LONG_ROW || runs.get(key).is_none_or(|c| c.src.len() / 2 > bytes) {
                    runs.remove(key);
                    return false;
                }
                true
            });
        }
    }
    // Keep intrinsic shaping separate from width allocation. Resizing a
    // window or dragging a column only needs the measured text widths.
    let region_cols = {
        let format = GridFormat {
            font: base_font.clone(),
            size: base_font_size,
            color: base_color,
            scale: scale_factor,
            window: window.window_handle(),
        };
        let mut metrics = caches.table_metrics.borrow_mut();
        if metrics.format.as_ref() != Some(&format) {
            metrics.format = Some(format);
            metrics.entries.clear();
            caches.region_cols.borrow_mut().take();
        }
        // A captured divider owns its siblings' painted widths. Use the same
        // basis for the preview and the eventual cols= edit on button-up.
        let captured = match editor.horizontal_drag.as_ref().map(|drag| &drag.target) {
            Some(DragTarget::Column { widths, .. }) if col_resize.is_some() => {
                Some(widths.as_slice())
            }
            _ => None,
        };
        let cols_key = RegionWidthsKey {
            generation: scan.generation,
            width: wrap_width,
            drag: col_resize,
            captured: captured.map(<[f32]>::to_vec),
        };
        let mut allocated = caches.region_cols.borrow_mut();
        if let Some((_, cols)) = allocated.as_ref().filter(|(k, _)| *k == cols_key) {
            cols.clone()
        } else {
            let available = wrap_width.map(|w| (w - px(TABLE_GUTTER * 2.)).max(px(0.)));
            let cols = std::rc::Rc::new(
                regions
                    .iter()
                    .map(|r| {
                        let end = starts.get(r.lines.end).copied().unwrap_or(content.len());
                        let source = &content[starts[r.lines.start]..end];
                        let entry = if let Some(entry) = metrics.entries.get_mut(source) {
                            entry
                        } else {
                            let widths = measure_table_columns(
                                editor, r, window, base_font, base_font_size, base_color, md,
                            );
                            metrics.entries.entry(source.into()).or_insert(MeasuredGrid {
                                generation: scan.generation,
                                metrics: widths,
                                allocated: None,
                            })
                        };
                        entry.generation = scan.generation;
                        let dragging = col_resize.filter(|drag| drag.header_row == r.lines.start);
                        if dragging.is_none()
                            && let Some(previous) = &entry.allocated
                            && previous.available == available
                            && previous.fixed == r.col_widths_attr
                            && previous.style == r.style
                        {
                            return previous.clone();
                        }
                        let columns = entry.metrics.allocate(available, |col| {
                            if let Some(drag) = dragging {
                                if drag.col == col {
                                    return Some(drag.width);
                                }
                                if let Some(widths) = captured {
                                    return widths.get(col).copied();
                                }
                            }
                            r.col_widths_attr.as_ref()?.get(col).copied()
                        });
                        let allocation = std::rc::Rc::new(AllocatedGrid {
                            columns,
                            available,
                            fixed: r.col_widths_attr.clone(),
                            style: r.style,
                            block: Default::default(),
                        });
                        if dragging.is_none() {
                            entry.allocated = Some(allocation.clone());
                        }
                        allocation
                    })
                    .collect::<Vec<_>>(),
            );
            metrics.entries.retain(|_, entry| entry.generation == scan.generation);
            *allocated = Some((cols_key, cols.clone()));
            cols
        }
    };
    let table_row_h = base_lh + px(12.);
    // Fenced-code-block tracking: collect a block's line indices (so its box can
    // be sized to its widest line + the first/last line marked for rounding) and
    // the running max line width.
    // Direction of the last line that had a strong character, so blank lines
    // between paragraphs inherit it (#66).
    let mut last_strong_rtl = false;
    let mut code_block: Vec<usize> = Vec::new();
    let mut code_w = px(0.);
    // Token colors per code line (line index → in-line ranges), from the host
    // highlighter: each fenced block with a language tag is highlighted whole
    // (tree-sitter-style engines need full-block context), then split per line.
    let line_highlights: std::collections::HashMap<usize, Vec<(Range<usize>, HighlightStyle)>> =
        match (code_highlight, md) {
            (Some(hl), Some(_)) => {
                let mut map = std::collections::HashMap::new();
                let mut i = 0;
                while i < starts.len() {
                    let Some(lang) = editor.line_str(i).trim_start().strip_prefix("```") else {
                        i += 1;
                        continue;
                    };
                    let lang = lang.trim();
                    let mut j = i + 1;
                    while j < starts.len() && !editor.line_str(j).trim_start().starts_with("```") {
                        j += 1;
                    }
                    // Mermaid blocks render as diagrams, not code.
                    if !lang.is_empty() && lang != "mermaid" && j > i + 1 {
                        let block = &content[starts[i + 1]..editor.line_end(j - 1)];
                        let ranges = hl(lang, block);
                        for row in i + 1..j {
                            let start = starts[row] - starts[i + 1];
                            let end = start + editor.line_str(row).len();
                            let in_line: Vec<(Range<usize>, HighlightStyle)> = ranges
                                .iter()
                                .filter_map(|(r, style)| {
                                    let (a, b) = (r.start.max(start), r.end.min(end));
                                    // `then` (lazy), not `then_some`: the arg is
                                    // evaluated eagerly, and `b - start` underflows
                                    // for a token wholly before this line.
                                    (a < b).then(|| (a - start..b - start, *style))
                                })
                                .collect();
                            if !in_line.is_empty() {
                                map.insert(row, in_line);
                            }
                        }
                    }
                    i = j + 1;
                }
                map
            }
            _ => std::collections::HashMap::new(),
        };
    let mut in_fence = false;
    // Active GitHub alert run (`> [!NOTE]` …): set by a marker line, carried
    // while blockquote lines continue, cleared by anything else — so every
    // line of the alert gets the kind's bar color.
    // (marker indentation, body indentation, projected prefix, visual inset)
    let mut list_bodies: Vec<(usize, usize, usize, Pixels)> = Vec::new();
    let mut alert_run: Option<Hsla> = None;
    let mut y_acc = px(0.);
    let mut table_index = 0;
    let independent_grids = diagnostics.is_empty() && editing_math.is_none()
        && mermaid.is_empty() && math.is_empty() && props.is_empty() && alert_folds.is_empty();
    #[cfg(test)]
    let independent_grids = independent_grids && !caches.force_eager.get();
    let mut recording = None;
    let mut source_rows = starts.iter().copied().enumerate();
    while let Some((idx, line_start)) = source_rows.next() {
        // Both the source rows and the nonoverlapping table regions are ordered.
        // The next region also owns its optional marker just above the header.
        while regions.get(table_index).is_some_and(|r| r.lines.end <= idx) {
            table_index += 1;
        }
        let region = regions.get(table_index);
        let line = editor.line_str(idx);
        let line_end = line_start + line.len();
        // Estimate for the windowed shaping decision. Final positions also include
        // code-box end caps resolved after scanning the closing fence.
        if idx > 0 {
            let (tp, bp) = line_pads(out.backgrounds[idx - 1], out.tables[idx - 1].as_ref());
            y_acc += tp + bp + out.heights[idx - 1] * out.wrap_rows[idx - 1] as f32;
            if let Some(gap) = gaps.get(idx - 1) {
                y_acc += *gap;
            }
        }

        // A complete table has row-local projections. Its source
        // (including the separator), width policy and format selected the
        // allocation above. A fence, reveal, fold or child layout takes the
        // ordinary path. Do not borrow geometry from a prior screen position.
        if independent_grids && !in_fence && code_block.is_empty()
            && let Some(grid) = region.filter(|r| r.lines.start == idx)
            && caret_row != Some(idx + 1)
            && !sel_hits(&grid.lines)
            && !col_resize.is_some_and(|drag| drag.header_row == idx)
            && out.wrapped.len() == idx
        {
            let caret = caret_row.filter(|row| grid.lines.contains(row))
                .map(|_| selection.0 - line_start);
            if let Some(block) = region_cols[table_index].block.borrow().upgrade()
                .filter(|previous| previous.caret == caret
                    && previous.presentation == editor.presentation_revision)
            {
                let count = block.rows.len();
                out.append_grid(&block, &mut y_acc);
                if let Some(rtl) = block.outgoing_rtl {
                    last_strong_rtl = rtl;
                }
                alert_run = None;
                list_bodies.clear();
                source_rows.nth(count - 2); // header already consumed; every grid has a separator
                continue;
            }
            recording = Some((grid.lines.clone(), caret));
        }

        // A ready mermaid block renders as its diagram (on the first line) with the
        // rest of the block collapsed — bypassing the normal per-line handling. Its
        // ``` fences still toggle `in_fence` so later code blocks track correctly.
        if let Some((range, bi)) = mermaid.iter().find(|(r, _)| r.contains(&idx)) {
            if line.trim_start().starts_with("```") {
                in_fence = !in_fence;
            }
            let (h, widget) = if idx == range.start {
                (bi.height, Some(Block::Image(bi.clone())))
            } else {
                (px(0.), None)
            };
            out.push_placeholder(window, base_font_size, wrap_width, h, widget, None, 1);
            alert_run = None;
            continue;
        }

        // An in-line-edited $$ block reserves a fixed gap; the host paints the live editor
        // there (positioned from this line's top/height). Takes precedence over the image.
        if let Some((start_row, end_row, gap_h)) = editing_math
            && (start_row..=end_row).contains(&idx)
        {
            let h = if idx == start_row { gap_h } else { px(0.) };
            out.push_placeholder(window, base_font_size, wrap_width, h, None, None, 1);
            alert_run = None;
            continue;
        }

        // A ready $$…$$ math block renders as its equation on the first line, the rest
        // collapsed. Unlike mermaid it's not a ``` fence, so it never toggles `in_fence`.
        if let Some((range, bi)) = math.iter().find(|(r, _)| r.contains(&idx)) {
            let (h, widget) = if idx == range.start {
                (bi.height, Some(Block::Image(bi.clone())))
            } else {
                (px(0.), None)
            };
            out.push_placeholder(window, base_font_size, wrap_width, h, widget, None, 1);
            alert_run = None;
            continue;
        }

        // A standalone `![[target]]` transclusion the host can render reserves
        // a gap the height the host asked for — the embed view overlays it
        // (see `embed_overlays`). Raw on caret; an unresolved target falls
        // through to the chip below.
        if md.is_some()
            && caret_row != Some(idx)
            && let Some(inner) = zorite_markdown::syntax::embed_line(line)
            && let Some(h) = embed_view.and_then(|f| f(inner).map(|(_, h)| h))
        {
            out.push_placeholder(window, base_font_size, wrap_width, h, None, None, 1);
            continue;
        }

        // A folded callout's body lines collapse (height 0); its marker line
        // falls through to normal handling, painting the label + chevron. The
        // caret entering the region reveals it (filtered above).
        if alert_folds
            .iter()
            .any(|r| r.contains(&idx) && idx != r.start)
        {
            out.push_placeholder(window, base_font_size, wrap_width, px(0.), None, None, 1);
            continue;
        }

        // A property panel renders on the region's first line; the rest collapse.
        // (Like math, the region is filtered out above when the caret is inside,
        // so the raw `key:: value` lines show for editing.)
        if let Some((range, panel)) = props.iter().find(|(r, _)| r.contains(&idx)) {
            let (h, widget) = if idx == range.start {
                (panel.height, Some(Block::Properties(panel.clone())))
            } else {
                (px(0.), None)
            };
            out.push_placeholder(window, base_font_size, wrap_width, h, widget, None, 1);
            alert_run = None;
            continue;
        }

        // Fenced code block (W4b): a ``` line toggles the fence; the delimiter
        // lines + the lines between render as monospace code over a content-fit
        // background (delimiters dimmed). Code is literal — no inline scanning,
        // no heading size, no squiggles. Styling-mode only.
        let is_fence = md.is_some() && line.trim_start().starts_with("```");
        let is_code = md.is_some() && (in_fence || is_fence);
        // This line's alert membership: `(color, is_marker_line)`.
        let alert_line: Option<(Hsla, bool)> = if let Some(st) = md.filter(|_| !is_code) {
            match markdown_syntax::blockquote_prefix(line) {
                Some(plen) => {
                    if let Some(kind) = markdown_syntax::alert_kind(&line[plen..]) {
                        let c = st.alert_color(kind);
                        alert_run = Some(c);
                        Some((c, true))
                    } else {
                        alert_run.map(|c| (c, false))
                    }
                }
                None => {
                    alert_run = None;
                    None
                }
            }
        } else {
            alert_run = None;
            None
        };
        if is_fence {
            in_fence = !in_fence;
        }
        // A ``` fence line collapses (height 0, no text) unless the caret is in
        // its block — so a code block reads as just its boxed body (W6), with the
        // fences re-appearing while you edit inside it.
        // A fence stays hidden even while editing inside the block (the card's
        // language tag shows/edits the language) — it reveals only with the
        // caret or a selection on the fence line itself.
        let collapse_fence = is_fence && caret_row != Some(idx) && !sel_hits(&(idx..idx + 1));
        // A `<!-- table:STYLE -->` or `<!-- math:ALIGN -->` marker line collapses (hidden)
        // too, unless the caret lands on it — so the marker stays out of the way but editable.
        let collapse_marker = caret_row != Some(idx)
            && (region.is_some_and(|r| r.marker_line == Some(idx))
                || math_marker_lines.contains(&idx));

        // Leaving a code block: size the box to its widest line (+ the inset on
        // each side, like a table) and mark its last line so the box rounds + pads
        // its bottom edge. The vertical padding is grown into the painted quad, so
        // line geometry — and the caret — stay untouched.
        if !is_code && !code_block.is_empty() {
            let bw = code_w + px(2. * CODE_INSET);
            let last = *code_block.last().unwrap();
            for &bi in &code_block {
                if let Some(cb) = &mut out.backgrounds[bi] {
                    cb.width = bw;
                    cb.bottom = bi == last;
                }
            }
            code_block.clear();
            code_w = px(0.);
        }

        let fs = if is_code {
            base_font_size
        } else {
            base_font_size * md.map_or(1.0, |_| markdown_syntax::line_scale(line))
        };

        // Block widget (non-code): a standalone `![](src)` line that isn't the
        // caret's renders as a file chip (if the host classifies `src` as one,
        // e.g. a PDF) or else its decoded image, fit to width.
        // A renderable image: a standalone `![](src)` line, or the sole body of a
        // list item (`- ![](src)`). For the list case `marker_len` > 0, so the
        // image renders inset past the bullet (still painted by the gutter) and
        // sized to the remaining width — instead of the row collapsing to the
        // image (losing its bullet) or falling back to raw source.
        let img_row = (!is_code)
            .then(|| markdown_syntax::image_row(line))
            .flatten();
        let img_inset = match img_row {
            Some((_, _, marker_len)) if marker_len > 0 => {
                measure_width(window, &line[..marker_len], base_font, base_font_size)
            }
            _ => px(0.),
        };
        let wiki_image = img_row.is_some_and(|(_, _, marker)| crate::image_embed::image_embed(&line[marker..]).is_some());
        let widget: Option<Block> = if let Some(st) = md.filter(|_| !is_code)
            && img_row.is_none()
            && let Some(inner) = zorite_markdown::syntax::embed_line(line)
        {
            // A standalone `![[target]]` transclusion renders as a clickable
            // chip (`⧉ Note → anchor`) that opens/jumps to the source — the
            // reading view renders the full embedded content; nesting live
            // views inside the editor isn't feasible. Raw on caret, like a
            // file chip.
            let (target, _) = zorite_markdown::syntax::wiki_target_display(inner);
            (Some(idx) != caret_row).then(|| Block::Chip {
                src: target.to_string().into(),
                label: embed_chip_label(inner).into(),
                link: st.link,
                bg: st.code_bg,
                border: st.marker,
                height: fs * ratio + px(CHIP_PAD * 2.),
                wiki: true,
            })
        } else if let Some(st) = md
            && let Some((src, w_attr, _)) = img_row
        {
            if let Some(label) = block_chip.and_then(|f| f(src)) {
                // A chip's line still edits as text: the caret's own row reveals
                // raw source instead of the chip.
                (Some(idx) != caret_row).then(|| Block::Chip {
                    src: src.into(),
                    label,
                    link: st.link,
                    bg: st.code_bg,
                    border: st.marker,
                    height: fs * ratio + px(CHIP_PAD * 2.),
                    wiki: false,
                })
            } else {
                // An image renders even on the caret's own row — a Word-style
                // atomic object: the caret parks beside the picture (painted at
                // its edge) instead of revealing the markdown. Delete it via
                // Backspace/Delete or the right-click menu; WYSIWYG-off still
                // shows the raw source for hand-editing.
                let wiki = wiki_image;
                let editing = wiki && (caret_row == Some(idx) || (selection.0 != selection.1 && selection.0 < line_end && selection.1 > line_start));
                (!editing).then_some(block_image).flatten()
                    .and_then(|f| f(src))
                    .and_then(|img| {
                        // A live grip resize sizes the image to the drag width, so
                        // its row height tracks the drag and the layout reflows.
                        let width_attr = match resize {
                            Some(r) if r.line == idx => Some(r.width),
                            _ => w_attr,
                        };
                        block_img(
                            img,
                            width_attr,
                            wrap_width.map(|w| (w - img_inset).max(px(1.))),
                            scale_factor,
                        )
                    })
                    .map(|mut image| { if wiki { image.resizable = false; } Block::Image(image) })
            }
        } else {
            None
        };

        let sel_empty = selection.0 == selection.1;
        let caret_col = (sel_empty && selection.0 >= line_start && selection.0 <= line_end)
            .then(|| selection.0 - line_start);
        let sel_touches = !sel_empty && selection.0 <= line_end && selection.1 >= line_start;

        // Table row (W4c + cell editing): renders as a grid row; the caret on a
        // header/body row edits in place (caret rendered inside the cell). Only the
        // caret on the `|---|` separator drops the whole table to raw source (to
        // edit alignment), avoiding a broken outer box around a half-raw table.
        let table = region
            .filter(|r| r.lines.contains(&idx) && !is_code && caret_row != Some(r.lines.start + 1))
            .map(|r| {
                let is_header = idx == r.lines.start;
                let projection_key = {
                    use std::hash::{Hash, Hasher};
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    line.hash(&mut h);
                    run_epoch.hash(&mut h);
                    is_header.hash(&mut h);
                    caret_col.hash(&mut h);
                    sel_touches
                        .then(|| {
                            (
                                selection.0.saturating_sub(line_start),
                                selection.1.min(line_end) - line_start,
                            )
                        })
                        .hash(&mut h);
                    h.finish()
                };
                let cached = caches
                    .table_cells
                    .borrow()
                    .get(&projection_key)
                    .filter(|(source, _)| source == line)
                    .map(|(_, cells)| cells.clone());
                let (ranges, projected) = cached.unwrap_or_else(|| {
                    let ranges: std::rc::Rc<[_]> = markdown_syntax::table_cell_ranges(line).into();
                    let font = if is_header {
                        Font {
                            weight: FontWeight::BOLD,
                            ..base_font.clone()
                        }
                    } else {
                        base_font.clone()
                    };
                    let cells: std::rc::Rc<Vec<ProjectedCell>> = std::rc::Rc::new(
                        ranges
                            .iter()
                            .map(|range| {
                                let caret = caret_col
                                    .filter(|&c| c >= range.start && c <= range.end)
                                    .map(|c| c - range.start);
                                let selected = sel_touches
                                    && selection.0 < line_start + range.end
                                    && selection.1 > line_start + range.start;
                                project_cell(
                                    &line[range.clone()],
                                    &font,
                                    base_color,
                                    md,
                                    caret,
                                    selected,
                                )
                            })
                            .collect(),
                    );
                    let projection = (ranges, cells);
                    caches
                        .table_cells
                        .borrow_mut()
                        .insert(projection_key, (line.to_owned(), projection.clone()));
                    projection
                });
                TableRow::Local(Box::new(TableRowData {
                    projected,
                    projection_key,
                    cell_ranges: ranges,
                    aligns: r.aligns.clone(),
                    col_widths: region_cols[table_index].columns.widths.clone(),
                    pad: region_cols[table_index].columns.pad,
                    is_header: idx == r.lines.start,
                    is_separator: idx == r.lines.start + 1,
                    is_last: idx + 1 == r.lines.end,
                    // 0 for the first body row; None for the header/separator.
                    body_index: idx.checked_sub(r.lines.start + 2),
                    style: r.style,
                    border: md.map_or(base_color, |m| m.grid),
                    shade: md.map_or(hsla(0., 0., 0., 0.), |m| m.grid_shade),
                    rtl: r.rtl,
                }))
            });

        // A line shows full source while a non-empty selection touches it (so the
        // markers are visible to select) or styling is off. Otherwise its markers
        // are hidden — except, on the caret's own line, the single construct the
        // caret sits in is revealed (per-construct reveal, #5: finer than the old
        // whole-line reveal, so the rest of the line stays rendered).
        // An `![](src)` chip line shows full raw source while the caret is on it,
        // so editing reveals the whole `![](src)` rather than the per-construct
        // view. Image rows are exempt — they keep rendering the picture with the
        // caret parked beside it (Word-style; see the widget gate above).
        let chip_line =
            md.is_some() && img_row.is_some() && !matches!(widget, Some(Block::Image(_)));
        // Selected inline syntax reveals through `reveal_inline`; image embeds
        // use their full source instead of an atomic widget while selected.
        let full_source = (caret_col.is_some() && chip_line) || (sel_touches && wiki_image);
        // This line's diagnostics, clipped + shifted to line-local byte offsets —
        // used as spell-check squiggles whether the line shows source or hides its
        // markers.
        let line_diags: Vec<Diagnostic> = diagnostics
            .iter()
            .filter_map(|d| {
                let s = d.range.start.max(line_start);
                let e = d.range.end.min(line_end);
                (s < e).then(|| Diagnostic {
                    range: (s - line_start)..(e - line_start),
                })
            })
            .collect();
        // A deep list should still leave room to type after narrowing
        // the viewport. Only the displayed indent gives way.
        let fit_indent = |indent: Pixels, marker: Pixels| {
            wrap_width.map_or(indent, |w| {
                let room = w - marker - px(LIST_TEXT_GAP) - base_font_size * 2.;
                indent.min(room.max(px(0.)))
            })
        };
        let gutter: Option<(usize, LineMark)> = if let Some(st) = md.filter(|_| {
            // A list-item image keeps its bullet: allow the List gutter even
            // though the row also carries an (inset) image widget.
            !is_code && table.is_none() && (widget.is_none() || img_inset > px(0.))
        }) {
            if let Some(plen) = markdown_syntax::blockquote_prefix(line) {
                if let Some((kind, mlen, fold)) = markdown_syntax::alert_prefix(&line[plen..]) {
                    // The alert's marker line: hide `> [!NOTE] ` (the scan
                    // does the same) and paint a bold label in its place; a
                    // same-line body insets past the label's measured width.
                    let color = st.alert_color(kind);
                    let label_font = Font {
                        weight: FontWeight::BOLD,
                        ..base_font.clone()
                    };
                    let label_w = measure_width(window, kind.label(), &label_font, base_font_size);
                    // The icon (when the host supplies paths) sits before the
                    // label; both shift the same-line body's inset.
                    let icon_w = if st.alert_icons.is_some() {
                        base_font_size + px(6.)
                    } else {
                        px(0.)
                    };
                    // A foldable callout's chevron sits after the label and
                    // pushes any same-line body further right.
                    let chevron_x = px(QUOTE_INSET) + icon_w + label_w + px(8.);
                    let chevron_w = if fold.is_some() {
                        measure_width(window, "▾", base_font, base_font_size) + px(8.)
                    } else {
                        px(0.)
                    };
                    Some((
                        plen + mlen,
                        LineMark::Alert {
                            bar: color,
                            label: kind.label(),
                            kind,
                            text_inset: chevron_x + chevron_w,
                            fold,
                            chevron_x,
                        },
                    ))
                } else {
                    // Continuation lines of an alert keep its colored bar with
                    // normal body text; plain quotes are muted throughout.
                    let (bar, text) = match alert_line {
                        Some((c, _)) => (c, None),
                        None => (st.quote, Some(st.quote)),
                    };
                    Some((plen, LineMark::Quote { bar, text }))
                }
            } else if let Some((plen, indent, checked)) = markdown_syntax::task_prefix(line) {
                // Reader-style geometry: each nesting level advances by
                // marker + gap + (spaces × 4.5), not the raw spaces' width.
                let depth = indent as f32 / tab_indent.max(1) as f32;
                let box_w = base_font_size * CHECKBOX_SCALE;
                let level =
                    box_w + px(LIST_TEXT_GAP) + px(LIST_LEVEL_PER_SPACE) * tab_indent as f32;
                let bullet_x = fit_indent(level * depth, box_w);
                let text_inset = bullet_x + box_w + px(LIST_TEXT_GAP);
                Some((
                    plen,
                    LineMark::Check {
                        bullet_x,
                        text_inset,
                        checked,
                        color: st.quote,
                        accent: st.link,
                    },
                ))
            } else if let Some((plen, indent, ordered, _)) = markdown_syntax::list_prefix(line) {
                let depth = indent as f32 / tab_indent.max(1) as f32;
                let (num, _) = ordered_nums[idx];
                let delimiter = line.as_bytes()[plen - 2] as char;
                let glyph = if ordered {
                    // Keep decimal ordinals and the source delimiter at every depth.
                    format!("{num}{delimiter}")
                } else {
                    "\u{2022}".to_string()
                };
                let glyph_w = measure_width(window, &glyph, base_font, base_font_size);
                // The per-level step comes from a REPRESENTATIVE marker, not
                // this line's own glyph: sub-pixel width differences between
                // sibling numbers ("3." vs "4.") would nudge bullet_x apart
                // and the nesting guides would mistake siblings for ancestors
                // (drawing a guide through the numbers).
                let marker_w = if ordered {
                    measure_width(window, "9.", base_font, base_font_size)
                } else {
                    glyph_w
                };
                let step = marker_w.max(px(7.))
                    + px(LIST_TEXT_GAP)
                    + px(LIST_LEVEL_PER_SPACE) * tab_indent as f32;
                let bullet_x = fit_indent(step * depth, glyph_w);
                let text_inset = bullet_x + glyph_w + px(LIST_TEXT_GAP);
                Some((
                    plen,
                    LineMark::List {
                        bullet_x,
                        text_inset,
                        ordered,
                        num,
                        delimiter,
                        color: st.quote,
                    },
                ))
            } else {
                None
            }
        } else {
            None
        };
        let gutter = match gutter {
            Some((plen, mark @ (LineMark::Check { .. } | LineMark::List { .. }))) => {
                if let Some((body, indent, ..)) = markdown_syntax::list_prefix(line) {
                    while list_bodies.last().is_some_and(|&(_, parent, _, _)| parent > indent) {
                        list_bodies.pop();
                    }
                    list_bodies.push((indent, body, plen, mark.inset()));
                }
                Some((plen, mark))
            }
            None if !is_code && table.is_none() && widget.is_none() && !line.trim().is_empty() => {
                let ws = line.len() - line.trim_start_matches([' ', '\t']).len();
                let loose = idx > 0 && editor.line_str(idx - 1).trim().is_empty();
                while list_bodies.last().is_some_and(|&(indent, body, _, _)| {
                    ws == 0 || (ws < body && (loose || ws < indent))
                }) {
                    list_bodies.pop();
                }
                list_bodies.last().map(|&(_, _, prefix, inset)| {
                    (prefix.min(ws), LineMark::Continuation(inset))
                })
            }
            other => {
                if !line.trim().is_empty() {
                    list_bodies.clear();
                }
                other
            }
        };
        let caret_here = caret_col.is_some();
        // A gap belongs to the logical paragraph or heading, never to its
        // individual wraps. Classify before reveal and offscreen shortcuts.
        // Blocks, blank lines and list items keep their existing padding.
        if let Some(gap) = gaps.get_mut(idx)
            && idx + 1 < row_count
            && !is_code
            && !collapse_marker
            && !region.is_some_and(|r| r.lines.contains(&idx) || r.marker_line == Some(idx))
            && gutter.is_none()
            && widget.is_none()
            && img_row.is_none()
            && !line.trim().is_empty()
            && !markdown_syntax::thematic_break(line)
            && zorite_markdown::syntax::embed_line(line).is_none()
        {
            *gap = px(if markdown_syntax::heading_level(line).is_some() {
                appearance.heading_spacing
            } else {
                appearance.paragraph_spacing
            });
        }
        // A thematic break (`---`) renders as a full-width divider, but only while
        // the caret is off it; on the line it reads as the raw `---` (editable).
        let is_rule = !is_code
            && widget.is_none()
            && table.is_none()
            && !caret_here
            && !full_source
            && md.is_some()
            && markdown_syntax::thematic_break(line);
        // The caret sitting in the BODY keeps the list/quote mark — the line
        // used to reveal whole (raw prefix at raw indent), so every edit
        // jumped the text left. Only a caret inside the hidden prefix (left
        // arrow past the body start) reveals the raw marker for editing.
        let caret_in_prefix = gutter
            .as_ref()
            .zip(caret_col)
            .is_some_and(|(&(plen, _), col)| col < plen)
            || gutter.is_some_and(|(plen, _)| {
                sel_touches
                    && [selection.0, selection.1]
                        .into_iter()
                        .any(|p| line_start < p && p < line_start + plen)
                    || selection == (line_start, line_start + plen)
            });
        // A quote bar cannot show which source characters were selected.
        // Use the normal raw-prefix layout and its existing mapping/cache key.
        let reveal_marker = caret_in_prefix
            || gutter.is_some_and(|(len, mark)| {
                matches!(mark, LineMark::Quote { .. } | LineMark::Alert { .. })
                    && markdown_syntax::selects_quote_prefix(selection, line_start, len)
            });
        // A selection across a list line keeps the mark: the whole-line
        // raw reveal made list rows renumber (source digits) and jump to raw
        // indent mid-select. The BODY still reveals its inline markers (see
        // `reveal_inline` below) so what's highlighted is what's copied.
        let full_source = full_source && gutter.is_none();
        let reveal_inline = sel_touches;
        let mark = if is_rule {
            md.map(|st| LineMark::Rule(st.rule))
        } else {
            gutter
                .filter(|_| !reveal_marker && !full_source)
                .map(|(_, m)| m)
        };
        let reveal_prefix = gutter
            .filter(|_| reveal_marker)
            .map_or(0, |(plen, _)| plen);
        let hide_prefix = gutter
            .filter(|_| !reveal_marker)
            .map_or(0, |(plen, _)| plen);
        // Footnote definitions (`[^1]: …`) and raw-HTML lines render muted, the way
        // the reading view shows them — a whole-line color, no hidden markers.
        let muted_line = md
            .filter(|_| !is_code && widget.is_none() && table.is_none())
            .filter(|_| {
                markdown_syntax::footnote_def(line).is_some() || markdown_syntax::html_block(line)
            })
            .map(|st| st.quote);
        // A blockquote's body is muted; a list keeps the normal body color (only
        // its bullet is muted).
        let line_base = match mark {
            Some(LineMark::Quote { text, .. }) => text.unwrap_or(base_color),
            _ => muted_line.unwrap_or(base_color),
        };
        // Inline `$…$` formulas spliced into this line (populated by the hidden-markers branch).
        let mut line_inline_math: Vec<InlineMath> = Vec::new();
        // Set (in the markdown branch below) when this line is eligible for the
        // per-line height cache — its (row height, wrap rows) get recorded at
        // push time so a later frame can window it out without shaping.
        let mut plain_hkey: Option<u64> = None;
        let (shaped_text, runs, bg, map) = if collapse_fence || collapse_marker {
            // Hidden ``` fence line or table-style marker: nothing, zero height.
            (
                SharedString::default(),
                std::rc::Rc::new(Vec::new()),
                None,
                None,
            )
        } else if is_rule {
            // Thematic break: the divider is painted from the mark; no body text.
            (
                SharedString::default(),
                std::rc::Rc::new(Vec::new()),
                None,
                None,
            )
        } else if let Some(st) = md.filter(|_| is_code) {
            // Monospace runs; ``` delimiters dimmed. A highlighted line (from
            // the host's code highlighter) splits into token-colored runs with
            // the base code color filling the gaps.
            let base_run = |len: usize| TextRun {
                len,
                font: st.mono.clone(),
                color: if is_fence { st.marker } else { st.code },
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let runs = if line.is_empty() {
                Vec::new()
            } else if let Some(tokens) = line_highlights.get(&idx).filter(|_| !is_fence) {
                let mut runs = Vec::new();
                let mut pos = 0;
                for (r, h) in tokens {
                    if r.start > pos {
                        runs.push(base_run(r.start - pos));
                    }
                    let font = Font {
                        weight: h.font_weight.unwrap_or(st.mono.weight),
                        style: h.font_style.unwrap_or(st.mono.style),
                        ..st.mono.clone()
                    };
                    runs.push(TextRun {
                        len: r.end - r.start,
                        font,
                        color: h.color.unwrap_or(st.code),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    });
                    pos = r.end;
                }
                if pos < line.len() {
                    runs.push(base_run(line.len() - pos));
                }
                runs
            } else {
                vec![base_run(line.len())]
            };
            // First visible code line of the block rounds the box's top corners.
            let top = code_block.is_empty();
            (
                SharedString::from(line.to_string()),
                std::rc::Rc::new(runs),
                Some(CodeBg {
                    color: st.code_bg,
                    width: px(0.), // back-patched to the block's widest line
                    top,
                    bottom: false,
                }),
                None,
            )
        } else if let Some(st) = md.filter(|_| widget.is_none() && table.is_none() && !full_source)
        {
            // Markers hidden (except the caret's construct): shape the display
            // string + keep a map back to source.
            // Cross-frame cache: most repaints (caret blink, hover, another
            // editor's edit) rebuild identical lines — reuse the built display
            // string + runs when the line and its reveal state are unchanged.
            // CONTENT part of the key, memoized per row for the current
            // (generation, epoch) — steady-state frames skip rehashing the
            // line's bytes. The caret/reveal parts vary per frame and are
            // cheap (a hash of four small values).
            let ckey = {
                let cached = caches.row_keys.borrow().1.get(idx).copied().flatten();
                match cached {
                    Some(k) => k,
                    None => {
                        use std::hash::{Hash, Hasher};
                        let mut h = std::collections::hash_map::DefaultHasher::new();
                        line.hash(&mut h);
                        line_base.a.to_bits().hash(&mut h);
                        line_base.h.to_bits().hash(&mut h);
                        line_base.s.to_bits().hash(&mut h);
                        line_base.l.to_bits().hash(&mut h);
                        for d in &line_diags {
                            d.range.start.hash(&mut h);
                            d.range.end.hash(&mut h);
                        }
                        run_epoch.hash(&mut h);
                        let k = h.finish();
                        if let Some(slot) = caches.row_keys.borrow_mut().1.get_mut(idx) {
                            *slot = Some(k);
                        }
                        k
                    }
                }
            };
            let key = {
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                ckey.hash(&mut h);
                caret_col.hash(&mut h);
                reveal_prefix.hash(&mut h);
                hide_prefix.hash(&mut h);
                reveal_inline.hash(&mut h);
                h.finish()
            };
            // Windowed shaping: an offscreen plain text line whose height is
            // already cached skips run-building and shaping entirely — the
            // cached (row height, wrap rows) keep the layout exact, and its
            // placeholder WrappedLine is never painted (paint culls the same
            // band). Never skipped: lines with inline math/images (height
            // depends on async raster providers, not just the text) and
            // collapsed lines (fold state isn't in the key).
            let line_wrap_plain = match mark {
                Some(m) => wrap_width.map(|w| (w - m.inset()).max(px(0.))),
                None => wrap_width,
            };
            let skip_key = (!line.contains('$')
                && !line.contains("![")
                && !collapse_fence
                && !collapse_marker)
                .then(|| {
                    use std::hash::{Hash, Hasher};
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    key.hash(&mut h);
                    f32::from(fs).to_bits().hash(&mut h);
                    line_wrap_plain
                        .map(f32::from)
                        .unwrap_or(-1.)
                        .to_bits()
                        .hash(&mut h);
                    h.finish()
                });
            if let (Some((lo, hi)), Some(hk)) = (band, skip_key) {
                let hit = caches.line_heights.borrow().get(&hk).copied();
                if let Some((lh_c, wr_c)) = hit {
                    let total = lh_c * wr_c as f32;
                    if y_acc > hi || y_acc + total < lo {
                        // The REAL mark: paint's nesting-guide bookkeeping
                        // walks offscreen ancestors' marks.
                        out.push_placeholder(
                            window,
                            base_font_size,
                            wrap_width,
                            lh_c,
                            None,
                            mark,
                            wr_c,
                        );
                        continue;
                    }
                }
            }
            plain_hkey = skip_key;
            let cached = caches
                .line_runs
                .borrow()
                .get(&key)
                .filter(|c| c.src == line && c.line_base == line_base)
                .map(|c| (c.disp.clone(), c.runs.clone(), c.map.clone()));
            let (disp, runs, m) = match cached {
                Some(v) => v,
                None => {
                    let (disp, runs, m) = markdown_syntax::hidden_runs(
                        line,
                        base_font,
                        line_base,
                        &line_diags,
                        caret_col,
                        reveal_prefix,
                        hide_prefix,
                        reveal_inline,
                        st,
                    );
                    let v = (
                        SharedString::from(disp),
                        std::rc::Rc::new(runs),
                        std::rc::Rc::new(m),
                    );
                    if line.len() >= LONG_ROW
                        && let Some(old) = caches.long_runs.borrow_mut().insert(idx, key)
                    {
                        // Only the memo is retired. Published rows retain their
                        // own Rc handles until the new geometry takes over.
                        caches.line_runs.borrow_mut().remove(&old);
                    }
                    caches.line_runs.borrow_mut().insert(
                        key,
                        CachedLineRuns {
                            src: line.to_string(),
                            line_base,
                            disp: v.0.clone(),
                            runs: v.1.clone(),
                            map: v.2.clone(),
                        },
                    );
                    v
                }
            };
            // A checked task's body renders struck through + muted (the reader
            // does the same) — a whole-line restyle over the finished runs.
            let (disp, runs, m) = if matches!(mark, Some(LineMark::Check { checked: true, .. })) {
                let runs = std::rc::Rc::new(
                    runs.iter()
                        .cloned()
                        .map(|mut r| {
                            r.strikethrough = Some(gpui::StrikethroughStyle {
                                thickness: px(1.0),
                                color: None,
                            });
                            r.color = st.quote;
                            r
                        })
                        .collect(),
                );
                (disp, runs, m)
            } else {
                (disp, runs, m)
            };
            // Inline `$…$` math AND `![](src)` images: swap each ready one's
            // glyphs for a spacer to paint the raster over (shared machinery).
            // Span checks gate the calls, so span-less lines (the common case)
            // keep their shared payloads untouched.
            let (disp, runs, m) = match (block_math, block_math_em) {
                (Some(mathf), Some(em)) if !markdown_syntax::inline_math_spans(line).is_empty() => {
                    let (disp, runs, m, im) = shape_inline_math(
                        window,
                        line,
                        line_start,
                        disp.to_string(),
                        runs.as_ref().clone(),
                        m.as_ref().clone(),
                        caret_col,
                        base_font,
                        fs,
                        mathf,
                        em,
                    );
                    line_inline_math = im;
                    (
                        SharedString::from(disp),
                        std::rc::Rc::new(runs),
                        std::rc::Rc::new(m),
                    )
                }
                _ => (disp, runs, m),
            };
            match block_image {
                Some(imgf) if !markdown_syntax::inline_image_spans(line).is_empty() => {
                    let (disp, runs, m, imgs) = shape_inline_images(
                        window,
                        line,
                        line_start,
                        disp.to_string(),
                        runs.as_ref().clone(),
                        m.as_ref().clone(),
                        caret_col,
                        base_font,
                        fs,
                        imgf,
                    );
                    line_inline_math.extend(imgs);
                    (
                        SharedString::from(disp),
                        std::rc::Rc::new(runs),
                        None,
                        Some(std::rc::Rc::new(m)),
                    )
                }
                _ => (disp, runs, None, Some(m)),
            }
        } else {
            // Full source with diagnostics (the caret/selected line, or md off).
            (
                SharedString::from(line.to_string()),
                std::rc::Rc::new(markdown_syntax::styled_runs(
                    line,
                    base_font,
                    line_base,
                    &line_diags,
                    md,
                )),
                None,
                None,
            )
        };

        // Code lines are inset by CODE_INSET on each side; a gutter mark insets the
        // left only. Either wraps at a correspondingly narrower width. A table
        // row or widget line (image, chip) never wraps its raw source — a
        // grid row / the widget renders instead, and a wrapped hidden source
        // would multiply the row's advance by its wrap count. (Revealed-on-
        // caret lines have `table`/`widget` = None here and wrap normally.)
        let line_wrap = if table.is_some() || widget.is_some() {
            None
        } else if is_code {
            wrap_width.map(|w| (w - px(2. * CODE_INSET)).max(px(0.)))
        } else if let Some(m) = mark {
            wrap_width.map(|w| (w - m.inset()).max(px(0.)))
        } else {
            wrap_width
        };
        let grid_key = (table.is_some()
            && widget.is_none()
            && line_wrap.is_none()
            && shaped_text.as_ref() == line)
            .then_some((line, f32::from(fs).to_bits()));
        // The text and size locate a candidate. Check the actual font and
        // decoration runs too, including diagnostic underlines. Direction is
        // encoded by this exact text; table RTL allocation remains per row.
        let cached = grid_key
            .and_then(|key| grid_lines.get(&key))
            .filter(|(stored_runs, _)| stored_runs == &runs)
            .map(|(_, glyphs)| std::rc::Rc::clone(glyphs));
        let wrapped_line = cached.or_else(|| {
            let line = shape_runs(window, &shaped_text, fs, &runs, line_wrap)
                .into_iter()
                .next()?;
            let wl = std::rc::Rc::new(line);
            if let Some(key) = grid_key {
                grid_lines.insert(key, (runs.clone(), wl.clone()));
            }
            Some(wl)
        });
        if let Some(wl) = wrapped_line {
            let h = if collapse_fence || collapse_marker {
                px(0.)
            } else {
                match &table {
                    // The `|---|` separator collapses in grid mode — the old
                    // renderer doesn't show it; the first body row's top divider
                    // becomes the header/body border.
                    Some(t) if t.is_separator => px(0.),
                    // A drag-narrowed column wraps its cells — the row grows to
                    // the tallest cell's wrap rows (memoized: this shaped every
                    // cell per row per frame).
                    Some(t) => {
                        let row_key = {
                            use std::hash::{Hash, Hasher};
                            let mut h = std::collections::hash_map::DefaultHasher::new();
                            t.projection_key.hash(&mut h);
                            f32::from(base_font_size).to_bits().hash(&mut h);
                            f32::from(t.pad).to_bits().hash(&mut h);
                            for w in t.col_widths.iter() {
                                f32::from(*w).to_bits().hash(&mut h);
                            }
                            t.is_header.hash(&mut h);
                            run_epoch.hash(&mut h);
                            h.finish()
                        };
                        let hit = caches.cell_rows.borrow().get(&row_key).copied();
                        let rows = match hit {
                            Some(r) => r,
                            None => {
                                let r = table_row_wrap_rows(window, t, base_font_size);
                                caches.cell_rows.borrow_mut().insert(row_key, r);
                                r
                            }
                        };
                        table_row_h + base_lh * (rows - 1) as f32
                    }
                    None => match widget.as_ref() {
                        // Reserve a little space around an inline image so a list
                        // of photos doesn't stack edge-to-edge.
                        Some(Block::Image(i)) => i.height + px(IMG_ROW_PAD),
                        Some(b) => b.height(),
                        // A text row grows to fit its tallest inline `$…$` formula (a fraction
                        // is taller than the text), so the formula doesn't overlap neighbours.
                        None => {
                            let math_h = line_inline_math
                                .iter()
                                .map(|im| im.height)
                                .max()
                                .unwrap_or(px(0.));
                            let mut h =
                                (fs * ratio).max(math_h + px(INLINE_MATH_ROW_PAD));
                            // List items breathe like the reader's (LIST_ROW_GAP).
                            if md.is_some()
                                && !is_code
                                && markdown_syntax::list_prefix(line).is_some()
                            {
                                h += px(LIST_ROW_GAP);
                            }
                            h
                        }
                    },
                }
            };
            let line_w = wl.width();
            // #66: an RTL line can't use gpui's wrapping. gpui slices the
            // already-reordered glyph run by ascending x, so its rows come out
            // in reverse reading order, and its break candidates come from an
            // `is_word_char` that doesn't know Arabic — so words split down the
            // middle. Lay the line out in LOGICAL order instead. This has to
            // happen here, not later with the rest of the RTL geometry: our
            // break points give a different row COUNT, and the row span and
            // height are decided right here.
            // A blank line has no strong character, so it has no direction of
            // its own — it inherits the paragraph it sits in. Without this the
            // caret jumps to the LEFT margin the moment you press Enter after a
            // Persian paragraph, and a selection running through the blank line
            // puts its marker on the wrong side.
            // A line with no strong character of its own — blank, or nothing
            // but markers like `> [!NOTE]` — inherits the paragraph it sits in.
            // Otherwise a Persian callout's title sat on the opposite side from
            // its body, and pressing Enter after a Persian paragraph dropped the
            // caret on the left margin.
            //
            // ponytail: it inherits from ABOVE, so an alert whose title follows
            // English text but whose body is Persian still splits. Looking ahead
            // to the body would fix it; no one has hit that yet.
            let line_rtl = match zorite_markdown::syntax::content_direction_opt(line) {
                Some(d) => {
                    last_strong_rtl = d.is_rtl();
                    d.is_rtl()
                }
                // Nothing but markers (`> [!NOTE]`, a bare `- `): its content is
                // the line BELOW, so take that one's direction — a callout's
                // title has to land on the same side as its body. Only within
                // the block: a blank line ends it, and there the line above is
                // what matters (pressing Enter after a Persian paragraph should
                // keep the caret on the right).
                None if !line.trim().is_empty() => starts
                    .get(idx + 1)
                    .map(|_| editor.line_str(idx + 1))
                    .filter(|next| !next.trim().is_empty())
                    .and_then(|next| zorite_markdown::syntax::content_direction_opt(next))
                    .map_or(last_strong_rtl, |d| d.is_rtl()),
                None => last_strong_rtl,
            };
            // Lay out any line CONTAINING right-to-left text, not just one that
            // reads that way: an English sentence quoting a Persian name still
            // needs the mapping, or the caret misplaces inside that run. Such a
            // line stays left-aligned (`line_rtl` drives the shift, this drives
            // the mapping).
            //
            // ponytail: word breaking is space-based, so a line mixing RTL with
            // unspaced CJK would wrap poorly. Lines without any RTL keep gpui's
            // wrapping, so plain CJK is untouched.
            let has_rtl = line_rtl || zorite_markdown::syntax::contains_rtl(line);
            let rtl_rows = (bg.is_none() && widget.is_none() && table.is_none() && has_rtl)
                .then(|| {
                    gpui_bidi::paragraph::layout_rows(&shaped_text, &runs, line_wrap, fs, window)
                })
                .filter(|rows| !rows.is_empty());
            let span = rtl_rows
                .as_ref()
                .map_or(wl.wrap_boundaries().len() + 1, Vec::len);
            if let Some(hk) = plain_hkey {
                caches.line_heights.borrow_mut().insert(hk, (h, span));
            }
            out.wrap_rows.push(span);
            out.rtl_rows.push(rtl_rows.map(|rows| (line_rtl, rows)));
            out.wrapped.push(wl);
            out.heights.push(h);
            out.widgets.push(widget);
            out.backgrounds.push(bg);
            out.tables.push(table);
            out.maps.push(map);
            out.marks.push(mark);
            out.inline_maths.push(line_inline_math);
            // Track a (visible) code line + its width so the block's box can be
            // sized to its widest line and its last line marked.
            if is_code && !collapse_fence {
                code_block.push(out.backgrounds.len() - 1);
                code_w = code_w.max(line_w);
            }
        }
        if recording.as_ref().is_some_and(|(rows, _)| rows.end == idx + 1) {
            let (rows, caret) = recording.take().unwrap();
            if let Some(block) = out.seal_grid(editor, rows, caret) {
                *region_cols[table_index].block.borrow_mut() = std::rc::Rc::downgrade(&block);
            }
        }
    }
    // A code block running to the end of the document: size its box + mark its
    // last line (round the box bottom + pad).
    if !code_block.is_empty() {
        let bw = code_w + px(2. * CODE_INSET);
        let last = *code_block.last().unwrap();
        for &bi in &code_block {
            if let Some(cb) = &mut out.backgrounds[bi] {
                cb.width = bw;
                cb.bottom = bi == last;
            }
        }
    }
    // Cap the run cache: edits retire entries (each changed line re-keys), so
    // without a bound it grows one dead entry per keystroke. Clearing wholesale
    // is fine — the next frame rebuilds only what's visible… which is
    // everything today, but each rebuild re-primes the cache.
    {
        let mut cache = caches.line_runs.borrow_mut();
        if cache.len() > starts.len() * 2 + 64 {
            cache.clear();
            caches.long_runs.borrow_mut().clear();
        }
        let mut rows = caches.cell_rows.borrow_mut();
        if rows.len() > starts.len() * 2 + 64 {
            rows.clear();
        }
        let mut cells = caches.table_cells.borrow_mut();
        if cells.len() > starts.len() * 2 + 64 {
            cells.clear();
        }
        let mut lh = caches.line_heights.borrow_mut();
        if lh.len() > starts.len() * 2 + 64 {
            lh.clear();
        }
    }
    out.position_rows(base_lh, gaps)
}

impl ShapedDoc {
    /// Reuse only the grid representation whose independent fields we can
    /// prove. If a widget or another decoration participates, keep the full
    /// eager result. Prefix heights are accumulated in original row order.
    fn seal_grid(
        &mut self,
        editor: &EditorState,
        rows: Range<usize>,
        caret: Option<usize>,
    ) -> Option<std::rc::Rc<GridBlock>> {
        if self.wrapped.len() != rows.end
            || !rows.clone().all(|i| {
                matches!(self.tables[i], Some(TableRow::Local(_)))
                    && self.widgets[i].is_none()
                    && self.backgrounds[i].is_none()
                    && self.maps[i].is_none()
                    && self.marks[i].is_none()
                    && self.inline_maths[i].is_empty()
                    && self.rtl_rows[i].is_none()
            })
        {
            return None;
        }
        let outgoing_rtl = rows.clone().rev().find_map(|i| {
            zorite_markdown::syntax::content_direction_opt(editor.line_str(i)).map(|d| d.is_rtl())
        });
        let data = rows
            .clone()
            .map(|i| {
                let Some(TableRow::Local(table)) = self.tables[i].take() else {
                    unreachable!()
                };
                GridLayoutRow {
                    table: *table,
                    glyphs: self.wrapped[i].clone(),
                    height: self.heights[i],
                    wraps: self.wrap_rows[i],
                }
            })
            .collect();
        let block = std::rc::Rc::new(GridBlock {
            presentation: editor.presentation_revision,
            rows: data,
            outgoing_rtl,
            caret,
        });
        for (local, i) in rows.enumerate() {
            self.tables[i] = Some(TableRow::Shared(block.clone(), local));
        }
        Some(block)
    }

    fn append_grid(&mut self, block: &std::rc::Rc<GridBlock>, y: &mut Pixels) {
        for (i, row) in block.rows.iter().enumerate() {
            let table = TableRow::Shared(block.clone(), i);
            if i + 1 < block.rows.len() {
                let (top, bottom) = line_pads(None, Some(&table));
                *y += top + bottom + row.height * row.wraps as f32;
            }
            self.tables.push(Some(table));
            self.wrapped.push(row.glyphs.clone());
            self.heights.push(row.height);
            self.wrap_rows.push(row.wraps);
            self.maps.push(None);
            self.marks.push(None);
            self.rtl_rows.push(None);
            self.widgets.push(None);
            self.backgrounds.push(None);
            self.inline_maths.push(Vec::new());
        }
    }
    /// Resolve final row positions once, after code-block end caps and table
    /// pads are known. Measure, scroll anchoring, prepaint and input all share
    /// these offsets; the measure memo transfers the vector without copying.
    fn position_rows(mut self, min_height: Pixels, mut gaps: Vec<Pixels>) -> Self {
        gaps.resize(self.heights.len(), px(0.));
        let mut y = px(0.);
        let mut needed = min_height;
        for (i, &height) in self.heights.iter().enumerate() {
            let table = self.tables[i].as_ref();
            let (above, below) = line_pads(self.backgrounds[i], table);
            y += above;
            let gap = std::mem::replace(&mut gaps[i], y);
            y += height * self.wrap_rows[i] as f32;
            // The trailing add-row strip must stay inside the element hitbox.
            if table.is_some_and(|t| t.is_last && !t.col_widths.is_empty()) {
                needed = needed.max(y + (height * 0.75).max(px(12.)));
            }
            y += below + gap;
        }
        self.line_tops = gaps;
        self.layout_height = y.max(needed);
        self
    }
}

/// Measure a property region's rows into a [`PropPanel`] with content-fit
/// columns (like the editor's tables). Values are segmented into plain runs +
/// link pills so the panel matches the reader.
#[allow(clippy::too_many_arguments)]
fn build_prop_panel(
    editor: &EditorState,
    range: &Range<usize>,
    window: &mut Window,
    font: &Font,
    font_size: Pixels,
    key_color: Hsla,
    value_color: Hsla,
    tag_color: Hsla,
    link_color: Hsla,
    icon_of: Option<&markdown_syntax::PropertyIconFn>,
) -> PropPanel {
    // Reserve room for a leading icon whenever the host resolves any.
    let icon_sz = if icon_of.is_some() {
        font_size * 0.95
    } else {
        px(0.)
    };
    let key_indent = if icon_sz > px(0.) {
        icon_sz + px(6.)
    } else {
        px(0.)
    };
    let mut rows = Vec::new();
    let mut key_w = px(0.);
    let mut val_w = px(0.);
    for row in range.clone() {
        let line = editor.line_str(row);
        let Some((_, k, v)) = zorite_markdown::syntax::prefixed_property(line) else {
            continue;
        };
        key_w = key_w.max(measure_width(window, k, font, font_size));
        let icon = icon_of.and_then(|f| f(k));
        let mut w = px(0.);
        let segs = zorite_markdown::syntax::property_value_segments(v)
            .into_iter()
            .map(|seg| match seg {
                zorite_markdown::syntax::PropSeg::Text(t) => {
                    w += measure_width(window, &t, font, font_size);
                    PanelSeg::Plain(t.into())
                }
                zorite_markdown::syntax::PropSeg::Pill {
                    label,
                    is_tag,
                    target,
                } => {
                    w += measure_width(window, &label, font, font_size)
                        + px(PILL_PAD_X * 2. + PILL_GAP);
                    PanelSeg::Pill {
                        text: label.into(),
                        color: if is_tag { tag_color } else { link_color },
                        target,
                    }
                }
            })
            .collect();
        val_w = val_w.max(w);
        rows.push((SharedString::from(k.to_string()), icon, segs));
    }
    let key_w = key_indent + key_w + px(20.);
    // 10px inner padding on BOTH sides: values start at key_w + 10 (see
    // `paint_prop_panel`), so the width needs 10 + val_w + 10 past key_w or
    // the hover border sits flush against the last value character.
    let width = key_w + val_w + px(20.);
    let row_h = font_size * editor.appearance.ratio() + px(8.);
    let height = row_h * rows.len() as f32;
    PropPanel {
        rows,
        key_w,
        width,
        row_h,
        height,
        icon_sz,
        key_indent,
        key_color,
        value_color,
        hover_border: key_color,
    }
}

/// Horizontal padding inside a value pill, and the gap after it.
const PILL_PAD_X: f32 = 6.;
const PILL_GAP: f32 = 4.;

/// Window-space bounds of each clickable pill in a property panel at `origin` —
/// the same x-advance `paint_prop_panel` uses. Prepaint inserts a pointer-cursor
/// hitbox per bound; paint records the matching click target.
fn prop_pill_bounds(
    p: &PropPanel,
    origin: Point<Pixels>,
    font: &Font,
    font_size: Pixels,
    line_h: Pixels,
    window: &mut Window,
) -> Vec<Bounds<Pixels>> {
    let pad = px(10.);
    let mut out = Vec::new();
    for (ri, (_key, _icon, segs)) in p.rows.iter().enumerate() {
        let row_top = origin.y + p.row_h * ri as f32;
        let mut x = origin.x + p.key_w + pad;
        for seg in segs {
            match seg {
                PanelSeg::Plain(t) => x += measure_width(window, t, font, font_size),
                PanelSeg::Pill { text, .. } => {
                    let tw = measure_width(window, text, font, font_size);
                    let ph = line_h + px(2.);
                    out.push(Bounds::new(
                        point(x, row_top + (p.row_h - ph) / 2.),
                        size(tw + px(PILL_PAD_X * 2.), ph),
                    ));
                    x += tw + px(PILL_PAD_X * 2. + PILL_GAP);
                }
            }
        }
    }
    out
}

/// Paint a property panel (`Block::Properties`): no grid lines — a muted key
/// column and the value rendered as plain text + colored pills (tags/wiki-links)
/// on each clean row. The row under the pointer gets a rounded hover border, and
/// each pill's bounds + target are recorded (`pill_rects`) so a click can open
/// it; every row's bounds go to `row_rects` for hover change-detection.
#[allow(clippy::too_many_arguments)]
fn paint_prop_panel(
    p: &PropPanel,
    origin: Point<Pixels>,
    content_w: Pixels,
    font: &Font,
    font_size: Pixels,
    line_h: Pixels,
    window: &mut Window,
    cx: &mut App,
    pill_rects: &mut Vec<(Bounds<Pixels>, zorite_markdown::syntax::LinkHit)>,
    row_rects: &mut Vec<(Bounds<Pixels>, usize)>,
    base_row: usize,
) {
    let pad = px(10.);
    let mouse = window.mouse_position();
    // Follow the VALUES, not the keys: a Persian note's property keys are
    // usually Latin (`tags`, `key`), so the key would decide the wrong way.
    // Panel-wide, so the key column doesn't stagger row to row.
    let rtl = p.rows.iter().any(|(_, _, segs)| {
        segs.iter().any(|s| {
            let t = match s {
                PanelSeg::Plain(t) => t,
                PanelSeg::Pill { text, .. } => text,
            };
            zorite_markdown::syntax::content_direction(t).is_rtl()
        })
    });
    // The panel is sized to its content, so mirroring INSIDE it is not enough —
    // it also has to sit on the right, where the rest of an RTL block does.
    let origin = if rtl {
        point(origin.x + content_w - p.width, origin.y)
    } else {
        origin
    };
    // Reflect a box across the panel: everything below is laid out
    // left-to-right and mirrored on the way out, so the two directions can't
    // drift apart.
    let mirror = |x: Pixels, w: Pixels| {
        if rtl {
            origin.x + p.width - (x - origin.x) - w
        } else {
            x
        }
    };
    for (ri, (key, icon, segs)) in p.rows.iter().enumerate() {
        let row_top = origin.y + p.row_h * ri as f32;
        let row_bounds = Bounds::new(point(origin.x, row_top), size(p.width, p.row_h));
        row_rects.push((row_bounds, base_row + ri));
        // Whole-row hover border (Obsidian-style).
        if row_bounds.contains(&mouse) {
            window.paint_quad(PaintQuad {
                bounds: row_bounds,
                corner_radii: Corners::all(px(1.)),
                background: gpui::transparent_black().into(),
                border_widths: Edges::all(px(1.)),
                border_color: p.hover_border,
                border_style: BorderStyle::Solid,
            });
        }
        let ty = row_top + (p.row_h - line_h) / 2.;
        // Optional key icon (host-resolved), then the muted key name inset past it.
        if let Some(path) = icon {
            let ib = Bounds::new(
                point(
                    mirror(origin.x + pad, p.icon_sz),
                    row_top + (p.row_h - p.icon_sz) / 2.,
                ),
                size(p.icon_sz, p.icon_sz),
            );
            let _ = window.paint_svg(
                ib,
                path.clone(),
                None,
                gpui::TransformationMatrix::unit(),
                p.key_color,
                cx,
            );
        }
        let krun = TextRun {
            len: key.len(),
            font: font.clone(),
            color: p.key_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let ks = window
            .text_system()
            .shape_line(key.clone(), font_size, &[krun], None);
        let _ = ks.paint(
            point(mirror(origin.x + pad + p.key_indent, ks.width()), ty),
            line_h,
            gpui::TextAlign::Left,
            None,
            window,
            cx,
        );
        // Value: plain runs painted inline, links as rounded (clickable) pills.
        let mut x = origin.x + p.key_w + pad;
        for seg in segs {
            let (text, color, target) = match seg {
                PanelSeg::Plain(t) => (t, p.value_color, None),
                PanelSeg::Pill {
                    text,
                    color,
                    target,
                } => (text, *color, Some(target)),
            };
            let run = TextRun {
                len: text.len(),
                font: font.clone(),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let shaped = window
                .text_system()
                .shape_line(text.clone(), font_size, &[run], None);
            let tw = shaped.width();
            if let Some(target) = target {
                let mut bg = color;
                bg.a = 0.16;
                let ph = line_h + px(2.);
                let pw = tw + px(PILL_PAD_X * 2.);
                let pb = Bounds::new(
                    point(mirror(x, pw), row_top + (p.row_h - ph) / 2.),
                    size(pw, ph),
                );
                window.paint_quad(fill(pb, bg).corner_radii(Corners::all(px(1.))));
                let _ = shaped.paint(
                    point(pb.origin.x + px(PILL_PAD_X), ty),
                    line_h,
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                pill_rects.push((pb, target.clone()));
                x += tw + px(PILL_PAD_X * 2. + PILL_GAP);
            } else {
                let _ = shaped.paint(
                    point(mirror(x, tw), ty),
                    line_h,
                    gpui::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                x += tw;
            }
        }
    }
}

/// The label of an `![[target]]` embed chip: an alias verbatim, else the
/// anchor-link display (`Note → id` / `Note → Heading`), else the page name —
/// each behind a transclusion glyph.
fn embed_chip_label(inner: &str) -> String {
    let (target, display) = zorite_markdown::syntax::wiki_target_display(inner);
    if display != target {
        return format!("⧉ {display}");
    }
    let (page, block) = zorite_markdown::syntax::split_block_anchor(target);
    if let Some(id) = block {
        return format!("⧉ {page} → {id}");
    }
    let (page, heading) = zorite_markdown::syntax::split_heading_anchor(target);
    match heading {
        Some(h) => format!("⧉ {page} → {}", h.trim()),
        None => format!("⧉ {page}"),
    }
}

/// Paint a file chip — a rounded, bordered button with a flat document icon +
/// `label` — filling the row (sized in `shape_document` to include vertical
/// padding), its width fit to the label. Left-click opens it, right-click edits
/// (handled by the mouse handlers via `chip_rows`).
#[allow(clippy::too_many_arguments)]
fn paint_chip(
    label: &str,
    link: Hsla,
    bg: Hsla,
    border: Hsla,
    origin: Point<Pixels>,
    row_h: Pixels,
    font: &Font,
    font_size: Pixels,
    line_h: Pixels,
    window: &mut Window,
    cx: &mut App,
) {
    let text = SharedString::from(label.to_string());
    let run = TextRun {
        len: text.len(),
        font: font.clone(),
        color: link,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let shaped = window
        .text_system()
        .shape_line(text, font_size, &[run], None);
    let pad_x = px(10.);
    let icon_h = font_size * 0.92;
    let icon_w = icon_h * 0.74;
    let gap = px(7.); // between the icon and the label
    let box_w = pad_x * 2. + icon_w + gap + shaped.width();
    window.paint_quad(PaintQuad {
        bounds: Bounds::new(origin, size(box_w, row_h)),
        corner_radii: Corners::all(px(1.)),
        background: bg.into(),
        border_widths: Edges::all(px(1.)),
        border_color: border,
        border_style: BorderStyle::Solid,
    });
    let ix = origin.x + pad_x;
    paint_doc_icon(
        ix,
        origin.y + (row_h - icon_h) / 2.,
        icon_w,
        icon_h,
        link,
        window,
    );
    let _ = shaped.paint(
        point(ix + icon_w + gap, origin.y + (row_h - line_h) / 2.),
        line_h,
        gpui::TextAlign::Left,
        None,
        window,
        cx,
    );
}

/// The previewable target of a link range: a real link, or `None` for the
/// reference-count badge that rides along in the same loop.
fn hit_target(
    hit: &Option<zorite_markdown::syntax::LinkHit>,
) -> Option<zorite_markdown::syntax::LinkHit> {
    hit.clone()
}
