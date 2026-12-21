//! Model the visible namespace before and after a proposed rename. Paths
//! in the projected namespace still map to their *original* file, so a link
//! silently binding to a different file also fails verification.
use super::*;
use crate::{
    attachments::normalize,
    images,
    portable::publication::{Id, open},
};
use std::{collections::BTreeMap, io::Read, time::SystemTime};

const MAX_PATHS: usize = 16_384;
const MAX_NAMES: usize = 2 * 1024 * 1024;
const MAX_TEXT: usize = 16 * 1024 * 1024;
const MAX_REFERENCES: usize = 32_768;

#[derive(PartialEq)]
struct Item {
    id: Id,
    changed: SystemTime,
    length: u64,
    directory: bool,
    note: Option<String>,
}

#[derive(Default, PartialEq)]
pub(super) struct Snapshot(BTreeMap<PathBuf, Item>);

impl Snapshot {
    pub(super) fn read(vault: &Vault, old: &Path) -> Result<Self> {
        Self::walk(vault, old, Path::new(""))
    }

    fn walk(vault: &Vault, old: &Path, start: &Path) -> Result<Self> {
        let mut pending = vec![start.to_path_buf()];
        let mut items = BTreeMap::new();
        let mut remaining = MAX_TEXT;
        let mut names = MAX_NAMES;
        let mut count = 0;
        while let Some(dir) = pending.pop() {
            let mut pins = DirectoryPins::default();
            let parent = pin(&mut pins, vault, &dir)?;
            for next in fs::read_dir(parent)? {
                count += 1;
                ensure!(
                    count <= MAX_PATHS,
                    "Folder checks support up to {MAX_PATHS} entries"
                );
                let entry = next?;
                let name = entry.file_name();
                let path = dir.join(&name);
                let name = name.to_str().context("Unsupported name in vault")?;
                let child = path.starts_with(old);
                if name.starts_with('.') {
                    ensure!(
                        !child && !name.to_ascii_lowercase().starts_with(".nxmd-save-"),
                        "Hidden or unresolved save data at {}",
                        path.display()
                    );
                    continue;
                }
                let info = fs::symlink_metadata(entry.path())?;
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    use windows_sys::Win32::Storage::FileSystem::*;
                    let attr = info.file_attributes();
                    ensure!(
                        attr & FILE_ATTRIBUTE_REPARSE_POINT == 0,
                        "Reparse point at {}",
                        path.display()
                    );
                    if attr & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0 {
                        ensure!(
                            !child
                                && info.is_file()
                                && !images::supported(&path)
                                && !path
                                    .extension()
                                    .is_some_and(|ext| ext.eq_ignore_ascii_case("md")),
                            "Cannot check protected content at {}",
                            path.display()
                        );
                        continue;
                    }
                }
                ensure!(
                    info.is_dir() || info.is_file(),
                    "Linked or special file at {}",
                    path.display()
                );
                // During the trash readback only, the prefix is deliberately hidden.
                visible_path(path.strip_prefix(start)?)?;
                names = names
                    .checked_sub(path.strip_prefix(start)?.as_os_str().len())
                    .context("Folder name budget exceeded")?;
                let md = info.is_file()
                    && path
                        .extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("md"));
                let file = open(&entry.path(), info.is_dir(), md)
                    .with_context(|| format!("Cannot verify {}", path.display()))?;
                ensure!(
                    dunce::canonicalize(entry.path())? == vault.root.join(&path),
                    "Indirect name in vault"
                );
                let id = identity(&file)?;
                let info = file.metadata()?;
                let note = if md {
                    let mut data = String::new();
                    file.take(remaining as u64 + 1)
                        .read_to_string(&mut data)
                        .with_context(|| format!("Cannot read Markdown in {}", path.display()))?;
                    remaining = remaining
                        .checked_sub(data.len())
                        .context("Folder checks support up to 16 MiB of Markdown")?;
                    Some(data)
                } else {
                    None
                };
                if info.is_dir() {
                    pending.push(path.clone());
                }
                let item = Item {
                    id,
                    changed: info.modified()?,
                    length: info.len(),
                    directory: info.is_dir(),
                    note,
                };
                ensure!(
                    items.insert(path, item).is_none(),
                    "Vault changed while scanning"
                );
            }
        }
        Ok(Self(items))
    }

    pub(super) fn verify_tree(&self, vault: &Vault, old: &Path, new: &Path) -> Result<()> {
        let mut moved = Self::walk(vault, new, new)?;
        for (path, item) in &self.0 {
            if let Ok(tail) = path.strip_prefix(old)
                && !tail.as_os_str().is_empty()
            {
                ensure!(
                    moved.0.remove(&new.join(tail)).as_ref() == Some(item),
                    "Contents changed"
                );
            }
        }
        ensure!(moved.0.is_empty(), "Unexpected new entries");
        Ok(())
    }

    pub(super) fn check_tab(&self, vault: &Vault, tab: &OpenFile) -> Result<()> {
        let path = &tab.path;
        let item = self
            .0
            .get(path)
            .context("Open file no longer appears in the vault")?;
        ensure!(
            !item.directory
                && item.note.as_ref().map(String::as_bytes)
                    == tab.note.as_ref().map(|(_, data)| data.as_slice()),
            "An open document changed. Check {} before moving folders",
            path.display()
        );
        if let Some((id, _)) = &tab.note {
            let mut pins = DirectoryPins::default();
            let dir = pin(&mut pins, vault, path.parent().context("Missing parent")?)?;
            let file = open(
                &dir.join(path.file_name().context("Missing filename")?),
                false,
                false,
            )?;
            ensure!(
                identity(&file)? == item.id && &crate::vault::presentation_id(&file)? == id,
                "Open note replaced. Inspect {}",
                path.display()
            );
        }
        Ok(())
    }

    pub(super) fn check(&self, old: &Path, target: Option<&Path>) -> Result<()> {
        ensure!(
            self.0.get(old).is_some_and(|item| item.directory),
            "Selected folder unavailable"
        );
        let project = |path: &Path| -> Option<PathBuf> {
            match path.strip_prefix(old) {
                Ok(tail) => Some(target?.join(tail)),
                Err(_) => Some(path.to_owned()),
            }
        };
        let mut before = Index::default();
        let mut after = Index::default();
        for (path, item) in &self.0 {
            if let Some(new) = target {
                ensure!(!below(path, new), "Destination already exists");
            }
            if let Some(new) = target
                && let Ok(suffix) = path.strip_prefix(old)
                && !suffix.as_os_str().is_empty()
            {
                visible_path(&new.join(suffix))?;
            }
            if item.directory {
                continue;
            }
            before.add(path, path)?;
            if let Some(projected) = project(path) {
                after.add(&projected, path)?;
            }
        }
        let mut budget = MAX_REFERENCES;
        let mut work: usize = 128 * 1024 * 1024;
        for (path, item) in &self.0 {
            let (Some(text), Some(moved)) = (&item.note, project(path)) else {
                continue;
            };
            let mut verify = |raw: &str, kind: Kind| -> Result<()> {
                budget = budget
                    .checked_sub(1)
                    .context("Too many references to check safely")?;
                let a = before.resolve(path, raw, kind)?;
                let b = after.resolve(&moved, raw, kind)?;
                ensure!(
                    a == b,
                    "This would change a reference in {} ({raw}). Update the link first",
                    path.display()
                );
                Ok(())
            };
            for line in text.lines() {
                if !line.contains('[') {
                    continue;
                }
                ensure!(
                    line.len() <= 16384,
                    "Line too long to check in {}",
                    path.display()
                );
                // Failed delimiter searches can examine a whole line per
                // candidate opening bracket. Bound pathological scans too.
                let delimiters = line
                    .bytes()
                    .filter(|b| matches!(b, b'[' | b'<' | b'(' | b'`'))
                    .count();
                work = work
                    .checked_sub(line.len().saturating_mul(delimiters))
                    .context("Too many link delimiters to check safely")?;
                // Use the same clickable syntax, including aliases and
                // fragments. Conservatively check examples in code too.
                use zorite_markdown::syntax::{LinkHit, links};
                for (span, hit) in links(line) {
                    if !line[span.clone()].starts_with('[') || line[..span.start].ends_with('!') {
                        continue;
                    }
                    match hit {
                        LinkHit::Page(name) => verify(&name, Kind::Wiki)?,
                        LinkHit::Url(name) => verify(&name, Kind::Note)?,
                        _ => (),
                    }
                }
                // Standalone/list/inline source images use the first ')'.
                // Also check Obsidian block embeds and untrimmed inline URLs.
                if line.contains("![") {
                    for (i, _) in line.match_indices("](") {
                        let tail = &line[i + 2..];
                        if let Some((src, _)) = tail.split_once(')') {
                            verify(src.trim(), Kind::Image)?;
                            if src.trim() != src {
                                verify(src, Kind::Image)?;
                            }
                        }
                    }
                    for (i, _) in line.match_indices("![[") {
                        if let Some((src, _)) = line[i + 3..].split_once("]]") {
                            verify(src, Kind::Image)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Note,
    Wiki,
    Image,
}

#[derive(Default)]
struct Index<'a> {
    files: BTreeMap<String, &'a Path>,
    names: BTreeMap<String, Option<&'a Path>>,
    wiki: BTreeMap<String, Option<&'a Path>>,
}

fn folded(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/").to_uppercase()
}

impl<'a> Index<'a> {
    fn add(&mut self, path: &Path, original: &'a Path) -> Result<()> {
        ensure!(
            self.files.insert(folded(path), original).is_none(),
            "Ambiguous file names"
        );
        let exact = path.file_name().unwrap().to_string_lossy();
        self.wiki
            .entry(exact.to_string())
            .and_modify(|v| *v = None)
            .or_insert(Some(original));
        let leaf = exact.to_lowercase();
        self.names
            .entry(leaf)
            .and_modify(|v| *v = None)
            .or_insert(Some(original));
        Ok(())
    }

    fn resolve(&self, path: &Path, raw: &str, kind: Kind) -> Result<Option<&'a Path>> {
        let raw = match kind {
            Kind::Image => raw,
            _ => {
                let plain = raw
                    .strip_prefix('<')
                    .and_then(|s| s.strip_suffix('>'))
                    .unwrap_or(raw);
                plain.split('#').next().unwrap()
            }
        };
        if raw.is_empty() || raw.contains(':') {
            return Ok(None);
        }
        let name = percent_encoding::percent_decode_str(raw).decode_utf8()?;
        ensure!(
            !name.contains('~'),
            "Cannot verify a possible short-name link in {}",
            path.display()
        );
        // The catalog deliberately omits dot directories. A local
        // Markdown link can still resolve into one from a visible note.
        ensure!(
            !name
                .split('/')
                .any(|part| part.starts_with('.') && part != "." && part != ".."),
            "Cannot verify a hidden link in {}",
            path.display()
        );
        let base = path.parent().unwrap();
        let lookup = |p: &Path| self.files.get(&folded(p)).copied();
        let unique = |s: &str| self.names.get(&s.to_lowercase()).copied().flatten();
        if matches!(kind, Kind::Image) {
            if !images::supported(Path::new(name.as_ref())) {
                return Ok(None);
            }
            let Ok(relative) = normalize(base, &name) else {
                return Ok(None);
            };
            return Ok(lookup(&relative)
                .or_else(|| {
                    normalize(Path::new(""), &name)
                        .ok()
                        .and_then(|p| lookup(&p))
                })
                .or_else(|| (!name.contains('/')).then(|| unique(&name)).flatten()));
        }
        let wiki = matches!(kind, Kind::Wiki);
        let mut result = if wiki {
            PathBuf::new()
        } else {
            base.to_path_buf()
        };
        for part in name.split('/') {
            match part {
                "." | "" => (),
                ".." => {
                    if !result.pop() {
                        return Ok(None);
                    }
                }
                _ => result.push(part),
            }
        }
        if result.extension().is_none() {
            result.set_extension("md");
        }
        if wiki && !name.contains('/') {
            return Ok(self
                .wiki
                .get(result.to_string_lossy().as_ref())
                .copied()
                .flatten());
        }
        Ok(lookup(&result))
    }
}
