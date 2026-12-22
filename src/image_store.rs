//! UI-thread cache; decoding is scheduled one job at a time by Workspace.
use gpui::{ImageId, RenderImage};
use nxmd::images::animation::{Animation, DisplayFrame};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
#[derive(Clone, Hash, Eq, PartialEq, Debug)]
pub struct Key {
    pub note: PathBuf,
    pub source: String,
}
#[derive(Clone)]
pub enum State {
    Queued,
    Loading,
    Ready {
        image: Arc<RenderImage>,
        size: (u32, u32),
        bytes: usize,
    },
    Error(String),
}
pub const BUDGET: usize = 32 * 1024 * 1024;
const MAX_ENTRIES: usize = 128;
struct Player {
    cursor: Option<Box<Animation>>,
    delay: Duration,
    due: Option<Instant>,
    painted: bool,
}

#[derive(Default)]
pub struct ImageStore {
    // One cursor per canonical raster, shared by every spelling and owner.
    // The image ID changes on each advance and doubles as the job token.
    players: HashMap<ImageId, Player>,
    entries: HashMap<Key, (State, u64)>,
    paths: HashMap<Key, PathBuf>,
    retired: Vec<Arc<RenderImage>>,
    clock: u64,
    pub generation: u64,
    active: PathBuf,
    pub last_error: Option<String>,
}
impl ImageStore {
    pub fn activate(&mut self, note: PathBuf) {
        if self.active != note {
            self.visible(&[], Instant::now());
            self.active = note;
        }
    }
    pub fn request(&mut self, key: Key) -> State {
        self.clock += 1;
        if let Some((state, used)) = self.entries.get_mut(&key) {
            *used = self.clock;
            return state.clone();
        }
        if self.entries.len() >= MAX_ENTRIES && !self.evict() {
            return State::Error("This document exceeds the 128-image reference limit".into());
        }
        self.entries.insert(key, (State::Queued, self.clock));
        State::Queued
    }
    pub fn next(&mut self) -> Option<Key> {
        let key = self
            .entries
            .iter()
            .filter(|(k, (s, _))| k.note == self.active && matches!(s, State::Queued))
            .min_by_key(|(_, (_, used))| *used)
            .map(|(k, _)| k.clone())?;
        self.entries.get_mut(&key)?.0 = State::Loading;
        Some(key)
    }
    // The workspace starts only one decode at a time. A reopened key is
    // Queued until the old task returns, even if its path is identical.
    pub fn owns_load(&self, generation: u64, key: &Key) -> bool {
        self.generation == generation && matches!(self.entries.get(key), Some((State::Loading, _)))
    }
    fn evict(&mut self) -> bool {
        let key = self
            .entries
            .iter()
            .filter(|(k, _)| k.note != self.active)
            .min_by_key(|(_, (_, used))| *used)
            .map(|(k, _)| k.clone());
        if let Some(k) = key {
            if let Some((State::Ready { image, .. }, _)) = self.entries.remove(&k) {
                self.retired.push(image);
            }
            self.paths.remove(&k);
            self.prune_players();
            true
        } else {
            false
        }
    }
    pub fn complete(&mut self, key: Key, result: anyhow::Result<nxmd::images::Decoded>) {
        self.install(key, result, None, Duration::ZERO)
    }
    fn install(
        &mut self,
        key: Key,
        result: anyhow::Result<nxmd::images::Decoded>,
        mut cursor: Option<Box<Animation>>,
        delay: Duration,
    ) {
        if !self.entries.contains_key(&key) {
            return;
        } // closed while decoding
        let state = match result {
            Ok(decoded) => {
                let mut bytes =
                    decoded.rgba.len() + cursor.as_ref().map_or(0, |c| c.retained_bytes());
                if bytes > BUDGET && cursor.is_some() {
                    self.last_error = Some(
                        "Animation exceeds 32 MiB preview budget. Showing first frame.".into(),
                    );
                    cursor = None;
                    bytes = decoded.rgba.len();
                }
                while self.bytes() + bytes > BUDGET && self.evict() {}
                if self.bytes() + bytes > BUDGET {
                    State::Error("Image preview budget reached (32 MiB); split this note to display more images".into())
                } else {
                    let image = Arc::new(RenderImage::new([image::Frame::new(decoded.rgba)]));
                    if cursor.is_some() {
                        self.players.insert(
                            image.id,
                            Player {
                                cursor,
                                delay,
                                due: None,
                                painted: false,
                            },
                        );
                    }
                    State::Ready {
                        image,
                        size: decoded.original,
                        bytes,
                    }
                }
            }
            Err(e) => State::Error(e.to_string()),
        };
        if let State::Error(e) = &state {
            self.last_error = Some(e.clone());
        }
        self.entries.insert(key, (state, self.clock));
    }
    /// GPUI's sprite atlas has its own lifetime; releasing CPU Arcs alone does
    /// not remove GPU tiles. Drain on the app thread, outside painting.
    pub fn take_retired(&mut self) -> Vec<Arc<RenderImage>> {
        if self.retired.is_empty() {
            return Vec::new();
        }
        let live: HashSet<_> = self
            .entries
            .values()
            .filter_map(|(s, _)| match s {
                State::Ready { image, .. } => Some(image.id),
                _ => None,
            })
            .collect();
        let mut seen = HashSet::new();
        std::mem::take(&mut self.retired)
            .into_iter()
            .filter(|image| !live.contains(&image.id) && seen.insert(image.id))
            .collect()
    }
    pub fn known_paths(&self) -> HashSet<PathBuf> {
        self.paths
            .iter()
            .filter(|(k, _)| matches!(self.entries.get(*k), Some((State::Ready { .. }, _))))
            .map(|(_, p)| p.clone())
            .collect()
    }
    pub fn complete_loaded(&mut self, key: Key, path: PathBuf, decoded: Option<DisplayFrame>) {
        if !self.entries.contains_key(&key) {
            return;
        }
        if let Some(frame) = decoded {
            self.install(key.clone(), Ok(frame.decoded), frame.next, frame.delay);
        } else {
            let existing = self
                .paths
                .iter()
                .filter(|(_, p)| *p == &path)
                .find_map(|(k, _)| {
                    self.entries
                        .get(k)
                        .and_then(|(s, _)| matches!(s, State::Ready { .. }).then(|| s.clone()))
                });
            self.entries
                .insert(key.clone(), (existing.unwrap_or(State::Queued), self.clock));
        }
        self.paths.insert(key, path);
    }
    fn bytes(&self) -> usize {
        let mut seen = HashSet::new();
        self.entries
            .values()
            .map(|(s, _)| match s {
                State::Ready { image, bytes, .. } if seen.insert(Arc::as_ptr(image)) => *bytes,
                _ => 0,
            })
            .sum()
    }
    fn prune_players(&mut self) {
        self.players.retain(|id, _| {
            self.entries
                .values()
                .any(|(s, _)| matches!(s, State::Ready {image, ..} if image.id == *id))
        });
    }

