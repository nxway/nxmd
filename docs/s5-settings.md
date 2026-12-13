# Settings and Custom colors

> **Development builds only.** Use a disposable profile. [Rejected build c9eaac8](s5-settings-independent.md) could overwrite malformed settings on explicit Save. [Correction 20db44f passed independent engineering and native retests](evidence/s52/corrective-independent/functional/README.md). Both findings are closed. Integration remains on hold. On the tested Windows image, opening either the Import or Export dialog can [change four Internet Settings values](s5-settings-picker.md) in the user profile, even if you cancel. The effective impact is unknown.

In S5.2 development builds, use **Ctrl+,** or the gear to the left of Back. The gear stays on the tab strip when Explorer is hidden. Appearance opens first. The Shortcuts and About pages are read-only.

Select **Graphite**, **Dark**, **Bright** or **Custom** for a live preview. The first three are immutable. To copy a preset into Custom, select it and choose **Start Custom from …**. This replaces the draft and sets the reset colors. Simply switching between themes keeps Custom intact.

Under Custom, scroll the list and click any swatch or label. Drag the color plane to set saturation and brightness. The rainbow strip selects hue. Edit HEX or the numeric red, green and blue values from 0 to 255. Translucent roles include alpha, with 0 fully transparent and 255 fully opaque. Use **Colors** to go back. The curved arrow resets one color. **Reset group** and **Reset all** restore the corresponding colors from the chosen base.

**Save changes** or **Ctrl+S** commits the theme choice and the complete Custom palette. **Escape**, Cancel or the close icon discards the entire preview and restores focus. Closing the workspace successfully discards its unsaved preview. Surviving Disk version and recovery windows return to the effective launch or saved palette. If an unsaved note blocks closure, both the draft and preview stay active. An explicit command-line theme wins at launch. Just opening and closing Settings, even with Ctrl+S, leaves that preference on disk untouched. Select a theme explicitly to replace it.

Contrast warnings check common text and surface pairs against 4.5:1. They cannot cover every combination of rich text, selection, compositing and images. If essential controls would be difficult to read, Settings uses Graphite for its own controls. The workspace preview, swatches and saved colors retain your values. Ctrl+, and Escape remain available. The C1.1 mark stays red. Document-authored ink, image pixels, native dialogs, title bars, IME candidate windows and other system surfaces keep their own colors.

## Version 1 files

[JSON Schema](evidence/s52/appearance-v1.schema.json) · [Graphite theme template](evidence/s52/graphite.theme.json) · [Stage 1 results and desktop screenshots](s5-settings-validation.md)

| File | Required fields |
|---|---|
| Portable `data/settings.json` | `version` 1, `theme` (graphite, dark, bright or custom), `base` (one built-in), `custom` (complete colors) |
| Exported theme | `version` 1, `base`, `colors` (complete colors) |

Use **Export JSON** in Custom to create a template from any draft. Choose a new filename. **Import JSON** validates the whole theme before changing the preview. Both files and their nested palettes must be JSON objects. Use strings for theme and base. Arrays and object-form choices are rejected. All keys are case-sensitive. Each of the 61 keys in the [palette catalog](../src/theme.rs) is required exactly once. Use strings in #RRGGBB form, or #RRGGBBAA for keys ending in `_rgba`. Extra fields, partial files, unsupported versions and files over 64 KiB are rejected. A theme contains no paths, executable code or URLs.

[Portable storage](portable.md) describes publication and errors. The portable lock serializes NXMD owners. The byte comparison catches observed external changes before replacement. It cannot exclude a concurrent third-party write between comparison and rename. File sync and same-directory publication provide interruption protection subject to filesystem semantics.

## Implementation boundaries

The typed palette declaration supplies built-in values, wire keys, labels, groups and resets. The original 52 roles retain their built-in values. Document ink, status surface, normal and issue indicators, menu text and hover, table control fill and symbol, and the line grip now have independent values. The native GPUI picker uses the single-line editor for numeric input. Only the preview owner holds these temporary fields and subscriptions. Neither picker movement nor preview changes publish files.

The active palette is owned by the application. Changes refresh open windows. Inherited text and syntax changes update existing Markdown editors and key cached runs by compatible ink. Popover-only updates refresh overlay colors. Global paint changes leave source and layout ownership alone. Settings uses a sibling focus tree with local Save and Escape actions, independent scrolling and restoration of the previous focus handle. Future sections can use the same section navigation when implemented.
