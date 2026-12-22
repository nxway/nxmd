use super::*;
use gpui::AppContext as _;

fn press(p: Point<Pixels>) -> MouseDownEvent {
    MouseDownEvent {
        button: MouseButton::Left,
        position: p,
        click_count: 1,
        first_mouse: false,
        modifiers: Default::default(),
    }
}
fn finish(e: &mut EditorState, p: Point<Pixels>, w: &mut Window, cx: &mut Context<EditorState>) {
    e.on_mouse_down(&press(p), w, cx);
    assert!(e.horizontal_drag.is_some(), "missed real resize grip");
    for dx in [10., 60.] {
        e.on_mouse_move(
            &MouseMoveEvent {
                position: p + point(px(dx), px(0.)),
                pressed_button: Some(MouseButton::Left),
                modifiers: Default::default(),
            },
            w,
            cx,
        );
    }
    e.on_mouse_up(
        &MouseUpEvent {
            position: p + point(px(60.), px(0.)),
            button: MouseButton::Left,
            click_count: 1,
            modifiers: Default::default(),
        },
        w,
        cx,
    );
}
#[gpui::test]
fn acceptance_image_final_sample(cx: &mut gpui::TestAppContext) {
    let v = image_fixture(cx);
    let (changes, _sub) = super::remediation_tests::count_durable_events(v, cx);
    v.update(cx, |e, w, cx| {
        let r = e.layout.image_rects[0].1;
        assert_eq!(r.size.width, px(100.));
        finish(e, EditorState::image_grip(r).center(), w, cx);
        assert_eq!(e.text(), "![asset](x.png){width=160}\r\nfollowing");
        assert_eq!(e.undo_stack.len(), 1);
    })
    .unwrap();
    verify_history(
        v,
        cx,
        &changes,
        "![asset](x.png){width=100}\r\nfollowing",
        "![asset](x.png){width=160}\r\nfollowing",
    );
}
#[gpui::test]
fn acceptance_column_final_sample(cx: &mut gpui::TestAppContext) {
    let v = cx.open_window(size(px(560.), px(360.)), |w, cx| {
        let mut e = EditorState::new(w, cx)
            .with_text("<!-- table:grid cols=120,100 -->\n| A | B |\n| --- | --- |\n| one | two |");
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e
    });
    cx.update_window(v.into(), |_, w, cx| w.draw(cx).clear(cx))
        .unwrap();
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
    v.update(cx, |e, w, cx| {
        let &(r, _, _, width) = e
            .layout
            .table_col_resize_rects
            .iter()
            .find(|(_, _, col, _)| *col == 0)
            .unwrap();
        assert_eq!(width, 120.);
        finish(e, r.center(), w, cx);
        assert_eq!(
            e.text().lines().next(),
            Some("<!-- table:grid cols=180,100 -->")
        );
        assert_eq!(e.undo_stack.len(), 1);
    })
    .unwrap();
    let original = "<!-- table:grid cols=120,100 -->\n| A | B |\n| --- | --- |\n| one | two |";
    verify_history(v, cx, &changes, original, &original.replace("120", "180"));
}

