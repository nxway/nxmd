fn history_bytes(e: &EditorState) -> usize {
    let slots = (e.undo_stack.capacity() + e.redo_stack.capacity()) * size_of::<UndoEntry>();
    slots
        + e.undo_stack
            .iter()
            .chain(&e.redo_stack)
            .map(|entry| match &entry.bytes {
                HistoryBytes::Whole(s) => s.capacity(),
                HistoryBytes::Splices(edits) => {
                    edits.capacity() * size_of::<Inverse>()
                        + edits.iter().map(|edit| edit.put.capacity()).sum::<usize>()
                }
            })
            .sum::<usize>()
}
