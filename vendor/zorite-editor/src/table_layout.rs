//! Allocate table columns from measured min-content/preferred widths.
//! If words cannot fit, keep min-content widths and let the table scroll.
pub(crate) fn column_widths(
    minimum: &[f32],
    preferred: &[f32],
    available: Option<f32>,
) -> Vec<f32> {
    assert_eq!(minimum.len(), preferred.len());
    let preferred: Vec<_> = minimum
        .iter()
        .zip(preferred)
        .map(|(&m, &p)| p.max(m))
        .collect();
    let min_total: f32 = minimum.iter().sum();
    let preferred_total: f32 = preferred.iter().sum();
    let Some(available) = available else {
        return preferred;
    };
    if preferred_total <= available {
        return preferred;
    }
    if min_total >= available {
        return minimum.to_vec();
    }
    // Columns whose whole contents fit in an equal share (short labels,
    // numbers, units) get their small deficit first. Prose shares the rest.
    let fair = available / minimum.len() as f32;
    let compact_extra: f32 = minimum
        .iter()
        .zip(&preferred)
        .filter(|(_, p)| **p <= fair)
        .map(|(m, p)| p - m)
        .sum();
    let spare = available - min_total;
    let compact_share = if compact_extra > spare {
        spare / compact_extra
    } else {
        1.
    };
    let flexible_extra = preferred_total - min_total - compact_extra;
    let share = if flexible_extra > 0. {
        (spare - compact_extra).max(0.) / flexible_extra
    } else {
        0.
    };
    minimum
        .iter()
        .zip(preferred)
        .map(|(&m, p)| m + (p - m) * if p <= fair { compact_share } else { share })
        .collect()
}
/// Visit the selected horizontal interval on each visual row. Wrap boundaries
/// belong to the upstream row for an end and the downstream row for a start.
pub(crate) fn selection_bands(
    line: &gpui::WrappedLineLayout,
    range: std::ops::Range<usize>,
    mut emit: impl FnMut(usize, gpui::Pixels, gpui::Pixels),
) {
    let layout = &line.unwrapped_layout;
    let boundary = |b: &gpui::WrapBoundary| layout.runs[b.run_ix].glyphs[b.glyph_ix].index;
    // A match near the end of a long paragraph can start thousands of
    // visual rows down. The published boundaries already index those rows.
    let first = line
        .wrap_boundaries
        .partition_point(|b| boundary(b) <= range.start);
    let mut start = first
        .checked_sub(1)
        .map_or(0, |i| boundary(&line.wrap_boundaries[i]));
    // Match LineLayout::x_for_index (first glyph with index >= byte).
    // For nondecreasing queries, glyphs skipped by an earlier query can
    // never match. Scan once across soft wraps instead of starting at glyph
    // zero three times per band. Even repeated clusters and reordered runs
    // retain GPUI's first-match semantics. Rewind for a backwards boundary.
    let glyphs = || layout.runs.iter().flat_map(|run| &run.glyphs).peekable();
    let mut cursor = glyphs();
    let mut previous = 0;
    let mut x_for_index = |byte: usize| {
        if byte < previous {
            cursor = glyphs();
        }
        previous = byte;
        while cursor.peek().is_some_and(|glyph| glyph.index < byte) {
            cursor.next();
        }
        cursor.peek().map_or(layout.width, |glyph| glyph.position.x)
    };
    for (row, end) in line.wrap_boundaries[first..]
        .iter()
        .map(boundary)
        .chain(std::iter::once(layout.len))
        .enumerate()
    {
        let a = range.start.max(start);
        let b = range.end.min(end);
        if a < b {
            let origin = x_for_index(start);
            let x0 = x_for_index(a) - origin;
            let x1 = x_for_index(b) - origin;
            if x1 > x0 {
                emit(first + row, x0, x1);
            }
        }
        if end >= range.end {
            break;
        }
        start = end;
    }
}

/// Caret geometry for table cells, with downstream affinity at a soft wrap.
pub(crate) fn cell_position(
    line: &gpui::WrappedLineLayout,
    index: usize,
    line_height: gpui::Pixels,
) -> gpui::Point<gpui::Pixels> {
    for (row, boundary) in line.wrap_boundaries.iter().enumerate() {
        let glyph = &line.unwrapped_layout.runs[boundary.run_ix].glyphs[boundary.glyph_ix];
        if glyph.index == index {
            return gpui::point(gpui::px(0.), line_height * (row + 1));
        }
    }
    line.position_for_index(index, line_height)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caret_at_wrap_start_matches_hit_test_visual_row() {
        use gpui::{
            FontId, GlyphId, LineLayout, ShapedGlyph, ShapedRun, WrapBoundary, WrappedLineLayout,
            point, px,
        };
        let line = WrappedLineLayout {
            unwrapped_layout: std::sync::Arc::new(LineLayout {
                width: px(60.),
                len: 6,
                runs: vec![ShapedRun {
                    font_id: FontId(0),
                    glyphs: (0..6)
                        .map(|i| ShapedGlyph {
                            id: GlyphId(0),
                            index: i,
                            position: point(px(i as f32 * 10.), px(0.)),
                            is_emoji: false,
                        })
                        .collect(),
                }],
                ..Default::default()
            }),
            wrap_width: Some(px(20.)),
            wrap_boundaries: vec![
                WrapBoundary {
                    run_ix: 0,
                    glyph_ix: 2,
                },
                WrapBoundary {
                    run_ix: 0,
                    glyph_ix: 4,
                },
            ]
            .into(),
        };
        let mut bands = Vec::new();
        selection_bands(&line, 1..5, |row, left, right| {
            bands.push((row, left, right))
        });
        assert_eq!(
            bands,
            [
                (0, px(10.), px(20.)),
                (1, px(0.), px(20.)),
                (2, px(0.), px(10.))
            ]
        );
        for row in 0..3 {
            let target = point(px(0.), px(row as f32 * 24. + 1.));
            let source = line.closest_index_for_position(target, px(24.)).unwrap();
            assert_eq!(source, row * 2);
            assert_eq!(
                cell_position(&line, source, px(24.)),
                point(px(0.), px(row as f32 * 24.))
            );
        }
    }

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

    #[test]
    fn uses_available_space_without_crushing_words() {
        let widths = column_widths(&[60., 100., 80.], &[80., 700., 100.], Some(600.));
        assert!((widths.iter().sum::<f32>() - 600.).abs() < 0.01);
        assert_eq!((widths[0], widths[2]), (80., 100.));
        assert!(widths.iter().zip([60., 100., 80.]).all(|(&w, m)| w >= m));
    }
    #[test]
    fn narrow_tables_overflow_and_wide_windows_keep_intrinsic_sizes() {
        assert_eq!(
            column_widths(&[80., 120.], &[160., 400.], Some(100.)),
            vec![80., 120.]
        );
        assert_eq!(
            column_widths(&[80., 120.], &[160., 400.], Some(1000.)),
            vec![160., 400.]
        );
        assert_eq!(
            column_widths(&[160., 120.], &[160., 400.], Some(360.)),
            vec![160., 200.]
        );
    }
}
