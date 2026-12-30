//! A panel belongs to one active editor, path and vault lifetime. The editor
//! owns projection; this state owns the query and the revision-bound scan.
use super::*;

use std::cell::Cell;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use zorite_editor::LiteralMatches;

actions!(nxmd, [OpenReplace, ToggleFindField, ReplaceOnce]);

pub(crate) fn bind_keys(cx: &mut App) {
    let field = Some("FindPanel > SingleLineInput");
    let expanded = Some("ReplacePanel > SingleLineInput");
    cx.bind_keys([
        KeyBinding::new("ctrl-h", OpenReplace, None),
        KeyBinding::new("tab", ToggleFindField, expanded),
        KeyBinding::new("shift-tab", ToggleFindField, expanded),
        KeyBinding::new("ctrl-enter", ReplaceOnce, expanded),
        KeyBinding::new("ctrl-f", OpenFind, None),
        KeyBinding::new("enter", FindNext, field),
        KeyBinding::new("shift-enter", FindPrevious, field),
        KeyBinding::new("escape", CloseFind, field),
        KeyBinding::new("escape", CloseFind, Some("FindOpen > Editor")),
    ]);
}

struct Scan {
    cancelled: Arc<AtomicBool>,
    _task: Task<()>,
}
impl Drop for Scan {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}
// Scoped to this panel. A partially painted or stale source preview cannot
// authorize a write, even if a newer query happens to have the same hit count.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Preview {
    versions: (u64, u64),
    index: usize,
}

// Compare the painted line edges directly. Reconstructing the canvas width
// from an intersection can lose a fractional pixel at non-integer DPI.
fn preview_fits(row: Bounds<Pixels>, mask: Bounds<Pixels>, width: Pixels) -> bool {
    width <= row.size.width
        && row.left() >= mask.left()
        && row.left() + width <= mask.right()
        && row.top() >= mask.top()
        && row.bottom() <= mask.bottom()
}

struct Replacement {
    field: Entity<EditorState>,
    scroll: ScrollHandle,
    painted: Rc<Cell<Option<Preview>>>,
    _observer: Subscription,
}

pub(super) struct Panel {
    replacement: Option<Replacement>,
    vault: VaultId,
    path: PathBuf,
    editor: Entity<EditorState>,
    pub(super) field: Entity<EditorState>,
    scroll: ScrollHandle,
    _observers: [Subscription; 2],
    versions: Option<(u64, u64)>,
    snapshot: Option<(u64, Arc<str>)>,
    scan: Option<Scan>,
    matches: Arc<LiteralMatches>,
    active: Option<usize>,
    receipt: Option<JumpReceipt>,
}

impl Panel {
    pub(super) fn replacement_field(&self) -> Option<&Entity<EditorState>> {
        self.replacement.as_ref().map(|r| &r.field)
    }

    fn preview(&self, cx: &App) -> Option<Preview> {
        let versions = self.versions?;
        if self.scan.is_some()
            || self.editor.read(cx).source_revision() != Some(versions.0)
            || self.field.read(cx).source_revision() != Some(versions.1)
            || self
                .replacement_field()?
                .read(cx)
                .source_revision()
                .is_none()
        {
            return None;
        }
        Some(Preview {
            versions,
            index: self.active?,
        })
    }
}

impl Workspace {
    pub(super) fn replacing(&self) -> bool {
        self.find.as_ref().is_some_and(|p| p.replacement.is_some())
    }

    fn open_replace(&mut self, _: &OpenReplace, w: &mut Window, cx: &mut Context<Self>) {
        if self.folder_busy()
            || self.close_prompt
            || self.settings.is_some()
            || self.file_prompt.is_some()
            || self.dialog_busy
            || self
                .workspace_fields()
                .into_iter()
                .flatten()
                .any(|e| e.read(cx).source_revision().is_none())
        {
            return;
        }
        self.open_find(&OpenFind, w, cx);
        let Some(f) = &mut self.find else { return };
        if f.replacement.is_none() {
            let scroll = ScrollHandle::new();
            let field = cx.new(|cx| {
                EditorState::single_line(w, cx)
                    .with_placeholder("Replace with (empty deletes)")
                    .with_viewport_scroll(scroll.clone())
            });
            f.replacement = Some(Replacement {
                _observer: cx.observe(&field, |_, _, cx| cx.notify()),
                field,
                scroll,
                painted: Rc::default(),
            });
            cx.notify();
        }
    }

