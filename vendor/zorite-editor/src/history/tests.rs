// A legacy command can snapshot provisional bytes while composition still owns
// the committed source. Adjacent transactions must survive both source spaces.
use crate::*;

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

// Exercise the actual splice path in addition to the original tiny PERF-05 reproducer.
#[gpui::test]
fn relative_entries_survive_preedit_commands_and_builder_reuse(cx: &mut gpui::TestAppContext) {
    let source = "e\u{301}👩‍💻界".repeat(50);
    let view = cx.add_window(|w, cx| EditorState::new(w, cx).with_text(source.clone()));
    view.update(cx, |e, w, cx| {
        let n = source.len();
        e.replace_range(n..n, "!", cx);
        e.set_selected_range(n..n + 1);
        e.selection_reversed = true;
        e.replace_and_mark_text_in_range(None, "長い候補", Some(0..4), w, cx);
        e.bold(&Bold, w, cx);
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), format!("{source}!"));
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), format!("{source}長い候補"));
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), source);
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), format!("{source}長い候補"));
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), format!("{source}!"));

        e.set_text(source.clone(), cx);
        e.replace_range(n..n, "X", cx);
        e.replace_range(n..n + 1, "Y", cx);
        e.undo(&Undo, w, cx);
        let old = std::mem::replace(e, EditorState::new(w, cx));
        *e = old.with_text("Q");
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), format!("{source}Y"));
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), "Q");
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), source);
    })
    .unwrap();
}

#[gpui::test]
fn bounded_history_with_full_selection_exchange_and_branching(cx: &mut gpui::TestAppContext) {
    let view = cx.add_window(|w, cx| EditorState::new(w, cx));
    view.update(cx, |e, w, cx| {
        assert!(size_of::<history::Entry>() <= size_of::<Snapshot>());
        for size in [1, 64, 8192, 1024 * 1024] {
            let original = "A".repeat(size);
            e.set_text(original.clone(), cx);
            for i in 0..320 {
                e.replace_range(0..1, if i % 2 == 0 { "B" } else { "A" }, cx);
            }
            assert_eq!(e.undo_stack.len(), 256);
            let snapshot_bytes = 256 * (size_of::<Snapshot>() + size);
            let bytes = history::heap_bytes(e);
            if size >= 8192 {
                assert!(bytes <= snapshot_bytes / 10 && bytes <= 128 * 1024);
            }
            for i in 0..256 {
                e.set_selected_range(0..size);
                e.selection_reversed = i % 2 == 0;
                e.undo(&Undo, w, cx);
                assert_eq!(&e.text()[..1], if i % 2 == 0 { "B" } else { "A" });
            }
            assert_eq!(e.text(), original);
            assert!(e.undo_stack.is_empty());
            for i in (0..256).rev() {
                e.redo(&Redo, w, cx);
                assert_eq!(e.selected_range, 0..size);
                assert_eq!(e.selection_reversed, i % 2 == 0);
            }
            assert_eq!(e.text(), original);
            e.undo(&Undo, w, cx);
            e.replace_range(0..1, "枝", cx);
            assert!(e.redo_stack.is_empty());
        }
    })
    .unwrap();
}

#[gpui::test]
fn coalesced_unicode_edits_are_reversible_in_source_order(cx: &mut gpui::TestAppContext) {
    let grapheme = format!("e{}", "\u{301}".repeat(8192));
    let source = format!("{}abc界א{}\r\n", "prefix".repeat(42), grapheme);
    let view = cx.add_window(|w, cx| EditorState::new(w, cx).with_text(source.clone()));
    view.update(cx, |e, w, cx| {
        let start = source.find("界").unwrap();
        let mut insert = |e: &mut EditorState, s: &str| {
            e.commit_replacement(
                e.cursor()..e.cursor(),
                s,
                CommitPolicy::NativeInput,
                |_, end| end,
                cx,
            );
        };
        for s in [&*grapheme, "א", "👩‍💻"] {
            insert(e, s);
        }
        assert_eq!(e.undo_stack.len(), 1);
        let after = e.text().to_owned();
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), source);
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), after);
        e.undo(&Undo, w, cx);
        for disjoint in [false, true] {
            // Alternating forward and backward deletion bounded by UTF-8 bytes.
            let mut mirror = source.clone();
            for r in [
                start..start + 3,
                start - 1..start,
                start - 1..start + 1,
                start - 2..start - 1,
            ] {
                mirror.replace_range(r.clone(), "");
                e.commit_replacement(r, "", CommitPolicy::NativeInput, |_, end| end, cx);
            }
            if disjoint {
                mirror.replace_range(0..1, "");
                e.commit_replacement(0..1, "", CommitPolicy::NativeInput, |_, end| end, cx);
            }
            assert_eq!(e.text(), mirror);
            assert_eq!(e.undo_stack.len(), 1);
            e.undo(&Undo, w, cx);
            assert_eq!(e.text(), source);
            e.redo(&Redo, w, cx);
            assert_eq!(e.text(), mirror);
            e.undo(&Undo, w, cx);
        }
    })
    .unwrap();
}

#[gpui::test]
fn bulk_and_threshold_crossing_edits_restore_exact_bytes(cx: &mut gpui::TestAppContext) {
    let source = "0123456789abcdef".repeat(8192);
    let view = cx.add_window(|w, cx| EditorState::new(w, cx).with_text(source.clone()));
    view.update(cx, |e, w, cx| {
        let mut states = vec![source.clone()];
        for i in 0..8 {
            let width = source.len() / 2 - (i % 2);
            let start = if i % 2 == 0 { 0 } else { source.len() - width };
            let text = if i % 4 < 2 { "x" } else { "y" }.repeat(width);
            let mut mirror = states.last().unwrap().clone();
            mirror.replace_range(start..start + width, &text);
            e.replace_range(start..start + width, &text, cx);
            assert_eq!(e.text(), mirror);
            states.push(mirror);
        }
        for state in states.iter().rev().skip(1) {
            e.undo(&Undo, w, cx);
            assert_eq!(e.text(), state);
        }
        for state in &states[1..] {
            e.redo(&Redo, w, cx);
            assert_eq!(e.text(), state);
        }
        // Shrinking a document must not strand its large allocation in Redo.
        e.set_text(source.clone(), cx);
        e.replace_range(0..source.len(), "small", cx);
        e.undo(&Undo, w, cx);
        assert!(history::heap_bytes(e) < 4096);
        e.set_text("reset", cx);
        assert!(e.undo_stack.is_empty() && e.redo_stack.is_empty());
    })
    .unwrap();
}
