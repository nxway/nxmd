//! Workspace document navigation. Requests may cross an async boundary;
//! they contain no GPUI entity handle or mutable document state.
use super::*;
use std::{
    cell::Cell,
    fmt,
    io::ErrorKind,
    sync::atomic::{AtomicU64, Ordering},
};
use zorite_editor::RevealResult;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct VaultId(u64);
impl VaultId {
    pub(super) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

#[derive(Clone)]
pub struct DocumentRequest {
    vault: VaultId,
    path: PathBuf,
    intent: Intent,
}

#[derive(Clone)]
enum Intent {
    Open,
    Focus,
    Restore,
    Jump { revision: Revision, offset: usize },
}

#[derive(Clone)]
enum Revision {
    Live(EntityId, u64),
    File(String), // fingerprint of exact UTF-8 bytes in the worker's snapshot
}
impl DocumentRequest {
    pub(super) fn focus_existing(mut self) -> Self {
        self.intent = Intent::Focus;
        self
    }
    pub(super) fn restore(mut self) -> Self {
        self.intent = Intent::Restore;
        self
    }
    /// The worker keeps the request it received along with the bytes it searched.
    pub fn at_file_offset(mut self, fingerprint: String, offset: usize) -> Self {
        self.intent = Intent::Jump {
            revision: Revision::File(fingerprint),
            offset,
        };
        self
    }
}

/// A live note incarnation and its revision. Workers may retain this value
/// alongside immutable input and attach an offset when returning a result.
#[derive(Clone)]
pub struct LiveDocument {
    document: DocumentRequest,
    editor: EntityId,
    revision: u64,
}
impl LiveDocument {
    pub fn at(&self, offset: usize) -> DocumentRequest {
        DocumentRequest {
            intent: Intent::Jump {
                revision: Revision::Live(self.editor, self.revision),
                offset,
            },
            ..self.document.clone()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JumpStatus {
    AwaitingLayout,
    Visible,
    Cancelled,
    Unavailable,
}

/// Read-only completion handle. Superseding or dropping the workspace cancels it.
#[derive(Clone, Debug)]
pub struct JumpReceipt(Rc<Cell<JumpStatus>>);
impl JumpReceipt {
    pub fn status(&self) -> JumpStatus {
        self.0.get()
    }
}
pub(super) struct PendingJump {
    editor: EntityId,
    revision: u64,
    offset: usize,
    result: Rc<Cell<JumpStatus>>,
}
impl Drop for PendingJump {
    fn drop(&mut self) {
        if self.result.get() == JumpStatus::AwaitingLayout {
            self.result.set(JumpStatus::Cancelled);
        }
    }
}

#[derive(Debug)]
pub struct Opened {
    pub tab: usize,
    pub reused: bool,
    pub jump: Option<JumpReceipt>,
}

#[derive(Debug)]
pub enum NavigationError {
    PreviousVault,
    Missing,
    Unsupported,
    Stale,
    InvalidPath(anyhow::Error),
    Load(anyhow::Error),
}
impl fmt::Display for NavigationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PreviousVault => write!(f, "The vault has changed"),
            Self::Missing => write!(f, "Document no longer exists"),
            Self::Unsupported => write!(f, "Unsupported document or location"),
            Self::Stale => write!(f, "Source location is no longer valid"),
            Self::InvalidPath(e) => write!(f, "Invalid vault path: {e:#}"),
            Self::Load(e) => write!(f, "Cannot open document: {e:#}"),
        }
    }
}
impl std::error::Error for NavigationError {}

impl Workspace {
    pub(super) fn install_vault(
        &mut self,
        vault: Vault,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.navigation.take();
        self.vault_id = VaultId::new();
        self.catalog = Some(nxmd::catalog::Catalog::new(vault.clone()));
        self.catalog_revision = 0;
        self.image_revision = 0;
        self.images.borrow_mut().invalidate();
        self.vault = Some(vault);
        self.tabs.clear();
        self.active = 0;
        self.expanded.clear();
        window.focus(&self.focus, cx);
    }

    pub fn document(&self, path: PathBuf) -> DocumentRequest {
        DocumentRequest {
            vault: self.vault_id,
            path,
            intent: Intent::Open,
        }
    }

    /// Capture before dispatching asynchronous work on a live document.
    pub fn live_document(&self, tab: usize, cx: &App) -> Option<LiveDocument> {
        let tab = self.tabs.get(tab)?;
        let editor = tab.editor()?;
        Some(LiveDocument {
            document: self.document(tab.path.clone()),
            editor: editor.entity_id(),
            revision: editor.read(cx).source_revision()?,
        })
    }

