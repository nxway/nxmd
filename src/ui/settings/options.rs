//! Editor and attachment controls live only for the current Settings section.
//! Only the draft survives switching sections. A folder field never owns a note.
use super::*;
use crate::design::{icon, tip};
use nxmd::attachments::AttachmentLocation;
use view::{action, row, small, title};

pub(super) struct FolderField {
    editor: Entity<EditorState>,
    scroll: ScrollHandle,
    revision: Option<u64>,
    last_valid: String,
    _observer: Subscription,
}

impl FolderField {
    pub(super) fn composing(&self, cx: &App) -> bool {
        self.editor.read(cx).source_revision().is_none()
    }

    fn new(text: &str, w: &mut Window, cx: &mut Context<Workspace>) -> Self {
        let scroll = ScrollHandle::new();
        let editor = cx.new(|cx| {
            EditorState::single_line(w, cx)
                .with_placeholder("Images/Pasted")
                .with_viewport_scroll(scroll.clone())
                .with_text(text.to_owned())
        });
        let revision = editor.read(cx).source_revision();
        // Observe both sides of IME composition, including cancellation without
        // a Changed event. Only committed changes belong to the draft.
        let observer = cx.observe(&editor, |s, ed, cx| {
            let Some(p) = &mut s.settings else { return };
            let Some(field) = &mut p.folder else { return };
            let revision = ed.read(cx).source_revision();
            if field.editor != ed || field.revision == revision {
                return;
            }
            field.revision = revision;
            if revision.is_some() {
                let draft = &mut p.draft.attachments;
                draft.folder = ed.read(cx).committed_text().to_owned();
                if draft.validate().is_ok() {
                    field.last_valid.clone_from(&draft.folder);
                }
                p.message = None;
                s.preview(cx);
            } else {
                cx.notify();
            }
        });
        Self {
            editor,
            scroll,
            revision,
            last_valid: text.to_owned(),
            _observer: observer,
        }
    }

    fn render(&self, c: Palette, valid: bool, cx: &App) -> Stateful<Div> {
        let focus = self.editor.read(cx).focus_handle(cx);
        div()
            .id("attachment-folder")
            .role(Role::TextInput)
            .aria_label("Relative attachment folder")
            .aria_value(self.editor.read(cx).committed_text().to_owned())
            .aria_placeholder("Images/Pasted")
            .map(|d| view::field_frame(d, focus))
            .min_h(px(34.))
            .max_h(px(74.))
            .w_full()
            .flex_shrink_0()
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .py(px(6.))
            .px_2()
            .bg(rgb(c.surface))
            .border_1()
            .border_color(rgb(if valid { c.popup_border } else { c.danger }))
            .focus(move |d| d.border_color(rgb(c.focus)))
            .child(self.editor.clone())
    }
}

impl Panel {
    pub(super) fn show_section(
        &mut self,
        section: Section,
        w: &mut Window,
        cx: &mut Context<Workspace>,
    ) {
        if !self.ready(cx) {
            return;
        }
        self.section = section;
        self.picker = None;
        self.transfer = None;
        self.scroll = ScrollHandle::new();
        self.message = None;
        self.editor_page = (section == Section::Editor).then(|| EditorPage::new(cx));
        self.folder = (section == Section::Attachments && self.draft.attachments.uses_folder())
            .then(|| FolderField::new(&self.draft.attachments.folder, w, cx));
        w.focus(&self.focus, cx);
        cx.notify();
    }

    pub(super) fn dismiss_fonts(&mut self) -> bool {
        self.editor_page
            .as_mut()
            .and_then(|page| page.highlight.take())
            .is_some()
    }

    pub(super) fn focus_control(
        &mut self,
        reverse: bool,
        w: &mut Window,
        cx: &mut Context<Workspace>,
    ) {
        self.dismiss_fonts();
        if reverse {
            w.focus_prev(cx);
        } else {
            w.focus_next(cx);
        }
        if !self.focus.contains_focused(w, cx) {
            w.focus(&self.focus, cx);
        }
        if let Some(page) = &self.editor_page
            && let Some(i) = page.controls.iter().position(|f| f.is_focused(w))
        {
            self.scroll.scroll_to_item(i);
        }
        if let Some(f) = &self.folder
            && f.editor.read(cx).focus_handle(cx).is_focused(w)
        {
            self.scroll.scroll_to_bottom();
        }
        cx.notify();
    }
}

