//! Explorer mutations use the same verified note move as the native picker.
use super::*;

pub(in crate::ui) type NoteMove = (std::fs::File, Entity<EditorState>, u64);

impl Workspace {
    pub(in crate::ui) fn prepare_note_move(
        &mut self,
        vault: &Vault,
        cx: &mut Context<Self>,
    ) -> Option<NoteMove> {
        let Some(tab) = self.tabs.get(self.active) else {
            return None;
        };
        let TabContent::Markdown { doc, editor, .. } = &tab.content else {
            return None;
        };
        if editor.read(cx).source_revision().is_none() {
            self.status = "Finish input before moving the note.".into();
            cx.notify();
            return None;
        }
        // Only a new, explicit Move may clear a pre-rename dispute, and
        // only after the actual original and saved bytes are back.
        // A successful but unverified rename has no such retry path.
        if tab.move_block == Some(MoveBlock::Unverified)
            || vault.checked_move_source(doc).is_err()
            || (tab.move_block == Some(MoveBlock::Source) && vault.verify(doc).is_err())
            || !self.verified_explorer()
        {
            self.refuse_move_source(self.active);
            cx.notify();
            return None;
        }
        self.tabs[self.active].move_block = None;
        if !self.save_tab(self.active, cx) {
            cx.notify();
            return None;
        }
        if self.publisher.remembers_views() && self.capture_caret(self.active, None, cx) {
            self.persist();
        }

        let tab = self.tabs.get(self.active)?;
        let TabContent::Markdown { doc, editor, .. } = &tab.content else {
            return None;
        };
        match vault.checked_move_source(doc) {
            Ok(file) => Some((file, editor.clone(), tab.generation)),
            Err(error) => {
                log::warn!("Cannot open source for Move: {error:#}");
                self.refuse_move_source(self.active);
                cx.notify();
                None
            }
        }
    }

    pub(in crate::ui) fn commit_note_move(
        &mut self,
        vault: &Vault,
        rel: PathBuf,
        original: &NoteMove,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let (file, original_editor, generation) = original;
        let i = self
            .tabs
            .iter()
            .position(|t| t.editor() == Some(original_editor))
            .context("Source tab closed")?;
        anyhow::ensure!(
            i == self.active && self.verified_explorer(),
            "Active tab or vault changed while choosing the destination"
        );
        let tab = &self.tabs[i];
        let TabContent::Markdown { doc, editor, .. } = &tab.content else {
            anyhow::bail!("Source tab is no longer a note");
        };
        // The entry to Move already saved this generation. Never
        // save again over a file replaced during the picker.
        anyhow::ensure!(
            tab.generation == *generation
                && editor.read(cx).source_revision().is_some()
                && editor.read(cx).text().as_bytes() == doc.baseline(),
            "Note changed while choosing the destination. Retry Move."
        );
        // A new filename cannot be canonicalized yet. Resolve its
        // parent before moving so the live tab has the same
        // identity that reopening the destination will produce.
        let rel = vault.move_destination(&rel)?;
        anyhow::ensure!(
            !self.tabs.iter().any(|t| t.path == rel),
            "Destination already has an open tab"
        );
        if tab.path.parent() != rel.parent() && editor.read(cx).text().contains("![") {
            let index = self
                .catalog
                .as_ref()
                .context("Vault catalog unavailable")?
                .snapshot();
            for src in editor.read(cx).image_references() {
                if let Ok(original) =
                    nxmd::attachments::resolve_indexed(vault, &tab.path, src, &index.images)
                {
                    anyhow::ensure!(
                        nxmd::attachments::resolve_indexed(vault, &rel, src, &index.images)
                            .ok()
                            .as_ref()
                            == Some(&original),
                        "Moving this note would change the image reference {src}. Use a vault-relative image path before moving."
                    );
                }
            }
        }
        if let Err(error) = vault.move_document(doc, file, &rel) {
            if error.is::<nxmd::vault::UnverifiedMove>() {
                log::error!("Unverified Move: {error:#}");
                self.protect_unverified_move(i, cx);
                self.refresh();
            } else if vault.checked_move_source(doc).is_err() {
                self.refuse_move_source(i);
            }
            return Err(error);
        }
        self.retarget_moved_note(i, rel, window, cx)?;
        Ok(())
    }
}

