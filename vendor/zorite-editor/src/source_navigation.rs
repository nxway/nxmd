//! Host jumps use committed UTF-8 positions. Screen-space completion is separate.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevealResult {
    Visible,
    AwaitPaint,
    Unavailable,
    Interrupted,
}

impl EditorState {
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
        true
    }

    /// Reveal the current collapsed caret using the painted projection and the
    /// tracked parent viewport. Confirm visibility after a scroll is painted.
    pub fn reveal_source_caret(
        &mut self,
        offset: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> RevealResult {
        if self.selected_range != (offset..offset) || !self.focus_handle.is_focused(window) {
            return RevealResult::Interrupted;
        }
        if !self.layout_current(window) {
            return RevealResult::AwaitPaint;
        }
        let Some(scroll) = self.viewport_scroll.as_ref() else {
            return RevealResult::Unavailable;
        };
        let (row, _) = self.row_col(offset);
        if self.line_h(row) <= px(0.) {
            return RevealResult::Unavailable;
        }
        let viewport = scroll.bounds();
        let caret = self.bounds_for_offset(offset);
        let dy = if let Some(caret) = caret {
            if caret.top() < viewport.top() {
                viewport.top() - caret.top()
            } else if caret.bottom() > viewport.bottom() {
                viewport.bottom() - caret.bottom()
            } else {
                px(0.)
            }
        } else {
            // Outside the shaping band a cached row can have only its height.
            // Bring the row into the viewport, then require a real caret on
            // the following publication before acknowledging this location.
            let Some(top) = self.offset_screen_top(offset) else {
                return RevealResult::Unavailable;
            };
            let bottom = top + self.line_h(row) * self.row_span(row) as f32;
            if top <= viewport.bottom() && bottom >= viewport.top() {
                return RevealResult::Unavailable;
            }
            viewport.top() - top
        };
        if dy != px(0.) {
            let old = scroll.offset();
            let y = (old.y + dy).clamp(-scroll.max_offset().y, px(0.));
            if (old.y - y).abs() < px(0.01) {
                return RevealResult::Unavailable;
            }
            scroll.set_offset(point(old.x, y));
            cx.notify();
            return RevealResult::AwaitPaint;
        }
        let Some(caret) = caret else {
            return RevealResult::Unavailable;
        };
        if let Some(result) = self.reveal_table_x(row, caret.left(), cx) {
            return result;
        }
        if caret.left() < viewport.left() || caret.left() > viewport.right() {
            return RevealResult::Unavailable;
        }
        RevealResult::Visible
    }
}
