//! Shared keyboard and pointer commands. Submenus reuse the anchored surface
//! so they remain reachable against the right and bottom window edges.
use super::*;

const HEIGHT: f32 = 25.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Text,
    Format,
    Colors(ColorKind),
    Turn,
    Languages(usize),
    Image(usize),
    Property(usize),
}

#[derive(Clone)]
enum Command {
    Page(Page),
    Cut,
    Copy,
    Source,
    Paste,
    Address,
    Table,
    Up,
    Down,
    Bold,
    Italic,
    Underline,
    Strike,
    Inline,
    Highlight,
    Color(ColorKind, Option<u32>),
    Custom(ColorKind),
    Turn(TurnKind),
    Language(usize, SharedString),
    Image(usize),
    Property(usize, bool),
    Replace(Range<usize>, SharedString),
}

struct Item {
    label: SharedString,
    command: Command,
    hint: &'static str,
}

pub(super) struct Menu {
    anchor: Point<Pixels>,
    offset: usize,
    page: Page,
    scroll: ScrollHandle,
    items: Vec<Item>,
    active: Option<usize>,
    selection: u64,
}

fn height(count: usize, w: &Window) -> Pixels {
    px(HEIGHT * count as f32)
        .min(px(335.))
        .min((w.viewport_size().height - px(24.)).max(px(HEIGHT)))
}

