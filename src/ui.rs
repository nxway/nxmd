mod caret;
mod explorer;
mod find;
mod menu;
mod navigation;
mod web;
#[cfg(windows)]
mod coverage;
mod playback;
mod quick_open;
mod session;
mod single;
mod settings;
mod tab_strip;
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
    single::bind_keys(cx);
    tab_strip::bind_keys(cx);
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
        KeyBinding::new("ctrl-shift-o", RecentVaults, None),
        KeyBinding::new("ctrl-shift-e", FocusExplorer, None),
        KeyBinding::new("enter", ExplorerAccept, Some("ExplorerName > SingleLineInput")),
        KeyBinding::new("escape", ExplorerCancel, Some("ExplorerName > SingleLineInput")),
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
        RecentVaults,
        FocusExplorer,
        ExplorerAccept,
        ExplorerCancel,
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
    single: Option<nxmd::portable::SingleFile>,
    id: tab_strip::Id,
    scroll: Point<Pixels>,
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
    #[cfg(windows)]
    coverage: coverage::Coverage,
    animation_wake: Option<(Instant, Task<()>)>,
    import_busy: bool,
    focus: FocusHandle,
    menu: Option<menu::Menu>,
    strip: tab_strip::Strip,
    creation_dir: Option<PathBuf>,
    sidebar_width: f32,
    resizing: bool,
    next_external_check: Instant,
    tree_scroll: UniformListScrollHandle,
    tree_focus: FocusHandle,
    panel_focus: FocusHandle,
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
    file_prompt: Option<single::Prompt>,
    #[cfg(windows)]
    receiver: Option<crate::instance::Receiver>,
    file_launch: bool,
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
        let timer = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                if this.update_in(cx, |this, _w, cx| {
                    this.tick(cx);
                    #[cfg(windows)]
                    this.receive_file(_w, cx);
                }).is_err() {
                    break;
                }
            }
        });
        let paths = if vault.is_some() && vault.as_ref().map(|v| &v.root)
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
            #[cfg(windows)]
            coverage: coverage::Coverage::new(window),
            animation_wake: None,
            import_busy: false,
            focus: cx.focus_handle(),
            menu: None,
            strip: Default::default(),
            creation_dir: None,
            sidebar_width: session.sidebar_width.clamp(190., 380.),
            resizing: false,
            next_external_check: Instant::now(),
            tree_scroll: UniformListScrollHandle::default(),
            tree_focus: cx.focus_handle(),
            panel_focus: cx.focus_handle(),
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
            file_prompt: None,
            #[cfg(windows)]
            receiver: None,
            file_launch: false,
            _timer: timer,
        };
        cx.observe_window_activation(window, |s, w, cx| {
            if !w.is_window_active() {
                s.dismiss_menu(&DismissMenu, w, cx);
            }
        })
        .detach();
        app.mount_explorer();
        app.scan_recovery();
        app.initial_tree();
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
    fn vault_selection(&self) -> usize {
        let active = self.tabs.get(self.active).filter(|t| t.single.is_none()).map(|t| &t.path)
            .or_else(|| self.session.tabs.get(self.session.active));
        self.tabs.iter().filter(|t| t.single.is_none())
            .position(|t| Some(&t.path) == active).unwrap_or(0)
    }
    fn persist(&mut self) {
        if self.file_launch && self.vault.is_none() { return; }
        self.session.active = self.vault_selection();
        self.session.vault = self.vault.as_ref().map(|v| v.root.clone());
        self.session.tabs = self.tabs.iter().filter(|t| t.single.is_none()).map(|t| t.path.clone()).collect();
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
    fn initial_tree(&mut self) {
        // On Windows a single subtree watch starts before the first
        // listing. Other backends still need the registration-gap scan.
        #[cfg(windows)]
        self.rebuild_tree();
        #[cfg(not(windows))]
        self.refresh();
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
            self.reveal_tree_selection();
        }
    }
    fn refresh_explorer(&mut self, _: &RefreshExplorer, _: &mut Window, cx: &mut Context<Self>) {
        if self.folder_busy() || !self.check_vault(cx) { return; }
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
                if path.is_relative() { self.bind_note_images(&mut e, &path); }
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
            single: None,
            id: tab_strip::Id::new(),
            scroll: Point::default(),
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
            if let Err(e) = crate::review::open(candidate, self.portable.clone(), cx) {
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
        let t = &mut self.tabs[i];
        if t.single.is_some() {
            self.publisher.check_recovery_owner(&self.portable)?;
        }
        // Draft scope describes this one file for manual recovery. It never mounts a vault.
        let root_path = t.single.as_ref().and_then(|f| f.path().parent())
            .or_else(|| self.vault.as_ref().map(|v| v.root.as_path())).context("Missing document owner")?;
        let TabContent::Markdown { doc, editor, .. } = &t.content else {
            anyhow::bail!("Expected Markdown")
        };
        if t.slot.is_none() {
            let root = self.portable.recovery_root();
            let parent = root
                .parent()
                .ok_or_else(|| anyhow::anyhow!("Missing recovery parent"))?;
            anyhow::ensure!(
                t.single.is_some() || !parent.starts_with(root_path),
                "Recovery directory is inside this vault"
            );
            std::fs::create_dir_all(parent)?;
            let actual = dunce::canonicalize(parent)?.join("recovery-v1");
            anyhow::ensure!(
                t.single.is_some() || !actual.starts_with(root_path),
                "Recovery directory is inside this vault"
            );
            if actual.exists() {
                anyhow::ensure!(
                    t.single.is_some() || !dunce::canonicalize(&actual)?.starts_with(root_path),
                    "Recovery directory resolves inside vault"
                );
            }
            t.slot = Some(nxmd::recovery::Slot::new(&actual)?);
        }
        Ok((
            t.slot.clone().unwrap(),
            nxmd::recovery::Draft {
                version: 1,
                vault: root_path.to_owned(),
                note: doc.path.clone(),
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
            if t.single.is_some() && t.slot.is_some() {
                self.publisher.check_recovery_owner(&self.portable)?;
            }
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
        if self.tabs[i].single.is_none() && !self.check_vault(cx) {
            self.tabs[i].issue = Some(self.status.clone());
            return false;
        }
        if let Some(block) = self.tabs[i].move_block {
            self.status = block.message();
            self.tabs[i].issue = Some(self.status.clone());
            return false;
        }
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
        let result = match &mut t.single {
            Some(file) => file.save(&self.portable, doc),
            None => self.vault.as_ref().context("Missing vault").and_then(|v| v.save(doc)),
        };
        match result {
            Ok(()) => {
                if t.dirty.is_some() {
                    if t.single.is_none() && doc.location().is_none() && let Some(v) = &self.vault {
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
        self.tick_tab_drag(cx);
        if self.folder_busy() { return; }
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
            if check_external && (self.tabs[i].single.is_some() || !self.explorer.revoked)
                && self.tabs[i].issue.is_none()
                && let TabContent::Markdown { doc, .. } = &self.tabs[i].content
                && let Err(e) = match &self.tabs[i].single {
                    Some(f) => f.verify(&self.portable, doc),
                    None => self.vault.as_ref().context("Missing vault").and_then(|v| v.verify(doc)),
                }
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
        if self.find_field_focused(window, cx) || self.vault_query_focused(window, cx)
            || self.tree_focus.is_focused(window) {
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
        if self.is_single() {
            self.status = "Open the folder as a vault (Ctrl+O) to add images".into();
            cx.notify();
            return;
        }
        if self.folder_busy() || !self.check_vault(cx) { return; }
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
            let identity = self.explorer.identity.clone();
            async move {
                inputs
                    .into_iter()
                    .map(|(bytes, source)| {
                        let bytes = match source {
                            Some(p) => nxmd::images::read(&p)?,
                            None => nxmd::images::clipboard_bytes(&bytes)?,
                        };
                        nxmd::attachments::import_for_vault(
                            &vault, &note, &bytes, &placement, identity.as_deref(),
                        )
                    })
                    .collect::<Vec<anyhow::Result<String>>>()
            }
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.import_busy = false;
                if this.vault_id != vault_id || !this.check_vault(cx) {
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
            if self.explorer.revoked {
                self.dismiss_vault_search(cx);
                cx.notify();
                return;
            }
            if let Some(picker) = &mut self.quick_open {
                picker.refresh(&snapshot, cx, false);
            }
            if snapshot.image_revision != self.image_revision {
                self.image_revision = snapshot.image_revision;
                self.images.borrow_mut().refresh_active();
                for tab in &self.tabs {
                    if let Some(editor) = tab.editor() {
                        editor.update(cx, |e, cx| e.refresh_images(cx));
                    }
                }
            }
            if let Some(error) = &snapshot.error {
                self.status = error.clone();
            } else if !snapshot.ready {
                // A restart after a folder action can publish a partial tree.
                // Preserve its result, including refusals and recovery paths.
                if matches!(self.status.as_str(), "Local Markdown · Live Preview" | "Saved locally") {
                    self.status = "Indexing local image filenames…".into();
                }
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
                // Fill the now-free serial slot. Recheck the catalog and owner
                // instead of queuing another decode against an old snapshot.
                if !this.folder_busy() && !this.explorer.revoked {
                    this.poll_images(cx);
                }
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
                                    this.initial_tree();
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
        self.close_kept_draft(i, w, cx);
        self.scan_recovery();
        cx.notify();
    }
    fn reload_disk(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || (!self.is_single() && !self.check_vault(cx)) {
            return;
        }
        let i = self.active;
        if self.tabs[i].move_block == Some(MoveBlock::Unverified) {
            self.status = nxmd::vault::UnverifiedMove.to_string();
            cx.notify();
            return;
        }
        match self.read_disk(i) {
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
        if self.vault_search.is_some() || self.tree_focus.is_focused(w) {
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
        if self.is_single() {
            self.prompt_path(true, window, cx);
        } else {
            self.new_path(NewPath::Copy, window, cx);
        }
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
        if !self.is_single() { self.new_path(NewPath::Move, window, cx); }
    }
    fn new_note(&mut self, _: &NewNote, window: &mut Window, cx: &mut Context<Self>) {
        self.new_path(NewPath::Note, window, cx);
    }
    fn new_path(&mut self, kind: NewPath, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || !self.check_vault(cx) {
            return;
        }
        let Some(vault) = self.vault.clone() else {
            self.status = "Open a vault first (Ctrl+O)".into();
            cx.notify();
            return;
        };
        let original = if matches!(kind, NewPath::Move) {
            let Some(source) = self.prepare_note_move(&vault, cx) else { return };
            Some(source)
        } else { None };
        let tab = self.tabs.get(self.active);
        if matches!(kind, NewPath::Move | NewPath::Copy) && tab.and_then(Tab::editor).is_none() {
            return;
        }
        let old = tab.map(|t| t.path.clone());
        let vault_id = self.vault_id;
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
                    if this.vault_id != vault_id || !this.check_vault(cx) {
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
                            this.commit_note_move(&vault, rel, original.as_ref().context("Missing move source")?, window, cx)?;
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
        if self.is_single() || self.dialog_busy || self.tabs.is_empty() || !self.save_tab(self.active, cx) {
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
                                this.forget_closed_below(&path, None);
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
    fn tree_row(&self, index: usize, w: &Window, cx: &mut Context<Self>) -> AnyElement {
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
        let selected = self.explorer.selected.as_deref() == Some(&path) && self.tree_focus.is_focused(w);
        let right = path.clone();
        div()
            .id(SharedString::from(format!("tree:{}", path.display())))
            .role(Role::TreeItem).aria_label(name.clone()).aria_level(*depth + 1)
            .aria_selected(selected)
            .when(directory, |row| row.aria_expanded(expanded))
            .when(selected, |row| row.aria_active_descendant())
            .when(directory, |row| self.drag_folder(row, path.clone(), cx))
            .relative()
            .h(px(30.))
            .w(px(self.sidebar_width))
            .px(px(8.))

            .flex()
            .items_center()
            .gap(px(6.))
            .pl(px(16. + *depth as f32 * 14.))
            .cursor_pointer()
            .bg(rgb(if selected || active { colors.tree_selected } else { colors.explorer }))
            .when(selected, |d| d.child(div().absolute().inset_0().border_1().border_color(rgb(colors.focus))))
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
                    if epoch != s.vault_id || s.dialog_busy { return; }
                    s.explorer.selected = Some(right.clone());
                    s.show_explorer_menu(right.clone(), directory, e.position, w, cx);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |s, _, w, cx| {
                if epoch != s.vault_id || s.dialog_busy { return; }
                s.menu = None;
                s.explorer.selected = Some(path.clone());
                if directory {
                    s.tree_focus.focus(w, cx);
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

    fn save_label(&self) -> &'static str {
        let Some(active) = self.tabs.get(self.active) else {
            return "Local files · No account";
        };
        if matches!(active.content, TabContent::Image) {
            "Read-only image"
        } else if active.issue.is_some() {
            "Review file"
        } else if active.dirty.is_some() {
            "Saving…"
        } else if self.publisher.saved()
            && self.pending.is_empty()
            && self.tabs.iter().all(|t| t.dirty.is_none() && t.issue.is_none())
        {
            "All changes saved"
        } else {
            // A bulk-close veto can leave a protected draft on an inactive tab.
            "Note saved"
        }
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
        let strip = self.tab_strip(window, cx);
        let active = self.tabs.get(self.active);
        let active_path = active
            .map(|t| t.path.to_string_lossy().to_string())
            .unwrap_or_else(|| "No note selected".into());
        let save_label = self.save_label();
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
        let menu = self.menu_view(window, cx);
        let tree = uniform_list(
            "file-tree",
            self.entries.len(),
            cx.processor(|s, range: std::ops::Range<usize>, w, cx| {
                range.map(|i| s.tree_row(i, w, cx)).collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.tree_scroll)
        .flex_1()
        .min_h_0();
        let tree = div().id("explorer-tree").role(Role::Tree).aria_label("Vault files")
            .track_focus(&self.tree_focus)
            .key_context("ExplorerTree")
            .flex().flex_col().flex_1().min_h_0().child(tree)
            .on_action(cx.listener(|s, _: &DismissMenu, w, cx| {
                if !cx.stop_active_drag(w) && s.menu.is_none() { s.focus_active(w, cx); }
                s.menu = None;
                cx.notify();
            }))
            .on_key_down(cx.listener(Self::tree_key));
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
                            .id("recent-vault-button").role(Role::Button).aria_label("Recent vaults")
                            .aria_keyshortcuts("Control+Shift+O")
                            .cursor_pointer().hover(|d| d.bg(rgb(colors.hover)))
                            .tooltip(|_, cx| tip("Recent vaults · Ctrl+Shift+O".into(), cx))
                            .on_click(cx.listener(|s, _, w, cx| s.show_recent_vaults(&RecentVaults, w, cx)))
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
                                    .child("RECENT VAULTS"),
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
                                    .map(|row| self.folder_target(row, PathBuf::new(), cx))
                                    .tooltip(|_, cx| tip("Focus Explorer · Ctrl+Shift+E · Drop a folder here to move to root".into(), cx))
                                    .text_size(px(10.))
                                    .text_color(rgb(if searching { colors.muted } else { colors.text }))
                                    .cursor_pointer()
                                    .child("EXPLORER")
                                    .on_click(cx.listener(|s, _, w, cx| {
                                        s.focus_explorer(&FocusExplorer, w, cx);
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
                // A tracked child consumes the default focus action first.
                // Padding has no source coordinate. Keep the current selection
                // and prevent the outer workspace from taking keyboard input.
                .on_mouse_down(MouseButton::Left, cx.listener(|s, _, w, cx| {
                    if !w.default_prevented()
                        && let Some(editor) = s.tabs.get(s.active).and_then(Tab::editor)
                    {
                        editor.update(cx, |e, cx| e.focus(w, cx));
                        w.prevent_default();
                    }
                }))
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
            .on_action(cx.listener(|s, _: &single::OpenFile, w, cx| s.prompt_path(false, w, cx)))
            .on_action(cx.listener(Self::open_vault))
            .on_action(cx.listener(Self::show_recent_vaults))
            .on_action(cx.listener(Self::focus_explorer))
            .when(self.quick_open.is_none(), |root| {
                self.bind_tab_actions(root, cx)
                    .on_action(cx.listener(|s, _: &HistoryBack, w, cx| s.travel_history(false, w, cx)))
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
                s.track_tab_drag(e, cx);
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
                                    .child(strip)
                                    .child(button(colors, "settings", "settings", "Settings · Ctrl+,")
                                        .on_click(cx.listener(|s, _, w, cx| s.open_settings(&OpenSettings, w, cx))))
                                    .children([false, true].map(|forward| {
                                        let (id, label, arrow) = if forward {
                                            ("history-forward", "Forward · Ctrl+Alt+Right", "→")
                                        } else {
                                            ("history-back", "Back · Ctrl+Alt+Left", "←")
                                        };
                                        let enabled = !self.is_single() && self.history.available(forward) && self.quick_open.is_none();
                                        div().id(id).w(px(26.)).text_center().child(arrow)
                                            .text_color(rgb(if enabled { colors.text } else { colors.muted }))
                                            .tooltip(move |_, cx| tip(label.into(), cx))
                                            .when(enabled, |b| b.cursor_pointer().hover(|b| b.bg(rgb(colors.hover)))
                                                .on_click(cx.listener(move |s, _, w, cx| s.travel_history(forward, w, cx))))
                                    })),
                            )
                            .child(
                                div()
                                    .h(px(if self.replacing() { 96. } else { 38. }))
                                    .flex_shrink_0()
                                    .px(px(if self.replacing() { 8. } else { 32. }))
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
                                        // Keep the invoking field focused until the prompt records
                                        // it. Otherwise the enclosing workspace takes focus first.
                                        el.child(crate::review::action(colors, "open-file", "Open File…")
                                            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                                            .mr_2()
                                            .tooltip(|_, cx| tip("Open file · Ctrl+Alt+O".into(), cx))
                                            .on_click(cx.listener(|s, _, w, cx| s.prompt_path(false, w, cx))))
                                    })
                                    .when(find_panel.is_none() && self.is_single(), |el| {
                                        el.child(crate::review::action(colors, "single-copy", "Save a Copy…")
                                            .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                                            .on_click(cx.listener(|s, _, w, cx| s.save_copy(w, cx))))
                                    })
                                    .when(find_panel.is_none() && !self.is_single(), |el| {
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
                                            crate::review::action(colors, "disk", "Inspect disk")
                                                .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                                                .on_click(
                                                    cx.listener(|s, _, _, cx| {
                                                        if !s.is_single() && !s.check_vault(cx) { return; }
                                                        let r = s.read_disk(s.active)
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
                                                .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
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
                            .id("operation-status")
                            .when(self.status != "Local Markdown · Live Preview" && self.status != "Saved locally", |d| {
                                let message: SharedString = self.status.clone().into();
                                d.tooltip(move |_, cx| tip(message.clone(), cx))
                            })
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
            .children(self.quick_open_panel(window, cx));
        // Sibling focus trees keep Settings keystrokes out of note and workspace actions.
        div().relative().size_full().child(workspace)
            .children(menu)
            .children(self.explorer_panel(window, cx))
            .children(self.settings_panel(window, cx))
            .children(self.file_panel(cx))
    }
}
