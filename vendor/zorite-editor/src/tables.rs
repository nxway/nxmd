//! Table machinery: WYSIWYG table geometry, hit-testing, editing commands, and
//! painting — split from `lib.rs`.

use super::*;

impl EditorState {
    /// The table's content LEFT edge in window space, horizontal scroll
    /// applied — THE single source for every x mapping on a table (paint,
    /// hit-tests, caret, selection, affordances).
    pub(crate) fn table_left(&self, t: &TableRow, row: usize, bounds: &Bounds<Pixels>) -> Pixels {
        let total: Pixels = t.col_widths.iter().copied().sum();
        let sx = self.table_sx(
            table_header_row(t, row),
            total,
            bounds.size.width - px(TABLE_GUTTER * 2.),
        );
        table_left_x(bounds.origin.x, bounds.size.width, total, sx, t.rtl)
    }

    pub(super) fn horizontal_reveal_clip(
        &self,
        row: usize,
        viewport: Bounds<Pixels>,
    ) -> (Pixels, Pixels) {
        if self.layout.table_rows.get(row).is_some_and(Option::is_some)
            && let Some(bounds) = self.layout.last_bounds
        {
            let (left, right) = table_visible_band(bounds.left(), bounds.size.width);
            (left.max(viewport.left()), right.min(viewport.right()))
        } else {
            (viewport.left(), viewport.right())
        }
    }

    /// Use the same visible band, RTL direction and scroll limits as table painting.
    pub(super) fn reveal_table_x(
        &mut self,
        row: usize,
        x: Range<Pixels>,
        viewport: Bounds<Pixels>,
        grid: source_navigation::PaintGrid,
        progress: &mut RevealProgress,
        cx: &mut Context<Self>,
    ) -> Option<RevealResult> {
        let table = self.layout.table_rows.get(row)?.as_ref()?;
        let bounds = self.layout.last_bounds?;
        let (left, right) = self.horizontal_reveal_clip(row, viewport);
        if right <= left {
            return Some(RevealResult::Unavailable);
        }
        let overflow = if x.start < left {
            x.start - left
        } else {
            (x.end - right).max(px(0.))
        };
        if grid.within(overflow) {
            return None;
        }
        let header = table_header_row(table, row);
        let total = table.col_widths.iter().copied().sum();
        let (table_left, table_right) = table_visible_band(bounds.left(), bounds.size.width);
        let avail = table_right - table_left;
        let old = self.table_sx(header, total, avail);
        let delta = if table.rtl { -overflow } else { overflow };
        let Some(new) = progress.scroll_to(
            source_navigation::RevealPhase::Column,
            avail,
            table_overflow(total, avail),
            old,
            delta,
            grid,
        ) else {
            return Some(RevealResult::Unavailable);
        };
        self.table_scroll_x.insert(header, f32::from(new));
        self.invalidate_presentation();
        cx.notify();
        Some(RevealResult::AwaitPaint)
    }

    /// The clamped horizontal scroll of the table headed at `header_row`.
    pub(crate) fn table_sx(&self, header_row: usize, total: Pixels, avail: Pixels) -> Pixels {
        let max = f32::from(table_overflow(total, avail));
        px(self
            .table_scroll_x
            .get(&header_row)
            .copied()
            .unwrap_or(0.)
            .clamp(0., max))
    }

    /// Horizontal wheel/trackpad over a wide table scrolls IT, not the page —
    /// vertical deltas fall through to the outer scroll container untouched.
    pub(crate) fn on_scroll_wheel(
        &mut self,
        event: &gpui::ScrollWheelEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Vertical scrolling is the overwhelmingly common case — bail before
        // the O(lines) row walk when there's no horizontal delta.
        let dx = f32::from(event.delta.pixel_delta(px(20.)).x);
        if std::env::var_os("ZORITE_WHEEL_DEBUG").is_some() {
            eprintln!("wheel: delta={:?} dx={dx}", event.delta);
        }
        if dx == 0. || self.displayed_layout(window).is_none() {
            return;
        }
        let dbg = std::env::var_os("ZORITE_WHEEL_DEBUG").is_some();
        let Some(bounds) = self.layout.last_bounds else {
            return;
        };
        // Hit-test the PAINTED table zone (grid + margin, from the last
        // paint), not the text row model — table paint runs taller than its
        // logical rows (top gutter, cell padding), which left the lower rows
        // of a tall table unresponsive to the wheel.
        let Some(&(_, header)) = self
            .layout
            .table_hover_zones
            .iter()
            .find(|(z, _)| z.contains(&event.position))
        else {
            if dbg {
                eprintln!("wheel: not over a table zone");
            }
            return;
        };
        // A horizontally-dominant wheel over a table belongs to the table —
        // consume it even at the scroll ends, so leftover deltas don't spill
        // into the page. Vertical-dominant scrolling keeps feeding the page.
        if dx.abs() >= f32::from(event.delta.pixel_delta(px(20.)).y).abs() {
            cx.stop_propagation();
        }
        let Some(t) = self.layout.table_rows.get(header).and_then(Option::as_ref) else {
            return;
        };
        if t.col_widths.is_empty() {
            return;
        }
        let total: Pixels = t.col_widths.iter().copied().sum();
        let avail = bounds.size.width - px(TABLE_GUTTER * 2.);
        let max = f32::from(table_overflow(total, avail));
        if max == 0. {
            if dbg {
                eprintln!("wheel: fits total={total:?} avail={avail:?}");
            }
            return;
        }
        let cur = f32::from(self.table_sx(header, total, avail));
        // An RTL table's scroll offset runs the other way (see `table_left_x`),
        // so the same physical swipe moves its content the same physical way.
        let new = if t.rtl { cur + dx } else { cur - dx }.clamp(0., max);
        if new != cur {
            self.invalidate_presentation();
            self.table_scroll_x.insert(header, new);
            cx.notify();
        }
    }

    /// Hover uses the same clamped row, variable row heights and mirrored
    /// column offsets as paint. No document walk on pointer motion.
    pub(crate) fn table_hover_at(
        &self,
        pos: Point<Pixels>,
    ) -> Option<(usize, Option<usize>, bool)> {
        let bounds = self.layout.last_bounds?;
        if !bounds.contains(&pos) || self.layout.line_tops.is_empty() {
            return None;
        }
        let y = pos.y - bounds.top();
        let row = self.row_at_y(y);
        let t = self.layout.table_rows.get(row)?.as_ref()?;
        let top = self.layout.line_tops[row];
        let in_top = y < top;
        if t.is_separator
            || (in_top && (!t.is_header || y < top - px(TABLE_GUTTER)))
            || y >= top + self.line_h(row)
        {
            return None;
        }
        let left = self.table_left(t, row, &bounds);
        let (lo, hi) = table_visible_band(bounds.left(), bounds.size.width);
        let col = grid_column_at(t, left, pos.x).filter(|_| pos.x >= lo && pos.x < hi);
        // Keep a row handle alive in the fixed leading gutter while scrolling.
        let in_side = if t.rtl { pos.x >= hi } else { pos.x < lo };
        if !in_side && col.is_none() {
            return None;
        }
        Some((row, col, in_top))
    }

