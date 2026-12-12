use super::*;

pub(crate) fn bind_keys(cx: &mut App) {
    let field = Some("VaultSearch > SingleLineInput");
    cx.bind_keys([
        KeyBinding::new("ctrl-shift-f", OpenVaultSearch, None),
        KeyBinding::new("up", SearchPrevious, field),
        KeyBinding::new("down", SearchNext, field),
        KeyBinding::new("enter", SearchAccept, field),
        KeyBinding::new("escape", SearchDismiss, field),
    ]);
}
impl Workspace {
    pub(in crate::ui) fn search_sidebar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = crate::theme::palette(cx);
        let p = self.vault_search.as_ref()?;
        let ticket = p.ticket.clone();
        let list = uniform_list(
            "vault-search-hits",
            p.hits.len(),
            cx.processor(move |s, range: Range<usize>, _, cx| {
                let Some(p) = &s.vault_search else {
                    return Vec::new();
                };
                if !p.accepts(&ticket) {
                    return Vec::new();
                }
                let first = range.start;
                range
                    .filter_map(|i| {
                        let h = p.hits.get(i)?;
                        let group = i == first || p.hits[i - 1].path != h.path;
                        let ticket = ticket.clone();
                        let path = h.path.to_string_lossy().into_owned();
                        let name = h.path.file_name()?.to_string_lossy().into_owned();
                        let snippet = StyledText::new(h.snippet.clone()).with_highlights([(
                            h.ink.clone(),
                            HighlightStyle {
                                color: Some(rgb(colors.accent).into()),
                                font_weight: Some(FontWeight::BOLD),
                                ..Default::default()
                            },
                        )]);
                        Some(
                            div()
                                .id(("vault-hit", i))
                                .h(px(50.))
                                .pl_2()
                                .pr_2()
                                .flex()
                                .flex_col()
                                .justify_center()
                                .when(i == p.selected, |row| {
                                    row.bg(rgb(colors.result)).border_l_2().border_color(rgb(colors.focus))
                                })
                                .hover(|row| row.bg(rgb(colors.hover)))
                                .cursor_pointer()
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    s.activate_search(&ticket, i, w, cx)
                                }))
                                .when(group, |r| {
                                    r.child(
                                        div()
                                            .flex()
                                            .gap_1()
                                            .items_center()
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .text_ellipsis()
                                                    .child(name),
                                            )
                                            .when(
                                                h.path
                                                    .parent()
                                                    .is_some_and(|p| !p.as_os_str().is_empty()),
                                                |r| {
                                                    r.child(
                                                        div()
                                                            .min_w_0()
                                                            .flex_1()
                                                            .text_size(px(10.))
                                                            .text_color(rgb(colors.muted))
                                                            .text_ellipsis()
                                                            .child(path.clone()),
                                                    )
                                                },
                                            ),
                                    )
                                })
                                .tooltip(move |_, cx| crate::design::tip(path.clone().into(), cx))
                                .child(
                                    div()
                                        .flex()
                                        .gap_1()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_color(rgb(colors.muted))
                                                .child(format!("{} ", h.line)),
                                        )
                                        .child(
                                            div().flex_1().min_w_0().text_ellipsis().child(snippet),
                                        ),
                                ),
                        )
                    })
                    .collect()
            }),
        )
        .track_scroll(&p.list)
        .flex_1()
        .min_h_0();
        let c = &p.counts;
        let mut summary = if c.files == 0 && !p.running && p.message.is_some() {
            String::new()
        } else if p.running {
            format!("Scanning · {} files · {} matches", c.files, c.matches)
        } else if c.matches == 0 {
            format!("No matches · {} files", c.files)
        } else {
            format!("{} matches · {} files", c.matches, c.files)
        };
        if c.matches > p.hits.len() {
            summary.push_str(&format!(" · showing {}", p.hits.len()));
        }
        if c.skipped > 0 {
            summary.push_str(&format!(" · {} skipped", c.skipped));
        }
        if p.catalog_incomplete {
            summary.push_str(" · incomplete catalog");
        }
        let status = p.message.clone().or_else(|| {
            p.decorated.as_ref().and_then(|(_, _, r)| match r.status() {
                JumpStatus::AwaitingLayout => Some("Revealing match…".into()),
                JumpStatus::Unavailable => Some("Match could not be revealed".into()),
                JumpStatus::Cancelled => Some("Navigation cancelled".into()),
                JumpStatus::Visible => None,
            })
        });
        let control = |id, label| crate::review::action(colors, id, label).text_size(px(12.));
        Some(
            div()
                .key_context("VaultSearch")
                .flex()
                .flex_col()
                .min_h_0()
                .flex_1()
                .gap_1()
                .on_action(cx.listener(|s, _: &SearchPrevious, _, cx| s.step_search(false, cx)))
                .on_action(cx.listener(|s, _: &SearchNext, _, cx| s.step_search(true, cx)))
                .on_action(cx.listener(|s, _: &SearchAccept, w, cx| {
                    if let Some(p) = &s.vault_search {
                        let t = p.ticket.clone();
                        let i = p.selected;
                        s.activate_search(&t, i, w, cx);
                    }
                }))
                .on_action(cx.listener(|s, _: &SearchDismiss, w, cx| {
                    if s.vault_search
                        .as_ref()
                        .is_some_and(|p| p.field.read(cx).source_revision().is_some())
                    {
                        s.dismiss_vault_search(cx);
                        s.focus_active(w, cx);
                    }
                }))
                .child(
                    div()
                        .mx_2()
                        .px_1()
                        .h(px(28.))
                        .bg(rgb(colors.surface))
                        .border_1()
                        .border_color(rgb(colors.border))
                        .text_color(rgb(colors.text))
                        .text_size(px(14.))
                        .id("vault-search-query")
                        .track_scroll(&p.input_scroll)
                        .overflow_y_scroll()
                        .child(p.field.clone()),
                )
                .child(
                    div()
                        .px_2()
                        .flex()
                        .gap_1()
                        .child(
                            control("vault-search-refresh", "Refresh").on_click(cx.listener(
                                |s, _, _, cx| {
                                    s.refresh();
                                    s.sync_vault_search(true, cx)
                                },
                            )),
                        )
                        .when(p.running, |el| {
                            el.child(
                                control("vault-search-stop", "Cancel")
                                    .on_click(cx.listener(|s, _, _, cx| s.stop_search(cx))),
                            )
                        }),
                )
                .when(!summary.is_empty(), |el| {
                    el.child(
                        div()
                            .px_2()
                            .text_size(px(11.))
                            .text_color(rgb(colors.muted))
                            .child(summary),
                    )
                })
                .children(status.map(|msg| {
                    div()
                        .px_2()
                        .text_size(px(11.))
                        .text_color(rgb(colors.muted))
                        .child(msg)
                }))
                .child(list)
                .into_any_element(),
        )
    }
    fn step_search(&mut self, down: bool, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.vault_search
            && !p.hits.is_empty()
        {
            let selected = if down {
                (p.selected + 1).min(p.hits.len() - 1)
            } else {
                p.selected.saturating_sub(1)
            };
            if selected != p.selected {
                p.cancel_activation();
                p.selected = selected;
            }
            p.list.scroll_to_item(p.selected, ScrollStrategy::Nearest);
            cx.notify();
        }
    }
}
