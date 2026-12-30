use super::*;

pub(in crate::ui) struct FolderDrag {
    path: PathBuf,
    epoch: VaultId,
    source: RefCell<Option<Result<Folder>>>,
}

struct DragLabel(String);
impl Render for DragLabel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = crate::theme::palette(cx);
        div()
            .px_3()
            .py_1()
            .bg(rgb(c.popup))
            .text_color(rgb(c.popup_text))
            .border_1()
            .border_color(rgb(c.focus))
            .text_ellipsis()
            .max_w(px(280.))
            .child(self.0.clone())
    }
}

impl Workspace {
    pub(in crate::ui) fn drag_folder(
        &self,
        row: Stateful<Div>,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let owner = cx.weak_entity();
        let drag = FolderDrag {
            path: path.clone(),
            epoch: self.vault_id,
            source: RefCell::new(None),
        };
        let row = row.on_drag(drag, move |drag, _, w, cx| {
            let _ = owner.update(cx, |s, cx| {
                if drag.epoch == s.vault_id {
                    *drag.source.borrow_mut() = Some(s.select_folder(&drag.path, cx));
                    s.tree_focus.focus(w, cx);
                    s.explorer.selected = Some(drag.path.clone());
                    cx.notify();
                }
            });
            cx.new(|_| {
                DragLabel(format!(
                    "Move {}",
                    drag.path.file_name().unwrap_or_default().to_string_lossy()
                ))
            })
        });
        self.folder_target(row, path, cx)
    }

    pub(in crate::ui) fn folder_target(
        &self,
        row: Stateful<Div>,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let c = crate::theme::palette(cx);
        let target = path.clone();
        let epoch = self.vault_id;
        row.drag_over::<FolderDrag>(move |d, drag, _, _| {
            let valid = !below(&target, &drag.path) && drag.path.parent() != Some(&target);
            d.bg(rgb(c.tree_selected))
                .border_1()
                .border_color(rgb(if valid { c.focus } else { c.danger }))
        })
        .on_drop(cx.listener(move |s, drag: &FolderDrag, w, cx| {
            if drag.epoch != epoch || s.vault_id != epoch || s.dialog_busy {
                return;
            }
            let Some(source) = drag.source.take() else {
                return;
            };
            let Some(name) = drag.path.file_name() else {
                return;
            };
            cx.stop_propagation();
            if below(&path, &drag.path) || drag.path.parent() == Some(&path) {
                s.status = "Choose a different folder outside the selected folder".into();
                cx.notify();
                return;
            }
            s.confirm_folder_change(
                drag.path.clone(),
                Some(path.join(name)),
                Some(source),
                w,
                cx,
            );
        }))
    }

    pub(in crate::ui) fn explorer_menu_items(
        &self,
        path: &Path,
        directory: bool,
    ) -> Vec<(&'static str, bool, bool)> {
        if directory {
            vec![
                ("New note here   Ins", true, false),
                ("New folder   Shift+Ins", true, false),
                ("Rename   F2", true, false),
                ("Move to…   Ctrl+M", true, false),
                ("Move to trash…", true, true),
                ("Copy path", true, false),
            ]
        } else if nxmd::images::supported(path) {
            vec![("Open image", true, false), ("Copy path", true, false)]
        } else {
            // Existing picker targets retain their order.
            vec![
                ("Rename / move…", true, false),
                ("Save as copy…", true, false),
                ("Move to trash…", true, true),
                ("Rename   F2", true, false),
                ("Copy path", true, false),
                ("Open", true, false),
            ]
        }
    }

    pub(in crate::ui) fn context_action(
        &mut self,
        action: usize,
        path: PathBuf,
        directory: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        if self.dialog_busy || self.close_prompt || !self.check_vault(cx) {
            return;
        }
        let image = !directory && nxmd::images::supported(&path);
        if (directory && action == 5)
            || (image && action == 1)
            || (!directory && !image && action == 4)
        {
            cx.write_to_clipboard(ClipboardItem::new_string(
                path.to_string_lossy().replace('\\', "/"),
            ));
            self.status = "Vault-relative path copied".into();
        } else if directory {
            match action {
                0 | 1 => self.begin_create(path, action == 1, w, cx),
                2 | 3 => self.begin_rename(path, true, action == 3, w, cx),
                4 => self.confirm_folder_change(path, None, None, w, cx),
                _ => (),
            }
        } else if action == 3 && !image {
            self.begin_rename(path, false, false, w, cx);
        } else if self.navigate(self.document(path), w, cx).is_ok() && !image {
            match action {
                0 => self.move_note(w, cx),
                1 => self.save_copy(w, cx),
                2 => self.trash_note(w, cx),
                _ => (),
            }
        }
        cx.notify();
    }

