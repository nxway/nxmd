use super::*;
use gpui::AppContext as _;
fn draw(v: gpui::WindowHandle<EditorState>, cx: &mut gpui::TestAppContext) {
    cx.update_window(v.into(), |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
}
fn editor(s: &str, width: f32, cx: &mut gpui::TestAppContext) -> gpui::WindowHandle<EditorState> {
    cx.open_window(size(px(width), px(720.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(s);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e.focus(w, cx);
        e
    })
}

#[gpui::test]
fn ragged_spanning_last_cell_fits(cx: &mut gpui::TestAppContext) {
    let word = "W".repeat(24);
    let prefix =
        format!("| A | B | C | D |\r\n| --- | --- | --- | --- |\r\n| a | b | {word} | d |\r\n");
    let control = format!("{prefix}| z | x |");
    let actual = format!("{prefix}| z | {word} |");
    let v = editor(&control, 1800., cx);
    draw(v, cx);
    let (widths, pad) = v
        .update(cx, |e, _, _| {
            let t = e.layout.table_rows[0].as_ref().unwrap();
            (t.col_widths.to_vec(), t.pad)
        })
        .unwrap();
    let usable = widths.iter().map(|w| f32::from(*w)).sum::<f32>() + 2.;
    cx.simulate_window_resize(v.into(), size(px(usable + 2. * TABLE_GUTTER), px(720.)));
    v.update(cx, |e, _, cx| e.set_text(&actual, cx)).unwrap();
    draw(v, cx);
    v.update(cx,|e,w,_|{
            let rows=&e.layout.table_rows;let last=rows[3].as_ref().unwrap();
            assert_eq!(last.cell_ranges.len(),2,"recognized short body row");
            for t in rows.iter().flatten().filter(|t|!t.is_separator){
                for (i,c) in t.projected.iter().enumerate(){
                    let ink=w.text_system().shape_line(c.text.clone(),e.layout.font_size,&c.runs,None).width();
                    let span=cell_span_width(&widths,t.projected.len(),i);
                    assert!(ink+pad*2.<=span+px(0.01),"control allocation must fit every actual cell including both insets: {ink:?}, {span:?}");
                }
            }
            let published:f32=last.col_widths.iter().map(|w|f32::from(*w)).sum();
            eprintln!("RAGGED usable={usable} feasible={widths:?} pad={pad:?} published={:?} sum={published} thumbs={}",last.col_widths,e.layout.table_thumbs.len());
            assert!(published<=usable+0.01 && e.layout.table_thumbs.is_empty(),"avoidable overflow, with feasible allocation proven above");
        }).unwrap();
}

#[gpui::test]
fn unicode_mixed_reflow_keyboard_hit_and_undo(cx: &mut gpui::TestAppContext) {
    let s = "text\n\n| Key | Count | Notes |\r\n| --- | ---: | :--- |\r\n| Жим | 99 | small wide words repeat across lines 東京 e\u{301} end |\n| 中文 | 42 | second |";
    let v = editor(s, 465., cx);
    let (events, _sub) = super::remediation_tests::count_durable_events(v, cx);
    let offset = s.find("東京").unwrap();
    for width in [360., 900., 410., 310., 600., 410.] {
        cx.simulate_window_resize(v.into(), size(px(width), px(720.)));
        draw(v, cx);
        v.update(cx, |e, w, _| {
            let t = e.layout.table_rows[4].as_ref().unwrap();
            let b = e.layout.last_bounds.unwrap();
            let start = e.line_starts()[4];
            let (x, y, cell, _) = table_caret_pos(
                t,
                offset - start,
                e.table_left(t, 4, &b),
                e.layout.font_size,
                e.layout.line_height,
                w,
            )
            .unwrap();
            assert_eq!(cell, 2);
            let hit = e
                .table_offset_at(point(x, b.top() + e.layout.line_tops[4] + px(7.) + y), w)
                .unwrap();
            assert_eq!(hit, offset);
            assert!(s.is_char_boundary(hit));
            assert_eq!(e.text().as_bytes(), s.as_bytes());
            assert!(e.undo_stack.is_empty());
        })
        .unwrap();
    }
    assert_eq!(events.get(), 0);
    v.update(cx, |e, w, cx| {
        e.place_source_caret(offset, cx);
        e.indent(&Indent, w, cx);
        assert_eq!(e.cursor_offset(), s.find("中文").unwrap());
        e.outdent(&Outdent, w, cx);
        assert_eq!(e.cursor_offset(), s.find("small").unwrap());
        e.selected_range = offset..(offset + "東京".len());
        let got = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let out = got.clone();
        e.set_clipboard_writer(std::rc::Rc::new(move |t, _| {
            *out.borrow_mut() = t.to_owned()
        }));
        e.copy(&Copy, w, cx);
        assert_eq!(&*got.borrow(), "東京");
        e.replace_text_in_range(None, "🧩", w, cx);
        assert_eq!(e.text(), s.replace("東京", "🧩"));
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), s);
        e.redo(&Redo, w, cx);
    })
    .unwrap();
    draw(v, cx);
    assert_eq!(events.get(), 3);
}
#[gpui::test]
fn rtl_divider_tracks_release(cx: &mut gpui::TestAppContext) {
    let s = "<!-- table:grid cols=160,140 -->\r\n| שם | פריט |\r\n| --- | --- |\r\n| שלום | 東京 |";
    let v = editor(s, 650., cx);
    draw(v, cx);
    let zone = v
        .update(cx, |e, _, _| e.layout.table_hover_zones[0].0.center())
        .unwrap();
    cx.update_window(v.into(), |_, w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::MouseMove(MouseMoveEvent {
                position: zone,
                pressed_button: None,
                modifiers: Default::default(),
            }),
            cx,
        );
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
    let (events, _sub) = super::remediation_tests::count_durable_events(v, cx);
    let (p, target) = v
        .update(cx, |e, w, cx| {
            let table = e.layout.table_rows[1].as_ref().unwrap();
            assert!(table.rtl && table.col_widths[0] == px(160.));
            let p = e
                .layout
                .table_col_resize_rects
                .iter()
                .find(|(_, row, col, _)| *row == 1 && *col == 0)
                .unwrap()
                .0
                .center();
            let target = p - point(px(40.), px(0.));
            e.on_mouse_down(
                &MouseDownEvent {
                    button: MouseButton::Left,
                    position: p,
                    click_count: 1,
                    first_mouse: false,
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
            assert!(e.horizontal_drag.is_some());
            e.on_mouse_move(
                &MouseMoveEvent {
                    position: p - point(px(8.), px(0.)),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
            e.on_mouse_up(
                &MouseUpEvent {
                    button: MouseButton::Left,
                    position: target,
                    click_count: 1,
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
            (p, target)
        })
        .unwrap();
    draw(v, cx);
    v.update(cx, |e, w, cx| {
        let t = e.layout.table_rows[1].as_ref().unwrap();
        let actual_x = e.table_left(t, 1, &e.layout.last_bounds.unwrap())
            + col_offset(&t.col_widths, t.projected.len(), 0, true);
        let actual = e.text().to_owned();
        eprintln!(
            "RTL grip_x={:?} release_x={:?} painted_x={actual_x:?} source_marker={:?}",
            p.x,
            target.x,
            actual.lines().next()
        );
        assert_eq!(events.get(), 1);
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), s);
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), actual);
        assert_eq!(
            actual,
            s.replace("160,140", "200,140"),
            "column zero is on the right, dragging its left edge left increases its width"
        );
        assert!((actual_x - target.x).abs() <= px(1.));
    })
    .unwrap();
}

#[gpui::test]
fn nested_spans_keep_wrapped_hits_and_authored_width(cx: &mut gpui::TestAppContext) {
    let source = "<!-- table:grid cols=64 -->\r\n| Id | B | C | D | E |\r\n| --- | --- | --- | --- | --- |\n| x | aa | bb | cc | abcdefghijklmnopqrst |\n| y | mix words from 東京 across columns with e\u{301} and more words here |\n| z | a | unit alpha beta 測試 long enough to wrap in narrow windows |\n| q | a | b | abcdefghijklmnopqrst |";
    let view = editor(source, 400., cx);
    let (changes, _sub) = super::remediation_tests::count_durable_events(view, cx);
    for width in [345., 860., 400., 280., 560., 345.] {
        cx.simulate_window_resize(view.into(), size(px(width), px(720.)));
        draw(view, cx);
        view.update(cx, |e, w, _| {
            assert_eq!(e.text().as_bytes(), source.as_bytes());
            assert!(e.undo_stack.is_empty());
            for (row, needle) in [(4, "東京"), (5, "測試"), (6, "defg")] {
                let t = e.layout.table_rows[row].as_ref().unwrap();
                assert_eq!(t.col_widths[0], px(64.));
                let b = e.layout.last_bounds.unwrap();
                let left = e.table_left(t, row, &b);
                let col = e.line_str(row).find(needle).unwrap();
                let (x, y, c, _) =
                    table_caret_pos(t, col, left, e.layout.font_size, e.layout.line_height, w)
                        .unwrap();
                assert_eq!(c, t.projected.len() - 1);
                let span = cell_span_width(&t.col_widths, t.projected.len(), c);
                let shaped = tables::shape_cell(
                    w,
                    &t.projected[c],
                    e.layout.font_size,
                    Some(span - t.pad * 2.),
                )
                .unwrap();
                if row == 4 && width == 400. {
                    assert!(!shaped.wrap_boundaries().is_empty());
                }
                assert_eq!(e.layout.table_thumbs.is_empty(), width >= 400.);
                if width >= 400. {
                    assert!(x >= left && x < b.right());
                    let hit = e.table_offset_at(
                        point(x, b.top() + e.layout.line_tops[row] + px(7.) + y),
                        w,
                    );
                    assert_eq!(hit, Some(e.line_starts()[row] + col));
                }
            }
        })
        .unwrap();
    }
    assert_eq!(changes.get(), 0);
}

#[gpui::test]
fn rtl_preview_inward_outward_and_floor(cx: &mut gpui::TestAppContext) {
    let s = "<!-- table:grid cols=160,140 -->\n| א | ב |\n| --- | --- |\n| א | כ |";
    for (dx, expected) in [(-40., 200.), (40., 120.), (150., 24.)] {
        let v = editor(s, 650., cx);
        draw(v, cx);
        let zone = v
            .update(cx, |e, _, _| e.layout.table_hover_zones[0].0.center())
            .unwrap();
        cx.update_window(v.into(), |_, w, cx| {
            w.dispatch_event(
                gpui::PlatformInput::MouseMove(MouseMoveEvent {
                    position: zone,
                    pressed_button: None,
                    modifiers: Default::default(),
                }),
                cx,
            );
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
        let (changes, _sub) = super::remediation_tests::count_durable_events(v, cx);
        let target = v
            .update(cx, |e, w, cx| {
                let p = e
                    .layout
                    .table_col_resize_rects
                    .iter()
                    .find(|(_, row, col, _)| *row == 1 && *col == 0)
                    .unwrap()
                    .0
                    .center();
                let target = p + point(px(dx), px(0.));
                e.on_mouse_down(
                    &MouseDownEvent {
                        button: MouseButton::Left,
                        position: p,
                        click_count: 1,
                        first_mouse: false,
                        modifiers: Default::default(),
                    },
                    w,
                    cx,
                );
                e.on_mouse_move(
                    &MouseMoveEvent {
                        position: target,
                        pressed_button: Some(MouseButton::Left),
                        modifiers: Default::default(),
                    },
                    w,
                    cx,
                );
                target
            })
            .unwrap();
        draw(v, cx);
        v.update(cx, |e, w, cx| {
            assert_eq!(e.text(), s);
            assert!(e.undo_stack.is_empty());
            assert_eq!(e.painted_column_widths(1).unwrap(), [expected, 140.]);
            e.on_mouse_up(
                &MouseUpEvent {
                    button: MouseButton::Left,
                    position: target,
                    click_count: 1,
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
        })
        .unwrap();
        draw(v, cx);
        assert_eq!(changes.get(), 1);
        v.update(cx, |e, _, _| {
            assert_eq!(e.text(), s.replace("160,140", &format!("{expected},140")));
            assert_eq!(e.painted_column_widths(1).unwrap(), [expected, 140.]);
            assert_eq!(e.undo_stack.len(), 1);
        })
        .unwrap();
    }
}

#[gpui::test]
fn rtl_grid_grip_uses_header_divider_when_last_row_spans(cx: &mut gpui::TestAppContext) {
    let source = "<!-- table:grid cols=80,90,100,110 -->\n| א | ב | ג | ד |\n|---|---|---|---|\n| x | תוכן רחב |";
    let view = editor(source, 620., cx);
    draw(view, cx);
    let point_on_divider = view
        .update(cx, |e, _, _| {
            let header = e.layout.table_rows[1].as_ref().unwrap();
            assert!(header.rtl);
            let b = e.layout.last_bounds.unwrap();
            // Physical left edge of the second header column, measured from the
            // right of the painted grid. The last body row spans columns 2–4.
            point(
                e.table_left(header, 1, &b) + px(100. + 110.),
                b.top() + e.layout.line_tops[1] + e.line_h(1) / 2.,
            )
        })
        .unwrap();
    cx.update_window(view.into(), |_, w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::MouseMove(MouseMoveEvent {
                position: point_on_divider,
                pressed_button: None,
                modifiers: Default::default(),
            }),
            cx,
        );
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
    view.update(cx, |e, w, cx| {
        let band = e
            .layout
            .table_col_resize_rects
            .iter()
            .find(|(_, row, col, _)| *row == 1 && *col == 1)
            .unwrap()
            .0;
        assert!(
            band.contains(&point_on_divider),
            "second header divider {point_on_divider:?} missed published grip {band:?}"
        );
        e.on_mouse_down(
            &MouseDownEvent {
                button: MouseButton::Left,
                position: point_on_divider,
                click_count: 1,
                first_mouse: false,
                modifiers: Default::default(),
            },
            w,
            cx,
        );
        e.on_mouse_up(
            &MouseUpEvent {
                button: MouseButton::Left,
                position: point_on_divider - point(px(15.), px(0.)),
                click_count: 1,
                modifiers: Default::default(),
            },
            w,
            cx,
        );
        assert_eq!(e.text(), source.replace("80,90,100,110", "80,105,100,110"));
    })
    .unwrap();
}

#[gpui::test]
fn separate_regions_keep_markers_projections_and_current_intrinsics(cx: &mut gpui::TestAppContext) {
    let source = "intro\n<!-- table:grid cols=80,90 -->\n| A | B |\n|---|---|\n| one | 好 |\n\n| X | Y |\n|---|---|\n| two | three |";
    let view = editor(source, 640., cx);
    draw(view, cx);
    view.update(cx, |e, _, cx| {
        assert!(e.layout.table_rows[1].is_none());
        assert_eq!(e.layout.table_rows[2].as_ref().unwrap().col_widths[0], px(80.));
        assert_eq!(e.layout.table_rows[4].as_ref().unwrap().projected[1].text.as_ref(), "好");
        assert_eq!(e.layout.table_rows[8].as_ref().unwrap().projected[0].text.as_ref(), "two");
        assert_eq!(e.shape_caches.table_metrics.borrow().entries.len(), 2);
        e.move_to(source.find("|---").unwrap(), cx);
    }).unwrap();
    draw(view, cx);
    view.update(cx, |e, _, cx| {
        assert!(e.layout.table_rows[2..5].iter().all(Option::is_none));
        assert!(e.layout.table_rows[6..9].iter().all(Option::is_some));
        let at = source.find("好").unwrap();
        e.replace_range(at..at + "好".len(), "changed", cx);
    }).unwrap();
    draw(view, cx);
    view.update(cx, |e, _, _| {
        let cache = e.shape_caches.table_metrics.borrow();
        assert_eq!(cache.entries.len(), 2);
        assert!(cache.entries.keys().any(|key| key.contains("changed")));
        assert!(!cache.entries.keys().any(|key| key.contains("好")));
        assert_eq!(e.layout.table_rows[4].as_ref().unwrap().projected[1].text.as_ref(), "changed");
    }).unwrap();
}

#[gpui::test]
fn shared_grid_source_keeps_real_glyphs_and_distinct_cell_geometry(cx: &mut gpui::TestAppContext) {
    let source = "<!-- table:grid cols=80,90 -->\n| A | B |\n|---|---|\n| 同 | אב |\n\n<!-- table:grid cols=150,140 -->\n| A | B |\n|---|---|\n| 同 | אב |";
    let view = editor(source, 640., cx);
    draw(view, cx);
    view.update(cx, |e, _, _| {
        let layout = &e.layout;
        let a = layout.table_rows[3].as_ref().unwrap();
        let b = layout.table_rows[8].as_ref().unwrap();
        assert_ne!(a.col_widths, b.col_widths);
        assert!(std::rc::Rc::ptr_eq(&layout.wrapped[3], &layout.wrapped[8]));
        assert_eq!(layout.wrapped[3].text.as_ref(), "| 同 | אב |");
        assert_eq!(layout.wrapped[8].len(), "| 同 | אב |".len());
        assert_eq!(b.projected[1].text.as_ref(), "אב");
    })
    .unwrap();
}

#[gpui::test]
fn grid_glyphs_follow_actual_runs_and_retire_with_publication(cx: &mut gpui::TestAppContext) {
    use std::rc::Rc;
    let source = "intro\n| H |\n|---|\n| 同 |\n| 同 |";
    let view = editor(source, 640., cx);
    draw(view, cx);
    let first = view
        .update(cx, |e, _, cx| {
            assert!(Rc::ptr_eq(&e.layout.wrapped[3], &e.layout.wrapped[4]));
            let first = Rc::downgrade(&e.layout.wrapped[3]);
            let at = source.find('同').unwrap();
            e.set_diagnostics(
                vec![Diagnostic {
                    range: at..at + '同'.len_utf8(),
                }],
                cx,
            );
            first
        })
        .unwrap();
    draw(view, cx);
    assert!(first.upgrade().is_none());
    view.update(cx, |e, _, _| {
        assert!(!Rc::ptr_eq(&e.layout.wrapped[3], &e.layout.wrapped[4]));
    })
    .unwrap();
    for _ in 0..3 {
        let retired = view
            .update(cx, |e, _, cx| {
                let old = Rc::downgrade(&e.layout.wrapped[3]);
                e.replace_range(0..0, "x", cx);
                old
            })
            .unwrap();
        draw(view, cx);
        assert!(retired.upgrade().is_none());
    }
    let retired = view
        .update(cx, |e, _, cx| {
            let old = Rc::downgrade(&e.layout.wrapped[3]);
            e.set_text("reset", cx);
            old
        })
        .unwrap();
    draw(view, cx);
    assert!(retired.upgrade().is_none());
    let last = view
        .update(cx, |e, w, _| {
            let glyphs = Rc::downgrade(&e.layout.wrapped[0]);
            w.remove_window();
            glyphs
        })
        .unwrap();
    cx.run_until_parked();
    assert!(last.upgrade().is_none());
}

fn published_grid(e: &EditorState, row: usize) -> std::rc::Weak<GridBlock> {
    let Some(TableRow::Shared(block, _)) = &e.layout.table_rows[row] else {
        panic!("expected immutable grid at row {row}");
    };
    std::rc::Rc::downgrade(block)
}

#[gpui::test]
fn unchanged_grids_survive_offset_shifts_and_release_superseded_owners(
    cx: &mut gpui::TestAppContext,
) {
    let source = "intro\r\n| Left | X |\r\n|---|---|\r\n| 東京 | one |\r\n\n| Right | Y |\n|---|---|\n| אב | two |\nend";
    let view = editor(source, 370., cx);
    draw(view, cx);
    let (a, b) = view
        .update(cx, |e, _, cx| {
            let owners = (published_grid(e, 1), published_grid(e, 5));
            e.replace_range(0..0, "🧩\n", cx);
            owners
        })
        .unwrap();
    draw(view, cx);
    view.update(cx, |e, _, cx| {
        assert!(a.ptr_eq(&published_grid(e, 2)));
        assert!(b.ptr_eq(&published_grid(e, 6)));
        e.move_to(e.text().find("東京").unwrap(), cx);
    })
    .unwrap();
    draw(view, cx);
    assert!(a.upgrade().is_none());
    let rebuilt = view
        .update(cx, |e, _, cx| {
            assert!(b.ptr_eq(&published_grid(e, 6)));
            let reviewed = published_grid(e, 2);
            let at = e.text().find("東京").unwrap();
            e.replace_range(at..at + "東京".len(), "wide wrapped body cell", cx);
            reviewed
        })
        .unwrap();
    draw(view, cx);
    assert!(rebuilt.upgrade().is_none());
    view.update(cx, |e, _, cx| {
        assert!(b.ptr_eq(&published_grid(e, 6)));
        e.set_text("reset", cx);
    })
    .unwrap();
    draw(view, cx);
    assert!(b.upgrade().is_none());
}

/// Snapshot the actual published row readers and window-space cell hits.
/// Geometry is rebuilt in this same window so focus, font and bounds agree.
fn layout_observations(e: &EditorState, w: &mut Window) -> String {
    use std::fmt::Write;
    let layout = &e.layout;
    let bounds = layout.last_bounds.unwrap();
    let mut result = format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {:?}",
        e.line_starts(),
        layout.line_tops,
        layout.line_heights,
        layout.wrap_rows,
        layout.offset_maps,
        layout.caret,
        layout.table_col_resize_rects.len()
    );
    for (i, glyphs) in layout.wrapped.iter().enumerate() {
        write!(result, " {:?} {:?}", glyphs.text, glyphs.width()).unwrap();
        if let Some(t) = &layout.table_rows[i] {
            write!(
                result,
                " {:?} {:?} {:?} {:?} {}",
                t.col_widths, t.pad, t.cell_ranges, t.style, t.rtl
            )
            .unwrap();
            for cell in t.projected.iter() {
                write!(result, " {:?} {:?} {:?}", cell.text, cell.map, cell.runs).unwrap();
            }
            for x in [15., 50., 110., 180., 240.] {
                let hit = e.table_offset_at(
                    point(
                        bounds.left() + px(x),
                        bounds.top() + layout.line_tops[i] + px(8.),
                    ),
                    w,
                );
                write!(result, " {hit:?}").unwrap();
            }
        }
    }
    result
}

#[gpui::test]
fn reused_blocks_match_eager_publication_through_structural_context_changes(
    cx: &mut gpui::TestAppContext,
) {
    let source = "\u{feff}title\r\n<!-- table:striped cols=80,90 -->\r\n| אב | B |\r\n|---|---|\r\n| **é** | 東京 long wrap inside cell |\r\n\n| A | B |\n|---|---|\n| e\u{301}🧩 | mixed |\nafter";
    let view = editor(source, 390., cx);
    for step in 0..10 {
        view.update(cx, |e, w, cx| match step {
            1 => e.move_to(e.text().find("é").unwrap(), cx),
            2 => e.select_all(&SelectAll, w, cx),
            3 => e.move_to(e.text().find("|---|").unwrap(), cx),
            4 => e.replace_range(0..0, "```\r\n", cx),
            5 => e.undo(&Undo, w, cx),
            6 => {
                let at = e.text().find("inside").unwrap();
                let end = e.text().find("| A |").unwrap();
                e.replace_range(at..end, "change |\n", cx)
            }
            7 => e.undo(&Undo, w, cx),
            8 => e.redo(&Redo, w, cx),
            _ => {}
        })
        .unwrap();
        if step == 9 {
            cx.simulate_window_resize(view.into(), size(px(260.), px(720.)));
        }
        draw(view, cx);
        let expected = view
            .update(cx, |e, w, _| {
                let actual = layout_observations(e, w);
                // Drop weak lookups and all measurement caches. Disable within-pass
                // block reuse as well to exercise the original eager row builder.
                e.shape_caches = ShapeCaches::default();
                e.shape_caches.force_eager.set(true);
                e.shape_memo.get_mut().take();
                actual
            })
            .unwrap();
        draw(view, cx);
        view.update(cx, |e, w, _| {
            assert_eq!(expected, layout_observations(e, w), "step {step}");
            e.shape_caches.force_eager.set(false);
        })
        .unwrap();
        draw(view, cx); // seed the next edit with a reusable publication
    }
}

#[gpui::test]
fn presentation_refresh_preserves_intrinsic_widths_and_retires_grid(cx: &mut gpui::TestAppContext) {
    let v = editor("intro\n| Header |\n|---|\n| 東京 |", 400., cx);
    draw(v, cx);
    let (old_block, old_widths) = v
        .update(cx, |e, _, cx| {
            let block = published_grid(e, 1);
            let widths = e.shape_caches.region_cols.borrow().as_ref().unwrap().1[0].clone();
            e.refresh_layout(cx);
            (block, widths)
        })
        .unwrap();
    draw(v, cx);
    v.update(cx, |e, _, _| {
        assert!(old_block.upgrade().is_none());
        let published = e.shape_caches.region_cols.borrow();
        assert!(std::rc::Rc::ptr_eq(
            &old_widths,
            &published.as_ref().unwrap().1[0]
        ));
    })
    .unwrap();
}

#[gpui::test]
fn desktop_short_cyrillic_table_uses_only_three_content_columns(cx: &mut gpui::TestAppContext) {
    let source = "| Название | Количество | Цена |\n| --- | --- | --- |\n| Первый | 10 | 500 |\n| Второй | 20 | 1000 |\n| Третий | 30 | 1500 |";
    let view = editor(source, 720., cx);
    draw(view, cx);
    view.update(cx, |e, w, _| {
        let row = e.layout.table_rows[0].as_ref().unwrap();
        let bounds = e.layout.last_bounds.unwrap();
        eprintln!("short table bounds={bounds:?} widths={:?}, cells={:?}, thumb count={}", row.col_widths, row.cell_ranges, e.layout.table_thumbs.len());
        assert_eq!(row.col_widths.len(), 3);
        assert!(row.col_widths[2] <= row.col_widths[1]);
        assert!(e.layout.table_thumbs.is_empty());
        let x = e.table_left(row, 0, &bounds) + col_offset(&row.col_widths, 3, 2, false) + row.pad;
        let y = bounds.top() + e.layout.line_tops[0] + px(8.);
        assert_eq!(e.table_offset_at(point(x, y), w), Some(source.find("Цена").unwrap()));
    }).unwrap();
}