    pub fn has_note(&self, note: &std::path::Path) -> bool {
        self.entries.keys().any(|k| k.note == note)
    }

    pub fn retain_sources(&mut self, note: &std::path::Path, sources: HashSet<&str>) {
        self.entries.retain(|k, (state, _)| {
            if k.note != note || sources.contains(k.source.as_str()) {
                return true;
            }
            if let State::Ready { image, .. } = state {
                self.retired.push(image.clone());
            }
            self.paths.remove(k);
            false
        });
        self.prune_players();
    }

    /// Only actual paints count, never requests from measurement or offscreen layout.
    pub fn visible(&mut self, ids: &[ImageId], now: Instant) -> bool {
        let mut changed = false;
        for (id, player) in &mut self.players {
            if ids.contains(id) {
                if !player.painted {
                    player.painted = true;
                    player.due.get_or_insert(now + player.delay);
                    changed = true;
                }
            } else {
                changed |= player.due.take().is_some();
                player.painted = false;
            }
        }
        changed
    }

    pub fn deadline(&self) -> Option<(Instant, ImageId)> {
        self.players
            .iter()
            .filter(|(_, p)| p.painted && p.cursor.is_some())
            .filter_map(|(id, p)| Some((p.due?, *id)))
            .min()
    }

    pub fn advance(&mut self, id: ImageId) -> Option<Box<Animation>> {
        self.players.get_mut(&id)?.cursor.take()
    }

