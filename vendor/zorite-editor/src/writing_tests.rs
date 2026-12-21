//! Exercise the actual editor commands and painted hit geometry together.
use super::*;
use gpui::AppContext as _;

fn paint<V: Render>(view: gpui::WindowHandle<V>, cx: &mut gpui::TestAppContext) {
    cx.update_window(view.into(), |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
}

fn document(cx: &mut gpui::TestAppContext, text: &str) -> gpui::WindowHandle<EditorState> {
    let source = text.to_string();
    let view = cx.open_window(size(px(360.), px(350.)), |w, cx| {
        let mut editor = EditorState::new(w, cx)
            .with_source_navigation()
            .with_text(source);
        editor.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        editor.focus(w, cx);
        editor
    });
    paint(view, cx);
    view
}

#[gpui::test]
fn directional_multiline_indent_is_one_edit_and_preserves_every_ordinal(
    cx: &mut gpui::TestAppContext,
) {
    let source = "intro\n009) **日本**\r\n\r\n    * [X] café\n    hanging\r\n55) unrelated";
    let view = document(cx, source);
    let (events, _sub) = super::remediation_tests::count_durable_events(view, cx);
    let start = source.find("009").unwrap();
    let end = source.find("55").unwrap();
    let indented =
        "intro\n    009) **日本**\r\n\r\n        * [X] café\n        hanging\r\n55) unrelated";
    view.update(cx, |e, w, cx| {
        e.move_to(end, cx);
        e.select_to(start, cx);
        e.indent(&Indent, w, cx);
        assert!(e.selection_reversed);
        assert_eq!(e.selected_range, start..end + 12);
        assert_eq!(e.text(), indented);
        assert_eq!(e.undo_stack.len(), 1);
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), source);
        assert_eq!(e.selected_range, start..end);
        assert!(e.selection_reversed);
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), indented);
        assert_eq!(e.selected_range, start..end + 12);
        assert!(e.selection_reversed);
        e.outdent(&Outdent, w, cx);
        assert_eq!(e.text(), source);
        assert_eq!(e.selected_range, start..end);
        assert!(e.selection_reversed);
    })
    .unwrap();
    assert_eq!(events.get(), 4);
}

#[gpui::test]
fn collapsed_list_indent_keeps_children_continuations_and_unicode_caret(
    cx: &mut gpui::TestAppContext,
) {
    let source = "01. root\r\n  + café👩🏽‍💻\r\n     hanging\n\n    - [x] nested\n  + sibling";
    let view = document(cx, source);
    view.update(cx, |e, w, cx| {
        let at = source.find('👩').unwrap();
        e.set_cursor(at, cx);
        e.indent(&Indent, w, cx);
        assert_eq!(
            e.text(),
            "01. root\r\n      + café👩🏽‍💻\r\n         hanging\n\n        - [x] nested\n  + sibling"
        );
        assert_eq!(e.cursor_offset(), at + 4);
        e.outdent(&Outdent, w, cx);
        assert_eq!(e.text(), source);
        e.outdent(&Outdent, w, cx);
        assert_eq!(
            e.text(),
            "01. root\r\n+ café👩🏽‍💻\r\n   hanging\n\n  - [x] nested\n  + sibling"
        );
        assert_eq!(e.cursor_offset(), at - 2);
        e.set_cursor(0, cx);
        e.outdent(&Outdent, w, cx);
        assert_eq!(e.undo_stack.len(), 3);
    })
    .unwrap();
}

#[gpui::test]
fn breaks_indent_and_ime_share_one_committed_history(cx: &mut gpui::TestAppContext) {
    let source = "Note\r\n- [x] café";
    let view = document(cx, source);
    view.update(cx, |e, w, cx| {
        e.doc_end(&DocEnd, w, cx);
        e.newline(&Newline, w, cx);
        assert_eq!(e.text(), format!("{source}\r\n- [ ] "));
        e.indent(&Indent, w, cx);
        let committed = format!("{source}\r\n    - [ ] ");
        assert_eq!(e.text(), committed);
        e.replace_and_mark_text_in_range(None, "にほん", None, w, cx);
        e.newline(&Newline, w, cx);
        e.hard_break(&HardBreak, w, cx);
        e.outdent(&Outdent, w, cx);
        assert_eq!(e.committed_text(), committed);
        assert_eq!(e.text(), format!("{committed}にほん"));
        assert_eq!(e.undo_stack.len(), 2);
        e.replace_text_in_range(None, "日本", w, cx);
        e.outdent(&Outdent, w, cx);
        e.hard_break(&HardBreak, w, cx);
        e.replace_text_in_range(None, "語", w, cx);
        assert_eq!(e.text(), format!("{source}\r\n- [ ] 日本  \r\n      語"));
        e.newline(&Newline, w, cx);
        assert!(e.text().ends_with("語\r\n- [ ] "));
        e.newline(&Newline, w, cx);
        assert!(e.text().ends_with("語\r\n"));
        e.undo(&Undo, w, cx);
        assert!(e.text().ends_with("語\r\n- [ ] "));
    })
    .unwrap();
}

