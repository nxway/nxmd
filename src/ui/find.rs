//! A panel belongs to one active editor, path and vault lifetime. The editor
//! owns projection; this state owns the query and the revision-bound scan.
use super::*;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use zorite_editor::LiteralMatches;

pub(crate) fn bind_keys(cx: &mut App) {
    let field = Some("FindPanel > SingleLineInput");
    cx.bind_keys([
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
pub(super) struct Panel {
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

impl Workspace {
    pub(super) fn open_find(&mut self, _: &OpenFind, w: &mut Window, cx: &mut Context<Self>) {
        self.interrupt_restoration();
        if self.dialog_busy {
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
            self.publish_find(result, query_changed, cx);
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
                    s.publish_find(result, query_changed, cx);
                }
            });
        });
        f.scan = Some(Scan {
            cancelled: cancel,
            _task: task,
        });
    }

    fn publish_find(&mut self, result: LiteralMatches, reveal: bool, cx: &mut Context<Self>) {
        let f = self.find.as_mut().unwrap();
        f.scan.take();
        f.active = (!result.is_empty()).then_some(0);
        f.matches = Arc::new(result);
        self.present_find(reveal, cx);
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
        let Some(i) = f.active else { return };
        let n = f.matches.len();
        f.active = Some(if back { (i + n - 1) % n } else { (i + 1) % n });
        f.field.read(cx).focus_handle(cx).focus(w, cx);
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
        } else if f.field.read(cx).committed_text().is_empty() {
            "0 / 0".into()
        } else {
            "No matches".into()
        };
        let control = |id, label, hint: &'static str| {
            crate::review::action(colors, id, label).tooltip(move |_, cx| tip(hint.into(), cx))
        };
        Some(
            div()
                .key_context("FindPanel")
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
                )
                .into_any_element(),
        )
    }
    pub(super) fn find_field_focused(&self, w: &Window, cx: &App) -> bool {
        self.find
            .as_ref()
            .is_some_and(|f| f.field.read(cx).focus_handle(cx).is_focused(w))
    }
    pub(super) fn bind_find_actions(&self, el: Div, cx: &mut Context<Self>) -> Div {
        el.on_action(cx.listener(Self::open_find))
            .on_action(cx.listener(|s, _: &FindNext, w, cx| s.step_find(false, w, cx)))
            .on_action(cx.listener(|s, _: &FindPrevious, w, cx| s.step_find(true, w, cx)))
            .on_action(cx.listener(|s, _: &CloseFind, w, cx| s.close_find(w, cx)))
    }
}

#[cfg(all(test, feature = "navigation-tests"))]
#[path = "find_tests.rs"]
mod tests;
