// A legacy command can snapshot provisional bytes while composition still owns
// the committed source. Adjacent transactions must survive both source spaces.
use super::*;

#[gpui::test]
fn perf05_format_while_composing(cx: &mut gpui::TestAppContext) {
    let v = cx.add_window(|w, cx| EditorState::new(w, cx).with_text("OLD"));
    v.update(cx, |e, w, cx| {
        e.replace_range(3..3, "!", cx);
        e.set_selected_range(0..4);
        e.selection_reversed = true;
        e.replace_and_mark_text_in_range(None, "長い候補", Some(0..4), w, cx);
        assert_eq!(e.text(), "長い候補");
        assert_eq!(e.committed_text(), "OLD!");
        e.bold(&Bold, w, cx);
        assert_eq!(e.text(), "**長い候補**");
        assert_eq!(e.committed_text(), "OLD!");
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), "OLD!");
        assert_eq!(e.undo_stack.len(), 2);
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), "長い候補");
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), "OLD");
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), "長い候補");
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), "OLD!");
    })
    .unwrap();
}

#[gpui::test]
fn perf05_builder_after_undo(cx: &mut gpui::TestAppContext) {
    let v = cx.add_window(|w, cx| EditorState::new(w, cx).with_text("OLD"));
    v.update(cx, |e, w, cx| {
        e.replace_range(3..3, "!", cx);
        e.undo(&Undo, w, cx);
        let old = std::mem::replace(e, EditorState::new(w, cx));
        *e = old.with_text("Q");
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), "OLD!");
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), "Q");
    })
    .unwrap();
}