    /// Reject retired jobs even across close/reopen of an identical path.
    /// A frame completed during a tab switch can be kept for its original
    /// aliases but cannot wake the new owner or run again without a paint.
    pub fn publish(
        &mut self,
        id: ImageId,
        result: anyhow::Result<DisplayFrame>,
        now: Instant,
    ) -> bool {
        let Some(player) = self.players.remove(&id) else {
            return false;
        };
        let visible = player.painted;
        let frame = match result {
            Ok(frame) => frame,
            Err(error) => {
                self.last_error = Some(format!("Animation stopped: {error}"));
                for (state, _) in self.entries.values_mut() {
                    if let State::Ready { image, bytes, .. } = state
                        && image.id == id
                    {
                        *bytes = image.as_bytes(0).unwrap().len();
                    }
                }
                return visible;
            }
        };
        let bytes =
            frame.decoded.rgba.len() + frame.next.as_ref().map_or(0, |c| c.retained_bytes());
        let next = Arc::new(RenderImage::new([image::Frame::new(frame.decoded.rgba)]));
        for (state, _) in self.entries.values_mut() {
            if let State::Ready {
                image,
                bytes: charge,
                ..
            } = state
                && image.id == id
            {
                self.retired.push(std::mem::replace(image, next.clone()));
                *charge = bytes;
            }
        }
        if frame.next.is_some() {
            // Keep the intended cadence through normal decode and paint
            // latency. After a stall do not run a burst of overdue frames.
            let due = player.due.map(|t| t + frame.delay).filter(|t| *t > now);
            self.players.insert(
                next.id,
                Player {
                    cursor: frame.next,
                    delay: frame.delay,
                    due,
                    painted: false,
                },
            );
        }
        visible
    }

    /// On a catalog image change, restart current requests without waiting
    /// for a paint to rediscover every embed. Do not retain old pixels, paths
    /// or cursors: even an unchanged basename can now be ambiguous.
    pub fn refresh_active(&mut self) {
        let current: Vec<_> = self.entries.iter()
            .filter(|(k, _)| k.note == self.active)
            .map(|(k, (_, used))| (k.clone(), *used))
            .collect();
        self.invalidate();
        self.entries.extend(current.into_iter()
            .map(|(key, used)| (key, (State::Queued, used))));
    }
    pub fn invalidate(&mut self) {
        self.players.clear();
        self.retired
            .extend(self.entries.values().filter_map(|(s, _)| match s {
                State::Ready { image, .. } => Some(image.clone()),
                _ => None,
            }));
        self.entries.clear();
        self.paths.clear();
        self.last_error = None;
        self.generation += 1;
    }
    pub fn close(&mut self, note: &std::path::Path) {
        if self.active == note {
            self.active.clear();
            self.visible(&[], Instant::now());
        }
        self.retired.extend(
            self.entries
                .iter()
                .filter(|(k, _)| k.note == note)
                .filter_map(|(_, (s, _))| match s {
                    State::Ready { image, .. } => Some(image.clone()),
                    _ => None,
                }),
        );
        self.entries.retain(|k, _| k.note != note);
        self.paths.retain(|k, _| k.note != note);
        self.prune_players();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(note: &str, n: usize) -> Key {
        Key {
            note: note.into(),
            source: format!("{n}.png"),
        }
    }
    fn image() -> nxmd::images::Decoded {
        nxmd::images::Decoded {
            rgba: image::RgbaImage::new(2048, 2048),
            original: (2048, 2048),
        }
    }
    #[test]
    fn cache_is_bounded_and_evicts_inactive_owners() {
        let mut cache = ImageStore::default();
        cache.activate("note.md".into());
        for n in 0..3 {
            cache.request(key("note.md", n));
            cache.complete(key("note.md", n), Ok(image()));
        }
        assert_eq!(cache.bytes(), BUDGET);
        assert!(matches!(cache.request(key("note.md", 2)), State::Error(_)));
        cache.activate("viewer.png".into());
        cache.request(key("viewer.png", 0));
        cache.complete(key("viewer.png", 0), Ok(image()));
        assert!(cache.bytes() <= BUDGET);
        assert!(matches!(
            cache.request(key("viewer.png", 0)),
            State::Ready { .. }
        ));
        cache.invalidate();
        assert_eq!(cache.bytes(), 0);
        assert_eq!(cache.generation, 1);
    }
    #[test]
    fn canonical_aliases_share_decoded_pixels() {
        let mut cache = ImageStore::default();
        cache.activate("note.md".into());
        let a = key("note.md", 0);
        let b = key("viewer.png", 0);
        cache.request(a.clone());
        cache.complete_loaded(
            a,
            "/vault/a.png".into(),
            Some(DisplayFrame {
                decoded: image(),
                next: None,
                delay: Duration::ZERO,
            }),
        );
        cache.activate("viewer.png".into());
        cache.request(b.clone());
        cache.complete_loaded(b.clone(), "/vault/a.png".into(), None);
        assert_eq!(cache.bytes(), 16 * 1024 * 1024);
        assert!(matches!(cache.request(b), State::Ready { .. }));
        assert_eq!(cache.known_paths().len(), 1);
        cache.close(std::path::Path::new("note.md"));
        assert!(
            cache.take_retired().is_empty(),
            "active alias still uses GPU tiles"
        );
        cache.close(std::path::Path::new("viewer.png"));
        assert_eq!(cache.take_retired().len(), 1);
    }
    #[test]
    fn refresh_only_requeues_active_references_and_rejects_stale_loads() {
        let mut store = ImageStore::default();
        store.activate("a.md".into());
        store.request(key("b.md", 3));
        store.request(key("a.md", 1));
        store.request(key("a.md", 2));
        let generation = store.generation;
        let old = store.next().unwrap();
        store.refresh_active();
        assert_eq!(store.next(), Some(old.clone()));
        assert!(!store.owns_load(generation, &old));
        assert!(store.known_paths().is_empty());
        assert_eq!(store.next(), Some(key("a.md", 2)));
        assert!(store.next().is_none());
        assert!(!store.has_note(std::path::Path::new("b.md")));
    }

    #[test]
    fn closed_inflight_request_does_not_retain_pixels() {
        let mut cache = ImageStore::default();
        cache.activate("a.png".into());
        cache.request(key("a.png", 0));
        assert_eq!(cache.next(), Some(key("a.png", 0)));
        cache.close(std::path::Path::new("a.png"));
        cache.complete(key("a.png", 0), Ok(image()));
        assert_eq!(cache.bytes(), 0);
    }
}

#[cfg(test)]
mod playback_tests {
    use super::*;
    use std::path::Path;

