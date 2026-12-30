//! Explicit file capabilities. Absolute paths identify these transient tabs,
//! never a request to mount, search or restore their enclosing folders.
use super::*;
use anyhow::{Result, ensure};
use nxmd::portable::SingleFile;

actions!(nxmd, [OpenFile, SubmitPath, CancelPath]);

pub(super) fn bind_keys(cx: &mut App) {
    let field = Some("MarkdownPath > SingleLineInput");
    cx.bind_keys([
        KeyBinding::new("ctrl-alt-o", OpenFile, None),
        KeyBinding::new("enter", SubmitPath, field),
        KeyBinding::new("escape", CancelPath, field),
    ]);
}

pub(super) struct Prompt {
    pub(super) field: Entity<EditorState>,
    scroll: ScrollHandle,
    copy: Option<(tab_strip::Id, u64)>,
    error: Option<String>,
    previous: Option<FocusHandle>,
}

impl Workspace {
    pub(crate) fn start_files(
        &mut self,
        selected: Option<(SingleFile, Document)>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((file, doc)) = selected {
            self.file_launch = true;
            if let Err(error) = self.append_file(file, doc, w, cx) {
                self.status = format!("Cannot activate file · {error:#}");
            }
        }
        #[cfg(windows)]
        match crate::instance::Receiver::bind() {
            Ok(receiver) => self.receiver = Some(receiver),
            Err(error) => {
                self.status =
                    format!("Windows file handoff unavailable · Use Ctrl+Alt+O ({error})");
                cx.notify();
            }
        }
    }

    #[cfg(windows)]
    pub(super) fn receive_file(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(mut receiver) = self.receiver.take() else {
            return;
        };
        if let Some(request) = receiver.poll() {
            let result = if self.can_open_file(cx) {
                self.open_file(&request.path, w, cx)
            } else {
                Err(anyhow::anyhow!(
                    "Finish the active dialog or composition first"
                ))
            };
            request.finish(result.is_ok());
            if let Err(e) = result {
                self.status = format!("Open file refused · {e:#}");
            } else {
                cx.activate(true);
                w.activate_window();
            }
            cx.notify();
        }
        self.receiver = Some(receiver);
    }

    fn can_open_file(&self, cx: &App) -> bool {
        self.tabs_available(cx) && !self.explorer_prompt() && !self.folder_busy()
    }

    pub(super) fn is_single(&self) -> bool {
        self.tabs
            .get(self.active)
            .is_some_and(|t| t.single.is_some())
    }

    pub(super) fn read_disk(&self, i: usize) -> Result<Document> {
        let tab = &self.tabs[i];
        match &tab.single {
            Some(file) => file.load(&self.portable),
            None => self
                .vault
                .as_ref()
                .context("Missing vault")?
                .load(&tab.path),
        }
    }

    pub(super) fn open_file(
        &mut self,
        path: &Path,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let file = SingleFile::select(&self.portable, path)?;
        let relative = self
            .vault
            .as_ref()
            .and_then(|v| file.path().strip_prefix(&v.root).ok())
            .map(Path::to_owned);
        if relative.is_some() {
            ensure!(
                self.check_vault(cx),
                "Vault identity changed. Reopen the vault."
            );
        }
        let key = relative.as_deref().unwrap_or(file.path());
        for tab in &self.tabs {
            let TabContent::Markdown { doc, .. } = &tab.content else {
                continue;
            };
            if tab.path == key || doc.location() == Some(file.file_id()) {
                ensure!(
                    tab.path == key && tab.move_block.is_none(),
                    "File already open under a different or unverified name"
                );
                if let Some(single) = &tab.single {
                    ensure!(
                        single.file_id() == file.file_id(),
                        "File was replaced. Review the open editor first."
                    );
                    single.verify(&self.portable, doc)?;
                } else {
                    let vault = self.vault.as_ref().context("Missing vault")?;
                    ensure!(
                        doc.location() == Some(file.file_id())
                            && vault.checked_location(doc, true)? == file.file_id(),
                        "Review the existing editor before reopening"
                    );
                }
                let request = self.document(tab.path.clone()).focus_existing();
                self.navigate(request, w, cx)?;
                self.retire_find(cx);
                return Ok(());
            }
        }
        if let Some(relative) = relative {
            self.navigate(self.document(relative).selected(file.file_id()), w, cx)?;
            self.retire_find(cx);
        } else {
            let doc = file.load(&self.portable)?;
            self.append_file(file, doc, w, cx)?;
        }
        Ok(())
    }

    fn append_file(
        &mut self,
        file: SingleFile,
        doc: Document,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        self.retire_find(cx);
        let path = file.path().to_owned();
        let mut tab = self.make_tab(path.clone(), Some(doc), w, cx);
        tab.single = Some(file);
        self.tabs.push(tab);
        let request = self.document(path).focus_existing();
        if let Err(e) = self.navigate(request, w, cx) {
            self.tabs.pop();
            return Err(e.into());
        }
        self.status =
            "Single file · Open its folder as a vault (Ctrl+O) to use local links and images"
                .into();
        cx.notify();
        Ok(())
    }

