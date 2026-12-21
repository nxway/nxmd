//! Table commands share one target, preview and execution path for mouse and keyboard.
use super::*;

const ITEM_H: f32 = 25.;

fn menu_height(rows: usize, window: &Window) -> Pixels {
    px(rows as f32 * ITEM_H).min((window.viewport_size().height - px(44.)).max(px(ITEM_H)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    Row,
    Column,
    Cell,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Command {
    Edit(TableMenuAction),
    Select,
    Fit,
    Width(i32),
}

#[derive(Clone, Copy)]
pub(super) struct TableMenu {
    anchor: Point<Pixels>,
    scope: Scope,
    header: usize,
    row: usize,
    col: usize,
    columns: usize,
    active: Option<Command>,
    selection: u64,
    pointer: Point<Pixels>,
}

struct Item {
    label: SharedString,
    command: Command,
    checked: bool,
    separator: bool,
}

impl TableMenu {
    fn title(self) -> String {
        let row = if self.row == self.header {
            "Header".to_owned()
        } else {
            format!("Row {}", self.row - self.header - 1)
        };
        let column = format!("Column {}", self.col + 1);
        match self.scope {
            Scope::Row => row,
            Scope::Column => column,
            Scope::Cell => format!("{row}   ·   {column}"),
        }
    }

    fn items(self, editor: &EditorState) -> Vec<Item> {
        use Command::*;
        use TableMenuAction::*;
        use markdown_syntax::{Align, TableStyle};
        let labels = &editor.labels;
        let scan = editor.scan_data();
        let Some(region) = scan.tables.iter().find(|r| r.lines.start == self.header) else {
            return vec![];
        };
        let mut items = Vec::new();
        let mut add = |label: SharedString, command, checked, separator| {
            items.push(Item {
                label,
                command,
                checked,
                separator,
            });
        };
        // A header cannot be deleted independently or have a body row above
        // it. Never offer an operation that would destroy the only column.
        if self.scope != Scope::Column {
            if self.row != self.header {
                add(
                    labels.insert_row_above.clone(),
                    Edit(InsertRowAbove),
                    false,
                    false,
                );
            }
            add(
                labels.insert_row_below.clone(),
                Edit(InsertRowBelow),
                false,
                false,
            );
            add(
                labels.duplicate_row.clone(),
                Edit(DuplicateRow),
                false,
                false,
            );
            if self.row != self.header {
                add(labels.delete_row.clone(), Edit(DeleteRow), false, false);
            }
        }
        if self.scope != Scope::Row {
            add(
                labels.insert_column_left.clone(),
                Edit(InsertColLeft),
                false,
                self.scope == Scope::Cell,
            );
            add(
                labels.insert_column_right.clone(),
                Edit(InsertColRight),
                false,
                false,
            );
            add("Fit column to contents".into(), Fit, false, false);
            add("Narrow column".into(), Width(-16), false, false);
            add("Widen column".into(), Width(16), false, false);
            if self.columns > 1 {
                add(
                    labels.delete_column.clone(),
                    Edit(DeleteColumn),
                    false,
                    false,
                );
            }
            if self.scope == Scope::Cell
                && editor
                    .layout
                    .table_rows
                    .get(self.row)
                    .and_then(Option::as_ref)
                    .and_then(|row| row.cell_ranges.get(self.col))
                    .is_some_and(|r| !r.is_empty())
            {
                add("Select cell text".into(), Select, false, true);
            }
            let align = region
                .aligns
                .get(self.col)
                .copied()
                .unwrap_or(if region.rtl {
                    Align::Right
                } else {
                    Align::Left
                });
            add(
                labels.align_left.clone(),
                Edit(AlignLeft),
                align == Align::Left,
                true,
            );
            add(
                labels.align_center.clone(),
                Edit(AlignCenter),
                align == Align::Center,
                false,
            );
            add(
                labels.align_right.clone(),
                Edit(AlignRight),
                align == Align::Right,
                false,
            );
        }
        if self.scope == Scope::Cell {
            for (name, label, style) in [
                (None, &labels.grid_style, TableStyle::Grid),
                (Some("striped"), &labels.striped_style, TableStyle::Striped),
                (Some("header"), &labels.header_style, TableStyle::Header),
                (Some("minimal"), &labels.minimal_style, TableStyle::Minimal),
            ] {
                add(
                    label.clone(),
                    Edit(SetStyle(name)),
                    region.style == style,
                    name.is_none(),
                );
            }
            add(
                labels.copy_as_markdown.clone(),
                Edit(CopyTable),
                false,
                true,
            );
            add(labels.delete_table.clone(), Edit(DeleteTable), false, false);
        }
        items
    }

    /// Preview from this frame's geometry, so scrolling or a reflow cannot
    /// detach the indicator from its actual source row and column.
    pub(super) fn preview(
        self,
        header: usize,
        grid: Bounds<Pixels>,
        rows: (&[Pixels], &[Pixels]),
        table: &TableRow,
        accent: Hsla,
        danger: Hsla,
    ) -> Option<TablePreview> {
        use Command::*;
        use TableMenuAction::*;
        if self.header != header || self.row >= rows.0.len() || self.col >= table.col_widths.len() {
            return None;
        }
        let row = Bounds::new(
            point(grid.left(), grid.top() + rows.0[self.row] - rows.0[header]),
            size(grid.size.width, rows.1[self.row]),
        );
        let offset = col_offset(&table.col_widths, self.columns, self.col, table.rtl);
        let col = Bounds::new(
            point(grid.left() + offset, grid.top()),
            size(table.col_widths[self.col], grid.size.height),
        );
        let target = match self.active {
            Some(Edit(InsertRowAbove | InsertRowBelow | DuplicateRow)) => {
                let y = if self.active == Some(Edit(InsertRowAbove)) {
                    row.top()
                } else {
                    row.bottom() - px(2.)
                };
                return Some(TablePreview::Line(
                    Bounds::new(point(row.left(), y), size(row.size.width, px(2.))),
                    accent,
                ));
            }
            Some(Edit(InsertColLeft | InsertColRight)) => {
                let before = self.active == Some(Edit(InsertColLeft));
                let x = if before != table.rtl {
                    col.left()
                } else {
                    col.right() - px(2.)
                };
                return Some(TablePreview::Line(
                    Bounds::new(point(x, col.top()), size(px(2.), col.size.height)),
                    accent,
                ));
            }
            Some(Edit(DeleteTable)) => (grid, danger),
            Some(Edit(DeleteRow)) => (row, danger),
            Some(Edit(DeleteColumn)) => (col, danger),
            Some(Edit(AlignLeft | AlignCenter | AlignRight) | Width(_) | Fit) => (col, accent),
            _ if self.scope == Scope::Row => (row, accent),
            _ if self.scope == Scope::Column => (col, accent),
            _ => return None,
        };
        Some(TablePreview::Outline(target.0, target.1))
    }
}

pub(super) enum TablePreview {
    Outline(Bounds<Pixels>, Hsla),
    Line(Bounds<Pixels>, Hsla),
}

impl EditorState {
    /// Shift+F10. Selected source always keeps its ordinary clipboard menu.
    pub(super) fn open_table_menu_at_caret(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.composition.is_some() || !self.selected_range.is_empty() || !self.caret_in_table() {
            return false;
        }
        let anchor = self
            .bounds_for_offset(self.cursor_offset())
            .map(|r| r.bottom_left())
            .unwrap_or_else(|| window.viewport_size().center());
        self.show_table_menu(anchor, Scope::Cell, None, true, window, cx)
    }

    pub(super) fn open_table_handle(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(&target) = self
            .layout
            .table_handles
            .iter()
            .find(|t| t.bounds.contains(&position))
        else {
            return false;
        };
        self.focus(window, cx);
        let offset = self.caret_pos_for_cell(target.row, target.col, 0);
        // Do not jump the horizontal viewport back to the first column on
        // opening a row menu. The eventual edit owns normal caret reveal.
        self.move_to(offset, cx);
        self.follow_caret = None;
        self.show_table_menu(
            target.bounds.bottom_right(),
            target.scope,
            Some(target.col),
            false,
            window,
            cx,
        )
    }

    pub(super) fn show_table_menu(
        &mut self,
        anchor: Point<Pixels>,
        scope: Scope,
        column: Option<usize>,
        keyboard: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((row, cell, _)) = self.caret_table_cell_pos() else {
            return false;
        };
        let Some(region) = self.caret_table_region() else {
            return false;
        };
        if row == region.lines.start + 1 || self.composition.is_some() {
            return false;
        }
        let columns = self.grid_column_count(region.lines.clone(), region.aligns.len());
        let mut menu = TableMenu {
            anchor,
            scope,
            row,
            col: column.unwrap_or(cell),
            columns,
            header: region.lines.start,
            active: None,
            selection: self.selection_generation,
            pointer: window.mouse_position(),
        };
        if keyboard {
            menu.active = menu.items(self).first().map(|item| item.command);
        }
        self.menu = None;
        self.selection_pointer = None;
        self.table_menu_scroll = ScrollHandle::new();
        self.table_menu = Some(menu);
        cx.notify();
        true
    }

    pub(super) fn table_menu_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut menu) = self.table_menu else {
            return false;
        };
        let key = &event.keystroke;
        if key.modifiers.control || key.modifiers.platform || key.modifiers.alt {
            self.table_menu = None;
            cx.notify();
            return true;
        }
        let items = menu.items(self);
        let index = items
            .iter()
            .position(|item| Some(item.command) == menu.active);
        let last = items.len().saturating_sub(1);
        let next = match key.key.as_str() {
            "up" | "tab" if key.key == "up" || key.modifiers.shift => {
                index.and_then(|i| i.checked_sub(1)).unwrap_or(last)
            }
            "down" | "tab" => index.map_or(0, |i| if i >= last { 0 } else { i + 1 }),
            "home" => 0,
            "end" => last,
            "enter" | "space" => {
                if let Some(command) = menu.active {
                    self.apply_table_command(menu, command, window, cx);
                }
                return true;
            }
            _ => {
                self.table_menu = None;
                cx.notify();
                return true;
            }
        };
        menu.active = items.get(next).map(|item| item.command);
        menu.pointer = window.mouse_position();
        // The first key can arrive before GPUI has measured the scroll
        // children. Rows have fixed heights, so reveal the active item now.
        let top = px(next as f32 * ITEM_H);
        let bottom = top + px(ITEM_H);
        let offset = (-self.table_menu_scroll.offset().y)
            .min(top)
            .max(bottom - menu_height(items.len(), window));
        self.table_menu_scroll.set_offset(point(px(0.), -offset));
        self.table_menu = Some(menu);
        cx.notify();
        true
    }

    fn apply_table_command(
        &mut self,
        menu: TableMenu,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use TableMenuAction::*;
        if !self
            .table_menu
            .is_some_and(|m| m.selection == menu.selection)
            || self.selection_generation != menu.selection
            || self.composition.is_some()
        {
            return;
        }
        self.table_menu = None;
        cx.notify();
        match command {
            Command::Edit(action) => match action {
                InsertRowAbove | InsertRowBelow => {
                    self.insert_row_at_column(action == InsertRowBelow, menu.col, cx)
                }
                InsertColLeft | InsertColRight => {
                    let at = menu.col + usize::from(action == InsertColRight);
                    self.rewrite_table_columns(ColEdit::Insert(at), (menu.row, at, 0), cx);
                }
                DeleteColumn => {
                    let intra = self.caret_table_cell_pos().map_or(0, |(_, _, i)| i);
                    self.rewrite_table_columns(
                        ColEdit::Delete(menu.col),
                        (menu.row, menu.col, intra),
                        cx,
                    );
                }
                AlignLeft | AlignCenter | AlignRight => {
                    let Some(region) = self.caret_table_region() else {
                        return;
                    };
                    let align = match action {
                        AlignCenter => CellAlign::Center,
                        AlignRight => CellAlign::Right,
                        _ => CellAlign::Left,
                    };
                    self.set_column_alignment(&region, menu.col, align, cx);
                }
                _ => action.apply(self, cx),
            },
            Command::Select => {
                let Some(range) = markdown_syntax::table_cell_ranges(self.line_str(menu.row))
                    .get(menu.col)
                    .cloned()
                else {
                    return;
                };
                let start = self.line_starts()[menu.row];
                self.move_to(start + range.start, cx);
                self.select_to(start + range.end, cx);
            }
            Command::Fit if self.displayed_layout(window).is_some() => {
                self.autofit_table_col(menu.header, menu.col, window, cx)
            }
            Command::Width(delta) if self.displayed_layout(window).is_some() => {
                if let Some(widths) = self.painted_column_widths(menu.header)
                    && let Some(width) = widths.get(menu.col)
                {
                    let resize = TableColResize {
                        header_row: menu.header,
                        col: menu.col,
                        width: *width + delta as f32,
                    };
                    self.commit_table_col_widths(resize, widths, cx);
                }
            }
            _ => {}
        }
    }

    pub(super) fn render_table_menu(
        &self,
        menu: TableMenu,
        window: &Window,
        cx: &Context<Self>,
    ) -> gpui::AnyElement {
        let st = self
            .markdown_style
            .as_ref()
            .expect("table requires Markdown");
        let (fg, hover, divider, danger) = (
            st.popover_fg,
            st.popover_hover,
            st.popover_divider,
            st.popover_danger,
        );
        let focus = cx
            .try_global::<EditorPaint>()
            .map_or(st.link, |p| p.grid_control);
        let items = menu.items(self);
        let rows_height = px(items.len() as f32 * ITEM_H);
        let viewport = window.viewport_size();
        let height = menu_height(items.len(), window);
        let rows = items.into_iter().enumerate().map(|(i, item)| {
            let red = matches!(
                item.command,
                Command::Edit(
                    TableMenuAction::DeleteColumn
                        | TableMenuAction::DeleteRow
                        | TableMenuAction::DeleteTable
                )
            );
            let ink = if red { danger } else { fg };
            let command = item.command;
            let selected = menu.active == Some(command);
            div()
                .id(("table-menu-row", i))
                .h(px(ITEM_H))
                .flex_shrink_0()
                .flex()
                .items_center()
                .text_color(ink)
                .cursor_pointer()
                .gap(px(8.))
                .pr(px(10.))
                .when(item.separator, |d| d.border_t_1().border_color(divider))
                .when(selected, |d| d.bg(hover))
                .child(
                    div()
                        .h_full()
                        .w(px(3.))
                        .when(selected, |d| d.bg(if red { danger } else { focus })),
                )
                .child(div().flex_1().truncate().child(item.label))
                .children(item.checked.then(|| div().child("✓")))
                .on_mouse_move(cx.listener(move |editor, event: &MouseMoveEvent, _, cx| {
                    if let Some(m) = editor.table_menu.as_mut()
                        && m.selection == menu.selection
                        && event.position != m.pointer
                    {
                        m.pointer = event.position;
                        if m.active != Some(command) {
                            m.active = Some(command);
                            cx.notify();
                        }
                    }
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |editor, _: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        editor.apply_table_command(menu, command, window, cx);
                    }),
                )
        });
        let thumb = (height < rows_height).then(|| {
            let offset = (-self.table_menu_scroll.offset().y)
                .max(px(0.))
                .min(rows_height - height);
            let length = (height * (height / rows_height)).max(px(12.));
            div()
                .absolute()
                .right(px(1.))
                .top(px(29.) + (height - length) * (offset / (rows_height - height)))
                .w(px(3.))
                .h(length)
                .bg(st.marker)
        });
        gpui::deferred(
            gpui::anchored()
                .position(menu.anchor)
                .snap_to_window_with_margin(px(5.))
                .child(
                    div()
                        .relative()
                        .occlude()
                        .cursor(CursorStyle::Arrow)
                        .overflow_hidden()
                        .w(px(202.).min((viewport.width - px(12.)).max(px(40.))))
                        .border_1()
                        .border_color(st.popover_border)
                        .bg(st.popover_bg)
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(fg)
                        .on_mouse_down_out(cx.listener(|editor, _: &MouseDownEvent, _, cx| {
                            editor.table_menu = None;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .h(px(29.))
                                .px(px(11.))
                                .flex()
                                .items_center()
                                .font_weight(FontWeight::SEMIBOLD)
                                .border_b_1()
                                .border_color(divider)
                                .child(menu.title()),
                        )
                        .child(
                            div()
                                .id("table-menu")
                                .h(height)
                                .overflow_y_scroll()
                                .track_scroll(&self.table_menu_scroll)
                                .flex()
                                .flex_col()
                                .children(rows),
                        )
                        .children(thumb),
                ),
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        AppContext as _, KeyDownEvent, Keystroke, PlatformInput, TestAppContext, WindowHandle,
    };

    fn fixture(source: &str, width: f32, cx: &mut TestAppContext) -> WindowHandle<EditorState> {
        let v = cx.open_window(size(px(width), px(330.)), |w, cx| {
            let mut editor = EditorState::new(w, cx).with_text(source);
            editor.set_markdown_style(markdown_syntax::tests::test_style(), cx);
            editor.focus(w, cx);
            editor
        });
        draw(v, cx);
        v
    }

    fn draw(v: WindowHandle<EditorState>, cx: &mut TestAppContext) {
        cx.update_window(v.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
    }

    fn motion(v: WindowHandle<EditorState>, p: Point<Pixels>, cx: &mut TestAppContext) {
        cx.update_window(v.into(), |_, w, cx| {
            w.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position: p,
                    pressed_button: None,
                    modifiers: Default::default(),
                }),
                cx,
            );
        })
        .unwrap();
        draw(v, cx);
    }

    fn press(position: Point<Pixels>) -> MouseDownEvent {
        MouseDownEvent {
            button: MouseButton::Left,
            position,
            click_count: 1,
            first_mouse: false,
            modifiers: Default::default(),
        }
    }

    fn key(e: &mut EditorState, k: &'static str, w: &mut Window, cx: &mut Context<EditorState>) {
        let key = KeyDownEvent {
            keystroke: Keystroke::parse(k).unwrap(),
            is_held: false,
            prefer_character_input: false,
        };
        assert!(e.table_menu_key(&key, w, cx));
    }

    #[gpui::test]
    fn menu_targets_persisted_widths_escapes_spans_and_exact_undo(cx: &mut TestAppContext) {
        let source = "intro\n  <!-- table:striped cols=80,121.5,77 extra -->\r\n  | Side |  A\\|B| C |\n| :-- |---:|:---:|\r\n| 字 |e\u{301}|z\n| e | colspan |\r\nafter";
        let v = fixture(source, 470., cx);
        let (events, _sub) = crate::remediation_tests::count_durable_events(v, cx);
        let inserted = "intro\n  <!-- table:striped cols=80,121.5,96,77 extra -->\r\n  | Side |  A\\|B|  | C |\n| :-- |---:| --- |:---:|\r\n| 字 |e\u{301}|  |z\n| e | colspan |\r\nafter";
        v.update(cx, |e, w, cx| {
            e.set_cursor(source.find("e\u{301}").unwrap(), cx);
            assert!(e.open_table_menu_at_caret(w, cx));
            assert_eq!(e.table_menu.unwrap().title(), "Row 1   ·   Column 2");
            for _ in 0..5 { key(e, "down", w, cx); }
            key(e, "enter", w, cx);
            assert_eq!(e.text(), inserted);
            assert_eq!(e.caret_table_cell_pos(), Some((4, 2, 0)));
            assert_eq!(e.undo_stack.len(), 1);
            e.undo(&Undo, w, cx);
            assert_eq!(e.text(), source);
            e.redo(&Redo, w, cx);
            assert_eq!(e.text(), inserted);
            e.delete_table_column(cx);
            assert_eq!(e.text(), source);
            e.set_cursor(source.find("e\u{301}").unwrap(), cx);
            e.delete_table_column(cx);
            assert_eq!(e.text(), "intro\n  <!-- table:striped cols=80,77 extra -->\r\n  | Side | C |\n| :-- |:---:|\r\n| 字 |z\n| e | colspan |\r\nafter");
        }).unwrap();
        assert_eq!(events.get(), 5);
    }

    #[gpui::test]
    fn table_commands_menu_keyboard_cycle_scroll_cancel_and_withdraw(cx: &mut TestAppContext) {
        let source = "| Id | Value |\r\n| --- | --- |\r\n| A | 👩‍💻 |";
        let v = fixture(source, 235., cx);
        v.update(cx, |e, w, cx| {
            e.set_cursor(source.find("👩").unwrap(), cx);
            assert!(e.open_table_menu_at_caret(w, cx));
            key(e, "shift-tab", w, cx);
            assert!(
                e.table_menu.unwrap().active == Some(Command::Edit(TableMenuAction::DeleteTable))
            );
        })
        .unwrap();
        draw(v, cx);
        v.update(cx, |e, w, cx| {
            assert!(e.table_menu_scroll.offset().y < px(0.));
            key(e, "escape", w, cx);
            assert!(e.table_menu.is_none());
            assert!(e.undo_stack.is_empty());
            assert!(e.open_table_menu_at_caret(w, cx));
            key(e, "tab", w, cx);
            key(e, "space", w, cx);
            assert_eq!(e.text(), format!("{source}\r\n|  |  |"));
            assert_eq!(e.caret_table_cell_pos(), Some((3, 1, 0)));
            assert!(e.table_menu.is_none());
            e.undo(&Undo, w, cx);
            assert!(e.open_table_menu_at_caret(w, cx));
            let stale = e.table_menu.unwrap();
            e.set_cursor(2, cx);
            assert!(e.table_menu.is_none());
            e.apply_table_command(stale, Command::Edit(TableMenuAction::DeleteTable), w, cx);
            assert_eq!(e.text(), source);
            assert!(e.open_table_menu_at_caret(w, cx));
            let labels = e.table_menu.unwrap().items(e);
            assert!(
                !labels
                    .iter()
                    .any(|i| i.command == Command::Edit(TableMenuAction::DeleteRow))
            );
            e.replace_text_in_range(None, "変", w, cx);
            assert!(e.table_menu.is_none());
        })
        .unwrap();
    }

    #[gpui::test]
    fn table_pick_text_selection_keeps_clipboard_menu_and_ime(cx: &mut TestAppContext) {
        let source = "| A |\n| --- |\n| **é** 東京 |";
        let v = fixture(source, 430., cx);
        v.update(cx, |e, w, cx| {
            e.set_cursor(source.find("東京").unwrap(), cx);
            assert!(e.open_table_menu_at_caret(w, cx));
            let menu = e.table_menu.unwrap();
            assert!(
                !menu
                    .items(e)
                    .iter()
                    .any(|i| i.command == Command::Edit(TableMenuAction::DeleteColumn))
            );
            e.apply_table_command(menu, Command::Select, w, cx);
            assert_eq!(&e.text()[e.selected_range.clone()], "**é** 東京");
            assert!(!e.open_table_menu_at_caret(w, cx));
        })
        .unwrap();
        draw(v, cx);
        v.update(cx, |e, w, cx| {
            let b = e.layout.last_bounds.unwrap();
            let p = point(
                b.left() + px(TABLE_GUTTER + 20.),
                b.top() + e.layout.line_tops[2] + px(10.),
            );
            e.on_right_mouse_down(
                &MouseDownEvent {
                    button: MouseButton::Right,
                    ..press(p)
                },
                w,
                cx,
            );
            assert!(e.menu.is_some() && e.table_menu.is_none());
            assert_eq!(&e.text()[e.selected_range.clone()], "**é** 東京");
            e.dismiss(&Dismiss, w, cx);
            e.set_cursor(source.find("東京").unwrap(), cx);
            e.replace_and_mark_text_in_range(None, "中", Some(1..1), w, cx);
            assert!(!e.open_table_menu_at_caret(w, cx));
            assert!(e.composition.is_some());
            assert!(e.cancel_composition());
            assert_eq!(e.text(), source);
            assert!(e.undo_stack.is_empty());
        })
        .unwrap();
    }

    #[gpui::test]
    fn gutter_menu_hits_after_rtl_horizontal_scroll_and_typography(cx: &mut TestAppContext) {
        let source = "<!-- table:grid cols=110,130,140 -->\r\n| שם | פריט | ערך |\n| --- | --- | --- |\n| A | B | Wrap inside a very long cell |";
        let v = fixture(source, 280., cx);
        for size in [14., 24.] {
            v.update(cx, |e, _, cx| {
                e.set_text(source, cx);
                e.set_appearance(
                    EditorAppearance {
                        font_size: Some(size),
                        ..Default::default()
                    },
                    cx,
                );
                e.table_scroll_x.insert(1, 150.);
            })
            .unwrap();
            draw(v, cx);
            let p = v
                .update(cx, |e, _, _| {
                    let b = e.layout.last_bounds.unwrap();
                    let t = e.layout.table_rows[3].as_ref().unwrap();
                    assert!(t.rtl);
                    let x = e.table_left(t, 3, &b) + t.col_widths[2] / 2.;
                    point(x, b.top() + e.layout.line_tops[3] + px(12.))
                })
                .unwrap();
            motion(v, p, cx);
            let (row, col) = v
                .update(cx, |e, _, _| {
                    let b = e.layout.last_bounds.unwrap();
                    let row = e
                        .layout
                        .table_handles
                        .iter()
                        .find(|t| t.scope == Scope::Row)
                        .unwrap();
                    let col = e
                        .layout
                        .table_handles
                        .iter()
                        .find(|t| t.scope == Scope::Column)
                        .unwrap();
                    assert_eq!(row.row, 3);
                    assert_eq!(row.bounds.right(), b.right());
                    assert_eq!(col.col, 2);
                    assert_eq!(col.bounds.bottom(), b.top() + e.layout.line_tops[1]);
                    (row.bounds.center(), col.bounds.center())
                })
                .unwrap();
            motion(v, row, cx);
            v.update(cx, |e, w, cx| {
                e.on_mouse_down(&press(row), w, cx);
                assert_eq!(e.table_menu.unwrap().title(), "Row 1");
                assert_eq!(e.text(), source);
                key(e, "escape", w, cx);
            })
            .unwrap();
            draw(v, cx);
            motion(v, col, cx);
            v.update(cx, |e, w, cx| {
                e.on_mouse_down(&press(col), w, cx);
                assert_eq!(e.table_menu.unwrap().title(), "Column 3");
                key(e, "home", w, cx);
                key(e, "enter", w, cx);
                assert!(e.text().contains("cols=110,130,96,140"));
                assert!(e.text().contains("| שם | פריט |  | ערך |"));
                e.undo(&Undo, w, cx);
                assert_eq!(e.text(), source);
            })
            .unwrap();
        }
    }

    #[gpui::test]
    fn rapid_divider_double_click_without_intermediate_frame_fits_once(cx: &mut TestAppContext) {
        let source = "<!-- table:grid cols=220,110 -->\n| A | B |\n| --- | --- |\n| c | d |";
        let v = fixture(source, 410., cx);
        let p = v
            .update(cx, |e, _, _| {
                let b = e.layout.last_bounds.unwrap();
                point(
                    b.left() + px(TABLE_GUTTER + 220.),
                    b.top() + e.layout.line_tops[3] + px(10.),
                )
            })
            .unwrap();
        motion(v, p, cx);
        v.update(cx, |e, w, cx| {
            e.on_mouse_down(&press(p), w, cx);
            assert!(e.horizontal_drag.is_some());
            e.on_mouse_up(
                &MouseUpEvent {
                    position: p,
                    button: MouseButton::Left,
                    click_count: 1,
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
            e.on_mouse_down(
                &MouseDownEvent {
                    click_count: 2,
                    ..press(p)
                },
                w,
                cx,
            );
            assert_eq!(e.undo_stack.len(), 1);
            assert!(e.caret_table_region().unwrap().col_widths_attr.unwrap()[0] < 220.);
            e.undo(&Undo, w, cx);
            assert_eq!(e.text(), source);
        })
        .unwrap();
    }
    fn click(v: WindowHandle<EditorState>, position: Point<Pixels>, cx: &mut TestAppContext) {
        motion(v, position, cx);
        cx.update_window(v.into(), |_, w, cx| {
            w.dispatch_event(PlatformInput::MouseDown(press(position)), cx);
            w.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    position,
                    button: MouseButton::Left,
                    click_count: 1,
                    modifiers: Default::default(),
                }),
                cx,
            );
        })
        .unwrap();
        draw(v, cx);
    }

    #[gpui::test]
    fn actual_row_button_and_menu_click_use_one_visible_target(cx: &mut TestAppContext) {
        let source = "<!-- table:grid cols=160,156,138 -->\r\n| Station | Elevation | Route |\r\n| :-- | --: | :-- |\r\n| Pine saddle | 1,840 m | North path |\r\n| East pass | 2,165 m | Upper trail |\r\n| Summit | 3,002 m | Main route |";
        let v = fixture(source, 670., cx);
        let y = v
            .update(cx, |e, _, _| {
                let b = e.layout.last_bounds.unwrap();
                b.top() + e.layout.line_tops[4] + e.line_h(4) / 2.
            })
            .unwrap();
        motion(v, point(px(260.), y), cx);
        let row = point(px(11.), y);
        click(v, row, cx);
        let item = row + point(px(80.), px(11. + 30. + 25. + 12.));
        motion(v, item, cx);
        v.update(cx, |e, _, _| {
            assert_eq!(e.text(), source);
            let menu = e.table_menu.unwrap();
            assert_eq!(menu.title(), "Row 2");
            assert!(
                menu.active == Some(Command::Edit(TableMenuAction::InsertRowBelow)),
                "wrong item at {item:?}, scroll area {:?}",
                e.table_menu_scroll.bounds()
            );
            assert!(e.layout.table_handles.is_empty());
            assert!(e.layout.table_col_resize_rects.is_empty());
        })
        .unwrap();
        click(v, item, cx);
        v.update(cx, |e, w, cx| {
            assert_eq!(
                e.text(),
                source.replace("| Summit |", "|  |  |  |\r\n| Summit |")
            );
            assert!(e.table_menu.is_none());
            assert_eq!(e.undo_stack.len(), 1);
            e.undo(&Undo, w, cx);
            assert_eq!(e.text(), source);
        })
        .unwrap();
    }

    #[gpui::test]
    fn vertical_table_keys_preserve_byte_column_at_grapheme_boundaries(cx: &mut TestAppContext) {
        // Replay the Windows editor smoke gesture with the same Markdown.
        let source = r"| Name | Details | Right |
| :--- | :---: | ---: |
| **Bold** | A longer sentence with ordinary words that should wrap naturally when the window is narrow. | Café |
| *Italic* | [Link](https://example.com) and `code` | 日本語 🙂 |
| Escaped \| pipe | Привет | Last |

End.";
        cx.update(bind_keys);
        let v = fixture(source, 950., cx);
        cx.simulate_keystrokes(v.into(), "ctrl-home down tab tab right right down shift-q");
        v.update(cx, |e, _, _| {
            assert_eq!(e.text(), source.replace("日本語 🙂", "Q日本語 🙂"));
        })
        .unwrap();
        cx.simulate_keystrokes(v.into(), "ctrl-z");
        v.update(cx, |e, _, _| assert_eq!(e.text(), source)).unwrap();
    }

    #[gpui::test]
    fn blank_cells_and_unicode_use_the_same_anchor_from_all_entry_paths(cx: &mut TestAppContext) {
        let source = "<!-- table:grid cols=110,95,85 -->\r\n| Id | Key | End |\n| --- | --- | --- |\n| 字e\u{301} |  | yes |\n| alpha | q | other |";
        let v = fixture(source, 440., cx);
        v.update(cx, |e, w, cx| {
            let b = e.layout.last_bounds.unwrap();
            let start = source.find("字").unwrap() + "字".len();
            let blank = source.find("|  |").unwrap() + 2;
            let p = point(
                b.left() + px(TABLE_GUTTER + 140.),
                b.top() + e.layout.line_tops[3] + px(12.),
            );
            assert_eq!(e.table_offset_at(p, w), Some(blank));
            e.set_cursor(source.find("Key").unwrap() + 1, cx);
            assert_eq!(e.table_move_vertical(1), Some(blank));
            e.set_cursor(start, cx);
            assert_eq!(
                e.table_move_vertical(1),
                Some(source.find("alpha").unwrap() + "字".len())
            );
            e.indent(&Indent, w, cx);
            assert_eq!(e.cursor_offset(), blank);
            e.right(&Right, w, cx);
            assert_eq!(e.cursor_offset(), source.find("yes").unwrap());
            e.left(&Left, w, cx);
            assert_eq!(e.cursor_offset(), blank);
            e.replace_text_in_range(None, "value", w, cx);
            assert_eq!(e.text(), source.replace("|  |", "| value |"));
            e.undo(&Undo, w, cx);
            assert_eq!(e.text(), source);
        })
        .unwrap();
    }

    #[gpui::test]
    fn hidden_divider_over_short_row_remains_selectable_text(cx: &mut TestAppContext) {
        let source = "<!-- table:grid cols=110,95,85 -->\n| A | B | C |\n| --- | --- | --- |\n| A | a spanning cell |";
        let v = fixture(source, 400., cx);
        let point = v
            .update(cx, |e, _, _| {
                let b = e.layout.last_bounds.unwrap();
                point(
                    b.left() + px(TABLE_GUTTER + 205.),
                    b.top() + e.layout.line_tops[3] + px(10.),
                )
            })
            .unwrap();
        motion(v, point, cx);
        v.update(cx, |e, w, cx| {
            let offset = e.table_offset_at(point, w).unwrap();
            e.on_mouse_down(&press(point), w, cx);
            assert!(e.horizontal_drag.is_none());
            assert_eq!(e.cursor_offset(), offset);
            assert_eq!(e.caret_table_cell_pos().unwrap().1, 1);
        })
        .unwrap();
    }

    #[gpui::test]
    fn rtl_defaults_can_be_overridden_without_mirroring_the_authored_column(
        cx: &mut TestAppContext,
    ) {
        let source = "| שם | פריט |
| --- | --- |
| שלום | A |";
        let v = fixture(source, 440., cx);
        v.update(cx, |e, w, cx| {
            let header = e.layout.table_rows[0].as_ref().unwrap();
            assert!(header.rtl);
            assert!(cell_alignment(header, 0) == gpui::TextAlign::Right);
            assert!(e.open_table_menu_at_caret(w, cx));
            key(e, "ctrl-enter", w, cx);
            assert!(e.table_menu.is_none());
            assert_eq!(e.text(), source);
            assert!(e.open_table_menu_at_caret(w, cx));
            e.apply_table_command(
                e.table_menu.unwrap(),
                Command::Edit(TableMenuAction::AlignLeft),
                w,
                cx,
            );
            assert_eq!(e.text(), source.replace("| --- | --- |", "| :-- | --: |"));
        })
        .unwrap();
        draw(v, cx);
        v.update(cx, |e, w, cx| {
            let body = e.layout.table_rows[2].as_ref().unwrap();
            assert!(cell_alignment(body, 0) == gpui::TextAlign::Left);
            assert!(cell_alignment(body, 1) == gpui::TextAlign::Right);
            e.undo(&Undo, w, cx);
            assert_eq!(e.text(), source);
        })
        .unwrap();
    }
}
