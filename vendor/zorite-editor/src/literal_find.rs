//! Literal search over committed UTF-8. Store ordered endpoints, without a
//! folded copy of the document or one heap object per match.
use std::ops::Range;
use unicase::UniCase;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Default)]
struct Positions(Vec<Block>);
struct Block {
    base: usize,
    first: usize,
    bits: u64,
}
impl Positions {
    fn push(&mut self, offset: usize, index: usize) {
        let base = offset / 64;
        if self.0.last().is_none_or(|b| b.base != base) {
            self.0.push(Block {
                base,
                first: index,
                bits: 0,
            });
        }
        self.0.last_mut().unwrap().bits |= 1 << (offset % 64);
    }
    fn get(&self, index: usize) -> usize {
        let b = &self.0[self.0.partition_point(|b| b.first <= index) - 1];
        let mut bits = b.bits;
        for _ in b.first..index {
            bits &= bits - 1;
        }
        b.base * 64 + bits.trailing_zeros() as usize
    }
    fn before(&self, offset: usize, total: usize) -> usize {
        let base = offset / 64;
        let Some(b) = self.0.get(self.0.partition_point(|b| b.base < base)) else {
            return total;
        };
        b.first
            + if b.base == base {
                (b.bits & ((1u64 << (offset % 64)) - 1)).count_ones() as usize
            } else {
                0
            }
    }
}

#[derive(Default)]
pub struct LiteralMatches {
    starts: Positions,
    lasts: Positions,
    count: usize,
}

impl LiteralMatches {
    pub fn len(&self) -> usize {
        self.count
    }
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
    pub fn range(&self, i: usize) -> Option<Range<usize>> {
        (i < self.count).then(|| self.starts.get(i)..self.lasts.get(i) + 1)
    }
    /// Resume after the inserted bytes, even if they contain the query again.
    pub fn starting_at_or_after(&self, offset: usize) -> Option<usize> {
        let i = self.starts.before(offset, self.count);
        (i < self.count).then_some(i)
    }
    pub(super) fn intersecting(&self, range: Range<usize>) -> Range<usize> {
        self.lasts.before(range.start, self.count)..self.starts.before(range.end, self.count)
    }

    /// Leftmost, nonoverlapping matches of the default case-folded literal.
    /// A partial fold or grapheme covers the complete original grapheme once.
    pub fn scan(text: &str, query: &str, cancelled: impl Fn() -> bool) -> Option<Self> {
        let mut out = Self::default();
        if query.is_empty() || text.is_empty() {
            return Some(out);
        }
        if cancelled() {
            return None;
        }
        let ascii_source = text.is_ascii();
        let needle = UniCase::new(query).to_folded_case().into_bytes();
        if ascii_source && needle.len() > text.len() {
            return Some(out);
        }
        let mut prefix = vec![0; needle.len()];
        let mut k = 0;
        for i in 1..needle.len() {
            if i % 8192 == 0 && cancelled() {
                return None;
            }
            while k > 0 && needle[i] != needle[k] {
                k = prefix[k - 1];
            }
            k += usize::from(needle[i] == needle[k]);
            prefix[i] = k;
        }
        // Track the source start corresponding to each byte in the rolling
        // needle-sized window, including fold expansions such as ß -> ss.
        let mut origins = vec![0; needle.len()];
        let mut cursor = 0;
        k = 0;
        let mut step = |byte: u8, start: usize, end: usize| {
            origins[cursor] = start;
            cursor += 1;
            if cursor == origins.len() {
                cursor = 0;
            }
            while k > 0 && byte != needle[k] {
                k = prefix[k - 1];
            }
            k += usize::from(byte == needle[k]);
            if k != needle.len() {
                return false;
            }
            out.starts.push(origins[cursor], out.count);
            out.lasts.push(end - 1, out.count);
            out.count += 1;
            k = 0;
            true
        };
        if ascii_source {
            let bytes = text.as_bytes();
            let mut i = 0;
            let mut check = 0;
            while i < bytes.len() {
                if i >= check {
                    if cancelled() {
                        return None;
                    }
                    check = i + 8192;
                }
                let end = if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
                    i + 2
                } else {
                    i + 1
                };
                for &b in &bytes[i..end] {
                    if step(b.to_ascii_lowercase(), i, end) {
                        break;
                    }
                }
                i = end;
            }
        } else {
            let mut check = 0;
            for (start, g) in text.grapheme_indices(true) {
                if start >= check {
                    if cancelled() {
                        return None;
                    }
                    check = start + 8192;
                }
                let end = start + g.len();
                if g.is_ascii() {
                    for b in g.bytes() {
                        if step(b.to_ascii_lowercase(), start, end) {
                            break;
                        }
                    }
                } else {
                    for b in UniCase::new(g).to_folded_case().bytes() {
                        if step(b, start, end) {
                            break;
                        }
                    }
                }
            }
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folds_map_to_nonoverlapping_graphemes_and_source_breaks() {
        for (src, q, matched) in [
            ("Straße STRASSE", "ss", vec!["ß", "SS"]),
            ("ßß", "s", vec!["ß", "ß"]),
            ("ПрИвЕт 東京", "привет", vec!["ПрИвЕт"]),
            ("東京東京", "京", vec!["京", "京"]),
            ("é e\u{301}", "É", vec!["é"]),
            ("e\u{301}", "\u{301}", vec!["e\u{301}"]),
            ("👩‍💻", "💻", vec!["👩‍💻"]),
            ("a\r\nb\nc", "\n", vec!["\r\n", "\n"]),
            ("aaaaa", "aa", vec!["aa", "aa"]),
            ("none", "x", vec![]),
            ("s", "ſ", vec!["s"]),
            ("ßs", "sss", vec!["ßs"]),
            ("short", "a much longer query", vec![]),
            ("abc", "", vec![]),
        ] {
            let m = LiteralMatches::scan(src, q, || false).unwrap();
            assert_eq!(
                (0..m.len())
                    .map(|i| &src[m.range(i).unwrap()])
                    .collect::<Vec<_>>(),
                matched
            );
        }
        let text = "x".repeat(513);
        let m = LiteralMatches::scan(&text, "x", || false).unwrap();
        assert_eq!(m.intersecting(62..129), 62..129);
        assert!(LiteralMatches::scan(&text, "x", || true).is_none());
    }
    #[test]
    #[ignore = "explicit optimized matcher measurement"]
    fn find_latency_matrix() {
        for size in [10 << 10, 100 << 10, 1 << 20, 4 << 20] {
            for (label, line, q) in [
                (
                    "prose",
                    "An ordinary line with a needle. More words follow.\n",
                    "needle",
                ),
                (
                    "mixed",
                    "# 東京\nA **Straße** and *Пример* text.\n",
                    "STRASSE",
                ),
                (
                    "tables",
                    "| Name | Qty |\n| --- | --- |\n| 東京 | 12 |\n\n",
                    "東京",
                ),
                ("dense", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n", "a"),
            ] {
                let text = line.repeat(size / line.len());
                let mut times = Vec::new();
                for i in 0..10 {
                    let t = std::time::Instant::now();
                    let m = LiteralMatches::scan(&text, q, || false).unwrap();
                    assert!(m.len() > 0);
                    if i >= 2 {
                        times.push(t.elapsed().as_micros());
                    }
                }
                times.sort_unstable();
                println!(
                    "find-scan {label} bytes={} median_us={} max_us={}",
                    text.len(),
                    (times[3] + times[4]) / 2,
                    times[7]
                );
            }
        }
    }
}