    /// If `position` lands on a table grid row (not the separator), the source
    /// byte offset of the closest cell-content position — so a click puts the
    /// caret inside the cell rather than in the raw `| … |` source. `None`
    /// otherwise (the caller falls back to [`Self::index_for_mouse_position`]).
    pub(crate) fn table_offset_at(
        &self,
        position: Point<Pixels>,
        window: &mut Window,
    ) -> Option<usize> {
        if self.displayed_layout(window).is_none() || self.layout.wrapped.is_empty() {
            return None;
        }
        let bounds = self.layout.last_bounds.as_ref()?;
        let rel = point(
            position.x - bounds.left() - px(TABLE_GUTTER),
            position.y - bounds.top(),
        );
        let row = self.row_at_y(rel.y);
        let t = self.layout.table_rows.get(row).and_then(Option::as_ref)?;
        if t.is_separator || t.col_widths.is_empty() {
            return None;
        }
        let (left, right) = table_visible_band(bounds.left(), bounds.size.width);
        if position.x < left || position.x > right {
            return None;
        }
        // A scrolled wide table: the pointer maps to content shifted left.
        let rel = point(position.x - self.table_left(t, row, bounds), rel.y);
        // Measure at the last paint's font + size — the style stack is unwound
        // during event dispatch, so `text_style()` here reports the root style.
        let font_size = self.layout.font_size;
        let pad = t.pad;
        // Column the click is in, and its left x — through the same mirrored
        // mapping the cells were painted with, or a click lands in a different
        // cell than the one under the pointer (on an RTL table the columns run
        // the other way, so accumulating left-to-right picks the mirror image).
        let total: Pixels = t.col_widths.iter().copied().sum();
        // Columns tile the table exactly, so a clamped x always lands in one.
        let hit_x = rel.x.max(px(0.)).min(total - px(0.01));
        let cell = grid_column_at(t, px(0.), hit_x)?;
        // A click in a spanned trailing column lands in the short row's last cell.
        let cell = cell.min(t.projected.len().saturating_sub(1));
        if t.cell_ranges.get(cell)?.is_empty() {
            return Some(self.caret_pos_for_cell(row, cell, 0));
        }
        let cx = col_offset(&t.col_widths, t.projected.len(), cell, t.rtl);
        let content = t.projected.get(cell)?;
        let cw = cell_span_width(&t.col_widths, t.projected.len(), cell);
        let avail = (cw - pad * 2.).max(px(8.));
        let shaped = shape_cell(window, content, font_size, Some(avail))?;
        let row_y = (rel.y - self.layout.line_tops[row] - px(6.)).max(px(0.));
        let align_off = cell_alignment_offset(
            &shaped,
            row_y,
            self.layout.line_height,
            avail,
            cell_alignment(t, cell),
        );
        // In-cell y: from the row's top, minus the cell's constant 6px top pad
        // (`table_row_h` = line height + 12, text centered → 6 above).
        let pad_y = px(6.);
        let target = point(
            (rel.x - cx - pad - align_off).max(px(0.)),
            rel.y - self.layout.line_tops[row] - pad_y,
        );
        let in_cell = cell_offset_for_point(content, &shaped, target, self.layout.line_height);
        Some(self.line_starts()[row] + t.cell_ranges.get(cell)?.start + in_cell)
    }

    /// Whether the caret is currently inside an editable table cell (not the
    /// separator) — so Tab navigates cells instead of indenting.
    pub(crate) fn caret_in_table(&self) -> bool {
        let (row, _) = self.row_col(self.cursor_offset());
        self.navigation_cells(row)
            .is_some_and(|cells| !cells.is_empty())
    }

