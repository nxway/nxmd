//! Settings owns a preview transaction. The workspace holds only the last
//! successfully published preferences and the optional launch override.
use super::*;
use crate::theme::{self, Object, Palette, Preset, TOKENS, Token};
use serde::{Deserialize, Serialize};
mod options;
mod picker;
mod transfer;
mod view;
use picker::Picker;
use transfer::{Transfer, TransferKind};

use nxmd::attachments::AttachmentSettings;
use zorite_editor::EditorAppearance;

const VERSION: u32 = 1; // Shared themes remain v1.
const SETTINGS_VERSION: u32 = 2;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EditorOptions {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    font_family: Option<String>,
    font_size: u32,
    line_height: u32,
    paragraph_spacing: u32,
    heading_spacing: u32,
    content_width: u32,
    horizontal_padding: u32,
}

impl Default for EditorOptions {
    fn default() -> Self {
        Self {
            font_family: None,
            font_size: 18,
            line_height: 145,
            paragraph_spacing: 0,
            heading_spacing: 0,
            content_width: 760,
            horizontal_padding: 40,
        }
    }
}

impl EditorOptions {
    fn validate(&self) -> anyhow::Result<()> {
        if let Some(name) = &self.font_family {
            anyhow::ensure!(
                !name.is_empty()
                    && name.len() <= 256
                    && name.trim() == name
                    && !name.chars().any(char::is_control),
                "Invalid font name"
            );
        }
        anyhow::ensure!(
            (12..=32).contains(&self.font_size)
                && (120..=220).contains(&self.line_height)
                && self.paragraph_spacing <= 32
                && self.heading_spacing <= 48
                && (480..=1400).contains(&self.content_width)
                && self.horizontal_padding <= 96,
            "Editor preference outside the supported range"
        );
        Ok(())
    }

    fn resolve(&self, cx: &App) -> EditorAppearance {
        self.appearance(self.font_family.as_ref().and_then(|name| {
            cx.text_system()
                .all_font_names()
                .into_iter()
                .find(|f| f == name)
        }))
    }

    fn appearance(&self, font_family: Option<String>) -> EditorAppearance {
        let defaults = Self::default();
        EditorAppearance {
            font_family,
            font_size: (self.font_size != defaults.font_size).then_some(self.font_size as f32),
            line_height: (self.line_height != defaults.line_height)
                .then_some(self.line_height as f32 / 100.),
            paragraph_spacing: self.paragraph_spacing as f32,
            heading_spacing: self.heading_spacing as f32,
            horizontal_padding: (self.horizontal_padding != defaults.horizontal_padding)
                .then_some(self.horizontal_padding as f32),
            content_width: (self.content_width != defaults.content_width)
                .then_some(self.content_width as f32),
        }
    }
}

fn object<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(input: D) -> Result<T, D::Error> {
    Object::deserialize(input).map(|value| value.0)
}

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

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Preferences {
    version: u32,
    #[serde(deserialize_with = "string_choice")]
    theme: Choice,
    #[serde(deserialize_with = "string_choice")]
    base: Preset,
    custom: Palette,
    #[serde(deserialize_with = "object")]
    editor: EditorOptions,
    #[serde(deserialize_with = "object")]
    attachments: AttachmentSettings,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            editor: EditorOptions::default(),
            attachments: AttachmentSettings::default(),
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

#[derive(Deserialize)]
struct Header {
    version: u32,
}

impl Preferences {
    fn parse(bytes: &[u8]) -> anyhow::Result<Self> {
        // Inspect only the tag first. Decode the chosen schema from the
        // original stream so duplicate members and positional arrays fail.
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Legacy {
            version: u32,
            #[serde(deserialize_with = "string_choice")]
            theme: Choice,
            #[serde(deserialize_with = "string_choice")]
            base: Preset,
            custom: Palette,
        }
        let Object(header): Object<Header> = serde_json::from_slice(bytes)?;
        let value = match header.version {
            1 => {
                let Object(old): Object<Legacy> = serde_json::from_slice(bytes)?;
                anyhow::ensure!(old.version == 1, "Invalid legacy version");
                Self {
                    theme: old.theme,
                    base: old.base,
                    custom: old.custom,
                    ..Self::default()
                }
            }
            SETTINGS_VERSION => serde_json::from_slice::<Object<Self>>(bytes)?.0,
            version => anyhow::bail!("Unsupported settings version {version}"),
        };
        value.validate()?;
        Ok(value)
    }

    fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.version == SETTINGS_VERSION,
            "Unsupported settings version"
        );
        self.editor.validate()?;
        self.attachments.validate()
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
    legacy: bool,
    original: Result<Option<Vec<u8>>, String>,
    launch: Option<Preset>,
}

