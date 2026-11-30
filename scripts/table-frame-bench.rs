// Append to vendor/zorite-editor/src/lib.rs in a disposable checkout of main or the candidate.
// Copy tests/fixtures/responsive-exercise-tables.md to older checkouts, then run:
// cargo test --locked -p zorite-editor --lib f3_frame_measurement -- --nocapture
#[cfg(test)]
mod f3_frame_measurement {
    use super::*;
    use gpui::AppContext as _;
    use std::time::Instant;

    struct View {
        editor: Entity<EditorState>,
        scroll: ScrollHandle,
    }
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("table-viewport")
                .size_full()
                .text_size(px(18.))
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .child(self.editor.clone())
        }
    }

    #[gpui::test]
    fn resize_and_scroll(cx: &mut gpui::TestAppContext) {
        let exercise = include_str!("../../../tests/fixtures/responsive-exercise-tables.md");
        for (copies, label) in [(1, "exercise"), (12, "24-tables")] {
            let text = vec![exercise; copies].join("\n\n");
            let view = cx.open_window(size(px(444.), px(360.)), |w, cx| {
                let editor = cx.new(|cx| {
                    let mut e = EditorState::new(w, cx).with_text(text.clone());
                    e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
                    e
                });
                View {
                    editor,
                    scroll: ScrollHandle::new(),
                }
            });
            for mode in ["steady", "resize", "scroll"] {
                let mut times = Vec::new();
                for i in 0..15 {
                    let width = if mode == "resize" && i % 2 == 1 {
                        680.
                    } else {
                        444.
                    };
                    cx.simulate_window_resize(view.into(), size(px(width), px(360.)));
                    if mode == "scroll" {
                        view.update(cx, |v, _, _| {
                            v.scroll.set_offset(point(px(0.), px(-35. * i as f32)))
                        })
                        .unwrap();
                    }
                    let elapsed = cx
                        .update_window(view.into(), |_, w, cx| {
                            w.refresh();
                            let start = Instant::now();
                            w.draw(cx).clear(cx);
                            start.elapsed()
                        })
                        .unwrap();
                    if i >= 4 {
                        times.push(elapsed.as_micros());
                    }
                    if i == 0 && mode == "steady" {
                        view.update(cx, |v, _, cx| {
                            let e = v.editor.read(cx);
                            let bounds = e.layout.last_bounds.unwrap();
                            let a = e.layout.table_rows[2].as_ref().unwrap();
                            let b = e.layout.table_rows[13].as_ref().unwrap();
                            eprintln!(
                                "BEHAVIOR {label} available={} A={} B={} thumbs={}",
                                f32::from(bounds.size.width) - 2. * TABLE_GUTTER,
                                a.col_widths.iter().map(|w| f32::from(*w)).sum::<f32>(),
                                b.col_widths.iter().map(|w| f32::from(*w)).sum::<f32>(),
                                e.layout.table_thumbs.len()
                            );
                            assert_eq!(e.text().as_bytes(), text.as_bytes());
                        })
                        .unwrap();
                    }
                }
                times.sort();
                eprintln!(
                    "F3_FRAME {label} {mode} median_us={} range={}..{}",
                    times[5], times[0], times[10]
                );
            }
        }
    }
}
