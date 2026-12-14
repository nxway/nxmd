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
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Protected {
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
        && !path.components().any(|c| matches!(c, std::path::Component::ParentDir))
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

pub(crate) fn decode(bytes: &[u8]) -> Result<(Session, Option<Vec<Folders>>)> {
    ensure!(
        bytes.len() <= MAX_SESSION
            && bytes.iter().find(|c| !c.is_ascii_whitespace()) == Some(&b'{'),
        "Expected a bounded session object"
    );
    // Parse the original bytes with typed structs. Parsing via a Value first
    // would silently drop duplicate keys, including escaped equivalents.
    let (session, records) = if let Ok(s) = serde_json::from_slice::<Session>(bytes) {
        (s, None)
    } else {
        let s: Protected = serde_json::from_slice(bytes).context("Unrecognized session format")?;
        ensure!(s.version == 2, "Unsupported session version");
        // serde also permits positional arrays for structs. Require objects.
        let shape: serde_json::Value = serde_json::from_slice(bytes)?;
        ensure!(
            shape["vault"].is_object()
                && shape["vault"]["explorer"]
                    .as_array()
                    .is_some_and(|v| v.iter().all(|entry| entry.is_object())),
            "Expected named vault fields"
        );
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
    Ok((session, records))
}

pub(crate) fn encode(s: &Session, explorer: Option<&[Folders]>) -> Result<Vec<u8>> {
    let bytes = if let Some(records) = explorer {
        validate_folders(records)?;
        serde_json::to_vec_pretty(&Protected {
            version: 2,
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
