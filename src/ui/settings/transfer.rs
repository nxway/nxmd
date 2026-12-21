//! Explicit local theme paths. Opening or dismissing the field does no I/O.
use super::*;

const EXAMPLE_PATH: &str = if cfg!(windows) {
    r"C:\Themes\Ocean.json"
} else {
    "/home/me/Themes/Ocean.json"
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TransferKind {
    Import,
    Export,
}

pub(super) struct Transfer {
    kind: TransferKind,
    field: Entity<EditorState>,
    scroll: ScrollHandle,
    error: Option<String>,
    _changes: Subscription,
}

impl Transfer {
    pub(super) fn composing(&self, cx: &App) -> bool {
        self.field.read(cx).source_revision().is_none()
    }

    pub(super) fn render(&self, c: Palette, cx: &mut Context<Workspace>) -> Div {
        let field = self.field.read(cx);
        let focus = field.focus_handle(cx);
        let value = field.committed_text().to_owned();
        let (heading, label, action, hint) = match self.kind {
            TransferKind::Import => (
                "Import theme",
                "Full path to an existing .json file",
                "Import  ·  Enter",
                "Preview the colors first. Save changes to keep them.",
            ),
            TransferKind::Export => (
                "Export theme",
                "Full path for a new .json file",
                "Export  ·  Enter",
                "Choose an existing folder. Export never replaces a file.",
            ),
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap_3()
                    .pr(px(20.))
                    .child(
                        view::action(c, "transfer-back", "‹  Colors  ·  Esc")
                            .role(Role::Button)
                            .aria_label("Back to Custom colors")
                            .aria_keyshortcuts("Escape")
                            .tab_index(0)
                            .focus_visible(move |d| d.border_color(rgb(c.focus)))
                            .on_click(cx.listener(|s, _, w, cx| s.leave_transfer(w, cx))),
                    )
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(heading),
                    ),
            )
            .child(label)
            .child(
                div()
                    .id("theme-path")
                    .role(Role::TextInput)
                    .aria_label(label)
                    .aria_value(value)
                    .aria_placeholder(EXAMPLE_PATH)
                    .map(|d| view::field_frame(d, focus))
                    .bg(rgb(c.surface))
                    .border_1()
                    .border_color(rgb(c.popup_border))
                    .focus(move |d| d.border_color(rgb(c.focus)))
                    .w_full()
                    .h(px(54.))
                    .flex_shrink_0()
                    .px_2()
                    .py_1()
                    .track_scroll(&self.scroll)
                    .overflow_y_scroll()
                    .on_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                        if e.keystroke.key == "enter" {
                            cx.stop_propagation();
                            if !e.keystroke.modifiers.modified() && !e.is_held {
                                s.submit_transfer(w, cx);
                            }
                        }
                    }))
                    .child(self.field.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        view::action(
                            Palette {
                                hover: c.action_hover,
                                pressed: c.accent_fill,
                                ..c
                            },
                            "transfer-submit",
                            action,
                        )
                        .role(Role::Button)
                        .aria_label(heading)
                        .aria_keyshortcuts("Enter")
                        .tab_index(0)
                        .focus_visible(move |d| d.border_color(rgb(c.on_accent)))
                        .bg(rgb(c.accent_fill))
                        .border_color(rgb(c.accent_fill))
                        .text_color(rgb(c.on_accent))
                        .on_click(cx.listener(|s, _, w, cx| s.submit_transfer(w, cx))),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(c.muted))
                            .child(hint),
                    ),
            )
            .when_some(self.error.clone(), |d, error| {
                d.child(div().text_size(px(12.)).child(error))
            })
    }
}

