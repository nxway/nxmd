//! Exercise geometry through actual GPUI measure/prepaint/paint and input methods.
use super::*;
use gpui::AppContext as _;

fn paint<V: Render>(view: gpui::WindowHandle<V>, cx: &mut gpui::TestAppContext) {
    cx.update_window(view.into(), |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
}

fn press(point: Point<Pixels>) -> MouseDownEvent {
    MouseDownEvent {
        button: MouseButton::Left,
        position: point,
        click_count: 1,
        first_mouse: false,
        modifiers: Default::default(),
    }
}

#[gpui::test]
fn native_hit_test_waits_for_painted_source(cx: &mut gpui::TestAppContext) {
    let source = "**Ж**\r\n東京\ne\u{301} 👩‍💻";
    let view = cx.open_window(size(px(320.), px(240.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e
    });
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let at = e
            .bounds_for_offset(source.find('東').unwrap())
            .unwrap()
            .origin;
        assert!(e.character_index_for_point(at, w, cx).is_some());
        e.replace_range(0..6, "新", cx);
        assert_eq!(e.character_index_for_point(at, w, cx), None);
        e.right(&Right, w, cx);
        assert_eq!(e.cursor_offset(), "新\r\n".len());
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), source);
        assert_eq!(e.character_index_for_point(at, w, cx), None);
        e.redo(&Redo, w, cx);
        let cursor = e.cursor_offset();
        e.on_mouse_down(&press(at), w, cx);
        assert_eq!(e.cursor_offset(), cursor);
        e.undo(&Undo, w, cx);
    })
    .unwrap();
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let pos = source.find('東').unwrap();
        let at = e.bounds_for_offset(pos).unwrap().origin;
        assert_eq!(
            e.character_index_for_point(at, w, cx),
            Some(e.offset_to_utf16(pos))
        );
    })
    .unwrap();
}

#[gpui::test]
fn image_readiness_repositions_pointer_and_selection_without_edit(cx: &mut gpui::TestAppContext) {
    let ready = std::rc::Rc::new(std::cell::RefCell::new(None));
    let source = "![picture](asset.png)\r\nЖ東京 word";
    let view = cx.open_window(size(px(360.), px(300.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        let ready = ready.clone();
        e.set_block_image_provider(move |_| ready.borrow().clone());
        e
    });
    paint(view, cx);
    let offset = source.find('東').unwrap();
    let old = view.update(cx, |e, w, cx| {
        let at = e.bounds_for_offset(offset).unwrap().origin;
        assert_eq!(e.character_index_for_point(at, w, cx), Some(e.offset_to_utf16(offset)));
        let svg = gpui::Image::from_bytes(gpui::ImageFormat::Svg,
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect width="100" height="100"/></svg>"#.to_vec());
        ready.replace(Some(svg.to_image_data(cx.svg_renderer()).unwrap()));
        let revision = e.content_gen;
        e.refresh_images(cx);
        assert_eq!(e.content_gen, revision);
        assert!(e.bounds_for_offset(offset).is_none());
        let selection = e.selected_range.clone();
        e.on_mouse_down(&press(at), w, cx);
        assert_eq!(e.selected_range, selection);
        at
    }).unwrap();
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let new = e.bounds_for_offset(offset).unwrap().origin;
        assert!(new.y > old.y + px(20.));
        e.on_mouse_down(&press(new), w, cx);
        assert_eq!(e.selected_range, offset..offset);
        assert_eq!(e.text(), source);
    })
    .unwrap();
}

