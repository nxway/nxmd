use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Core workspace. An unversioned session can omit fields (the original defaults).
#[derive(Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Session {
    pub vault: Option<PathBuf>,
    pub recent: Vec<PathBuf>,
    pub tabs: Vec<PathBuf>,
    pub active: usize,
    pub sidebar_width: f32,
    pub sidebar_visible: bool,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            vault: None,
            recent: vec![],
            tabs: vec![],
            active: 0,
            sidebar_width: 256.,
            sidebar_visible: true,
        }
    }
}

// One bounded input, including whitespace. Optional expansion has a separate
// budget. Never make a core field fit by shortening a list.
pub(crate) const MAX_SESSION: usize = 8 * 1024 * 1024;
const MAX_EXPANSION: usize = 512 * 1024;
const MAX_PATHS: usize = 8192;
const MAX_VAULTS: usize = 32;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Folders {
    pub root: PathBuf,
    pub identity: String,
    pub expanded: Vec<PathBuf>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Vaults {
    // Even when empty this object must reject a PathBuf reader. Missing and
    // explicit null are distinct in the new format.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    current: Option<PathBuf>,
    explorer: Vec<Folders>,
}
/// The normal outer rectangle in logical pixels relative to the work area.
/// A minimized window has no persisted state of its own.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Placement {
    pub display: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub maximized: bool,
}

impl Placement {
    fn validate(&self) -> Result<()> {
        ensure!(
            !self.display.is_empty()
                && self.display.len() <= 64
                && !self.display.contains(char::is_control)
                && self.width > 0
                && self.height > 0,
            "Invalid normal window geometry or display"
        );
        Ok(())
    }
}

// Missing belongs to v2 only. v3 must contain either null or a complete object.
pub(crate) type WindowField = Option<Option<Placement>>;

fn present_window<'de, D: serde::Deserializer<'de>>(d: D) -> Result<WindowField, D::Error> {
    Option::<Placement>::deserialize(d).map(Some)
}

/// Optional presentation data has no document authority of its own.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub anchor: usize,
    pub clip: i16,
    pub geometry: u64,
}

fn present_view<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<View>, D::Error> {
    View::deserialize(d).map(Some)
}

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Caret {
    pub vault: String,
    pub path: PathBuf,
    pub file: String,
    pub sha256: String,
    pub offset: usize,
    #[serde(
        default,
        deserialize_with = "present_view",
        skip_serializing_if = "Option::is_none"
    )]
    pub view: Option<View>,
}

pub(crate) const MAX_CARETS: usize = 1024;
pub(crate) const CARET_BYTES: usize = 512 * 1024;

fn validate_carets(values: &[Caret], views: bool) -> Result<()> {
    ensure!(
        values.len() <= MAX_CARETS && serde_json::to_vec(values)?.len() <= CARET_BYTES,
        "Caret metadata exceeds limit"
    );
    let mut keys = BTreeSet::new();
    for c in values {
        if let Some(view) = c.view {
            ensure!(
                views && (-30000..10000).contains(&view.clip) && view.anchor <= c.offset,
                "Invalid workspace viewport"
            );
        }
        let path = c.path.to_str().context("Unsupported note encoding")?;
        ensure!(
            [&c.vault, &c.file, &c.sha256].iter().all(|s| s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()))
                && path
                    .split(['/', '\\'])
                    .all(|x| !x.is_empty() && x != "." && x != ".." && !x.contains('\0'))
                && c.path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
                && keys.insert((&c.vault, &c.path)),
            "Invalid or duplicate document location"
        );
        crate::vault::validate_relative(&c.path)?;
    }
    Ok(())
}

#[derive(Default, Clone)]
pub(crate) struct Metadata {
    pub window: WindowField,
    pub carets: Option<Vec<Caret>>,
    pub views: bool,
}
impl Metadata {
    pub fn upgraded(&self) -> Self {
        Self {
            window: self.window.clone().or(Some(None)),
            carets: Some(self.carets.clone().unwrap_or_default()),
            views: true,
        }
    }
}

fn present_carets<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Vec<Caret>>, D::Error> {
    Vec::deserialize(d).map(Some)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Protected {
    #[serde(
        default,
        deserialize_with = "present_window",
        skip_serializing_if = "Option::is_none"
    )]
    window: WindowField,
    #[serde(
        default,
        deserialize_with = "present_carets",
        skip_serializing_if = "Option::is_none"
    )]
    carets: Option<Vec<Caret>>,
    version: u32,
    vault: Vaults,
    recent: Vec<PathBuf>,
    tabs: Vec<PathBuf>,
    active: usize,
    sidebar_width: f32,
    sidebar_visible: bool,
}

pub(crate) fn read_limited(file: &std::fs::File) -> Result<Vec<u8>> {
    ensure!(
        file.metadata()?.len() <= MAX_SESSION as u64,
        "Session exceeds 8 MiB"
    );
    let mut bytes = Vec::new();
    file.take(MAX_SESSION as u64 + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= MAX_SESSION, "Session exceeds 8 MiB");
    Ok(bytes)
}

fn valid_root(path: &Path) -> bool {
    path.is_absolute()
        && !path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        && path.to_str().is_some_and(|s| !s.contains('\0'))
}