impl Workspace {
    fn choose_destination(
        &mut self,
        location: AttachmentLocation,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(p) = &mut self.settings else { return };
        if p.section != Section::Attachments || p.composing(cx) {
            return;
        }
        let draft = &mut p.draft.attachments;
        draft.location = location;
        if draft.uses_folder() {
            let field = p
                .folder
                .get_or_insert_with(|| FolderField::new(&draft.folder, w, cx));
            field.editor.read(cx).focus_handle(cx).focus(w, cx);
            p.scroll.scroll_to_bottom();
        } else if let Some(field) = p.folder.take() {
            // A hidden invalid path must neither block saving nor get published.
            draft.folder = field.last_valid;
            w.focus(&p.focus, cx);
        }
        p.message = None;
        self.preview(cx);
    }
}

const LOCATIONS: [(AttachmentLocation, &str, &str); 4] = [
    (
        AttachmentLocation::Note,
        "Beside the note",
        "In the same folder as the note",
    ),
    (
        AttachmentLocation::Vault,
        "Vault root",
        "At the top level of the vault",
    ),
    (
        AttachmentLocation::VaultFolder,
        "Folder in the vault",
        "One folder for the whole vault",
    ),
    (
        AttachmentLocation::NoteFolder,
        "Subfolder beside the note",
        "Relative to each note's folder",
    ),
];

pub(super) fn attachments(
    p: &Panel,
    c: Palette,
    compact: bool,
    cx: &mut Context<Workspace>,
) -> Div {
    let draft = &p.draft.attachments;
    let valid = draft.validate();
    let mut body = div()
        .flex()
        .flex_col()
        .gap_2()
        .child(row().h(px(28.)).child(title("Files & attachments")))
        .child(small(
            c,
            "Choose where to save new images. Existing files stay in place.",
        ))
        .child(
            div()
                .id("attachment-locations")
                .role(Role::RadioGroup)
                .aria_label("Destination for new images")
                .flex()
                .flex_col()
                .gap(px(6.))
                .flex_shrink_0()
                .children(LOCATIONS.map(|(location, label, description)| {
                    let chosen = draft.location == location;
                    div()
                        .id(("destination", location as usize))
                        .tab_index(0)
                        .role(Role::RadioButton)
                        .aria_label(label)
                        .aria_description(description)
                        .aria_toggled(chosen.into())
                        .h(px(42.))
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .border_1()
                        .border_color(rgb(if chosen { c.focus } else { c.border }))
                        .bg(rgb(if chosen { c.tree_selected } else { c.surface }))
                        .cursor_pointer()
                        .hover(move |d| d.bg(rgb(c.hover)))
                        .active(move |d| d.bg(rgb(c.pressed)))
                        .focus_visible(move |d| d.border_color(rgb(c.focus)).bg(rgb(c.hover)))
                        .child(
                            div()
                                .size(px(14.))
                                .flex_shrink_0()
                                .rounded_full()
                                .border_1()
                                .border_color(rgb(if chosen { c.focus } else { c.muted }))
                                .p(px(3.))
                                .when(chosen, |d| {
                                    d.child(div().size_full().rounded_full().bg(rgb(c.focus)))
                                }),
                        )
                        .child(div().flex_1().min_w_0().child(label))
                        .when(!compact, |d| d.child(small(c, description)))
                        .on_click(
                            cx.listener(move |s, _, w, cx| s.choose_destination(location, w, cx)),
                        )
                })),
        );
    if let Some(field) = &p.folder {
        body = body
            .child(row().h(px(20.)).child("Relative folder"))
            .child(field.render(c, valid.is_ok(), cx));
    }
    let base = match draft.location {
        AttachmentLocation::Note | AttachmentLocation::NoteFolder => "Note folder",
        AttachmentLocation::Vault | AttachmentLocation::VaultFolder => "Vault root",
    };
    let feedback = match valid {
        Err(err) => small(c, err.to_string()).text_color(rgb(c.danger)),
        Ok(()) => {
            let folder = if draft.uses_folder() {
                format!(" / {}", draft.folder)
            } else {
                String::new()
            };
            let path = format!("{base}{folder} / image-1.png");
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(small(c, "Example destination"))
                .child(
                    div()
                        .id("attachment-example")
                        .min_w_0()
                        .text_ellipsis()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .tooltip(move |_, cx| tip(path.clone().into(), cx))
                        .child(format!("{base}{folder} / image-1.png")),
                )
        }
    };
    body.child(
        div()
            .mt_1()
            .pt_2()
            .border_t_1()
            .border_color(rgb(c.border))
            .child(feedback),
    )
    .when(p.folder.is_some(), |d| {
        d.child(small(
            c,
            "Use / between folder names, for example Images/Pasted.",
        ))
    })
}