fn press(position: Point<Pixels>, click_count: usize) -> MouseDownEvent {
    MouseDownEvent {
        button: MouseButton::Left,
        position,
        click_count,
        first_mouse: false,
        modifiers: Default::default(),
    }
}

fn release(position: Point<Pixels>) -> MouseUpEvent {
    MouseUpEvent {
        button: MouseButton::Left,
        position,
        click_count: 1,
        modifiers: Default::default(),
    }
}

#[gpui::test]
fn projected_marker_uses_source_digits_even_after_reveal(cx: &mut gpui::TestAppContext) {
    let source = "  7) first\n  0009) **second**\r\nend";
    let view = document(cx, source);
    let marker = view
        .update(cx, |e, w, cx| {
            let width = e
                .layout
                .marker_indents
                .iter()
                .find(|(i, _)| *i == 1)
                .unwrap()
                .1;
            let y = e.layout.last_bounds.unwrap().top() + e.layout.line_tops[1] + e.line_h(1) / 2.;
            let left = e.layout.last_bounds.unwrap().left();
            let marker = point(left + width + px(2.), y);
            let at = source.find("0009").unwrap();
            assert_eq!(e.index_for_mouse_position(point(left, y)), at - 2);
            assert_eq!(
                e.index_for_mouse_position(point(left + width / 2., y)),
                at - 1
            );
            e.on_mouse_down(&press(marker, 1), w, cx);
            e.on_mouse_up(&release(marker), w, cx);
            assert_eq!(e.cursor_offset(), at);
            marker
        })
        .unwrap();
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        assert!(e.layout.wrapped[1].text.starts_with("  0009) "));
        e.on_mouse_down(&press(marker, 2), w, cx);
        assert_eq!(&e.text()[e.selected_range.clone()], "0009)");
        e.on_mouse_down(&press(marker, 3), w, cx);
        assert_eq!(
            &e.text()[e.selected_range.clone()],
            "  0009) **second**\r\n"
        );
        e.set_clipboard_writer(std::rc::Rc::new(|text, cx| {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_owned()));
        }));
        e.copy(&Copy, w, cx);
        e.doc_end(&DocEnd, w, cx);
        e.newline(&Newline, w, cx);
        e.paste(&Paste, w, cx);
        assert_eq!(e.text(), format!("{source}\r\n  0009) **second**\r\n"));
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), format!("{source}\r\n"));
    })
    .unwrap();
}

#[gpui::test]
fn dragging_checkbox_selects_and_a_click_toggles_exactly_once(cx: &mut gpui::TestAppContext) {
    let source = "a\n- [X] café\r\n**next**";
    let view = document(cx, source);
    view.update(cx, |e, w, cx| {
        let check = e.layout.checkbox_rects[0].1.center();
        let end = e.bounds_for_offset(e.line_end(1)).unwrap().center();
        e.on_mouse_down(&press(check, 1), w, cx);
        assert_eq!(e.text(), source);
        e.on_mouse_up(&release(end), w, cx);
        assert_eq!(&e.text()[e.selected_range.clone()], "- [X] café");
        assert!(e.undo_stack.is_empty());
    })
    .unwrap();
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let check = e.layout.checkbox_rects[0].1.center();
        e.on_mouse_down(&press(check, 1), w, cx);
        e.on_mouse_up(&release(check), w, cx);
        assert_eq!(e.text(), "a\n- [ ] café\r\n**next**");
        assert_eq!(&e.text()[e.selected_range.clone()], "- [ ] café");
        assert_eq!(e.undo_stack.len(), 1);
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), source);
    })
    .unwrap();
}

