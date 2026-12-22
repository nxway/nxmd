//! Transient filename picker. Only the displayed paths survive a catalog scan.
use super::*;
use nxmd::catalog::Snapshot;
use std::collections::BinaryHeap;

const LIMIT: usize = 64;
const ROW: f32 = 34.;

pub(crate) fn bind_keys(cx: &mut App) {
    let field = Some("QuickPanel > SingleLineInput");
    cx.bind_keys([
        KeyBinding::new("ctrl-p", QuickOpen, None),
        KeyBinding::new("up", QuickPrevious, field),
        KeyBinding::new("down", QuickNext, field),
        KeyBinding::new("enter", QuickAccept, field),
        KeyBinding::new("escape", QuickCancel, field),
    ]);
}

#[derive(Default)]
struct Matches {
    paths: Vec<PathBuf>,
    total: usize,
}

fn folded(text: &str) -> String {
    unicase::UniCase::new(text).to_folded_case()
}

fn matches(snapshot: &Snapshot, query: &str) -> Matches {
    let query = folded(&query.replace('\\', "/"));
    let mut best = BinaryHeap::with_capacity(LIMIT);
    let mut total = 0;
    // A literal without '/' can only match inside one component. Cache
    // just the last parent decision. Siblings share the Unicode fold and
    // queries crossing a separator still use the full relative path.
    let folder_query = query.contains('/');
    let mut previous_parent = None;
    let mut in_parent = false;
    for entry in snapshot
        .directories
        .values()
        .flat_map(|entries| entries.iter())
        .filter(|e| !e.directory)
    {
        let rank = if query.is_empty() {
            0
        } else if folder_query {
            let path = entry
                .path
                .to_string_lossy()
                .replace(std::path::MAIN_SEPARATOR, "/");
            if !folded(&path).contains(&query) {
                continue;
            }
            3
        } else {
            let name = folded(&entry.path.file_name().unwrap_or_default().to_string_lossy());
            if name == query {
                0
            } else if name.starts_with(&query) {
                1
            } else if name.contains(&query) {
                2
            } else {
                let parent = entry.path.parent().unwrap_or(Path::new("")).as_os_str();
                if previous_parent != Some(parent) {
                    previous_parent = Some(parent);
                    in_parent = folded(&parent.to_string_lossy()).contains(&query);
                }
                if !in_parent {
                    continue;
                }
                3
            }
        };
        total += 1;
        let item = (rank, &entry.path);
        if best.len() < LIMIT {
            best.push(item);
        } else if item < *best.peek().unwrap() {
            *best.peek_mut().unwrap() = item;
        }
    }
    Matches {
        paths: best
            .into_sorted_vec()
            .into_iter()
            .map(|(_, p)| p.clone())
            .collect(),
        total,
    }
}

pub(super) struct Picker {
    vault: VaultId,
    pub(super) field: Entity<EditorState>,
    _subscription: Subscription,
    results: Matches,
    selected: usize,
    scroll: UniformListScrollHandle,
    ready: bool,
    query_scroll: ScrollHandle,
}

impl Picker {
    pub(super) fn refresh(&mut self, snapshot: &Snapshot, cx: &App, new_query: bool) {
        let results = matches(snapshot, self.field.read(cx).committed_text());
        let previous = self.results.paths.get(self.selected);
        self.selected = if new_query {
            0
        } else {
            previous
                .and_then(|p| results.paths.iter().position(|v| v == p))
                .unwrap_or(0)
        };
        self.results = results;
        self.ready = snapshot.ready;
        self.scroll
            .scroll_to_item(self.selected, ScrollStrategy::Nearest);
    }
}

