//! Per-installation folder preferences. The catalog belongs to one workspace
//! vault epoch. Its initial root-only publication permits real user input.
use super::*;
use anyhow::{Result, ensure};
use nxmd::catalog::Snapshot;
use nxmd::folder::{self, Folder, below};
use std::collections::BTreeSet;
mod actions;
mod view;

struct Inline {
    field: Entity<EditorState>,
    scroll: ScrollHandle,
    _subscription: Subscription,
    path: PathBuf,
    operation: Operation,
    error: Option<String>,
}

enum Operation {
    Create { directory: bool },
    Note(actions::NoteMove),
    Folder { source: Folder, moving: bool },
}

struct Recents {
    paths: Vec<PathBuf>,
    index: usize,
    return_to: Option<FocusHandle>,
    scroll: ScrollHandle,
    error: Option<String>,
}

#[derive(Default)]
pub(super) struct Restore {
    pub(super) identity: Option<String>,
    pending: BTreeSet<PathBuf>,
    pub(super) selected: Option<PathBuf>,
    pub(super) reveal: bool,
    inline: Option<Inline>,
    recents: Option<Recents>,
    fenced: bool,
    pub(super) revoked: bool,
    busy: bool,
}

impl Workspace {
    pub(super) fn explorer_prompt(&self) -> bool {
        self.explorer.inline.is_some() || self.explorer.recents.is_some()
    }

    pub(super) fn mount_explorer(&mut self) {
        self.expanded.clear();
        self.menu = None;
        self.explorer = Restore::default();
        if let Some(vault) = &self.vault
            && let Ok(key) = vault.explorer_identity().inspect_err(|error| {
                log::warn!("Cannot verify vault identity: {error:#}");
            })
        {
            if let Some(saved) = self.publisher.expansion(&vault.root, &key) {
                self.explorer.pending.extend(saved.iter().cloned());
            }
            self.explorer.identity = Some(key);
        }
    }

    pub(super) fn verified_explorer(&mut self) -> bool {
        let Some(key) = self.explorer.identity.as_ref() else {
            return false;
        };
        if self
            .vault
            .as_ref()
            .and_then(|v| v.explorer_identity().ok())
            .as_ref()
            == Some(key)
        {
            return true;
        }
        // Never rebind this epoch to a substitution, even if the path returns.
        // Keep the original root and editors for portable draft protection.
        self.explorer = Restore {
            revoked: true,
            fenced: true,
            ..Restore::default()
        };
        if let Some(catalog) = &mut self.catalog {
            catalog.revoke();
        }
        self.vault_id = VaultId::new();
        self.navigation.take();
        self.history = History::default();
        self.forget_closed_below(Path::new(""), None);
        self.quick_open.take();
        if let Some(search) = &mut self.vault_search {
            search.revoke();
        }
        self.menu = None;
        self.images.borrow_mut().invalidate();
        self.entries.clear();
        self.expanded.clear();
        self.status = "Vault changed or unavailable. Reopen the vault.".into();
        false
    }

    /// An installation that never had an identity may still support ordinary
    /// file operations. A lost identity is sticky until an explicit reopen.
    pub(super) fn check_vault(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.explorer.revoked
            && (self.explorer.identity.is_none() || self.verified_explorer())
        {
            return true;
        }
        self.dismiss_vault_search(cx);
        self.status = "Vault changed or unavailable. Keep any drafts and reopen the vault.".into();
        cx.notify();
        false
    }

    pub(super) fn restore_folders(&mut self, epoch: VaultId, snapshot: &Snapshot) {
        if self.folder_busy()
            || self.vault_id != epoch
            || !self.verified_explorer()
            || !snapshot.ready
        {
            return;
        }
        let clean = snapshot.error.is_none()
            && snapshot.unreadable.is_empty()
            && snapshot.directories.contains_key(Path::new(""));
        let Some(vault) = self.vault.as_ref() else {
            return;
        };
        let missing = |path: &Path| {
            clean && !snapshot.directories.contains_key(path) && vault.confirm_missing_folder(path)
        };
        let mut pruned = false;
        self.explorer.pending.retain(|path| {
            if snapshot.directories.contains_key(path) {
                self.expanded.insert(path.clone());
                false
            } else if missing(path) {
                pruned = true;
                false
            } else {
                true
            }
        });
        if clean {
            self.expanded.retain(|path| {
                let drop = missing(path);
                pruned |= drop;
                !drop
            });
        }
        if pruned {
            self.save_folders();
        }
    }

    fn save_folders(&mut self) {
        if self.publisher.legacy() {
            return;
        }
        let (Some(vault), Some(key)) = (&self.vault, &self.explorer.identity) else {
            self.status = "Folder changes are temporary · reopen a verified local vault".into();
            return;
        };
        let mut paths = self.explorer.pending.clone();
        paths.extend(self.expanded.iter().cloned());
        match self
            .publisher
            .remember(&self.session, &vault.root, key, paths.into_iter().collect())
        {
            Ok(()) => self.persist(),
            Err(e) => self.status = format!("Folder changes are temporary: {e}"),
        }
    }

    pub(super) fn toggle_directory(&mut self, epoch: VaultId, path: &Path) {
        if self.folder_busy() || self.vault_id != epoch {
            return;
        }
        if self.explorer.identity.is_some() && !self.verified_explorer() {
            self.rebuild_tree();
            return;
        }
        // Remove even on the first click. Returning to the original visual
        // state before readiness must not resurrect the stored expansion.
        self.explorer.pending.remove(path);
        if !self.expanded.remove(path) {
            self.expanded.insert(path.to_owned());
        }
        self.rebuild_tree();
        self.save_folders();
    }

    pub(super) fn enable_folders(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || self.close_prompt || self.publisher.remembers_views() {
            return;
        }
        self.dialog_busy = true;
        let epoch = self.vault_id;
        let question = window.prompt(
            PromptLevel::Warning,
            "Remember reading positions?",
            Some("Remember folders, carets and compatible views. Upgrade to workspace v5 and keep a backup of session.json. Older NXMD versions cannot open the upgraded profile."),
            &[
                PromptButton::cancel("Cancel"),
                PromptButton::new("Upgrade workspace"),
            ],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let answer = question.await;
            let _ = this.update(cx, |this, cx| {
                this.dialog_busy = false;
                if matches!(answer, Ok(1)) && this.vault_id == epoch {
                    let initial = if !this.expanded.is_empty() && this.verified_explorer() {
                        let mut paths = this.expanded.iter().cloned().collect::<Vec<_>>();
                        paths.sort();
                        this.vault
                            .as_ref()
                            .zip(this.explorer.identity.as_deref())
                            .map(|(v, key)| (v.root.as_path(), key, paths))
                    } else {
                        None
                    };
                    if let Err(error) =
                        this.publisher
                            .upgrade(&this.portable, &this.session, initial)
                    {
                        this.status = format!("Workspace upgrade unavailable: {error}");
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(all(test, feature = "navigation-tests"))]
mod tests;