    /// Current source columns for keyboard input. A table action can be followed
    /// by more input before the next paint. An empty slice denotes the separator.
    fn navigation_cells(&self, row: usize) -> Option<std::borrow::Cow<'_, [Range<usize>]>> {
        use std::borrow::Cow;
        if self.has_current_rows() {
            let t = self.layout.table_rows.get(row)?.as_ref()?;
            return Some(Cow::Borrowed(if t.is_separator {
                &[]
            } else {
                &t.cell_ranges
            }));
        }
        self.markdown_style.as_ref()?;
        let line = self.line_str(row);
        if !markdown_syntax::is_table_row(line) {
            return None;
        }
        let scan = self.scan_data();
        if *scan.fence_odd.get(row)? {
            return None;
        }
        let region = scan.tables.iter().find(|r| r.lines.contains(&row))?;
        if row == region.lines.start + 1 {
            Some(Cow::Borrowed(&[]))
        } else {
            Some(Cow::Owned(markdown_syntax::table_cell_ranges(line)))
        }
    }

    /// Move within a wrapped cell before crossing to the adjacent table row.
    /// Use the same projected runs and alignment as paint and pointer hits.
    pub(crate) fn table_move_visual(&self, dir: i32, window: &mut Window) -> Option<usize> {
        if !self.layout_current(window) {
            return self.table_move_vertical(dir);
        }
        let (row, col) = self.row_col(self.cursor_offset());
        let table = self.layout.table_rows.get(row).and_then(Option::as_ref)?;
        if table.is_separator {
            return None;
        }
        let line_h = self.layout.line_height;
        let (x, y, cell, _) =
            table_caret_pos(table, col, px(0.), self.layout.font_size, line_h, window)?;
        let projected = table.projected.get(cell)?;
        let width = (cell_span_width(&table.col_widths, table.projected.len(), cell)
            - table.pad * 2.)
            .max(px(8.));
        let line = shape_cell(window, projected, self.layout.font_size, Some(width))?;
        let target_y = y + line_h * dir as f32;
        if target_y >= px(0.) && target_y < line.size(line_h).height {
            let align =
                cell_alignment_offset(&line, target_y, line_h, width, cell_alignment(table, cell));
            let cell_x = col_offset(&table.col_widths, table.projected.len(), cell, table.rtl);
            let source = cell_offset_for_point(
                projected,
                &line,
                point(x - cell_x - table.pad - align, target_y + line_h / 2.),
                line_h,
            );
            return Some(self.line_starts()[row] + table.cell_ranges[cell].start + source);
        }
        self.table_move_vertical(dir)
    }

    /// Cell-aware vertical caret move inside a table: keep the same column (cell +
    /// the offset within that cell) on the adjacent row, skipping the `|---|`
    /// separator. `None` when the caret isn't in a table cell, or the move would
    /// leave the table — the caller then does a normal vertical move (exiting it).
    pub(crate) fn table_move_vertical(&self, dir: i32) -> Option<usize> {
        let (row, col) = self.row_col(self.cursor_offset());
        let cells = self.navigation_cells(row)?;
        let cell = table_cell_at(&cells, col);
        // Match vertical_offset: carry the source byte column and round down
        // to a grapheme boundary in the destination (e.g. Café to 日本語).
        let intra = col.saturating_sub(cells.get(cell)?.start);
        let starts = self.line_starts();
        let mut r = row as isize + dir as isize;
        loop {
            if r < 0 {
                return None;
            }
            let ru = r as usize;
            let &row_start = starts.get(ru)?;
            match self.navigation_cells(ru) {
                Some(cells) if !cells.is_empty() => {
                    let target = cell.min(cells.len() - 1);
                    let range = &cells[target];
                    if intra == 0 || intra >= range.len() {
                        return Some(self.cell_edge(ru, target, range, intra != 0));
                    }
                    let offset = self.line_str(ru)[range.clone()]
                        .grapheme_indices(true)
                        .map(|(i, _)| i)
                        .take_while(|&i| i <= intra)
                        .last()
                        .unwrap_or(0);
                    return Some(row_start + range.start + offset);
                }
                Some(_) => r += dir as isize,
                None => {
                    let end = self.line_end(ru);
                    // Skip the table's own `<!-- table:STYLE -->` style-marker line
                    // (a hidden directive) so an upward exit lands on real content,
                    // the way a downward move already skips its zero-height row.
                    if markdown_syntax::table_style_marker(&self.content[starts[ru]..end]).is_some()
                    {
                        r += dir as isize;
                        continue;
                    }
                    let mut target = starts[ru] + col.min(end - starts[ru]);
                    while !self.content.is_char_boundary(target) {
                        target -= 1;
                    }
                    return Some(target);
                }
            }
        }
    }

    /// Cell-aware horizontal caret move inside a table: step a character within the
    /// cell, hopping to the adjacent cell (the next/previous row's edge cell at a
    /// row boundary) so the caret never has to cross the hidden `|`/padding.
    /// `None` when the caret isn't in a table cell or the move would leave it.
    pub(crate) fn table_move_horizontal(&self, dir: i32) -> Option<usize> {
        let (row, col) = self.row_col(self.cursor_offset());
        let cells = self.navigation_cells(row)?;
        let cell = table_cell_at(&cells, col);
        let range = cells.get(cell)?;
        let start = self.line_starts()[row];
        let cur = self.cursor_offset();
        if !range.is_empty() && dir > 0 && col < range.end {
            return Some(self.next_boundary(cur).min(start + range.end));
        }
        if dir < 0 && col > range.start {
            return Some(self.previous_boundary(cur).max(start + range.start));
        }
        self.adjacent_table_cell(row, cell, dir > 0, dir < 0)
    }

    fn adjacent_table_cell(
        &self,
        mut row: usize,
        cell: usize,
        forward: bool,
        at_end: bool,
    ) -> Option<usize> {
        let current = self.navigation_cells(row)?;
        let neighbor = if forward {
            cell.checked_add(1)
        } else {
            cell.checked_sub(1)
        };
        if let Some(i) = neighbor
            && let Some(r) = current.get(i)
        {
            return Some(self.cell_edge(row, i, r, at_end));
        }
        loop {
            row = if forward {
                row.checked_add(1)?
            } else {
                row.checked_sub(1)?
            };
            let cells = self.navigation_cells(row)?;
            if let Some(r) = if forward { cells.first() } else { cells.last() } {
                return Some(self.cell_edge(
                    row,
                    if forward { 0 } else { cells.len() - 1 },
                    r,
                    at_end,
                ));
            }
        }
    }

    /// Pointer, Tab and arrow entry share the insertion point for a blank
    /// cell, including the padding of a newly inserted row or column.
    fn cell_edge(&self, row: usize, cell: usize, range: &Range<usize>, at_end: bool) -> usize {
        if range.is_empty() {
            self.caret_pos_for_cell(row, cell, 0)
        } else {
            self.line_starts()[row] + if at_end { range.end } else { range.start }
        }
    }

    /// Tab moves to the adjacent cell start, staying in place at either table edge.
    pub(crate) fn table_cell_nav(&self, forward: bool) -> Option<usize> {
        let (row, col) = self.row_col(self.cursor_offset());
        let cells = self.navigation_cells(row)?;
        if cells.is_empty() {
            return None;
        }
        let cell = table_cell_at(&cells, col);
        Some(
            self.adjacent_table_cell(row, cell, forward, false)
                .unwrap_or(self.cursor_offset()),
        )
    }

    fn caret_table_column(&self) -> Option<(usize, usize)> {
        let (row, col) = self.row_col(self.cursor_offset());
        let cells = self.navigation_cells(row)?;
        (!cells.is_empty()).then(|| (row, table_cell_at(&cells, col)))
    }

    /// The alignment of the table column the caret sits in — but only while the
    /// caret is in the table's HEADER row (the toolbar lives there; alignment is a
    /// per-column property, set once from the header). `None` otherwise. Read from
    /// the current content, since the painted `table_rows` lag a frame right after
    /// a separator rewrite (which would highlight the just-changed-from button).
    pub fn caret_table_align(&self) -> Option<CellAlign> {
        let (row, cell) = self.caret_table_column()?;
        let scan = self.scan_data();
        let region = scan.tables.iter().find(|r| r.lines.start == row)?;
        Some(match region.aligns.get(cell) {
            Some(markdown_syntax::Align::Center) => CellAlign::Center,
            Some(markdown_syntax::Align::Right) => CellAlign::Right,
            None if region.rtl => CellAlign::Right,
            _ => CellAlign::Left,
        })
    }

    /// Set the alignment of the caret's table column by rewriting that table's
    /// `|---|` separator row; the caret stays put. No-op outside a table cell.
    pub fn set_caret_table_align(&mut self, align: CellAlign, cx: &mut Context<Self>) {
        let Some((row, cell)) = self.caret_table_column() else {
            return;
        };
        let scan = self.scan_data();
        let Some(region) = scan.tables.iter().find(|r| r.lines.contains(&row)) else {
            return;
        };
        self.set_column_alignment(region, cell, align, cx);
    }

    pub(super) fn set_column_alignment(
        &mut self,
        region: &markdown_syntax::TableRegion,
        cell: usize,
        align: CellAlign,
        cx: &mut Context<Self>,
    ) {
        let mut aligns = region.aligns.clone();
        if cell >= aligns.len() {
            aligns.resize(
                cell + 1,
                if region.rtl {
                    markdown_syntax::Align::Right
                } else {
                    markdown_syntax::Align::Left
                },
            );
        }
        aligns[cell] = match align {
            CellAlign::Left => markdown_syntax::Align::Left,
            CellAlign::Center => markdown_syntax::Align::Center,
            CellAlign::Right => markdown_syntax::Align::Right,
        };
        let sep_row = region.lines.start + 1;
        let mut new_sep = String::from("|");
        for a in &aligns {
            new_sep.push_str(match a {
                markdown_syntax::Align::Left => " :-- |",
                markdown_syntax::Align::Center => " :-: |",
                markdown_syntax::Align::Right => " --: |",
            });
        }
        let starts = self.line_starts();
        let sep_start = starts[sep_row];
        let sep_end = self.line_end(sep_row);
        let old_caret = self.cursor_offset();
        self.commit_replacement(
            sep_start..sep_end,
            &new_sep,
            CommitPolicy::Command,
            |_, new_end| {
                if old_caret >= sep_end {
                    new_end + (old_caret - sep_end)
                } else {
                    old_caret
                }
            },
            cx,
        );
    }

    /// The caret's table block as `(header_line, separator_line, end_exclusive,
    /// columns)`, or `None` outside a table.
    fn caret_table_block(&self) -> Option<(usize, usize, usize, usize)> {
        let (row, _) = self.row_col(self.cursor_offset());
        let scan = self.scan_data();
        let region = scan.tables.iter().find(|r| r.lines.contains(&row))?;
        Some((
            region.lines.start,
            region.lines.start + 1,
            region.lines.end,
            region.aligns.len().max(1),
        ))
    }

    /// A Markdown header must stay above the separator. Its insert command
    /// creates the first body row. Body rows support both insertion directions.
    pub fn insert_table_row(&mut self, below: bool, cx: &mut Context<Self>) {
        self.insert_row_at_column(below, 0, cx);
    }

    pub(super) fn insert_row_at_column(&mut self, below: bool, col: usize, cx: &mut Context<Self>) {
        let Some((header, sep, end, cols)) = self.caret_table_block() else {
            return;
        };
        let row = self.row_col(self.cursor_offset()).0;
        let after = if row <= sep {
            sep
        } else if below {
            row
        } else {
            row - 1
        };
        let cols = self.grid_column_count(header..end, cols);
        let prefix = self.line_str(row);
        let indent = &prefix[..prefix.len() - prefix.trim_start().len()];
        let new_row = format!(
            "{}{indent}|{}",
            self.insertion_eol(after),
            "  |".repeat(cols)
        );
        let pos = self.line_end(after);
        self.commit_replacement(
            pos..pos,
            &new_row,
            CommitPolicy::Command,
            |editor, _| editor.caret_pos_for_cell(after + 1, col, 0),
            cx,
        );
    }

    /// Delete the caret's table row (body rows only — the header + separator stay).
    /// The caret keeps its cell + in-cell offset, landing on the row that takes the
    /// deleted row's place. No-op outside a table.
    pub fn delete_table_row(&mut self, cx: &mut Context<Self>) {
        // Determine the row and grapheme anchor from durable source.
        if self.cancel_composition() {
            cx.notify();
        }
        let Some((row, cell, in_cell)) = self.caret_table_cell_pos() else {
            return;
        };
        let Some((header, sep, end, _cols)) = self.caret_table_block() else {
            return;
        };
        if row == header || row == sep {
            return;
        }
        let start = self.line_starts()[row];
        let line_end = self.line_end(row);
        // Remove the line + its trailing newline; for the last line, eat the
        // preceding newline instead so no blank line is left behind.
        let (del_start, del_end) = if line_end < self.content.len() {
            (start, self.after_line(row))
        } else {
            (self.line_end(row - 1), line_end)
        };
        // Stay at the same cell/offset, on the row now at this position (shifted
        // up), or the header if no body rows remain.
        let target = if end <= sep + 2 {
            header
        } else {
            row.min(end - 2)
        };
        self.table_menu = None;
        self.commit_replacement(
            del_start..del_end,
            "",
            CommitPolicy::Command,
            |editor, _| editor.caret_pos_for_cell(target, cell, in_cell),
            cx,
        );
    }

    /// Delete the whole table the caret is in — its grid lines plus an optional
    /// `<!-- table:STYLE -->` marker line directly above — joining the surrounding
    /// text. The caret lands where the table was.
    pub fn delete_table(&mut self, cx: &mut Context<Self>) {
        let Some((header, _sep, end, _cols)) = self.caret_table_block() else {
            return;
        };
        let starts = self.line_starts();
        let mut first = header;
        if first > 0
            && markdown_syntax::table_style_marker(
                &self.content[starts[first - 1]..starts[first] - 1],
            )
            .is_some()
        {
            first -= 1;
        }
        let line_end_last = self.line_end(end - 1);
        // Remove the table's lines + the trailing newline; at the document end, eat
        // the preceding newline instead so no blank line is left behind.
        let (del_start, del_end) = if line_end_last < self.content.len() {
            (starts[first], self.after_line(end - 1))
        } else {
            (
                if first == 0 {
                    0
                } else {
                    self.line_end(first - 1)
                },
                line_end_last,
            )
        };
        self.commit_replacement(
            del_start..del_end,
            "",
            CommitPolicy::Command,
            |_, end| end,
            cx,
        );
    }

    /// The caret row's table region, when inside one.
    pub(crate) fn caret_table_region(&self) -> Option<markdown_syntax::TableRegion> {
        let (row, _) = self.row_col(self.cursor_offset());
        self.scan_data()
            .tables
            .iter()
            .find(|r| r.lines.contains(&row))
            .cloned()
    }

    /// Duplicate the caret's row below itself (the header duplicates as the
    /// first body row). The caret lands in the copy, same cell + offset.
    pub fn duplicate_table_row(&mut self, cx: &mut Context<Self>) {
        let Some((row, cell, in_cell)) = self.caret_table_cell_pos() else {
            return;
        };
        let Some((_header, sep, _end, _cols)) = self.caret_table_block() else {
            return;
        };
        if row == sep {
            return;
        }
        let starts = self.line_starts();
        let line = self.content[starts[row]..self.line_end(row)].to_string();
        // A duplicated header lands below the separator (as a body row).
        let after = if row + 1 == sep { sep } else { row };
        let insert = format!("{}{line}", self.insertion_eol(after));
        let pos = self.line_end(after);
        self.commit_replacement(
            pos..pos,
            &insert,
            CommitPolicy::Command,
            |editor, _| editor.caret_pos_for_cell(after + 1, cell, in_cell),
            cx,
        );
    }

    /// Copy the caret's table — its grid source plus any `<!-- table:STYLE -->`
    /// marker — to the clipboard (markdown, pasteable anywhere).
    pub fn copy_table(&mut self, cx: &mut Context<Self>) {
        let Some(region) = self.caret_table_region() else {
            return;
        };
        let starts = self.line_starts();
        let first = region.marker_line.unwrap_or(region.lines.start);
        let Some(&start) = starts.get(first) else {
            return;
        };
        let end = self.line_end(region.lines.end - 1);
        let text = self.content[start..end].to_string();
        self.table_menu = None;
        self.write_clipboard(text, cx);
        cx.notify();
    }

    /// Set the caret table's visual style by rewriting its
    /// `<!-- table:STYLE -->` marker line: `Some(name)` writes/replaces the
    /// marker, `None` (Grid, the default) removes it. One undo step.
    /// Rewrite (or insert/remove) the marker line above `region` to say
    /// `marker` (`None` = no marker needed). The caret keeps its cell. One
    /// undo step; shared by the style menu and drag-to-resize.
    fn rewrite_table_marker(
        &mut self,
        region: &markdown_syntax::TableRegion,
        marker: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let starts = self.line_starts();
        let (range, new) = match (region.marker_line, marker) {
            // Marker present → replace its line, or remove it (with the newline).
            (Some(m), Some(text)) => (starts[m]..self.line_end(m), text),
            (Some(m), None) => (starts[m]..self.after_line(m), String::new()),
            // No marker → insert one above the header.
            (None, Some(text)) => (
                starts[region.lines.start]..starts[region.lines.start],
                format!("{text}{}", self.insertion_eol(region.lines.start)),
            ),
            (None, None) => return,
        };
        if self.table_menu.take().is_some() {
            cx.notify(); // Dismiss the menu even for an unchanged marker.
        }
        self.commit_replacement(
            range,
            &new,
            CommitPolicy::Command,
            |_, _| EditPlacement::PreserveSelection,
            cx,
        );
    }

    /// Set the caret table's visual style (`None` = Grid, the default),
    /// preserving any drag-resized `cols=` widths in the marker.
    pub fn set_table_style(&mut self, name: Option<&'static str>, cx: &mut Context<Self>) {
        let Some(region) = self.caret_table_region() else {
            return;
        };
        let style = zorite_markdown::syntax::TableStyle::from_name(name.unwrap_or("grid"))
            .unwrap_or_default();
        let marker =
            zorite_markdown::syntax::table_marker_text(style, region.col_widths_attr.as_deref());
        self.rewrite_table_marker(&region, marker, cx);
    }

    /// Double-click on a column border: auto-fit the column to its widest
    /// content (Excel's AutoFit). Allocates the measured region without a
    /// viewport or fixed columns, then persists the natural width through the same marker path
    /// as a drag release.
    pub(crate) fn autofit_table_col(
        &mut self,
        header_row: usize,
        col: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(region) = self
            .scan_data()
            .tables
            .iter()
            .find(|r| r.lines.start == header_row)
            .cloned()
        else {
            return;
        };
        // Measure with the PAINT font — the shaping that lays the table out
        // uses it, and the root font event dispatch reports has different
        // metrics (autofit widths were off by the family drift).
        let font = self
            .layout
            .paint_font
            .clone()
            .unwrap_or_else(|| window.text_style().font());
        let natural = measure_table_columns(
            self,
            &region,
            window,
            &font,
            self.layout.font_size,
            Hsla::default(),
            self.markdown_style.as_ref(),
        );
        let Some(&w) = natural.allocate(None, |_| None).widths.get(col) else {
            return;
        };
        // Ceil: the marker serializes widths as whole px (`w.round()`), and a
        // fraction-of-a-pixel shortfall wraps the widest cell's last word.
        let Some(widths) = self.painted_column_widths(header_row) else {
            return;
        };
        self.commit_table_col_widths(
            TableColResize {
                header_row,
                col,
                width: f32::from(w).ceil(),
            },
            widths,
            cx,
        );
        cx.notify();
    }

    pub(crate) fn painted_column_widths(&self, header: usize) -> Option<Vec<f32>> {
        let row = self.layout.table_rows.get(header)?.as_ref()?;
        Some(row.col_widths.iter().map(|w| f32::from(*w)).collect())
    }

    pub(crate) fn commit_table_col_widths(
        &mut self,
        resize: TableColResize,
        mut widths: Vec<f32>,
        cx: &mut Context<Self>,
    ) {
        let Some(region) = self
            .scan_data()
            .tables
            .iter()
            .find(|r| r.lines.start == resize.header_row)
            .cloned()
        else {
            return;
        };
        let Some(w) = widths.get_mut(resize.col) else {
            return;
        };
        *w = resize.width.max(24.);
        let marker = zorite_markdown::syntax::table_marker_text(region.style, Some(&widths));
        self.rewrite_table_marker(&region, marker, cx);
    }

    /// The caret's table position as `(row, cell_index, grapheme_index)`, or
    /// `None` outside a table. Lets structural edits keep the caret put.
    pub(crate) fn caret_table_cell_pos(&self) -> Option<(usize, usize, usize)> {
        let (row, _) = self.row_col(self.cursor_offset());
        self.caret_table_block()?;
        let starts = self.line_starts();
        let row_start = starts[row];
        let line = &self.content[row_start..self.line_end(row)];
        let line_col = self.cursor_offset() - row_start;
        let ranges = markdown_syntax::table_cell_ranges(line);
        let cell = table_cell_at(&ranges, line_col);
        let in_cell = ranges.get(cell).map_or(0, |r| {
            let byte = line_col.saturating_sub(r.start).min(r.len());
            line[r.clone()]
                .grapheme_indices(true)
                .take_while(|(i, _)| *i < byte)
                .count()
        });
        Some((row, cell, in_cell))
    }

    /// Source byte offset of `(row, cell, grapheme_index)` in the current content,
    /// clamping the cell + offset to what that row actually has.
    pub(crate) fn caret_pos_for_cell(&self, row: usize, cell: usize, in_cell: usize) -> usize {
        let starts = self.line_starts();
        let Some(&row_start) = starts.get(row) else {
            return self.content.len();
        };
        let line = &self.content[row_start..self.line_end(row)];
        let ranges = markdown_syntax::table_cell_ranges(line);
        if ranges.is_empty() {
            return row_start;
        }
        let r = &ranges[cell.min(ranges.len() - 1)];
        if r.is_empty() {
            // Blank cells trim to their closing pipe. Prefer the preceding padding.
            return row_start
                + if line[..r.start].ends_with(' ') {
                    r.start - 1
                } else {
                    r.start
                };
        }
        let offset = line[r.clone()]
            .grapheme_indices(true)
            .nth(in_cell)
            .map_or(r.len(), |(i, _)| i);
        row_start + r.start + offset
    }

    /// Insert an empty column left/right of the caret's column (a cell added to
    /// every row; the separator gets a default-left marker). The caret stays in its
    /// cell. No-op outside a table.
    pub fn insert_table_column(&mut self, right: bool, cx: &mut Context<Self>) {
        let Some((row, cell, in_cell)) = self.caret_table_cell_pos() else {
            return;
        };
        let at = cell + usize::from(right);
        self.rewrite_table_columns(
            ColEdit::Insert(at),
            (row, cell + usize::from(!right), in_cell),
            cx,
        );
    }

    /// Keep a grapheme anchor when deleting a column. Never remove the only column.
    pub fn delete_table_column(&mut self, cx: &mut Context<Self>) {
        let Some((row, cell, in_cell)) = self.caret_table_cell_pos() else {
            return;
        };
        self.rewrite_table_columns(ColEdit::Delete(cell), (row, cell, in_cell), cx);
    }

    pub(super) fn grid_column_count(&self, rows: Range<usize>, min: usize) -> usize {
        // Selection changes can reveal markers but not change the grid's
        // column count. Reuse the published count while the bytes match.
        if self
            .layout
            .stamp
            .is_some_and(|s| s.display_revision == self.content_gen)
            && let Some(Some(t)) = self.layout.table_rows.get(rows.start)
        {
            return t.col_widths.len();
        }
        rows.map(|row| markdown_syntax::table_cell_ranges(self.line_str(row)).len())
            .max()
            .unwrap_or(min)
            .max(min)
    }

    /// Splice the affected cells and any corresponding explicit widths in a
    /// single committed edit. Copy all padding, escapes and mixed EOLs verbatim.
    pub(super) fn rewrite_table_columns(
        &mut self,
        edit: ColEdit,
        caret: (usize, usize, usize),
        cx: &mut Context<Self>,
    ) {
        let Some(region) = self.caret_table_region() else {
            return;
        };
        let columns = self.grid_column_count(region.lines.clone(), region.aligns.len());
        match edit {
            ColEdit::Delete(c) if c >= columns || columns <= 1 => return,
            ColEdit::Insert(c) if c > columns => return,
            _ => {}
        }
        let header = region.lines.start;
        let first = region.marker_line.unwrap_or(header);
        let start = self.line_starts()[first];
        let end = self.line_end(region.lines.end - 1);
        let mut new_block = String::with_capacity(end - start);
        for row in first..region.lines.end {
            let line = self.line_str(row);
            if row == first && row < header {
                if region.col_widths_attr.is_some() {
                    new_block.push_str(&edit_widths(line, edit));
                } else {
                    new_block.push_str(line);
                }
            } else {
                new_block.push_str(&edit_cells(line, edit, columns, row == header + 1));
            }
            if row + 1 < region.lines.end {
                new_block.push_str(&self.content[self.line_end(row)..self.after_line(row)]);
            }
        }
        self.commit_replacement(
            start..end,
            &new_block,
            CommitPolicy::Command,
            |e, _| e.caret_pos_for_cell(caret.0, caret.1, caret.2),
            cx,
        );
    }
}

