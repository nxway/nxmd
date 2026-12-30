//! Resolve a deliberate source-link gesture within its active vault lifetime.
use super::*;
use anyhow::{Result, bail, ensure};
use std::path::Component;

fn decode(s: &str) -> Result<String> {
    for (i, _) in s.match_indices('%') {
        ensure!(
            s.as_bytes()
                .get(i + 1..i + 3)
                .is_some_and(|pair| pair.iter().all(u8::is_ascii_hexdigit)),
            "Invalid percent escape"
        );
    }
    Ok(percent_encoding::percent_decode_str(s)
        .decode_utf8()?
        .into_owned())
}

fn note_path(origin: &Path, name: &str, wiki: bool) -> Result<PathBuf> {
    ensure!(
        !name.starts_with('/') && !name.contains(['\\', ':']) && !matches!(name.rsplit('/').next(), Some("" | "." | "..")),
        "Expected a relative note path"
    );
    let mut path = if wiki {
        PathBuf::new()
    } else {
        origin.parent().unwrap_or(Path::new("")).to_owned()
    };
    for part in Path::new(name).components() {
        match part {
            Component::Normal(n) => path.push(n),
            Component::CurDir => (),
            Component::ParentDir => ensure!(path.pop(), "Path leaves the vault"),
            _ => bail!("Expected a relative note path"),
        }
    }
    if path.extension().is_none() {
        path.set_extension("md");
    }
    ensure!(
        path.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md")),
        "Only Markdown notes are supported"
    );
    Ok(path)
}

fn heading_offset(text: &str, heading: &str) -> Result<usize> {
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    zorite_markdown::syntax::find_heading_line(body, heading)
        .map(|offset| text.len() - body.len() + offset)
        .context("Heading not found")
}

impl Workspace {
    fn live_heading_request(&self, tab: usize, heading: &str, cx: &App) -> Result<DocumentRequest> {
        let live = self.live_document(tab, cx).context("Target has provisional input")?;
        let source = self.tabs[tab].editor().unwrap().read(cx).committed_text();
        Ok(live.at(heading_offset(source, heading)?))
    }

    pub(in crate::ui) fn follow_local_link(
        &mut self,
        raw: &str,
        wiki: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        ensure!(!self.is_single(), "Open the folder as a vault (Ctrl+O) to follow note links");
        ensure!(!self.explorer.revoked, "Reopen the vault first");
        let origin = &self.tabs.get(self.active).context("No active note")?.path;
        let raw = if wiki {
            raw
        } else {
            raw.strip_prefix('<')
                .and_then(|s| s.strip_suffix('>'))
                .unwrap_or(raw)
        };
        let (name, anchor) = raw
            .split_once('#')
            .map_or((raw, None), |(n, a)| (n, Some(a)));
        let name = decode(name)?;
        let anchor = anchor.map(decode).transpose()?;
        ensure!(
            anchor
                .as_ref()
                .is_none_or(|a| !a.is_empty() && !a.starts_with('^')),
            "Expected a heading name"
        );
        if name.is_empty() {
            let request = self.live_heading_request(self.active, anchor.as_deref().context("Empty link")?, cx)?;
            self.navigate(request, w, cx)?;
            return Ok(());
        }
        let mut path = note_path(origin, &name, wiki)?;
        if wiki && !name.contains('/') {
            let cat = self
                .catalog
                .as_ref()
                .context("Catalog unavailable")?
                .snapshot();
            ensure!(
                cat.ready && cat.error.is_none() && cat.unreadable.is_empty(),
                "Catalog incomplete"
            );
            let filename = path.file_name().context("Expected a note name")?;
            let mut candidates = cat
                .directories
                .values()
                .flat_map(|entries| entries.iter())
                .filter(|e| !e.directory)
                .map(|e| &e.path)
                .chain(self.tabs.iter().filter(|t| t.single.is_none()).map(|t| &t.path))
                .filter(|p| p.file_name() == Some(filename));
            let first = candidates.next().context("No matching note")?;
            ensure!(
                candidates.all(|p| p == first),
                "Ambiguous note name; use its vault-relative path"
            );
            path = first.clone();
        }
        let vault = self.vault.as_ref().context("No active vault")?;
        let resolved = vault.resolve(&path)?;
        match dunce::canonicalize(resolved) {
            Ok(p) => path = p.strip_prefix(&vault.root)?.to_owned(),
            Err(e)
                if e.kind() == ErrorKind::NotFound && self.tabs.iter().any(|t| t.path == path) => {}
            Err(e) => return Err(e.into()),
        }
        ensure!(
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                && !path
                    .components()
                    .any(|c| c.as_os_str().eq_ignore_ascii_case(".nxmd-trash")),
            "Unsupported target"
        );
        if let Some(heading) = anchor {
            if let Some(i) = self.tabs.iter().position(|t| t.path == path) {
                let request = self.live_heading_request(i, &heading, cx)?;
                self.navigate(request, w, cx)?;
            } else {
                let file = self.snapshot_reader().context("No active vault")?.read(&path)?;
                ensure!(file.target == path, "Link target changed");
                let request = file.at(heading_offset(file.text(), &heading)?);
                self.resolve_document(request, Some(file), RevealTarget::Caret, w, cx)?;
            }
        } else if self.tabs.iter().any(|t| t.path == path) {
            self.navigate(self.document(path), w, cx)?;
        } else {
            let file = self.snapshot_reader().context("No active vault")?.read(&path)?;
            ensure!(file.target == path, "Link target changed");
            self.resolve_document(self.document(path), Some(file), RevealTarget::Caret, w, cx)?;
        }
        Ok(())
    }
}
