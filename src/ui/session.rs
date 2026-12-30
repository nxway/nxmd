use super::*;

impl Workspace {
    fn protect_notes(&mut self, cx: &mut Context<Self>) -> bool {
        for i in 0..self.tabs.len() {
            if self.tabs[i].dirty.is_some() && !self.save_tab(i, cx) {
                log::warn!("Window close blocked by unsaved note");
                self.navigation.take();
                self.active = i;
                self.persist();
                cx.notify();
                return false;
            }
        }
        true
    }

    pub(super) fn current_session(&self) -> bool {
        if self.file_launch && self.vault.is_none() { return true; }
        self.session.vault.as_ref() == self.vault.as_ref().map(|v| &v.root)
            && self
                .session
                .tabs
                .iter()
                .eq(self.tabs.iter().filter(|t| t.single.is_none()).map(|t| &t.path))
            && self.session.active == self.vault_selection()
            && self.session.sidebar_width == self.sidebar_width
            && self.session.sidebar_visible == self.sidebar
    }

    fn close_stamp(&self, cx: &App) -> (u64, Vec<(u64, Option<u64>)>) {
        (
            self.publisher.generation(),
            self.tabs
                .iter()
                .map(|t| {
                    (
                        t.generation,
                        t.editor().and_then(|e| e.read(cx).source_revision()),
                    )
                })
                .collect(),
        )
    }

    pub(super) fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.folder_busy() || self.close_prompt || !self.protect_notes(cx) {
            return false;
        }
        self.capture_all_carets(cx);
        self.persist();
        if self.publisher.saved() {
            self.accept_close(cx);
            return true;
        }

        // Keep a single prompt. Its decision is valid only for this exact
        // workspace and committed note state. Suspend scheduled retries until
        // the decision so "without saving" cannot race a background replace.
        self.close_prompt = true;
        let stamp = self.close_stamp(cx);
        let question = window.prompt(
            PromptLevel::Warning,
            "Workspace changes could not be saved",
            Some("Your previous vault and tabs may reopen. Retry saves the current workspace and closes on success. Closing without saving discards only pending workspace changes."),
            &[
                PromptButton::cancel("Keep open"),
                PromptButton::new("Retry"),
                PromptButton::new("Close without saving workspace"),
            ],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let answer = question.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.close_prompt = false;
                cx.notify();
                let Ok(choice @ (1 | 2)) = answer else { return };
                if this.capture_all_carets(cx) || !this.current_session() {
                    this.persist();
                    return;
                }
                if this.close_stamp(cx) != stamp || !this.protect_notes(cx) {
                    return;
                }
                if choice == 1 {
                    this.publisher.retry(&this.portable, &this.session);
                    if !this.publisher.saved() {
                        return;
                    }
                } else {
                    this.publisher.discard();
                }
                this.accept_close(cx);
                window.remove_window();
            });
        })
        .detach();
        cx.notify();
        false
    }

    // Final boundary for both the synchronous and prompted paths. Never
    // retire editor subscriptions or a Settings preview on a veto.
    fn accept_close(&mut self, cx: &mut Context<Self>) {
        self.end_settings_preview(cx);
        self.catalog.take(); // Join both slots only at final shutdown, never on a veto.
        // Windows may deliver a final IME result while destroying the
        // window. The committed saves above are final once accepted.
        for tab in &mut self.tabs {
            if let TabContent::Markdown { subscription, .. } = &mut tab.content {
                subscription.take();
            }
        }
    }
}