pub(super) struct EditorPage {
    fonts: Vec<String>,
    highlight: Option<usize>,
    list: UniformListScrollHandle,
    // Focus order matches the direct children of the scroll pane.
    controls: [FocusHandle; 8],
    tracks: [ScrollHandle; 6],
    dragging: Option<usize>,
}

impl EditorPage {
    fn new(cx: &App) -> Self {
        // Enumerate once per visit, never on a frame or for each drag event.
        let mut fonts = cx.text_system().all_font_names();
        fonts.retain(|name| {
            !name.is_empty()
                && name.len() <= 256
                && name.trim() == name
                && !name.chars().any(char::is_control)
        });
        Self {
            fonts,
            highlight: None,
            list: UniformListScrollHandle::default(),
            controls: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            tracks: std::array::from_fn(|_| ScrollHandle::new()),
            dragging: None,
        }
    }

    fn index(&self, family: &Option<String>) -> Option<usize> {
        match family {
            Some(name) => self.fonts.binary_search(name).ok().map(|i| i + 1),
            None => Some(0),
        }
    }

    fn name(&self, index: usize) -> &str {
        if index == 0 {
            "Default · Segoe UI"
        } else {
            &self.fonts[index - 1]
        }
    }

    fn show(&mut self, index: usize) {
        self.highlight = Some(index);
        self.list.scroll_to_item(index, ScrollStrategy::Nearest);
    }

    fn font_selector(
        &self,
        p: &Panel,
        c: Palette,
        compact: bool,
        cx: &mut Context<Workspace>,
    ) -> Div {
        let value = &p.draft.editor.font_family;
        let display = match self.index(value) {
            Some(i) => self.name(i).to_owned(),
            None => format!(
                "Unavailable · {} (using default)",
                value.as_deref().unwrap_or_default()
            ),
        };
        row()
            .h(px(34.))
            .child(
                div()
                    .w(px(if compact { 92. } else { 142. }))
                    .child("Font family"),
            )
            .child(
                div()
                    .id("editor-font")
                    .track_focus(&self.controls[1])
                    .role(Role::ComboBox)
                    .aria_label("Editor font family")
                    .aria_expanded(self.highlight.is_some())
                    .aria_value(display.clone())
                    .aria_description("Use arrow keys or type an initial. Press Enter to select.")
                    .flex_1()
                    .min_w_0()
                    .h(px(30.))
                    .px_2()
                    .flex()
                    .gap_2()
                    .items_center()
                    .border_1()
                    .border_color(rgb(c.popup_border))
                    .bg(rgb(c.surface))
                    .cursor_pointer()
                    .hover(move |d| d.bg(rgb(c.hover)))
                    .focus(move |d| d.border_color(rgb(c.focus)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_ellipsis()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(display.clone()),
                    )
                    .child(icon(c, "down"))
                    .tooltip(move |_, cx| tip(display.clone().into(), cx))
                    .on_key_down(cx.listener(Workspace::font_key))
                    .on_click(cx.listener(|s, event: &ClickEvent, _, cx| {
                        // Enter and Space are handled on keydown. GPUI also
                        // synthesizes a click on release of the focused button.
                        if event.is_keyboard() {
                            return;
                        }
                        if let Some(p) = &mut s.settings
                            && let Some(page) = &mut p.editor_page
                            && page.highlight.take().is_none()
                        {
                            page.show(page.index(&p.draft.editor.font_family).unwrap_or(0));
                            p.scroll.scroll_to_item(2);
                        }
                        cx.notify();
                    })),
            )
    }

    fn font_list(&self, c: Palette, cx: &mut Context<Workspace>) -> Div {
        let count = self.fonts.len() + 1;
        let list = uniform_list(
            "editor-font-list",
            count,
            cx.processor(move |s, range: std::ops::Range<usize>, _, cx| {
                let Some(page) = s.settings.as_ref().and_then(|p| p.editor_page.as_ref()) else {
                    return Vec::new();
                };
                range
                    .map(|index| {
                        let label = page.name(index).to_owned();
                        let current = page.highlight == Some(index);
                        div()
                            .id(("font", index))
                            .role(Role::ListBoxOption)
                            .aria_label(label.clone())
                            .aria_selected(current)
                            .px_2()
                            .h(px(28.))
                            .flex()
                            .items_center()
                            .when(current, |d| {
                                d.bg(rgb(c.tree_selected))
                                    .border_l_2()
                                    .border_color(rgb(c.focus))
                            })
                            .hover(move |d| d.bg(rgb(c.hover)))
                            .cursor_pointer()
                            .child(
                                div()
                                    .flex_1()
                                    .text_ellipsis()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(label),
                            )
                            .on_click(cx.listener(move |s, _, w, cx| s.choose_font(index, w, cx)))
                    })
                    .collect()
            }),
        )
        .h(px(28. * count.min(6) as f32))
        .track_scroll(&self.list);
        div()
            .flex_shrink_0()
            .border_1()
            .border_color(rgb(c.popup_border))
            .bg(rgb(c.surface))
            .child(list)
    }
}

impl Workspace {
    fn choose_font(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &mut self.settings else { return };
        let Some(page) = &mut p.editor_page else {
            return;
        };
        if page.highlight.is_none() || index > page.fonts.len() {
            return;
        }
        p.draft.editor.font_family = (index != 0).then(|| page.name(index).to_owned());
        page.highlight = None;
        p.message = None;
        page.controls[1].focus(w, cx);
        p.scroll.scroll_to_item(1);
        self.preview(cx);
    }