impl Workspace {
    pub(in crate::ui) fn folder_busy(&self) -> bool {
        self.explorer.busy
    }

    fn folder_ready(&self, old: &Path, new: Option<&Path>, cx: &App) -> Result<()> {
        ensure!(
            !self.explorer.fenced,
            "Inspect the previous move and reopen the vault first"
        );
        ensure!(
            !self.dialog_busy && !self.close_prompt && !self.import_busy && !self.checkpoint_busy,
            "Wait for the current operation to finish"
        );
        ensure!(
            self.pending.is_empty(),
            "Resolve pending drafts before changing folders"
        );
        ensure!(self.vault.is_some(), "Open a vault first");
        ensure!(
            self.tabs.len() <= 1024,
            "Close some tabs before moving folders"
        );
        for tab in self.tabs.iter().filter(|t| t.single.is_none()) {
            ensure!(
                !below(&tab.path, old) && !new.is_some_and(|p| below(&tab.path, p)),
                "Close {} before changing its folder",
                tab.path.display()
            );
            ensure!(
                tab.dirty.is_none()
                    && tab.issue.is_none()
                    && tab.move_block.is_none()
                    && tab.slot.is_none()
                    && tab
                        .editor()
                        .is_none_or(|e| e.read(cx).source_revision().is_some()),
                "Finish editing and resolve issues in {} first",
                tab.path.display()
            );
            if let TabContent::Markdown { doc, .. } = &tab.content {
                ensure!(
                    doc.location().is_some(),
                    "Check the changed or unavailable note {}",
                    tab.path.display()
                );
            }
        }
        Ok(())
    }

    pub(super) fn select_folder(&self, path: &Path, cx: &App) -> Result<Folder> {
        self.folder_ready(path, None, cx)?;
        let key = self
            .explorer
            .identity
            .as_deref()
            .context("Reopen the vault to verify its identity")?;
        Folder::select(self.vault.as_ref().unwrap(), key, path)
    }

    pub(super) fn confirm_folder_change(
        &mut self,
        old: PathBuf,
        new: Option<PathBuf>,
        dragged: Option<Result<Folder>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let source = match dragged.unwrap_or_else(|| self.select_folder(&old, cx)) {
            Ok(source) => source,
            Err(e) => {
                self.status = format!("{e:#}");
                cx.notify();
                return;
            }
        };
        let epoch = self.vault_id;
        let (question, text, accept) = if let Some(new) = &new {
            (
                "Move folder?",
                format!(
                    "Move {} to {}? Markdown links will not be rewritten.",
                    old.display(),
                    new.display()
                ),
                "Move folder",
            )
        } else {
            (
                "Move folder to trash?",
                format!(
                    "{} and all its contents will be retained in .nxmd-trash. Restore by moving the folder back. Markdown links will not be rewritten.",
                    old.display()
                ),
                "Move to trash",
            )
        };
        self.dialog_busy = true;
        self.tree_focus.focus(w, cx);
        let answer = w.prompt(
            PromptLevel::Warning,
            question,
            Some(&text),
            &[PromptButton::cancel("Cancel"), PromptButton::new(accept)],
            cx,
        );
        cx.spawn_in(w, async move |this, cx| {
            let yes = matches!(answer.await, Ok(1));
            let _ = this.update_in(cx, |s, w, cx| {
                s.dialog_busy = false;
                if yes
                    && epoch == s.vault_id
                    && let Err(e) = s.run_folder_change(source, old, new, w, cx)
                {
                    s.status = format!("{e:#}");
                }
                cx.notify();
            });
        })
        .detach();
    }