    fn toggle_find_field(&mut self, _: &ToggleFindField, w: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = &self.find else { return };
        let Some(replacement) = f.replacement_field() else {
            return;
        };
        if f.field.read(cx).source_revision().is_none()
            || replacement.read(cx).source_revision().is_none()
        {
            return;
        }
        let query = f.field.read(cx).focus_handle(cx);
        if query.is_focused(w) {
            replacement.read(cx).focus_handle(cx).focus(w, cx);
        } else {
            query.focus(w, cx);
        }
    }

    fn replace_once(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.folder_busy() || !self.tabs_available(cx) {
            return;
        }
        // Never rescan first and opportunistically write a different hit.
        let Some(f) = &self.find else { return };
        let Some(replacement) = &f.replacement else {
            return;
        };
        let Some(preview) = f.preview(cx) else { return };
        if replacement.painted.get() != Some(preview)
            || f.vault != self.vault_id
            || self
                .tabs
                .get(self.active)
                .is_none_or(|t| t.path != f.path || t.editor() != Some(&f.editor))
        {
            return;
        }
        let Some(range) = f.matches.range(preview.index) else {
            return;
        };
        let value = replacement.field.read(cx).committed_text().to_owned();
        let resume = range.start + value.len();
        if !f.editor.update(cx, |e, cx| {
            e.replace_find_match(preview.versions.0, range, &value, cx)
        }) {
            return;
        }
        replacement.painted.set(None);
        replacement.field.read(cx).focus_handle(cx).focus(w, cx);
        self.cancel_find_jump();
        self.scan_find(Some(resume), cx);
    }

    pub(super) fn open_find(&mut self, _: &OpenFind, w: &mut Window, cx: &mut Context<Self>) {
        self.interrupt_restoration();
        if self.dialog_busy || self.file_prompt.is_some() {
            return;
        }
        self.dismiss_vault_search(cx);
        self.sync_find(cx);
        if let Some(f) = &self.find {
            f.field.read(cx).focus_handle(cx).focus(w, cx);
            return;
        }
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let Some(editor) = tab.editor().cloned() else {
            return;
        };
        let path = tab.path.clone();
        self.quick_open.take();
        self.menu = None;
        let scroll = ScrollHandle::new();
        let field = cx.new(|cx| {
            EditorState::single_line(w, cx)
                .with_placeholder("Find in note")
                .with_viewport_scroll(scroll.clone())
        });
        let observers = [
            cx.observe(&editor, |s, _, cx| s.sync_find(cx)),
            cx.observe(&field, |s, _, cx| s.sync_find(cx)),
        ];
        field.read(cx).focus_handle(cx).focus(w, cx);
        self.find = Some(Panel {
            replacement: None,
            vault: self.vault_id,
            path,
            editor,
            field,
            scroll,
            _observers: observers,
            versions: None,
            snapshot: None,
            scan: None,
            matches: Arc::default(),
            active: None,
            receipt: None,
        });
        self.sync_find(cx);
        cx.notify();
    }

    pub(super) fn retire_find(&mut self, cx: &mut Context<Self>) {
        if let Some(f) = self.find.take() {
            self.cancel_find_jump();
            f.editor.update(cx, |e, cx| e.clear_find(cx));
        }
    }

    pub(super) fn sync_find(&mut self, cx: &mut Context<Self>) {
        self.scan_find(None, cx);
    }