#[gpui::test]
fn inherited_metrics_wrap_width_resize_and_scroll_republish(cx: &mut gpui::TestAppContext) {
    struct View {
        editor: Entity<EditorState>,
        scroll: ScrollHandle,
        width: Pixels,
        font_size: Pixels,
    }
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("viewport")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .child(
                    div()
                        .w(self.width)
                        .text_size(self.font_size)
                        .child(self.editor.clone()),
                )
        }
    }
    let line = "東京 one two three four five six seven eight nine ten eleven twelve";
    let view = cx.open_window(size(px(480.), px(200.)), |w, cx| {
        let scroll = ScrollHandle::new();
        let editor = cx.new(|cx| {
            EditorState::new(w, cx)
                .with_viewport_scroll(scroll.clone())
                .with_text(vec![line; 30].join("\r\n"))
        });
        View {
            editor,
            scroll,
            width: px(400.),
            font_size: px(14.),
        }
    });
    paint(view, cx);
    let wraps = view
        .update(cx, |v, w, cx| {
            let wraps = v.editor.read(cx).layout.wrap_rows[0];
            v.width = px(132.);
            v.font_size = px(22.);
            v.editor.update(cx, |e, cx| {
                e.refresh_layout(cx);
                assert_eq!(e.character_index_for_point(Point::default(), w, cx), None);
            });
            cx.notify();
            wraps
        })
        .unwrap();
    paint(view, cx);
    view.update(cx, |v, w, cx| {
        assert!(v.editor.read(cx).layout.wrap_rows[0] > wraps);
        assert_eq!(v.editor.read(cx).layout.font_size, px(22.));
        v.scroll.set_offset(point(px(0.), -px(60.)));
        v.editor.update(cx, |e, cx| {
            assert_eq!(e.character_index_for_point(Point::default(), w, cx), None)
        });
    })
    .unwrap();
    paint(view, cx);
    cx.simulate_window_resize(view.into(), size(px(360.), px(260.)));
    view.update(cx, |v, w, cx| {
        // Deliver the platform bounds observation before asking GPUI for another frame.
        w.bounds_changed(cx);
        assert_eq!(w.viewport_size(), size(px(360.), px(260.)));
        v.editor.update(cx, |e, cx| {
            assert_eq!(e.character_index_for_point(Point::default(), w, cx), None)
        });
    })
    .unwrap();
    paint(view, cx);
    view.update(cx, |v, w, cx| {
        v.editor.update(cx, |e, cx| {
            let pos = e.line_starts()[1];
            let at = e.bounds_for_offset(pos).unwrap().origin;
            assert_eq!(
                e.character_index_for_point(at, w, cx),
                Some(e.offset_to_utf16(pos))
            );
        });
    })
    .unwrap();
}

#[gpui::test]
fn scrolled_wrapped_table_uses_painted_cell_for_native_input(cx: &mut gpui::TestAppContext) {
    let source = "<!-- table:grid cols=240,90 -->\r\n| A | B |\n| --- | --- |\r\n| one | plain two three four five six seven |";
    let view = cx.open_window(size(px(240.), px(260.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e
    });
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let (zone, _) = e.layout.table_hover_zones[0];
        e.on_scroll_wheel(
            &gpui::ScrollEvent {
                position: zone.center(),
                delta: gpui::ScrollDelta::Pixels(point(-px(150.), px(0.))),
                ..Default::default()
            },
            w,
            cx,
        );
        assert!(e.table_scroll_x.values().any(|v| *v > 0.));
        assert_eq!(e.character_index_for_point(zone.center(), w, cx), None);
    })
    .unwrap();
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let pos = source.find("six").unwrap();
        let unit = e.offset_to_utf16(pos);
        let bounds = e.layout.last_bounds.unwrap();
        let caret = e.bounds_for_range(unit..unit, bounds, w, cx).unwrap();
        assert!(caret.top() > bounds.top() + e.layout.line_tops[3] + px(6.));
        assert!(caret.left() < bounds.right());
        assert_eq!(e.character_index_for_point(caret.origin, w, cx), Some(unit));
        e.on_mouse_down(&press(caret.origin), w, cx);
        assert_eq!(e.cursor_offset(), pos);
        TableMenuAction::DeleteColumn.apply(e, cx);
        assert!(e.text().is_char_boundary(e.cursor_offset()));
        assert!(e.character_index_for_point(caret.origin, w, cx).is_none());
        e.replace_text_in_range(None, "字", w, cx);
        assert!(e.text().contains('字'));
    })
    .unwrap();
}