    pub(super) fn prompt_path(&mut self, copy: bool, w: &mut Window, cx: &mut Context<Self>) {
        if !self.can_open_file(cx) || (copy && !self.is_single()) {
            return;
        }
        self.interrupt_restoration();
        let previous = w.focused(cx);
        let scroll = ScrollHandle::new();
        let field = cx.new(|cx| {
            EditorState::single_line(w, cx)
                .with_placeholder(if cfg!(windows) {
                    r"C:\Notes\Meeting.md"
                } else {
                    "/home/me/Meeting.md"
                })
                .with_viewport_scroll(scroll.clone())
        });
        let copy = copy.then(|| {
            let tab = &self.tabs[self.active];
            (tab.id, tab.generation)
        });
        field.update(cx, |ed, cx| ed.focus(w, cx));
        self.file_prompt = Some(Prompt {
            field,
            scroll,
            copy,
            error: None,
            previous,
        });
        cx.notify();
    }

    fn finish_path(&mut self, submit: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(mut panel) = self.file_prompt.take() else {
            return;
        };
        if panel.field.read(cx).source_revision().is_none() {
            self.file_prompt = Some(panel);
            return;
        }
        let copy = panel.copy;
        if submit {
            let value = panel.field.read(cx).committed_text().to_owned();
            let text = value.trim();
            let text = text
                .strip_prefix('"')
                .and_then(|t| t.strip_suffix('"'))
                .unwrap_or(text);
            let result = if let Some(stamp) = copy {
                self.copy_file(Path::new(text), stamp, cx)
            } else {
                self.open_file(Path::new(text), w, cx)
            };
            if let Err(error) = result {
                panel.error = Some(format!("{error:#}"));
                panel.field.update(cx, |ed, cx| ed.focus(w, cx));
                self.file_prompt = Some(panel);
                cx.notify();
                return;
            }
        }
        if !submit || copy.is_some() {
            if let Some(focus) = panel.previous {
                w.focus(&focus, cx);
            } else {
                self.focus_active(w, cx);
            }
        }
        cx.notify();
    }

    fn copy_file(&mut self, dest: &Path, stamp: (tab_strip::Id, u64), cx: &App) -> Result<()> {
        let tab = self.tabs.get(self.active).context("No active file")?;
        ensure!(
            tab.single.is_some() && (tab.id, tab.generation) == stamp,
            "Editor changed. Open Save a Copy again."
        );
        let ed = tab.editor().context("No active editor")?.read(cx);
        ensure!(ed.source_revision().is_some(), "Finish composition first");
        let dest = SingleFile::copy_destination(&self.portable, dest)?;
        for open in &self.tabs {
            let path = match &open.single {
                Some(single) => single.path().to_owned(),
                None => self
                    .vault
                    .as_ref()
                    .context("Missing vault")?
                    .root
                    .join(&open.path),
            };
            ensure!(
                !crate::review::same_destination(&path, &dest),
                "Choose a new file outside the open tabs"
            );
        }
        SingleFile::save_copy(&self.portable, &dest, ed.committed_text())?;
        self.status = "Copy saved · Still editing the original".into();
        Ok(())
    }

    pub(super) fn file_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let panel = self.file_prompt.as_ref()?;
        let c = crate::theme::palette(cx);
        let (title, hint, action) = if panel.copy.is_some() {
            (
                "Save a Copy",
                "Enter a new .md path. The current file stays open.",
                "Save copy · Enter",
            )
        } else {
            (
                "Open File",
                "Paste the full path of a local Markdown file (.md).",
                "Open · Enter",
            )
        };
        let body = div()
            .key_context("MarkdownPath")
            .id("markdown-path")
            .occlude()
            .max_w(px(560.))
            .w_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .text_color(rgb(c.popup_text))
            .bg(rgb(c.popup))
            .border_1()
            .border_color(rgb(c.popup_border))
            .on_action(cx.listener(|s, _: &SubmitPath, w, cx| s.finish_path(true, w, cx)))
            .on_action(cx.listener(|s, _: &CancelPath, w, cx| s.finish_path(false, w, cx)))
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(hint)
            .child(
                div()
                    .id("markdown-path-field")
                    .w_full()
                    .h(px(54.))
                    .px_2()
                    .py_1()
                    .track_scroll(&panel.scroll)
                    .overflow_y_scroll()
                    .bg(rgb(c.surface))
                    .border_1()
                    .border_color(rgb(c.focus))
                    .child(panel.field.clone()),
            )
            .children(
                panel
                    .error
                    .clone()
                    .map(|message| div().text_color(rgb(c.danger)).child(message)),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        crate::review::action(c, "cancel-path", "Cancel · Esc")
                            .on_click(cx.listener(|s, _, w, cx| s.finish_path(false, w, cx))),
                    )
                    .child(
                        crate::review::action(c, "submit-path", action)
                            .on_click(cx.listener(|s, _, w, cx| s.finish_path(true, w, cx))),
                    ),
            );
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .px_3()
                .bg(rgba(c.scrim_rgba))
                .child(body)
                .into_any_element(),
        )
    }
}

#[cfg(all(test, feature = "navigation-tests"))]
#[path = "single_tests.rs"]
mod tests;