/// A short body/header row's last cell spans the rest of the grid. An
/// insertion inside that span extends it. A deletion shrinks it without
/// losing text which still belongs to the remaining covered columns.
fn edit_cells(line: &str, edit: ColEdit, columns: usize, separator: bool) -> String {
    let cells = markdown_syntax::table_cell_ranges(line);
    let mut result = line.to_owned();
    if cells.is_empty() {
        return result;
    }
    let raw_start = |i: usize| line[..cells[i].start].trim_end().len();
    let raw_end = |i: usize| line.len() - line[cells[i].end..].trim_start().len();
    let span = !separator && cells.len() < columns;
    match edit {
        ColEdit::Insert(at) => {
            let blank = if separator { " --- |" } else { "  |" };
            if at < cells.len() {
                result.insert_str(raw_start(at), blank);
            } else if !span && at == cells.len() {
                let end = raw_end(cells.len() - 1);
                if line[end..].starts_with('|') {
                    result.insert_str(end + 1, blank);
                } else {
                    result.push_str(" |");
                    result.push_str(blank);
                }
            }
        }
        ColEdit::Delete(at)
            if cells.len() > 1 && at < cells.len() && !(span && at + 1 == cells.len()) =>
        {
            let end = raw_end(at);
            result.replace_range(
                raw_start(at)..end + usize::from(line[end..].starts_with('|')),
                "",
            );
        }
        ColEdit::Delete(_) => {}
    }
    result
}

