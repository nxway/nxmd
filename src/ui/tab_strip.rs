//! Live tabs move as a unit. Stale input (including a close on a previous
//! incarnation of the same path) cannot operate on its positional successor.
use super::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};

const TAB: f32 = 184.;
const MAX_CLOSED: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Id(u64);
impl Id {
    pub(super) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

struct Press {
    id: Id,
    start: Point<Pixels>,
    dragging: bool,
    slot: Option<usize>,
    pointer: Point<Pixels>,
}

#[derive(Default)]
pub(super) struct Strip {
    scroll: ScrollHandle,
    revealed: Option<(Id, usize, Pixels)>,
    press: Option<Press>,
    closed: VecDeque<(PathBuf, usize)>,
}

impl Strip {
    pub(super) fn opened(&mut self, path: &Path) {
        self.closed.retain(|(p, _)| p != path);
    }
    pub(super) fn reveal_active(&mut self) {
        self.press = None;
        self.revealed = None;
    }
    fn remember(&mut self, path: PathBuf, slot: usize) {
        self.opened(&path);
        if self.closed.len() == MAX_CLOSED {
            self.closed.pop_front();
        }
        self.closed.push_back((path, slot));
    }
}

actions!(
    nxmd,
    [
        NextTab,
        PreviousTab,
        MoveTabLeft,
        MoveTabRight,
        ReopenTab,
        TabMenu,
        CancelTabDrag
    ]
);

pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-tab", NextTab, None),
        KeyBinding::new("ctrl-shift-tab", PreviousTab, None),
        KeyBinding::new("ctrl-shift-pageup", MoveTabLeft, None),
        KeyBinding::new("ctrl-shift-pagedown", MoveTabRight, None),
        KeyBinding::new("ctrl-shift-t", ReopenTab, None),
        KeyBinding::new("alt-shift-t", TabMenu, None),
        KeyBinding::new("escape", CancelTabDrag, Some("TabDrag")),
    ])
}

#[derive(PartialEq)]
enum Close {
    One,
    Others,
    Right,
}

impl Workspace {
    pub(super) fn tabs_available(&self, cx: &App) -> bool {
        !self.dialog_busy
            && !self.close_prompt
            && self.settings.is_none()
            && self.file_prompt.is_none()
            && self.quick_open.is_none()
            && self.menu.is_none()
            && self
                .workspace_fields()
                .into_iter()
                .flatten()
                .all(|e| e.read(cx).source_revision().is_some())
    }

    pub(super) fn bind_tab_actions(&self, el: Div, cx: &mut Context<Self>) -> Div {
        el.on_action(cx.listener(|s, _: &NextTab, w, cx| s.cycle(true, w, cx)))
            .on_action(cx.listener(|s, _: &PreviousTab, w, cx| s.cycle(false, w, cx)))
            .on_action(cx.listener(|s, _: &MoveTabLeft, _, cx| s.shift_tab(s.active, false, cx)))
            .on_action(cx.listener(|s, _: &MoveTabRight, _, cx| s.shift_tab(s.active, true, cx)))
            .on_action(cx.listener(|s, _: &ReopenTab, w, cx| s.reopen_tab(w, cx)))
            .on_action(cx.listener(|s, _: &TabMenu, w, cx| {
                if let Some(t) = s.tabs.get(s.active) {
                    let bounds = s.strip.scroll.bounds();
                    let x = bounds.left() + px(s.active as f32 * TAB) + s.strip.scroll.offset().x;
                    let limit = (bounds.right() - px(TAB)).max(bounds.left());
                    let at = point(x.clamp(bounds.left(), limit), bounds.bottom());
                    s.strip.reveal_active();
                    s.show_tab_menu(t.id, at, w, cx);
                }
            }))
            .when(self.strip.press.is_some(), |el| {
                el.key_context("TabDrag")
                    .on_action(cx.listener(|s, _: &CancelTabDrag, _, cx| s.cancel_tab_drag(cx)))
            })
    }

