//! Vertical bookmarks use only the last compatible published projection.
//! The caller owns the jump. This module never schedules work or retains a layout.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ViewAnchor {
    pub anchor: usize,
    /// Ten-thousandths of one visual row clipped at the top. Negative in padding.
    pub clip: i16,
    pub geometry: u64,
}

impl EditorState {
    // Reuse the wrap split and display→source mapping used to paint Find.
    fn band_start(&self, row: usize, band: usize) -> Option<usize> {
        if *self.layout.widget_rows.get(row)?
            || self.layout.table_rows.get(row)?.is_some()
            || band >= self.row_span(row)
        {
            return None;
        }
        let line = self.layout.wrapped.get(row)?;
        if line.unwrapped_layout.len == 0 && self.line_end(row) != self.line_starts()[row] {
            return None;
        }
        let col = if let Some(bidi) = self.bidi_map(row) {
            bidi.rows.get(band)?.start
        } else if band == 0 {
            0
        } else {
            let b = line.wrap_boundaries().get(band - 1)?;
            line.unwrapped_layout
                .runs
                .get(b.run_ix)?
                .glyphs
                .get(b.glyph_ix)?
                .index
        };
        let source = self.source_col(row, col);
        let at = self.line_starts()[row].checked_add(source)?;
        (at <= self.line_end(row)
            && self.accepts_source_offset(at)
            && self.display_col(row, source) == col)
            .then_some(at)
    }