impl Workspace {
    pub(super) fn open_transfer(
        &mut self,
        kind: TransferKind,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(p) = &mut self.settings else { return };
        if self.dialog_busy
            || !p.ready(cx)
            || p.section != Section::Appearance
            || p.picker.is_some()
            || p.draft.theme != Choice::Custom
        {
            return;
        }
        let scroll = ScrollHandle::new();
        let field = cx.new(|cx| {
            EditorState::single_line(w, cx)
                .with_placeholder(EXAMPLE_PATH)
                .with_viewport_scroll(scroll.clone())
        });
        let changes = cx.subscribe(&field, |s, ed, event: &EditorEvent, cx| {
            if matches!(event, EditorEvent::Changed)
                && let Some(t) = s.settings.as_mut().and_then(|p| p.transfer.as_mut())
                && t.field == ed
            {
                t.error = None;
                cx.notify();
            }
        });
        field.read(cx).focus_handle(cx).focus(w, cx);
        p.transfer = Some(Transfer {
            kind,
            field,
            scroll,
            error: None,
            _changes: changes,
        });
        p.message = None;
        cx.notify();
    }

    pub(super) fn escape_settings(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.settings.as_ref().is_some_and(|p| p.transfer.is_some()) {
            self.leave_transfer(w, cx);
        } else {
            self.close_settings(false, w, cx);
        }
    }

    fn leave_transfer(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.settings
            && !p.composing(cx)
            && p.transfer.take().is_some()
        {
            w.focus(&p.focus, cx);
            cx.notify();
        }
    }

    fn submit_transfer(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &mut self.settings else { return };
        if self.dialog_busy || p.composing(cx) {
            return;
        }
        let Some(t) = &mut p.transfer else { return };
        let input = t.field.read(cx).committed_text();
        // Explorer's Copy as path includes a pair of enclosing quotes.
        let path = Path::new(
            input
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .unwrap_or(input),
        );
        let result = match t.kind {
            TransferKind::Import => self
                .portable
                .import_theme(path)
                .and_then(|data| p.draft.import(&data)),
            TransferKind::Export => p
                .draft
                .export()
                .and_then(|data| self.portable.export_theme(path, &data)),
        };
        if let Err(e) = result {
            let verb = if t.kind == TransferKind::Import {
                "Import"
            } else {
                "Export"
            };
            // A malformed JSON key or value can itself be almost 64 KiB.
            t.error = Some(format!("{verb} failed · {e:#}").chars().take(240).collect());
            t.field.read(cx).focus_handle(cx).focus(w, cx);
            cx.notify();
            return;
        }
        let imported = t.kind == TransferKind::Import;
        p.message = Some(if imported {
            p.chosen = true;
            "Theme imported · Save to keep changes".into()
        } else {
            "Custom theme exported".into()
        });
        self.leave_transfer(w, cx);
        if imported {
            self.preview(cx);
        }
    }
}

#[cfg(all(test, feature = "navigation-tests"))]
mod tests {
    use super::*;
    use core::prelude::v1::test;
    use nxmd::portable::Portable;
    use std::fs;