    pub fn navigate(
        &mut self,
        request: DocumentRequest,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<Opened, NavigationError> {
        let restoring = matches!(request.intent, Intent::Restore);
        let result = self.resolve_document(request, w, cx);
        if !restoring && let Err(e) = &result {
            self.status = e.to_string();
            cx.notify();
        }
        result
    }

    fn resolve_document(
        &mut self,
        request: DocumentRequest,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<Opened, NavigationError> {
        use NavigationError::*;
        if request.vault != self.vault_id {
            return Err(PreviousVault);
        }
        let vault = self.vault.as_ref().ok_or(Missing)?;
        let mut path = request.path;
        let mut existing = self.tabs.iter().position(|t| t.path == path);
        if existing.is_none() {
            if matches!(
                request.intent,
                Intent::Jump {
                    revision: Revision::Live(..),
                    ..
                }
            ) {
                return Err(Stale);
            }
            if matches!(request.intent, Intent::Focus) {
                return Err(Missing);
            }
            let resolved = vault.resolve(&path).map_err(InvalidPath)?;
            let canonical = dunce::canonicalize(resolved).map_err(|e| {
                if e.kind() == ErrorKind::NotFound {
                    Missing
                } else {
                    Load(e.into())
                }
            })?;
            path = canonical
                .strip_prefix(&vault.root)
                .map_err(|e| InvalidPath(e.into()))?
                .into();
            if !(path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                || nxmd::images::supported(&path))
            {
                return Err(Unsupported);
            }
            existing = self.tabs.iter().position(|t| t.path == path);
            if existing.is_none() && !canonical.is_file() {
                return Err(Unsupported);
            }
        }
        let new_tab = if existing.is_none() {
            Some(self.load_tab(path, w, cx).map_err(Load)?)
        } else {
            None
        };
        let index = existing.unwrap_or(self.tabs.len());
        let tab = new_tab.as_ref().unwrap_or_else(|| &self.tabs[index]);
        let pending = if let Intent::Jump { revision, offset } = &request.intent {
            let TabContent::Markdown { editor, doc, .. } = &tab.content else {
                return Err(Unsupported);
            };
            let state = editor.read(cx);
            let live = state.source_revision().ok_or(Stale)?;
            let matches = match revision {
                Revision::Live(id, rev) => *id == editor.entity_id() && live == *rev,
                Revision::File(hash) => {
                    if state.committed_text().as_bytes() == doc.baseline() {
                        doc.baseline_digest() == hash
                    } else {
                        nxmd::recovery::fingerprint(state.committed_text().as_bytes()) == *hash
                    }
                }
            };
            if !matches || !state.accepts_source_offset(*offset) {
                return Err(Stale);
            }
            Some(PendingJump {
                editor: editor.entity_id(),
                revision: live,
                offset: *offset,
                result: Rc::new(Cell::new(JumpStatus::AwaitingLayout)),
            })
        } else {
            None
        };
        if let Some(new) = new_tab {
            self.tabs.push(new)
        }
        let jump = pending.as_ref().map(|p| JumpReceipt(p.result.clone()));
        if !matches!(request.intent, Intent::Restore) {
            self.navigation = pending;
            let changed = self.active != index || existing.is_none();
            self.active = index;
            self.menu = None;
            self.focus_active(w, cx);
            if let Some(p) = &self.navigation {
                self.tabs[index]
                    .editor()
                    .unwrap()
                    .update(cx, |e, cx| e.place_source_caret(p.offset, cx));
            }
            if changed {
                self.persist()
            }
            cx.notify();
        }
        Ok(Opened {
            tab: index,
            reused: existing.is_some(),
            jump,
        })
    }

    /// Storage has already completed a no-overwrite move of this saved note.
    /// Keep the editor and its history; relative embeds resolve from its new path.
    pub(super) fn retarget_moved_note(
        &mut self,
        index: usize,
        path: PathBuf,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<Opened, NavigationError> {
        self.navigation.take();
        let tab = &mut self.tabs[index];
        let TabContent::Markdown { doc, editor, .. } = &mut tab.content else {
            return Err(NavigationError::Unsupported);
        };
        self.images.borrow_mut().close(&tab.path);
        doc.path = path.clone();
        tab.path = path.clone();
        tab.slot = None;
        let editor = editor.clone();
        editor.update(cx, |e, cx| {
            self.bind_note_images(e, &path);
            e.refresh_images(cx);
        });
        let was_active = self.active == index;
        let opened = self.navigate(self.document(path), w, cx)?;
        if was_active {
            self.persist();
        }
        Ok(opened)
    }

    pub(super) fn cancel_inactive_jump(&mut self) {
        if self.navigation.as_ref().is_some_and(|p| {
            self.tabs
                .get(self.active)
                .and_then(Tab::editor)
                .map(Entity::entity_id)
                != Some(p.editor)
        }) {
            self.navigation.take();
        }
    }

    /// Queue at most one callback from the host render that contains the editor.
    /// Every retry follows another render, including after scrolling. The callback
    /// reads the current pending request; it never captures an editor or a target.
    pub(super) fn schedule_jump_frame(&mut self, w: &Window, cx: &mut Context<Self>) {
        if self.navigation.is_none() || self.frame_queued {
            return;
        }
        self.frame_queued = true;
        let workspace = cx.weak_entity();
        w.defer(cx, move |w, cx| {
            let _ = workspace.update(cx, |s, cx| {
                s.frame_queued = false;
                s.cancel_inactive_jump();
                let Some(p) = s.navigation.take() else { return };
                let editor = s.tabs[s.active].editor().unwrap();
                if editor.read(cx).source_revision() != Some(p.revision) {
                    return;
                }
                match editor.update(cx, |e, cx| e.reveal_source_caret(p.offset, w, cx)) {
                    RevealResult::Visible => p.result.set(JumpStatus::Visible),
                    RevealResult::Interrupted => p.result.set(JumpStatus::Cancelled),
                    RevealResult::Unavailable => p.result.set(JumpStatus::Unavailable),
                    RevealResult::AwaitPaint => {
                        s.navigation = Some(p);
                        cx.notify();
                    }
                }
            });
        });
    }
}

#[cfg(all(test, feature = "navigation-tests"))]
#[path = "navigation_tests.rs"]
mod navigation_tests;
