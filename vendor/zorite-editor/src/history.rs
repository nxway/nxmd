//! Reversible, single-range edits. The live String owns one side of the edit.
//! Only neighboring entries need the current bytes to reconstruct a target.
//! An entry never references another editor, layout or revision.
use super::{EditorState, Snapshot, UNDO_LIMIT};
use std::collections::VecDeque;
use std::ops::Range;

pub(super) enum Entry {
    Whole(Snapshot),
    Local {
        selection: Range<usize>,
        reversed: bool,
        splice: Box<Splice>,
    },
}

pub(super) struct Splice {
    at: usize,
    remove: usize,
    // Remaining original bytes in source order. A coalesced Backspace run
    // prepends whole UTF-8 ranges without copying the growing prefix per key.
    put: VecDeque<u8>,
}

impl Splice {
    fn extend(&mut self, source: &str, range: &Range<usize>, added: usize) -> bool {
        if range.is_empty() && range.start == self.at + self.remove && self.put.is_empty() {
            self.remove += added;
        } else if added == 0 && self.remove == 0 && range.start == self.at {
            self.put.extend(source[range.clone()].bytes());
        } else if added == 0 && self.remove == 0 && range.end == self.at {
            for b in source[range.clone()].bytes().rev() {
                self.put.push_front(b);
            }
            self.at = range.start;
        } else {
            return false;
        }
        true
    }

    fn replacement(&mut self) -> &str {
        std::str::from_utf8(self.put.make_contiguous()).expect("complete source ranges")
    }

    fn range(&self) -> Range<usize> {
        self.at..self.at + self.remove
    }
}

impl Entry {
    fn materialize(&mut self, source: &str) {
        if let Self::Local {
            selection,
            reversed,
            splice,
        } = self
        {
            let mut content = source.to_owned();
            content.replace_range(splice.range(), splice.replacement());
            content.shrink_to_fit();
            *self = Self::Whole(Snapshot {
                content,
                selection: selection.clone(),
                reversed: *reversed,
            });
        }
    }

    /// Exchange bytes and the full *current* selection, even if the user
    /// moved it between the edit and this Undo or Redo.
    pub(super) fn exchange(&mut self, editor: &mut EditorState) {
        let (selection, reversed) = match self {
            Self::Whole(s) => {
                std::mem::swap(&mut s.content, &mut editor.content);
                // A just-deleted document can leave spare capacity far larger
                // than the outgoing bytes. Do not retain it in history.
                s.content.shrink_to_fit();
                (&mut s.selection, &mut s.reversed)
            }
            Self::Local {
                selection,
                reversed,
                splice,
            } => {
                let range = splice.range();
                let outgoing = VecDeque::from(editor.content.as_bytes()[range.clone()].to_vec());
                editor.content.replace_range(range, splice.replacement());
                splice.remove = splice.put.len();
                splice.put = outgoing;
                (selection, reversed)
            }
        };
        let target = std::mem::replace(selection, editor.selected_range.clone());
        let direction = std::mem::replace(reversed, editor.selection_reversed);
        editor.after_restore(target, direction);
    }
}

impl EditorState {
    // Builder reuse and commands on provisional IME text can change the
    // displayed source outside the committed edit stream. Rejoin the original
    // bytes in either direction before deeper relative entries are reached.
    pub(super) fn materialize_neighbors(&mut self) {
        let source = self
            .composition
            .as_ref()
            .map_or(&self.content, |c| &c.before.content);
        for stack in [&mut self.undo_stack, &mut self.redo_stack] {
            if let Some(entry) = stack.last_mut() {
                entry.materialize(source);
            }
        }
    }

    pub(super) fn remember(
        &mut self,
        range: &Range<usize>,
        added: usize,
        keep_selection: bool,
        coalesce: bool,
    ) {
        if self.composition.is_some() {
            self.materialize_neighbors();
        }
        if coalesce {
            let previous = self.undo_stack.last_mut().expect("coalesced edit");
            if let Entry::Local { splice, .. } = previous
                && !splice.extend(&self.content, range, added)
            {
                // Arbitrary disjoint deletes can share an Undo step. Freeze
                // the step's original bytes once instead of growing a log.
                previous.materialize(&self.content);
            }
            return;
        }
        let (selection, reversed) = if keep_selection {
            (self.selected_range.clone(), self.selection_reversed)
        } else {
            (self.selected_range.end..self.selected_range.end, false)
        };
        // A whole transaction is cheaper for tiny strings. Exchange entire
        // strings for bulk replacements to avoid retaining two large sides.
        let whole = self.composition.is_some()
            || self.content.len() - range.len() <= size_of::<Splice>()
            || (range.len().max(added) >= 64 * 1024
                && range.len().max(added) >= self.content.len() / 2);
        let entry = if whole {
            Entry::Whole(Snapshot {
                content: self.content.clone(),
                selection,
                reversed,
            })
        } else {
            Entry::Local {
                selection,
                reversed,
                splice: Box::new(Splice {
                    at: range.start,
                    remove: added,
                    put: VecDeque::from(self.content.as_bytes()[range.clone()].to_vec()),
                }),
            }
        };
        if self.undo_stack.len() == UNDO_LIMIT {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(entry);
        self.redo_stack.clear();
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
fn heap_bytes(e: &EditorState) -> usize {
    let slots = (e.undo_stack.capacity() + e.redo_stack.capacity()) * size_of::<Entry>();
    slots
        + e.undo_stack
            .iter()
            .chain(&e.redo_stack)
            .map(|entry| match entry {
                Entry::Whole(saved) => saved.content.capacity(),
                Entry::Local { splice, .. } => size_of::<Splice>() + splice.put.capacity(),
            })
            .sum::<usize>()
}