    #[gpui::test]
    fn local_path_cancel_errors_and_preview_before_save(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("data/settings.json");
        let path = dir.path().join("Color 夜.json");
        let profile = Rc::new(Portable::acquire(dir.path().join("data")).unwrap());
        profile.prepare().unwrap();
        cx.update(|cx| {
            theme::GRAPHITE.install(cx);
            zorite_editor::bind_keys(cx);
            bind_workspace_keys(cx);
        });
        let view = cx.open_window(size(px(488.), px(530.)), |w, cx| {
            Workspace::from_session(w, cx, Session::default(), None, profile)
        });
        let draw = |cx: &mut TestAppContext| {
            cx.update_window(view.into(), |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            })
            .unwrap();
        };
        let keys = |cx: &mut TestAppContext, keys: &str| {
            draw(cx);
            cx.simulate_keystrokes(view.into(), keys);
            draw(cx);
        };
        let open = |cx: &mut TestAppContext, kind| {
            view.update(cx, |s, w, cx| s.open_transfer(kind, w, cx))
                .unwrap();
            draw(cx);
            assert!(!cx.did_prompt_for_paths() && !cx.did_prompt_for_new_path());
            view.update(cx, |s, w, cx| {
                let t = s.settings.as_ref().unwrap().transfer.as_ref().unwrap();
                assert!(t.field.read(cx).focus_handle(cx).is_focused(w));
                assert!(t.scroll.bounds().size.width > px(180.));
                assert!(t.field.read(cx).committed_text().is_empty());
                t.field.downgrade()
            })
            .unwrap()
        };
        keys(cx, "ctrl-,");
        view.update(cx, |s, _, cx| {
            s.settings.as_mut().unwrap().seed(Preset::Bright);
            s.preview(cx);
        })
        .unwrap();
        let field = open(cx, TransferKind::Export);
        keys(cx, "shift-tab");
        view.update(cx, |s, w, cx| {
            let p = s.settings.as_ref().unwrap();
            assert!(p.focus.contains_focused(w, cx));
            let focus = field.upgrade().unwrap().read(cx).focus_handle(cx);
            assert!(!focus.is_focused(w));
        })
        .unwrap();
        keys(cx, "tab");
        cx.update(|cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(format!("\"{}\"", path.display())))
        });
        keys(cx, "ctrl-v ctrl-s");
        assert!(!settings.exists() && !path.exists());
        view.update(cx, |_, w, cx| {
            field.upgrade().unwrap().update(cx, |e, cx| {
                e.replace_and_mark_text_in_range(None, "未", None, w, cx)
            });
        })
        .unwrap();
        keys(cx, "enter escape");
        assert!(!settings.exists() && !path.exists());
        view.update(cx, |_, w, cx| {
            field
                .upgrade()
                .unwrap()
                .update(cx, |e, cx| e.unmark_text(w, cx));
        })
        .unwrap();
        keys(cx, "escape");
        assert!(field.upgrade().is_none());
        assert_eq!(cx.read(|cx| theme::palette(cx)), theme::BRIGHT);
        open(cx, TransferKind::Export);
        keys(cx, "ctrl-v enter");
        let bytes = fs::read(&path).unwrap();
        let exported: ThemeFile = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(exported.colors, theme::BRIGHT);
        assert_eq!(exported.base, Preset::Bright);
        open(cx, TransferKind::Export);
        keys(cx, "ctrl-v enter");
        assert_eq!(fs::read(&path).unwrap(), bytes);
        keys(cx, "escape");

        fs::write(&path, b"{}").unwrap();
        let field = open(cx, TransferKind::Import);
        keys(cx, "ctrl-v enter");
        view.update(cx, |s, w, cx| {
            let p = s.settings.as_ref().unwrap();
            assert_eq!(p.draft.custom, theme::BRIGHT);
            assert_eq!(theme::palette(cx), theme::BRIGHT);
            let t = p.transfer.as_ref().unwrap();
            assert!(t.error.as_deref().unwrap().contains("Import failed"));
            assert!(t.field.read(cx).focus_handle(cx).is_focused(w));
        })
        .unwrap();
        let mut valid = Preferences::default();
        valid.custom.selection_rgba = 0x12345678;
        fs::write(&path, valid.export().unwrap()).unwrap();
        keys(cx, "ctrl-a ctrl-v enter");
        assert!(field.upgrade().is_none());
        assert!(!settings.exists());
        view.update(cx, |s, w, cx| {
            let p = s.settings.as_ref().unwrap();
            assert!(p.focus.is_focused(w));
            assert_eq!(p.draft.theme, Choice::Custom);
            assert_eq!(p.draft.base, Preset::Graphite);
            assert_eq!(theme::palette(cx), valid.custom);
        })
        .unwrap();
        keys(cx, "ctrl-s");
        assert_eq!(
            Preferences::parse(&fs::read(settings).unwrap())
                .unwrap()
                .custom,
            valid.custom
        );
    }
}