#[gpui::test]
fn focused_reveal_and_preedit_withdraw_previous_mapping(cx: &mut gpui::TestAppContext) {
    let source = "start **Ж字** end";
    let view = cx.open_window(size(px(280.), px(160.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e.focus(w, cx);
        e
    });
    paint(view, cx);
    let bold = source.find('Ж').unwrap();
    view.update(cx, |e, w, cx| {
        let at = e.bounds_for_offset(bold).unwrap().origin;
        e.set_cursor(bold, cx);
        assert_eq!(e.character_index_for_point(at, w, cx), None);
        e.right(&Right, w, cx);
        assert_eq!(e.cursor_offset(), bold + "Ж".len());
    })
    .unwrap();
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let pos = e.cursor_offset();
        let at = e.bounds_for_offset(pos).unwrap().origin;
        assert_eq!(
            e.character_index_for_point(at, w, cx),
            Some(e.offset_to_utf16(pos))
        );
        e.replace_and_mark_text_in_range(None, "かな", None, w, cx);
        assert_eq!(e.committed_text(), source);
        assert_eq!(e.character_index_for_point(at, w, cx), None);
    })
    .unwrap();
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let at = e.bounds_for_offset(e.cursor_offset()).unwrap().origin;
        assert!(e.character_index_for_point(at, w, cx).is_some());
        assert!(e.cancel_composition());
        assert_eq!(e.character_index_for_point(at, w, cx), None);
        assert_eq!(e.text(), source);
    })
    .unwrap();
}

#[gpui::test]
fn fresh_bidi_geometry_drives_visual_arrows(cx: &mut gpui::TestAppContext) {
    let source = "אבגד הוזח טיכל מנסע פצקר שתאב";
    let view = cx.open_window(size(px(110.), px(220.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e.set_cursor("אב".len(), cx);
        e.focus(w, cx);
        e
    });
    paint(view, cx);
    let (start, before) = view
        .update(cx, |e, w, cx| {
            let start = e.cursor_offset();
            let before = e.bounds_for_offset(start).unwrap();
            assert!(e.row_span(0) > 1 && e.bidi_map(0).unwrap().base_rtl);
            e.right(&Right, w, cx);
            (start, before)
        })
        .unwrap();
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let neighbor = e.cursor_offset();
        let right = e.bounds_for_offset(neighbor).unwrap();
        assert!(right.left() > before.left() && right.top() == before.top());
        e.select_left(&SelectLeft, w, cx);
        assert_eq!(e.cursor_offset(), start);
        assert_eq!(e.selected_range, start.min(neighbor)..start.max(neighbor));
        assert_eq!(
            e.text()[e.selected_range.clone()].graphemes(true).count(),
            1
        );
    })
    .unwrap();
}

#[gpui::test]
fn before_paint_vertical_fallback_lands_on_whole_grapheme(cx: &mut gpui::TestAppContext) {
    let view = cx.open_window(size(px(400.), px(300.)), |w, cx| {
        EditorState::new(w, cx).with_text("before\r\ne\u{301} suffix")
    });
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        e.set_cursor(0, cx);
        e.replace_text_in_range(None, "X", w, cx);
        e.down(&Down, w, cx);
        assert_eq!(e.cursor_offset(), e.line_starts()[1]);
        e.right(&Right, w, cx);
        assert_eq!(&e.text()[e.line_starts()[1]..e.cursor_offset()], "e\u{301}");
    })
    .unwrap();
}

