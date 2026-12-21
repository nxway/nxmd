//! A sibling focus tree keeps menu keys out of editor and search inputs.
use super::*;

enum Target {
    Explorer(PathBuf, bool),
    Tab(tab_strip::Id),
}

pub(super) struct Menu {
    target: Target,
    vault: VaultId,
    position: Point<Pixels>,
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    items: Vec<(&'static str, bool, bool)>,
    title: String,
    selected: usize,
    scroll: ScrollHandle,
}

impl Menu {
    pub(super) fn highlights(&self, id: tab_strip::Id) -> bool {
        matches!(self.target, Target::Tab(tab) if tab == id)
    }
    fn select(&mut self, item: usize) {
        self.selected = item;
        self.scroll.scroll_to_item(item);
    }
}

impl Workspace {
    pub(super) fn show_explorer_menu(
        &mut self,
        path: PathBuf,
        directory: bool,
        at: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_menu(Target::Explorer(path, directory), at, w, cx)
    }

    pub(super) fn show_tab_menu(
        &mut self,
        id: tab_strip::Id,
        at: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_menu(Target::Tab(id), at, w, cx)
    }

    fn show_menu(
        &mut self,
        target: Target,
        position: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.tabs_available(cx) {
            return;
        }
        let (path, items) = match &target {
            Target::Explorer(path, dir) => (path, self.explorer_menu_items(path, *dir)),
            Target::Tab(id) => {
                let Some(i) = self.tabs.iter().position(|t| t.id == *id) else {
                    return;
                };
                (&self.tabs[i].path, self.tab_menu_items(i))
            }
        };
        let Some(selected) = items.iter().position(|item| item.1) else {
            return;
        };
        let title = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.cancel_tab_drag(cx);
        if let Some(search) = &mut self.vault_search {
            search.cancel_activation();
        }
        let focus = cx.focus_handle();
        let previous = w.focused(cx);
        w.focus(&focus, cx);
        self.menu = Some(Menu {
            target,
            vault: self.vault_id,
            position,
            focus,
            previous,
            title,
            items,
            selected,
            scroll: ScrollHandle::new(),
        });
        cx.notify();
    }

