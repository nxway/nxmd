//! Installed only in a disposable subject by the publication diagnostic.
use super::*;
use std::cell::RefCell;
use std::collections::{HashMap, hash_map::DefaultHasher};
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::OnceLock;

pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NXMD_PUBLICATION_CENSUS").is_some())
}

#[derive(Default)]
struct Growth {
    pushes: [usize; 3],
    // [writer][vector] in the order documented in the replay README.
    initial: [[usize; 10]; 3],
    growth: [[usize; 10]; 3],
}
thread_local! { static COUNTS: RefCell<Growth> = RefCell::default(); }

pub(crate) fn before_push(doc: &ShapedDoc) -> Option<[usize; 10]> {
    enabled().then(|| capacities(doc))
}

pub(crate) fn after_push(doc: &ShapedDoc, site: usize, before: Option<[usize; 10]>) {
    let Some(before) = before else { return };
    let after = capacities(doc);
    COUNTS.with_borrow_mut(|counts| {
        counts.pushes[site] += 1;
        for (i, (&old, &new)) in before.iter().zip(&after).enumerate() {
            if new != old {
                assert!(new > old);
                if old == 0 {
                    counts.initial[site][i] += 1;
                } else {
                    counts.growth[site][i] += 1;
                }
            }
        }
    });
}

fn capacities(d: &ShapedDoc) -> [usize; 10] {
    [
        d.wrapped.capacity(),
        d.heights.capacity(),
        d.widgets.capacity(),
        d.backgrounds.capacity(),
        d.tables.capacity(),
        d.maps.capacity(),
        d.marks.capacity(),
        d.inline_maths.capacity(),
        d.wrap_rows.capacity(),
        d.rtl_rows.capacity(),
    ]
}

fn digest(f: impl FnOnce(&mut DefaultHasher)) -> u64 {
    let mut h = DefaultHasher::new();
    f(&mut h);
    h.finish()
}
fn run(r: &TextRun, h: &mut DefaultHasher) {
    (
        r.len,
        &r.font,
        r.color,
        r.background_color,
        r.underline,
        r.strikethrough,
    )
        .hash(h);
}

// Keys are valid only during this immutable traversal. No address enters any digest.
#[derive(Default)]
struct Memo {
    wrappers: HashMap<*const WrappedLine, u64>,
    layouts: HashMap<*const gpui::LineLayout, u64>,
    projections: HashMap<*const Vec<ProjectedCell>, u64>,
    images: HashMap<*const RenderImage, u64>,
}
impl Memo {
    fn wrapped(&mut self, w: &WrappedLine) -> u64 {
        if let Some(&v) = self.wrappers.get(&(w as *const _)) {
            return v;
        }
        let l = w.unwrapped_layout.as_ref();
        let shaped = self.layouts.entry(l as *const _).or_insert_with(|| {
            digest(|h| {
                (
                    l.font_size,
                    l.width,
                    l.ascent,
                    l.descent,
                    l.len,
                    l.runs.len(),
                )
                    .hash(h);
                for run in &l.runs {
                    (run.font_id.0, run.glyphs.len()).hash(h);
                    for g in &run.glyphs {
                        (g.id.0, g.position.x, g.position.y, g.index, g.is_emoji).hash(h);
                    }
                }
            })
        });
        let value = digest(|h| {
            (
                *shaped,
                w.text.as_ref(),
                w.wrap_width,
                w.wrap_boundaries().len(),
            )
                .hash(h);
            for b in w.wrap_boundaries() {
                (b.run_ix, b.glyph_ix).hash(h);
            }
            let decorations = w.diagnostic_decorations();
            decorations.len().hash(h);
            for r in decorations {
                (
                    r.len,
                    r.color,
                    r.background_color,
                    r.underline,
                    r.strikethrough,
                )
                    .hash(h);
            }
        });
        self.wrappers.insert(w as *const _, value);
        value
    }
    fn image(&mut self, img: &Arc<RenderImage>) -> u64 {
        *self.images.entry(Arc::as_ptr(img)).or_insert_with(|| {
            digest(|h| {
                img.frame_count().hash(h);
                for i in 0..img.frame_count() {
                    (img.size(i), img.as_bytes(i), img.delay(i).numer_denom_ms()).hash(h);
                }
            })
        })
    }
    fn table(&mut self, t: &TableRowData, h: &mut DefaultHasher) {
        (
            t.cell_ranges.as_ref(),
            t.col_widths.as_ref(),
            t.pad,
            t.is_header,
            t.is_separator,
            t.is_last,
            t.body_index,
            t.rtl,
            t.border,
            t.shade,
        )
            .hash(h);
        format!("{:?}/{:?}", t.aligns, t.style).hash(h);
        let v = self
            .projections
            .entry(Rc::as_ptr(&t.projected))
            .or_insert_with(|| {
                digest(|h| {
                    t.projected.len().hash(h);
                    for c in t.projected.iter() {
                        (&c.text, c.map.as_slice(), c.runs.len()).hash(h);
                        for r in c.runs.iter() {
                            run(r, h);
                        }
                    }
                })
            });
        (*v).hash(h);
    }
    fn widget(&mut self, b: &Block, h: &mut DefaultHasher) {
        std::mem::discriminant(b).hash(h);
        match b {
            Block::Image(i) => (
                i.width,
                i.height,
                i.resizable,
                i.align as usize,
                self.image(&i.img),
            )
                .hash(h),
            Block::Chip {
                src,
                label,
                link,
                bg,
                border,
                height,
                wiki,
            } => (src, label, link, bg, border, height, wiki).hash(h),
            Block::Properties(p) => {
                (
                    p.key_w,
                    p.width,
                    p.row_h,
                    p.height,
                    p.icon_sz,
                    p.key_indent,
                    p.key_color,
                    p.value_color,
                    p.hover_border,
                    p.rows.len(),
                )
                    .hash(h);
                for (key, icon, segs) in &p.rows {
                    (key, icon, segs.len()).hash(h);
                    for seg in segs {
                        std::mem::discriminant(seg).hash(h);
                        match seg {
                            PanelSeg::Plain(s) => s.hash(h),
                            PanelSeg::Pill {
                                text,
                                color,
                                target,
                            } => (text, color, format!("{target:?}")).hash(h),
                        }
                    }
                }
            }
        }
    }
}
fn mark(m: &LineMark, h: &mut DefaultHasher) {
    std::mem::discriminant(m).hash(h);
    match m {
        LineMark::Continuation(i) => i.hash(h),
        LineMark::Quote { bar, text } => (bar, text).hash(h),
        LineMark::Alert {
            bar,
            label,
            kind,
            text_inset,
            fold,
            chevron_x,
        } => (bar, label, *kind as usize, text_inset, fold, chevron_x).hash(h),
        LineMark::List {
            bullet_x,
            text_inset,
            ordered,
            num,
            delimiter,
            color,
        } => (bullet_x, text_inset, ordered, num, delimiter, color).hash(h),
        LineMark::Check {
            bullet_x,
            text_inset,
            checked,
            color,
            accent,
        } => (bullet_x, text_inset, checked, color, accent).hash(h),
        LineMark::Rule(c) => c.hash(h),
    }
}