#[gpui::test]
fn acceptance_block_drop_at_original_row_while_image_reflows(cx: &mut gpui::TestAppContext) {
    struct Wrapper {
        ed: Entity<EditorState>,
    }
    impl Render for Wrapper {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().px(px(48.)).size_full().child(self.ed.clone())
        }
    }
    let source = "one\ntwo\nthree\nfour\n![photo](x.png)";
    let ready = std::rc::Rc::new(std::cell::Cell::new(false));
    let view = cx.open_window(size(px(520.), px(380.)), |window, cx| {
        let ed = cx.new(|cx| {
            let mut editor = EditorState::new(window, cx).with_text(source);
            editor.set_markdown_style(markdown_syntax::tests::test_style(), cx);
            let image = test_image(cx);
            let ready = ready.clone();
            editor.set_block_image_provider(move |_| ready.get().then(|| image.clone()));
            editor
        });
        Wrapper { ed }
    });
    let ed = view.update(cx, |v, _, _| v.ed.clone()).unwrap();
    let events = std::rc::Rc::new(std::cell::Cell::new(0));
    let observed = events.clone();
    let _sub = view
        .update(cx, |_, _, cx| {
            cx.subscribe(&ed, move |_, _, event: &EditorEvent, _| {
                if matches!(event, EditorEvent::Changed) {
                    observed.set(observed.get() + 1);
                }
            })
        })
        .unwrap();
    cx.update_window(view.into(), |_, w, cx| {
        w.draw(cx).clear(cx);
        let e = ed.read(cx);
        let b = e.layout.last_bounds.unwrap();
        let p = point(
            grip_left(b.left(), e.grip_inset) + px(7.),
            b.top() + e.line_h(0) / 2.,
        );
        let q = point(
            b.left() + px(28.),
            b.top() + e.layout.line_tops[2] + e.line_h(2) * 0.9,
        );
        let home = point(b.left() + px(28.), b.top() + px(1.));
        let mv = |pos, button| {
            gpui::PlatformInput::MouseMove(MouseMoveEvent {
                position: pos,
                pressed_button: button,
                modifiers: Default::default(),
            })
        };
        w.dispatch_event(mv(p, None), cx);
        w.refresh();
        w.draw(cx).clear(cx);
        w.dispatch_event(gpui::PlatformInput::MouseDown(press(p)), cx);
        assert_eq!(ed.read(cx).line_drag, Some((0, 0, 0)), "grip press");
        w.dispatch_event(mv(q, Some(MouseButton::Left)), cx);
        assert_eq!(
            ed.read(cx).line_drag,
            Some((0, 0, 3)),
            "drag to intermediate boundary"
        );
        ready.set(true);
        ed.update(cx, |e, cx| e.refresh_images(cx));
        w.dispatch_event(mv(home, Some(MouseButton::Left)), cx);
        w.dispatch_event(
            gpui::PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: home,
                click_count: 1,
                modifiers: Default::default(),
            }),
            cx,
        );
        assert_eq!(ed.read(cx).text(), source, "released back on original row");
        assert!(ed.read(cx).undo_stack.is_empty());
    })
    .unwrap();
    assert_eq!(events.get(), 0);
}

fn test_image(cx: &App) -> Arc<RenderImage> {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><rect width="200" height="100"/></svg>"#;
    gpui::Image::from_bytes(gpui::ImageFormat::Svg, svg.to_vec())
        .to_image_data(cx.svg_renderer())
        .unwrap()
}

fn image_fixture(cx: &mut gpui::TestAppContext) -> gpui::WindowHandle<EditorState> {
    let v = cx.open_window(size(px(560.), px(360.)), |window, cx| {
        let mut editor =
            EditorState::new(window, cx).with_text("![asset](x.png){width=100}\r\nfollowing");
        editor.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        let image = test_image(cx);
        editor.set_block_image_provider(move |_| Some(image.clone()));
        editor
    });
    cx.update_window(v.into(), |_, w, cx| w.draw(cx).clear(cx))
        .unwrap();
    v
}

fn verify_history(
    view: gpui::WindowHandle<EditorState>,
    cx: &mut gpui::TestAppContext,
    changes: &std::cell::Cell<usize>,
    original: &str,
    edited: &str,
) {
    assert_eq!(changes.get(), 1);
    view.update(cx, |e, w, cx| {
        assert_eq!(e.text(), edited);
        e.undo(&Undo, w, cx);
        assert_eq!(e.text(), original);
        assert!(e.undo_stack.is_empty());
    })
    .unwrap();
    assert_eq!(changes.get(), 2);
    view.update(cx, |e, w, cx| {
        e.redo(&Redo, w, cx);
        assert_eq!(e.text(), edited);
    })
    .unwrap();
    assert_eq!(changes.get(), 3);
}

fn release(p: Point<Pixels>) -> MouseUpEvent {
    MouseUpEvent {
        position: p,
        button: MouseButton::Left,
        click_count: 1,
        modifiers: Default::default(),
    }
}

