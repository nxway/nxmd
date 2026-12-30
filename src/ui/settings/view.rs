use super::*;
use crate::design::{button, logo};

const SECTIONS: [(Section, &str, &str); 5] = [
    (Section::Appearance, "Appearance", "Theme"),
    (Section::Editor, "Editor", "Editor"),
    (Section::Attachments, "Files & attachments", "Files"),
    (Section::Shortcuts, "Shortcuts", "Keys"),
    (Section::About, "About", "About"),
];

const CHOICES: [(Choice, &str); 4] = [
    (Choice::Graphite, "Graphite"),
    (Choice::Dark, "Dark"),
    (Choice::Bright, "Bright"),
    (Choice::Custom, "Custom"),
];

// Keep focus attached to the same named control across palette changes,
// wrapped rows and a trip into the picker. The list and picker own separate
// viewports. Reveal the measured target on Tab without moving a pointer scroll.
#[derive(Default)]
pub(super) struct ColorControls {
    items: RefCell<std::collections::HashMap<ElementId, (FocusHandle, ScrollHandle)>>,
}

impl ColorControls {
    pub(super) fn track(
        &self,
        d: Stateful<Div>,
        field: Option<FocusHandle>,
        cx: &App,
    ) -> Stateful<Div> {
        let id = Element::id(&d).expect("color control ID");
        let mut items = self.items.borrow_mut();
        let (focus, bounds) = items.entry(id).or_insert_with(|| {
            let focus = field
                .clone()
                .unwrap_or_else(|| cx.focus_handle().tab_stop(true));
            (focus, ScrollHandle::new())
        });
        let d = d.track_scroll(bounds);
        match field {
            Some(handle) => field_frame(d, handle),
            None => d.track_focus(focus),
        }
    }

    pub(super) fn button(
        &self,
        d: Stateful<Div>,
        label: impl Into<SharedString>,
        c: Palette,
        cx: &App,
    ) -> Stateful<Div> {
        self.track(d, None, cx)
            .role(Role::Button)
            .aria_label(label)
            .focus_visible(move |d| {
                d.underline()
                    .bg(rgb(c.hover))
                    .text_color(rgb(c.text))
                    .border_color(rgb(c.focus))
            })
    }

    fn reveal(&self, scroll: &ScrollHandle, w: &Window) {
        let items = self.items.borrow();
        let Some((_, target)) = items.values().find(|(f, _)| f.is_focused(w)) else {
            return;
        };
        let row = target.bounds();
        let view = scroll.bounds();
        let dy = (view.top() - row.top()).max(px(0.)) + (view.bottom() - row.bottom()).min(px(0.));
        scroll.set_offset(scroll.offset() + point(px(0.), dy));
    }
}

impl Panel {
    pub(super) fn restore_color(&self, id: impl Into<ElementId>, w: &mut Window, cx: &mut App) {
        let items = self.colors.items.borrow();
        w.focus(items.get(&id.into()).map_or(&self.focus, |(f, _)| f), cx);
        if w.last_input_was_keyboard() {
            self.colors.reveal(&self.scroll, w);
        }
    }
}

// The labeled frame and the nested Zorite view share one focus ID. GPUI
// snapshots the tab-stop flag when each element tracks it. Only the inner
// editor belongs in the order, otherwise Shift+Tab returns to the same field.
pub(super) fn field_frame(d: Stateful<Div>, handle: FocusHandle) -> Stateful<Div> {
    let handle = handle.tab_stop(false);
    let frame = d.track_focus(&handle);
    handle.tab_stop(true);
    frame
}

pub(super) fn action(
    c: Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .px_2()
        .h(px(28.))
        .flex_shrink_0()
        .text_size(px(12.))
        .bg(rgb(c.surface))
        .border_1()
        .border_color(rgb(c.popup_border))
        .cursor_pointer()
        .hover(move |e| e.bg(rgb(c.hover)))
        .active(move |e| e.bg(rgb(c.pressed)))
        .child(label.into())
}