    fn take_menu(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Option<Menu> {
        let menu = self.menu.take()?;
        cx.notify();
        if menu.vault != self.vault_id || !menu.focus.is_focused(w) {
            return None;
        }
        if let Some(focus) = &menu.previous {
            w.focus(focus, cx);
        } else {
            self.focus_active(w, cx);
        }
        Some(menu)
    }

    pub(super) fn dismiss_menu(&mut self, _: &DismissMenu, w: &mut Window, cx: &mut Context<Self>) {
        self.cancel_tab_drag(cx);
        self.take_menu(w, cx);
    }

    fn invoke_menu(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = self.take_menu(w, cx) else {
            return;
        };
        if !self.tabs_available(cx) || !m.items.get(i).is_some_and(|item| item.1) {
            return;
        }
        match m.target {
            Target::Tab(id) => self.tab_menu_action(id, i, w, cx),
            Target::Explorer(path, dir) => {
                if self.explorer_menu_items(&path, dir).get(i) == m.items.get(i) {
                    self.context_action(i, path, dir, w, cx);
                }
            }
        }
    }

    fn menu_key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = &mut self.menu else { return };
        let key = &event.keystroke;
        w.prevent_default();
        cx.stop_propagation();
        if key.modifiers.control || key.modifiers.alt || key.modifiers.platform {
            return;
        }
        let n = m.items.len();
        let selected = m.selected;
        match key.key.as_str() {
            "escape" => self.dismiss_menu(&DismissMenu, w, cx),
            "enter" | "space" if !event.is_held => self.invoke_menu(selected, w, cx),
            "up" | "down" | "tab" | "home" | "end" => {
                let reverse = key.key == "up"
                    || key.key == "end"
                    || (key.key == "tab" && key.modifiers.shift);
                let start = match key.key.as_str() {
                    "home" => n - 1,
                    "end" => 0,
                    _ => selected,
                };
                if let Some(i) = (1..=n)
                    .map(|d| {
                        if reverse {
                            (start + n - d) % n
                        } else {
                            (start + d) % n
                        }
                    })
                    .find(|i| m.items[*i].1)
                {
                    m.select(i);
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    pub(super) fn menu_view(&self, w: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let m = self.menu.as_ref()?;
        let c = crate::theme::palette(cx);
        let size = w.viewport_size();
        let width = px(228.).min(size.width);
        let header = if size.height >= px(100.) { 32. } else { 0. };
        let height = px(header + 12. + 32. * m.items.len() as f32).min(size.height);
        let position = point(
            m.position.x.clamp(px(0.), size.width - width),
            m.position.y.clamp(px(0.), size.height - height),
        );
        let items = m
            .items
            .iter()
            .enumerate()
            .map(|(i, &(label, enabled, danger))| {
                let focus = m.focus.clone();
                let selected = i == m.selected;
                let shortcut = match (&m.target, i) {
                    (Target::Tab(id), 0)
                        if self.tabs.get(self.active).is_some_and(|t| t.id == *id) =>
                    {
                        Some("Ctrl+W")
                    }
                    (Target::Tab(_), 5) => Some("Ctrl+Shift+T"),
                    _ => None,
                };
                div()
                    .id(("menu-action", i))
                    .role(Role::MenuItem)
                    .aria_label(label)
                    .h(px(32.))
                    .w_full()
                    .px(px(10.))
                    .border_l_2()
                    .border_color(rgb(if selected { c.focus } else { c.popup }))
                    .bg(rgb(if selected { c.popup_hover } else { c.popup }))
                    .flex()
                    .items_center()
                    .text_color(rgb(if !enabled {
                        c.muted
                    } else if danger {
                        c.danger
                    } else {
                        c.popup_text
                    }))
                    .child(div().flex_1().min_w_0().text_ellipsis().child(label))
                    .when_some(shortcut, |d, keys| {
                        d.child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(c.muted))
                                .child(keys),
                        )
                    })
                    .when(selected, |b| b.aria_active_descendant())
                    .when(!enabled, |b| b.aria_description("Unavailable"))
                    .when(enabled, |b| {
                        let owner = focus.clone();
                        b.cursor_pointer()
                            .active(|b| b.bg(rgb(c.pressed)))
                            .on_mouse_move(cx.listener(move |s, _, _, cx| {
                                if let Some(m) = &mut s.menu
                                    && m.focus == owner
                                    && m.selected != i
                                {
                                    m.selected = i;
                                    cx.notify();
                                }
                            }))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                cx.stop_propagation();
                                if s.menu.as_ref().is_some_and(|m| m.focus == focus) {
                                    s.invoke_menu(i, w, cx);
                                }
                            }))
                    })
            })
            .collect::<Vec<_>>();
        let owner = m.focus.clone();
        Some(
            div()
                .id("context-menu")
                .role(Role::Menu)
                .aria_label(m.title.clone())
                .track_focus(&m.focus)
                .absolute()
                .left(position.x)
                .top(position.y)
                .w(width)
                .h(height)
                .flex()
                .flex_col()
                .p(px(5.))
                .font_family("Segoe UI")
                .text_size(px(13.))
                .bg(rgb(c.popup))
                .border_1()
                .border_color(rgb(c.popup_border))
                .occlude()
                .on_mouse_down_out(cx.listener(move |s, _, w, cx| {
                    if s.menu.as_ref().is_some_and(|m| m.focus == owner) {
                        s.dismiss_menu(&DismissMenu, w, cx);
                    }
                }))
                .on_action(cx.listener(Self::dismiss_menu))
                .on_key_down(cx.listener(Self::menu_key))
                .when(header > 0., |b| {
                    b.child(
                        div()
                            .h(px(header))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .px_3()
                            .text_size(px(11.))
                            .text_color(rgb(c.muted))
                            .child(div().min_w_0().text_ellipsis().child(m.title.clone())),
                    )
                })
                .child(
                    div()
                        .id("context-menu-items")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&m.scroll)
                        .children(items),
                )
                .into_any_element(),
        )
    }
}