#[gpui::test]
fn resize_cancellation_and_release_without_last_move(cx: &mut gpui::TestAppContext) {
    let view = image_fixture(cx);
    let (events, _sub) = super::remediation_tests::count_durable_events(view, cx);
    let original = "![asset](x.png){width=100}\r\nfollowing";
    for mode in ["unchanged", "presentation", "source", "release"] {
        cx.update_window(view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
        view.update(cx, |e, w, cx| {
            let p = EditorState::image_grip(e.layout.image_rects[0].1).center();
            e.on_mouse_down(&press(p), w, cx);
            assert!(e.horizontal_drag.is_some());
            let travel = |dx| p + point(px(dx), px(0.));
            e.on_mouse_move(
                &MouseMoveEvent {
                    position: travel(10.),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
            let mut pos = travel(60.);
            match mode {
                "unchanged" => pos = p,
                "presentation" => e.refresh_layout(cx),
                "source" => e.set_text("![other](another.png){width=88}", cx),
                _ => {}
            }
            e.on_mouse_up(&release(pos), w, cx);
            assert_eq!(e.undo_stack.len(), usize::from(mode == "release"));
            match mode {
                "source" => {
                    assert_eq!(e.text(), "![other](another.png){width=88}");
                    e.set_text(original, cx);
                }
                "release" => assert_eq!(e.text(), original.replace("100", "160")),
                _ => assert_eq!(e.text(), original),
            }
        })
        .unwrap();
        assert_eq!(events.get(), usize::from(mode == "release"));
    }
}

#[gpui::test]
fn thumb_and_selection_use_final_release(cx: &mut gpui::TestAppContext) {
    let src = "plain text here\n<!-- table:grid cols=500,400 -->\n| A | B |\n| --- | --- |\n| one | two |";
    let v = cx.open_window(size(px(390.), px(360.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(src);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e
    });
    cx.update_window(v.into(), |_, w, cx| w.draw(cx).clear(cx))
        .unwrap();
    v.update(cx, |e, w, cx| {
        let a = e.bounds_for_offset(0).unwrap().center();
        let b = e.bounds_for_offset(5).unwrap().center();
        e.on_mouse_down(&press(a), w, cx);
        e.on_mouse_up(&release(b), w, cx);
        assert_eq!(e.selected_range, 0..5);
        let thumb = e.layout.table_thumbs[0];
        let p = thumb.rect.center();
        e.on_mouse_down(&press(p), w, cx);
        for dx in [5., 12.] {
            e.on_mouse_move(
                &MouseMoveEvent {
                    position: p + point(px(dx), px(0.)),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
            assert_eq!(e.table_scroll_x[&thumb.header], dx * thumb.factor);
        }
        e.on_mouse_up(&release(p + point(px(20.), px(0.))), w, cx);
        assert_eq!(e.table_scroll_x[&thumb.header], 20. * thumb.factor);
        assert!(e.undo_stack.is_empty());
        assert_eq!(e.text(), src);
    })
    .unwrap();
}

#[gpui::test]
fn returning_to_grip_preserves_an_image_smaller_than_drag_minimum(cx: &mut gpui::TestAppContext) {
    let original = "![asset](x.png){width=24}\r\nfollowing";
    let v = image_fixture(cx);
    let (events, _subscription) = super::remediation_tests::count_durable_events(v, cx);
    v.update(cx, |e, _, cx| e.set_text(original, cx)).unwrap();
    cx.update_window(v.into(), |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
    v.update(cx, |e, w, cx| {
        let rect = e.layout.image_rects[0].1;
        assert_eq!(rect.size.width, px(24.));
        let grip = EditorState::image_grip(rect).center();
        e.on_mouse_down(&press(grip), w, cx);
        e.on_mouse_move(
            &MouseMoveEvent {
                position: grip + point(px(50.), px(0.)),
                pressed_button: Some(MouseButton::Left),
                modifiers: Default::default(),
            },
            w,
            cx,
        );
        e.on_mouse_up(&release(grip), w, cx);
        assert_eq!(e.text(), original);
        assert!(e.undo_stack.is_empty());
    })
    .unwrap();
    assert_eq!(events.get(), 0);
}

#[gpui::test]
fn responsive_column_grip_preserves_selection_and_emits_one_commit(cx: &mut gpui::TestAppContext) {
    let source = "| Name | Value |\r\n| --- | --- |\r\n| one | two |\r\n\r\n| Name | Value |\r\n| --- | --- |\r\n| abc | 日本語 |";
    let view = cx.open_window(size(px(500.), px(400.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        let start = source.find("日本語").unwrap();
        e.selected_range = start..start + "日本".len();
        e.selection_reversed = true;
        e
    });
    cx.update_window(view.into(), |_, w, cx| w.draw(cx).clear(cx))
        .unwrap();
    let hover = view
        .update(cx, |e, _, _| e.layout.table_hover_zones[0].0.center())
        .unwrap();
    cx.update_window(view.into(), |_, w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::MouseMove(MouseMoveEvent {
                position: hover,
                pressed_button: None,
                modifiers: Default::default(),
            }),
            cx,
        );
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
    let (changes, _sub) = super::remediation_tests::count_durable_events(view, cx);
    let point = view
        .update(cx, |e, w, cx| {
            let &(band, _, _, _) = e
                .layout
                .table_col_resize_rects
                .iter()
                .find(|(_, header, col, _)| *header == 0 && *col == 0)
                .unwrap();
            let p = band.center();
            e.on_mouse_down(&press(p), w, cx);
            assert!(e.horizontal_drag.is_some());
            e.on_mouse_up(
                &MouseUpEvent {
                    position: p,
                    ..Default::default()
                },
                w,
                cx,
            );
            assert!(e.undo_stack.is_empty());
            assert_eq!(e.text().as_bytes(), source.as_bytes());
            p
        })
        .unwrap();
    assert_eq!(changes.get(), 0);
    cx.update_window(view.into(), |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
    view.update(cx, |e, w, cx| {
        let initial = e.painted_column_widths(0).unwrap();
        finish(e, point, w, cx);
        let (marker, rest) = e.text().split_once("\r\n").unwrap();
        assert_eq!(
            marker,
            format!(
                "<!-- table:grid cols={},{} -->",
                (initial[0] + 60.).round(),
                initial[1].round()
            )
        );
        assert_eq!(rest.as_bytes(), source.as_bytes());
        assert!(e.selection_reversed);
        assert_eq!(&e.text()[e.selected_range.clone()], "日本");
        assert_eq!(e.undo_stack.len(), 1);
    })
    .unwrap();
    assert_eq!(changes.get(), 1);
    let saved = view.update(cx, |e, _, _| e.text().to_owned()).unwrap();
    verify_history(view, cx, &changes, source, &saved);
}

#[gpui::test]
fn captured_responsive_widths_match_preview_and_commit(cx: &mut gpui::TestAppContext) {
    check_responsive_drag(cx, "\n");
}

#[gpui::test]
fn captured_responsive_widths_keep_crlf(cx: &mut gpui::TestAppContext) {
    check_responsive_drag(cx, "\r\n");
}

fn check_responsive_drag(cx: &mut gpui::TestAppContext, ending: &str) {
    let source = include_str!("../../../tests/fixtures/responsive-exercise-tables.md")
        .lines()
        .collect::<Vec<_>>()
        .join(ending)
        + ending;
    let view = cx.open_window(size(px(444.), px(900.)), |w, cx| {
        let mut editor = EditorState::new(w, cx).with_text(source.as_str());
        editor.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        editor
    });
    let draw = |cx: &mut gpui::TestAppContext| {
        cx.update_window(view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap()
    };
    draw(cx);
    let zone = view
        .update(cx, |e, _, _| {
            e.layout
                .table_hover_zones
                .iter()
                .find(|(_, header)| *header == 2)
                .unwrap()
                .0
                .center()
        })
        .unwrap();
    cx.update_window(view.into(), |_, w, cx| {
        w.dispatch_event(
            gpui::PlatformInput::MouseMove(MouseMoveEvent {
                position: zone,
                pressed_button: None,
                modifiers: Default::default(),
            }),
            cx,
        );
    })
    .unwrap();
    draw(cx);
    let (grab, original) = view
        .update(cx, |e, w, cx| {
            let &(band, _, _, _) = e
                .layout
                .table_col_resize_rects
                .iter()
                .find(|(_, header, col, _)| *header == 2 && *col == 1)
                .unwrap();
            let p = band.center();
            let widths = e.painted_column_widths(2).unwrap();
            e.on_mouse_down(&press(p), w, cx);
            assert!(e.horizontal_drag.is_some());
            e.on_mouse_move(
                &MouseMoveEvent {
                    position: p + point(px(35.), px(0.)),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
            (p, widths)
        })
        .unwrap();
    draw(cx);
    view.update(cx, |e, w, cx| {
        assert_eq!(e.text().as_bytes(), source.as_bytes());
        let mut expected = original.clone();
        expected[1] += 35.;
        assert_eq!(e.painted_column_widths(2).unwrap(), expected);
        e.on_mouse_up(&release(grab + point(px(60.), px(0.))), w, cx);
        let mut persisted = original.clone();
        persisted[1] += 60.;
        let marker = zorite_markdown::syntax::table_marker_text(
            zorite_markdown::syntax::TableStyle::Grid,
            Some(&persisted),
        )
        .unwrap();
        assert_eq!(
            e.text(),
            source.replacen("| Exercise", &format!("{marker}{ending}| Exercise"), 1)
        );
    })
    .unwrap();
}

#[gpui::test]
fn desktop_price_cell_stays_inside_grid_during_live_resize(cx: &mut gpui::TestAppContext) {
    let source = "| Название | Количество | Цена |\n| --- | --- | --- |\n| Первый | 10 | 500 |\n| Второй | 20 | 1000 |\n| Третий | 30 | 1500 |";
    let at = source.find("1500").unwrap() + 4;
    let v = cx.open_window(size(px(760.), px(360.)), |w, cx| {
        let mut e = EditorState::new(w, cx).with_text(source);
        e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        e.focus(w, cx);
        e.set_cursor(at, cx);
        e
    });
    let draw = |cx: &mut gpui::TestAppContext| {
        cx.update_window(v.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap()
    };
    draw(cx);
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
        )
    })
    .unwrap();
    draw(cx);
    let original = v
        .update(cx, |e, w, cx| {
            let (grip, _, _, width) = *e
                .layout
                .table_col_resize_rects
                .iter()
                .find(|(_, _, col, _)| *col == 2)
                .unwrap();
            let grab = grip.center();
            e.on_mouse_down(&press(grab), w, cx);
            e.on_mouse_move(
                &MouseMoveEvent {
                    position: grab + point(px(703. - width), px(0.)),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
            grab
        })
        .unwrap();
    draw(cx);
    v.update(cx, |e, w, cx| {
        assert_eq!(e.text(), source);
        assert!(e.undo_stack.is_empty());
        assert_eq!(e.layout.table_thumbs.len(), 1);
        let b = e.layout.last_bounds.unwrap();
        let (_, right) = table_visible_band(b.left(), b.size.width);
        let mut accent = e.markdown_style.as_ref().unwrap().link;
        accent.a *= 0.55;
        let q = w
            .painted_quads()
            .into_iter()
            .find(|q| q.border_color == accent)
            .unwrap();
        assert!(q.bounds.right().0 > f32::from(right) * w.scale_factor() + 20.);
        assert!(q.content_mask.bounds.right().0 <= f32::from(right) * w.scale_factor() + 0.5);
        let caret = e.bounds_for_offset(at).unwrap();
        assert_eq!(e.table_offset_at(caret.center(), w), Some(at));
        assert_eq!(
            e.table_offset_at(point(right + px(12.), caret.center().y), w),
            None
        );
        assert!(
            !e.layout
                .table_col_resize_rects
                .iter()
                .any(|(_, _, c, _)| *c == 2)
        );
        e.on_mouse_up(&release(original), w, cx);
        assert_eq!(e.text(), source);
    })
    .unwrap();
    draw(cx);
    v.update(cx, |e, _, _| assert!(e.layout.table_thumbs.is_empty()))
        .unwrap();
}

#[gpui::test]
fn long_row_caret_variants_do_not_retain_old_maps(cx: &mut gpui::TestAppContext) {
    let source = "a".repeat(256 * 1024);
    let view = cx.open_window(size(px(820.), px(560.)), |w, cx| {
        let mut editor = EditorState::new(w, cx).with_text(source.as_str());
        editor.set_markdown_style(markdown_syntax::tests::test_style(), cx);
        editor
    });
    let mut sizes = Vec::new();
    for offset in 0..=8 {
        view.update(cx, |e, w, cx| {
            e.focus(w, cx);
            e.set_cursor(offset, cx);
        })
        .unwrap();
        cx.update_window(view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
        view.update(cx, |e, _, _| {
            assert_eq!(e.content, source);
            let cache = e.shape_caches.line_runs.borrow();
            let size: usize = cache
                .values()
                .map(|c| c.src.capacity() + c.disp.len() + c.map.capacity() * size_of::<usize>())
                .sum();
            sizes.push((cache.len(), size));
        })
        .unwrap();
    }
    eprintln!("retained row entries and payload {sizes:?}");
    assert!(sizes[0].1 >= source.len());
    assert!(sizes.iter().all(|&(n, _)| n == 1));
}

mod wrapped_bands {
    use crate::table_layout::selection_bands;

    // Compare every emitted interval with independent GPUI origin and
    // endpoint lookups, including boundary affinity and clipped selections.
    fn check_bands(line: &gpui::WrappedLineLayout, range: std::ops::Range<usize>) {
        let layout = &line.unwrapped_layout;
        let boundary = |b: &gpui::WrapBoundary| layout.runs[b.run_ix].glyphs[b.glyph_ix].index;
        let mut edges = vec![0];
        edges.extend(line.wrap_boundaries.iter().map(boundary));
        edges.push(layout.len);
        let mut expected = Vec::new();
        let first = line
            .wrap_boundaries
            .partition_point(|b| boundary(b) <= range.start);
        for (row, edge) in edges.windows(2).enumerate().skip(first) {
            let from = range.start.max(edge[0]);
            let to = range.end.min(edge[1]);
            if from < to {
                let x = layout.x_for_index(edge[0]);
                let left = layout.x_for_index(from) - x;
                let right = layout.x_for_index(to) - x;
                if right > left {
                    expected.push((row, left, right));
                }
            }
            if edge[1] >= range.end {
                break;
            }
        }
        let mut actual = Vec::new();
        selection_bands(line, range.clone(), |i, x, y| actual.push((i, x, y)));
        assert_eq!(actual, expected, "{range:?}");
    }

    #[gpui::test]
    fn wrapped_selection_matches_gpui_clusters(cx: &mut gpui::TestAppContext) {
        use gpui::px;
        let editor = cx.add_window(crate::EditorState::new);
        editor
            .update(cx, |_, w, _| {
                let style = w.text_style();
                for phrase in ["A", "mix 東京 e\u{301} 🦀 abc ", "مرحبا abc אבג ¡Sí! "]
                {
                    let text = phrase.repeat(96);
                    let run = gpui::TextRun {
                        len: text.len(),
                        font: style.font(),
                        color: style.color,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    for width in [3., 48., 180.] {
                        let shaped = w
                            .text_system()
                            .shape_text(
                                text.clone().into(),
                                px(16.),
                                std::slice::from_ref(&run),
                                Some(px(width)),
                                None,
                            )
                            .unwrap();
                        let line = &shaped[0];
                        check_bands(line, 0..text.len());
                        check_bands(line, phrase.len()..text.len() - phrase.len());
                        for (i, _) in text.char_indices().step_by(109) {
                            check_bands(line, i..i);
                            check_bands(line, i..text.len());
                        }
                    }
                }
            })
            .unwrap();
    }

    #[test]
    fn reordered_boundaries_and_repeated_glyph_indices_keep_first_match() {
        use gpui::{
            FontId, GlyphId, LineLayout, ShapedGlyph, ShapedRun, WrapBoundary, WrappedLineLayout,
            point, px,
        };
        let line = WrappedLineLayout {
            unwrapped_layout: std::sync::Arc::new(LineLayout {
                len: 12,
                width: px(96.),
                runs: [[0, 0, 5, 6], [3, 4, 8, 10]]
                    .into_iter()
                    .enumerate()
                    .map(|(r, indices)| ShapedRun {
                        font_id: FontId(r),
                        glyphs: indices
                            .into_iter()
                            .enumerate()
                            .map(|(i, index)| ShapedGlyph {
                                id: GlyphId(0),
                                index,
                                is_emoji: false,
                                position: point(px((r * 4 + i) as f32 * 12. + 0.25), px(0.)),
                            })
                            .collect(),
                    })
                    .collect(),
                ..Default::default()
            }),
            wrap_width: Some(px(24.)),
            wrap_boundaries: [(0, 2), (1, 0), (1, 2)]
                .into_iter()
                .map(|(run_ix, glyph_ix)| WrapBoundary { run_ix, glyph_ix })
                .collect(),
        };
        for a in 0..=12 {
            for b in a..=12 {
                check_bands(&line, a..b);
            }
        }
    }
}
