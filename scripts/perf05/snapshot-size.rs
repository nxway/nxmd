fn history_bytes(e: &EditorState) -> usize {
    let slots = (e.undo_stack.capacity() + e.redo_stack.capacity()) * size_of::<Snapshot>();
    slots
        + e.undo_stack
            .iter()
            .chain(&e.redo_stack)
            .map(|s| s.content.capacity())
            .sum::<usize>()
}
