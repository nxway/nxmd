//! Settings owns a preview transaction. The workspace holds only the last
//! successfully published preferences and the optional launch override.
use super::*;
use crate::theme::{self, Object, Palette, Preset, TOKENS, Token};
use serde::{Deserialize, Serialize};
mod picker;
mod view;
use picker::Picker;

const VERSION: u32 = 1;

// Unit enums normally accept externally tagged objects too. Feed only JSON
// strings to the existing, case-sensitive enum readers.
fn string_choice<'de, D, T>(input: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(serde::de::value::StringDeserializer::new(
        String::deserialize(input)?,
    ))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Choice {
    Graphite,
    Dark,
    Bright,
    Custom,
}

impl From<Preset> for Choice {
    fn from(p: Preset) -> Self {
        match p {
            Preset::Graphite => Self::Graphite,
            Preset::Dark => Self::Dark,
            Preset::Bright => Self::Bright,
        }
    }
}

impl Choice {
    fn preset(self) -> Option<Preset> {
        match self {
            Self::Graphite => Some(Preset::Graphite),
            Self::Dark => Some(Preset::Dark),
            Self::Bright => Some(Preset::Bright),
            Self::Custom => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Preferences {
    version: u32,
    #[serde(deserialize_with = "string_choice")]
    theme: Choice,
    #[serde(deserialize_with = "string_choice")]
    base: Preset,
    custom: Palette,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            version: VERSION,
            theme: Choice::Graphite,
            base: Preset::Graphite,
            custom: theme::GRAPHITE,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ThemeFile {
    version: u32,
    #[serde(deserialize_with = "string_choice")]
    base: Preset,
    colors: Palette,
}

impl Preferences {
    fn parse(bytes: &[u8]) -> anyhow::Result<Self> {
        let Object(value): Object<Self> = serde_json::from_slice(bytes)?;
        anyhow::ensure!(
            value.version == VERSION,
            "Unsupported settings version {}",
            value.version
        );
        Ok(value)
    }

    fn colors(&self, choice: Choice) -> Palette {
        choice.preset().map_or(self.custom, |p| *p.palette())
    }

    fn reset(&mut self, matches: impl Fn(Token) -> bool) {
        for &t in TOKENS {
            if matches(t) {
                self.custom.set(t, self.base.palette().get(t));
            }
        }
    }

    fn import(&mut self, bytes: &[u8]) -> anyhow::Result<()> {
        let Object(file): Object<ThemeFile> = serde_json::from_slice(bytes)?;
        anyhow::ensure!(
            file.version == VERSION,
            "Unsupported theme version {}",
            file.version
        );
        self.custom = file.colors;
        self.base = file.base;
        self.theme = Choice::Custom;
        Ok(())
    }

    fn export(&self) -> anyhow::Result<Vec<u8>> {
        Ok(serde_json::to_vec_pretty(&ThemeFile {
            version: VERSION,
            base: self.base,
            colors: self.custom,
        })?)
    }
}

pub(super) struct Store {
    saved: Preferences,
    original: Result<Option<Vec<u8>>, String>,
    launch: Option<Preset>,
}

impl Store {
    pub(super) fn load(portable: &nxmd::portable::Portable, launch: Option<Preset>) -> Self {
        let mut saved = Preferences::default();
        let original = portable
            .settings_bytes()
            .and_then(|bytes| {
                if let Some(data) = &bytes {
                    saved = Preferences::parse(data)?;
                }
                Ok(bytes)
            })
            .map_err(|e| format!("settings.json is protected · {e}"));
        Self {
            saved,
            original,
            launch,
        }
    }
    pub(super) fn error(&self) -> Option<&str> {
        self.original.as_ref().err().map(String::as_str)
    }
    fn choice(&self) -> Choice {
        self.launch.map_or(self.saved.theme, Choice::from)
    }
    pub(super) fn active(&self) -> Palette {
        self.saved.colors(self.choice())
    }

    fn save(
        &mut self,
        portable: &nxmd::portable::Portable,
        draft: Preferences,
    ) -> anyhow::Result<()> {
        let original = self.original.as_ref().map_err(|e| anyhow::anyhow!("{e}"))?;
        let bytes = serde_json::to_vec_pretty(&draft)?;
        portable.publish_settings(original.as_deref(), &bytes)?;
        self.original = Ok(Some(bytes));
        self.saved = draft;
        self.launch = None;
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Appearance,
    Shortcuts,
    About,
}

pub(super) struct Panel {
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    scroll: ScrollHandle,
    section: Section,
    draft: Preferences,
    chosen: bool,
    picker: Option<Picker>,
    message: Option<String>,
}

impl Panel {
    fn choose(&mut self, theme: Choice) {
        self.draft.theme = theme;
        self.chosen = true;
        self.message = None;
    }
    fn seed(&mut self, preset: Preset) {
        self.draft.base = preset;
        self.draft.custom = *preset.palette();
        self.choose(Choice::Custom);
    }
    fn ready(&self, cx: &App) -> bool {
        self.picker
            .as_ref()
            .is_none_or(|p| !p.composing(cx) && !p.invalid)
    }
}

impl Workspace {
    pub(super) fn open_settings(
        &mut self,
        _: &OpenSettings,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy || self.settings.is_some() {
            return;
        }
        let fields = [
            self.tabs.get(self.active).and_then(Tab::editor),
            self.find.as_ref().map(|p| &p.field),
            self.quick_open.as_ref().map(|p| &p.field),
            self.vault_search.as_ref().map(|p| &p.field),
        ];
        if fields
            .into_iter()
            .flatten()
            .any(|e| e.read(cx).source_revision().is_none())
        {
            return;
        }
        self.menu = None;
        self.resizing = false;
        let focus = cx.focus_handle();
        let previous = w.focused(cx);
        w.focus(&focus, cx);
        self.settings = Some(Panel {
            focus,
            previous,
            section: Section::Appearance,
            scroll: ScrollHandle::new(),
            draft: Preferences {
                theme: self.preferences.choice(),
                ..self.preferences.saved
            },
            chosen: false,
            picker: None,
            message: None,
        });
        cx.notify();
    }

    fn close_settings(&mut self, save: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &mut self.settings else { return };
        if self.dialog_busy || p.picker.as_ref().is_some_and(|pick| pick.composing(cx)) {
            return;
        }
        // Simply viewing or saving a launch override never changes the stored choice.
        if save {
            if !p.ready(cx) || self.preferences.error().is_some() {
                return;
            }
            if p.chosen
                || p.draft.custom != self.preferences.saved.custom
                || p.draft.base != self.preferences.saved.base
            {
                if let Err(e) = self.preferences.save(&self.portable, p.draft) {
                    p.message = Some(format!("Not saved · {e:#}"));
                    cx.notify();
                    return;
                }
            }
        }
        let previous = p.previous.take();
        self.end_settings_preview(cx);
        if let Some(focus) = previous {
            w.focus(&focus, cx);
        } else {
            self.focus_active(w, cx);
        }
        cx.notify();
    }

    // A discarded preview never outlives its workspace. Use the store's
    // effective choice, including an override or a just-completed Save.
    pub(super) fn end_settings_preview(&mut self, cx: &mut Context<Self>) {
        if self.settings.take().is_some() {
            self.apply_palette(self.preferences.active(), cx);
        }
    }

    fn preview(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = &self.settings {
            self.apply_palette(p.draft.colors(p.draft.theme), cx);
            cx.notify();
        }
    }

    fn apply_palette(&self, next: Palette, cx: &mut Context<Self>) {
        let old = theme::palette(cx);
        if old == next {
            return;
        }
        next.install(cx);
        // Only inputs to SyntaxStyle or inherited document ink retire shape
        // memos. Selection, caret and other paint-only colors are global.
        let syntax = TOKENS.iter().any(|&t| {
            (matches!(t.group, "Markdown" | "Callouts")
                || matches!(t.name, "editor_text" | "grid" | "grid_shade_rgba"))
                && old.get(t) != next.get(t)
        });
        let menu = TOKENS.iter().any(|&t| {
            matches!(
                t.name,
                "border" | "danger" | "popup" | "popup_text" | "popup_border" | "popup_hover"
            ) && old.get(t) != next.get(t)
        });
        if syntax || menu {
            let style = next.markdown_style();
            for editor in self.tabs.iter().filter_map(Tab::editor) {
                editor.update(cx, |e, cx| {
                    if syntax {
                        e.set_markdown_style(style.clone(), cx);
                    } else {
                        e.set_menu_colors(&style, cx);
                    }
                });
            }
        }
        cx.refresh_windows();
    }

    fn theme_dialog(&mut self, export: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || self.settings.is_none() {
            return;
        }
        self.dialog_busy = true;
        let save = export.then(|| {
            cx.prompt_for_new_path(self.portable.theme_directory(), Some("NXMD-theme.json"))
        });
        let open = (!export).then(|| {
            cx.prompt_for_paths(PathPromptOptions {
                files: true,
                directories: false,
                multiple: false,
                prompt: Some("Import theme".into()),
            })
        });
        cx.spawn_in(w, async move |this, cx| {
            let path = if let Some(save) = save {
                save.await.map_err(anyhow::Error::from).and_then(|r| r)
            } else {
                open.unwrap()
                    .await
                    .map_err(anyhow::Error::from)
                    .and_then(|r| r)
                    .map(|paths| paths.and_then(|mut p| p.pop()))
            };
            let _ = this.update_in(cx, |s, w, cx| {
                s.dialog_busy = false;
                let Some(p) = &mut s.settings else { return };
                p.message = match path.and_then(|path| -> anyhow::Result<_> {
                    let Some(path) = path else { return Ok(None) };
                    if export {
                        s.portable.export_theme(&path, &p.draft.export()?)?;
                        Ok(Some("Custom theme exported".into()))
                    } else {
                        p.draft.import(&s.portable.import_theme(&path)?)?;
                        p.chosen = true;
                        Ok(Some("Theme imported · Save to keep changes".into()))
                    }
                }) {
                    Ok(msg) => msg,
                    Err(e) => Some(format!(
                        "{} failed · {e:#}",
                        if export { "Export" } else { "Import" }
                    )),
                };
                w.focus(&p.focus, cx);
                s.preview(cx);
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests;