#[gpui::test]
fn focused_resize_keeps_only_an_already_visible_caret(cx: &mut gpui::TestAppContext) {
    struct View {
        editor: Entity<EditorState>,
        scroll: ScrollHandle,
    }
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("test-viewport")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .child(self.editor.clone())
        }
    }
    let source = (0..100)
        .map(|i| format!("Q{i} Ridge survey waypoint"))
        .collect::<Vec<_>>()
        .join("\r\n");
    let offset = source.find("Q60").unwrap();
    let view = cx.open_window(size(px(540.), px(320.)), |w, cx| {
        let scroll = ScrollHandle::new();
        let editor = cx.new(|cx| {
            let mut editor = EditorState::new(w, cx)
                .with_viewport_scroll(scroll.clone())
                .with_text(&source);
            editor.set_markdown_style(markdown_syntax::tests::test_style(), cx);
            editor.focus(w, cx);
            editor.set_cursor(offset, cx);
            editor
        });
        View { editor, scroll }
    });
    for _ in 0..3 {
        paint(view, cx);
    }
    let inspect = |cx: &mut gpui::TestAppContext, visible: bool| {
        view.update(cx, |v, _, cx| {
            let e = v.editor.read(cx);
            let viewport = v.scroll.bounds();
            let caret = e.caret_screen_bounds().unwrap();
            assert_eq!(
                visible,
                caret.top() >= viewport.top() - px(0.5)
                    && caret.bottom() <= viewport.bottom() + px(0.5)
            );
            assert_eq!(e.cursor_offset(), offset);
            assert!(e.undo_stack.is_empty());
            assert_eq!(e.text(), source);
            (v.scroll.offset(), e.selection_generation())
        })
        .unwrap()
    };
    let before = inspect(cx, true);
    let resize = |cx: &mut gpui::TestAppContext, height: f32, wheel: bool| {
        cx.simulate_window_resize(view.into(), size(px(500.), px(height)));
        view.update(cx, |v, w, cx| {
            w.bounds_changed(cx);
            if wheel {
                v.scroll.set_offset(point(px(0.), -px(100.)));
            }
        })
        .unwrap();
        for _ in 0..3 {
            paint(view, cx);
        }
    };
    resize(cx, 210., false);
    let after = inspect(cx, true);
    assert_eq!(before.1, after.1);
    assert!(after.0.y < before.0.y);
    resize(cx, 170., true);
    let scrolled = inspect(cx, false);
    assert_eq!(scrolled.0.y, -px(100.));
    resize(cx, 150., false);
    assert_eq!(inspect(cx, false), scrolled);
}

#[gpui::test]
fn wrapped_body_moves_one_visual_band_and_preserves_heading_gap(cx: &mut gpui::TestAppContext) {
    let source = format!(
        "# Field notes\r\n- {}\r\n\r\nEnd",
        "Japanese 日本語 walking route ".repeat(9)
    );
    let view = document(cx, &source);
    view.update(cx, |e, _, cx| {
        assert!(e.starts_with_heading());
        e.set_appearance(
            EditorAppearance {
                line_height: Some(1.63),
                heading_spacing: 13.,
                ..Default::default()
            },
            cx,
        );
        e.set_cursor(e.line_starts()[1] + 2, cx);
    })
    .unwrap();
    paint(view, cx);
    let count = view
        .update(cx, |e, _, _| {
            assert_eq!(e.layout.line_tops[0], px(0.));
            assert_eq!(e.layout.line_tops[1], e.line_h(0) + px(13.));
            e.row_span(1)
        })
        .unwrap();
    assert!(count >= 3);
    for expected in [1, 2, 1, 0] {
        view.update(cx, |e, w, cx| {
            let at = e.cursor_offset();
            let band = |e: &EditorState| {
                let top = e.layout.last_bounds.unwrap().top() + e.layout.line_tops[1];
                ((e.bounds_for_offset(e.cursor_offset()).unwrap().top() - top) / e.line_h(1))
                    .round() as usize
            };
            let before = band(e);
            if expected > before {
                e.down(&Down, w, cx)
            } else {
                e.up(&Up, w, cx)
            };
            assert_ne!(e.cursor_offset(), at);
            assert_eq!(e.row_col(e.cursor_offset()).0, 1);
            assert!(e.accepts_source_offset(e.cursor_offset()));
        })
        .unwrap();
        paint(view, cx);
        view.update(cx, |e, _, _| {
            let top = e.layout.last_bounds.unwrap().top() + e.layout.line_tops[1];
            let after = ((e.bounds_for_offset(e.cursor_offset()).unwrap().top() - top)
                / e.line_h(1))
            .round() as usize;
            assert_eq!(after, expected);
        })
        .unwrap();
    }
}

