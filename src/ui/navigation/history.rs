//! Window-local history. Entries own a canonical vault-relative path and, for
//! Markdown, a versioned byte offset. They never own an editor or source text.
use super::*;
use std::collections::VecDeque;

const LIMIT: usize = 128;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Location {
    path: PathBuf,
    anchor: Option<(Revision, usize)>,
}

// Stage 3 owns the only committable step. History may still need the old
// departure after a cancelled reveal leaves the logical caret at its target.
pub(super) enum Step {
    Visit,
    Traverse { forward: bool, target: Location },
}

struct ProvisionalCaret {
    selection_generation: u64,
    placed: Location,
    departure: Option<Location>,
}

#[derive(Default)]
pub(in crate::ui) struct History {
    provisional: Option<ProvisionalCaret>,
    back: VecDeque<Location>,
    forward: VecDeque<Location>,
}

impl History {
    pub(in crate::ui) fn available(&self, forward: bool) -> bool {
        if forward {
            !self.forward.is_empty()
        } else {
            !self.back.is_empty()
        }
    }

    fn push(stack: &mut VecDeque<Location>, location: Location) {
        if stack.back() != Some(&location) {
            if stack.len() == LIMIT {
                stack.pop_front();
            }
            stack.push_back(location);
        }
    }

    pub(super) fn depart(&mut self, location: Option<Location>) {
        self.forward.clear();
        if let Some(location) = location {
            Self::push(&mut self.back, location);
        }
    }

    fn direction(&mut self, forward: bool) -> &mut VecDeque<Location> {
        if forward {
            &mut self.forward
        } else {
            &mut self.back
        }
    }

    fn remove_through(&mut self, forward: bool, target: &Location) -> bool {
        let stack = self.direction(forward);
        if let Some(i) = stack.iter().rposition(|entry| entry == target) {
            stack.truncate(i);
            true
        } else {
            false
        }
    }

    fn commit(&mut self, step: Step, before: Option<Location>, after: Option<Location>) {
        match step {
            Step::Visit if before != after => self.depart(before),
            Step::Traverse { forward, target } if self.remove_through(forward, &target) => {
                if let Some(origin) = before {
                    Self::push(self.direction(!forward), origin);
                }
            }
            _ => {}
        }
    }

    pub(super) fn owns_selection(&self, generation: u64) -> bool {
        self.provisional
            .as_ref()
            .is_some_and(|p| p.selection_generation == generation)
    }

    pub(super) fn commit_visible(&mut self, step: Step) {
        let caret = self
            .provisional
            .take()
            .expect("anchored history step has a departure");
        self.commit(step, caret.departure, Some(caret.placed));
    }

    pub(in crate::ui) fn forget(&mut self, path: &Path) {
        if let Some(caret) = &mut self.provisional {
            if caret.departure.as_ref().is_some_and(|e| e.path == path) {
                caret.departure = None;
            }
        }
        self.back.retain(|entry| entry.path != path);
        self.forward.retain(|entry| entry.path != path);
    }

    fn entries_mut(&mut self) -> impl Iterator<Item = &mut Location> {
        self.back.iter_mut().chain(&mut self.forward).chain(
            self.provisional.iter_mut().filter_map(|p| p.departure.as_mut())
        )
    }

    pub(super) fn moved(&mut self, old: &Path, new: &Path) {
        if let Some(p) = &mut self.provisional && p.placed.path == old {
            p.placed.path = new.to_owned();
        }
        for entry in self.entries_mut() {
            if entry.path == old { entry.path = new.to_owned(); }
        }
    }

    pub(in crate::ui) fn relocate_folder(&mut self, old: &Path, new: Option<&Path>) {
        use nxmd::folder::below;
        // Pending reveals are retired before any folder action. Drop
        // destination tombstones, then remap surviving, versioned locations.
        self.provisional = None;
        for stack in [&mut self.back, &mut self.forward] {
            stack.retain_mut(|item| {
                if new.is_some_and(|p| below(&item.path, p)) { return false; }
                if let Ok(tail) = item.path.strip_prefix(old) {
                    let Some(dest) = new else { return false };
                    item.path = dest.join(tail);
                    return true;
                }
                !below(&item.path, old)
            });
        }
    }

    pub(in crate::ui) fn closing(&mut self, tab: &Tab, cx: &App) {
        if self.provisional.as_ref().is_some_and(|p| p.placed.path == tab.path) {
            self.provisional = None;
        }
        let Some(editor) = tab.editor() else { return };
        let mut digest = None;
        let state = editor.read(cx);
        for entry in self.entries_mut().filter(|e| e.path == tab.path) {
            if let Some((Revision::Live(id, rev), offset)) = &entry.anchor {
                entry.anchor = if *id == editor.entity_id() && state.source_revision() == Some(*rev)
                {
                    // This may also be a retained recovery draft rather than the disk version.
                    let hash = digest.get_or_insert_with(|| {
                        nxmd::recovery::fingerprint(state.committed_text().as_bytes())
                    });
                    Some((Revision::File(hash.clone()), *offset))
                } else {
                    None
                };
            }
        }
    }
}

