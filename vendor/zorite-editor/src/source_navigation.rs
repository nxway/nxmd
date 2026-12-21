//! Host jumps use committed UTF-8 positions. Screen-space completion is separate.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevealResult {
    Visible,
    AwaitPaint,
    Unavailable,
    Interrupted,
}

/// Current paint classification of the active range. A jump receipt is historical.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FindInk {
    SourceOnly,
    Readable,
    OutsideViewport,
}

/// Per-jump observations. Keep this with the request until it finishes.
#[derive(Default)]
pub struct RevealProgress {
    waiting_for: Option<LayoutStamp>,
    last_scroll: Option<ScrollAttempt>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum RevealPhase {
    CachedRow,
    Caret,
    Column,
}

struct ScrollAttempt {
    phase: RevealPhase,
    viewport: Pixels,
    limit: Pixels,
    scale: f32,
    remaining: Pixels,
}

/// Paint can round an edge by half a device pixel at the current display scale.
#[derive(Clone, Copy)]
pub(super) struct PaintGrid(f32);

impl PaintGrid {
    fn tolerance(self) -> Pixels {
        px(0.5 / self.0)
    }
    pub(super) fn within(self, delta: Pixels) -> bool {
        delta.abs() <= self.tolerance()
    }
    fn contains_interval(self, start: Pixels, end: Pixels, min: Pixels, max: Pixels) -> bool {
        start >= min - self.tolerance() && end <= max + self.tolerance()
    }
    /// Signed scroll needed to fit an interval, in logical pixels.
    fn vertical_delta(
        self,
        top: Pixels,
        bottom: Pixels,
        min: Pixels,
        max: Pixels,
    ) -> Option<Pixels> {
        let tol = self.tolerance();
        if bottom - top > max - min + tol * 2. {
            return None;
        }
        if top < min - tol {
            Some(min - top)
        } else if bottom > max + tol {
            Some(max - bottom)
        } else {
            Some(px(0.))
        }
    }
    fn step(self, delta: Pixels) -> Pixels {
        let device = f32::from(delta) * self.0;
        px(device.abs().ceil().copysign(device) / self.0)
    }
}

impl RevealProgress {
    /// Called only for a clipped target on a compatible publication. Within
    /// the same scroll phase a subsequent paint must have reduced the miss.
    pub(super) fn scroll_to(
        &mut self,
        phase: RevealPhase,
        viewport: Pixels,
        limit: Pixels,
        old: Pixels,
        delta: Pixels,
        grid: PaintGrid,
    ) -> Option<Pixels> {
        let remaining = delta.abs();
        let next = (old + grid.step(delta)).clamp(px(0.), limit);
        if grid.within(next - old)
            || self.last_scroll.as_ref().is_some_and(|prev| {
                prev.phase == phase
                    && prev.viewport == viewport
                    && prev.limit == limit
                    && prev.scale == grid.0
                    && prev.remaining - remaining <= grid.tolerance()
            })
        {
            return None;
        }
        self.last_scroll = Some(ScrollAttempt {
            phase,
            viewport,
            limit,
            scale: grid.0,
            remaining,
        });
        Some(next)
    }
}

impl EditorState {
    /// Called only on a native bounds observation, before withdrawing the
    /// previous painted geometry. Reuse normal edit following at most once.
    pub(super) fn visible_before_resize(&self, window: &Window) -> Option<Point<Pixels>> {
        let stamp = self.layout.stamp?;
        let scroll = self.viewport_scroll.as_ref()?;
        let viewport = scroll.bounds();
        let (offset, caret) = self.layout.caret?;
        let grid = PaintGrid(stamp.scale);
        (stamp.viewport != window.viewport_size()
            && self.focus_handle.is_focused(window)
            && self.composition.is_none()
            && self.selection_pointer.is_none()
            && self.has_source_caret_at(offset)
            && self.has_current_rows()
            && grid.contains_interval(
                caret.top(),
                caret.bottom(),
                viewport.top(),
                viewport.bottom(),
            )
            && grid.contains_interval(
                caret.left(),
                caret.left(),
                viewport.left(),
                viewport.right(),
            ))
        .then_some(scroll.offset())
    }