    fn cycle(&mut self, forward: bool, w: &mut Window, cx: &mut Context<Self>) {
        let n = self.tabs.len();
        if n > 0 && self.tabs_available(cx) {
            let i = if forward {
                (self.active + 1) % n
            } else {
                (self.active + n - 1) % n
            };
            let _ = self.navigate(
                self.document(self.tabs[i].path.clone()).focus_existing(),
                w,
                cx,
            );
        }
    }

    fn shift_tab(&mut self, i: usize, right: bool, cx: &mut Context<Self>) {
        let dest = if right { i + 1 } else { i.saturating_sub(1) };
        self.move_tab(i, dest, cx);
    }

    fn move_tab(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        if from == to
            || from >= self.tabs.len()
            || to >= self.tabs.len()
            || !self.tabs_available(cx)
        {
            return;
        }
        let active = self.tabs[self.active].id;
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        self.active = self.tabs.iter().position(|t| t.id == active).unwrap();
        self.strip.reveal_active();
        self.persist();
        cx.notify();
    }

    pub(super) fn forget_closed_below(&mut self, old: &Path, new: Option<&Path>) {
        self.strip
            .closed
            .retain(|(p, _)| !p.starts_with(old) && !new.is_some_and(|new| p.starts_with(new)));
    }

    fn reopen_tab(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.tabs_available(cx) {
            return;
        }
        if let Some((path, index)) = self.strip.closed.pop_back() {
            // Use the canonical-path check from history. No retained editor,
            // source, draft payload or unverified caret from the closed lifetime.
            if let Err(e) = self.navigate(self.document(path.clone()).reopen(index), w, cx) {
                self.status = format!("Cannot reopen {} · {e}", path.display());
            }
        } else {
            self.status = "No recently closed tabs in this vault".into();
        }
        cx.notify();
    }

    pub(super) fn tab_menu_items(&self, i: usize) -> Vec<(&'static str, bool, bool)> {
        let n = self.tabs.len();
        vec![
            ("Close tab", true, false),
            ("Close other tabs", n > 1, false),
            ("Close tabs to the right", i + 1 < n, false),
            ("Move tab left", i > 0, false),
            ("Move tab right", i + 1 < n, false),
            ("Reopen closed tab", !self.strip.closed.is_empty(), false),
        ]
    }
    pub(super) fn tab_menu_action(
        &mut self,
        id: Id,
        action: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(i) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        match action {
            0 => self.close_index(i, w, cx),
            1 => self.close_group(i, Close::Others, w, cx),
            2 => self.close_group(i, Close::Right, w, cx),
            3 | 4 => self.shift_tab(i, action == 4, cx),
            5 => self.reopen_tab(w, cx),
            _ => {}
        }
    }

    pub(super) fn close_index(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.close_group(i, Close::One, w, cx);
    }

    fn close_group(&mut self, index: usize, close: Close, w: &mut Window, cx: &mut Context<Self>) {
        if index >= self.tabs.len() || !self.tabs_available(cx) {
            return;
        }
        let targets = (0..self.tabs.len())
            .filter(|&i| match close {
                Close::One => i == index,
                Close::Others => i != index,
                Close::Right => i > index,
            })
            .collect::<Vec<_>>();
        if targets.is_empty() {
            return;
        }
        // Protect every affected draft before retiring even one editor.
        // Earlier successful saves remain committed if a later one is vetoed.
        for &i in &targets {
            let tab = &self.tabs[i];
            if tab
                .editor()
                .is_some_and(|e| e.read(cx).source_revision().is_none())
                || (close != Close::One && tab.issue.is_some() && tab.dirty.is_none())
            {
                self.status = format!("Review {} before closing tabs", tab.path.display());
                cx.notify();
                return;
            }
            if tab.dirty.is_some() && !self.save_tab(i, cx) {
                self.status = format!("{} · {}", self.tabs[i].path.display(), self.status);
                cx.notify();
                return;
            }
        }
        let replacing = targets.contains(&self.active);
        for &i in &targets {
            self.capture_caret(i, None, cx);
            self.history.closing(&self.tabs[i], cx);
        }
        for i in targets.into_iter().rev() {
            let tab = self.take_tab(i);
            if tab.single.is_none() && tab.issue.is_none() {
                self.strip.remember(tab.path, i);
            }
        }
        self.finish_removal(replacing, w, cx);
        self.persist();
        cx.notify();
    }