pub(super) fn row() -> Div {
    div().flex().items_center().gap_2().flex_shrink_0()
}
pub(super) fn small(c: Palette, text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .text_color(rgb(c.muted))
        .child(text.into())
}
pub(super) fn title(label: &'static str) -> Div {
    div()
        .text_size(px(18.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
}
fn warning(p: Palette) -> Option<&'static str> {
    [
        (p.editor_text, p.canvas, "document"),
        (p.text, p.canvas, "interface"),
        (p.text, p.surface, "surface"),
        (p.text, p.explorer, "Explorer"),
        (p.popup_text, p.popup, "menu"),
        (p.on_accent, p.accent_fill, "button"),
        (p.status, p.status_bar, "status"),
        (p.link, p.canvas, "link"),
        (p.heading, p.canvas, "heading"),
        (p.muted, p.canvas, "secondary text"),
    ]
    .into_iter()
    .find_map(|(fg, bg, label)| (theme::contrast(fg, bg) < 4.5).then_some(label))
}

// Keep the settings controls usable even for an all-black imported palette.
// This fallback never changes a preview value or the user's saved colors.
fn controls(p: Palette) -> Palette {
    if [
        (p.text, p.canvas),
        (p.text, p.explorer),
        (p.text, p.surface),
        (p.on_accent, p.accent_fill),
        (p.muted, p.canvas),
        (p.text, p.hover),
        (p.text, p.tree_selected),
        (p.icon, p.canvas),
    ]
    .iter()
    .any(|&(a, b)| theme::contrast(a, b) < 3.)
    {
        theme::GRAPHITE
    } else {
        p
    }
}

fn card(p: Palette) -> Div {
    let line = move |w, color| div().h(px(3.)).w(relative(w)).bg(rgb(color));
    div()
        .h(px(47.))
        .flex()
        .w_full()
        .bg(rgb(p.canvas))
        .child(
            div()
                .w(relative(0.23))
                .h_full()
                .bg(rgb(p.explorer))
                .border_r_1()
                .border_color(rgb(p.border))
                .child(
                    div()
                        .mt_2()
                        .h(px(7.))
                        .bg(rgb(p.tree_selected))
                        .border_l_2()
                        .border_color(rgb(p.tab_indicator)),
                ),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .justify_center()
                .gap_1()
                .px_2()
                .child(line(0.62, p.heading))
                .child(line(0.93, p.editor_text))
                .child(line(0.77, p.muted))
                .child(line(0.4, p.link)),
        )
}

fn sample(p: Palette) -> Div {
    div()
        .p_3()
        .bg(rgb(p.canvas))
        .border_1()
        .border_color(rgb(p.border))
        .flex()
        .flex_col()
        .gap_1()
        .flex_shrink_0()
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(p.heading))
                .child("Field notes"),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .text_color(rgb(p.editor_text))
                .child("Review the")
                .child(div().text_color(rgb(p.link)).child("project plan"))
                .child("and update the")
                .child(div().bg(rgba(p.selection_rgba)).child("checklist"))
                .child(div().w(px(1.)).h(px(17.)).bg(rgb(p.caret))),
        )
}