#[gpui::test]
fn syntax_selection_and_grapheme_delete_restore_original_endpoints(cx: &mut gpui::TestAppContext) {
    let source = "- **e\u{301}👩🏽‍💻**\r\n東京";
    let view = document(cx, source);
    view.update(cx, |e, w, cx| {
        let start = source.find('👩').unwrap();
        for (i, _) in "👩🏽‍💻".char_indices() {
            assert_eq!(e.grapheme_at_or_before(start + i), start);
        }
        let at = source.find('e').unwrap();
        e.set_cursor(at, cx);
        e.delete(&Delete, w, cx);
        assert_eq!(e.text(), "- **👩🏽‍💻**\r\n東京");
        e.undo(&Undo, w, cx);
        assert_eq!(e.cursor_offset(), at);
        e.select_right(&SelectRight, w, cx);
        e.select_right(&SelectRight, w, cx);
        assert_eq!(&e.text()[e.selected_range.clone()], "e\u{301}👩🏽‍💻");
        e.replace_text_in_range(None, "旅", w, cx);
        assert_eq!(e.text(), "- **旅**\r\n東京");
        e.undo(&Undo, w, cx);
        assert_eq!(&e.text()[e.selected_range.clone()], "e\u{301}👩🏽‍💻");
        e.select_home(&SelectHome, w, cx);
        assert_eq!(&e.text()[e.selected_range.clone()], "**");
        e.select_home(&SelectHome, w, cx);
        assert_eq!(&e.text()[e.selected_range.clone()], "- **");
        e.backspace(&Backspace, w, cx);
        assert_eq!(e.text(), "e\u{301}👩🏽‍💻**\r\n東京");
        e.undo(&Undo, w, cx);
        assert!(e.selection_reversed);
        assert_eq!(e.selected_range, 0..4);
        assert_eq!(e.text(), source);
    })
    .unwrap();
}

#[gpui::test]
fn code_and_multiblock_clipboard_stay_literal(cx: &mut gpui::TestAppContext) {
    let source = "```text\n- literal\n```\r\n\n| key |\n| --- |\n| last |";
    let view = document(cx, source);
    view.update(cx, |e, w, cx| {
        e.set_cursor(e.line_end(1), cx);
        e.home(&Home, w, cx);
        assert_eq!(e.cursor_offset(), e.line_starts()[1]);
        e.end(&End, w, cx);
        e.indent(&Indent, w, cx);
        assert_eq!(e.line_str(1), "- literal    ");
        e.hard_break(&HardBreak, w, cx);
        assert_eq!(e.line_str(2), "");
        e.undo(&Undo, w, cx);
        e.undo(&Undo, w, cx);
        e.select_all(&SelectAll, w, cx);
        let text = "009) 東京\r\n  + a$$b$$c | tokens\n";
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_owned()));
        e.paste(&Paste, w, cx);
        assert_eq!(e.text(), text);
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), source);
        assert_eq!(e.selected_range, 0..source.len());
    })
    .unwrap();
}

#[gpui::test]
fn narrow_task_keeps_typing_room_and_the_pointer_cannot_split_emoji(cx: &mut gpui::TestAppContext) {
    let source = "intro\n                                + [ ] 👩🏽‍💻 route\r\nfinish";
    let view = document(cx, source);
    view.update(cx, |e, _, cx| {
        e.set_cursor(source.find('👩').unwrap(), cx);
    })
    .unwrap();
    cx.simulate_window_resize(view.into(), size(px(140.), px(320.)));
    cx.update_window(view.into(), |_, w, cx| w.bounds_changed(cx)).unwrap();
    paint(view, cx);
    view.update(cx, |e, _, _| {
        let bounds = e.layout.last_bounds.unwrap();
        let row = 1;
        let y = bounds.top() + e.layout.line_tops[row] + e.line_h(row) / 2.;
        let room = bounds.size.width - e.line_inset(row);
        assert!(room >= e.layout.font_size * 2. - px(0.1));
        assert!(e.bounds_for_offset(e.cursor_offset()).unwrap().left() < bounds.right());
        for x in 0..140 {
            let at = e.index_for_mouse_position(point(bounds.left() + px(x as f32), y));
            assert!(e.accepts_source_offset(at), "interior hit at {at}");
        }
        let below = point(bounds.left(), bounds.bottom() + px(20.));
        assert_eq!(e.index_for_mouse_position(below), source.len());
    })
    .unwrap();
}