impl Store {
    pub(super) fn load(portable: &nxmd::portable::Portable, launch: Option<Preset>) -> Self {
        let mut saved = Preferences::default();
        let mut legacy = false;
        let original = portable
            .settings_bytes()
            .and_then(|bytes| {
                if let Some(data) = &bytes {
                    saved = Preferences::parse(data)?;
                    legacy = serde_json::from_slice::<Header>(data)?.version == 1;
                }
                Ok(bytes)
            })
            .map_err(|e| format!("settings.json is protected · {e}"));
        Self {
            saved,
            legacy,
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

    pub(super) fn appearance(&self, cx: &App) -> EditorAppearance {
        self.saved.editor.resolve(cx)
    }
    pub(super) fn attachments(&self) -> &AttachmentSettings {
        &self.saved.attachments
    }

    fn save(
        &mut self,
        portable: &nxmd::portable::Portable,
        draft: Preferences,
    ) -> anyhow::Result<()> {
        let original = self.original.as_ref().map_err(|e| anyhow::anyhow!("{e}"))?;
        draft.validate()?;
        let bytes = serde_json::to_vec_pretty(&draft)?;
        portable.publish_settings(original.as_deref(), &bytes)?;
        self.original = Ok(Some(bytes));
        self.legacy = false;
        self.saved = draft;
        self.launch = None;
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Appearance,
    Editor,
    Attachments,
    Shortcuts,
    About,
}

// Preview can reflow the document before autosave or a close check. Only
// the pre-preview paint can describe committed preferences on those paths.
struct OriginalView {
    editor: EntityId,
    revision: u64,
    owner: u64,
    scroll: Point<Pixels>,
    visible: bool,
    anchor: Option<zorite_editor::ViewAnchor>,
}

pub(super) struct Panel {
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    scroll: ScrollHandle,
    section: Section,
    draft: Preferences,
    original_view: Option<OriginalView>,
    editor_page: Option<options::EditorPage>,
    folder: Option<options::FolderField>,
    chosen: bool,
    colors: view::ColorControls,
    picker: Option<Picker>,
    transfer: Option<Transfer>,
    message: Option<String>,
}

impl Panel {
    fn original(&self, editor: &Entity<EditorState>, cx: &App) -> Option<&OriginalView> {
        let saved = self.original_view.as_ref()?;
        let e = editor.read(cx);
        (saved.editor == editor.entity_id()
            && e.source_revision() == Some(saved.revision)
            && e.caret_owner() == saved.owner)
            .then_some(saved)
    }

    pub(super) fn committed_view(
        &self,
        editor: &Entity<EditorState>,
        cx: &App,
    ) -> Option<zorite_editor::ViewAnchor> {
        self.original(editor, cx)?.anchor
    }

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
    fn composing(&self, cx: &App) -> bool {
        self.picker.as_ref().is_some_and(|p| p.composing(cx))
            || self.transfer.as_ref().is_some_and(|t| t.composing(cx))
            || self.folder.as_ref().is_some_and(|f| f.composing(cx))
    }
    fn ready(&self, cx: &App) -> bool {
        self.transfer.is_none()
            && self.draft.validate().is_ok()
            && !self.composing(cx)
            && self.picker.as_ref().is_none_or(|p| !p.invalid)
    }
}

impl Workspace {
    pub(super) fn workspace_fields(&self) -> [Option<&Entity<EditorState>>; 6] {
        [
            self.tabs.get(self.active).and_then(Tab::editor),
            self.file_prompt.as_ref().map(|p| &p.field),
            self.find.as_ref().map(|p| &p.field),
            self.find.as_ref().and_then(|p| p.replacement_field()),
            self.quick_open.as_ref().map(|p| &p.field),
            self.vault_search.as_ref().map(|p| &p.field),
        ]
    }

    pub(super) fn open_settings(
        &mut self,
        _: &OpenSettings,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy || self.settings.is_some() {
            return;
        }
        if self
            .workspace_fields()
            .into_iter()
            .flatten()
            .any(|e| e.read(cx).source_revision().is_none())
        {
            return;
        }
        self.interrupt_restoration();
        if let Some(search) = &mut self.vault_search {
            search.cancel_activation();
        }
        // Capture the committed geometry before any live reflow.
        if self.capture_caret(self.active, None, cx) {
            self.persist();
        }
        self.menu = None;
        self.resizing = false;
        let focus = cx.focus_handle();
        let previous = w.focused(cx);
        w.focus(&focus, cx);
        self.settings =
            Some(Panel {
                focus,
                previous,
                section: Section::Appearance,
                scroll: ScrollHandle::new(),
                original_view: self.tabs.get(self.active).and_then(Tab::editor).and_then(
                    |editor| {
                        let e = editor.read(cx);
                        Some(OriginalView {
                            editor: editor.entity_id(),
                            revision: e.source_revision()?,
                            owner: e.caret_owner(),
                            scroll: self.document_scroll.offset(),
                            visible: e.caret_screen_bounds().is_some_and(|rect| {
                                let area = self.document_scroll.bounds();
                                rect.top() >= area.top() && rect.bottom() <= area.bottom()
                            }),
                            anchor: self.navigation.is_none().then(|| e.view_anchor()).flatten(),
                        })
                    },
                ),
                editor_page: None,
                folder: None,
                draft: Preferences {
                    theme: self.preferences.choice(),
                    ..self.preferences.saved.clone()
                },
                chosen: false,
                colors: view::ColorControls::default(),
                picker: None,
                transfer: None,
                message: None,
            });
        cx.notify();
    }

    fn close_settings(&mut self, save: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &mut self.settings else { return };
        if self.dialog_busy || p.composing(cx) {
            return;
        }
        let reflow = save && p.draft.editor != self.preferences.saved.editor;
        // Simply viewing or saving a launch override never changes the stored choice.
        if save {
            if !p.ready(cx) || self.preferences.error().is_some() {
                return;
            }
            let mut draft = p.draft.clone();
            // An editor/attachment-only save must not promote a CLI override.
            if !p.chosen {
                draft.theme = self.preferences.saved.theme;
            }
            if draft != self.preferences.saved || p.chosen {
                let launch = self.preferences.launch;
                if let Err(e) = self.preferences.save(&self.portable, draft) {
                    p.message = Some(format!("Not saved · {e:#}"));
                    cx.notify();
                    return;
                }
                if !p.chosen {
                    self.preferences.launch = launch;
                }
            }
        }
        // Previewing smaller text can clamp the shared scroll offset even
        // if the user later resets that change and saves another preference.
        let mut follow = None;
        if let Some(editor) = self.tabs.get(self.active).and_then(Tab::editor)
            && let Some(original) = p.original(editor, cx)
        {
            self.document_scroll.set_offset(original.scroll);
            if reflow && original.visible && self.navigation.is_none() {
                follow = Some(editor.clone());
            }
        }
        let previous = p.previous.take();
        self.end_settings_preview(cx);
        // A dirty-note veto can switch tabs while the panel stays open.
        // Never focus a dormant editor or an expired Find field.
        self.sync_find(cx);
        if let Some(focus) = previous
            && self
                .workspace_fields()
                .into_iter()
                .flatten()
                .any(|field| field.read(cx).focus_handle(cx) == focus)
        {
            w.focus(&focus, cx);
        } else {
            self.focus_active(w, cx);
        }
        if let Some(editor) = follow
            && editor.read(cx).focus_handle(cx).is_focused(w)
        {
            editor.update(cx, |e, cx| e.follow_after_reflow(cx));
        }
        cx.notify();
    }

    // A discarded preview never outlives its workspace. Use the store's
    // effective choice, including an override or a just-completed Save.
    pub(super) fn end_settings_preview(&mut self, cx: &mut Context<Self>) {
        if self.settings.take().is_some() {
            self.apply_palette(self.preferences.active(), cx);
            self.apply_editor(self.preferences.appearance(cx), cx);
        }
    }

    fn preview(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = &self.settings {
            self.apply_palette(p.draft.colors(p.draft.theme), cx);
            if let Some(page) = &p.editor_page {
                let font = page.family(&p.draft.editor).map(str::to_owned);
                self.apply_editor(p.draft.editor.appearance(font), cx);
            }
            cx.notify();
        }
    }

    fn apply_editor(&mut self, style: EditorAppearance, cx: &mut Context<Self>) {
        if style != self.appearance {
            for editor in self.tabs.iter().filter_map(Tab::editor) {
                editor.update(cx, |e, cx| e.set_appearance(style.clone(), cx));
            }
            self.appearance = style;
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
}

#[cfg(test)]
mod tests;