impl EditorState {
    pub(super) fn show_menu(
        &mut self,
        page: Page,
        offset: usize,
        anchor: Point<Pixels>,
        keyboard: bool,
        cx: &mut Context<Self>,
    ) {
        if self.composition.is_some() {
            return;
        }
        let mut items = Vec::new();
        let mut item = |label: SharedString, command, hint: &'static str| {
            items.push(Item {
                label,
                command,
                hint,
            })
        };
        let l = &self.labels;
        let mut active = 0;
        match page {
            Page::Text => {
                if let Some(d) = self.diagnostic_at(offset)
                    && let Some(suggest) = &self.suggest
                {
                    for value in suggest(&self.content[d.range.clone()]) {
                        let value = SharedString::from(value);
                        item(value.clone(), Command::Replace(d.range.clone(), value), "");
                    }
                }
                let selected = !self.selected_range.is_empty();
                if selected {
                    item(l.cut.clone(), Command::Cut, "Ctrl+X");
                    item(l.copy.clone(), Command::Copy, "Ctrl+C");
                    if !self.single_line {
                        item(l.copy_as_markdown.clone(), Command::Source, "");
                    }
                }
                item(l.paste.clone(), Command::Paste, "Ctrl+V");
                if self.link_target(offset).is_some() {
                    item("Copy link address".into(), Command::Address, "Ctrl+Shift+C");
                }
                if !self.single_line && self.markdown_style.is_some() {
                    if selected {
                        item("Format selection".into(), Command::Page(Page::Format), "›");
                        item(
                            "Text color".into(),
                            Command::Page(Page::Colors(ColorKind::Text)),
                            "›",
                        );
                        item(
                            "Highlight".into(),
                            Command::Page(Page::Colors(ColorKind::Highlight)),
                            "›",
                        );
                    }
                    if !self.caret_in_table() {
                        let row = self.row_col(self.selected_range.start).0;
                        if let Some(fence) = self.language_fence() {
                            item(
                                "Code language".into(),
                                Command::Page(Page::Languages(fence)),
                                "›",
                            );
                        }
                        if !selected && self.image_row_range(row).is_some() {
                            item(l.delete_image.clone(), Command::Image(row), "");
                        }
                        item("Insert table".into(), Command::Table, "");
                        item(l.turn_into.clone(), Command::Page(Page::Turn), "›");
                    }
                    let row = self.row_col(self.selected_range.start).0;
                    if row > 0 {
                        item("Move block up".into(), Command::Up, "Alt+↑");
                    }
                    if row + 1 < self.line_starts().len() {
                        item("Move block down".into(), Command::Down, "Alt+↓");
                    }
                }
            }
            Page::Format => {
                item("‹  Back".into(), Command::Page(Page::Text), "←");
                for (title, action) in [
                    ("Bold", Command::Bold),
                    ("Italic", Command::Italic),
                    ("Underline", Command::Underline),
                    ("Strikethrough", Command::Strike),
                    ("Inline code", Command::Inline),
                ] {
                    item(title.into(), action, "");
                }
            }
            Page::Colors(k) => {
                item("‹  Back".into(), Command::Page(Page::Text), "←");
                if k == ColorKind::Highlight {
                    item("Theme highlight".into(), Command::Highlight, "");
                }
                let colors = if k == ColorKind::Highlight {
                    &HIGHLIGHT_COLORS
                } else {
                    &TEXT_COLORS
                };
                for &color in colors {
                    item(
                        format!("#{:06X}", color >> 8).into(),
                        Command::Color(k, Some(color)),
                        "",
                    );
                }
                item("Clear color".into(), Command::Color(k, None), "");
                // Only expose a host color dialog in hosts which handle it.
                if self.structural_editors {
                    item("Custom…".into(), Command::Custom(k), "");
                }
            }
            Page::Turn => {
                item("‹  Back".into(), Command::Page(Page::Text), "←");
                let current = self.block_kind_at(self.row_col(self.selected_range.start).0);
                for k in TurnKind::ALL {
                    item(
                        k.label(l),
                        Command::Turn(k),
                        if current == k { "✓" } else { "" },
                    );
                }
            }
            Page::Languages(row) => {
                let Some((current, _)) = self.code_block_at(row) else {
                    return;
                };
                for (i, lang) in self.code_langs.iter().enumerate() {
                    let selected = *lang == current || current.is_empty() && *lang == "text";
                    if selected {
                        active = i;
                    }
                    item(
                        lang.clone(),
                        Command::Language(row, lang.clone()),
                        if selected { "✓" } else { "" },
                    );
                }
            }
            Page::Image(row) => item(l.delete_image.clone(), Command::Image(row), ""),
            Page::Property(row) => {
                item(l.edit_properties.clone(), Command::Property(row, false), "");
                item(l.delete_property.clone(), Command::Property(row, true), "");
            }
        }
        if items.is_empty() {
            return;
        }
        self.table_menu = None;
        self.menu = Some(Menu {
            anchor,
            offset,
            page,
            scroll: ScrollHandle::new(),
            items,
            active: keyboard.then_some(active),
            selection: self.selection_generation,
        });
        cx.notify();
    }

    fn language_fence(&self) -> Option<usize> {
        if self.code_langs.is_empty() {
            return None;
        }
        let row = self.row_col(self.cursor_offset()).0;
        if self.block_kind_at(row) != TurnKind::Code {
            return None;
        }
        let first = self.fence_block_rows(row).0;
        self.code_block_at(first).map(|_| first)
    }

    pub(super) fn menu_keyboard_open(
        &mut self,
        lang: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.composition.is_some()
            || self.editing_block.is_some()
            || self.editing_inline.is_some()
        {
            return;
        }
        if !lang && !self.single_line && self.open_table_menu_at_caret(w, cx) {
            return;
        }
        let page = if lang {
            let Some(row) = self.language_fence() else {
                return;
            };
            Page::Languages(row)
        } else {
            Page::Text
        };
        let off = self.cursor_offset();
        let pos = self
            .bounds_for_offset(off)
            .map(|r| r.bottom_left())
            .unwrap_or_else(|| point(px(10.), px(10.)));
        self.show_menu(page, off, pos, true, cx);
        self.reveal_action(w);
    }

    fn reveal_action(&self, w: &Window) {
        if let Some(m) = &self.menu
            && let Some(i) = m.active
        {
            let y = px(HEIGHT * i as f32);
            let top = (-m.scroll.offset().y)
                .min(y)
                .max(y + px(HEIGHT) - height(m.items.len(), w));
            m.scroll.set_offset(point(px(0.), -top));
        }
    }

    fn apply_menu(&mut self, i: usize, keyboard: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = self.menu.take() else { return };
        cx.notify();
        if self.composition.is_some() || m.selection != self.selection_generation {
            return;
        }
        let Some(item) = m.items.get(i) else { return };
        match item.command.clone() {
            Command::Page(page) => {
                self.show_menu(page, m.offset, m.anchor, keyboard, cx);
                self.reveal_action(w);
            }
            Command::Replace(range, value) => self.apply_suggestion(range, &value, w, cx),
            Command::Cut => self.cut(&Cut, w, cx),
            Command::Copy => self.copy(&Copy, w, cx),
            Command::Source => self.copy_plain(w, cx),
            Command::Paste => self.paste(&Paste, w, cx),
            Command::Address => self.copy_address(m.offset, cx),
            Command::Table => self.insert_table(cx),
            Command::Up | Command::Down => {
                self.move_block(matches!(item.command, Command::Down), cx)
            }
            Command::Bold => self.bold(&Bold, w, cx),
            Command::Italic => self.italic(&Italic, w, cx),
            Command::Underline => self.underline(&Underline, w, cx),
            Command::Strike => self.strike(&Strike, w, cx),
            Command::Inline => self.code(&Code, w, cx),
            Command::Highlight => self.highlight(&Highlight, w, cx),
            Command::Color(k, c) => self.color_selection(k, c, cx),
            Command::Custom(k) => cx.emit(EditorEvent::PickColor {
                highlight: k == ColorKind::Highlight,
                position: m.anchor,
            }),
            Command::Turn(k) => self.turn_into(k, w, cx),
            Command::Language(row, lang) => self.set_code_lang(row, &lang, cx),
            Command::Image(row) => self.delete_image_row(row, cx),
            Command::Property(row, true) => self.delete_property_row(row, cx),
            Command::Property(row, false) => {
                if let Some((range, source)) = self.property_block_at(row) {
                    let block_row = row - self.row_col(range.start).0;
                    cx.emit(EditorEvent::EditProperties {
                        range,
                        source,
                        at_end: false,
                        row: Some(block_row),
                    });
                }
            }
        }
    }

    pub(super) fn menu_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu.is_none() && self.table_menu.is_none() {
            return;
        }
        let mods = &event.keystroke.modifiers;
        let commit = matches!(event.keystroke.key.as_str(), "enter" | "space");
        if mods.control || mods.alt || mods.platform || (commit && (mods.shift || event.is_held)) {
            w.prevent_default();
            cx.stop_propagation();
            return;
        }
        if self.table_menu.is_some() {
            if self.table_menu_key(event, w, cx) {
                cx.stop_propagation();
                w.prevent_default();
            }
            return;
        }
        let m = self.menu.as_mut().unwrap();
        let key = &event.keystroke;
        let last = m.items.len() - 1;
        cx.stop_propagation();
        w.prevent_default();
        cx.notify();
        match key.key.as_str() {
            "up" | "tab" if key.modifiers.shift || key.key == "up" => {
                m.active = Some(m.active.and_then(|i| i.checked_sub(1)).unwrap_or(last))
            }
            "down" | "tab" => {
                m.active = Some(m.active.map_or(0, |i| if i == last { 0 } else { i + 1 }))
            }
            "home" => m.active = Some(0),
            "end" => m.active = Some(last),
            "enter" | "space" | "right" => {
                if let Some(i) = m.active
                    && (key.key != "right" || matches!(m.items[i].command, Command::Page(_)))
                {
                    self.apply_menu(i, true, w, cx);
                }
                return;
            }
            "left" if m.page != Page::Text => {
                let (off, pos) = (m.offset, m.anchor);
                self.show_menu(Page::Text, off, pos, true, cx);
            }
            _ => {
                self.menu = None;
                return;
            }
        }
        self.reveal_action(w);
    }

    pub(super) fn editor_popup(
        &self,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let m = self.menu.as_ref()?;
        let st = self
            .markdown_style
            .as_ref()
            .or_else(|| cx.try_global::<PlainMenu>().map(|m| &m.0));
        let bg = st.map_or(rgb(0x26262b).into(), |s| s.popover_bg);
        let edge = st.map_or(rgb(0x45454c).into(), |s| s.popover_border);
        let ink = st.map_or(rgb(0xe6e6e6).into(), |s| s.popover_fg);
        let hover = st.map_or(rgba(0x2f6fd628).into(), |s| s.popover_hover);
        let rows = m
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                div()
                    .id(("editor-action", i))
                    .role(gpui::Role::MenuItem)
                    .aria_label(item.label.clone())
                    .when(m.active == Some(i), |s| s.aria_active_descendant())
                    .h(px(HEIGHT))
                    .flex_shrink_0()
                    .flex()
                    .gap(px(7.))
                    .items_center()
                    .px(px(9.))
                    .cursor_pointer()
                    .when(m.active == Some(i), |s| s.bg(hover))
                    .hover(move |s| s.bg(hover))
                    .when_some(
                        if let Command::Color(_, Some(c)) = item.command {
                            Some(c)
                        } else {
                            None
                        },
                        |s, c| {
                            s.child(
                                div()
                                    .size(px(13.))
                                    .border_1()
                                    .border_color(edge)
                                    .bg(rgba(c)),
                            )
                        },
                    )
                    .child(div().truncate().flex_1().child(item.label.clone()))
                    .child(div().text_size(px(11.)).child(item.hint))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |ed, _: &MouseDownEvent, w, cx| {
                            cx.stop_propagation();
                            ed.apply_menu(i, false, w, cx);
                        }),
                    )
            })
            .collect::<Vec<_>>();
        let view = height(rows.len(), w);
        let total = px(rows.len() as f32 * HEIGHT);
        let thumb = (view < total).then(|| {
            let size = (view * (view / total)).max(px(15.));
            div()
                .absolute()
                .right(px(1.))
                .top((view - size) * (-m.scroll.offset().y / (total - view)).clamp(0., 1.))
                .w(px(3.))
                .h(size)
                .bg(edge)
        });
        Some(
            gpui::deferred(
                gpui::anchored().position(m.anchor).snap_to_window().child(
                    div()
                        .relative()
                        .occlude()
                        .bg(bg)
                        .border_1()
                        .border_color(edge)
                        .text_color(ink)
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .cursor(CursorStyle::Arrow)
                        .w(px(236.).min(w.viewport_size().width - px(8.)))
                        .py(px(4.))
                        .on_mouse_down_out(cx.listener(|ed, _: &MouseDownEvent, _, cx| {
                            ed.menu = None;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .id("editor-menu")
                                .role(gpui::Role::Menu)
                                .aria_label("Editor actions")
                                .h(view)
                                .flex()
                                .flex_col()
                                .overflow_y_scroll()
                                .track_scroll(&m.scroll)
                                .children(rows),
                        )
                        .children(thumb),
                ),
            )
            .into_any_element(),
        )
    }
}
