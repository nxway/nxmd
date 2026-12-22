//! Worker-side literal matching. Only displayed rows retain a source token;
//! each file body and its matcher endpoints are released before the next read.
use super::*;
use nxmd::catalog::Snapshot;
use std::collections::{BTreeMap, HashSet};
use zorite_editor::LiteralMatches;

pub(super) const FILE_LIMIT: usize = 8 * 1024 * 1024;
pub(super) const QUERY_LIMIT: usize = 4096;
pub(super) const ROW_LIMIT: usize = 500;

pub(super) struct Hit {
    pub path: Arc<PathBuf>,
    pub request: DocumentRequest,
    pub range: Range<usize>,
    pub line: usize,
    pub snippet: String,
    pub ink: Range<usize>,
    pub disk: bool,
}
#[derive(Default)]
pub(super) struct Counts {
    pub files: usize,
    pub matches: usize,
    pub skipped: usize,
}
#[derive(Default)]
pub(super) struct Batch {
    pub counts: Counts,
    pub hits: Vec<Hit>,
}

fn snippet(text: &str, range: Range<usize>) -> (String, Range<usize>) {
    let before = &text[..range.start];
    let start = before
        .char_indices()
        .rev()
        .take(12)
        .take_while(|(_, c)| !matches!(c, '\n' | '\r'))
        .last()
        .map_or(range.start, |(i, _)| i);
    let mut out = before[start..].to_owned();
    let left = out.len();
    let mut matched = text[range.clone()].chars().peekable();
    for c in matched.by_ref().take(56) {
        // Keep a literal source match visible even when it contains a newline.
        out.push(if c.is_control() { '↵' } else { c });
    }
    if matched.peek().is_some() {
        out.push('…');
    }
    let right = out.len();
    out.extend(
        text[range.end..]
            .chars()
            .take(32)
            .take_while(|c| !matches!(c, '\r' | '\n')),
    );
    (out, left..right)
}

impl Batch {
    pub fn note(
        &mut self,
        text: &str,
        path: &Path,
        query: &str,
        limit: usize,
        token: &Ticket,
        disk: bool,
        at: impl Fn(usize) -> DocumentRequest,
    ) {
        let Some(m) = LiteralMatches::scan(text, query, || token.load(Ordering::Relaxed)) else {
            return;
        };
        self.counts.files += 1;
        self.counts.matches += m.len();
        if m.is_empty() || self.hits.len() >= limit {
            return;
        }
        let mut line = 1;
        let mut previous = 0;
        let path = Arc::new(path.to_owned());
        for i in 0..m.len().min(limit.saturating_sub(self.hits.len())) {
            let range = m.range(i).unwrap();
            line += text.as_bytes()[previous..range.start]
                .iter()
                .filter(|&&b| b == b'\n')
                .count();
            previous = range.start;
            let (snippet, ink) = snippet(text, range.clone());
            self.hits.push(Hit {
                path: path.clone(),
                request: at(range.start),
                range,
                line,
                snippet,
                ink,
                disk,
            });
        }
    }
    pub fn skip(&mut self) {
        self.counts.files += 1;
        self.counts.skipped += 1;
    }
}

/// Keep the catalog's shared entry arrays, not a second list of note paths.
pub(super) struct DiskNotes {
    dirs: std::collections::btree_map::IntoValues<PathBuf, Arc<Vec<Entry>>>,
    rows: Arc<Vec<Entry>>,
    index: usize,
    live: HashSet<PathBuf>,
    reader: SnapshotReader,
}
impl DiskNotes {
    pub fn new(snapshot: &Snapshot, live: HashSet<PathBuf>, reader: SnapshotReader) -> Self {
        let dirs: BTreeMap<_, _> = snapshot.directories.clone();
        Self {
            dirs: dirs.into_values(),
            rows: Default::default(),
            index: 0,
            live,
            reader,
        }
    }
    pub fn batch(&mut self, query: &str, limit: usize, token: &Ticket) -> (Batch, bool) {
        let mut batch = Batch::default();
        let start = Instant::now();
        loop {
            if token.load(Ordering::Relaxed) {
                return (batch, true);
            }
            if self.index == self.rows.len() {
                let Some(rows) = self.dirs.next() else {
                    return (batch, true);
                };
                self.rows = rows;
                self.index = 0;
                continue;
            }
            let entry = &self.rows[self.index];
            self.index += 1;
            if entry.directory || !eligible(&entry.path) || self.live.contains(&entry.path) {
                continue;
            }
            match self.reader.read_catalog_note(&entry.path, FILE_LIMIT) {
                Ok(file) => batch.note(
                    file.text(),
                    &entry.path,
                    query,
                    limit,
                    token,
                    true,
                    |offset| file.at(offset),
                ),
                Err(_) => batch.skip(),
            }
            if batch.counts.files >= 64 || start.elapsed() >= Duration::from_millis(32) {
                return (batch, false);
            }
        }
    }
}