    fn font_key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &mut self.settings else { return };
        let Some(page) = &mut p.editor_page else {
            return;
        };
        let key = &event.keystroke;
        if key.modifiers.control || key.modifiers.alt || key.modifiers.platform {
            return;
        }
        let last = page.fonts.len();
        let i = page
            .highlight
            .or_else(|| page.index(&p.draft.editor.font_family))
            .unwrap_or(0);
        let target = match key.key.as_str() {
            "home" => 0,
            "end" => last,
            "down" => (i + 1).min(last),
            "up" => i.saturating_sub(1),
            "pagedown" => (i + 6).min(last),
            "pageup" => i.saturating_sub(6),
            "enter" | "space" if event.is_held => {
                w.prevent_default();
                cx.stop_propagation();
                return;
            }
            "enter" | "space" if page.highlight.is_some() => {
                w.prevent_default();
                cx.stop_propagation();
                self.choose_font(i, w, cx);
                return;
            }
            "enter" | "space" => i,
            initial if initial.chars().count() == 1 => {
                let initial = initial.to_lowercase();
                (i + 1..=last)
                    .chain(1..=i)
                    .find(|&j| page.name(j).to_lowercase().starts_with(&initial))
                    .unwrap_or(i)
            }
            _ => return,
        };
        page.show(target);
        p.scroll.scroll_to_item(2);
        w.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }
}

#[derive(Clone, Copy)]
struct Metric {
    label: &'static str,
    unit: &'static str,
    min: u32,
    max: u32,
    step: u32,
    get: fn(&EditorOptions) -> u32,
    set: fn(&mut EditorOptions, u32),
}

macro_rules! metric {
    ($field:ident, $name:literal, $unit:literal, $min:literal, $max:literal, $step:literal) => {
        Metric {
            label: $name,
            unit: $unit,
            min: $min,
            max: $max,
            step: $step,
            get: |e| e.$field,
            set: |e, v| e.$field = v,
        }
    };
}

const METRICS: [Metric; 6] = [
    metric!(font_size, "Font size", " px", 12, 32, 1),
    metric!(line_height, "Line height", "%", 120, 220, 5),
    metric!(paragraph_spacing, "Paragraph spacing", " px", 0, 32, 1),
    metric!(heading_spacing, "Heading spacing", " px", 0, 48, 1),
    metric!(content_width, "Readable width", " px", 480, 1400, 20),
    metric!(horizontal_padding, "Horizontal padding", " px", 0, 96, 4),
];

impl Workspace {
    fn set_metric(&mut self, i: usize, value: u32, cx: &mut Context<Self>) {
        let Some(p) = &mut self.settings else { return };
        if p.section != Section::Editor {
            return;
        }
        let m = METRICS[i];
        let value = value.clamp(m.min, m.max);
        if p.dismiss_fonts() || value != (m.get)(&p.draft.editor) {
            (m.set)(&mut p.draft.editor, value);
            p.message = None;
            self.preview(cx);
        }
    }