pub(crate) fn observe(doc: &ShapedDoc, source: &str, starts: &[usize], placeholder: bool) {
    if !enabled() {
        return;
    }
    let n = doc.wrapped.len();
    assert!(
        [
            doc.heights.len(),
            doc.line_tops.len(),
            doc.widgets.len(),
            doc.backgrounds.len(),
            doc.tables.len(),
            doc.maps.len(),
            doc.marks.len(),
            doc.inline_maths.len(),
            doc.wrap_rows.len(),
            doc.rtl_rows.len()
        ]
        .into_iter()
        .all(|len| len == n)
    );
    if !placeholder {
        assert_eq!(starts.len(), n);
    }
    let source_digest = digest(|h| (source, starts).hash(h));
    let mut memo = Memo::default();
    let mut fields: [DefaultHasher; 6] = Default::default();
    let mut images = 0usize;
    doc.layout_height.hash(&mut fields[1]);
    for i in 0..n {
        memo.wrapped(&doc.wrapped[i]).hash(&mut fields[0]);
        (doc.line_tops[i], doc.heights[i], doc.wrap_rows[i]).hash(&mut fields[1]);
        doc.maps[i].as_deref().hash(&mut fields[2]);
        let style = &mut fields[3];
        doc.backgrounds[i]
            .map(|b| (b.color, b.width, b.top, b.bottom))
            .hash(style);
        doc.marks[i]
            .as_ref()
            .map(|m| digest(|h| mark(m, h)))
            .hash(style);
        doc.widgets[i]
            .as_ref()
            .map(|b| digest(|h| memo.widget(b, h)))
            .hash(style);
        if matches!(doc.widgets[i], Some(Block::Image(_))) {
            images += 1;
        }
        doc.inline_maths[i].len().hash(style);
        for m in &doc.inline_maths[i] {
            (
                m.display_off,
                m.len,
                &m.source,
                &m.latex,
                m.width,
                m.height,
                memo.image(&m.img),
            )
                .hash(style);
        }
        doc.tables[i]
            .as_ref()
            .map(|t| digest(|h| memo.table(t, h)))
            .hash(&mut fields[4]);
        let bidi = &mut fields[5];
        doc.rtl_rows[i]
            .as_ref()
            .map(|(rtl, rows)| {
                digest(|h| {
                    (rtl, rows.len()).hash(h);
                    for row in rows {
                        (
                            row.start,
                            row.len,
                            row.width,
                            row.font_size,
                            row.runs.len(),
                            memo.wrapped(&row.line),
                        )
                            .hash(h);
                        for (range, r) in &row.runs {
                            range.hash(h);
                            run(r, h);
                        }
                        // VisualMap's derived Debug contains only glyph values, indices, width, length and levels.
                        format!("{:?}", row.map).hash(h);
                    }
                })
            })
            .hash(bidi);
    }
    let hashes = fields.map(|h| h.finish());
    let caps = capacities(doc);
    let growth = COUNTS.take();
    if !placeholder {
        assert_eq!(growth.pushes.iter().sum::<usize>(), n);
    }
    crate::memdiag::line(format_args!(
        "{{\"publication\":{n},\"placeholder\":{placeholder},\"source\":{source_digest},\"fields\":{hashes:?},\"images\":{images},\"caps\":{caps:?},\"pushes\":{:?},\"initial\":{:?},\"growth\":{:?}}}",
        growth.pushes, growth.initial, growth.growth
    ));
}