/// Widths are an optional fixed prefix. Preserve decimal spelling, style,
/// indentation and other marker attributes. New manually-sized columns
/// start at 96 logical pixels, flexible columns remain flexible.
fn edit_widths(line: &str, edit: ColEdit) -> String {
    let mut result = line.to_owned();
    let Some((i, _)) = line
        .match_indices("cols=")
        .find(|(i, _)| line[..*i].ends_with(char::is_whitespace))
    else {
        return result;
    };
    let start = i + "cols=".len();
    let attr = line[start..].split_whitespace().next().unwrap_or("");
    let mut widths: Vec<_> = attr.split(',').collect();
    match edit {
        ColEdit::Insert(at) if at <= widths.len() => widths.insert(at, "96"),
        ColEdit::Delete(at) if at < widths.len() => {
            widths.remove(at);
        }
        _ => return result,
    }
    if widths.is_empty() {
        result.replace_range(i..start + attr.len(), "");
    } else {
        result.replace_range(start..start + attr.len(), &widths.join(","));
    }
    result
}

/// Project one cell once, then use these exact runs/maps for measurement,
/// paint, caret placement and pointer hit-testing.
pub(crate) fn project_cell(
    source: &str,
    font: &Font,
    color: Hsla,
    style: Option<&SyntaxStyle>,
    caret: Option<usize>,
    selected: bool,
) -> ProjectedCell {
    let (text, runs, map) = if let Some(style) = style {
        markdown_syntax::cell_runs(source, font, color, caret, selected, style)
    } else {
        (
            source.to_owned(),
            vec![TextRun {
                len: source.len(),
                font: font.clone(),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            }],
            (0..=source.len()).collect(),
        )
    };
    ProjectedCell {
        text: text.into(),
        runs: std::rc::Rc::new(runs),
        map: std::rc::Rc::new(map),
    }
}

fn cell_run_slice(runs: &[TextRun], range: Range<usize>) -> Vec<TextRun> {
    let mut offset = 0;
    runs.iter()
        .filter_map(|run| {
            let start = offset.max(range.start);
            offset += run.len;
            let end = offset.min(range.end);
            (end > start).then(|| {
                let mut r = run.clone();
                r.len = end - start;
                r
            })
        })
        .collect()
}

/// Projected text widths, independent of available space and cell padding.
pub(crate) struct TableMetrics {
    minimum: Vec<f32>,
    preferred: Vec<f32>,
    // Empty for rectangular tables. Index is the first column of a trailing span.
    spans: Vec<SpanRequirement>,
}

#[derive(Clone, Copy, Default)]
struct SpanRequirement {
    minimum: f32,
    preferred: f32,
}

pub(super) struct TableColumns {
    pub(super) widths: std::rc::Rc<[Pixels]>,
    pub(super) pad: Pixels,
}

impl TableMetrics {
    pub(super) fn allocate(
        &self,
        available: Option<Pixels>,
        fixed: impl Fn(usize) -> Option<f32>,
    ) -> TableColumns {
        // Keep requested outer widths stable. Only flexible columns contribute
        // padding that can be reclaimed when the grid is just too wide.
        let budget = available.map(f32::from);
        let fair = budget.unwrap_or(f32::INFINITY) / self.minimum.len() as f32;
        let mut reserved = 0.;
        let mut flexible = 0;
        let mut pad_limit = TABLE_CELL_PAD;
        let mut minimum = self.minimum.clone();
        let mut preferred = self.preferred.clone();
        for (col, text_min) in self.minimum.iter().enumerate() {
            if let Some(requested) = fixed(col) {
                let width = requested.max(text_min + MIN_TABLE_CELL_PAD * 2.);
                pad_limit = pad_limit.min((width - text_min) / 2.);
                minimum[col] = width;
                preferred[col] = width;
                reserved += width;
            } else {
                reserved += if preferred[col] + MIN_TABLE_CELL_PAD * 2. <= fair {
                    preferred[col]
                } else {
                    *text_min
                };
                flexible += 1;
            }
        }
        let pad = budget.filter(|_| flexible > 0).map_or(TABLE_CELL_PAD, |w| {
            ((w - reserved) / (2. * flexible as f32))
                .floor()
                .clamp(MIN_TABLE_CELL_PAD, TABLE_CELL_PAD)
        });
        if !self.spans.is_empty() {
            // A covered span uses one pair of insets. Leave enough room for the
            // preceding column minima, including padding on flexible columns.
            let total: f32 = minimum.iter().sum();
            let mut prefix = 0.;
            let mut flex_before = 0;
            for (col, span) in self.spans.iter().enumerate() {
                if span.minimum > 0. {
                    if let Some(budget) = budget {
                        pad_limit = pad_limit.min(
                            (budget - prefix - span.minimum) / (2. * (flex_before + 1) as f32),
                        );
                    }
                    if flex_before == flexible {
                        pad_limit = pad_limit.min((total - prefix - span.minimum) / 2.);
                    }
                }
                prefix += minimum[col];
                flex_before += usize::from(fixed(col).is_none());
            }
        }
        let pad = pad.min(pad_limit.max(MIN_TABLE_CELL_PAD));
        for col in 0..minimum.len() {
            if fixed(col).is_none() {
                minimum[col] += pad * 2.;
                preferred[col] += pad * 2.;
            }
        }
        if !self.spans.is_empty() {
            self.apply_spans(&mut minimum, &mut preferred, pad * 2., fixed);
        }
        let widths = crate::table_layout::column_widths(&minimum, &preferred, budget)
            .into_iter()
            .map(px)
            .collect();
        TableColumns {
            widths,
            pad: px(pad),
        }
    }

