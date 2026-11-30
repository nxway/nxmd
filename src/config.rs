use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[derive(Serialize, Deserialize)]
#[serde(default)]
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
impl Session {
    pub fn load(path: &std::path::Path) -> anyhow::Result<Self> {
        match std::fs::read(path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }
    pub fn save_to(&self, p: &std::path::Path) -> anyhow::Result<()> {
        use std::io::Write;
        std::fs::create_dir_all(p.parent().unwrap())?;
        let mut temp = tempfile::NamedTempFile::new_in(p.parent().unwrap())?;
        temp.write_all(&serde_json::to_vec_pretty(self)?)?;
        temp.as_file().sync_all()?;
        temp.persist(p).map_err(|e| e.error)?;
        Ok(())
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