    fn selected_row(&self) -> Option<usize> {
        let path = self.explorer.selected.as_deref()?;
        self.entries.iter().position(|(e, _)| e.path == path)
    }

    fn select_row(&mut self, index: usize) {
        if let Some((entry, _)) = self.entries.get(index) {
            self.explorer.selected = Some(entry.path.clone());
            self.tree_scroll
                .scroll_to_item(index, ScrollStrategy::Nearest);
            self.explorer.reveal = false;
        }
    }

    pub(in crate::ui) fn reveal_tree_selection(&mut self) {
        if self.explorer.reveal
            && let Some(index) = self.selected_row()
        {
            self.select_row(index);
        }
    }

    pub(in crate::ui) fn focus_explorer(
        &mut self,
        _: &FocusExplorer,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy
            || self.close_prompt
            || self.quick_open.is_some()
            || !self.input_finished(cx)
        {
            return;
        }
        self.menu = None;
        self.dismiss_vault_search(cx);
        self.retire_find(cx);
        if !self.sidebar {
            self.sidebar = true;
            self.persist();
            self.refresh_document_layout(cx);
        }
        self.tree_focus.focus(w, cx);
        let index = self
            .selected_row()
            .or_else(|| {
                let tab = self.tabs.get(self.active)?;
                self.entries.iter().position(|(e, _)| e.path == tab.path)
            })
            .unwrap_or(0);
        self.select_row(index);
        cx.notify();
    }

    fn input_finished(&self, cx: &App) -> bool {
        self.tabs
            .get(self.active)
            .and_then(Tab::editor)
            .into_iter()
            .chain(self.find.as_ref().map(|p| &p.field))
            .chain(self.find.as_ref().and_then(|p| p.replacement_field()))
            .chain(self.vault_search.as_ref().map(|p| &p.field))
            .all(|e| e.read(cx).source_revision().is_some())
    }

    fn selected_y(&self) -> Pixels {
        let base = &self.tree_scroll.0.borrow().base_handle;
        base.bounds().origin.y + base.offset().y + px(self.selected_row().unwrap_or(0) as f32 * 30.)
    }