    // Retained recovery drafts and Trash are not normal reopen candidates.
    pub(super) fn close_kept_draft(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.history.closing(&self.tabs[i], cx);
        self.remove_tab(i, w, cx);
        self.persist();
    }

    pub(super) fn remove_tab(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let replacing = self.active == i;
        self.take_tab(i);
        self.finish_removal(replacing, w, cx);
    }
    fn take_tab(&mut self, index: usize) -> Tab {
        let leaving_file = index == self.active && self.tabs[index].single.is_some();
        self.active = nxmd::tabs::active_after_close(self.active, index, self.tabs.len());
        let tab = self.tabs.remove(index);
        if leaving_file && let Some(previous) = self.session.tabs.get(self.session.active)
            && let Some(i) = self.tabs.iter().position(|t| t.single.is_none() && &t.path == previous)
        {
            self.active = i;
        }
        self.images.borrow_mut().close(&tab.path);
        tab
    }
    fn finish_removal(&mut self, replacing: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.cancel_inactive_jump();
        self.strip.reveal_active();
        self.menu = None;
        if replacing {
            self.document_scroll.set_offset(
                self.tabs
                    .get(self.active)
                    .map_or_else(Point::default, |t| t.scroll),
            );
            self.focus_active(w, cx);
            self.restore_caret(w, cx);
        }
    }
}

impl Strip {
    fn slot(&self, point: Point<Pixels>, n: usize) -> Option<usize> {
        let bounds = self.scroll.bounds();
        if !bounds.contains(&point) {
            return None;
        }
        let local = f32::from(point.x - bounds.left() - self.scroll.offset().x);
        Some(((local / TAB).round() as usize).min(n))
    }
    fn scroll_by(&self, delta: f32) -> bool {
        let old = self.scroll.offset().x;
        let new = (old - px(delta)).clamp(-self.scroll.max_offset().x, px(0.));
        self.scroll.set_offset(point(new, px(0.)));
        old != new
    }
}