    fn scan_find(&mut self, resume: Option<usize>, cx: &mut Context<Self>) {
        let Some(f) = &self.find else { return };
        if f.vault != self.vault_id
            || self
                .tabs
                .get(self.active)
                .is_none_or(|t| t.path != f.path || t.editor() != Some(&f.editor))
        {
            self.retire_find(cx);
            cx.notify();
            return;
        }
        let versions = f
            .editor
            .read(cx)
            .source_revision()
            .zip(f.field.read(cx).source_revision());
        if f.versions == versions {
            if let Some(after) = resume {
                // Identical replacement. Advance without a synthetic edit or scan.
                let next = f.matches.starting_at_or_after(after);
                self.find.as_mut().unwrap().active = next;
                self.present_find(true, cx);
            }
            return;
        }
        let query_changed = f.versions.map(|v| v.1) != versions.map(|v| v.1);
        self.cancel_find_jump();
        let f = self.find.as_mut().unwrap();
        f.versions = versions;
        f.scan.take();
        f.active = None;
        f.matches = Arc::default();
        f.receipt = None;
        f.editor.update(cx, |e, cx| e.clear_find(cx));
        cx.notify();
        let Some((revision, query_revision)) = versions else {
            f.snapshot = None;
            return;
        };
        if f.snapshot.as_ref().is_some_and(|(r, _)| *r != revision) {
            f.snapshot = None
        }
        let query = f.field.read(cx).committed_text();
        if query.is_empty() {
            f.snapshot = None;
            return;
        }
        let source = f.editor.read(cx).committed_text();
        if source.len().max(query.len()) <= 64 * 1024 {
            let result = LiteralMatches::scan(source, query, || false).unwrap();
            self.publish_find(result, query_changed, resume, cx);
            return;
        }
        let text = f
            .snapshot
            .get_or_insert_with(|| (revision, Arc::from(source)))
            .1
            .clone();
        let query = query.to_owned();
        let field = f.field.entity_id();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let scan = cx.background_executor().spawn(async move {
            LiteralMatches::scan(&text, &query, || flag.load(Ordering::Relaxed))
        });
        let task = cx.spawn(async move |this, cx| {
            let Some(result) = scan.await else { return };
            let _ = this.update(cx, |s, cx| {
                // Read the entities again; render and observer delivery can lag input.
                if s.find.as_ref().is_some_and(|f| {
                    f.field.entity_id() == field
                        && f.versions == versions
                        && f.field.read(cx).source_revision() == Some(query_revision)
                        && f.editor.read(cx).source_revision() == Some(revision)
                        && f.vault == s.vault_id
                        && s.tabs
                            .get(s.active)
                            .is_some_and(|t| t.path == f.path && t.editor() == Some(&f.editor))
                }) {
                    s.publish_find(result, query_changed, resume, cx);
                }
            });
        });
        f.scan = Some(Scan {
            cancelled: cancel,
            _task: task,
        });
    }

    fn publish_find(
        &mut self,
        result: LiteralMatches,
        reveal: bool,
        resume: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let f = self.find.as_mut().unwrap();
        f.scan.take();
        f.active = match resume {
            Some(after) => result.starting_at_or_after(after),
            None => (!result.is_empty()).then_some(0),
        };
        f.matches = Arc::new(result);
        self.present_find(reveal || resume.is_some(), cx);
    }
    fn present_find(&mut self, reveal: bool, cx: &mut Context<Self>) {
        let f = self.find.as_mut().unwrap();
        let Some((revision, _)) = f.versions else {
            return;
        };
        if !f.editor.update(cx, |e, cx| {
            e.set_literal_matches(revision, f.matches.clone(), f.active, cx)
        }) {
            return;
        }
        f.receipt = None;
        let range = f.active.and_then(|i| f.matches.range(i));
        if reveal && let Some(range) = range {
            let live = self.live_document(self.active, cx).unwrap();
            let receipt = self.begin_find_reveal(live, range, cx);
            self.find.as_mut().unwrap().receipt = receipt;
        }
        cx.notify();
    }
    fn step_find(&mut self, back: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.sync_find(cx);
        let Some(f) = self.find.as_mut() else { return };
        let n = f.matches.len();
        if n == 0
            || f.replacement_field()
                .is_some_and(|e| e.read(cx).source_revision().is_none())
        {
            return;
        }
        f.active = Some(match (f.active, back) {
            (Some(i), true) => (i + n - 1) % n,
            (Some(i), false) => (i + 1) % n,
            (None, true) => n - 1,
            (None, false) => 0,
        });
        if !f
            .replacement_field()
            .is_some_and(|e| e.read(cx).focus_handle(cx).is_focused(w))
        {
            f.field.read(cx).focus_handle(cx).focus(w, cx);
        }
        self.present_find(true, cx);
    }
    fn close_find(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.find.is_none() {
            return;
        }
        self.retire_find(cx);
        self.focus_active(w, cx);
        cx.notify();
    }