impl Workspace {
    pub(super) fn show_quick_open(
        &mut self,
        _: &QuickOpen,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.interrupt_restoration();
        if self.dialog_busy || !self.check_vault(cx) {
            return;
        }
        self.dismiss_vault_search(cx);
        self.retire_find(cx);
        if let Some(p) = &self.quick_open {
            p.field.update(cx, |e, cx| e.focus(w, cx));
            return;
        }
        let Some(catalog) = &self.catalog else {
            self.status = "Open a vault to use Quick Open".into();
            cx.notify();
            return;
        };
        let snapshot = catalog.snapshot();
        let scroll = ScrollHandle::new();
        let field = cx.new(|cx| {
            EditorState::single_line(w, cx)
                .with_placeholder("Type a filename or path")
                .with_viewport_scroll(scroll.clone())
        });
        let subscription = cx.subscribe(&field, |s, ed, event: &EditorEvent, cx| {
            if matches!(event, EditorEvent::Changed)
                && let Some(p) = &mut s.quick_open
                && ed == p.field
                && let Some(c) = &s.catalog
            {
                p.refresh(&c.snapshot(), cx, true);
                cx.notify();
            }
        });
        let mut picker = Picker {
            vault: self.vault_id,
            field,
            _subscription: subscription,
            results: Matches::default(),
            selected: 0,
            scroll: UniformListScrollHandle::default(),
            ready: false,
            query_scroll: scroll,
        };
        picker.refresh(&snapshot, cx, true);
        picker.field.update(cx, |e, cx| e.focus(w, cx));
        self.menu = None;
        self.quick_open = Some(picker);
        cx.notify();
    }

    fn dismiss_picker(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.quick_open.take();
        self.focus_active(w, cx);
        cx.notify();
    }

    fn step_picker(&mut self, down: bool, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.quick_open {
            if p.field.read(cx).source_revision().is_none() {
                return;
            }
            p.selected = if down {
                (p.selected + 1).min(p.results.paths.len().saturating_sub(1))
            } else {
                p.selected.saturating_sub(1)
            };
            p.scroll.scroll_to_item(p.selected, ScrollStrategy::Nearest);
            cx.notify();
        }
    }

    fn accept_picker(
        &mut self,
        field: EntityId,
        path: PathBuf,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(p) = &self.quick_open else { return };
        if p.vault != self.vault_id
            || p.field.entity_id() != field
            || p.field.read(cx).source_revision().is_none()
            || !p.results.paths.contains(&path)
        {
            return;
        }
        let request = self.document(path);
        self.dismiss_picker(w, cx);
        let _ = self.navigate(request, w, cx); // navigate reports any failure in the workspace.
    }