    fn step_metric(&mut self, i: usize, increase: bool, fine: bool, cx: &mut Context<Self>) {
        let Some(p) = &self.settings else { return };
        let m = METRICS[i];
        let value = (m.get)(&p.draft.editor);
        let step = if fine { 1 } else { m.step };
        self.set_metric(
            i,
            if increase {
                value + step
            } else {
                value.saturating_sub(step)
            },
            cx,
        );
    }

    pub(super) fn drag_metric(&mut self, point: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(page) = self.settings.as_ref().and_then(|p| p.editor_page.as_ref()) else {
            return;
        };
        let Some(i) = page.dragging else { return };
        let bounds = page.tracks[i].bounds();
        if bounds.size.width <= px(0.) {
            return;
        }
        let fraction = ((point.x - bounds.left()) / bounds.size.width).clamp(0., 1.);
        let m = METRICS[i];
        self.set_metric(
            i,
            m.min + (fraction * (m.max - m.min) as f32).round() as u32,
            cx,
        );
    }

    pub(super) fn release_metric(&mut self) {
        if let Some(page) = self.settings.as_mut().and_then(|p| p.editor_page.as_mut()) {
            page.dragging = None;
        }
    }
}

impl EditorPage {
    pub(super) fn family(&self, options: &EditorOptions) -> Option<&str> {
        self.index(&options.font_family)
            .filter(|&i| i > 0)
            .map(|i| self.name(i))
    }

    fn metric(
        &self,
        i: usize,
        e: &EditorOptions,
        c: Palette,
        compact: bool,
        cx: &mut Context<Workspace>,
    ) -> Stateful<Div> {
        let m = METRICS[i];
        let value = (m.get)(e);
        let label = format!("{value}{}", m.unit);
        let fraction = (value - m.min) as f32 / (m.max - m.min) as f32;
        let stepper = |increase| {
            let (glyph, name, limit) = if increase {
                ("+", "Increase", m.max)
            } else {
                ("−", "Decrease", m.min)
            };
            let text = format!("{name} {}", m.label.to_lowercase());
            action(c, ("editor-step", i * 2 + usize::from(increase)), glyph)
                .role(Role::Button)
                .aria_label(text.clone())
                .size(px(28.))
                .px_0()
                .text_size(px(16.))
                .tooltip(move |_, cx| tip(text.clone().into(), cx))
                .when(value == limit, |d| d.opacity(0.45).cursor_default())
                .when(value != limit, |d| {
                    d.on_click(cx.listener(move |s, event: &ClickEvent, _, cx| {
                        s.step_metric(i, increase, event.modifiers().shift, cx)
                    }))
                })
        };
        let mut line = row()
            .id(("editor-metric", i))
            .h(px(32.))
            .track_focus(&self.controls[2 + i])
            .role(Role::SpinButton)
            .aria_label(m.label)
            .aria_value(label.clone())
            .aria_numeric_value(value.into())
            .aria_min_numeric_value(m.min.into())
            .aria_max_numeric_value(m.max.into())
            .aria_numeric_value_step(m.step.into())
            .aria_description("Use arrow keys to adjust. Hold Shift for one unit.")
            .border_1()
            .border_color(rgba(0))
            .focus_visible(move |d| d.border_color(rgb(c.focus)))
            .on_key_down(cx.listener(move |s, event: &KeyDownEvent, w, cx| {
                let key = &event.keystroke;
                if key.modifiers.control || key.modifiers.alt || key.modifiers.platform {
                    return;
                }
                match key.key.as_str() {
                    "left" | "down" => s.step_metric(i, false, key.modifiers.shift, cx),
                    "right" | "up" => s.step_metric(i, true, key.modifiers.shift, cx),
                    "home" => s.set_metric(i, m.min, cx),
                    "end" => s.set_metric(i, m.max, cx),
                    _ => return,
                }
                w.prevent_default();
                cx.stop_propagation();
            }))
            .child(
                div()
                    .when(compact, |d| d.flex_1().min_w_0().text_size(px(12.)))
                    .when(!compact, |d| d.w(px(142.)))
                    .child(m.label),
            );
        for (access, increase) in [
            (AccessibleAction::Increment, true),
            (AccessibleAction::Decrement, false),
        ] {
            let workspace = cx.weak_entity();
            line = line.on_a11y_action(access, move |_, _, cx| {
                let _ = workspace.update(cx, |s, cx| s.step_metric(i, increase, false, cx));
            });
        }
        line.when(!compact, |d| {
            d.child(
                div()
                    .id(("editor-track", i))
                    .track_scroll(&self.tracks[i])
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .flex_1()
                    .mr_2()
                    .cursor_pointer()
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(3.))
                            .bg(rgb(c.popup_border))
                            .child(div().h_full().w(relative(fraction)).bg(rgb(c.focus)))
                            .child(
                                div()
                                    .absolute()
                                    .left(relative(fraction))
                                    .ml(px(-5.))
                                    .top(px(-3.5))
                                    .size(px(10.))
                                    .rounded_full()
                                    .bg(rgb(c.text)),
                            ),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |s, ev: &MouseDownEvent, _, cx| {
                            if let Some(page) =
                                s.settings.as_mut().and_then(|p| p.editor_page.as_mut())
                            {
                                page.dragging = Some(i);
                            }
                            s.drag_metric(ev.position, cx);
                        }),
                    ),
            )
        })
        .child(
            row()
                .gap_0()
                .child(stepper(false))
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .w(px(if compact { 66. } else { 90. }))
                        .child(label),
                )
                .child(stepper(true)),
        )
    }
}