fn appearance(p: &Panel, c: Palette, compact: bool, cx: &mut Context<Workspace>) -> Div {
    if let Some(transfer) = &p.transfer {
        return transfer.render(c, cx);
    }
    if let Some(pick) = &p.picker {
        return pick.render(c, &p.draft, cx);
    }
    let mut body = div()
        .flex()
        .flex_col()
        .gap_3()
        .child(title("Appearance"))
        .child(small(
            c,
            "Preview a theme across NXMD. Save to use it on your next launch.",
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .flex_shrink_0()
                .children(CHOICES.map(|(choice, label)| {
                    let selected = p.draft.theme == choice;
                    let colors = p.draft.colors(choice);
                    div()
                        .id(("theme", choice as usize))
                        .map(|d| p.colors.button(d, label, c, cx))
                        .aria_toggled(selected.into())
                        .flex_1()
                        .min_w(px(71.))
                        .h(px(80.))
                        .flex()
                        .flex_col()
                        .border_1()
                        .border_color(rgb(if selected { c.focus } else { c.border }))
                        .bg(rgb(c.surface))
                        .cursor_pointer()
                        .hover(move |e| e.bg(rgb(c.hover)))
                        .child(card(colors))
                        .child(
                            row()
                                .flex_1()
                                .justify_center()
                                .text_size(px(12.))
                                .child(label),
                        )
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if let Some(p) = &mut s.settings {
                                p.choose(choice);
                                s.preview(cx);
                            }
                        }))
                })),
        );
    if let Some(base) = p.draft.theme.preset() {
        let label = format!("Start Custom from {base:?}");
        return body.child(sample(p.draft.colors(p.draft.theme))).child(
            row()
                .flex_wrap()
                .child(
                    action(c, "seed-custom", label.clone())
                        .map(|d| p.colors.button(d, label, c, cx))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            if let Some(p) = &mut s.settings {
                                p.seed(base);
                                p.restore_color(("theme", Choice::Custom as usize), w, cx);
                                s.preview(cx);
                            }
                        })),
                )
                .child(small(c, "Replaces the Custom preview until you save.")),
        );
    }

    let launch = |id: &'static str, label: &'static str, kind| {
        p.colors
            .button(action(c, id, label), label, c, cx)
            .on_click(cx.listener(move |s, _, w, cx| s.open_transfer(kind, w, cx)))
    };
    body = body.child(
        row()
            .flex_wrap()
            .child(small(c, format!("Based on {:?}", p.draft.base)))
            .child(div().flex_1())
            .child(launch("theme-import", "Import JSON", TransferKind::Import))
            .child(launch("theme-export", "Export JSON", TransferKind::Export))
            .child(
                action(c, "reset-all", "Reset all")
                    .map(|d| p.colors.button(d, "Reset all colors", c, cx))
                    .on_click(cx.listener(|s, _, _, cx| {
                        if let Some(p) = &mut s.settings {
                            p.draft.reset(|_| true);
                            s.preview(cx);
                        }
                    })),
            ),
    );
    for (index, tokens) in TOKENS.chunk_by(|a, b| a.group == b.group).enumerate() {
        let group = tokens[0].group;
        body = body.child(
            row()
                .border_t_1()
                .border_color(rgb(c.border))
                .pt_2()
                .child(
                    div()
                        .flex_1()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(group),
                )
                .child(
                    action(c, ("reset-group", index), "Reset group")
                        .map(|d| p.colors.button(d, format!("Reset {group} colors"), c, cx))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if let Some(p) = &mut s.settings {
                                p.draft.reset(|t| t.group == group);
                                s.preview(cx);
                            }
                        })),
                ),
        );
        let mut list = div().flex().flex_col().gap_1().flex_shrink_0();
        for pair in tokens.chunks(if compact { 1 } else { 2 }) {
            let mut line = row().gap_3();
            for &t in pair {
                let value = p.draft.custom.get(t);
                let swatch = if t.alpha() { rgba(value) } else { rgb(value) };
                let control = div()
                    .id(t.name)
                    .map(|d| {
                        p.colors
                            .button(d, format!("Edit {group} · {}", t.label), c, cx)
                    })
                    .aria_value(theme::hex(value, t.alpha()))
                    .flex_1()
                    .min_w_0()
                    .h(px(30.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_1()
                    .cursor_pointer()
                    .hover(move |e| e.bg(rgb(c.hover)))
                    .child(
                        div()
                            .size(px(18.))
                            .flex_shrink_0()
                            .bg(swatch)
                            .border_1()
                            .border_color(rgb(c.popup_border)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_ellipsis()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(t.label),
                    )
                    .child(small(c, theme::hex(value, t.alpha())))
                    .on_click(cx.listener(move |s, _, w, cx| s.edit_color(t, w, cx)));
                line = line.child(
                    row().flex_1().min_w_0().gap_1().child(control).child(
                        div()
                            .id(SharedString::from(format!("reset-{}", t.name)))
                            .map(|d| {
                                p.colors
                                    .button(d, format!("Reset {group} · {}", t.label), c, cx)
                            })
                            .flex()
                            .size(px(28.))
                            .items_center()
                            .justify_center()
                            .text_color(rgb(c.muted))
                            .cursor_pointer()
                            .hover(move |e| e.bg(rgb(c.hover)))
                            .tooltip(move |_, cx| {
                                crate::design::tip(format!("Reset {}", t.label).into(), cx)
                            })
                            .child("↺")
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if let Some(p) = &mut s.settings {
                                    p.draft.reset(|other| other == t);
                                    s.preview(cx);
                                }
                            })),
                    ),
                );
            }
            if !compact && pair.len() == 1 {
                line = line.child(div().flex_1());
            }
            list = list.child(line);
        }
        body = body.child(list);
    }
    body
}