    pub(super) fn quick_open_panel(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let colors = crate::theme::palette(cx);
        let p = self.quick_open.as_ref()?;
        let available = window.viewport_size();
        let height = px(ROW * (p.results.paths.len().min(8) as f32))
            .min((available.height - px(135.)).max(px(ROW)));
        let field_id = p.field.entity_id();
        let results = uniform_list(
            "quick-open-results",
            p.results.paths.len(),
            cx.processor(move |s, range: std::ops::Range<usize>, _, cx| {
                let Some(p) = &s.quick_open else {
                    return Vec::new();
                };
                if p.field.entity_id() != field_id {
                    return Vec::new();
                }
                range
                    .filter_map(|i| {
                        let path = p.results.paths.get(i)?.clone();
                        let tooltip: SharedString = path.to_string_lossy().into_owned().into();
                        let name = path.file_name()?.to_string_lossy().into_owned();
                        let dir = path
                            .parent()
                            .unwrap_or(Path::new(""))
                            .to_string_lossy()
                            .into_owned();
                        Some(
                            div()
                                .id(("quick-result", i))
                                .tooltip(move |_, cx| crate::design::tip(tooltip.clone(), cx))
                                .w_full()
                                .h(px(ROW))
                                .px_3()
                                .flex()
                                .gap_3()
                                .items_center()
                                .when(i == p.selected, |e| {
                                    e.bg(rgb(colors.result)).border_l_2().border_color(rgb(colors.focus))
                                })
                                .hover(|e| e.bg(rgb(colors.popup_hover)))
                                .cursor_pointer()
                                .child(crate::design::icon(colors, if nxmd::images::supported(&path) {
                                    "image"
                                } else {
                                    "note"
                                }))
                                .child(div().text_ellipsis().child(name))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_ellipsis()
                                        .text_size(px(11.))
                                        .text_color(rgb(colors.muted))
                                        .child(dir),
                                )
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    s.accept_picker(field_id, path.clone(), w, cx)
                                })),
                        )
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .h(height)
        .track_scroll(&p.scroll);
        let panel = div().key_context("QuickPanel")
            .occlude()
            .w(px(480.).min((available.width - px(24.)).max(px(1.))))
            .bg(rgb(colors.popup))
            .border_1()
            .border_color(rgb(colors.popup_border))
            .overflow_hidden()
            .flex()
            .flex_col()
            .text_color(rgb(colors.popup_text))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_action(cx.listener(|s, _: &QuickPrevious, _, cx| s.step_picker(false, cx)))
            .on_action(cx.listener(|s, _: &QuickNext, _, cx| s.step_picker(true, cx)))
            .on_action(cx.listener(|s, _: &QuickCancel, w, cx| {
                if s.quick_open
                    .as_ref()
                    .is_some_and(|p| p.field.read(cx).source_revision().is_some())
                {
                    s.dismiss_picker(w, cx);
                }
            }))
            .on_action(cx.listener(|s, _: &QuickAccept, w, cx| {
                if let Some(p) = &s.quick_open
                    && let Some(path) = p.results.paths.get(p.selected)
                {
                    s.accept_picker(p.field.entity_id(), path.clone(), w, cx)
                }
            }))
            .child(
                div()
                    .px_3()
                    .pt_2()
                    .text_size(px(11.))
                    .text_color(rgb(colors.accent))
                    .child("Quick Open"),
            )
            .child(
                div()
                    .px_3()
                    .py_2()
                    .text_size(px(16.))
                    .min_h(px(36.))
                    .max_h(px(72.))
                    .id("quick-query-scroll")
                    .track_scroll(&p.query_scroll)
                    .overflow_y_scroll()
                    .child(p.field.clone()),
            )
            .child(div().h(px(1.)).bg(rgb(colors.popup_border)))
            .when(!p.results.paths.is_empty(), |el| el.child(results))
            .when(p.results.paths.is_empty(), |el| {
                el.child(
                    div()
                        .px_3()
                        .py_3()
                        .text_color(rgb(colors.muted))
                        .child(if p.ready {
                            "No matching files"
                        } else {
                            "Loading vault files…"
                        }),
                )
            })
            .when(p.results.total > LIMIT, |el| {
                el.child(
                    div()
                        .px_3()
                        .py_1()
                        .bg(rgb(colors.explorer))
                        .text_size(px(11.))
                        .text_color(rgb(colors.muted))
                        .child(format!("Showing {LIMIT} of {} matches", p.results.total)),
                )
            });
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgba(colors.scrim_rgba))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|s, _, w, cx| {
                        cx.stop_propagation();
                        s.dismiss_picker(w, cx)
                    }),
                )
                .child(panel)
                .into_any_element(),
        )
    }
}

#[cfg(all(test, feature = "navigation-tests"))]
#[path = "quick_open_tests.rs"]
mod quick_open_tests;

#[cfg(test)]
mod measurements {
    use super::*;
    use core::prelude::v1::test;
    use std::{hint::black_box, sync::Arc};

    #[test]
    #[ignore = "explicit release-mode catalog measurement"]
    fn catalog_query_timings() {
        let queries = [
            "",
            "me",
            "meeting 0003",
            "東京/",
            "группа 12",
            "no such name",
        ];
        for size in [250, 1_000, 10_000] {
            let mut snapshot = Snapshot::default();
            for i in 0..size {
                let dir = PathBuf::from(format!("Группа {:02}/東京", i % 50));
                let path = dir.join(format!("Meeting {:04}.md", i / 50));
                Arc::make_mut(snapshot.directories.entry(dir).or_default()).push(Entry {
                    path,
                    directory: false,
                });
            }
            for q in queries {
                let mut samples = Vec::new();
                for i in 0..35 {
                    let start = Instant::now();
                    let found = matches(black_box(&snapshot), black_box(q));
                    assert!(black_box(found).paths.len() <= LIMIT);
                    if i >= 5 {
                        samples.push(start.elapsed().as_micros());
                    }
                }
                samples.sort_unstable();
                println!(
                    "catalog files={size} query={q:?} n=30 median_us={} p95_us={}",
                    (samples[14] + samples[15]) / 2,
                    samples[28]
                );
            }
        }
    }
}
