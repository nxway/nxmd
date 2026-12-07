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

#[derive(Default)]
pub(in crate::ui) struct History {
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

    pub(in crate::ui) fn forget(&mut self, path: &Path) {
        self.back.retain(|entry| entry.path != path);
        self.forward.retain(|entry| entry.path != path);
    }

    pub(super) fn moved(&mut self, old: &Path, new: &Path) {
        for entry in self.back.iter_mut().chain(&mut self.forward) {
            if entry.path == old {
                entry.path = new.to_owned();
            }
        }
    }

    pub(in crate::ui) fn closing(&mut self, tab: &Tab, cx: &App) {
        let Some(editor) = tab.editor() else { return };
        let mut digest = None;
        let state = editor.read(cx);
        for entry in self
            .back
            .iter_mut()
            .chain(&mut self.forward)
            .filter(|e| e.path == tab.path)
        {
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
        if self.dialog_busy || self.quick_open.is_some() {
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
        let current = self.history_location(cx);
        let stack = if forward {
            &mut self.history.forward
        } else {
            &mut self.history.back
        };
        while stack
            .back()
            .is_some_and(|last| Some(last) == current.as_ref())
        {
            stack.pop_back();
        }
        let Some(next) = stack.pop_back() else {
            cx.notify();
            return;
        };
        match self.revisit(next, w, cx) {
            Ok(_) => {
                if let Some(location) = current {
                    let opposite = if forward {
                        &mut self.history.back
                    } else {
                        &mut self.history.forward
                    };
                    History::push(opposite, location);
                }
            }
            Err(err) => self.status = format!("History: {err}"),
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