impl Workspace {
    pub(super) fn history_location(&self, cx: &App) -> Option<Location> {
        let tab = self.tabs.get(self.active)?;
        if tab.single.is_some() { return None; }
        let anchor = tab.editor().and_then(|e| {
            let state = e.read(cx);
            Some((
                Revision::Live(e.entity_id(), state.source_revision()?),
                state.cursor(),
            ))
        });
        Some(Location {
            path: tab.path.clone(),
            anchor,
        })
    }

    pub(super) fn history_departure(&self, cx: &App) -> Option<Location> {
        let actual = self.history_location(cx);
        if let Some(caret) = &self.history.provisional
            && actual.as_ref() == Some(&caret.placed)
            && self.tabs[self.active]
                .editor()
                .is_some_and(|e| e.read(cx).selection_generation() == caret.selection_generation)
        {
            return caret.departure.clone();
        }
        actual
    }

    pub(super) fn stage_history(&mut self, step: Step, departure: Option<Location>, cx: &App) {
        let actual = self.history_location(cx);
        if let Some(pending) = &mut self.navigation {
            let editor = self.tabs[self.active].editor().expect("pending source jump has an editor");
            self.history.provisional = Some(ProvisionalCaret {
                selection_generation: editor.read(cx).selection_generation(),
                placed: actual.expect("source jump has an active editor"),
                departure,
            });
            pending.history = Some(step);
        } else {
            self.history.provisional = None;
            self.history.commit(step, departure, actual);
        }
    }

    fn revisit(
        &mut self,
        at: Location,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<Opened, NavigationError> {
        let mut request = self.document(at.path);
        request.intent = Intent::HistoryOpen;
        let mut snapshot = None;
        if let Some((revision, offset)) = at.anchor {
            let same = if let Some(tab) = self.tabs.iter().find(|t| t.path == request.path) {
                let editor = tab.editor().ok_or(NavigationError::Unsupported)?;
                let state = editor.read(cx);
                let current = state.source_revision().ok_or(NavigationError::Stale)?;
                match &revision {
                    Revision::Live(id, rev) => editor.entity_id() == *id && current == *rev,
                    Revision::File(hash) => {
                        nxmd::recovery::fingerprint(state.committed_text().as_bytes()) == *hash
                    }
                }
            } else if let Revision::File(hash) = &revision {
                let file = self
                    .snapshot_reader()
                    .ok_or(NavigationError::PreviousVault)?
                    .read(&request.path)
                    .map_err(NavigationError::Load)?;
                if file.target != request.path {
                    return Err(NavigationError::Stale);
                }
                let same = file.fingerprint == *hash;
                snapshot = Some(file);
                same
            } else {
                false
            };
            if same {
                request.intent = Intent::Jump { revision, offset };
            }
        }
        self.open_destination(request, snapshot, RevealTarget::Caret, w, cx)
    }

    pub(in crate::ui) fn travel_history(
        &mut self,
        forward: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.interrupt_restoration();
        if self.is_single() || self.dialog_busy || self.quick_open.is_some() {
            return;
        }
        if self
            .tabs
            .get(self.active)
            .and_then(Tab::editor)
            .is_some_and(|e| e.read(cx).source_revision().is_none())
        {
            return;
        }
        let current = self.history_departure(cx);
        let stack = self.history.direction(forward);
        let Some(next) = stack
            .iter()
            .rev()
            .find(|e| Some(*e) != current.as_ref())
            .cloned()
        else {
            return;
        };
        match self.revisit(next.clone(), w, cx) {
            Ok(_) => self.stage_history(
                Step::Traverse {
                    forward,
                    target: next,
                },
                current,
                cx,
            ),
            Err(err) => {
                // Inaccessible entries are consumed, as before. No return
                // point is recorded for a traversal which could not open.
                self.history.remove_through(forward, &next);
                self.status = format!("History: {err}");
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;
    #[test]
    fn history_bound_and_consecutive_duplicate_suppression() {
        let mut history = History::default();
        for n in 0..(LIMIT * 10) {
            let at = Location {
                path: PathBuf::from(n.to_string()),
                anchor: None,
            };
            history.depart(Some(at.clone()));
            history.depart(Some(at));
        }
        assert_eq!(history.back.len(), LIMIT);
        assert_eq!(
            history.back.front().unwrap().path,
            PathBuf::from((9 * LIMIT).to_string())
        );
    }
}