fn shortcuts(c: Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(title("Shortcuts"))
        .children(
            [
                ("Settings", "Ctrl+,"),
                (
                    "Next / previous Settings section",
                    "Ctrl+Tab / Ctrl+Shift+Tab",
                ),
                ("Next / previous Settings control", "Tab / Shift+Tab"),
                ("Activate focused button", "Enter / Space"),
                ("Save settings or note", "Ctrl+S"),
                ("Dismiss", "Esc"),
                ("Quick Open", "Ctrl+P"),
                ("Open Markdown file", "Ctrl+Alt+O"),
                ("Find in note", "Ctrl+F"),
                ("Replace in note", "Ctrl+H"),
                ("Change field / Replace once", "Tab / Ctrl+Enter"),
                ("Search vault", "Ctrl+Shift+F"),
                ("Next / previous match in Find", "Enter / Shift+Enter"),
                ("Follow note or web link", "Ctrl+Enter / Ctrl+Click"),
                ("Back / Forward", "Ctrl+Alt+Left / Right"),
                ("Open vault", "Ctrl+O"),
                ("New note", "Ctrl+N"),
                ("Close tab", "Ctrl+W"),
                ("Show or hide Explorer", "Ctrl+Shift+L"),
                ("Refresh", "F5"),
                ("Recovery", "Ctrl+Shift+R"),
                ("Undo", "Ctrl+Z"),
                ("Redo", "Ctrl+Y"),
                ("Cut / Copy / Paste", "Ctrl+X / C / V"),
                ("Copy link address", "Ctrl+Shift+C"),
                ("Editor, cell or Explorer actions", "Shift+F10"),
                ("Browse actions", "↑ / ↓ or Tab / Shift+Tab"),
                ("Choose or dismiss", "Enter / Esc"),
                ("Move block", "Alt+↑ / ↓"),
                ("Change code language", "Ctrl+Alt+L"),
                ("Continue item or leave empty item", "Enter"),
                ("Continue without a marker", "Shift+Enter"),
                ("Indent / outdent", "Tab / Shift+Tab"),
                ("List body, then start of marker", "Home twice"),
                ("Next / previous tab", "Ctrl+Tab / Ctrl+Shift+Tab"),
                ("Move tab left / right", "Ctrl+Shift+PgUp / PgDn"),
                ("Tab actions", "Alt+Shift+T"),
                ("Reopen closed tab", "Ctrl+Shift+T"),
                ("Recent vaults", "Ctrl+Shift+O"),
                ("Focus Explorer", "Ctrl+Shift+E"),
                ("Explorer · new note / folder", "Insert / Shift+Insert"),
                ("Explorer · rename / move", "F2 / Ctrl+M"),
                ("Explorer · move to trash", "Delete"),
            ]
            .map(|(name, key)| {
                row()
                    .flex_wrap()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .child(div().flex_1().child(name))
                    .child(small(c, key))
            }),
        )
}
fn about(c: Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(title("About"))
        .child(row().mt_3().child(logo(52.)).child(title("NXMD 0.5 Beta")))
        .child(small(
            c,
            "Portable · Windows x64",
        ))
        .child("Your notes. Your files. Your machine.")
        .child(small(
            c,
            "A local Markdown editor built with Rust and GPUI.",
        ))
        .child(small(
            c,
            "Preferences are stored in data/settings.json beside NXMD.",
        ))
        .child(small(
            c,
            "See LICENSE and the third-party notices distributed with this build.",
        ))
}

impl Workspace {
    fn settings_key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &mut self.settings else { return };
        let key = &event.keystroke;
        if key.modifiers.alt || key.modifiers.platform {
            return;
        }
        if p.composing(cx) {
            if key.key == "tab" {
                w.prevent_default();
                cx.stop_propagation();
            }
            return;
        }
        if p.transfer.is_some() && (key.key != "tab" || key.modifiers.control) {
            return;
        }
        match key.key.as_str() {
            "tab" if key.modifiers.control => {
                let n = SECTIONS.len();
                let i = SECTIONS
                    .iter()
                    .position(|&(section, _, _)| section == p.section)
                    .unwrap();
                let next = if key.modifiers.shift {
                    i + n - 1
                } else {
                    i + 1
                };
                p.show_section(SECTIONS[next % n].0, w, cx);
            }
            "tab" => {
                p.focus_control(key.modifiers.shift, w, cx);
                if let Some(pick) = &p.picker {
                    pick.controls.reveal(&pick.scroll, w);
                } else if p.section == Section::Appearance {
                    p.colors.reveal(&p.scroll, w);
                }
            }
            "pageup" | "pagedown" if !key.modifiers.modified() && p.picker.is_none() => {
                let page = p.scroll.bounds().size.height * 0.8;
                let dy = if key.key == "pageup" { page } else { -page };
                p.scroll.set_offset(p.scroll.offset() + point(px(0.), dy));
                cx.notify();
            }
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
    }