pub(super) fn editor(
    p: &Panel,
    c: Palette,
    compact: bool,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let page = p.editor_page.as_ref().expect("Editor section has controls");
    let e = &p.draft.editor;
    let actual = p.draft.colors(p.draft.theme);
    let sample = div()
        .flex_shrink_0()
        .bg(rgb(actual.canvas))
        .border_1()
        .border_color(rgb(c.border))
        .py_2()
        .px(px(
            e.horizontal_padding.min(if compact { 40 } else { 96 }) as f32
        ))
        .child(
            div()
                .max_w(px(e.content_width as f32))
                .mx_auto()
                .w_full()
                .font_family(page.family(e).unwrap_or("Segoe UI").to_owned())
                .text_size(px(e.font_size as f32))
                .line_height(relative(e.line_height as f32 / 100.))
                .text_color(rgb(actual.editor_text))
                .child(
                    div()
                        .text_size(px(e.font_size as f32 * 1.25))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(actual.heading))
                        .mb(px(e.heading_spacing as f32))
                        .child("Field notes"),
                )
                .child(
                    div()
                        .mb(px(e.paragraph_spacing as f32))
                        .child("Photograph the river at dawn."),
                )
                .child("Take the path by the old bridge."),
        );
    div()
        .id("editor-options")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&p.scroll)
        .flex()
        .flex_col()
        .gap_2()
        .p(px(if compact { 12. } else { 22. }))
        .child(
            row()
                .h(px(28.))
                .pr(px(20.))
                .child(title("Editor"))
                .child(div().flex_1())
                .child(
                    action(c, "reset-editor", "Reset editor")
                        .role(Role::Button)
                        .aria_label("Reset editor to defaults")
                        .track_focus(&page.controls[0])
                        .focus_visible(move |d| d.border_color(rgb(c.focus)))
                        .on_click(cx.listener(|s, _, _, cx| {
                            if let Some(p) = &mut s.settings {
                                p.dismiss_fonts();
                                p.draft.editor = EditorOptions::default();
                                p.message = None;
                                s.preview(cx);
                            }
                        })),
                ),
        )
        .child(page.font_selector(p, c, compact, cx))
        .when(page.highlight.is_some(), |d| d.child(page.font_list(c, cx)))
        .children((0..METRICS.len()).map(|i| page.metric(i, e, c, compact, cx)))
        .child(
            small(c, "Live preview · Text wraps to fit this panel")
                .flex_shrink_0()
                .mt_1(),
        )
        .child(sample)
        .child(small(c, "Use arrow keys to adjust. Hold Shift for a single unit.").flex_shrink_0())
}

#[cfg(all(test, feature = "navigation-tests"))]
mod tests {
    use super::super::tests::window::AppFixture;
    use super::*;
    use core::prelude::v1::test;

    // Panel-relative coordinates at the fixture's 1040 × 670 viewport.
    fn click(f: &AppFixture, cx: &mut TestAppContext, x: f32, y: f32) {
        let mut visual = gpui::VisualTestContext::from_window(f.view.into(), cx);
        visual.simulate_click(point(px(100. + x), px(45. + y)), Modifiers::default());
        f.draw(cx);
    }