    pub(in crate::ui) fn tree_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy || self.menu.is_some() || !self.tree_focus.is_focused(w) {
            return;
        }
        let key = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        if mods.alt
            || mods.platform
            || mods.function
            || (mods.control && (key != "m" || mods.shift))
        {
            return;
        }
        let selected = self.selected_row();
        if selected.is_none()
            && !matches!(
                key,
                "up" | "down" | "home" | "end" | "pageup" | "pagedown" | "tab" | "insert"
            )
        {
            self.status = "Select a file or folder first".into();
            cx.notify();
            return;
        }
        let index = selected.unwrap_or(0);
        let last = self.entries.len().saturating_sub(1);
        let page = ((f32::from(self.tree_scroll.0.borrow().base_handle.bounds().size.height) / 30.)
            as usize)
            .max(1);
        let current = self.entries.get(index).map(|(e, _)| e.clone());
        if key == "insert" && !e.is_held {
            let parent = selected
                .and(current.as_ref())
                .and_then(|e| {
                    if e.directory {
                        Some(e.path.as_path())
                    } else {
                        e.path.parent()
                    }
                })
                .unwrap_or(Path::new(""));
            self.begin_create(parent.into(), mods.shift, w, cx);
        } else if key == "tab" {
            self.focus_active(w, cx);
        } else if let Some(Entry { path, directory }) = current {
            let expanded = self.expanded.contains(&path);
            match key {
                "up" => self.select_row(index.saturating_sub(1)),
                "down" => self.select_row((index + 1).min(last)),
                "home" => self.select_row(0),
                "end" => self.select_row(last),
                "pageup" => self.select_row(index.saturating_sub(page)),
                "pagedown" => self.select_row((index + page).min(last)),
                "left" if directory && expanded => self.toggle_directory(self.vault_id, &path),
                "left" => {
                    if let Some(parent) = path.parent()
                        && let Some(i) = self.entries.iter().position(|(e, _)| e.path == parent)
                    {
                        self.select_row(i);
                    }
                }
                "right" if directory && !expanded => self.toggle_directory(self.vault_id, &path),
                "right" if directory => {
                    if self
                        .entries
                        .get(index + 1)
                        .is_some_and(|(next, _)| next.path.parent() == Some(&path))
                    {
                        self.select_row(index + 1);
                    }
                }
                "enter" | "space" if !e.is_held => {
                    if directory {
                        self.toggle_directory(self.vault_id, &path);
                    } else {
                        let _ = self.navigate(self.document(path), w, cx);
                    }
                }
                "f2" if !e.is_held => self.begin_rename(path, directory, false, w, cx),
                "m" if mods.control && !e.is_held => {
                    self.begin_rename(path, directory, true, w, cx)
                }
                "delete" if !e.is_held && directory => {
                    self.confirm_folder_change(path, None, None, w, cx)
                }
                "delete" if !e.is_held && !nxmd::images::supported(&path) => {
                    self.context_action(2, path, false, w, cx)
                }
                "delete" => self.status = "Image files are read-only".into(),
                "f10" if mods.shift && !e.is_held => {
                    let pos = point(px(28.), self.selected_y() + px(26.));
                    self.show_explorer_menu(path, directory, pos, w, cx);
                }
                _ => return,
            }
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Workspace {
    pub(in crate::ui) fn show_recent_vaults(
        &mut self,
        _: &RecentVaults,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy
            || self.close_prompt
            || self.quick_open.is_some()
            || !self.input_finished(cx)
        {
            return;
        }
        let paths = self
            .session
            .recent
            .iter()
            .filter(|p| p.is_absolute() && self.vault.as_ref().is_none_or(|v| v.root != **p))
            .take(10)
            .cloned()
            .collect();
        self.menu = None;
        self.explorer.recents = Some(Recents {
            paths,
            index: 0,
            return_to: w.focused(cx),
            scroll: ScrollHandle::new(),
            error: None,
        });
        self.panel_focus.focus(w, cx);
        cx.notify();
    }

    fn close_recents(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(handle) = self.explorer.recents.take().and_then(|p| p.return_to) {
            handle.focus(w, cx);
        } else {
            self.focus_active(w, cx);
        }
        cx.notify();
    }

    fn choose_recent(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.explorer.recents.as_ref() else {
            return;
        };
        if self.dialog_busy || self.close_prompt || self.import_busy || !self.input_finished(cx) {
            if let Some(p) = &mut self.explorer.recents {
                p.error =
                    Some("Finish editing or wait for the import before switching vaults".into());
            }
            cx.notify();
            return;
        }
        if p.paths.len() == index {
            self.close_recents(w, cx);
            self.open_vault(&OpenVault, w, cx);
            return;
        }
        let Some(path) = p.paths.get(index).cloned() else {
            return;
        };
        let result = (|| -> Result<Vault> {
            let v = self.portable.open_vault(&path)?;
            ensure!(
                v.root == path && v.explorer_identity().is_ok(),
                "The saved path changed. Use Open another vault to confirm its location"
            );
            for i in 0..self.tabs.len() {
                if self.tabs[i].dirty.is_some() && !self.save_tab(i, cx) {
                    anyhow::bail!(
                        "Cannot save {}. Resolve the file issue first",
                        self.tabs[i].path.display()
                    );
                }
            }
            Ok(v)
        })();
        match result {
            Ok(v) => {
                self.install_vault(v, w, cx);
                self.session.recent.retain(|p| p != &path);
                self.session.recent.insert(0, path);
                self.session.recent.truncate(10);
                self.initial_tree();
                self.persist();
            }
            Err(e) => {
                if let Some(p) = &mut self.explorer.recents {
                    p.error = Some(format!("Cannot open {}. {e:#}", path.display()));
                }
            }
        }
        cx.notify();
    }

    fn recent_key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.explorer.recents.as_mut() else {
            return;
        };
        w.prevent_default();
        cx.stop_propagation();
        let mods = &event.keystroke.modifiers;
        let commit = matches!(event.keystroke.key.as_str(), "enter" | "space");
        if mods.control || mods.alt || mods.platform || (commit && (mods.shift || event.is_held)) {
            return;
        }
        let last = p.paths.len();
        match event.keystroke.key.as_str() {
            "up" => p.index = p.index.saturating_sub(1),
            "down" => p.index = (p.index + 1).min(last),
            "tab" if event.keystroke.modifiers.shift => p.index = (p.index + last) % (last + 1),
            "tab" => p.index = (p.index + 1) % (last + 1),
            "home" => p.index = 0,
            "end" => p.index = last,
            "enter" | "space" if !event.is_held => {
                let index = p.index;
                self.choose_recent(index, w, cx);
                cx.stop_propagation();
                return;
            }
            _ => return,
        }
        p.scroll.scroll_to_item(p.index);
        cx.stop_propagation();
        cx.notify();
    }

    fn recents_view(&self, p: &Recents, w: &Window, cx: &mut Context<Self>) -> AnyElement {
        let c = crate::theme::palette(cx);
        let rows = (0..=p.paths.len()).map(|i| {
            let path = p.paths.get(i);
            let name = path.map_or_else(
                || "Open another vault…".to_owned(),
                |path| {
                    path.file_name()
                        .unwrap_or(path.as_os_str())
                        .to_string_lossy()
                        .into_owned()
                },
            );
            let desc =
                path.map_or_else(|| "Ctrl+O".to_owned(), |p| p.to_string_lossy().into_owned());
            let tip: SharedString = desc.clone().into();
            div()
                .id(("recent-vault", i))
                .role(Role::ListBoxOption)
                .aria_label(desc.clone())
                .aria_selected(p.index == i)
                .cursor_pointer()
                .px_3()
                .py_1()
                .h(px(48.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .justify_center()
                .when(i == p.index, |d| {
                    d.bg(rgb(c.result)).border_l_2().border_color(rgb(c.focus))
                })
                .hover(|d| d.bg(rgb(c.popup_hover)))
                .child(div().text_ellipsis().child(name))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(c.muted))
                        .text_ellipsis()
                        .child(desc),
                )
                .tooltip(move |_, cx| crate::design::tip(tip.clone(), cx))
                .on_click(cx.listener(move |s, _, w, cx| s.choose_recent(i, w, cx)))
        });
        let panel = div()
            .id("recent-vaults")
            .key_context("RecentVaults")
            .track_focus(&self.panel_focus)
            .role(Role::ListBox)
            .aria_label("Recent vaults")
            .w(px(440.).min((w.viewport_size().width - px(16.)).max(px(1.))))
            .max_h((w.viewport_size().height - px(16.)).max(px(48.)))
            .flex()
            .flex_col()
            .py_1()
            .bg(rgb(c.popup))
            .text_color(rgb(c.popup_text))
            .border_1()
            .border_color(rgb(c.popup_border))
            .on_action(cx.listener(|s, _: &DismissMenu, w, cx| s.close_recents(w, cx)))
            .on_action(cx.listener(|s, _: &OpenVault, w, cx| {
                s.close_recents(w, cx);
                s.open_vault(&OpenVault, w, cx);
            }))
            .on_key_down(cx.listener(Self::recent_key))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .px_3()
                    .py_2()
                    .text_size(px(11.))
                    .text_color(rgb(c.accent))
                    .child(if p.paths.is_empty() {
                        "No other recent vaults"
                    } else {
                        "Recent vaults"
                    }),
            )
            .child(
                div()
                    .id("recent-list")
                    .min_h_0()
                    .max_h(px(384.))
                    .overflow_y_scroll()
                    .track_scroll(&p.scroll)
                    .children(rows),
            )
            .when_some(p.error.clone(), |d, message| {
                d.child(div().px_3().py_1().text_color(rgb(c.danger)).child(message))
            });
        div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(c.scrim_rgba))
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, w, cx| {
                    cx.stop_propagation();
                    s.close_recents(w, cx);
                }),
            )
            .child(panel)
            .into_any_element()
    }

    pub(in crate::ui) fn explorer_panel(
        &self,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let c = crate::theme::palette(cx);
        let overlay = div()
            .absolute()
            .inset_0()
            .occlude()
            .text_size(px(13.))
            .font_family("Segoe UI")
            .text_color(rgb(c.popup_text));
        if self.explorer.busy {
            return Some(
                overlay
                    .id("moving-folder")
                    .track_focus(&self.panel_focus)
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgba(c.scrim_rgba))
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .bg(rgb(c.popup))
                            .child("Checking folder and references…"),
                    )
                    .into_any_element(),
            );
        }
        if let Some(p) = &self.explorer.recents {
            return Some(self.recents_view(p, w, cx));
        }
        let p = self.explorer.inline.as_ref()?;
        let (heading, hint) = match &p.operation {
            Operation::Create { directory } => (
                if *directory { "New folder" } else { "New note" },
                if p.path.as_os_str().is_empty() {
                    "In vault root".into()
                } else {
                    format!("In {}", p.path.display())
                },
            ),
            Operation::Note(_) => ("Rename note", "Markdown links stay unchanged".into()),
            Operation::Folder { moving: false, .. } => {
                ("Rename folder", "Markdown links stay unchanged".into())
            }
            Operation::Folder { moving: true, .. } => (
                "Move folder",
                "Full vault path, e.g. Work/Notes · Links stay unchanged".into(),
            ),
        };
        let viewport = w.viewport_size();
        let top =
            (self.selected_y() - px(31.)).clamp(px(4.), (viewport.height - px(176.)).max(px(4.)));
        let width =
            px(self.sidebar_width.max(238.) - 10.).min((viewport.width - px(12.)).max(px(1.)));
        let panel = div()
            .id("inline-path")
            .key_context("ExplorerName")
            .absolute()
            .left(px(5.))
            .top(top)
            .w(width)
            .bg(rgb(c.popup))
            .border_1()
            .border_color(rgb(c.popup_border))
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .on_action(cx.listener(|s, _: &ExplorerAccept, w, cx| s.submit_inline(w, cx)))
            .on_action(cx.listener(|s, _: &ExplorerCancel, w, cx| s.cancel_inline(w, cx)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(11.))
                    .text_color(rgb(c.accent))
                    .child(heading)
                    .child(
                        div()
                            .id("inline-cancel")
                            .role(Role::Button)
                            .aria_label("Cancel")
                            .cursor_pointer()
                            .text_color(rgb(c.muted))
                            .hover(|d| d.text_color(rgb(c.text)))
                            .child("Esc")
                            .on_click(cx.listener(|s, _, w, cx| s.cancel_inline(w, cx))),
                    ),
            )
            .child(
                div()
                    .id("inline-name-field")
                    .role(Role::TextInput)
                    .aria_label(heading)
                    .aria_value(p.field.read(cx).committed_text().to_owned())
                    .min_h(px(30.))
                    .max_h(px(64.))
                    .px_1()
                    .py_1()
                    .bg(rgb(c.surface))
                    .border_1()
                    .border_color(rgb(c.focus))
                    .track_scroll(&p.scroll)
                    .overflow_y_scroll()
                    .child(p.field.clone()),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(rgb(if p.error.is_some() { c.danger } else { c.muted }))
                            .child(p.error.clone().unwrap_or(hint)),
                    )
                    .child(
                        div()
                            .id("inline-submit")
                            .role(Role::Button)
                            .aria_label(heading)
                            .cursor_pointer()
                            .text_color(rgb(c.accent))
                            .px_1()
                            .py_1()
                            .hover(|d| d.bg(rgb(c.popup_hover)))
                            .child("Enter")
                            .on_click(cx.listener(|s, _, w, cx| s.submit_inline(w, cx))),
                    ),
            );
        Some(
            overlay
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|s, _, w, cx| {
                        cx.stop_propagation();
                        s.cancel_inline(w, cx);
                    }),
                )
                .child(panel)
                .into_any_element(),
        )
    }
}
