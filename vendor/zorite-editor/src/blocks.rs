//! The document's own row index and painted geometry drive both block gestures.
//! Build only the non-splittable spans, once on press or on a keyboard move.
use super::*;

struct Boundaries {
    groups: Vec<Range<usize>>,
    end: usize,
}

impl Boundaries {
    fn group(&self, row: usize) -> Range<usize> {
        let i = self.groups.partition_point(|r| r.end <= row);
        self.groups
            .get(i)
            .filter(|r| r.contains(&row))
            .cloned()
            .unwrap_or(row..row + 1)
    }

    fn snap(&self, at: usize) -> usize {
        if at >= self.end {
            return self.end;
        }
        let r = self.group(at);
        if at - r.start <= r.end - at {
            r.start
        } else {
            r.end
        }
    }
}

pub(super) struct Grab {
    boundaries: Boundaries,
    press: Point<Pixels>,
    pub(super) dragging: bool,
    selection: u64,
    tick: bool,
}

impl EditorState {
    fn move_boundaries(&self) -> Option<Boundaries> {
        if self.composition.is_some() || self.markdown_style.is_none() || self.content.is_empty() {
            return None;
        }
        let scan = self.scan_data();
        // Leave the final newline at EOF, and a BOM at the start of the file.
        let end = self.line_starts().len() - usize::from(self.content.ends_with('\n'));
        let mut spans: Vec<_> =
            scan.tables
                .iter()
                .map(|t| t.marker_line.unwrap_or(t.lines.start).min(t.lines.start)..t.lines.end)
                .chain(scan.math.iter().map(|m| {
                    m.marker_line.unwrap_or(m.range.start).min(m.range.start)..m.range.end
                }))
                .chain(scan.props.iter().cloned())
                .chain(scan.mermaid.iter().map(|(r, _)| r.clone()))
                .collect();

        let line = |r| self.line_str(r).trim_start_matches('\u{feff}');
        let mut i = 0;
        // Discover fences even inside indented lists. Keep their contents
        // opaque while computing quote and list boundaries in the next pass.
        let mut fences = Vec::new();
        while i < end {
            let start = i;
            let fence = line(i).trim_start();
            i += 1;
            if fence.starts_with("```") || fence.starts_with("~~~") {
                let mark = fence.as_bytes()[0] as char;
                let width = fence.bytes().take_while(|b| *b == mark as u8).count();
                i = (i..end).find(|&r| {
                    let t = line(r).trim();
                    t.len() >= width && t.chars().all(|c| c == mark)
                })? + 1;
                fences.push(start..i);
                spans.push(start..i);
            }
        }
        let mut fences = fences.into_iter().peekable();
        // Keep soft wraps and lazy continuation text with their paragraph.
        // Explicit multi-line selections can still move a subset of prose.
        let mut protected = vec![false; end];
        for r in &spans {
            protected.get_mut(r.clone())?.fill(true);
        }
        let plain = |row: usize| {
            let text = line(row).trim();
            !protected[row]
                && !text.is_empty()
                && !text.starts_with("![")
                && !text.starts_with("<!--")
                && !text.starts_with("$$")
                && !matches!(text, "---" | "***" | "___")
                && markdown_syntax::heading_level(text).is_none()
                && markdown_syntax::list_prefix(text).is_none()
                && markdown_syntax::blockquote_prefix(text).is_none()
        };
        i = 0;
        while i < end {
            let start = i;
            let s = line(i);
            i += 1;
            if fences.peek().is_some_and(|r| r.start == start) {
                i = fences.next()?.end;
            } else if markdown_syntax::blockquote_prefix(s).is_some() {
                while i < end && markdown_syntax::blockquote_prefix(line(i)).is_some() {
                    i += 1;
                }
            } else if markdown_syntax::list_prefix(s).is_some() {
                let depth = s.len() - s.trim_start().len();
                let mut next = i;
                while next < end {
                    let child = line(next);
                    if !child.trim().is_empty() {
                        let indented = child.len() - child.trim_start().len() > depth;
                        if !(indented || next == i && plain(next)) {
                            break;
                        }
                        if fences.peek().is_some_and(|r| r.start == next) {
                            next = fences.next()?.end;
                            i = next;
                            continue;
                        }
                        i = next + 1;
                    }
                    next += 1;
                }
            } else if self.selected_range.is_empty() && plain(start) {
                while i < end && plain(i) {
                    i += 1;
                }
                // Blank-delimited paragraphs move as one. In compact line
                // sequences without a paragraph break (including adjacent
                // widgets) retain the editor's existing per-line operation.
                if (start == 0 || !line(start - 1).trim().is_empty())
                    && (i == end || !line(i).trim().is_empty())
                {
                    continue;
                }
            }
            if i > start + 1 {
                spans.push(start..i);
            }
        }
        spans.sort_unstable_by_key(|r| r.start);
        let mut groups: Vec<Range<usize>> = Vec::new();
        for r in spans {
            if let Some(last) = groups.last_mut().filter(|last| last.end > r.start) {
                last.end = last.end.max(r.end);
            } else {
                groups.push(r);
            }
        }
        Some(Boundaries { groups, end })
    }