    pub(in crate::ui) fn settings_panel(
        &self,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let p = self.settings.as_ref()?;
        let actual = theme::palette(cx);
        let c = controls(actual);
        let size = w.viewport_size();
        let width = (size.width - px(24.)).clamp(px(1.), px(840.));
        let height = (size.height - px(24.)).clamp(px(1.), px(580.));
        let compact = width < px(755.);
        let narrow = width < px(412.);
        let rail = if compact { 108. } else { 158. };
        let nav = div()
            .id("settings-sections")
            .role(Role::TabList)
            .aria_label("Settings sections")
            .flex_shrink_0()
            .flex()
            .gap_1()
            .bg(rgb(c.explorer))
            .border_color(rgb(c.border))
            .p_2()
            .when(narrow, |d| d.w_full().flex_wrap().pr(px(32.)).border_b_1())
            .when(!narrow, |d| {
                d.w(px(rail))
                    .h_full()
                    .flex_col()
                    .border_r_1()
                    .overflow_y_scroll()
                    .child(row().h(px(36.)).px_1().child(logo(24.)).child("Settings"))
            })
            .children(SECTIONS.map(|(section, label, short)| {
                let selected = p.section == section;
                let caption = if narrow {
                    short
                } else if compact && section == Section::Attachments {
                    "Attachments"
                } else {
                    label
                };
                div()
                    .id(("section", section as usize))
                    .role(Role::Tab)
                    .aria_label(label)
                    .aria_selected(selected)
                    .aria_keyshortcuts("Control+Tab")
                    .tab_index(1)
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .h(px(32.))
                    .px(px(if compact { 4. } else { 8. }))
                    .text_size(px(12.))
                    .when(selected, |d| {
                        d.bg(rgb(c.tree_selected))
                            .border_l_2()
                            .border_color(rgb(c.focus))
                    })
                    .cursor_pointer()
                    .hover(move |d| d.bg(rgb(c.hover)))
                    .focus_visible(move |d| d.border_1().border_color(rgb(c.focus)))
                    .tooltip(move |_, cx| {
                        crate::design::tip(format!("{label} · Ctrl+Tab to switch").into(), cx)
                    })
                    .child(caption)
                    .on_click(cx.listener(move |s, _, w, cx| {
                        if let Some(p) = &mut s.settings {
                            p.show_section(section, w, cx);
                        }
                    }))
            }));
        let scroll = |body: Div| {
            let subpage = p.picker.is_some() || p.transfer.is_some();
            div()
                .id(if subpage {
                    "picker-scroll"
                } else {
                    "settings-scroll"
                })
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .when(!subpage, |el| el.track_scroll(&p.scroll))
                .when_some(p.picker.as_ref(), |el, pick| el.track_scroll(&pick.scroll))
                .child(body.p(px(if compact { 12. } else { 22. })))
        };
        let content = match p.section {
            Section::Appearance => scroll(appearance(p, c, compact, cx)),
            Section::Editor => options::editor(p, c, compact, cx),
            Section::Attachments => scroll(options::attachments(p, c, compact, cx)),
            Section::Shortcuts => scroll(shortcuts(c)),
            Section::About => scroll(about(c)),
        };
        let error = self.preferences.error();
        let mut messages = Vec::new();
        if let Some(text) = error {
            messages.push(format!(
                "{text}. Close NXMD and check the file before saving."
            ));
        }
        if self.preferences.legacy {
            messages.push("Settings v1 · Saving changes upgrades to v2".to_string());
        }
        if let Some(text) = &p.message {
            messages.push(text.clone());
        }
        if p.picker.as_ref().is_some_and(|p| p.invalid) {
            messages.push("Invalid color · Check HEX and channel values".into());
        }
        if p.draft.attachments.validate().is_err() {
            messages.push("Enter a valid folder or choose a different destination.".into());
        }
        if let Some(label) = warning(actual) {
            messages.push(format!("Low contrast · {label}"));
        }
        if !p.chosen && self.preferences.launch.is_some() {
            messages.push("Launch override · Select a theme to change your saved choice".into());
        }
        let can_save = p.ready(cx) && error.is_none();
        let cancel_label = if compact || p.transfer.is_some() {
            "Cancel"
        } else {
            "Cancel  ·  Esc"
        };
        let footer = row()
            .flex_wrap()
            .border_t_1()
            .border_color(rgb(c.border))
            .p(px(if compact { 8. } else { 12. }))
            .justify_end()
            .when(!messages.is_empty(), |el| {
                el.child(
                    div()
                        .id("feedback")
                        .min_w(px(100.))
                        .flex_1()
                        .max_h(px(if compact { 48. } else { 68. }))
                        .overflow_y_scroll()
                        .text_size(px(12.))
                        .text_color(rgb(c.text))
                        .child(messages.join("  ·  ")),
                )
            })
            .child(
                action(c, "cancel-settings", cancel_label)
                    .role(Role::Button)
                    .aria_label("Cancel settings")
                    .tab_index(0)
                    .focus_visible(move |d| d.border_color(rgb(c.focus)))
                    .on_click(cx.listener(|s, _, w, cx| s.close_settings(false, w, cx))),
            )
            .child(
                action(
                    Palette {
                        hover: c.action_hover,
                        pressed: c.accent_fill,
                        ..c
                    },
                    "save-settings",
                    "Save changes",
                )
                .role(Role::Button)
                .aria_label("Save changes")
                .aria_keyshortcuts("Control+S")
                .when(can_save, |d| {
                    d.tab_index(0)
                        .focus_visible(move |d| d.border_color(rgb(c.on_accent)))
                        .bg(rgb(c.accent_fill))
                        .text_color(rgb(c.on_accent))
                        .border_color(rgb(c.accent_fill))
                        .on_click(cx.listener(|s, _, w, cx| s.close_settings(true, w, cx)))
                })
                .when(!can_save, |d| d.opacity(0.55).cursor_default()),
            );
        let pane = div()
            .flex()
            .flex_col()
            .flex_1()
            .when(narrow, |d| d.w_full().min_h_0())
            .when(!narrow, |d| d.h_full().min_w_0())
            .child(content)
            .child(footer);
        let panel = div()
            .flex()
            .relative()
            .w(width)
            .h(height)
            .overflow_hidden()
            .bg(rgb(c.canvas))
            .border_1()
            .border_color(rgb(c.popup_border))
            .when(narrow, |d| d.flex_col())
            .child(nav)
            .child(pane)
            .child(
                div().absolute().top_1().right_1().child(
                    button(c, "settings-x", "close", "Dismiss · Esc")
                        .on_click(cx.listener(|s, _, w, cx| s.close_settings(false, w, cx))),
                ),
            );
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .bg(rgba(actual.scrim_rgba))
                .flex()
                .items_center()
                .justify_center()
                .font_family("Segoe UI")
                .text_size(px(13.))
                .text_color(rgb(c.text))
                .track_focus(&p.focus)
                .tab_group()
                .key_context("Settings")
                .on_key_down(cx.listener(Self::settings_key))
                .on_action(cx.listener(|s, _: &CancelSettings, w, cx| {
                    if s.settings.as_mut().is_some_and(Panel::dismiss_fonts) {
                        cx.notify();
                    } else {
                        s.escape_settings(w, cx);
                    }
                }))
                .on_action(cx.listener(|s, _: &ApplySettings, w, cx| s.close_settings(true, w, cx)))
                .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                    if e.pressed_button == Some(MouseButton::Left) {
                        s.drag_color(e.position, cx);
                        s.drag_metric(e.position, cx);
                    } else {
                        s.release_color();
                        s.release_metric();
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|s, _, _, _| {
                        s.release_color();
                        s.release_metric();
                    }),
                )
                .child(panel)
                .into_any_element(),
        )
    }
}
