mod caret;
mod explorer;
mod find;
mod navigation;
mod web;
mod playback;
mod quick_open;
mod session;
mod settings;
mod vault_search;
use crate::image_store::{ImageStore, Key as ImageKey, State as ImageState};
use anyhow::Context as _;
use gpui::prelude::FluentBuilder;
use gpui::*;
pub use navigation::{
    DocumentRequest, FileSnapshot, JumpReceipt, JumpStatus, LiveDocument, NavigationError, Opened,
    SnapshotReader,
};
use navigation::{History, PendingJump, VaultId};
use nxmd::{
    config::Session,
    portable::publication::Publisher,
    vault::{Document, Entry, Vault},
};
pub(crate) fn bind_workspace_keys(cx: &mut App) {
    quick_open::bind_keys(cx);
    find::bind_keys(cx);
    vault_search::bind_keys(cx);
    cx.bind_keys([
        KeyBinding::new("ctrl-,", OpenSettings, None),
        KeyBinding::new("escape", CancelSettings, Some("Settings")),
        KeyBinding::new("ctrl-s", ApplySettings, Some("Settings")),
        KeyBinding::new("ctrl-alt-left", HistoryBack, None),
        KeyBinding::new("ctrl-alt-right", HistoryForward, None),
        KeyBinding::new("f5", RefreshExplorer, None),
        KeyBinding::new("ctrl-shift-r", Recover, None),
        KeyBinding::new("escape", DismissMenu, Some("!EditorPopup")),
        KeyBinding::new("ctrl-s", Save, None),
        KeyBinding::new("ctrl-w", CloseTab, None),
        KeyBinding::new("ctrl-shift-l", ToggleSidebar, None),
        KeyBinding::new("ctrl-o", OpenVault, None),
        KeyBinding::new("ctrl-n", NewNote, None),
    ]);
}
use std::{cell::RefCell, rc::Rc};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use zorite_editor::{EditorEvent, EditorState};
actions!(
    nxmd,
    [
        Save,
        Recover,
        OpenVault,
        NewNote,
        CloseTab,
        ToggleSidebar,
        DismissMenu,
        RefreshExplorer,
        OpenSettings,
        CancelSettings,
        ApplySettings,
        HistoryBack,
        HistoryForward,
        QuickOpen,
        QuickPrevious,
        QuickNext,
        QuickAccept,
        OpenFind,
        FindNext,
        FindPrevious,
        CloseFind,
        QuickCancel,
        OpenVaultSearch,
        SearchNext,
        SearchPrevious,
        SearchAccept,
        SearchDismiss
    ]
);
enum TabContent {
    Markdown {
        doc: Document,
        editor: Entity<EditorState>,
        subscription: Option<Subscription>,
    },
    Image,
}
#[derive(Clone, Copy, PartialEq)]
enum MoveBlock {
    Source,
    Unverified,
}
impl MoveBlock {
    fn message(self) -> String {
        match self {
            Self::Source => "Move refused. Source identity changed or unavailable. Save a separate copy and inspect the vault.".into(),
            Self::Unverified => nxmd::vault::UnverifiedMove.to_string(),
        }
    }
}