    /// A live position is reusable only in this editor at this revision.
    /// Preedit has no committed-position token. Even a cancelled preedit
    /// conservatively invalidates tokens captured before it.
    pub fn source_revision(&self) -> Option<u64> {
        self.composition.is_none().then_some(self.content_gen)
    }

    /// Check a retained position without snapping it into a different grapheme.
    pub fn accepts_source_offset(&self, offset: usize) -> bool {
        self.composition.is_none()
            && self.content.is_char_boundary(offset)
            && unicode_segmentation::GraphemeCursor::new(offset, self.content.len(), true)
                .is_boundary(&self.content, 0)
                == Ok(true)
    }

    pub fn place_source_caret(&mut self, offset: usize, cx: &mut Context<Self>) -> bool {
        if !self.accepts_source_offset(offset) {
            return false;
        }
        self.move_to(offset, cx);
        // The host tracks this jump and owns its visibility receipt.
        self.follow_caret = None;
        true
    }

    /// A deferred document jump still owns this collapsed source position.
    pub fn has_source_caret_at(&self, offset: usize) -> bool {
        self.selected_range == (offset..offset)
    }

    /// Reveal the current collapsed caret using the painted projection and the
    /// tracked parent viewport. Confirm visibility after a scroll is painted.
    pub fn reveal_source_caret(
        &mut self,
        offset: usize,
        progress: &mut RevealProgress,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> RevealResult {
        if !self.has_source_caret_at(offset) {
            return RevealResult::Interrupted;
        }
        self.reveal_active_endpoint(progress, window, cx)
    }

    pub(super) fn reveal_active_endpoint(
        &mut self,
        progress: &mut RevealProgress,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> RevealResult {
        let offset = self.cursor_offset();
        if !self.focus_handle.is_focused(window) {
            return RevealResult::Interrupted;
        }
        self.reveal_position(offset, None, progress, window, cx)
    }

    /// Classification from the current painted projection, independent of any jump receipt.
    pub fn find_ink(&self, window: &Window) -> Option<FindInk> {
        let p = self.layout.find_projection.as_ref()?;
        if !self.layout_current(window) || self.search.as_ref()?.active_range()? != p.range {
            return None;
        }
        if p.source_only {
            return Some(FindInk::SourceOnly);
        }
        let viewport = self.viewport_scroll.as_ref()?.bounds();
        if let Some(band) = p.bands {
            let (left, right) = self.horizontal_reveal_clip(band.row, viewport);
            let grid = PaintGrid(window.scale_factor());
            if let Some(rect) = band.target(right - left, viewport.size.height)
                && grid.contains_interval(rect.left(), rect.right(), left, right)
                && grid.contains_interval(
                    rect.top(),
                    rect.bottom(),
                    viewport.top(),
                    viewport.bottom(),
                )
            {
                return Some(FindInk::Readable);
            }
        }
        Some(FindInk::OutsideViewport)
    }

    /// Find reveals painted match ink independently of editor focus or selection.
    pub fn reveal_find_range(
        &mut self,
        revision: u64,
        range: Range<usize>,
        progress: &mut RevealProgress,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> RevealResult {
        if self.source_revision() != Some(revision)
            || self.search.as_ref().and_then(SearchMatches::active_range) != Some(range.clone())
        {
            return RevealResult::Interrupted;
        }
        self.reveal_position(range.start, Some(range), progress, window, cx)
    }

    fn reveal_position(
        &mut self,
        offset: usize,
        target: Option<Range<usize>>,
        progress: &mut RevealProgress,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> RevealResult {
        if !self.layout_current(window)
            || target.as_ref().is_some_and(|r| {
                self.layout
                    .find_projection
                    .as_ref()
                    .is_none_or(|p| &p.range != r)
            })
        {
            let demand = self.layout_stamp(window);
            if progress.waiting_for.replace(demand) == Some(demand) {
                return RevealResult::Unavailable;
            }
            return RevealResult::AwaitPaint;
        }
        progress.waiting_for = None;
        let grid = PaintGrid(window.scale_factor());
        let Some(scroll) = self.viewport_scroll.as_ref() else {
            return RevealResult::Unavailable;
        };
        let bands = target
            .as_ref()
            .and_then(|_| self.layout.find_projection.as_ref()?.bands);
        let row = bands.map_or_else(|| self.row_col(offset).0, |b| b.row);
        if self.line_h(row) <= px(0.) {
            return RevealResult::Unavailable;
        }
        let viewport = scroll.bounds();
        let caret = if target.is_some() {
            bands.and_then(|hit| {
                let (left, right) = self.horizontal_reveal_clip(row, viewport);
                hit.target(right - left, viewport.size.height)
            })
        } else {
            self.bounds_for_offset(offset)
        };
        if viewport.size.height <= px(0.) || viewport.size.width <= px(0.) {
            return RevealResult::Unavailable;
        }
        let dy = if let Some(caret) = caret {
            let Some(delta) = grid.vertical_delta(
                caret.top(),
                caret.bottom(),
                viewport.top(),
                viewport.bottom(),
            ) else {
                // Both edges cannot fit at any scroll offset.
                return RevealResult::Unavailable;
            };
            delta
        } else {
            // Outside the shaping band a cached row can have only its height.
            // Bring the row into the viewport, then require a real caret on
            // the following publication before acknowledging this location.
            let Some(top) = self.offset_screen_top(offset) else {
                return RevealResult::Unavailable;
            };
            let bottom = top + self.line_h(row) * self.row_span(row) as f32;
            if top <= viewport.bottom() + grid.tolerance()
                && bottom >= viewport.top() - grid.tolerance()
            {
                return RevealResult::Unavailable;
            }
            viewport.top() - top
        };
        if !grid.within(dy) {
            let old = scroll.offset();
            let phase = if caret.is_some() {
                RevealPhase::Caret
            } else {
                RevealPhase::CachedRow
            };
            let Some(y) = progress.scroll_to(
                phase,
                viewport.size.height,
                scroll.max_offset().y,
                -old.y,
                -dy,
                grid,
            ) else {
                return RevealResult::Unavailable;
            };
            scroll.set_offset(point(old.x, -y));
            cx.notify();
            return RevealResult::AwaitPaint;
        }
        let Some(caret) = caret else {
            return RevealResult::Unavailable;
        };
        let right = if target.is_some() {
            caret.right()
        } else {
            caret.left()
        };
        if let Some(result) =
            self.reveal_table_x(row, caret.left()..right, viewport, grid, progress, cx)
        {
            return result;
        }
        if !grid.contains_interval(caret.left(), right, viewport.left(), viewport.right()) {
            return RevealResult::Unavailable;
        }
        RevealResult::Visible
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reveal_precision_and_progress_follow_device_scale() {
        for scale in [1., 1.25, 1.5, 2., 3.] {
            let grid = PaintGrid(scale);
            let edge = px(300.);
            assert_eq!(
                grid.vertical_delta(px(274.), edge + px(0.00009), px(0.), edge),
                Some(px(0.))
            );
            let small = px(0.49 / scale);
            let clipped = px(1.1 / scale);
            assert!(grid.within(small));
            assert!(!grid.within(clipped));
            assert_eq!(
                grid.vertical_delta(-small, px(18.), px(0.), edge),
                Some(px(0.))
            );
            assert_eq!(
                grid.vertical_delta(-clipped, px(18.), px(0.), edge),
                Some(clipped)
            );
            assert_eq!(grid.vertical_delta(px(0.), px(490.), px(0.), edge), None);
            for phase in [RevealPhase::Caret, RevealPhase::Column] {
                let mut p = RevealProgress::default();
                assert!(
                    p.scroll_to(phase, edge, px(50.), px(50.), clipped, grid)
                        .is_none()
                );
                let moved = p
                    .scroll_to(phase, edge, px(50.), px(0.), clipped, grid)
                    .unwrap();
                assert!(grid.within(moved - px(2. / scale)));
                // The offset moved but the new publication shows the same miss.
                assert!(
                    p.scroll_to(phase, edge, px(50.), moved, clipped, grid)
                        .is_none()
                );
            }
        }
    }
}