    fn picked_span(&self, row: usize, cuts: &Boundaries) -> Option<Range<usize>> {
        if row >= cuts.end {
            return None;
        }
        let selection = &self.selected_range;
        if !selection.is_empty() {
            let a = self.row_col(selection.start).0;
            let b = self
                .line_starts()
                .partition_point(|&start| start < selection.end)
                .saturating_sub(1);
            if (a..=b).contains(&row) {
                return Some(cuts.group(a).start..cuts.group(b).end);
            }
        }
        Some(cuts.group(row))
    }

    pub(super) fn move_block(&mut self, down: bool, cx: &mut Context<Self>) {
        let Some(cuts) = self.move_boundaries() else {
            return;
        };
        let row = self.row_col(self.selected_range.start).0;
        let Some(r) = self.picked_span(row, &cuts) else {
            return;
        };
        let target = if down {
            let Some(next) = (r.end..cuts.end).find(|&i| !self.line_str(i).trim().is_empty())
            else {
                return;
            };
            cuts.group(next).end
        } else {
            let Some(prev) = (0..r.start)
                .rev()
                .find(|&i| !self.line_str(i).trim().is_empty())
            else {
                return;
            };
            cuts.group(prev).start
        };
        self.transpose_rows(r, target, cx);
    }

    /// Exchange two adjacent runs, keeping their boundary newline exactly
    /// once. This works even at EOF and across mixed CRLF/LF data.
    fn transpose_rows(&mut self, moving: Range<usize>, target: usize, cx: &mut Context<Self>) {
        if (moving.start..=moving.end).contains(&target) {
            return;
        }
        let down = target > moving.end;
        let (first, split, last) = if down {
            (moving.start, moving.end, target)
        } else {
            (target, moving.start, moving.end)
        };
        let starts = self.line_starts();
        if last > starts.len() || split <= first || split >= last {
            return;
        }
        let bom = if self.content.starts_with('\u{feff}') {
            3
        } else {
            0
        };
        let a = starts[first].max(bom);
        // Preserve the separator between blocks even across blank rows.
        let mut left = split - 1;
        let mut right = split;
        if down {
            while right + 1 < last && self.line_str(right).trim().is_empty() {
                right += 1;
            }
        } else {
            while left > first && self.line_str(left).trim().is_empty() {
                left -= 1;
            }
        }
        let b = self.line_end(left).max(a);
        let c = starts[right];
        let d = self.line_end(last - 1);
        let mut replacement = String::with_capacity(d - a);
        replacement.push_str(&self.content[c..d]);
        replacement.push_str(&self.content[b..c]);
        let destination = if down { a + replacement.len() } else { a };
        replacement.push_str(&self.content[a..b]);
        let from = starts[moving.start].max(bom);
        let until = self.line_end(moving.end - 1);
        let selection = self.selected_range.clone();
        let reversed = self.selection_reversed;
        let extent = until - from;
        let place = if selection.start >= from && selection.end <= self.after_line(moving.end - 1) {
            let remap = |off: usize| destination + (off - from).min(extent);
            EditPlacement::Select(remap(selection.start)..remap(selection.end), reversed)
        } else {
            EditPlacement::Caret(destination)
        };
        self.commit_replacement(a..d, &replacement, CommitPolicy::Command, |_, _| place, cx);
    }