    /// All multi-column cells cover suffixes, so the constraints are nested.
    /// Solve the innermost first. Smaller spans count toward larger ones.
    fn apply_spans(
        &self,
        minimum: &mut [f32],
        preferred: &mut [f32],
        insets: f32,
        fixed: impl Fn(usize) -> Option<f32>,
    ) {
        let mut suffix_min = vec![0.; minimum.len() + 1];
        let mut preferred_sum = 0.;
        let mut flexible_col = None;
        for col in (0..minimum.len()).rev() {
            if fixed(col).is_none() {
                flexible_col = Some(col);
            }
            preferred[col] = preferred[col].max(minimum[col]);
            preferred_sum += preferred[col];
            suffix_min[col] = minimum[col] + suffix_min[col + 1];
            let span = self.spans[col];
            if span.minimum == 0. {
                continue;
            }
            suffix_min[col] = suffix_min[col].max(span.minimum + insets);
            // Authored widths may wrap prose. Enlarge an all-fixed span only
            // when its longest unbreakable text would otherwise be clipped.
            let target =
                flexible_col.map_or(span.minimum, |_| span.preferred.max(span.minimum)) + insets;
            let extra = (target - preferred_sum).max(0.);
            preferred[flexible_col.unwrap_or(col)] += extra;
            preferred_sum += extra;
        }

        // Realize the smallest feasible total inside the preferred widths.
        // Leave available width in later columns, where it also satisfies the
        // narrower spans.
        let mut remaining = suffix_min[0];
        for col in 0..minimum.len() {
            preferred_sum -= preferred[col];
            minimum[col] = minimum[col].max(remaining - preferred_sum);
            remaining -= minimum[col];
        }
    }
}

pub(super) fn measure_table_columns(
    editor: &EditorState,
    region: &markdown_syntax::TableRegion,
    window: &mut Window,
    base_font: &Font,
    font_size: Pixels,
    color: Hsla,
    style: Option<&SyntaxStyle>,
) -> TableMetrics {
    let cols = region
        .lines
        .clone()
        .filter(|&li| li != region.lines.start + 1)
        .map(|li| markdown_syntax::table_cells(editor.line_str(li)).len())
        .max()
        .unwrap_or(0)
        .max(region.aligns.len())
        .max(1);
    let em = f32::from(measure_width(window, "m", base_font, font_size)).ceil();
    let mut minimum = vec![em; cols];
    let mut preferred = minimum.clone();
    let mut spans = Vec::new();
    for li in region
        .lines
        .clone()
        .filter(|&li| li != region.lines.start + 1)
    {
        let font = cell_font(base_font, li == region.lines.start);
        let cells = markdown_syntax::table_cells(editor.line_str(li));
        let cells_len = cells.len();
        for (c, source) in cells.into_iter().enumerate() {
            let (min_width, pref_width) = if cell_columns(cols, cells_len, c).len() > 1 {
                spans.resize(cols, SpanRequirement::default());
                let span = &mut spans[c];
                (&mut span.minimum, &mut span.preferred)
            } else {
                (&mut minimum[c], &mut preferred[c])
            };
            let cell = project_cell(source, &font, color, style, None, false);
            let shaped =
                window
                    .text_system()
                    .shape_line(cell.text.clone(), font_size, &cell.runs, None);
            *pref_width = pref_width.max(f32::from(shaped.width()).ceil());
            for (offset, word) in cell
                .text
                .split_word_bound_indices()
                .filter(|(_, w)| !w.trim().is_empty())
            {
                let runs = cell_run_slice(&cell.runs, offset..offset + word.len());
                let width = window
                    .text_system()
                    .shape_line(word.to_owned().into(), font_size, &runs, None)
                    .width();
                *min_width = min_width.max(f32::from(width).ceil());
            }
        }
    }
    TableMetrics {
        minimum,
        preferred,
        spans,
    }
}

/// Horizontal inset (px) of a table cell's text from its column's left edge.
pub(crate) const TABLE_CELL_PAD: f32 = 10.;
const MIN_TABLE_CELL_PAD: f32 = 4.;
/// Existing symmetric insets reserve room for contextual handles.
pub(crate) const TABLE_GUTTER: f32 = 22.;

/// The font a table cell is rendered with — bold in the header row.
fn cell_font(font: &Font, is_header: bool) -> Font {
    let mut f = font.clone();
    if is_header {
        f.weight = gpui::FontWeight::BOLD;
    }
    f
}

/// Shape a table cell's `content` into a single (unwrapped) line, for exact
/// caret / hit-test geometry that matches the kerned glyphs `paint_table_row`
/// renders (measuring prefixes in isolation drifts by their kerning).
pub(super) fn shape_cell(
    window: &mut Window,
    cell: &ProjectedCell,
    font_size: Pixels,
    wrap: Option<Pixels>,
) -> Option<WrappedLine> {
    window
        .text_system()
        .shape_text(cell.text.clone(), font_size, &cell.runs, wrap, None)
        .ok()?
        .into_iter()
        .next()
}

/// A wide table's scroll thumb — its visual rect, (padded) grab rect, and
/// the mapping from thumb travel to content scroll. Built in prepaint (with
/// a hand-cursor hitbox), drawn in paint, committed for drag hit-tests.
#[derive(Clone, Copy)]
pub(crate) struct TableThumb {
    pub(crate) rect: Bounds<Pixels>,
    pub(crate) grab: Bounds<Pixels>,
    /// Header row — the table's `table_scroll_x` key.
    pub(crate) header: usize,
    /// Content px scrolled per px of thumb travel.
    pub(crate) factor: f32,
    pub(crate) color: Hsla,
}

/// Ignore subpixel summation noise when adding proportional column widths.
pub(super) fn table_overflow(total: Pixels, available: Pixels) -> Pixels {
    let overflow = total - available;
    if overflow > px(0.001) {
        overflow
    } else {
        px(0.)
    }
}

/// The table content's LEFT x, given the note column's `origin`/`width`, the
/// table's `total` width and its already-clamped horizontal scroll `sx`.
///
/// LTR sits `TABLE_GUTTER` in from the left edge (the row handles live in that
/// gutter) and scrolls leftward. An RTL table mirrors it (#66): the grid hugs
/// the RIGHT edge with the gutter on the other side — the reader's
/// `.mr(22).ml_auto()` — and its scroll reveals content to the left. Either
/// way the visible band is `TABLE_GUTTER` narrower than the note column, so
/// [`EditorState::table_sx`]'s clamp is direction-agnostic.
///
/// The single source for every x on a table: paint, hit-tests, the caret,
/// the resize bands and the add/delete affordances all derive from it, so
/// they cannot drift apart.
pub(crate) fn table_left_x(
    origin: Pixels,
    width: Pixels,
    total: Pixels,
    sx: Pixels,
    rtl: bool,
) -> Pixels {
    if rtl {
        origin + width - px(TABLE_GUTTER) - total + sx
    } else {
        origin + px(TABLE_GUTTER) - sx
    }
}