    pub(super) fn find_panel(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = crate::theme::palette(cx);
        use crate::design::*;
        let f = self.find.as_ref()?;
        let label = if f.versions.is_none() {
            "Composing…".into()
        } else if f.scan.is_some() {
            "Searching…".into()
        } else if let Some(i) = f.active {
            let ink = f.editor.read(cx).find_ink(window);
            let receipt = f.receipt.as_ref().map(JumpReceipt::status);
            let status = if ink == Some(zorite_editor::FindInk::SourceOnly) {
                " · source only"
            } else if receipt == Some(JumpStatus::AwaitingLayout) {
                " · revealing…"
            } else if receipt == Some(JumpStatus::Unavailable)
                && ink == Some(zorite_editor::FindInk::OutsideViewport)
            {
                " · reveal unavailable"
            } else {
                ""
            };
            format!("{} / {}{}", i + 1, f.matches.len(), status)
        } else if !f.matches.is_empty() {
            "End · Enter to wrap".into()
        } else if f.field.read(cx).committed_text().is_empty() {
            "0 / 0".into()
        } else {
            "No matches".into()
        };
        let control = |id, label, hint: &'static str| {
            crate::review::action(colors, id, label).tooltip(move |_, cx| tip(hint.into(), cx))
        };
        let field_border = |e: &Entity<EditorState>| {
            rgb(if e.read(cx).focus_handle(cx).is_focused(window) {
                colors.focus
            } else {
                colors.border
            })
        };
        let query_row = div()
            .id("note-find")
            .max_w_full()
            .w(px(380.))
            .min_w_0()
            .flex()
            .items_center()
            .gap_1()
            .px_1()
            .bg(rgb(colors.surface))
            .child(
                div()
                    .id("find-query")
                    .role(Role::TextInput)
                    .aria_label("Find in note")
                    .when(f.replacement.is_some(), |el| {
                        el.border_b_1().border_color(field_border(&f.field))
                    })
                    .flex_1()
                    .min_w_0()
                    .h(px(26.))
                    .track_scroll(&f.scroll)
                    .overflow_y_scroll()
                    .text_color(rgb(colors.text))
                    .text_size(px(14.))
                    .child(f.field.clone()),
            )
            .child(div().text_color(rgb(colors.muted)).child(label))
            .child(
                control("find-prev", "↑", "Previous match · Shift+Enter")
                    .on_click(cx.listener(|s, _, w, cx| s.step_find(true, w, cx))),
            )
            .child(
                control("find-next", "↓", "Next match · Enter")
                    .on_click(cx.listener(|s, _, w, cx| s.step_find(false, w, cx))),
            )
            .child(
                control("find-close", "×", "Close Find · Escape")
                    .on_click(cx.listener(|s, _, w, cx| s.close_find(w, cx))),
            );
        let Some(r) = &f.replacement else {
            return Some(query_row.key_context("FindPanel").into_any_element());
        };
        let composing = r.field.read(cx).source_revision().is_none();
        let target = f.preview(cx);
        // Keep the preview bounded. Do not elide a single source byte and then
        // suggest that the visible fragment is the whole replacement target.
        let source = target
            .and_then(|t| f.matches.range(t.index))
            .filter(|range| range.len() <= 512)
            .and_then(|range| f.editor.read(cx).committed_text().get(range));
        let preview = match source {
            Some(raw) => format!("Source  {raw:?}"),
            None if composing || f.versions.is_none() => "Composing…".into(),
            None if target.is_some() => "Match too long to preview · shorten Find".into(),
            None => "Tab switches fields · Ctrl+Enter replaces one".into(),
        };
        let painted = r.painted.clone();
        let stamp = target.filter(|_| source.is_some());
        // Clear the last paint before a resize or any other new layout. When a
        // canvas is entirely clipped it may not receive a paint callback.
        let enabled = painted.take().is_some_and(|last| Some(last) == stamp);
        let hint: SharedString = format!("Replace once · Ctrl+Enter · {}", f.path.display()).into();
        let owner = f.field.entity_id();
        let button = crate::review::action(colors, "replace-once", "Replace")
            .role(Role::Button)
            .aria_label("Replace once")
            .tooltip(move |_, cx| tip(hint.clone(), cx))
            .when(!enabled, |b| {
                b.text_color(rgb(colors.muted)).cursor_default()
            })
            .when(enabled, |b| {
                b.on_click(cx.listener(move |s, _, w, cx| {
                    if s.find
                        .as_ref()
                        .is_some_and(|p| p.field.entity_id() == owner && p.preview(cx) == stamp)
                    {
                        s.replace_once(w, cx)
                    }
                }))
            });
        let field = div()
            .id("replace-with")
            .role(Role::TextInput)
            .aria_label("Replace with")
            .border_b_1()
            .border_color(field_border(&r.field))
            .track_scroll(&r.scroll)
            .overflow_y_scroll()
            .h(px(26.))
            .flex_1()
            .min_w_0()
            .text_color(rgb(colors.text))
            .text_size(px(14.))
            .child(r.field.clone());
        let preview_row = canvas(
            |_, _, _| (),
            move |bounds, (), w, cx| {
                let shape = |value: String| {
                    let run = w.text_style().to_run(value.len());
                    w.text_system()
                        .shape_line(value.into(), px(12.), &[run], None)
                };
                let line = shape(preview);
                let fits = preview_fits(bounds, w.content_mask().bounds, line.width());
                let line = if fits || stamp.is_none() {
                    line
                } else {
                    shape("Preview too wide · shorten Find".into())
                };
                if line
                    .paint(
                        bounds.origin,
                        bounds.size.height,
                        TextAlign::Left,
                        None,
                        w,
                        cx,
                    )
                    .is_ok()
                    && fits
                {
                    painted.set(stamp);
                }
                if enabled != painted.get().is_some() {
                    w.on_next_frame(|w, _| w.refresh());
                }
            },
        )
        .w_full()
        .h(px(20.));
        Some(
            div()
                .flex()
                .flex_col()
                .key_context("FindPanel ReplacePanel")
                .w(px(380.))
                .min_w_0()
                .max_w_full()
                .bg(rgb(colors.surface))
                .child(query_row)
                .child(
                    div()
                        .px_1()
                        .gap_1()
                        .flex()
                        .items_center()
                        .child(field)
                        .child(button),
                )
                .child(
                    div()
                        .px_1()
                        .overflow_hidden()
                        .text_color(rgb(colors.muted))
                        .child(preview_row),
                )
                .into_any_element(),
        )
    }
    pub(super) fn find_field_focused(&self, w: &Window, cx: &App) -> bool {
        self.find.as_ref().is_some_and(|f| {
            f.field.read(cx).focus_handle(cx).is_focused(w)
                || f.replacement_field()
                    .is_some_and(|e| e.read(cx).focus_handle(cx).is_focused(w))
        })
    }
    pub(super) fn bind_find_actions(&self, el: Div, cx: &mut Context<Self>) -> Div {
        el.on_action(cx.listener(Self::open_find))
            .on_action(cx.listener(Self::open_replace))
            .on_action(cx.listener(Self::toggle_find_field))
            .on_action(cx.listener(|s, _: &ReplaceOnce, w, cx| s.replace_once(w, cx)))
            .on_action(cx.listener(|s, _: &FindNext, w, cx| s.step_find(false, w, cx)))
            .on_action(cx.listener(|s, _: &FindPrevious, w, cx| s.step_find(true, w, cx)))
            .on_action(cx.listener(|s, _: &CloseFind, w, cx| s.close_find(w, cx)))
    }
}

#[cfg(all(test, feature = "navigation-tests"))]
#[path = "find_tests.rs"]
mod tests;