    pub(super) fn begin_block_drag(
        &mut self,
        row: usize,
        p: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(boundaries) = self.move_boundaries() else {
            return;
        };
        let Some(r) = self.picked_span(row, &boundaries) else {
            return;
        };
        self.focus(w, cx);
        self.line_drag = Some((r.start, r.end - 1, r.start));
        self.grab = Some(Grab {
            boundaries,
            press: p,
            dragging: false,
            selection: self.selection_generation,
            tick: false,
        });
        self.selection_pointer = None;
        self.menu = None;
        cx.notify();
    }

    pub(super) fn cancel_block_drag(&mut self) -> bool {
        self.grab = None;
        self.line_drag.take().is_some()
    }

    fn drag_boundary(&self, position: Point<Pixels>) -> Option<usize> {
        let grab = self.grab.as_ref()?;
        let y = position.y - self.layout.last_bounds?.top();
        let tops = &self.layout.line_tops;
        let r = tops.partition_point(|&top| top <= y).checked_sub(1);
        let Some(i) = r else { return Some(0) };
        let mid = tops[i] + self.line_h(i) * self.row_span(i) as f32 / 2.;
        Some(grab.boundaries.snap(i + usize::from(y >= mid)))
    }

    pub(super) fn track_block_drag(
        &mut self,
        event: &MouseMoveEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(grab) = self.grab.as_mut() else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left)
            || grab.selection != self.selection_generation
        {
            self.cancel_block_drag();
            cx.notify();
            return;
        }
        let delta = event.position - grab.press;
        if !grab.dragging && delta.x.abs().max(delta.y.abs()) < px(5.) {
            return;
        }
        grab.dragging = true;
        self.update_drag_target(event.position, w, cx);
        self.queue_block_scroll(w, cx);
    }

    fn update_drag_target(&mut self, pos: Point<Pixels>, w: &Window, cx: &mut Context<Self>) {
        if let Some((first, last, prev)) = self.line_drag
            && self.displayed_layout(w).is_some()
            && let Some(boundary) = self.drag_boundary(pos)
            && boundary != prev
        {
            self.line_drag = Some((first, last, boundary));
            cx.notify();
        }
    }

    fn edge_step(&self, y: Pixels) -> Option<Pixels> {
        let scroll = self.viewport_scroll.as_ref()?;
        let b = scroll.bounds();
        let band = px(32.).min(b.size.height / 4.);
        let delta = if y < b.top() + band {
            b.top() + band - y
        } else if y > b.bottom() - band {
            b.bottom() - band - y
        } else {
            return None;
        };
        let current = scroll.offset().y;
        let next = (current + (delta * 0.4).clamp(px(-20.), px(20.)))
            .clamp(-scroll.max_offset().y, px(0.));
        (next != current).then_some(next)
    }

    // One callback at most, scoped to this drag and the active window.
    // The following frame recomputes the indicator using published geometry.
    fn queue_block_scroll(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.grab.as_ref().is_none_or(|g| !g.dragging || g.tick)
            || self.edge_step(w.mouse_position().y).is_none()
        {
            return;
        }
        self.grab.as_mut().unwrap().tick = true;
        cx.on_next_frame(w, |ed, w, cx| {
            let Some(g) = ed.grab.as_mut().filter(|g| g.tick) else {
                return;
            };
            g.tick = false;
            if !w.is_window_active()
                || !ed.focus_handle.is_focused(w)
                || g.selection != ed.selection_generation
            {
                ed.cancel_block_drag();
                cx.notify();
                return;
            }
            let p = w.mouse_position();
            ed.update_drag_target(p, w, cx);
            if let Some(next) = ed.edge_step(p.y)
                && let Some(scroll) = ed.viewport_scroll.as_ref()
            {
                scroll.set_offset(point(scroll.offset().x, next));
                cx.notify();
                ed.queue_block_scroll(w, cx);
            }
        });
        w.request_animation_frame();
    }

    pub(super) fn finish_block_drag(
        &mut self,
        position: Point<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((first, last, _)) = self.line_drag.take() {
            let target = self.drag_boundary(position);
            if let Some(grab) = self.grab.take()
                && grab.dragging
                && grab.selection == self.selection_generation
                && self.displayed_layout(window).is_some()
                && self.composition.is_none()
                && let Some(target) = target
            {
                self.transpose_rows(first..last + 1, target, cx);
            }
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::AppContext as _;
    fn editor(
        cx: &mut gpui::TestAppContext,
        source: &'static str,
    ) -> gpui::WindowHandle<EditorState> {
        cx.update(|cx| {
            cx.open_window(Default::default(), |w, cx| {
                cx.new(|cx| {
                    let mut e = EditorState::new(w, cx).with_text(source);
                    e.set_markdown_style(markdown_syntax::tests::test_style(), cx);
                    e
                })
            })
            .unwrap()
        })
    }

    #[gpui::test]
    fn move_whole_structures_once(cx: &mut gpui::TestAppContext) {
        for (src, mark, after) in [
            (
                "first\nand still first\n\nnext",
                "still",
                "next\n\nfirst\nand still first",
            ),
            (
                "- item\nlazy continuation\n- second",
                "lazy",
                "- second\n- item\nlazy continuation",
            ),
            (
                "\u{feff}# Ω\r\n\r\nnext\r\n",
                "Ω",
                "\u{feff}next\r\n\r\n# Ω\r\n",
            ),
            (
                "- [x] café\n  1. nested\n     ```rust\n     fn a(){}\n     ```\n- last",
                "nested",
                "- last\n- [x] café\n  1. nested\n     ```rust\n     fn a(){}\n     ```",
            ),
            ("````c\n```\n````\nx", "```\n", "x\n````c\n```\n````"),
            (
                "<!-- table:grid cols=120,100 -->\n| A | B |\n| --- | --- |\n| one | two |\n\nend",
                "two",
                "end\n\n<!-- table:grid cols=120,100 -->\n| A | B |\n| --- | --- |\n| one | two |",
            ),
            (
                "> quote\r\n> this\nlast",
                "quote",
                "last\n> quote\r\n> this",
            ),
        ] {
            let v = editor(cx, src);
            v.update(cx, |e, w, cx| {
                let p = src.find(mark).unwrap();
                e.set_selected_range(p..p);
                e.move_block(true, cx);
                assert_eq!(e.text(), after);
                assert_eq!(e.undo_stack.len(), 1);
                assert_eq!(e.cursor_offset(), after.find(mark).unwrap());
                e.undo(&Undo, w, cx);
                assert_eq!(e.text(), src);
                e.redo(&Redo, w, cx);
                assert_eq!(e.text(), after);
                e.move_block(false, cx);
                assert_eq!(e.text(), src);
            })
            .unwrap();
        }
    }
    #[gpui::test]
    fn selected_rows_and_refusals(cx: &mut gpui::TestAppContext) {
        let v = editor(cx, "alpha\nbeta\ngamma\n");
        v.update(cx, |e, w, cx| {
            e.set_selected_range(0..10);
            e.move_block(false, cx);
            assert!(e.undo_stack.is_empty());
            let p = point(px(5.), px(10.));
            e.begin_block_drag(1, p, w, cx);
            e.track_block_drag(
                &MouseMoveEvent {
                    position: p + point(px(1.), px(4.)),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                },
                w,
                cx,
            );
            assert!(!e.grab.as_ref().unwrap().dragging);
            e.dismiss(&Dismiss, w, cx);
            e.finish_block_drag(p, w, cx);
            assert!(e.grab.is_none() && e.undo_stack.is_empty());
            e.move_block(true, cx);
            assert_eq!(e.text(), "gamma\nalpha\nbeta\n");
            assert_eq!(e.selected_range, 6..16);
        })
        .unwrap();
        let v = editor(cx, "alpha\n~~~\nunfinished");
        v.update(cx, |e, _, cx| {
            e.move_block(true, cx);
            assert!(e.undo_stack.is_empty());
        })
        .unwrap();
    }
}