    fn animation() -> DisplayFrame {
        let mut bytes = vec![];
        {
            let mut gif = gif::Encoder::new(&mut bytes, 2, 1, &[0, 255, 0, 0, 0, 255]).unwrap();
            gif.set_repeat(gif::Repeat::Infinite).unwrap();
            for index in 0..2 {
                gif.write_frame(&gif::Frame {
                    width: 2,
                    height: 1,
                    delay: 5,
                    buffer: vec![index; 2].into(),
                    ..Default::default()
                })
                .unwrap();
            }
        }
        DisplayFrame::open(bytes).unwrap()
    }

    fn key(note: &str, source: &str) -> Key {
        Key {
            note: note.into(),
            source: source.into(),
        }
    }

    fn raster(store: &mut ImageStore, key: &Key) -> ImageId {
        let State::Ready { image, .. } = store.request(key.clone()) else {
            panic!("missing image")
        };
        image.id
    }

    fn install(store: &mut ImageStore, key: &Key) -> ImageId {
        store.request(key.clone());
        store.complete_loaded(key.clone(), key.source.clone().into(), Some(animation()));
        raster(store, key)
    }

    #[test]
    fn only_painted_frames_advance_and_alias_tiles_retire_once() {
        let mut store = ImageStore::default();
        let now = Instant::now();
        let embed = key("note.md", "pic.gif");
        let viewer = key("pic.gif", "");
        store.activate(embed.note.clone());
        let id = install(&mut store, &embed);
        let before = store.bytes();
        assert!(before > 8, "charge encoded source and decoder canvas");
        store.request(viewer.clone());
        store.complete_loaded(viewer.clone(), "pic.gif".into(), None);
        assert_eq!(store.bytes(), before);
        assert_eq!(store.deadline(), None);
        let delay = Duration::from_millis(50);
        assert!(store.visible(&[id], now));
        assert_eq!(store.deadline(), Some((now + delay, id)));
        assert!(!store.visible(&[id], now + delay));
        let cursor = store.advance(id).unwrap();
        assert_eq!(store.deadline(), None);
        assert!(store.advance(id).is_none());
        assert!(store.publish(id, cursor.read(), now + delay));
        assert_eq!(store.deadline(), None, "wait for next paint");
        let next = raster(&mut store, &viewer);
        assert_ne!(next, id);
        assert_eq!(next, raster(&mut store, &embed));
        assert_eq!(store.take_retired().len(), 1);
        assert_eq!(store.bytes(), before);
        store.visible(&[next], now + delay + Duration::from_millis(3));
        assert_eq!(store.deadline(), Some((now + delay * 2, next)));
        store.visible(&[], now + delay);
        assert_eq!(store.deadline(), None);
        store.activate(viewer.note.clone());
        store.visible(&[next], now + delay * 3);
        store.close(&embed.note);
        assert!(store.take_retired().is_empty());
        assert_eq!(store.deadline(), Some((now + delay * 4, next)));
        store.close(&viewer.note);
        assert_eq!(store.take_retired().len(), 1);
        assert!(store.players.is_empty());
        assert_eq!(store.bytes(), 0);
    }