    fn draft(f: &AppFixture, cx: &mut TestAppContext) -> Preferences {
        f.view
            .update(cx, |s, _, _| s.settings.as_ref().unwrap().draft.clone())
            .unwrap()
    }

    #[gpui::test]
    fn editor_steppers_and_drag_preview_all_metrics_then_reset(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-,");
        click(&f, cx, 70., 101.);
        for i in 0..6 {
            click(&f, cx, 803., 117. + i as f32 * 40.);
        }
        let edited = EditorOptions {
            font_family: None,
            font_size: 19,
            line_height: 150,
            paragraph_spacing: 1,
            heading_spacing: 1,
            content_width: 780,
            horizontal_padding: 44,
        };
        assert_eq!(draft(&f, cx).editor, edited);
        let track = f
            .view
            .update(cx, |s, _, cx| {
                assert_eq!(s.appearance, edited.resolve(cx));
                assert_eq!(s.preferences.saved.editor, EditorOptions::default());
                let p = s.settings.as_ref().unwrap();
                p.editor_page.as_ref().unwrap().tracks[0].bounds()
            })
            .unwrap();
        assert!(track.size.width > px(140.));
        click(&f, cx, 685., 117.);
        assert_eq!(draft(&f, cx).editor.font_size, 18);
        let right = point(track.right() + px(25.), track.center().y);
        let mut v = gpui::VisualTestContext::from_window(f.view.into(), cx);
        v.simulate_mouse_down(track.center(), MouseButton::Left, Modifiers::default());
        v.simulate_mouse_move(right, MouseButton::Left, Modifiers::default());
        v.simulate_mouse_up(right, MouseButton::Left, Modifiers::default());
        f.draw(cx);
        assert_eq!(draft(&f, cx).editor.font_size, 32);
        click(&f, cx, 740., 37.);
        assert_eq!(draft(&f, cx).editor, EditorOptions::default());
        f.view
            .update(cx, |s, _, _| {
                assert_eq!(s.appearance, EditorAppearance::default())
            })
            .unwrap();
        f.keys(cx, "ctrl-s");
        assert!(!f.path().exists());
    }

    #[gpui::test]
    fn compact_editor_keyboard_font_fallback_scroll_and_limits(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-shift-l");
        for (width, scale) in [(488., 1.25), (386., 1.5)] {
            cx.simulate_window_resize(f.view.into(), size(px(width), px(330.)));
            cx.simulate_window_scale_factor_change(f.view.into(), scale);
            f.keys(cx, "ctrl-,");
            f.keys(cx, "ctrl-tab");
            f.view
                .update(cx, |s, _, cx| {
                    let p = s.settings.as_mut().unwrap();
                    // GPUI's test platform does not enumerate installed families.
                    let page = p.editor_page.as_mut().unwrap();
                    page.fonts = vec!["Arial".into(), "Georgia".into()];
                    p.draft.editor.font_family = Some("Unavailable on this machine".into());
                    assert!(page.family(&p.draft.editor).is_none());
                    s.preview(cx);
                    assert!(s.appearance.font_family.is_none());
                })
                .unwrap();
            f.keys(cx, "tab tab");
            f.keys(cx, "g");
            f.keys(cx, "enter");
            VisualTestContext::from_window(f.view.into(), cx).simulate_event(KeyUpEvent {
                keystroke: Keystroke::parse("enter").unwrap(),
            });
            f.draw(cx);
            f.view
                .update(cx, |s, _, _| {
                    assert!(
                        s.settings
                            .as_ref()
                            .unwrap()
                            .editor_page
                            .as_ref()
                            .unwrap()
                            .highlight
                            .is_none(),
                        "Enter reopened the font menu"
                    );
                })
                .unwrap();
            assert_eq!(draft(&f, cx).editor.font_family.as_deref(), Some("Georgia"));
            f.keys(cx, "home");
            f.keys(cx, "escape");
            assert_eq!(draft(&f, cx).editor.font_family.as_deref(), Some("Georgia"));
            f.keys(cx, "home");
            f.keys(cx, "enter");
            assert!(draft(&f, cx).editor.font_family.is_none());
            for m in METRICS {
                f.keys(cx, "tab");
                f.keys(cx, "end up");
                assert_eq!((m.get)(&draft(&f, cx).editor), m.max, "{}", m.label);
                f.keys(cx, "home left shift-up");
                assert_eq!((m.get)(&draft(&f, cx).editor), m.min + 1, "{}", m.label);
            }
            f.view
                .update(cx, |s, w, cx| {
                    let p = s.settings.as_ref().unwrap();
                    assert!(p.focus.contains_focused(w, cx));
                    assert!(p.scroll.offset().y < px(0.));
                    let row = p.scroll.bounds_for_item(7).unwrap();
                    assert!(
                        row.bottom() + p.scroll.offset().y <= p.scroll.bounds().bottom() + px(1.)
                    );
                })
                .unwrap();
            f.keys(cx, "escape");
            assert!(!f.path().exists());
        }
    }