#[gpui::test]
fn rapid_drag_tracks_the_projection_still_on_screen(cx: &mut gpui::TestAppContext) {
    let source = "Привет **東京** café e\u{301} 👩🏽‍💻.\r\nnext";
    let view = cx.open_window(size(px(650.), px(200.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e.focus(w, cx);
        e
    });
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let end = source.find('\r').unwrap();
        let start = e.bounds_for_offset(0).unwrap().origin;
        let mid = e
            .bounds_for_offset(source.find('東').unwrap())
            .unwrap()
            .origin;
        let finish = e.bounds_for_offset(end).unwrap().origin;
        // The selection and its reveal intent change, but the pixels on screen
        // (including the collapsed bold delimiters) have not changed.
        e.select_to("При".len(), cx);
        e.on_mouse_down(&press(start), w, cx);
        for position in [mid, finish] {
            e.on_mouse_move(
                &MouseMoveEvent {
                    position,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
        }
        e.on_mouse_up(
            &MouseUpEvent {
                position: finish,
                button: MouseButton::Left,
                click_count: 1,
                modifiers: Default::default(),
            },
            w,
            cx,
        );
        assert_eq!(e.selected_range, 0..end);
        assert_eq!(&e.text()[e.selected_range.clone()], &source[..end]);
    })
    .unwrap();
}

#[gpui::test]
fn table_alignment_after_a_rewrite_uses_current_cell_ranges(cx: &mut gpui::TestAppContext) {
    let source = "| long first header | 東京 |\r\n| :-- | --: |\r\n| Ж | 2 |";
    let view = cx.open_window(size(px(480.), px(240.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e
    });
    paint(view, cx);
    view.update(cx, |e, _, cx| {
        let range = source.find("long first header").unwrap();
        e.replace_range(range..range + "long first header".len(), "A", cx);
        e.set_cursor(e.text().find('東').unwrap(), cx);
        assert_eq!(e.caret_table_align(), Some(CellAlign::Right));
        TableMenuAction::AlignCenter.apply(e, cx);
        assert_eq!(e.text(), "| A | 東京 |\r\n| :-- | :-: |\r\n| Ж | 2 |");
        assert_eq!(e.caret_table_align(), Some(CellAlign::Center));
    })
    .unwrap();
}

#[gpui::test]
fn desktop_blank_lines_color_and_insert_table(cx: &mut gpui::TestAppContext) {
    let source = "\r\nЖ東京\r\n\r\n<b>blue</b>🙂\n";
    let view = cx.open_window(size(px(400.), px(320.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e.focus(w, cx);
        e
    });
    paint(view, cx);
    view.update(cx, |_, w, _| {
        assert_eq!(
            w.painted_quads()
                .iter()
                .filter(|q| q.background.as_solid().is_some_and(|c| c.a == 0.035))
                .count(),
            1
        );
    })
    .unwrap();
    for reversed in [false, true] {
        view.update(cx, |e, _, cx| {
            e.selected_range = 0..source.len();
            e.selection_reversed = reversed;
            cx.notify();
        })
        .unwrap();
        paint(view, cx);
        view.update(cx, |e, w, _| {
            let count = w
                .painted_quads()
                .iter()
                .filter(|q| q.bounds.size.width.0 == 4. * w.scale_factor())
                .count();
            assert!(
                !w.painted_quads()
                    .iter()
                    .any(|q| q.background.as_solid().is_some_and(|c| c.a == 0.035))
            );
            assert_eq!(count, 4, "one marker per actual selected line ending");
            assert_eq!(&e.content[e.selected_range.clone()], source);
        })
        .unwrap();
    }
    view.update(cx, |e,w,cx| {
        e.color_selection(ColorKind::Text,Some(0x8e4ec6ff),cx);
        let colored = "\r\n<span style=\"color:#8e4ec6\">Ж東京</span>\r\n\r\n<span style=\"color:#8e4ec6\"><b>blue</b>🙂</span>\n";
        assert_eq!(e.text(),colored);
        assert!(e.selection_reversed);
        assert_eq!(e.undo_stack.len(),1);
        // A selected source range deliberately shows its markers. Inspect Live Preview after leaving it.
        e.set_cursor(0,cx);
    }).unwrap();
    paint(view, cx);
    view.update(cx, |e,w,cx| {
        assert_eq!(e.layout.wrapped[1].text.as_ref(), "Ж東京");
        assert_eq!(e.layout.wrapped[3].text.as_ref(), "<b>blue</b>🙂");
        let colored = e.text().to_owned();
        e.undo(&Undo,w,cx);
        assert_eq!(e.text(),source);
        e.redo(&Redo,w,cx);
        assert_eq!(e.text(),colored);
        e.selected_range = 0..colored.len();
        e.color_selection(ColorKind::Text,None,cx);
        assert_eq!(e.text(),source);
        e.set_cursor(0,cx);
        e.insert_table(cx);
        assert!(e.text().starts_with("| Column 1 | Column 2 |\r\n| --- | --- |\r\n|   |   |\r\nЖ"));
        assert!(e.caret_in_table());
        e.undo(&Undo,w,cx);
        assert_eq!(e.text(),source);
    }).unwrap();
}

#[gpui::test]
fn pointer_and_extended_selection_reclaim_the_same_byte_before_paint(cx: &mut gpui::TestAppContext) {
    let source = "alpha beta";
    let view = cx.open_window(size(px(320.), px(240.)), |w, cx| {
        let editor = EditorState::new(w, cx).with_text(source);
        editor.focus(w, cx);
        editor
    });
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        let at = e.bounds_for_offset(2).unwrap().origin;
        let revision = e.source_revision();
        assert!(e.place_source_caret(2, cx));
        let placed = e.selection_generation();
        e.on_mouse_down(&press(at), w, cx);
        assert!(e.has_source_caret_at(2));
        assert_ne!(e.selection_generation(), placed);

        let placed = e.selection_generation();
        e.select_right(&SelectRight, w, cx);
        assert_eq!(e.selected_range, 2..3);
        e.select_left(&SelectLeft, w, cx);
        assert!(e.has_source_caret_at(2));
        assert_ne!(e.selection_generation(), placed);
        assert_eq!(e.source_revision(), revision);
        assert_eq!(e.committed_text(), source);
    }).unwrap();
}

#[gpui::test]
fn appearance_reflows_live_rows_and_restores_inherited_defaults(cx: &mut gpui::TestAppContext) {
    let source = "# Title\r\nalpha one two three four five six seven eight nine ten\r\n\
        before\r\nafter\r\n\r\n- item\r\n```\r\n# literal\r\nsecond\r\n```\r\nend";
    let family = if cfg!(target_os = "windows") {
        "Consolas"
    } else {
        "DejaVu Sans Mono"
    };
    let view = cx.open_window(size(px(260.), px(900.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e.focus(w, cx);
        e.place_source_caret(source.find("after").unwrap() + 2, cx);
        e
    });
    let (events, _sub) = super::remediation_tests::count_durable_events(view, cx);
    paint(view, cx);
    let initial = view
        .update(cx, |e, w, cx| {
            let rows = e.row_layout();
            let initial = (
                rows,
                e.row_span(1),
                e.selection_generation(),
                e.source_revision(),
            );
            assert_eq!(e.line_h(2), e.layout.font_size * LINE_HEIGHT_RATIO);
            e.set_appearance(EditorAppearance::default(), cx);
            let at = e.bounds_for_offset(e.cursor()).unwrap().origin;
            e.set_appearance(
                EditorAppearance {
                    font_family: Some(family.into()),
                    font_size: Some(24.),
                    line_height: Some(2.),
                    paragraph_spacing: 13.,
                    heading_spacing: 27.,
                    ..Default::default()
                },
                cx,
            );
            assert!(e.row_layout().is_empty());
            assert!(e.character_index_for_point(at, w, cx).is_none());
            assert!(e.bounds_for_offset(e.cursor()).is_none());
            initial
        })
        .unwrap();
    paint(view, cx);
    view.update(cx, |e, w, cx| {
        assert_eq!(
            e.layout.paint_font.as_ref().unwrap().family.as_ref(),
            family
        );
        assert_eq!(e.layout.font_size, px(24.));
        assert_eq!(e.line_h(0), px(24.) * 1.8 * 2.);
        assert_eq!(e.line_h(1), px(48.));
        assert!(e.row_span(1) > initial.1);
        assert_eq!(e.line_h(7), px(48.));
        for (row, gap) in [
            (0, 27.),
            (1, 13.),
            (2, 13.),
            (3, 13.),
            (4, 0.),
            (5, 0.),
            (7, 0.),
        ] {
            let below = e.layout.line_tops[row] + e.line_h(row) * e.row_span(row) as f32;
            assert!((e.layout.line_tops[row + 1] - below - px(gap)).abs() < px(0.01));
        }
        let offset = source.find("after").unwrap() + 2;
        let caret = e.bounds_for_offset(offset).unwrap();
        assert_eq!(caret.size.height, px(48.));
        assert_eq!(
            e.character_index_for_point(caret.center(), w, cx),
            Some(e.offset_to_utf16(offset))
        );
        assert_eq!(e.selection_generation(), initial.2);
        assert_eq!(e.source_revision(), initial.3);
        assert_eq!(e.move_vertical(-1, w), source.find("before").unwrap() + 2);
        e.set_appearance(EditorAppearance::default(), cx);
    })
    .unwrap();
    paint(view, cx);
    view.update(cx, |e, _, _| {
        assert_eq!(e.row_layout(), initial.0);
        assert_eq!(e.row_span(1), initial.1);
        assert_eq!(e.selection_generation(), initial.2);
        assert_eq!(e.source_revision(), initial.3);
        assert_eq!(e.committed_text().as_bytes(), source.as_bytes());
        assert!(e.undo_stack.is_empty());
    })
    .unwrap();
    assert_eq!(events.get(), 0);
}

#[gpui::test]
fn appearance_preserves_dirty_selection_history_and_ime(cx: &mut gpui::TestAppContext) {
    let source = "\u{feff}**東京**\r\ne\u{301} end";
    let view = cx.open_window(size(px(360.), px(320.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e.focus(w, cx);
        e
    });
    let (events, _sub) = super::remediation_tests::count_durable_events(view, cx);
    view.update(cx, |e, w, cx| {
        e.replace_range(source.len()..source.len(), "!", cx);
        e.select_left(&SelectLeft, w, cx);
        let selected = e.selected_range.clone();
        let generation = e.selection_generation();
        e.set_appearance(
            EditorAppearance {
                paragraph_spacing: 20.,
                ..Default::default()
            },
            cx,
        );
        assert_eq!(e.selected_range, selected);
        assert_eq!(e.selection_generation(), generation);
        assert!(e.selection_reversed);
        e.replace_and_mark_text_in_range(None, "かな", Some(1..1), w, cx);
        let selection = e.selected_range.clone();
        let range = e.marked_range.clone();
        let rev = e.content_gen;
        e.set_appearance(
            EditorAppearance {
                font_size: Some(21.),
                line_height: Some(1.7),
                ..Default::default()
            },
            cx,
        );
        assert!(e.source_revision().is_none());
        assert_eq!(e.content_gen, rev);
        assert_eq!(e.marked_range, range);
        assert_eq!(e.selected_range, selection);
        assert_eq!(e.committed_text(), format!("{source}!"));
        assert_eq!(e.text(), format!("{source}かな"));
    })
    .unwrap();
    paint(view, cx);
    assert_eq!(events.get(), 1);
    view.update(cx, |e, w, cx| {
        let caret = e.bounds_for_offset(e.cursor()).unwrap();
        assert_eq!(caret.size.height, px(21.) * 1.7);
        assert!(e.cancel_composition());
        assert_eq!(e.text(), format!("{source}!"));
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), source);
        e.set_appearance(EditorAppearance::default(), cx);
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), format!("{source}!"));
    })
    .unwrap();
    assert_eq!(events.get(), 3);
}