/// The same physical viewport clips LTR and RTL grids. Direction determines
/// where the content starts within it and how the scroll offset is applied.
pub(crate) fn table_visible_band(origin: Pixels, width: Pixels) -> (Pixels, Pixels) {
    (
        origin + px(TABLE_GUTTER),
        origin + (width - px(TABLE_GUTTER)).max(px(TABLE_GUTTER)),
    )
}

pub(crate) fn table_content_mask(bounds: Bounds<Pixels>) -> gpui::ContentMask<Pixels> {
    let (left, right) = table_visible_band(bounds.left(), bounds.size.width);
    gpui::ContentMask {
        bounds: Bounds::from_corners(point(left, bounds.top()), point(right, bounds.bottom())),
    }
}

/// The header row of the table that `t` (the grid row at line `row`) belongs
/// to — the key of its horizontal-scroll entry.
fn table_header_row(t: &TableRow, row: usize) -> usize {
    match t.body_index {
        Some(b) => row.saturating_sub(b + 2),
        None if t.is_separator => row.saturating_sub(1),
        None => row,
    }
}

/// Distance from the table's LEFT edge to column `c`'s left edge.
///
/// Mirrored for an RTL table, so column 0 sits at the right — matching the
/// reader's `flex_row_reverse`. Every place that turns a column into an x goes
/// through this: paint, caret, selection bands, resize grips. They have to
/// agree, or clicking lands in a different cell than the one drawn there.
pub(crate) fn col_offset(col_widths: &[Pixels], cells_len: usize, c: usize, rtl: bool) -> Pixels {
    let before: Pixels = col_widths[..c.min(col_widths.len())].iter().copied().sum();
    if !rtl {
        return before;
    }
    let total: Pixels = col_widths.iter().copied().sum();
    total - before - cell_span_width(col_widths, cells_len, c)
}

/// The width available to cell `c` of a row with `cells_len` cells: a short
/// row's LAST cell spans the remaining columns (reader parity — e.g. a
/// two-cell header over a wider body), otherwise its own column.
fn cell_columns(cols: usize, cells_len: usize, c: usize) -> Range<usize> {
    let end = if c + 1 == cells_len {
        cols
    } else {
        (c + 1).min(cols)
    };
    c.min(cols)..end
}

pub(crate) fn cell_span_width(col_widths: &[Pixels], cells_len: usize, c: usize) -> Pixels {
    col_widths[cell_columns(col_widths.len(), cells_len, c)]
        .iter()
        .copied()
        .sum()
}

pub(crate) fn table_row_wrap_rows(
    window: &mut Window,
    table: &TableRow,
    font_size: Pixels,
) -> usize {
    let pad = table.pad;
    let mut rows = 1;
    for (c, cell) in table.projected.iter().enumerate() {
        if cell.text.is_empty() {
            continue;
        }
        let cw = cell_span_width(&table.col_widths, table.projected.len(), c);
        if cw == px(0.) {
            continue;
        }
        let avail = (cw - pad * 2.).max(px(8.));
        if let Some(wl) = shape_cell(window, cell, font_size, Some(avail)) {
            rows = rows.max(wl.wrap_boundaries().len() + 1);
        }
    }
    rows
}

/// The cell a source column `col` (line-local) falls in for a table row — clamped
/// to the nearest cell when `col` is in a pipe/space between cells.
fn table_cell_at(cells: &[Range<usize>], col: usize) -> usize {
    cells
        .iter()
        .position(|r| col <= r.end)
        .unwrap_or(cells.len().saturating_sub(1))
}

/// Screen position of the caret at source column `col` (line-local) inside a
/// table row's rendered cells: `(x, cell_index, in_cell_offset)`. Mirrors
/// `paint_table_row`'s layout (cumulative column widths + pad + alignment).
pub(crate) fn table_caret_pos(
    t: &TableRow,
    col: usize,
    left: Pixels,
    font_size: Pixels,
    line_h: Pixels,
    window: &mut Window,
) -> Option<(Pixels, Pixels, usize, usize)> {
    if t.cell_ranges.is_empty() {
        return None;
    }
    let pad = t.pad;
    let cell = table_cell_at(&t.cell_ranges, col);
    let range = t.cell_ranges.get(cell)?;
    let content = t.projected.get(cell)?;
    let in_cell = col.saturating_sub(range.start).min(range.len());
    let display = display_col_in(Some(&content.map), in_cell).min(content.text.len());
    let cell_x = left + col_offset(&t.col_widths, t.cell_ranges.len(), cell, t.rtl);
    let cw = cell_span_width(&t.col_widths, t.cell_ranges.len(), cell);
    // The header is bold, so shape with the bold font or the caret lands left of
    // the (wider) bold glyphs; position_for_index gives the exact kerned x — and,
    // shaped at the cell's width, the wrap row's y for drag-narrowed columns.
    let avail = (cw - pad * 2.).max(px(8.));
    let wl = shape_cell(window, content, font_size, Some(avail))?;
    let mut pos = crate::table_layout::cell_position(&wl, display, line_h);
    let wrapped = !wl.wrap_boundaries().is_empty();
    // A cell holding right-to-left text needs the same index↔x map the rest of
    // the editor uses: gpui's `position_for_index` collapses every offset in an
    // RTL run onto one x, which is a caret that won't move through the word.
    // Only an unwrapped cell can use it — a map's x's run along the single
    // pre-wrap line (same limit as elsewhere).
    if !wrapped && zorite_markdown::syntax::contains_rtl(&content.text) {
        let map = gpui_bidi::shaped::map_of_wrapped(&wl, content.text.len());
        pos.x = px(map.x_for_index(display));
    }
    let align_off = cell_alignment_offset(&wl, pos.y, line_h, avail, cell_alignment(t, cell));
    Some((cell_x + pad + align_off + pos.x, pos.y, cell, in_cell))
}

/// Match GPUI's per-wrap-line paint alignment, including a short last line.
pub(super) fn cell_alignment(t: &TableRow, cell: usize) -> gpui::TextAlign {
    match t.aligns.get(cell) {
        Some(markdown_syntax::Align::Center) => gpui::TextAlign::Center,
        Some(markdown_syntax::Align::Right) => gpui::TextAlign::Right,
        None if t.rtl => gpui::TextAlign::Right,
        _ => gpui::TextAlign::Left,
    }
}

pub(super) fn cell_alignment_offset(
    line: &WrappedLine,
    y: Pixels,
    line_h: Pixels,
    available: Pixels,
    align: gpui::TextAlign,
) -> Pixels {
    let row = ((y.max(px(0.)) / line_h) as usize).min(line.wrap_boundaries().len());
    let boundary_x = |i: usize| {
        let b = line.wrap_boundaries()[i];
        line.runs()[b.run_ix].glyphs[b.glyph_ix].position.x
    };
    let start = if row == 0 {
        px(0.)
    } else {
        boundary_x(row - 1)
    };
    let end = if row == line.wrap_boundaries().len() {
        line.unwrapped_layout.width
    } else {
        boundary_x(row)
    };
    let remaining = available - (end - start);
    match align {
        gpui::TextAlign::Left => px(0.),
        gpui::TextAlign::Center => remaining / 2.,
        gpui::TextAlign::Right => remaining,
    }
}

/// The byte offset within `content` whose rendered x (from the text's left edge)
/// is closest to `target` — hit-tests a click inside a table cell, using the
/// shaped line so it matches the kerned glyphs.
fn cell_offset_for_point(
    content: &ProjectedCell,
    wl: &WrappedLine,
    target: Point<Pixels>,
    line_h: Pixels,
) -> usize {
    let display = if wl.wrap_boundaries().is_empty()
        && zorite_markdown::syntax::contains_rtl(&content.text)
    {
        gpui_bidi::shaped::map_of_wrapped(wl, content.text.len()).index_for_x(f32::from(target.x))
    } else {
        match wl.closest_index_for_position(
            point(
                target.x,
                target.y.max(px(0.)).min(wl.size(line_h).height - px(1.)),
            ),
            line_h,
        ) {
            Ok(i) | Err(i) => i,
        }
    };
    content
        .map
        .get(display)
        .copied()
        .unwrap_or_else(|| *content.map.last().unwrap_or(&0))
}