pub(crate) fn validate_folders(records: &[Folders]) -> Result<()> {
    ensure!(
        records.len() <= MAX_VAULTS,
        "Too many saved Explorer vaults"
    );
    let mut roots = BTreeSet::new();
    let mut count = 0;
    for r in records {
        ensure!(
            valid_root(&r.root) && roots.insert(&r.root),
            "Invalid or duplicate Explorer root"
        );
        ensure!(
            r.identity.len() == 64
                && r.identity
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "Invalid vault identity"
        );
        count += r.expanded.len();
        ensure!(count <= MAX_PATHS, "Too many expanded directories");
        let mut paths = BTreeSet::new();
        for path in &r.expanded {
            let text = path.to_str().context("Unsupported directory encoding")?;
            ensure!(
                !text.is_empty()
                    && text
                        .split(['/', '\\'])
                        .all(|c| !c.is_empty() && !c.starts_with('.'))
                    && paths.insert(path),
                "Invalid or duplicate expanded path"
            );
            crate::vault::validate_relative(path)?;
        }
    }
    ensure!(
        serde_json::to_vec(records)?.len() <= MAX_EXPANSION,
        "Explorer metadata exceeds 512 KiB"
    );
    Ok(())
}

pub(crate) fn decode(bytes: &[u8]) -> Result<(Session, Option<Vec<Folders>>, Metadata)> {
    ensure!(
        bytes.len() <= MAX_SESSION
            && bytes.iter().find(|c| !c.is_ascii_whitespace()) == Some(&b'{'),
        "Expected a bounded session object"
    );
    // Parse the original bytes with typed structs. Parsing via a Value first
    // would silently drop duplicate keys, including escaped equivalents.
    let (session, records, meta) = if let Ok(s) = serde_json::from_slice::<Session>(bytes) {
        (s, None, Metadata::default())
    } else {
        let s: Protected = serde_json::from_slice(bytes).context("Unrecognized session format")?;
        ensure!(
            matches!(
                (s.version, s.window.is_some(), s.carets.is_some()),
                (2, false, false) | (3, true, false) | (4 | 5, true, true)
            ),
            "Unsupported session version or incompatible fields"
        );
        // serde also permits positional arrays for structs. Require objects.
        let shape: serde_json::Value = serde_json::from_slice(bytes)?;
        ensure!(
            shape["vault"].is_object()
                && shape["vault"]["explorer"]
                    .as_array()
                    .is_some_and(|v| v.iter().all(|entry| entry.is_object())),
            "Expected named vault fields"
        );
        if let Some(Some(window)) = &s.window {
            ensure!(shape["window"].is_object(), "Expected named window fields");
            window.validate()?;
        }
        if let Some(carets) = &s.carets {
            ensure!(
                shape["carets"].as_array().is_some_and(|v| v
                    .iter()
                    .all(|c| c.is_object() && c.get("view").is_none_or(|v| v.is_object()))),
                "Expected named caret fields"
            );
            validate_carets(carets, s.version == 5)?;
        }
        validate_folders(&s.vault.explorer)?;
        (
            Session {
                vault: s.vault.current,
                recent: s.recent,
                tabs: s.tabs,
                active: s.active,
                sidebar_width: s.sidebar_width,
                sidebar_visible: s.sidebar_visible,
            },
            Some(s.vault.explorer),
            Metadata {
                window: s.window,
                carets: s.carets,
                views: s.version == 5,
            },
        )
    };
    ensure!(
        session.sidebar_width.is_finite() && session.active < session.tabs.len().max(1),
        "Invalid session width or active tab"
    );
    ensure!(
        session.vault.as_deref().is_none_or(valid_root)
            && session.recent.iter().all(|p| valid_root(p)),
        "Invalid vault path"
    );
    for tab in &session.tabs {
        ensure!(!tab.as_os_str().is_empty(), "Empty tab path");
        crate::vault::validate_relative(tab)?;
    }
    Ok((session, records, meta))
}

#[cfg(test)]
pub(crate) fn encode(s: &Session, explorer: Option<&[Folders]>) -> Result<Vec<u8>> {
    serialize(s, explorer, &Metadata::default())
}

pub(crate) fn serialize(
    s: &Session,
    explorer: Option<&[Folders]>,
    meta: &Metadata,
) -> Result<Vec<u8>> {
    ensure!(
        meta.window.is_none() || explorer.is_some(),
        "Unprotected window data"
    );
    if let Some(Some(value)) = &meta.window {
        value.validate()?;
    }
    if let Some(values) = &meta.carets {
        ensure!(meta.window.is_some(), "Incomplete caret workspace");
        validate_carets(values, meta.views)?;
    }
    let bytes = if let Some(records) = explorer {
        validate_folders(records)?;
        serde_json::to_vec_pretty(&Protected {
            version: if meta.views {
                5
            } else if meta.carets.is_some() {
                4
            } else if meta.window.is_some() {
                3
            } else {
                2
            },
            window: meta.window.clone(),
            carets: meta.carets.clone(),
            vault: Vaults {
                current: s.vault.clone(),
                explorer: records.to_vec(),
            },
            recent: s.recent.clone(),
            tabs: s.tabs.clone(),
            active: s.active,
            sidebar_width: s.sidebar_width,
            sidebar_visible: s.sidebar_visible,
        })?
    } else {
        serde_json::to_vec_pretty(s)?
    };
    ensure!(bytes.len() <= MAX_SESSION, "Session exceeds 8 MiB");
    Ok(bytes)
}

impl Session {
    pub fn load(path: &Path) -> Result<Self> {
        match std::fs::File::open(path) {
            Ok(file) => Ok(decode(&read_limited(&file)?)?.0),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_sessions_keep_sidebar_defaults() {
        let s: Session = serde_json::from_str(r#"{"tabs":["n.md"],"active":0}"#).unwrap();
        assert!(s.sidebar_visible);
        assert_eq!(s.sidebar_width, 256.);
        let restored: Session = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        assert_eq!(restored.tabs, s.tabs);
    }
}