    #[test]
    fn two_images_pause_on_switch_and_replaced_or_invalidated_jobs_cannot_publish() {
        let mut store = ImageStore::default();
        let now = Instant::now();
        let a = key("note.md", "a.gif");
        let b = key("note.md", "b.gif");
        store.activate(a.note.clone());
        let first = install(&mut store, &a);
        let second = install(&mut store, &b);
        store.visible(&[first, second], now);
        let frame = store.advance(first).unwrap();
        assert_eq!(store.deadline().unwrap().1, second);
        store.activate("other.md".into());
        assert_eq!(store.deadline(), None);
        assert!(!store.publish(first, frame.read(), now));
        assert_eq!(store.deadline(), None);
        store.activate(a.note.clone());
        let next = raster(&mut store, &a);
        store.visible(&[next, second], now);
        let late = store.advance(next).unwrap();
        store.retain_sources(&a.note, HashSet::from(["b.gif"]));
        assert_eq!(store.players.len(), 1);
        let replacement = install(&mut store, &a);
        assert!(!store.publish(next, late.read(), now));
        assert_eq!(raster(&mut store, &a), replacement);
        let previous_vault = store.advance(second).unwrap();
        store.invalidate();
        let reopened = install(&mut store, &b);
        assert!(!store.publish(second, previous_vault.read(), now));
        assert_eq!(raster(&mut store, &b), reopened);
        store.close(Path::new("note.md"));
        assert!(store.players.is_empty());
    }

    #[test]
    fn over_budget_animation_shows_a_poster_without_a_worker_or_timer() {
        let mut bytes = vec![];
        {
            // Small updates on a large logical screen, with a working
            // canvas and current raster that together exhaust the budget.
            let mut gif =
                gif::Encoder::new(&mut bytes, 2048, 2048, &[255, 0, 0, 0, 255, 0]).unwrap();
            for index in 0..2 {
                gif.write_frame(&gif::Frame {
                    width: 1,
                    height: 1,
                    buffer: vec![index].into(),
                    ..Default::default()
                })
                .unwrap();
            }
        }
        let frame = DisplayFrame::open(bytes).unwrap();
        let mut store = ImageStore::default();
        let owner = key("large.gif", "");
        store.activate(owner.note.clone());
        store.request(owner.clone());
        store.complete_loaded(owner.clone(), "large.gif".into(), Some(frame));
        let id = raster(&mut store, &owner);
        assert!(!store.visible(&[id], Instant::now()));
        assert!(
            store
                .last_error
                .as_ref()
                .unwrap()
                .contains("Showing first frame")
        );
        assert_eq!(store.bytes(), BUDGET / 2);
        assert!(store.players.is_empty());
    }

    #[test]
    fn malformed_tail_stops_on_last_frame_and_releases_decoder() {
        let mut store = ImageStore::default();
        let a = key("note.md", "a.gif");
        store.activate(a.note.clone());
        let first = install(&mut store, &a);
        let now = Instant::now();
        store.visible(&[first], now);
        let _cursor = store.advance(first).unwrap();
        assert!(store.publish(first, Err(anyhow::anyhow!("bad frame")), now));
        assert_eq!(store.bytes(), 8);
        assert!(store.players.is_empty());
        assert_eq!(raster(&mut store, &a), first);
        assert!(store.last_error.unwrap().contains("bad frame"));
    }
}