    fn band_geometry(&self, at: usize, scale: f32) -> Option<(Pixels, Pixels, u64)> {
        if !self.has_current_rows()
            || !self.accepts_source_offset(at)
            || at > self.cursor_offset()
            || !self.has_source_caret_at(self.cursor_offset())
        {
            return None;
        }
        let (row, col) = self.row_col(at);
        let height = self.line_h(row);
        if height <= px(0.)
            || self.layout.table_rows.get(row)?.is_some()
            || *self.layout.widget_rows.get(row)?
        {
            return None;
        }
        let line = self.layout.wrapped.get(row)?;
        // A caret exactly at a wrap split has upstream affinity in GPUI.
        // A bookmark names the first glyph of the downstream painted row.
        let display = self.display_col(row, col);
        let band = if let Some(bidi) = self.bidi_map(row) {
            bidi.rows.binary_search_by_key(&display, |r| r.start).ok()?
        } else {
            line.wrap_boundaries().partition_point(|b| {
                line.unwrapped_layout.runs[b.run_ix].glyphs[b.glyph_ix].index <= display
            })
        };
        if self.band_start(row, band)? != at {
            return None;
        }
        let bounds = self.layout.last_bounds?;
        let top = bounds.top() + self.layout.line_tops[row] + height * band as f32;
        let vp = self.viewport_scroll.as_ref()?.bounds();
        let cursor = self.bounds_for_offset(self.cursor_offset())?;
        let last = self.layout.line_tops.len().checked_sub(1)?;
        // Stable key over dimensions, relative metrics and projection. Never
        // hash screen origins or depend on a process-specific hash seed.
        let mut key = 0xcbf29ce484222325u64;
        for v in [
            vp.size.width,
            vp.size.height,
            bounds.size.width,
            self.layout.line_height,
            self.layout.font_size,
            height,
            line.unwrapped_layout.font_size,
            self.layout.line_tops[row],
            self.layout.line_tops[last],
            self.line_h(last),
            cursor.size.height,
            cursor.top() - top,
        ] {
            key = (key ^ (f32::from(v) * 64.).round() as i64 as u64).wrapping_mul(0x100000001b3);
        }
        for v in [
            scale.to_bits() as u64,
            self.row_span(row) as u64,
            band as u64,
            self.row_span(last) as u64,
            self.layout.stamp?.reveal.is_some() as u64,
        ] {
            key = (key ^ v).wrapping_mul(0x100000001b3);
        }
        // Keep v5's original signature for untouched documents. A different
        // typeface can have identical vertical metrics, and a narrow viewport
        // can hide a width cap. Both still retire the prior reading position.
        let appearance = &self.appearance;
        if *appearance != EditorAppearance::default() {
            for byte in appearance.font_family.as_deref().unwrap_or_default().bytes() {
                key = (key ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
            for value in [
                appearance.font_size,
                appearance.line_height,
                Some(appearance.paragraph_spacing),
                Some(appearance.heading_spacing),
                appearance.content_width,
                appearance.horizontal_padding,
            ] {
                let bits = value.map_or(u64::MAX, |v| u64::from(v.to_bits()));
                key = (key ^ bits).wrapping_mul(0x100000001b3);
            }
        }
        Some((top, height, key))
    }

    fn caret_fits(&self, shift: Pixels, scale: f32) -> bool {
        let Some(c) = self.bounds_for_offset(self.cursor_offset()) else {
            return false;
        };
        let Some(scroll) = &self.viewport_scroll else {
            return false;
        };
        let vp = scroll.bounds();
        let tolerance = px(0.5 / scale);
        c.top() + shift >= vp.top() - tolerance
            && c.bottom() + shift <= vp.bottom() + tolerance
            && c.left() >= vp.left() - tolerance
            && c.left() <= vp.right() + tolerance
    }

    fn first_band(&self, local: Pixels) -> Option<usize> {
        let row = self.row_at_y(local);
        let h = self.line_h(row);
        if h <= px(0.) {
            return None;
        }
        let band = (f32::from(local - self.layout.line_tops[row]) / f32::from(h)).floor() as usize;
        self.band_start(row, band)
    }

    /// Called only on a coalesced workspace sample or departure.
    pub fn view_anchor(&self) -> Option<ViewAnchor> {
        let scale = self.layout.stamp?.scale;
        if !self.has_current_rows()
            || self.layout.line_tops.is_empty()
            || !self.caret_fits(px(0.), scale)
        {
            return None;
        }
        let y = self.viewport_scroll.as_ref()?.bounds().top();
        let local = y - self.layout.last_bounds?.top();
        let anchor = self.first_band(local)?;
        let (top, height, geometry) = self.band_geometry(anchor, scale)?;
        let clip = (10000. * f32::from(y - top) / f32::from(height)).round() as i16;
        (-30000..10000).contains(&clip).then_some(ViewAnchor {
            anchor,
            clip,
            geometry,
        })
    }

    /// Exactly one proposal after the caret was revealed. A later paint must
    /// confirm the actual anchor. Never correct a miss with another scroll.
    pub fn refine_view(
        &mut self,
        saved: ViewAnchor,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let scale = window.scale_factor();
        if !self.layout_current(window) || !(-30000..10000).contains(&saved.clip) {
            return false;
        }
        let Some((top, height, geometry)) = self.band_geometry(saved.anchor, scale) else {
            return false;
        };
        if saved.geometry != geometry {
            return false;
        }
        let scroll = self.viewport_scroll.as_ref().unwrap();
        let delta = scroll.bounds().top() - top - height * (f32::from(saved.clip) / 10000.);
        let local = scroll.bounds().top() - self.layout.last_bounds.unwrap().top() - delta;
        if self.first_band(local) != Some(saved.anchor) {
            return false;
        }
        let old = scroll.offset();
        let next = (old.y + delta).clamp(-scroll.max_offset().y, px(0.));
        if (next - old.y - delta).abs() > px(0.5 / scale) || !self.caret_fits(next - old.y, scale) {
            return false;
        }
        scroll.set_offset(point(old.x, next));
        cx.notify();
        true
    }

    pub fn view_matches(&self, saved: ViewAnchor, window: &Window) -> bool {
        self.layout_current(window)
            && self.view_anchor().is_some_and(|seen| {
                let row = self.row_col(seen.anchor).0;
                seen.geometry == saved.geometry
                    && seen.anchor == saved.anchor
                    && (i32::from(saved.clip) - i32::from(seen.clip)).abs() as f32
                        * f32::from(self.line_h(row))
                        * window.scale_factor()
                        <= 10000.
            })
    }
}