struct Tab {
    caret: caret::State,
    path: PathBuf,
    content: TabContent,
    dirty: Option<Instant>,
    issue: Option<String>,
    move_block: Option<MoveBlock>,
    generation: u64,
    checkpoint: u64,
    next_checkpoint: Instant,
    slot: Option<nxmd::recovery::Slot>,
}
impl Tab {
    fn editor(&self) -> Option<&Entity<EditorState>> {
        match &self.content {
            TabContent::Markdown { editor, .. } => Some(editor),
            TabContent::Image => None,
        }
    }
}
#[derive(Clone, Copy, Debug)]
enum NewPath {
    Note,
    Folder,
    Copy,
    Move,
}
pub struct Workspace {
    preferences: settings::Store,
    appearance: zorite_editor::EditorAppearance,
    settings: Option<settings::Panel>,
    vault_search: Option<vault_search::Search>,
    search_worker: Option<Task<()>>,
    search_open: Option<Task<()>>,
    find: Option<find::Panel>,
    quick_open: Option<quick_open::Picker>,
    catalog: Option<nxmd::catalog::Catalog>,
    catalog_revision: u64,
    image_revision: u64,
    images: Rc<RefCell<ImageStore>>,
    image_task: Option<Task<()>>,
    animation_wake: Option<(Instant, Task<()>)>,
    import_busy: bool,
    focus: FocusHandle,
    menu: Option<(PathBuf, bool, Point<Pixels>)>,
    creation_dir: Option<PathBuf>,
    sidebar_width: f32,
    resizing: bool,
    next_external_check: Instant,
    tree_scroll: UniformListScrollHandle,
    document_scroll: ScrollHandle,
    dialog_busy: bool,
    sidebar: bool,
    vault: Option<Vault>,
    vault_id: VaultId,
    history: History,
    navigation: Option<PendingJump>,
    frame_queued: bool,
    portable: Rc<nxmd::portable::Portable>,
    tabs: Vec<Tab>,
    active: usize,
    expanded: HashSet<PathBuf>,
    explorer: explorer::Restore,
    entries: Vec<(Entry, usize)>,
    status: String,
    session: Session,
    publisher: Publisher,
    close_prompt: bool,
    pending: Vec<nxmd::recovery::Candidate>,
    checkpoint_busy: bool,
    _timer: Task<()>,
}
impl Workspace {
    #[cfg(test)]
    pub(crate) fn from_session(
        window: &mut Window,
        cx: &mut Context<Self>,
        session: Session,
        vault: Option<Vault>,
        portable: Rc<nxmd::portable::Portable>,
    ) -> Self {
        let (_, publisher) = Publisher::load(&portable).unwrap();
        Self::start(window, cx, session, vault, portable, publisher)
    }
    pub(crate) fn start(
        window: &mut Window,
        cx: &mut Context<Self>,
        session: Session,
        vault: Option<Vault>,
        portable: Rc<nxmd::portable::Portable>,
        publisher: Publisher,
    ) -> Self {
        let weak = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            weak.update(cx, |this: &mut Self, cx| this.request_close(window, cx))
                .unwrap_or(true)
        });
        cx.observe_window_visibility(window, |this, visibility, _, cx| {
            if visibility.is_visible() {
                cx.notify();
            } else {
                this.images.borrow_mut().visible(&[], Instant::now());
                this.animation_wake = None;
            }
        })
        .detach();
        let timer = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                if this.update(cx, |this, cx| this.tick(cx)).is_err() {
                    break;
                }
            }
        });
        let paths = if vault.as_ref().map(|v| &v.root)
            == session
                .vault
                .as_ref()
                .and_then(|p| dunce::canonicalize(p).ok())
                .as_ref()
        {
            session.tabs.clone()
        } else {
            vec![]
        };
        let active = session.active;
        let catalog = vault.clone().map(nxmd::catalog::Catalog::new);
        let preferences = settings::Store::load(&portable, cx.try_global::<crate::theme::Preset>().copied());
        // Preserve the host's initial paint setup when the colors already agree.
        if preferences.active() != crate::theme::palette(cx) {
            preferences.active().install(cx);
        }
        let mut app = Self {
            appearance: preferences.appearance(cx),
            preferences,
            settings: None,
            vault_search: None,
            search_worker: None,
            search_open: None,
            find: None,
            quick_open: None,
            catalog,
            catalog_revision: 0,
            image_revision: 0,
            images: Rc::new(RefCell::new(ImageStore::default())),
            image_task: None,
            animation_wake: None,
            import_busy: false,
            focus: cx.focus_handle(),
            menu: None,
            creation_dir: None,
            sidebar_width: session.sidebar_width.clamp(190., 380.),
            resizing: false,
            next_external_check: Instant::now(),
            tree_scroll: UniformListScrollHandle::default(),
            document_scroll: ScrollHandle::new(),
            dialog_busy: false,
            sidebar: session.sidebar_visible,
            vault,
            vault_id: VaultId::new(),
            history: History::default(),
            navigation: None,
            frame_queued: false,
            portable,
            tabs: vec![],
            active: 0,
            expanded: HashSet::new(),
            explorer: Default::default(),
            entries: vec![],
            status: "Local Markdown · Live Preview".into(),
            session,
            publisher,
            close_prompt: false,
            pending: vec![],
            checkpoint_busy: false,
            _timer: timer,
        };
        app.mount_explorer();
        app.scan_recovery();
        app.refresh();
        for (i, path) in paths.into_iter().enumerate() {
            let request = app.document(path).restore();
            if let Ok(open) = app.navigate(request, window, cx)
                && i <= active
            {
                app.active = open.tab;
            }
        }
        app.focus_active(window, cx);
        app.restore_caret(window, cx);
        // Preserve the original migration preimage on an unchanged legacy launch.
        if app.vault.is_some() && (app.publisher.remembers_carets() || !app.current_session()) {
            app.persist();
        }
        if app.preferences.error().is_some() {
            app.status = "Settings could not be loaded · See Settings (Ctrl+,)".into();
        }
        app
    }
    fn persist(&mut self) {
        self.session.vault = self.vault.as_ref().map(|v| v.root.clone());
        self.session.tabs = self.tabs.iter().map(|t| t.path.clone()).collect();
        self.session.active = self.active;
        self.session.sidebar_width = self.sidebar_width;
        self.session.sidebar_visible = self.sidebar;
        self.publisher.change(&self.portable, &self.session);
    }
    fn focus_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(t) = self.tabs.get(self.active) {
            self.images.borrow_mut().activate(t.path.clone());
            if let Some(e) = t.editor() {
                e.update(cx, |e, cx| e.focus(window, cx));
            } else {
                window.focus(&self.focus, cx);
            }
        } else {
            window.focus(&self.focus, cx);
        }
    }
    fn refresh(&mut self) {
        if let Some(catalog) = &self.catalog {
            catalog.refresh();
        }
        self.rebuild_tree();
    }
    fn rebuild_tree(&mut self) {
        self.entries.clear();
        fn visit(
            snapshot: &nxmd::catalog::Snapshot,
            dir: &Path,
            expanded: &HashSet<PathBuf>,
            depth: usize,
            rows: &mut Vec<(Entry, usize)>,
        ) {
            if let Some(entries) = snapshot.directories.get(dir) {
                for e in entries.iter() {
                    rows.push((e.clone(), depth));
                    if e.directory && expanded.contains(&e.path) {
                        visit(snapshot, &e.path, expanded, depth + 1, rows);
                    }
                }
            }
        }
        if let Some(catalog) = &self.catalog {
            visit(
                &catalog.snapshot(),
                Path::new(""),
                &self.expanded,
                0,
                &mut self.entries,
            );
        }
    }
    fn refresh_explorer(&mut self, _: &RefreshExplorer, _: &mut Window, cx: &mut Context<Self>) {
        self.images.borrow_mut().invalidate();
        self.refresh();
        cx.notify();
    }
    fn bind_note_images(&self, e: &mut EditorState, path: &Path) {
        let images = self.images.clone();
        let note = path.to_owned();
        e.set_block_image_provider(move |src| {
            match images.borrow_mut().request(ImageKey {
                note: note.clone(),
                source: src.into(),
            }) {
                ImageState::Ready { image, .. } => Some(image),
                _ => None,
            }
        });
        let images = self.images.clone();
        let note = path.to_owned();
        e.set_block_chip_provider(move |src| {
            match images.borrow_mut().request(ImageKey {
                note: note.clone(),
                source: src.into(),
            }) {
                ImageState::Error(error) => Some(format!("Image unavailable: {error}").into()),
                _ => None,
            }
        });
    }
    fn make_tab(
        &self,
        path: PathBuf,
        document: Option<Document>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Tab {
        let mut caret = caret::State::default();
        let content = if let Some(mut doc) = document {
            if doc.location().is_none()
                && let Some(v) = &self.vault {
                v.bind_location(&mut doc);
            }
            let workspace = cx.weak_entity();
            let images = self.images.clone();
            let editor = cx.new(|cx| {
                let mut e = EditorState::new(window, cx)
                    .with_source_navigation()
                    .with_local_links()
                    .with_viewport_scroll(self.document_scroll.clone())
                    .with_text(doc.text.clone());
                e.set_markdown_style(crate::theme::palette(cx).markdown_style(), cx);
                e.set_code_languages(
                    ["text", "bash", "c", "cpp", "csharp", "css", "go", "html", "java",
                     "javascript", "json", "kotlin", "lua", "markdown", "powershell", "python",
                     "rust", "sql", "toml", "typescript", "xml", "yaml"]
                        .into_iter().map(Into::into).collect(),
                );
                e.set_appearance(self.appearance.clone(), cx);
                self.bind_note_images(&mut e, &path);
                e.on_visible_images(move |ids, cx| {
                    if images.borrow_mut().visible(ids, Instant::now()) {
                        let workspace = workspace.clone();
                        cx.defer(move |cx| {
                            let _ = workspace.update(cx, |this, cx| this.arm_playback(cx));
                        });
                    }
                });
                e
            });
            caret = caret::State::new(editor.read(cx));
            let subscription =
                cx.subscribe_in(&editor, window, |this, ed, event: &EditorEvent, w, cx| {
                    if let EditorEvent::FollowLocalLink { target, wiki } = event {
                        if this.tabs.get(this.active).and_then(Tab::editor) == Some(ed) {
                            if let Err(error) = this.follow_link(target, *wiki, w, cx) {
                                this.status = format!("Cannot follow link: {error:#}");
                                cx.notify();
                            }
                        }
                    } else if matches!(event, EditorEvent::ClipboardWriteFailed) {
                        this.status = "Could not copy the selected text to the clipboard.".into();
                        log::warn!("Clipboard write failed; selection retained");
                        cx.notify();
                    } else if matches!(event, EditorEvent::Changed) {
                        if let Some(tab) = this
                            .tabs
                            .iter_mut()
                            .find(|t| t.editor().is_some_and(|e| e == ed))
                        {
                            tab.generation += 1;
                            tab.dirty = Some(Instant::now());
                        }
                        cx.notify();
                    }
                });
            TabContent::Markdown {
                doc,
                editor,
                subscription: Some(subscription),
            }
        } else {
            TabContent::Image
        };
        Tab {
            caret,
            path,
            content,
            dirty: None,
            issue: None,
            move_block: None,
            generation: 0,
            checkpoint: 0,
            next_checkpoint: Instant::now(),
            slot: None,
        }
    }
    fn recovery_root(&self) -> PathBuf {
        self.portable.recovery_root()
    }
    fn scan_recovery(&mut self) {
        self.pending.clear();
        match nxmd::recovery::discover(&self.recovery_root()) {
            Ok((items, errors)) => {
                self.pending = items;
                if !errors.is_empty() {
                    self.status = format!(
                        "Unreadable recovery records retained: {}",
                        errors.join("; ")
                    );
                    log::warn!("{}", self.status);
                }
            }
            Err(e) => self.status = format!("Cannot inspect recovery records: {e}"),
        }
    }
    fn recover(&mut self, _: &Recover, _: &mut Window, cx: &mut Context<Self>) {
        if self.pending.is_empty() {
            self.scan_recovery();
        }
        if !self.pending.is_empty() {
            let candidate = self.pending.remove(0);
            if let Err(e) = crate::review::open(candidate, cx) {
                self.status = e.to_string();
            }
        } else {
            self.status = "No available recovery drafts".into();
        }
        cx.notify();
    }
    fn snapshot(
        &mut self,
        i: usize,
        cx: &App,
    ) -> anyhow::Result<(nxmd::recovery::Slot, nxmd::recovery::Draft)> {
        let vault = self
            .vault
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Vault unavailable"))?;
        let t = &mut self.tabs[i];
        let TabContent::Markdown { doc, editor, .. } = &t.content else {
            anyhow::bail!("Expected Markdown")
        };
        if t.slot.is_none() {
            let root = self.portable.recovery_root();
            let parent = root
                .parent()
                .ok_or_else(|| anyhow::anyhow!("Missing recovery parent"))?;
            anyhow::ensure!(
                !parent.starts_with(&vault.root),
                "Recovery directory is inside this vault"
            );
            std::fs::create_dir_all(parent)?;
            let actual = dunce::canonicalize(parent)?.join("recovery-v1");
            anyhow::ensure!(
                !actual.starts_with(&vault.root),
                "Recovery directory is inside this vault"
            );
            if actual.exists() {
                anyhow::ensure!(
                    !dunce::canonicalize(&actual)?.starts_with(&vault.root),
                    "Recovery directory resolves inside vault"
                );
            }
            t.slot = Some(nxmd::recovery::Slot::new(&actual)?);
        }
        Ok((
            t.slot.clone().unwrap(),
            nxmd::recovery::Draft {
                version: 1,
                vault: vault.root.clone(),
                note: t.path.clone(),
                generation: t.generation,
                baseline: doc.baseline_digest().to_owned(),
                text: editor.read(cx).committed_text().into(),
                updated: std::time::SystemTime::now(),
            },
        ))
    }
    fn checkpoint_now(&mut self, i: usize, cx: &App) -> anyhow::Result<()> {
        let t = &self.tabs[i];
        if t.generation == t.checkpoint {
            return Ok(());
        }
        let (slot, d) = self.snapshot(i, cx)?;
        slot.checkpoint(&d)?;
        self.tabs[i].checkpoint = d.generation;
        Ok(())
    }
    fn schedule_checkpoint(&mut self, cx: &mut Context<Self>) {
        if self.checkpoint_busy {
            return;
        }
        let Some(i) = self.tabs.iter().position(|t| {
            t.dirty.is_some() && t.generation != t.checkpoint && Instant::now() >= t.next_checkpoint
        }) else {
            return;
        };
        self.tabs[i].next_checkpoint = Instant::now() + Duration::from_secs(1);
        let (slot, d) = match self.snapshot(i, cx) {
            Ok(pair) => pair,
            Err(e) => {
                self.status = format!("Draft unavailable: {e}");
                cx.notify();
                return;
            }
        };
        let editor = self.tabs[i].editor().unwrap().clone();
        let generation = d.generation;
        self.checkpoint_busy = true;
        let job = cx
            .background_executor()
            .spawn(async move { slot.checkpoint(&d) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |s, cx| {
                s.checkpoint_busy = false;
                if let Some(t) = s.tabs.iter_mut().find(|t| t.editor() == Some(&editor)) {
                    match result {
                        Ok(()) => t.checkpoint = t.checkpoint.max(generation),
                        Err(e) => s.status = format!("Draft write failed: {e}"),
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn save_tab(&mut self, i: usize, cx: &mut Context<Self>) -> bool {
        if let Err(e) = self.checkpoint_now(i, cx) {
            self.status = format!("Save paused: cannot protect editor draft: {e}");
            self.tabs[i].issue = Some(self.status.clone());
            return false;
        }
        if let Some(block) = self.tabs[i].move_block {
            self.status = block.message();
            self.tabs[i].issue = Some(self.status.clone());
            return false;
        }
        let Some(v) = &self.vault else {
            return false;
        };
        let t = &mut self.tabs[i];
        let TabContent::Markdown { doc, editor, .. } = &mut t.content else {
            return true;
        };
        if t.dirty.is_some()
            && self.images.borrow().has_note(&t.path)
            && editor.read(cx).source_revision().is_some()
        {
            let sources = editor.read(cx).image_references().into_iter().collect();
            self.images.borrow_mut().retain_sources(&t.path, sources);
        }
        doc.text = editor.read(cx).committed_text().to_owned();
        match v.save(doc) {
            Ok(()) => {
                if t.dirty.is_some() {
                    if doc.location().is_none() {
                        v.bind_location(doc);
                    }
                    t.caret.saved_edit(editor.read(cx));
                }
                t.dirty = None;
                t.issue = None;
                if let Some(slot) = &t.slot {
                    if let Err(e) = slot.retire(t.generation) {
                        self.status = format!("Saved; recovery cleanup failed: {e}");
                        return true;
                    }
                }
                t.slot = None;
                self.status = "Saved locally".into();
                true
            }
            Err(e) => {
                log::warn!("Save blocked: {e:#}");
                t.issue = Some(format!("{e:#}"));
                self.status = e.to_string();
                false
            }
        }
    }
    fn tick(&mut self, cx: &mut Context<Self>) {
        if !self.close_prompt && self.settings.is_none() {
            self.tick_caret(Instant::now(), cx);
        }
        if !self.close_prompt && self.publisher.tick(&self.portable, Instant::now()) {
            cx.notify();
        }
        self.drop_retired_images(cx);
        // F5, file changes and owner retirement can remove a player even
        // when there is no replacement image to paint (or another tab).
        if self.animation_wake.is_some() && self.images.borrow().deadline().is_none() {
            self.animation_wake = None;
        }
        self.poll_images(cx);
        self.sync_vault_search(false, cx);
        self.schedule_checkpoint(cx);
        let check_external = Instant::now() >= self.next_external_check;
        if check_external {
            self.next_external_check = Instant::now() + Duration::from_secs(2);
        }
        for i in 0..self.tabs.len() {
            if check_external
                && self.tabs[i].issue.is_none()
                && let (Some(v), TabContent::Markdown { doc, .. }) =
                    (&self.vault, &self.tabs[i].content)
                && let Err(e) = v.verify(doc)
            {
                let message = format!("{e:#}");
                self.tabs[i].issue = Some(message.clone());
                self.status = message;
                cx.notify();
            }
            if self.tabs[i]
                .dirty
                .is_some_and(|t| t.elapsed() >= Duration::from_millis(900))
                && self.tabs[i].issue.is_none()
            {
                if self.save_tab(i, cx) && i != self.active && self.capture_caret(i, None, cx) {
                    self.persist();
                }
                cx.notify();
            }
        }
    }
    fn paste_image(
        &mut self,
        _: &zorite_editor::Paste,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.find_field_focused(window, cx) || self.vault_query_focused(window, cx) {
            return;
        }
        if let Some(clip) = cx.read_from_clipboard() {
            for entry in clip.entries() {
                if let ClipboardEntry::Image(image) = entry {
                    if image.bytes().len() > nxmd::images::MAX_ENCODED {
                        self.status = "Clipboard image exceeds 32 MiB".into();
                        cx.notify();
                        return;
                    }
                    self.insert_images(vec![(image.bytes().to_vec(), None)], cx);
                    return;
                }
            }
        }
        cx.propagate();
    }
    fn insert_images(&mut self, inputs: Vec<(Vec<u8>, Option<PathBuf>)>, cx: &mut Context<Self>) {
        if inputs.len() > 16 {
            self.status = "Import at most 16 images at a time".into();
            cx.notify();
            return;
        }
        if self.import_busy {
            self.status = "An image import is already running".into();
            cx.notify();
            return;
        }
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let Some(editor) = tab.editor().cloned() else {
            self.status = "Select a Markdown note before inserting an image".into();
            cx.notify();
            return;
        };
        let Some(vault) = self.vault.clone() else {
            return;
        };
        let note = tab.path.clone();
        let Some(revision) = editor.read(cx).source_revision() else {
            self.status = "Finish composing text before importing an image".into();
            cx.notify();
            return;
        };
        let selection = editor.read(cx).selection_generation();
        let owner = editor.entity_id();
        let vault_id = self.vault_id;
        let clipboard = matches!(inputs.as_slice(), [(_, None)]);
        self.import_busy = true;
        let task = cx.background_executor().spawn({
            let vault = vault.clone();
            let note = note.clone();
            let placement = self.preferences.attachments().clone();
            async move {
                inputs
                    .into_iter()
                    .map(|(bytes, source)| {
                        let bytes = match source {
                            Some(p) => nxmd::images::read(&p)?,
                            None => nxmd::images::clipboard_bytes(&bytes)?,
                        };
                        nxmd::attachments::import_with_settings(&vault, &note, &bytes, &placement)
                    })
                    .collect::<Vec<anyhow::Result<String>>>()
            }
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.import_busy = false;
                if this.vault_id != vault_id {
                    return;
                }
                let mut references = Vec::new();
                let mut errors = Vec::new();
                for result in result {
                    match result {
                        Ok(reference) => references.push(reference),
                        Err(e) => errors.push(e.to_string()),
                    }
                }
                if !references.is_empty() {
                    let reference = references.join("\n");
                    let inserted = this
                        .tabs
                        .get(this.active)
                        .filter(|t| t.path == note)
                        .and_then(Tab::editor)
                        .filter(|e| e.entity_id() == owner)
                        .is_some_and(|editor| {
                            editor.update(cx, |e, cx| {
                                e.insert_attachment(revision, selection, &reference, clipboard, cx)
                            })
                        });
                    if inserted {
                        log::info!("image import completed: {reference}");
                    } else {
                        this.status = format!(
                            "Attachment imported. Note or selection changed before insertion: {reference}"
                        );
                    }
                    this.refresh();
                }
                if !errors.is_empty() {
                    this.status = format!("Image import: {}", errors.join("; "));
                    log::error!("{}", this.status);
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn poll_images(&mut self, cx: &mut Context<Self>) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        let snapshot = catalog.snapshot();
        if snapshot.revision != self.catalog_revision {
            self.catalog_revision = snapshot.revision;
            self.restore_folders(self.vault_id, &snapshot);
            if let Some(picker) = &mut self.quick_open {
                picker.refresh(&snapshot, cx, false);
            }
            if snapshot.image_revision != self.image_revision {
                self.image_revision = snapshot.image_revision;
                self.images.borrow_mut().invalidate();
                for tab in &self.tabs {
                    if let Some(editor) = tab.editor() {
                        editor.update(cx, |e, cx| e.refresh_images(cx));
                    }
                }
            }
            if let Some(error) = &snapshot.error {
                self.status = error.clone();
            } else if !snapshot.ready {
                self.status = "Indexing local image filenames…".into();
            } else if self.status == "Indexing local image filenames…" {
                self.status = "Local Markdown · Live Preview".into();
            }
            self.rebuild_tree();
            log::info!("Explorer catalog epoch={:?} revision={} ready={} unreadable={} rows={} expanded={}",
                self.vault_id,snapshot.revision,snapshot.ready,snapshot.unreadable.len(),self.entries.len(),self.expanded.len());
            cx.notify();
        }
        if !snapshot.ready || self.image_task.is_some() {
            return;
        }
        let Some(key) = self.images.borrow_mut().next() else {
            return;
        };
        let Some(vault) = self.vault.clone() else {
            return;
        };
        let generation = self.images.borrow().generation;
        let job_key = key.clone();
        let index = snapshot.images.clone();
        let known = self.images.borrow().known_paths();
        let job = cx.background_executor().spawn(async move {
            let path = if job_key.source.is_empty() {
                vault.resolve(&job_key.note)?
            } else {
                nxmd::attachments::resolve_indexed(&vault, &job_key.note, &job_key.source, &index)?
            };
            let path = dunce::canonicalize(path)?;
            if known.contains(&path) {
                return Ok((path, None));
            }
            let decoded = Self::load_image(&path)?;
            Ok((path, Some(decoded)))
        });
        self.image_task = Some(cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                this.image_task = None;
                if !this.images.borrow().owns_load(generation, &key) {
                    this.arm_playback(cx);
                    return;
                }
                if let Ok((_, Some(d))) = &result {
                    log::info!(
                        "image decoded: {} ({} x {})",
                        if key.source.is_empty() {
                            key.note.display().to_string()
                        } else {
                            key.source.clone()
                        },
                        d.decoded.original.0,
                        d.decoded.original.1
                    );
                }
                if let Err(error) = &result {
                    log::warn!("image unavailable: {}: {error}", key.source);
                }
                let active = this
                    .tabs
                    .get(this.active)
                    .is_some_and(|t| t.path == key.note);
                match result {
                    Ok((path, decoded)) => {
                        this.images.borrow_mut().complete_loaded(key, path, decoded)
                    }
                    Err(e) => this.images.borrow_mut().complete(key, Err(e)),
                }
                this.arm_playback(cx);
                if !active {
                    return;
                }
                if let Some(error) = this.images.borrow_mut().last_error.take() {
                    this.status = error;
                }
                if let Some(editor) = this.tabs.get(this.active).and_then(Tab::editor) {
                    editor.update(cx, |e, cx| e.refresh_images(cx));
                }
                cx.notify();
            });
        }));
    }
    fn save(&mut self, _: &Save, _: &mut Window, cx: &mut Context<Self>) {
        if !self.tabs.is_empty() {
            self.save_tab(self.active, cx);
            cx.notify();
        }
    }
    fn open_vault(&mut self, _: &OpenVault, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy {
            return;
        }
        if self.quick_open.take().is_some() {
            self.focus_active(window, cx);
            cx.notify();
        }
        for i in 0..self.tabs.len() {
            if self.tabs[i].dirty.is_some() && !self.save_tab(i, cx) {
                return;
            }
        }
        self.dialog_busy = true;
        log::info!("dialog open-vault requested");
        let result = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open vault".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = result.await.map_err(anyhow::Error::from).and_then(|r| r);
            let _ = this.update_in(cx, |this, window, cx| {
                this.dialog_busy = false;
                log::info!("dialog open-vault completed");
                match result {
                    Ok(Some(paths)) => {
                        if let Some(p) = paths.first() {
                            for i in 0..this.tabs.len() {
                                if this.tabs[i].dirty.is_some() && !this.save_tab(i, cx) {
                                    return;
                                }
                            }
                            match this.portable.open_vault(p) {
                                Ok(v) => {
                                    this.install_vault(v, window, cx);
                                    this.session.recent.retain(|r| r != p);
                                    this.session.recent.insert(0, p.clone());
                                    this.session.recent.truncate(10);
                                    this.refresh();
                                    this.persist();
                                }
                                Err(e) => {
                                    this.status = e.to_string();
                                    let notice = window.prompt(
                                        PromptLevel::Warning,
                                        "Cannot open the selected vault",
                                        Some(&this.status),
                                        &[PromptButton::ok("OK")],
                                        cx,
                                    );
                                    this.dialog_busy = true;
                                    cx.spawn_in(window, async move |this, cx| {
                                        let _ = notice.await;
                                        let _ = this.update(cx, |this, cx| {
                                            this.dialog_busy = false;
                                            cx.notify();
                                        });
                                    })
                                    .detach();
                                }
                            }
                        }
                    }
                    Ok(None) => {}
                    Err(e) => {
                        log::error!("open-vault dialog: {e}");
                        this.status = e.to_string();
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn close_tab(&mut self, _: &CloseTab, window: &mut Window, cx: &mut Context<Self>) {
        self.close_index(self.active, window, cx);
    }
    fn close_index(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || index >= self.tabs.len() {
            return;
        }
        if self.tabs[index].dirty.is_some() && !self.save_tab(index, cx) {
            cx.notify();
            return;
        }
        self.capture_caret(index, None, cx);
        self.history.closing(&self.tabs[index], cx);
        self.remove_tab(index, window, cx);
        self.persist();
        cx.notify();
    }

    // Close and Trash decide saving and history separately. Only hand off
    // presentation once removal has succeeded, before publishing the session.
    fn remove_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.active = nxmd::tabs::active_after_close(self.active, index, self.tabs.len());
        let closed = self.tabs.remove(index);
        self.cancel_inactive_jump();
        self.images.borrow_mut().close(&closed.path);
        self.focus_active(window, cx);
        self.restore_caret(window, cx);
        self.menu = None;
    }
    fn dismiss_menu(&mut self, _: &DismissMenu, _: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }
    fn context_action(
        &mut self,
        action: usize,
        path: PathBuf,
        directory: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        if directory {
            self.creation_dir = Some(path);
            if action == 0 {
                self.new_note(&NewNote, window, cx);
            } else {
                self.new_folder(window, cx);
            }
        } else {
            if self.navigate(self.document(path), window, cx).is_ok()
                && self.tabs[self.active].editor().is_some()
            {
                match action {
                    0 => self.move_note(window, cx),
                    1 => self.save_copy(window, cx),
                    _ => self.trash_note(window, cx),
                }
            }
        }
        cx.notify();
    }
    fn keep_close(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let i = self.active;
        if self.dialog_busy || i >= self.tabs.len() {
            return;
        }
        if let Err(e) = self.checkpoint_now(i, cx) {
            self.status = format!("Cannot retain draft: {e}");
            cx.notify();
            return;
        }
        self.tabs[i].dirty = None;
        self.close_index(i, w, cx);
        self.scan_recovery();
        cx.notify();
    }
    fn reload_disk(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy {
            return;
        }
        let i = self.active;
        if self.tabs[i].move_block == Some(MoveBlock::Unverified) {
            self.status = nxmd::vault::UnverifiedMove.to_string();
            cx.notify();
            return;
        }
        let path = self.tabs[i].path.clone();
        match self.vault.as_ref().unwrap().load(&path) {
            Ok(doc) => {
                if let Err(e) = self.checkpoint_now(i, cx) {
                    self.status = e.to_string();
                    cx.notify();
                    return;
                }
                let t = &mut self.tabs[i];
                if let TabContent::Markdown {
                    doc: old, editor, ..
                } = &mut t.content
                {
                    editor.update(cx, |e, cx| {
                        e.set_text(doc.text.clone(), cx);
                        e.focus(w, cx);
                    });
                    *old = doc;
                    t.caret = caret::State::new(editor.read(cx));
                    t.caret.pristine = None;
                }
                t.move_block = None;
                t.slot = None;
                t.dirty = None;
                t.issue = None;
                t.checkpoint = t.generation;
                self.scan_recovery();
                self.status = "Reloaded disk version".into();
            }
            Err(e) => self.status = format!("Reload failed: {e:#}"),
        }
        cx.notify();
    }
    fn refresh_document_layout(&self, cx: &mut Context<Self>) {
        if let Some(editor) = self.tabs.get(self.active).and_then(Tab::editor) {
            editor.update(cx, |e, cx| e.refresh_layout(cx));
        }
    }

    fn toggle_sidebar(&mut self, _: &ToggleSidebar, w: &mut Window, cx: &mut Context<Self>) {
        if self.vault_search.is_some() {
            self.dismiss_vault_search(cx);
            self.focus_active(w, cx);
        }
        self.sidebar = !self.sidebar;
        self.refresh_document_layout(cx);
        self.persist();
        cx.notify();
    }
    fn new_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.new_path(NewPath::Folder, window, cx);
    }
    fn save_copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.new_path(NewPath::Copy, window, cx);
    }
    fn refuse_move_source(&mut self, i: usize) {
        let block = *self.tabs[i].move_block.get_or_insert(MoveBlock::Source);
        self.status = block.message();
        self.tabs[i].issue = Some(self.status.clone());
    }

    // A positive rename followed by failed verification is not a save
    // conflict that can be cleared by retrying against the old pathname.
    fn protect_unverified_move(&mut self, i: usize, cx: &App) {
        let tab = &mut self.tabs[i];
        tab.move_block = Some(MoveBlock::Unverified);
        tab.dirty = Some(Instant::now());
        tab.generation += 1;
        tab.issue = Some(nxmd::vault::UnverifiedMove.to_string());
        if let Err(e) = self.checkpoint_now(i, cx) {
            self.tabs[i].issue = Some(format!(
                "{} Draft write failed: {e}",
                nxmd::vault::UnverifiedMove
            ));
        }
    }

    fn move_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.new_path(NewPath::Move, window, cx);
    }
    fn new_note(&mut self, _: &NewNote, window: &mut Window, cx: &mut Context<Self>) {
        self.new_path(NewPath::Note, window, cx);
    }
    fn new_path(&mut self, kind: NewPath, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy {
            return;
        }
        let Some(vault) = self.vault.clone() else {
            self.status = "Open a vault first (Ctrl+O)".into();
            cx.notify();
            return;
        };
        if matches!(kind, NewPath::Move) {
            let Some(tab) = self.tabs.get(self.active) else {
                return;
            };
            let TabContent::Markdown { doc, editor, .. } = &tab.content else {
                return;
            };
            if editor.read(cx).source_revision().is_none() {
                self.status = "Finish input before moving the note.".into();
                cx.notify();
                return;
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
                return;
            }
            self.tabs[self.active].move_block = None;
            if !self.save_tab(self.active, cx) {
                cx.notify();
                return;
            }
            if self.publisher.remembers_views() && self.capture_caret(self.active, None, cx) {
                self.persist();
            }
        }
        let tab = self.tabs.get(self.active);
        if matches!(kind, NewPath::Move | NewPath::Copy) && tab.and_then(Tab::editor).is_none() {
            return;
        }
        let old = tab.map(|t| t.path.clone());
        let vault_id = self.vault_id;
        let original = if let (NewPath::Move, Some(tab)) = (kind, tab) {
            let TabContent::Markdown { doc, .. } = &tab.content else {
                return;
            };
            match vault.checked_move_source(doc) {
                Ok(file) => Some((file, tab.editor().unwrap().clone(), tab.generation)),
                Err(error) => {
                    log::warn!("Cannot open source for Move: {error:#}");
                    self.refuse_move_source(self.active);
                    cx.notify();
                    return;
                }
            }
        } else {
            None
        };
        let text = tab
            .filter(|_| matches!(kind, NewPath::Copy))
            .and_then(Tab::editor)
            .map(|e| e.read(cx).committed_text().to_owned())
            .unwrap_or_default();
        let suggested = match kind {
            NewPath::Folder => "New folder".into(),
            NewPath::Note => "Untitled.md".into(),
            NewPath::Copy => "Recovered.md".into(),
            NewPath::Move => old
                .as_ref()
                .unwrap()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        };
        self.dialog_busy = true;
        log::info!("dialog {kind:?} requested");
        let directory = self
            .creation_dir
            .take()
            .and_then(|p| vault.resolve(&p).ok())
            .unwrap_or_else(|| vault.root.clone());
        let result = cx.prompt_for_new_path(&directory, Some(&suggested));
        cx.spawn_in(window, async move |this, cx| {
            let result = result.await.map_err(anyhow::Error::from).and_then(|r| r);
            let _ = this.update_in(cx, |this, window, cx| {
                this.dialog_busy = false;
                log::info!("dialog {kind:?} completed");
                let result = (|| -> anyhow::Result<()> {
                    let Some(path) = result? else {
                        return Ok(());
                    };
                    if this.vault_id != vault_id {
                        anyhow::bail!("Vault changed while dialog was open");
                    }
                    // Windows pickers can spell the vault root with a short
                    // name or different casing. Keep the unmodified suffix
                    // so vault.resolve still validates every selected component.
                    let rel = match path.strip_prefix(&vault.root) {
                        Ok(rel) => rel,
                        Err(_) => {
                            let same_root = path
                                .ancestors()
                                .skip(1)
                                .find(|ancestor| {
                                    dunce::canonicalize(ancestor).ok().as_ref() == Some(&vault.root)
                                })
                                .context("Destination is outside the current vault")?;
                            path.strip_prefix(same_root)?
                        }
                    }
                    .to_path_buf();
                    if !matches!(kind, NewPath::Folder)
                        && !rel
                            .extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                    {
                        anyhow::bail!("Choose a Markdown (.md) filename");
                    }
                    match kind {
                        NewPath::Folder => vault.create(&rel, true)?,
                        NewPath::Note => {
                            vault.create(&rel, false)?;
                            this.navigate(this.document(rel), window, cx)?;
                        }
                        NewPath::Copy => {
                            if this.tabs.iter().any(|tab| tab.move_block.is_some()) {
                                let target = vault.move_destination(&rel)?;
                                anyhow::ensure!(
                                    !this.tabs.iter().any(|tab| tab.move_block.is_some()
                                        && tab.path.as_os_str().eq_ignore_ascii_case(target.as_os_str())),
                                    "Choose a separate copy name outside the disputed Move path"
                                );
                            }
                            vault.save_copy(&rel, &text)?;
                            this.navigate(this.document(rel), window, cx)?;
                        }
                        NewPath::Move => {
                            let (file, original_editor, generation) =
                                original.as_ref().context("Missing move source")?;
                            let i = this
                                .tabs
                                .iter()
                                .position(|t| t.editor() == Some(original_editor))
                                .context("Source tab closed")?;
                            anyhow::ensure!(
                                i == this.active && this.verified_explorer(),
                                "Active tab or vault changed while choosing the destination"
                            );
                            let tab = &this.tabs[i];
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
                                !this.tabs.iter().any(|t| t.path == rel),
                                "Destination already has an open tab"
                            );
                            if tab.path.parent() != rel.parent() && editor.read(cx).text().contains("![") {
                                let index = this.catalog.as_ref().context("Vault catalog unavailable")?.snapshot();
                                for src in editor.read(cx).image_references() {
                                    if let Ok(original) = nxmd::attachments::resolve_indexed(
                                        &vault, &tab.path, src, &index.images,
                                    ) {
                                        anyhow::ensure!(
                                            nxmd::attachments::resolve_indexed(&vault, &rel, src, &index.images).ok().as_ref() == Some(&original),
                                            "Moving this note would change the image reference {src}. Use a vault-relative image path before moving."
                                        );
                                    }
                                }
                            }
                            if let Err(error) = vault.move_document(doc, file, &rel) {
                                if error.is::<nxmd::vault::UnverifiedMove>() {
                                    log::error!("Unverified Move: {error:#}");
                                    this.protect_unverified_move(i, cx);
                                    this.refresh();
                                } else if vault.checked_move_source(doc).is_err() {
                                    this.refuse_move_source(i);
                                }
                                return Err(error);
                            }
                            this.retarget_moved_note(i, rel, window, cx)?;
                        }
                    }
                    this.refresh();
                    Ok(())
                })();
                if let Err(e) = result {
                    log::error!("dialog operation failed: {e}");
                    this.status = e.to_string();
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn trash_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || self.tabs.is_empty() || !self.save_tab(self.active, cx) {
            return;
        }
        let path = self.tabs[self.active].path.clone();
        let vault = self.vault.clone().unwrap();
        self.dialog_busy = true;
        log::info!("dialog trash requested");
        let result = window.prompt(
            PromptLevel::Warning,
            "Move note to recovery folder?",
            Some("The file will be retained in .nxmd-trash inside your vault."),
            &[
                PromptButton::ok("Move to trash"),
                PromptButton::cancel("Cancel"),
            ],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let result = result.await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.dialog_busy = false;
                log::info!("dialog trash completed");
                if matches!(result, Ok(0))
                    && this.vault.as_ref().map(|v| &v.root) == Some(&vault.root)
                {
                    if let Some(i) = this.tabs.iter().position(|t| t.path == path) {
                        if !this.save_tab(i, cx) {
                            return;
                        }
                        match vault.trash(&path) {
                            Ok(_) => {
                                this.history.forget(&path);
                                this.remove_tab(i, w, cx);
                                this.refresh();
                                this.persist();
                            }
                            Err(e) => this.status = e.to_string(),
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
impl Workspace {
    fn tree_row(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        use crate::design::*;
        let colors = crate::theme::palette(cx);
        let epoch = self.vault_id;
        let (entry, depth) = &self.entries[index];
        let path = entry.path.clone();
        let directory = entry.directory;
        let expanded = self.expanded.contains(&path);
        let active = self.tabs.get(self.active).is_some_and(|t| t.path == path);
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let tooltip: SharedString = path.to_string_lossy().to_string().into();
        let right = path.clone();
        div()
            .id(SharedString::from(format!("tree:{}", path.display())))
            .relative()
            .h(px(30.))
            .w(px(self.sidebar_width))
            .px(px(8.))

            .flex()
            .items_center()
            .gap(px(6.))
            .pl(px(16. + *depth as f32 * 14.))
            .cursor_pointer()
            .bg(rgb(if active { colors.tree_selected } else { colors.explorer }))
            .text_color(rgb(colors.text))
            .hover(|s| s.bg(rgb(colors.hover)))
            .when(active, |row| row.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(rgb(colors.focus))))
            .tooltip(move |_, cx| tip(tooltip.clone(), cx))
            .child(if directory {
                icon(colors, if expanded { "down" } else { "chevron" })
                    .size(px(12.))
                    .into_any_element()
            } else {
                div().w(px(12.)).into_any_element()
            })
            .child(
                icon(colors, if directory {
                    "folder"
                } else if nxmd::images::supported(&path) {
                    "image"
                } else {
                    "note"
                })
                .text_color(rgb(if directory {
                    colors.muted
                } else if active {
                    colors.accent
                } else {
                    colors.muted
                })),
            )
            .child(div().flex_1().min_w_0().text_ellipsis().child(name))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                    let size = w.viewport_size();
                    s.menu = Some((
                        right.clone(),
                        directory,
                        point(
                            e.position.x.min((size.width - px(240.)).max(px(0.))),
                            e.position.y.min((size.height - px(180.)).max(px(0.))),
                        ),
                    ));
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |s, _, w, cx| {
                if epoch != s.vault_id { return; }
                s.menu = None;
                if directory {
                    let began = Instant::now();
                    s.toggle_directory(epoch, &path);
                    log::info!(
                        "explorer toggle: {} rows={} elapsed_us={} epoch={:?} ready={}",
                        path.display(),
                        s.entries.len(),
                        began.elapsed().as_micros(),
                        epoch,
                        s.catalog.as_ref().is_some_and(|c| c.snapshot().ready)
                    );
                } else {
                    let _ = s.navigate(s.document(path.clone()), w, cx);
                }
                cx.notify();
            }))
            .into_any_element()
    }
    fn menu_view(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = crate::theme::palette(cx);
        let (path, directory, position) = self.menu.clone()?;
        let names: Vec<&'static str> = if nxmd::images::supported(&path) && !directory {
            vec!["Open image"]
        } else if directory {
            vec!["New note here", "New folder here"]
        } else {
            vec!["Rename / move…", "Save as copy…", "Move to trash…"]
        };
        let items = names
            .into_iter()
            .enumerate()
            .map(|(i, label)| {
                let target = path.clone();
                div()
                    .id(("menu-action", i))
                    .h(px(32.))
                    .px_3()
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .text_color(rgb(if !directory && i == 2 { colors.danger } else { colors.popup_text }))
                    .hover(|s| s.bg(rgb(colors.popup_hover)))
                    .child(label)
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.context_action(i, target.clone(), directory, w, cx);
                    }))
                    .into_any_element()
            })
            .collect::<Vec<_>>();
        Some(
            div()
                .id("context-menu")
                .absolute()
                .left(position.x)
                .top(position.y)
                .w(px(228.))
                .p(px(5.))
                .bg(rgb(colors.popup))
                .border_1()
                .border_color(rgb(colors.popup_border))
                .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                    s.menu = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .px_3()
                        .py_2()
                        .text_size(px(11.))
                        .text_color(rgb(colors.muted))
                        .text_ellipsis()
                        .child(
                            path.file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string(),
                        ),
                )
                .children(items)
                .into_any_element(),
        )
    }
}
impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use crate::design::*;
        let colors = crate::theme::palette(cx);
        self.sync_vault_search(false, cx);
        self.sync_find(cx);
        let find_panel = self.find_panel(window, cx);
        self.schedule_jump_frame(window, cx);
        let vault_name = self
            .vault
            .as_ref()
            .and_then(|v| v.root.file_name())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "Your workspace".into());
        let active = self.tabs.get(self.active);
        let active_path = active
            .map(|t| t.path.to_string_lossy().to_string())
            .unwrap_or_else(|| "No note selected".into());
        let save_label = active
            .map(|t| {
                if matches!(t.content, TabContent::Image) {
                    "Read-only image"
                } else if t.issue.is_some() {
                    "Review file"
                } else if t.dirty.is_some() {
                    "Saving…"
                } else {
                    if self.publisher.saved() {
                        "All changes saved"
                    } else {
                        "Note saved"
                    }
                }
            })
            .unwrap_or("Local files · No account");
        let status_color = if active.is_some_and(|t| t.issue.is_some()) {
            colors.danger
        } else {
            colors.status
        };
        let issue = active.and_then(|t| t.issue.clone());
        let recovery_banner = self.pending.first().map(|c| {
            format!(
                "Unsaved draft · {} · {}",
                c.draft.vault.display(),
                c.draft.note.display()
            )
        });
        let editor = active.and_then(Tab::editor).cloned();
        let image_path = active
            .filter(|t| matches!(t.content, TabContent::Image))
            .map(|t| t.path.clone());
        let tabs = self
            .tabs
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let selected = i == self.active;
                let request = self.document(t.path.clone()).focus_existing();
                let title = t
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let tooltip: SharedString = t.path.to_string_lossy().to_string().into();
                div()
                    .id(("tab", i))
                    .h(px(44.))
                    .w(px(184.))
                    .flex_shrink_0()
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .border_b_2()
                    .border_color(rgb(if selected { colors.tab_indicator } else { colors.tab_strip }))
                    .bg(rgb(if selected { colors.tab_active } else { colors.tab_strip }))
                    .text_color(rgb(if selected { colors.text } else { colors.muted }))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(colors.surface)))
                    .tooltip(move |_, cx| tip(tooltip.clone(), cx))
                    .child(
                        icon(colors, if matches!(t.content, TabContent::Image) {
                            "image"
                        } else {
                            "note"
                        })
                        .size(px(14.))
                        .text_color(rgb(if selected {
                            colors.accent
                        } else {
                            colors.muted
                        })),
                    )
                    .child(div().flex_1().min_w_0().text_ellipsis().child(title))
                    .child(
                        div()
                            .text_color(rgb(if t.issue.is_some() { colors.danger } else { colors.accent }))
                            .child(if t.issue.is_some() {
                                "!"
                            } else if t.dirty.is_some() {
                                "•"
                            } else {
                                ""
                            }),
                    )
                    .child(
                        button(colors, ("tab-close", i), "close", "Close tab · Ctrl+W")
                            .size(px(22.))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |s, _, w, cx| {
                                    cx.stop_propagation();
                                    s.close_index(i, w, cx);
                                }),
                            ),
                    )
                    .on_mouse_down(
                        MouseButton::Middle,
                        cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.close_index(i, w, cx);
                        }),
                    )
                    .on_click(cx.listener(move |s, _, w, cx| {
                        let _ = s.navigate(request.clone(), w, cx);
                    }))
                    .into_any_element()
            })
            .collect::<Vec<_>>();
        let menu = self.menu_view(cx);
        let tree = uniform_list(
            "file-tree",
            self.entries.len(),
            cx.processor(|s, range: std::ops::Range<usize>, _, cx| {
                range.map(|i| s.tree_row(i, cx)).collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.tree_scroll)
        .flex_1()
        .min_h_0();
        let searching = self.vault_search.is_some();
        let search_view = self.search_sidebar(cx);
        let sidebar = div()
            .w(px(self.sidebar_width))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(colors.explorer))
            .child(
                div()
                    .h(px(64.))
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .border_b_1()
                    .border_color(rgb(colors.border))
                    .child(logo(34.))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_ellipsis()
                                    .child(vault_name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(colors.muted))
                                    .child("LOCAL VAULT"),
                            ),
                    )
                    .child(
                        button(colors, "open-vault", "down", "Open another vault · Ctrl+O")
                            .on_click(cx.listener(|s, _, w, cx| s.open_vault(&OpenVault, w, cx))),
                    ),
            )
            .child(
                div()
                    .h(px(40.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .id("explorer-view")
                                    .text_size(px(10.))
                                    .text_color(rgb(if searching { colors.muted } else { colors.text }))
                                    .cursor_pointer()
                                    .child("EXPLORER")
                                    .on_click(cx.listener(|s, _, w, cx| {
                                        if s.vault_search.is_some() {
                                            s.dismiss_vault_search(cx);
                                            s.focus_active(w, cx);
                                        }
                                    })),
                            )
                            .child(
                                div()
                                    .id("search-view")
                                    .text_size(px(10.))
                                    .text_color(rgb(if searching { colors.accent } else { colors.muted }))
                                    .cursor_pointer()
                                    .child("SEARCH")
                                    .on_click(cx.listener(|s, _, w, cx| {
                                        s.open_vault_search(&OpenVaultSearch, w, cx)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(2.))
                            .child(button(colors, "new-note", "plus", "New note · Ctrl+N").on_click(
                                cx.listener(|s, _, w, cx| {
                                    s.creation_dir = None;
                                    s.new_note(&NewNote, w, cx);
                                }),
                            ))
                            .child(button(colors, "new-folder", "folder-plus", "New folder").on_click(
                                cx.listener(|s, _, w, cx| {
                                    s.creation_dir = None;
                                    s.new_folder(w, cx);
                                }),
                            )),
                    ),
            )
            .when(!searching, |el| el.child(tree))
            .children(search_view)
            .child(
                div()
                    .h(px(38.))
                    .px(px(20.))
                    .flex()
                    .items_center()
                    .text_size(px(11.))
                    .text_color(rgb(colors.muted))
                    .border_t_1()
                    .border_color(rgb(colors.border))
                    .font_weight(FontWeight::SEMIBOLD)
                    .map(|footer| {
                        if !self.publisher.remembers_views() {
                            footer.child(
                                div()
                                    .id("upgrade-workspace")
                                    .cursor_pointer()
                                    .text_color(rgb(colors.text))
                                    .child("Remember positions…")
                                    .on_click(cx.listener(|s, _, w, cx| s.enable_folders(w, cx))),
                            )
                        } else {
                            footer.child("NXMD")
                        }
                    }),
            );
        let is_image = image_path.is_some();
        let main_content = if let Some(path) = image_path {
            let state = self.images.borrow_mut().request(ImageKey {
                note: path.clone(),
                source: String::new(),
            });
            let content = match state {
                ImageState::Ready { image, size, .. } => {
                    let viewport = window.viewport_size();
                    let available = (
                        f32::from(viewport.width)
                            - if self.sidebar {
                                self.sidebar_width + 67.
                            } else {
                                64.
                            },
                        f32::from(viewport.height) - 174.,
                    );
                    let (w, h) = nxmd::images::fit(size, available);
                    let visible = window.is_visible() && w > 0. && h > 0.;
                    let ids = [image.id];
                    if self.images.borrow_mut().visible(
                        if visible { &ids } else { &[] },
                        Instant::now(),
                    ) {
                        let workspace = cx.weak_entity();
                        cx.defer(move |cx| {
                            let _ = workspace.update(cx, |this, cx| this.arm_playback(cx));
                        });
                    }
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(img(image).w(px(w)).h(px(h)).object_fit(ObjectFit::Contain))
                        .child(
                            div()
                                .text_color(rgb(colors.muted))
                                .child(format!("{} × {} · Read only", size.0, size.1)),
                        )
                        .into_any_element()
                }
                ImageState::Error(error) => div()
                    .text_color(rgb(colors.danger))
                    .child(error)
                    .into_any_element(),
                _ => div()
                    .text_color(rgb(colors.muted))
                    .child("Loading image…")
                    .into_any_element(),
            };
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .p_6()
                .child(content)
                .into_any_element()
        } else if let Some(editor) = editor {
            // Reserve a small typing area (four em) when the sidebar or a
            // narrow window leaves less space than the requested margins.
            // Keep the stored preference so widening restores the full inset.
            let sidebar = if self.sidebar { self.sidebar_width + 3. } else { 0. };
            let room = f32::from(window.viewport_size().width) - sidebar;
            let mut padding = self.appearance.horizontal_padding.unwrap_or(40.);
            if self.appearance.horizontal_padding.is_some() || self.appearance.font_size.is_some() {
                let minimum = self.appearance.font_size.unwrap_or(18.) * 4.;
                padding = padding.min(((room - minimum) / 2.).max(0.));
            }
            div()
                .id("document")
                .track_scroll(&self.document_scroll)
                .on_scroll(cx.listener(|s, _, _, _| {
                    s.interrupt_restoration();
                    if s.publisher.remembers_views() && let Some(tab) = s.tabs.get_mut(s.active) {
                        tab.caret.scrolled(Instant::now());
                    }
                }))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(px(padding))
                .pt(px(if editor.read(cx).starts_with_heading() { 20. } else { 40. }))
                .pb(px(40.))
                .child(
                    div()
                        .max_w(px(self.appearance.content_width.unwrap_or(760.)))
                        .mx_auto()
                        .w_full()
                        .font_family("Segoe UI")
                        .text_size(px(18.))
                        .line_height(relative(1.65))
                        .text_color(rgb(colors.editor_text))
                        .child(editor),
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(14.))
                .child(logo(84.))
                .child(
                    div()
                        .text_size(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .child("NXMD"),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(colors.muted))
                        .child("Your notes. Your files. Your machine."),
                )
                .child(
                    div()
                        .id("welcome-open")
                        .mt(px(10.))
                        .px(px(18.))
                        .py(px(9.))
                        .bg(rgb(colors.accent_fill))
                        .text_color(rgb(colors.on_accent))
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(colors.action_hover)))
                        .child(if self.vault.is_some() {
                            "Create a note   Ctrl+N"
                        } else {
                            "Open a vault   Ctrl+O"
                        })
                        .on_click(cx.listener(|s, _, w, cx| {
                            if s.vault.is_some() {
                                s.new_note(&NewNote, w, cx);
                            } else {
                                s.open_vault(&OpenVault, w, cx);
                            }
                        })),
                )
                .into_any_element()
        };
        let workspace = div()
            .relative()
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::open_settings))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(colors.canvas))
            .text_color(rgb(colors.text))
            .font_family("Segoe UI")
            .text_size(px(13.))
            .capture_any_mouse_down(cx.listener(|s, _, _, _| s.interrupt_restoration()))
            .capture_key_down(cx.listener(|s, _, _, _| s.interrupt_restoration()))
            .when(self.find.is_some(), |el| el.key_context("FindOpen"))
            .map(|el| self.bind_find_actions(el, cx))
            .on_action(cx.listener(Self::open_vault_search))
            .on_action(cx.listener(Self::show_quick_open))
            .on_action(cx.listener(Self::open_vault))
            .when(self.quick_open.is_none(), |root| {
                root.on_action(cx.listener(|s, _: &HistoryBack, w, cx| s.travel_history(false, w, cx)))
                    .on_action(cx.listener(|s, _: &HistoryForward, w, cx| s.travel_history(true, w, cx)))
                    .on_action(cx.listener(Self::refresh_explorer))
                    .on_action(cx.listener(Self::close_tab))
                    .on_action(cx.listener(Self::toggle_sidebar))
                    .when(
                        (self.find.is_none() && self.vault_search.is_none()) || self.menu.is_some(),
                        |root| root.on_action(cx.listener(Self::dismiss_menu)),
                    )
                    .on_action(cx.listener(Self::paste_image))
                    .on_action(cx.listener(Self::save))
                    .on_action(cx.listener(Self::recover))
                    .on_action(cx.listener(Self::new_note))
                    .on_drop(cx.listener(|s, paths: &ExternalPaths, _, cx| {
                        s.insert_images(
                            paths
                                .paths()
                                .iter()
                                .map(|p| (Vec::new(), Some(p.clone())))
                                .collect(),
                            cx,
                        );
                    }))
            })
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                if s.resizing && e.pressed_button != Some(MouseButton::Left) {
                    s.resizing = false;
                    s.persist();
                }
                if s.resizing {
                    s.sidebar_width = f32::from(e.position.x).clamp(190., 380.);
                    s.refresh_document_layout(cx);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    if s.resizing {
                        s.resizing = false;
                        s.persist();
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .children(self.sidebar.then_some(sidebar))
                    .children(self.sidebar.then(|| {
                        div()
                            .id("sidebar-resize")
                            .w(px(3.))
                            .h_full()
                            .bg(rgb(colors.canvas))
                            .border_l_1().border_color(rgb(colors.border))
                            .cursor(CursorStyle::ResizeLeftRight)
                            .hover(|s| s.bg(rgb(colors.accent)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|s, _, _, cx| {
                                    s.resizing = true;
                                    cx.stop_propagation();
                                }),
                            )
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .h(px(44.))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .bg(rgb(colors.tab_strip))
                                    .border_b_1()
                                    .border_color(rgb(colors.border))
                                    .child(
                                        div().px(px(8.)).child(
                                            button(colors,
                                                "toggle-sidebar",
                                                "panel",
                                                "Toggle explorer · Ctrl+Shift+L",
                                            )
                                            .on_click(
                                                cx.listener(|s, _, w, cx| {
                                                    s.toggle_sidebar(&ToggleSidebar, w, cx)
                                                }),
                                            ),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .id("tabs")
                                            .flex_1()
                                            .min_w_0()
                                            .h_full()
                                            .overflow_x_scroll()
                                            .flex()
                                            .children(tabs),
                                    )
                                    .child(button(colors, "settings", "settings", "Settings · Ctrl+,")
                                        .on_click(cx.listener(|s, _, w, cx| s.open_settings(&OpenSettings, w, cx))))
                                    .children([false, true].map(|forward| {
                                        let (id, label, arrow) = if forward {
                                            ("history-forward", "Forward · Ctrl+Alt+Right", "→")
                                        } else {
                                            ("history-back", "Back · Ctrl+Alt+Left", "←")
                                        };
                                        let enabled = self.history.available(forward) && self.quick_open.is_none();
                                        div().id(id).w(px(26.)).text_center().child(arrow)
                                            .text_color(rgb(if enabled { colors.text } else { colors.muted }))
                                            .tooltip(move |_, cx| tip(label.into(), cx))
                                            .when(enabled, |b| b.cursor_pointer().hover(|b| b.bg(rgb(colors.hover)))
                                                .on_click(cx.listener(move |s, _, w, cx| s.travel_history(forward, w, cx))))
                                    })),
                            )
                            .child(
                                div()
                                    .h(px(38.))
                                    .flex_shrink_0()
                                    .px(px(32.))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .text_size(px(11.))
                                    .text_color(rgb(colors.muted))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_ellipsis()
                                            .child(active_path.clone()),
                                    )
                                    .when(find_panel.is_none(), |el| {
                                        el.child(div().text_color(rgb(colors.accent)).child(if is_image {
                                            "IMAGE"
                                        } else {
                                            "LIVE PREVIEW"
                                        }))
                                    })
                                    .children(find_panel),
                            )
                            .child(main_content)
                            .children(issue.map(|message| {
                                div().bg(rgb(colors.surface)).p_2().child(message).child(
                                    div()
                                        .flex()
                                        .gap_2()
                                        .child(
                                            crate::review::action(colors, "disk", "Inspect disk").on_click(
                                                cx.listener(|s, _, _, cx| {
                                                    let r = s
                                                        .vault
                                                        .as_ref()
                                                        .unwrap()
                                                        .load(&s.tabs[s.active].path)
                                                        .and_then(|d| {
                                                            crate::review::inspect(d.text, cx)
                                                        });
                                                    if let Err(e) = r {
                                                        s.status = format!("{e:#}");
                                                        cx.notify();
                                                    }
                                                }),
                                            ),
                                        )
                                        .child(
                                            crate::review::action(colors, "conf-copy", "Save as copy…")
                                                .on_click(
                                                    cx.listener(|s, _, w, cx| s.save_copy(w, cx)),
                                                ),
                                        )
                                        .child(
                                            crate::review::action(colors,
                                                "conf-reload",
                                                "Keep draft and reload disk",
                                            )
                                            .on_click(
                                                cx.listener(|s, _, w, cx| s.reload_disk(w, cx)),
                                            ),
                                        )
                                        .child(
                                            crate::review::action(colors,
                                                "conf-close",
                                                "Keep draft and close",
                                            )
                                            .on_click(
                                                cx.listener(|s, _, w, cx| s.keep_close(w, cx)),
                                            ),
                                        ),
                                )
                            }))
                            .children(recovery_banner.map(|label| {
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .p_2()
                                    .bg(rgb(colors.surface))
                                    .child(
                                        crate::review::action(colors, "restore", "Restore draft…")
                                            .on_click(cx.listener(|s, _, w, cx| {
                                                s.recover(&Recover, w, cx)
                                            })),
                                    )
                                    .child(crate::review::action(colors, "later", "Later").on_click(
                                        cx.listener(|s, _, _, cx| {
                                            s.pending.clear();
                                            s.status =
                                                "Drafts retained · Ctrl+Shift+R to review".into();
                                            cx.notify();
                                        }),
                                    ))
                                    .child(label)
                            })),
                    ),
            )
            .child(
                div()
                    .h(px(28.))
                    .flex_shrink_0()
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_t_1()
                    .border_color(rgb(colors.border))
                    .bg(rgb(colors.status_bar))
                    .text_size(px(11.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .min_w_0()
                            .child(div().size(px(6.)).flex_shrink_0().bg(rgb(
                                if active.is_some_and(|t| t.issue.is_some()) {
                                    colors.status_issue
                                } else {
                                    colors.status_ok
                                },
                            )))
                            .child(div().text_color(rgb(status_color)).child(save_label)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .mx(px(20.))
                            .text_ellipsis()
                            .text_color(rgb(colors.muted))
                            .child(
                                if self.status == "Local Markdown · Live Preview"
                                    || self.status == "Saved locally"
                                {
                                    String::new()
                                } else {
                                    self.status.clone()
                                },
                            ),
                    )
                    .when_some(self.publisher.warning(), |bar, warning| {
                        bar.child(
                            div()
                                .id("session-retry")
                                .text_color(rgb(colors.danger))
                                .cursor_pointer()
                                .child(format!("{warning}  ·  Retry"))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    if !s.close_prompt {
                                        s.capture_all_carets(cx);
                                        s.publisher.retry(&s.portable, &s.session);
                                        cx.notify();
                                    }
                                })),
                        )
                    })
                    .child(div().text_color(rgb(colors.muted)).child(if is_image {
                        "Image  ·  Read only"
                    } else {
                        "Markdown  ·  UTF-8"
                    })),
            )
            // Capture before the inner table can consume a wheel event,
            // including the interval before the next editor paints.
            .child({
                let owner = cx.weak_entity();
                canvas(|_, _, _| (), move |_, _, w, _| {
                    w.on_mouse_event(move |_: &ScrollEvent, phase, _, cx| {
                        if phase == DispatchPhase::Capture {
                            let _ = owner.update(cx, |s, _| s.interrupt_restoration());
                        }
                    });
                }).absolute().size(px(0.))
            })
            .children(menu)
            .children(self.quick_open_panel(window, cx));
        // Sibling focus trees keep Settings keystrokes out of note and workspace actions.
        div().relative().size_full().child(workspace).children(self.settings_panel(window, cx))
    }
}