#[gpui::test]
fn appearance_uses_painted_table_metrics_for_ime_hits_and_wrapped_navigation(
    cx: &mut gpui::TestAppContext,
) {
    let source = "<!-- table:grid cols=72,154 -->\r\n| Key | Notes |\n| --- | ---: |\r\n\
        | 東京 | **one** two three four five six seven eight nine ten eleven twelve |\nnext";
    let offset = source.find("eleven").unwrap() + 2;
    let view = cx.open_window(size(px(355.), px(900.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e.focus(w, cx);
        e.place_source_caret(offset, cx);
        e
    });
    let (events, _sub) = super::remediation_tests::count_durable_events(view, cx);
    for (size, ratio) in [(16., 1.45), (24., 2.2), (24., 1.2), (16., 1.45)] {
        view.update(cx, |e, _, cx| {
            e.set_appearance(
                EditorAppearance {
                    font_size: Some(size),
                    line_height: Some(ratio),
                    paragraph_spacing: 32.,
                    heading_spacing: 48.,
                    ..Default::default()
                },
                cx,
            );
        })
        .unwrap();
        paint(view, cx);
        paint(view, cx);
        view.update(cx, |e, w, cx| {
            let lh = px(size) * ratio;
            let unit = e.offset_to_utf16(offset);
            let bounds = e.layout.last_bounds.unwrap();
            let rect = e.bounds_for_range(unit..unit, bounds, w, cx).unwrap();
            let row = 3;
            assert_eq!(rect.size.height, lh);
            assert_eq!(e.layout.line_tops[row], e.layout.line_tops[1] + e.line_h(1));
            let dy = rect.top() - bounds.top() - e.layout.line_tops[row] - px(6.);
            assert!(dy >= lh && dy + lh <= e.line_h(row));
            assert_eq!(
                e.character_index_for_point(rect.center(), w, cx),
                Some(unit)
            );
            let prev = e.table_move_visual(-1, w).unwrap();
            assert!(prev < offset && e.accepts_source_offset(prev));
            let prev = e.offset_to_utf16(prev);
            let prev_rect = e.bounds_for_range(prev..prev, bounds, w, cx).unwrap();
            assert!((rect.top() - prev_rect.top() - lh).abs() < px(0.01));
            assert_eq!(e.cursor(), offset);
            assert_eq!(e.text().as_bytes(), source.as_bytes());
        })
        .unwrap();
    }
    assert_eq!(events.get(), 0);
}

#[gpui::test]
fn appearance_rejects_stale_bookmarks_and_offscreen_heights_without_scrolling(
    cx: &mut gpui::TestAppContext,
) {
    struct View {
        editor: Entity<EditorState>,
        scroll: ScrollHandle,
    }
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("document")
                .size_full()
                .track_scroll(&self.scroll)
                .overflow_y_scroll()
                .text_size(px(18.))
                .child(self.editor.clone())
        }
    }
    let source = "alpha **beta** 東京\r\n".repeat(220);
    let view = cx.open_window(size(px(420.), px(245.)), |w, cx| {
        let scroll = ScrollHandle::new();
        let editor = cx.new(|cx| {
            let mut e = EditorState::new(w, cx)
                .with_viewport_scroll(scroll.clone())
                .with_text(&source);
            e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
            e.focus(w, cx);
            e.place_source_caret(e.line_starts()[5], cx);
            e.set_scroll_compensator(|_, _, _| panic!("reflow treated as a late image"));
            e
        });
        View { editor, scroll }
    });
    paint(view, cx);
    let scroll = view.update(cx, |v, _, _| v.scroll.clone()).unwrap();
    scroll.set_offset(point(px(0.), -px(44.)));
    paint(view, cx);
    let saved = view
        .update(cx, |v, _, cx| v.editor.read(cx).view_anchor().unwrap())
        .unwrap();
    let before = scroll.offset();
    for appearance in [
        EditorAppearance {
            content_width: Some(900.),
            ..Default::default()
        },
        EditorAppearance {
            horizontal_padding: Some(24.),
            ..Default::default()
        },
        EditorAppearance {
            heading_spacing: 18.,
            ..Default::default()
        },
    ] {
        view.update(cx, |v, _, cx| {
            v.editor.update(cx, |e, cx| {
                e.set_appearance(appearance, cx);
                assert!(e.view_anchor().is_none());
            });
        })
        .unwrap();
        paint(view, cx);
        view.update(cx, |v, w, cx| {
            v.editor.update(cx, |e, cx| {
                let current = e.view_anchor().unwrap();
                assert_eq!((current.anchor, current.clip), (saved.anchor, saved.clip));
                assert_ne!(current.geometry, saved.geometry);
                assert!(!e.refine_view(saved, w, cx));
                assert_eq!(scroll.offset(), before);
            });
        })
        .unwrap();
    }
    view.update(cx, |v, _, cx| {
        v.editor.update(cx, |e, cx| {
            e.set_appearance(
                EditorAppearance {
                    line_height: Some(2.),
                    paragraph_spacing: 24.,
                    ..Default::default()
                },
                cx,
            );
        });
    })
    .unwrap();
    paint(view, cx);
    paint(view, cx);
    view.update(cx, |v, _, cx| {
        let e = v.editor.read(cx);
        assert_eq!(scroll.offset(), before);
        assert_eq!(e.line_h(180), px(36.));
        assert_eq!(e.layout.line_tops[180], px(180. * 60.));
        assert!(e.layout.wrapped[180].text.is_empty());
    })
    .unwrap();
    scroll.set_offset(point(px(0.), -px(180. * 60.)));
    paint(view, cx);
    view.update(cx, |v, w, cx| {
        v.editor.update(cx, |e, cx| {
            assert_eq!(e.layout.wrapped[180].text.as_ref(), "alpha beta 東京");
            let pos = e.line_starts()[180] + "alpha **be".len();
            let at = e.bounds_for_offset(pos).unwrap().center();
            assert_eq!(
                e.character_index_for_point(at, w, cx),
                Some(e.offset_to_utf16(pos))
            );
            e.set_appearance(EditorAppearance::default(), cx);
        });
    })
    .unwrap();
    scroll.set_offset(before);
    paint(view, cx);
    view.update(cx, |v, w, cx| {
        let e = v.editor.read(cx);
        assert!(e.view_matches(saved, w));
        assert_eq!(e.committed_text(), source);
    })
    .unwrap();
}
