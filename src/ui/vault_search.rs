//! One transient sidebar search per vault. A serial foreground coordinator
//! hands immutable work to the background pool and accepts only its current ticket.
use super::*;
use std::{
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
mod scan;
use scan::{Batch, Counts, DiskNotes, FILE_LIMIT, Hit, QUERY_LIMIT, ROW_LIMIT};
mod view;
pub(crate) use view::bind_keys;

type Ticket = Arc<AtomicBool>;
fn eligible(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        && !path
            .components()
            .any(|c| c.as_os_str().to_string_lossy().starts_with('.'))
}
#[derive(Clone, PartialEq, Eq)]
struct LiveStamp {
    path: PathBuf,
    editor: EntityId,
    revision: Option<u64>,
}
struct Plan {
    ticket: Ticket,
    query: Arc<str>,
    live: Vec<LiveStamp>,
    catalog: Arc<nxmd::catalog::Snapshot>,
    reader: SnapshotReader,
}
/// The row belongs to the current query's append-only hits. Rc identity
/// distinguishes successive activations even when they target the same row.
struct Activation {
    row: usize,
    origin: Option<(PathBuf, Option<EntityId>)>,
}
pub(super) struct Search {
    pub(super) field: Entity<EditorState>,
    _subscriptions: [Subscription; 2],
    input_scroll: ScrollHandle,
    list: UniformListScrollHandle,
    vault: VaultId,
    ticket: Ticket,
    versions: Option<(Option<u64>, u64)>,
    live: Vec<LiveStamp>,
    pending: Option<Plan>,
    running: bool,
    stopped_query: Option<u64>,
    started: Instant,
    catalog_incomplete: bool,
    counts: Counts,
    hits: Vec<Hit>,
    selected: usize,
    activation: Option<Rc<Activation>>,
    message: Option<String>,
    decorated: Option<(WeakEntity<EditorState>, u64, JumpReceipt)>,
}
impl Drop for Search {
    fn drop(&mut self) {
        self.ticket.store(true, Ordering::Relaxed);
    }
}
impl Search {
    pub(super) fn revoke(&mut self) {
        self.ticket.store(true, Ordering::Relaxed);
        self.pending.take();
        self.cancel_activation();
    }

    pub(super) fn cancel_activation(&mut self) {
        if self.activation.take().is_some() {
            self.message = Some("Navigation cancelled".into());
        }
    }
    fn accepts(&self, t: &Ticket) -> bool {
        Arc::ptr_eq(&self.ticket, t) && !t.load(Ordering::Relaxed)
    }
    fn publish(&mut self, b: Batch) {
        self.counts.files += b.counts.files;
        self.counts.matches += b.counts.matches;
        self.counts.skipped += b.counts.skipped;
        self.hits.extend(b.hits);
    }
    fn clear_decoration(&mut self, cx: &mut Context<Workspace>) {
        if let Some((weak, _, _)) = self.decorated.take()
            && let Some(ed) = weak.upgrade()
        {
            ed.update(cx, |e, cx| e.clear_find(cx));
        }
    }
}

impl Workspace {
    pub(super) fn open_vault_search(
        &mut self,
        _: &OpenVaultSearch,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.interrupt_restoration();
        if self.dialog_busy || !self.check_vault(cx) {
            return;
        }
        if self.vault.is_none() {
            self.status = "Open a vault to search notes".into();
            cx.notify();
            return;
        }
        self.retire_find(cx);
        self.quick_open.take();
        self.menu = None;
        if !self.sidebar {
            self.sidebar = true;
            self.refresh_document_layout(cx);
            self.persist();
        }
        if let Some(p) = &self.vault_search {
            p.field.read(cx).focus_handle(cx).focus(w, cx);
            return;
        }
        let input_scroll = ScrollHandle::new();
        let field = cx.new(|cx| {
            EditorState::single_line(w, cx)
                .with_placeholder("Search Markdown")
                .with_viewport_scroll(input_scroll.clone())
        });
        let subscription = cx.observe(&field, |s, _, cx| s.sync_vault_search(false, cx));
        let focus = field.read(cx).focus_handle(cx);
        let blur = cx.on_blur(&focus, w, |s, w, cx| {
            if !s.vault_query_focused(w, cx)
                && let Some(p) = &mut s.vault_search
            {
                p.cancel_activation();
                cx.notify();
            }
        });
        focus.focus(w, cx);
        self.vault_search = Some(Search {
            vault: self.vault_id,
            field,
            _subscriptions: [subscription, blur],
            input_scroll,
            list: Default::default(),
            ticket: Default::default(),
            versions: None,
            live: Vec::new(),
            pending: None,
            running: false,
            stopped_query: None,
            started: Instant::now(),
            catalog_incomplete: false,
            counts: Counts::default(),
            hits: Vec::new(),
            selected: 0,
            activation: None,
            message: None,
            decorated: None,
        });
        self.sync_vault_search(true, cx);
    }
    pub(super) fn dismiss_vault_search(&mut self, cx: &mut Context<Self>) {
        if self.vault_search.is_some() {
            self.cancel_find_jump();
        }
        if let Some(mut p) = self.vault_search.take() {
            p.clear_decoration(cx);
            cx.notify();
        }
    }
    pub(super) fn vault_query_focused(&self, w: &Window, cx: &App) -> bool {
        self.vault_search
            .as_ref()
            .is_some_and(|p| p.field.read(cx).focus_handle(cx).is_focused(w))
    }
    pub(super) fn sync_vault_search(&mut self, force: bool, cx: &mut Context<Self>) {
        if self.explorer.revoked {
            self.dismiss_vault_search(cx);
            return;
        }
        let Some(p) = &mut self.vault_search else {
            return;
        };
        let active = self.tabs.get(self.active).and_then(Tab::editor);
        if p.decorated.as_ref().is_some_and(|(ed, revision, _)| {
            active.is_none_or(|a| {
                a.entity_id() != ed.entity_id() || a.read(cx).source_revision() != Some(*revision)
            })
        }) {
            p.clear_decoration(cx);
        }
        let Some(catalog) = &self.catalog else { return };
        let snapshot = catalog.snapshot();
        let state = p.field.read(cx);
        let versions = (state.source_revision(), snapshot.revision);
        let live = self.tabs.iter().filter_map(|tab| {
            let e = tab.editor()?;
            let rev = e.read(cx).source_revision();
            ((tab.dirty.is_some() || rev.is_none()) && eligible(&tab.path)).then_some((
                &tab.path,
                e.entity_id(),
                rev,
            ))
        });
        if !force
            && p.versions == Some(versions)
            && live
                .clone()
                .eq(p.live.iter().map(|l| (&l.path, l.editor, l.revision)))
        {
            return;
        }
        let stamps = live
            .map(|(path, editor, revision)| LiveStamp {
                path: path.clone(),
                editor,
                revision,
            })
            .collect::<Vec<_>>();
        let query = state.committed_text();
        let too_long = query.len() > QUERY_LIMIT;
        let query: Arc<str> = if too_long { "".into() } else { query.into() };
        eprintln!("INVALIDATE force={force} snapshot={} prev={} live={}/{} err={:?}",snapshot.revision,p.versions.map(|p|p.1).unwrap_or_default(),p.live.len(),stamps.len(),snapshot.error);
        p.ticket.store(true, Ordering::Relaxed);
        p.ticket = Default::default();
        p.activation = None;
        p.pending = None;
        p.running = false;
        p.hits.clear();
        p.counts = Counts::default();
        p.selected = 0;
        p.list.scroll_to_item(0, ScrollStrategy::Nearest);
        p.clear_decoration(cx);
        p.versions = Some(versions);
        p.live = stamps;
        p.catalog_incomplete = snapshot.error.is_some() || !snapshot.unreadable.is_empty();
        p.message = if versions.0.is_none() {
            Some("Composing…".into())
        } else if too_long {
            Some("Query exceeds 4 KiB".into())
        } else if query.is_empty() {
            Some("Enter text to search".into())
        } else if !snapshot.ready {
            Some("Reading vault catalog…".into())
        } else {
            None
        };
        if force || p.stopped_query != versions.0 {
            p.stopped_query = None;
        }
        if p.stopped_query.is_some() {
            p.message = Some("Cancelled · refresh to search again".into());
        }
        let should_start = p.message.is_none();
        if should_start {
            let ticket = p.ticket.clone();
            let live = p.live.clone();
            let Some(reader) = self.snapshot_reader() else {
                self.dismiss_vault_search(cx);
                return;
            };
            let p = self.vault_search.as_mut().unwrap();
            p.pending = Some(Plan {
                ticket,
                live,
                query,
                reader,
                catalog: snapshot,
            });
            p.running = true;
            p.started = Instant::now();
            self.ensure_search_worker(cx);
        }
        cx.notify();
    }
    fn ensure_search_worker(&mut self, cx: &mut Context<Self>) {
        if self.search_worker.is_some() {
            return;
        }
        self.search_worker = Some(cx.spawn(async move |this, cx| {
            loop {
                let plan = this.update(cx, |s, _| {
                    let plan = s.vault_search.as_mut().and_then(|p| p.pending.take());
                    if plan.is_none() {
                        s.search_worker.take();
                        log::info!("vault search worker idle");
                    }
                    plan
                });
                let Ok(Some(plan)) = plan else { break };
                let Plan {
                    ticket,
                    live,
                    query,
                    reader,
                    catalog,
                } = plan;
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                if ticket.load(Ordering::Relaxed) {
                    continue;
                }
                let mut room = ROW_LIMIT;
                let paths = live.iter().map(|l| l.path.clone()).collect();
                for stamp in live {
                    if ticket.load(Ordering::Relaxed) {
                        break;
                    }
                    let input = this
                        .update(cx, |s, cx| {
                            let i = s.tabs.iter().position(|t| t.path == stamp.path)?;
                            let live = s.live_document(i, cx)?;
                            let ed = s.tabs[i].editor()?;
                            let state = ed.read(cx);
                            if ed.entity_id() != stamp.editor
                                || state.source_revision() != stamp.revision
                                || state.committed_text().len() > FILE_LIMIT
                            {
                                return None;
                            }
                            Some((live, state.committed_text().to_owned()))
                        })
                        .ok()
                        .flatten();
                    let q = query.clone();
                    let flag = ticket.clone();
                    let batch = cx
                        .background_executor()
                        .spawn(async move {
                            let mut b = Batch::default();
                            if let Some((doc, text)) = input {
                                b.note(&text, &stamp.path, &q, room, &flag, false, |pos| {
                                    doc.at(pos)
                                });
                            } else {
                                b.skip()
                            }
                            b
                        })
                        .await;
                    room -= batch.hits.len();
                    let _ = this.update(cx, |s, cx| s.publish_search(&ticket, batch, false, cx));
                }
                if ticket.load(Ordering::Relaxed) {
                    continue;
                }
                let mut files = cx
                    .background_executor()
                    .spawn(async move { DiskNotes::new(&catalog, paths, reader) })
                    .await;
                while !ticket.load(Ordering::Relaxed) {
                    let flag = ticket.clone();
                    let q = query.clone();
                    let (next, batch, done) = cx
                        .background_executor()
                        .spawn(async move {
                            let (batch, done) = files.batch(&q, room, &flag);
                            (files, batch, done)
                        })
                        .await;
                    files = next;
                    room -= batch.hits.len();
                    let _ = this.update(cx, |s, cx| s.publish_search(&ticket, batch, done, cx));
                    if done {
                        break;
                    }
                }
            }
        }));
    }
    fn publish_search(
        &mut self,
        ticket: &Ticket,
        batch: Batch,
        done: bool,
        cx: &mut Context<Self>,
    ) {
        self.sync_vault_search(false, cx);
        if let Some(p) = &mut self.vault_search
            && p.accepts(ticket)
        {
            let first = p.hits.is_empty() && !batch.hits.is_empty();
            p.publish(batch);
            p.running = !done;
            if first || done {
                log::info!(
                    "vault search publication first={} done={} files={} matches={} elapsed_ms={}",
                    first,
                    done,
                    p.counts.files,
                    p.counts.matches,
                    p.started.elapsed().as_millis()
                );
            }
            cx.notify();
        }
    }
    fn stop_search(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.vault_search {
            p.ticket.store(true, Ordering::Relaxed);
            p.activation = None;
            p.pending = None;
            p.running = false;
            p.clear_decoration(cx);
            p.hits.clear();
            p.counts = Counts::default();
            p.selected = 0;
            p.stopped_query = p.versions.and_then(|v| v.0);
            p.message = Some("Cancelled · refresh to search again".into());
            cx.notify();
        }
    }
    fn activate_search(
        &mut self,
        ticket: &Ticket,
        i: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sync_vault_search(false, cx);
        let Some(p) = &mut self.vault_search else {
            return;
        };
        eprintln!("GESTURE ok={} hits={}",p.accepts(ticket),p.hits.len()); if p.vault != self.vault_id || !p.accepts(ticket) {
            return;
        }
        let Some(hit) = p.hits.get(i) else { return };
        // Only the explicit gesture claims focus. A worker completion never does.
        p.field.read(cx).focus_handle(cx).focus(w, cx);
        p.selected = i;
        p.activation = Some(Rc::new(Activation {
            row: i,
            origin: self
                .tabs
                .get(self.active)
                .map(|t| (t.path.clone(), t.editor().map(Entity::entity_id))),
        }));
        p.message = hit.disk.then(|| "Checking result…".into());
        p.clear_decoration(cx);
        self.cancel_find_jump();
        cx.notify();
        self.drive_search_activation(w, cx);
    }

    fn drive_search_activation(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &mut self.vault_search else {
            return;
        };
        let Some(intent) = p.activation.clone() else {
            return;
        };
        let hit = &p.hits[intent.row];
        if !hit.disk {
            let req = hit.request.clone();
            let range = hit.range.clone();
            p.activation = None;
            let result = self.navigate_search_result(req, None, range, w, cx);
            self.finish_search_open(result, cx);
            return;
        }
        // The outstanding read will pick up the latest intent when it retires.
        if self.search_open.is_some() {
            return;
        }
        let path = hit.path.clone();
        let Some(reader) = self.snapshot_reader() else {
            self.dismiss_vault_search(cx);
            return;
        };
        self.search_open = Some(cx.spawn_in(w, async move |this, cx| {
            let file = cx
                .background_executor()
                .spawn(async move { reader.read_catalog_note(&path, FILE_LIMIT) })
                .await;
            let _ = this.update_in(cx, |s, w, cx| {
                s.search_open.take();
                s.sync_vault_search(false, cx);
                if let Some(p) = &mut s.vault_search
                    && p.activation
                        .as_ref()
                        .is_some_and(|latest| Rc::ptr_eq(latest, &intent))
                {
                    let active = s
                        .tabs
                        .get(s.active)
                        .map(|t| (&t.path, t.editor().map(Entity::entity_id)));
                    if !p.field.read(cx).focus_handle(cx).is_focused(w)
                        || active != intent.origin.as_ref().map(|(path, id)| (path, *id))
                    {
                        p.cancel_activation();
                        cx.notify();
                        return;
                    }
                    p.activation = None;
                    let hit = &p.hits[intent.row];
                    let req = hit.request.clone();
                    let range = hit.range.clone();
                    let result = file
                        .map_err(NavigationError::Load)
                        .and_then(|f| s.navigate_search_result(req, Some(f), range, w, cx));
                    s.finish_search_open(result, cx);
                } else {
                    s.drive_search_activation(w, cx);
                }
            });
        }));
    }
    fn finish_search_open(
        &mut self,
        result: Result<Opened, NavigationError>,
        cx: &mut Context<Self>,
    ) {
        eprintln!("OPENED {}",result.is_ok());match result {
            Ok(Opened {
                tab,
                jump: Some(receipt),
                ..
            }) => {
                let p = self.vault_search.as_mut().unwrap();
                let editor = self.tabs[tab].editor().unwrap();
                p.decorated = Some((
                    editor.downgrade(),
                    editor.read(cx).source_revision().unwrap(),
                    receipt,
                ));
                p.message = None;
            }
            _ => {
                self.vault_search.as_mut().unwrap().message =
                    Some("Result unavailable · refresh search".into())
            }
        }
        cx.notify();
    }
}

#[cfg(all(test, feature = "navigation-tests"))]
mod tests;

#[cfg(all(test, feature = "navigation-tests", target_os = "linux"))]
mod measure;