/// Paint a table row as a grid (W4c): a top border (+ bottom on the last row),
/// a left border per column + a right outer border, and each cell's text aligned
/// within its (content-fit) column. A separator row is a single horizontal rule.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_table_row(
    t: &TableRow,
    origin: Point<Pixels>,
    row_h: Pixels,
    _font: &Font,
    font_size: Pixels,
    line_h: Pixels,
    _color: Hsla,
    window: &mut Window,
    cx: &mut App,
) {
    use markdown_syntax::TableStyle;
    let thick = px(1.);
    // The collapsed `|---|` separator draws nothing — the outer box + the next
    // row's top divider form the header/body border.
    if t.is_separator {
        return;
    }
    let style = t.style;
    let vlines = matches!(style, TableStyle::Grid);
    // A single rule under the header (Striped/Minimal) vs a divider under every
    // row (Grid) vs none (Header).
    let header_rule = matches!(style, TableStyle::Striped | TableStyle::Minimal);
    let table_w = t.col_widths.iter().sum();
    // Row shading (painted first, behind everything): the header for the Header
    // style; alternate body rows for Striped.
    let shaded = match style {
        TableStyle::Header => t.is_header,
        TableStyle::Striped => t.body_index.is_some_and(|b| b % 2 == 1),
        _ => false,
    };
    if shaded {
        window.paint_quad(fill(Bounds::new(origin, size(table_w, row_h)), t.shade));
    }
    // Horizontal divider at the row's top: under every row (Grid, header excepted —
    // the box covers it), or just under the header (Striped/Minimal: the first body
    // row's top), or never (Header).
    let top_divider = if matches!(style, TableStyle::Grid) {
        !t.is_header
    } else {
        header_rule && t.body_index == Some(0)
    };
    if top_divider {
        window.paint_quad(fill(Bounds::new(origin, size(table_w, thick)), t.border));
    }
    let pad = t.pad;
    for c in 0..t.projected.len() {
        let cw = cell_span_width(&t.col_widths, t.projected.len(), c);
        let x = origin.x + col_offset(&t.col_widths, t.projected.len(), c, t.rtl);
        // Inner cell separator at the left of every cell except the first (Grid
        // only; the other styles drop vertical lines). A short row draws no
        // dividers past its last cell — that cell spans the remaining columns.
        if vlines && c > 0 {
            // The divider goes on the column's LEADING edge — its right on an
            // RTL table, where reading starts.
            let dx = if t.rtl { x + cw - thick } else { x };
            window.paint_quad(fill(
                Bounds::new(point(dx, origin.y), size(thick, row_h)),
                t.border,
            ));
        }
        if let Some(cell) = t.projected.get(c).filter(|s| !s.text.is_empty()) {
            // Shaped at the cell's width so a drag-narrowed column word-wraps
            // (the row height already reserves the wrap rows). Top-anchored at
            // the single-line pad, not centered — wraps grow downward. A short
            // row's last cell spans the remaining columns.
            let avail = (cw - pad * 2.).max(px(8.));
            if let Some(shaped) = shape_cell(window, cell, font_size, Some(avail)) {
                let align = cell_alignment(t, c);
                let _ = shaped.paint_background(
                    point(x + pad, origin.y + px(6.)),
                    line_h,
                    align,
                    Some(Bounds::new(
                        point(x + pad, origin.y + px(6.)),
                        size(avail, (row_h - px(12.)).max(line_h)),
                    )),
                    window,
                    cx,
                );
                let _ = shaped.paint(
                    point(x + pad, origin.y + px(6.)),
                    line_h,
                    align,
                    Some(Bounds::new(
                        point(x + pad, origin.y + px(6.)),
                        size(avail, (row_h - px(12.)).max(line_h)),
                    )),
                    window,
                    cx,
                );
            }
        }
    }
}

/// Keep the perimeter and internal grid visible even when the highlighted
/// cell is flush with a table edge. The final clip is still the viewport.
pub(crate) fn paint_table_outline(bounds: Bounds<Pixels>, accent: Hsla, window: &mut Window) {
    window.paint_quad(PaintQuad {
        bounds: bounds.inset(px(1.)),
        corner_radii: Corners::all(px(2.)),
        background: hsla(0., 0., 0., 0.).into(),
        border_widths: Edges::all(px(1.5)),
        border_color: accent,
        border_style: BorderStyle::Solid,
    });
}

/// Physical grid column under x. Unlike a text hit, a trailing span still
/// exposes every constituent column in the header gutter.
pub(super) fn grid_column_at(t: &TableRow, left: Pixels, x: Pixels) -> Option<usize> {
    let mut edge = if t.rtl {
        left + t.col_widths.iter().copied().sum::<Pixels>()
    } else {
        left
    };
    for (col, &width) in t.col_widths.iter().enumerate() {
        let next = if t.rtl { edge - width } else { edge + width };
        if x >= edge.min(next) && x < edge.max(next) {
            return Some(col);
        }
        edge = next;
    }
    None
}

#[derive(Clone, Copy)]
pub(super) struct TableHandle {
    pub(super) bounds: Bounds<Pixels>,
    pub(super) row: usize,
    pub(super) col: usize,
    pub(super) scope: table_menu::Scope,
}

pub(super) struct TableAffordance {
    pub(super) target: TableHandle,
    pub(super) hit: Hitbox,
    pub(super) outline: Bounds<Pixels>,
    pub(super) accent: Hsla,
}

impl TableAffordance {
    pub(super) fn paint(&self, paint: Option<EditorPaint>, window: &mut Window) {
        window.set_cursor_style(CursorStyle::PointingHand, &self.hit);
        let b = self.target.bounds;
        let active = self.hit.is_hovered(window);
        let color = if active {
            window
                .paint_quad(fill(b.inset(px(1.)), self.accent).corner_radii(Corners::all(px(2.))));
            paint.map_or(gpui::white(), |p| p.grid_ink)
        } else {
            paint.map_or(self.accent, |p| p.row_grip)
        };
        let row = self.target.scope == table_menu::Scope::Row;
        for offset in [-4., 0., 4.] {
            let (x, y) = if row { (0., offset) } else { (offset, 0.) };
            let origin = b.center() + point(px(x - 1.), px(y - 1.));
            window.paint_quad(fill(Bounds::new(origin, size(px(2.), px(2.))), color));
        }
    }
}

/// An in-progress table column-border drag (issue #16): identifies the column
/// by its table's header line + index, and carries the live width the shaping
/// applies each frame; release writes it into the marker's `cols=` list.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct TableColResize {
    pub(crate) header_row: usize,
    pub(crate) col: usize,
    pub(crate) width: f32,
}

/// A column-resize grip: a slim band over one column's right border in the
/// hovered table (issue #16). Dragging it resizes that column live.
pub(crate) struct ColResizeGrip {
    pub(crate) band: Bounds<Pixels>,
    pub(crate) hit: Hitbox,
    pub(crate) header_row: usize,
    pub(crate) col: usize,
    pub(crate) width: f32,
    /// The border's x + the table's vertical extent, for painting the accent
    /// line while hovered/dragged.
    pub(crate) x: Pixels,
    pub(crate) top: Pixels,
    pub(crate) bottom: Pixels,
    pub(crate) accent: Hsla,
}

#[cfg(test)]
mod span_allocation_tests {
    use super::*;

    #[test]
    fn nested_minimums_charge_one_pair_of_insets_and_respect_fixed_widths() {
        let mut spans = vec![SpanRequirement::default(); 4];
        spans[1] = SpanRequirement {
            minimum: 120.,
            preferred: 260.,
        };
        spans[2] = SpanRequirement {
            minimum: 72.,
            preferred: 150.,
        };
        let metrics = TableMetrics {
            minimum: vec![5.; 4],
            preferred: vec![20.; 4],
            spans,
        };
        let authored = [40., 48., 40., 40.];
        // At every budget the words fit inside the authored geometry with
        // four-pixel insets. Extra space is not permission to widen a column.
        for budget in [167., 168., 300.] {
            let allocation = metrics.allocate(Some(px(budget)), |c| Some(authored[c]));
            assert_eq!(allocation.pad, px(4.));
            assert_eq!(&*allocation.widths, &authored.map(px));
        }
        // With the second column flexible the same 168px is the true minimum.
        // Below that budget the table must overflow. At larger sizes it wraps
        // or grows until the preferred width of the covered span is reached.
        for (budget, expected) in [(150., 168.), (168., 168.), (220., 220.), (500., 308.)] {
            let allocation =
                metrics.allocate(Some(px(budget)), |c| (c != 1).then_some(authored[c]));
            let w = &allocation.widths;
            assert_eq!((w[0], w[2], w[3]), (px(40.), px(40.), px(40.)));
            assert_eq!(w.iter().copied().sum::<Pixels>(), px(expected));
        }
    }
}
