//! Presentation samples belong to their tab. The only delayed state is a
//! deadline and selection generation, never a document, snapshot or session.
use super::*;
use nxmd::config::Caret;

#[derive(Default)]
pub(super) struct State {
    // First activation consumes this even on rejection. No retry on stale input.
    pub(super) pristine: Option<(u64, u64)>,
    clean_revision: Option<u64>,
    handled: Option<u64>,
    pending: Option<(Instant, Instant, u64)>,
    tentative: Option<u64>,
}

impl State {
    pub(super) fn new(editor: &EditorState) -> Self {
        let selection = editor.selection_generation();
        Self {
            pristine: editor.source_revision().map(|rev| (rev, selection)),
            clean_revision: editor.source_revision(),
            handled: Some(editor.caret_owner()),
            ..Default::default()
        }
    }

    pub(super) fn saved_edit(&mut self, editor: &EditorState) {
        self.clean_revision = editor.source_revision();
        self.pristine = None;
        self.handled = None;
    }

    pub(super) fn placed(&mut self, generation: u64) {
        self.pristine = None;
        self.pending = None;
        self.tentative = Some(generation);
        self.handled = Some(generation);
    }

    pub(super) fn visible(&mut self, restoring: bool) {
        self.tentative = None;
        if !restoring {
            self.handled = None;
        }
    }

    pub(super) fn scrolled(&mut self, now: Instant) {
        self.handled = None;
        if let Some((_, last, _)) = &mut self.pending {
            *last = now;
        }
    }

    fn due(&mut self, now: Instant, generation: u64) -> bool {
        if self.handled == Some(generation) || self.tentative == Some(generation) {
            self.pending = None;
            return false;
        }
        let (first, last, observed) = self.pending.get_or_insert((now, now, generation));
        if *observed != generation {
            *observed = generation;
            *last = now;
        }
        now.duration_since(*last) >= Duration::from_millis(300)
            || now.duration_since(*first) >= Duration::from_secs(2)
    }
}

impl Workspace {
    pub(super) fn tick_caret(&mut self, now: Instant, cx: &mut Context<Self>) {
        if self.publisher.remembers_carets()
            && let Some(tab) = self.tabs.get_mut(self.active)
            && tab.single.is_none()
            && tab.dirty.is_none()
            && tab.issue.is_none()
            && let Some(editor) = tab.editor()
            && let state = editor.read(cx)
            && state.source_revision().is_some()
            && (tab.caret.due(now, state.caret_owner()) || self.publisher.retry_due(now))
            && self.capture_caret(self.active, None, cx)
        {
            self.persist();
            cx.notify();
        }
    }

    pub(super) fn capture_all_carets(&mut self, cx: &App) -> bool {
        let mut changed = false;
        for i in 0..self.tabs.len() {
            changed |= self.capture_caret(i, None, cx);
        }
        changed
    }

    /// The caller publishes this along with the latest *current* workspace.
    pub(super) fn capture_caret(&mut self, i: usize, moved: Option<(&Path, Option<&str>)>, cx: &App) -> bool {
        let (Some(tab), Some(vault), Some(key)) = (
            self.tabs.get_mut(i),
            &self.vault,
            self.explorer.identity.as_deref(),
        ) else {
            return false;
        };
        if tab.single.is_some() || !self.publisher.remembers_carets() || tab.dirty.is_some() || tab.issue.is_some() {
            return false;
        }
        let TabContent::Markdown { doc, editor, .. } = &tab.content else {
            return false;
        };
        let e = editor.read(cx);
        let generation = e.caret_owner();
        let state = &mut tab.caret;
        state.pending = None;
        if moved.is_none() && state.handled == Some(generation) {
            return false;
        }
        let Some(rev) = e.source_revision() else {
            return false;
        };
        let offset = e.cursor();
        let eligible = state.tentative != Some(generation)
            && e.has_source_caret_at(offset)
            && e.accepts_source_offset(offset);
        if !eligible && moved.is_none() {
            state.handled = Some(generation);
            return false;
        }
        if state.clean_revision != Some(rev) {
            // A cancelled preedit can invalidate a revision without a Changed event.
            if e.committed_text().as_bytes() != doc.baseline() {
                return false;
            }
            state.clean_revision = Some(rev);
        }
        let Some(file) = doc.location() else {
            return false;
        };
        if vault.explorer_identity().ok().as_deref() != Some(key)
            || vault.checked_location(doc, moved.is_some()).ok().as_deref() != Some(file)
        {
            return false;
        }
        let previous_file = moved.and_then(|m| m.1).unwrap_or(file);
        let moved = moved.map(|m| m.0);
        let value = if eligible {
            offset
        } else {
            // A rename during selection may only transfer a prior committed location.
            let Some(previous) = moved.and_then(|path| self.publisher.caret(key, path)) else {
                return false;
            };
            if previous.file != previous_file
                || previous.sha256 != doc.baseline_digest()
                || !e.accepts_source_offset(previous.offset)
            {
                return false;
            }
            previous.offset
        };
        // A dormant editor shares the active document's ScrollHandle. It
        // cannot supply its own viewport. A Move can transfer an already
        // verified bookmark even if rebinding image providers retired paint.
        let view = if let Some(old) = moved {
            self.publisher
                .caret(key, old)
                .filter(|c| {
                    c.offset == value && c.file == previous_file && c.sha256 == doc.baseline_digest()
                })
                .and_then(|c| c.view)
        } else if i == self.active && self.publisher.remembers_views() && self.navigation.is_none()
        {
            let anchor = match &self.settings {
                Some(panel) => panel.committed_view(editor, cx),
                None => e.view_anchor(),
            };
            anchor.map(|v| nxmd::config::View {
                anchor: v.anchor,
                clip: v.clip,
                geometry: v.geometry,
            })
        } else {
            None
        };
        state.handled = Some(generation);
        self.publisher.remember_caret(
            Caret {
                vault: key.to_owned(),
                path: tab.path.clone(),
                file: file.to_owned(),
                sha256: doc.baseline_digest().to_owned(),
                offset: value,
                view,
            },
            moved,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;
    #[test]
    fn quiet_period_and_continuous_input_bound() {
        let start = Instant::now();
        let mut s = State::default();
        for n in 0..20 {
            assert!(!s.due(start + Duration::from_millis(n * 100), n));
        }
        assert!(s.due(start + Duration::from_secs(2), 20));
        s.placed(21);
        assert!(!s.due(start + Duration::from_secs(5), 21));
        assert!(!s.due(start + Duration::from_secs(5), 22));
        assert!(s.due(start + Duration::from_millis(5300), 22));
    }
}