    // The path can be replaced while its subscriptions are down. Keep the
    // revoked endpoint and the live tabs until an explicit vault installation.
    pub(super) fn resume_folder_catalog(&mut self) -> bool {
        if !self.verified_explorer() {
            return false;
        }
        let vault = self.vault.clone().unwrap();
        self.replace_catalog(&vault);
        true
    }

    fn run_folder_change(
        &mut self,
        mut source: Folder,
        old: PathBuf,
        new: Option<PathBuf>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        self.folder_ready(&old, new.as_deref(), cx)?;
        if let Some(new) = &new {
            folder::visible_path(new)?;
            ensure!(
                !below(new, &old),
                "A folder cannot move into itself or a descendant"
            );
        }
        ensure!(
            self.verified_explorer(),
            "Reopen the vault before changing folders"
        );
        for tab in self.tabs.iter().filter(|t| t.single.is_none()) {
            let open = match &tab.content {
                TabContent::Markdown { doc, .. } => Some(doc),
                TabContent::Image => None,
            };
            source.protect_open(&tab.path, open)?;
        }
        let epoch = self.vault_id;
        let key = self.explorer.identity.as_deref().unwrap();
        let project = |path: &PathBuf| {
            if new.as_ref().is_some_and(|target| below(path, target)) {
                return None;
            }
            if let Ok(tail) = path.strip_prefix(&old) {
                let target = new.as_ref()?;
                return Some(if tail.as_os_str().is_empty() {
                    target.clone()
                } else {
                    target.join(tail)
                });
            }
            (!below(path, &old)).then(|| path.clone())
        };
        let mut expanded: HashSet<PathBuf> = self.expanded.iter().filter_map(project).collect();
        let mut pending: BTreeSet<PathBuf> =
            self.explorer.pending.iter().filter_map(project).collect();
        if let Some(new) = &new {
            for ancestor in new
                .ancestors()
                .skip(1)
                .filter(|p| !p.as_os_str().is_empty())
            {
                expanded.insert(ancestor.into());
                pending.remove(ancestor);
            }
        }
        let mut all = pending.clone();
        all.extend(expanded.iter().cloned());
        let update = self.publisher.prepare_folder_update(
            &self.portable,
            &self.session,
            key,
            &old,
            new.as_deref(),
            all.into_iter().collect(),
        )?;
        let recovery = self.recovery_root();
        let retired = self
            .catalog
            .as_mut()
            .context("Vault catalog unavailable")?
            .retire_for_folder_change();
        self.navigation.take();
        self.dismiss_vault_search(cx);
        self.quick_open.take();
        self.explorer.busy = true;
        self.dialog_busy = true;
        self.panel_focus.focus(w, cx);
        self.status = "Checking folder, references and recovery…".into();
        cx.notify();
        let target = new.clone();
        let job = cx.background_executor().spawn(async move {
            // Windows can deny a rename while a descendant directory is
            // being watched. Dropping notify only requests asynchronous stop.
            retired
                .recv_timeout(Duration::from_secs(5))
                .context("Catalog still in use. Folder unchanged. Retry after indexing")?;
            source.relocate(target.as_deref(), &recovery)
        });
        cx.spawn_in(w, async move |this, cx| {
            let result = job.await;
            let _ = this.update_in(cx, |s, w, cx| {
                if s.vault_id != epoch {
                    return;
                }
                let same_vault = s.resume_folder_catalog();
                s.dialog_busy = false;
                s.explorer.busy = false;
                s.tree_focus.focus(w, cx);
                let changed = result
                    .as_ref()
                    .err()
                    .is_none_or(|e| e.is::<folder::UnverifiedFolder>());
                if changed && same_vault {
                    // Requests retained by the old vault lifetime must not
                    // navigate a stale path after a verified or uncertain move.
                    s.vault_id = VaultId::new();
                    s.forget_closed_below(&old, new.as_deref());
                }
                match result {
                    Ok(actual) if same_vault => {
                        s.history.relocate_folder(&old, new.as_deref());
                        s.expanded = expanded;
                        s.explorer.pending = pending;
                        s.explorer.selected = new.clone().or_else(|| {
                            old.parent()
                                .filter(|p| !p.as_os_str().is_empty())
                                .map(Path::to_owned)
                        });
                        s.explorer.reveal = s.explorer.selected.is_some();
                        s.status = if new.is_some() {
                            format!("Folder moved to {}", actual.display())
                        } else {
                            format!("Recover from {}", actual.display())
                        };
                        if let Err(e) = s.publisher.apply_folder_update(update) {
                            s.explorer.fenced = true;
                            s.status = format!(
                                "Folder moved to {}. {e}. Reopen the vault.",
                                actual.display()
                            );
                        } else {
                            s.persist();
                        }
                        log::info!("Explorer folder {} -> {}", old.display(), actual.display());
                    }
                    Ok(actual) => {
                        s.explorer.fenced = true;
                        s.status = format!(
                            "Vault changed. Inspect {} before reopening",
                            actual.display()
                        );
                    }
                    Err(e) => {
                        s.explorer.fenced |= e.is::<folder::UnverifiedFolder>();
                        log::warn!("Folder action: {e:#}");
                        s.status = if same_vault {
                            format!("{e:#}")
                        } else {
                            format!("{} {e:#}", s.status)
                        };
                    }
                }
                if changed && s.explorer.fenced {
                    s.history.relocate_folder(&old, None);
                    if let Some(new) = &new {
                        s.history.relocate_folder(new, None);
                    }
                }
                s.images.borrow_mut().invalidate();
                for tab in &s.tabs {
                    if let Some(editor) = tab.editor() {
                        editor.update(cx, |ed, cx| ed.refresh_images(cx));
                    }
                }
                if same_vault {
                    s.rebuild_tree();
                }
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }

    pub(super) fn begin_create(
        &mut self,
        parent: PathBuf,
        directory: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.vault.is_none() {
            self.status = "Open a vault first (Ctrl+O)".into();
            cx.notify();
            return;
        }
        self.begin_inline(
            parent,
            Operation::Create { directory },
            String::new(),
            w,
            cx,
        );
    }

    pub(super) fn begin_rename(
        &mut self,
        path: PathBuf,
        directory: bool,
        moving: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy || self.close_prompt || !self.check_vault(cx) {
            return;
        }
        let operation = if directory {
            match self.select_folder(&path, cx) {
                Ok(source) => Operation::Folder { source, moving },
                Err(e) => {
                    self.status = format!("{e:#}");
                    cx.notify();
                    return;
                }
            }
        } else {
            if nxmd::images::supported(&path) {
                self.status = "Image files are read-only".into();
                cx.notify();
                return;
            }
            if self.navigate(self.document(path.clone()), w, cx).is_err() {
                return;
            }
            if moving {
                self.move_note(w, cx);
                return;
            }
            let Some(vault) = self.vault.clone() else {
                return;
            };
            let Some(note) = self.prepare_note_move(&vault, cx) else {
                return;
            };
            Operation::Note(note)
        };
        let text = if moving {
            path.to_string_lossy().replace('\\', "/")
        } else {
            let name = if directory {
                path.file_name()
            } else {
                path.file_stem()
            };
            name.unwrap_or_default().to_string_lossy().into_owned()
        };
        self.begin_inline(path, operation, text, w, cx);
    }

    fn begin_inline(
        &mut self,
        path: PathBuf,
        operation: Operation,
        text: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy || self.close_prompt || self.explorer.fenced {
            self.status = "Finish the current operation or reopen the vault first".into();
            cx.notify();
            return;
        }
        self.menu = None;
        let scroll = ScrollHandle::new();
        let field = cx.new(|cx| {
            EditorState::single_line(w, cx)
                .with_viewport_scroll(scroll.clone())
                .with_selected_text(text)
                .with_placeholder("Enter a name")
        });
        let changes = cx.subscribe(&field, |s, ed, event: &EditorEvent, cx| {
            if matches!(event, EditorEvent::Changed)
                && let Some(p) = s.explorer.inline.as_mut()
                && p.field == ed
            {
                p.error = None;
                cx.notify();
            }
        });
        field.read(cx).focus_handle(cx).focus(w, cx);
        self.explorer.inline = Some(Inline {
            path,
            operation,
            field,
            scroll,
            error: None,
            _subscription: changes,
        });
        cx.notify();
    }

    pub(super) fn cancel_inline(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self
            .explorer
            .inline
            .as_ref()
            .is_some_and(|p| p.field.read(cx).source_revision().is_some())
        {
            self.explorer.inline.take();
            self.tree_focus.focus(w, cx);
            cx.notify();
        }
    }

    pub(super) fn submit_inline(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(mut p) = self.explorer.inline.take() else {
            return;
        };
        let field = p.field.read(cx);
        if field.source_revision().is_none() {
            self.explorer.inline = Some(p);
            return;
        }
        let mut value = field.committed_text().to_owned();
        let result = (|| -> Result<PathBuf> {
            let moving = matches!(p.operation, Operation::Folder { moving: true, .. });
            ensure!(
                moving || !value.contains(['/', '\\']),
                "Enter just one name"
            );
            ensure!(!value.trim().is_empty(), "Enter a name");
            if matches!(
                p.operation,
                Operation::Note(_) | Operation::Create { directory: false }
            ) && !value.to_lowercase().ends_with(".md")
            {
                value.push_str(".md");
            }
            let value = Path::new(&value);
            folder::visible_path(value)?;
            let target = if moving {
                value.to_owned()
            } else if matches!(p.operation, Operation::Create { .. }) {
                p.path.join(value)
            } else {
                p.path
                    .parent()
                    .context("Select a folder or note")?
                    .join(value)
            };
            folder::visible_path(&target)?;
            ensure!(
                self.explorer.identity.is_some() || self.explorer.revoked,
                "Cannot verify vault identity"
            );
            ensure!(self.verified_explorer(), "Vault changed. Reopen the vault");
            let vault = self.vault.clone().context("Open a vault first")?;
            ensure!(
                !self.tabs.iter().any(|t| below(&t.path, &target)),
                "Destination already has an open tab"
            );
            match &p.operation {
                Operation::Folder { .. } => self.folder_ready(&p.path, Some(&target), cx)?,
                Operation::Note(source) => {
                    self.commit_note_move(&vault, target.clone(), source, w, cx)?
                }
                Operation::Create { directory } => {
                    folder::create(
                        &vault,
                        self.explorer.identity.as_deref().unwrap(),
                        &target,
                        *directory,
                    )?;
                    if *directory {
                        self.tree_focus.focus(w, cx);
                    } else {
                        self.navigate(self.document(target.clone()), w, cx)?;
                    }
                }
            }
            Ok(target)
        })();
        match result {
            Err(e) => {
                if let Some(error) = e.downcast_ref::<std::io::Error>()
                    && error.kind() == std::io::ErrorKind::AlreadyExists
                {
                    p.error = Some("That name is taken. Choose another.".into());
                } else {
                    p.error = Some(format!("{e:#}"));
                }
                if !self.explorer.revoked {
                    self.explorer.inline = Some(p);
                } else {
                    self.tree_focus.focus(w, cx);
                }
            }
            Ok(target) => {
                if let Operation::Folder { source, .. } = p.operation {
                    if let Err(e) = self.run_folder_change(source, p.path, Some(target), w, cx) {
                        self.status = format!("{e:#}");
                        self.tree_focus.focus(w, cx);
                    }
                } else {
                    if let Some(parent) = target.parent().filter(|p| !p.as_os_str().is_empty())
                        && self.expanded.insert(parent.into())
                    {
                        self.save_folders();
                    }
                    self.explorer.selected = Some(target);
                    self.explorer.reveal = true;
                    self.refresh();
                }
            }
        }
        cx.notify();
    }
}