    #[gpui::test]
    fn attachment_choices_validation_composition_and_focus_retirement(cx: &mut TestAppContext) {
        let f = AppFixture::open(cx);
        f.keys(cx, "ctrl-,");
        click(&f, cx, 70., 137.);
        assert_eq!(draft(&f, cx).attachments, AttachmentSettings::default());
        click(&f, cx, 340., 154.);
        assert_eq!(
            draft(&f, cx).attachments.location,
            AttachmentLocation::Vault
        );
        click(&f, cx, 340., 202.);
        let field = f
            .view
            .update(cx, |s, w, cx| {
                let p = s.settings.as_ref().unwrap();
                let field = p.folder.as_ref().unwrap();
                assert!(field.editor.read(cx).focus_handle(cx).is_focused(w));
                assert!(field.scroll.bounds().contains(&point(px(480.), px(364.))));
                assert!(!p.ready(cx));
                field.editor.downgrade()
            })
            .unwrap();
        f.keys(cx, "shift-tab");
        f.view
            .update(cx, |s, w, cx| {
                let p = s.settings.as_ref().unwrap();
                assert!(p.focus.contains_focused(w, cx));
                let focus = p.folder.as_ref().unwrap().editor.read(cx).focus_handle(cx);
                assert!(!focus.is_focused(w));
            })
            .unwrap();
        f.keys(cx, "tab");
        let paste = |cx: &mut TestAppContext, path: &str| {
            cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string(path.into())));
            f.keys(cx, "ctrl-a ctrl-v");
        };
        paste(cx, "../Outside");
        f.keys(cx, "ctrl-s ctrl-tab");
        assert_eq!(draft(&f, cx).attachments.folder, "../Outside");
        assert!(!f.path().exists());
        paste(cx, "Images/写真");
        f.view
            .update(cx, |s, w, cx| {
                assert!(s.settings.as_ref().unwrap().ready(cx));
                field.upgrade().unwrap().update(cx, |e, cx| {
                    e.replace_and_mark_text_in_range(None, "未", None, w, cx)
                });
            })
            .unwrap();
        f.keys(cx, "ctrl-s ctrl-tab escape");
        assert!(!f.path().exists());
        assert_eq!(draft(&f, cx).attachments.folder, "Images/写真");
        f.view
            .update(cx, |s, w, cx| {
                assert!(!s.settings.as_ref().unwrap().ready(cx));
                field
                    .upgrade()
                    .unwrap()
                    .update(cx, |e, cx| e.replace_text_in_range(None, "集", w, cx));
            })
            .unwrap();
        assert_eq!(draft(&f, cx).attachments.folder, "Images/写真集");
        f.keys(cx, "ctrl-tab");
        assert!(field.upgrade().is_none());
        f.keys(cx, "ctrl-shift-tab");
        click(&f, cx, 340., 250.);
        assert_eq!(
            draft(&f, cx).attachments.location,
            AttachmentLocation::NoteFolder
        );
        paste(cx, "invalid//folder");
        click(&f, cx, 340., 106.);
        assert_eq!(
            draft(&f, cx).attachments,
            AttachmentSettings {
                location: AttachmentLocation::Note,
                folder: "Images/写真集".into()
            }
        );
        click(&f, cx, 340., 250.);
        let expected = draft(&f, cx).attachments;
        f.keys(cx, "ctrl-s");
        let bytes = std::fs::read(f.path()).unwrap();
        assert_eq!(Preferences::parse(&bytes).unwrap().attachments, expected);
        f.view
            .update(cx, |s, w, cx| {
                assert!(s.settings.is_none());
                assert!(
                    s.tabs[s.active]
                        .editor()
                        .unwrap()
                        .read(cx)
                        .focus_handle(cx)
                        .is_focused(w)
                );
            })
            .unwrap();
    }
}