impl Workspace {
    pub(super) fn cancel_tab_drag(&mut self, cx: &mut Context<Self>) {
        if self.strip.press.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn track_tab_drag(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.strip.press.is_none() {
            return;
        }
        if e.pressed_button != Some(MouseButton::Left) {
            self.cancel_tab_drag(cx);
            return;
        }
        let slot = self.strip.slot(e.position, self.tabs.len());
        let Some(p) = &mut self.strip.press else {
            return;
        };
        p.pointer = e.position;
        if !p.dragging
            && (p.start.x - e.position.x).abs() < px(5.)
            && (p.start.y - e.position.y).abs() < px(5.)
        {
            return;
        }
        if !p.dragging || p.slot != slot {
            p.dragging = true;
            p.slot = slot;
            cx.notify();
        }
    }

    /// Reuse the workspace tick. Edge scrolling is dormant outside a drag.
    pub(super) fn tick_tab_drag(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.strip.press.as_ref().filter(|p| p.dragging) else {
            return;
        };
        let bounds = self.strip.scroll.bounds();
        let pointer = p.pointer;
        if !bounds.contains(&pointer) {
            return;
        }
        let delta = if pointer.x < bounds.left() + px(22.) {
            -52.
        } else if pointer.x > bounds.right() - px(22.) {
            52.
        } else {
            return;
        };
        if self.strip.scroll_by(delta) {
            let slot = self.strip.slot(pointer, self.tabs.len());
            if let Some(p) = &mut self.strip.press {
                p.slot = slot;
            }
            cx.notify();
        }
    }

    fn end_drag(&mut self, e: &MouseUpEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.strip.press.take() else {
            return;
        };
        cx.notify();
        if !self.tabs_available(cx) {
            return;
        }
        let Some(i) = self.tabs.iter().position(|t| t.id == p.id) else {
            return;
        };
        let Some(slot) = self.strip.slot(e.position, self.tabs.len()) else {
            return;
        };
        if p.dragging
            || (p.start.x - e.position.x).abs() >= px(5.)
            || (p.start.y - e.position.y).abs() >= px(5.)
        {
            self.move_tab(i, if slot > i { slot - 1 } else { slot }, cx);
        } else {
            let _ = self.navigate(
                self.document(self.tabs[i].path.clone()).focus_existing(),
                w,
                cx,
            );
        }
    }

    fn tab_element(&self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        use crate::design::{button, icon, tip};
        let c = crate::theme::palette(cx);
        let t = &self.tabs[i];
        let id = t.id;
        let selected = self.active == i;
        let focused = self.menu.as_ref().is_some_and(|m| m.highlights(id));
        let dragging = self.strip.press.as_ref().is_some_and(|p| p.dragging);
        let moving = self
            .strip
            .press
            .as_ref()
            .is_some_and(|p| p.id == id && p.dragging);
        let title = t
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let hint = if let Some(issue) = &t.issue {
            format!(" · Review file · {issue}")
        } else if t.dirty.is_some() {
            " · Unsaved changes".into()
        } else {
            String::new()
        };
        let tooltip: SharedString = format!("{}{hint}", t.path.display()).into();
        let glyph = if matches!(t.content, TabContent::Image) {
            "image"
        } else {
            "note"
        };
        let status = match (t.issue.is_some(), t.dirty.is_some()) {
            (true, true) => "● !",
            (true, false) => "!",
            (false, true) => "●",
            (false, false) => "",
        };
        let indicator = div()
            .text_color(rgb(if t.issue.is_some() {
                c.danger
            } else {
                c.accent
            }))
            .font_weight(FontWeight::SEMIBOLD)
            .child(status);
        let close = button(c, ("tab-close", id.0), "close", "Close tab · Ctrl+W")
            .role(Role::Button)
            .aria_label(format!("Close {title}"))
            .size(px(22.))
            .flex_shrink_0()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |s, _, w, cx| {
                cx.stop_propagation();
                if let Some(i) = s.tabs.iter().position(|t| t.id == id) {
                    s.close_index(i, w, cx);
                }
            }));
        let tab = div()
            .id(("tab", id.0))
            .role(Role::Tab)
            .aria_label(tooltip.clone())
            .aria_selected(selected)
            .aria_description("Drag to reorder or open the tab menu")
            .aria_keyshortcuts("Alt+Shift+T")
            .absolute()
            .left(px(i as f32 * TAB))
            .top_0()
            .h(px(44.))
            .w(px(TAB))
            .px(px(12.))
            .flex()
            .items_center()
            .gap(px(8.))
            .border_b_2()
            .border_color(rgb(if selected {
                c.tab_indicator
            } else {
                c.tab_strip
            }))
            .bg(rgb(if selected { c.tab_active } else { c.tab_strip }))
            .text_color(rgb(if selected { c.text } else { c.muted }))
            .cursor_pointer()
            .when(!dragging, |d| {
                d.hover(|b| b.bg(rgb(c.surface)))
                    .tooltip(move |_, cx| tip(tooltip.clone(), cx))
            })
            .when(focused, |d| {
                d.child(
                    div()
                        .absolute()
                        .inset(px(2.))
                        .border_1()
                        .border_color(rgb(c.focus)),
                )
            })
            .when(dragging, |d| d.cursor(CursorStyle::ClosedHand))
            .when(moving, |d| d.bg(rgb(c.pressed)))
            .child(icon(c, glyph).size(px(14.)).text_color(rgb(if selected {
                c.accent
            } else {
                c.muted
            })))
            .child(div().flex_1().min_w_0().text_ellipsis().child(title))
            .child(indicator)
            .child(close);
        tab.on_aux_click(cx.listener(move |s, e, w, cx| {
            let ClickEvent::Mouse(click) = e else { return };
            if click.down.button == MouseButton::Middle
                && click.up.button == MouseButton::Middle
                && let Some(i) = s.tabs.iter().position(|t| t.id == id)
            {
                cx.stop_propagation();
                s.close_index(i, w, cx);
            }
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                s.show_tab_menu(id, e.position, w, cx);
                cx.stop_propagation();
            }),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                if s.tabs_available(cx) {
                    w.prevent_default();
                    s.strip.press = Some(Press {
                        id,
                        start: e.position,
                        dragging: false,
                        slot: None,
                        pointer: e.position,
                    });
                    cx.notify();
                }
            }),
        )
        .into_any_element()
    }

    pub(super) fn tab_strip(&mut self, w: &Window, cx: &mut Context<Self>) -> AnyElement {
        let c = crate::theme::palette(cx);
        // Keep the original panel, Settings and history buttons fixed. Both
        // overflow arrows live at the trailing edge, so tab origins stay put.
        let sidebar = if self.sidebar {
            self.sidebar_width + 3.
        } else {
            0.
        };
        let available = (f32::from(w.viewport_size().width) - sidebar - 44. - 28. - 52.).max(0.);
        let total = self.tabs.len() as f32 * TAB;
        let arrows = available < total && available >= 136.;
        let width = if arrows { available - 48. } else { available };
        let max = (total - width).max(0.);
        let scroll = &self.strip.scroll;
        let mut left = f32::from(-scroll.offset().x).clamp(0., max);
        let key = self
            .tabs
            .get(self.active)
            .map(|t| (t.id, self.active, px(width)));
        if self.strip.revealed != key {
            let x = self.active as f32 * TAB;
            left = left.clamp(x - (width - TAB).max(0.), x).min(max);
            self.strip.revealed = key;
        }
        scroll.set_offset(point(px(-left), px(0.)));
        // A single extent keeps wheel behaviour native while only building
        // the visible tabs, even for large restored workspaces.
        let first = (left / TAB).floor() as usize;
        let last = (((left + width) / TAB).ceil() as usize + 1).min(self.tabs.len());
        let tabs = (first..last)
            .map(|i| self.tab_element(i, cx))
            .collect::<Vec<_>>();
        // A wheel or edge scroll can move the strip below a stationary
        // pointer. Use the same current geometry as the release handler.
        let insert = self
            .strip
            .press
            .as_ref()
            .filter(|p| p.dragging)
            .and_then(|p| self.strip.slot(p.pointer, self.tabs.len()))
            .map(|slot| {
                let x = (slot as f32 * TAB - 1.5).clamp(left, (left + width - 3.).max(left));
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(4.))
                    .h(px(35.))
                    .w(px(3.))
                    .bg(rgb(c.focus))
            });
        let viewport = div()
            .id("tabs")
            .role(Role::TabList)
            .aria_label("Open documents")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_x_scroll()
            .track_scroll(scroll)
            .on_mouse_up(MouseButton::Left, cx.listener(Self::end_drag))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| s.cancel_tab_drag(cx)),
            )
            .child(
                div()
                    .relative()
                    .h_full()
                    .w(px(total))
                    .flex_shrink_0()
                    .children(tabs)
                    .children(insert),
            );
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .child(viewport)
            .when(arrows, |d| {
                d.children([false, true].map(|right| {
                    let (id, label, glyph, enabled) = if right {
                        ("scroll-tabs-right", "Scroll tabs right", "›", left < max)
                    } else {
                        ("scroll-tabs-left", "Scroll tabs left", "‹", left > 0.)
                    };
                    div()
                        .id(id)
                        .role(Role::Button)
                        .aria_label(label)
                        .w(px(24.))
                        .h(px(28.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(19.))
                        .text_color(rgb(if enabled { c.text } else { c.muted }))
                        .child(glyph)
                        .when(!enabled, |b| b.opacity(0.5).aria_description("Unavailable"))
                        .when(enabled, |b| {
                            b.cursor_pointer()
                                .hover(|b| b.bg(rgb(c.hover)))
                                .active(|b| b.bg(rgb(c.pressed)))
                                .tooltip(move |_, cx| crate::design::tip(label.into(), cx))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    if s.strip.scroll_by(if right { TAB } else { -TAB }) {
                                        cx.notify();
                                    }
                                }))
                        })
                }))
            })
            .into_any_element()
    }
}

#[cfg(all(test, feature = "navigation-tests"))]
#[path = "tab_tests.rs"]
mod tests;
