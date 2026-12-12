# NXMD · Visual foundation

**Your notes. Your files. Your machine.**

Graphite starts by default. Launch `nxmd.exe --theme=dark` or `nxmd.exe --theme=bright` to try a neutral palette. An optional vault path follows the switch. This describes S5.1. In [S5.2](s5-settings.md), explicit launch switches take precedence over the stored appearance for that run. These are development builds after v0.4.0-alpha.

The master mark in [assets/brand](../assets/brand/) is a reconstruction of the owner’s C1.1 reference. The same red mark identifies every palette. The Windows icon includes 16, 24, 32, 48, 64 and 256 px representations.

## Identity and layout

Use **NXMD** for the product, window captions, human-readable package metadata and future public titles. The process, executable, Cargo package, log signatures, vault trash path, profile migration identifiers and download URLs keep their original technical spelling. Historical records refer to the product as shipped. The [C1.1 notes](../assets/brand/README.md) include source coordinates, reproduction instructions and a [six-size proof](evidence/s51/icon-proof.png).

The shell frames a Markdown document. A quiet Explorer groups the vault, navigation and actions. Tabs identify the open documents. The secondary strip holds the path or Find controls. A thin status strip carries save and issue information. The welcome surface uses the master, slogan and one primary action. Keep the existing tree, navigation shortcuts, pane resize and focus behavior.

| Element | Rules in logical pixels |
|---|---|
| Shell and Explorer | Segoe UI 13, vault 14 semibold, section labels 10, metadata 11. Sidebar 190–380, existing 64 vault header and 40 action strip. |
| Controls | 16 monochrome line icons in 28 targets. Square edges, 1 px separators. Hover and press change fill without reflow. Use the existing tooltip for command names. |
| Document | Segoe UI 18 with relative line height 1.65, 40 inset and a 760 maximum text width. Preserve heading weights, table measurements and the Consolas inline code face. |
| State | Active tab edge, selected row, search marker and text selection use separate roles. Keep save, conflict and error wording alongside color. Active and secondary matches differ by fill. |

Graphite reserves the strongest reds for the mark, primary action and small indicators. Lighter reds keep links and actions readable on near-black panels. Find uses amber to separate it from the red navigation range. Dark uses lighter charcoal and achromatic hierarchy. Bright uses a light gray rail, an off-white canvas, white raised surfaces and dark ink. Both neutral themes keep the red mark.

## Token ownership

[The Rust palette](../src/theme.rs) is authoritative. The declaration requires three values for every typed field. The preset is installed once in the application before creating windows. Shell consumers read the selected palette. The same palette produces syntax runs, a plain-field menu style and paint overlays. This lets a future settings implementation supply a validated owned palette at that boundary. Persistent selection, live theme editing, custom color import and a settings interface are outside this slice.

- GPUI control styles, labels and popovers take shell tokens. The menu palette also covers plain fields without switching on Markdown. Recovery and disk inspection use the same app-level theme.
- EditorPaint supplies caret, placeholder, active row, selection, Find, navigation ranges, table controls and scroll thumb, and media grips. These are transient colors. There is no source mutation, extra history snapshot or layout dependency on hover or selection color.
- SyntaxStyle participates in existing styled run and table caches. Heading ink, grid ink and grid shading are included in compatibility checks. Reapplying a syntax style invalidates presentation where colors are baked into shaped lines. No change to source offsets, revisions, wrap metrics, row reservations, publication identities or storage is needed. A GPUI test reuses a live editor across all presets, including Undo and Redo.
- Platform-owned surfaces include Windows nonclient chrome, native file dialogs and message boxes, OS menus, IME candidate UI, native cursor, shadows, taskbar treatment and font rasterization. A theme cannot guarantee their colors. The C1.1 art, desktop tile, authored inline color and swatches, emoji and decoded image pixels retain their own colors. SVG icon masks take the surrounding ink. The standalone vendored editor retains fallback colors for hosts without NXMD tokens. Test oracle constants describe expected pixels and do not supply UI styles.

## Palette inventory

Six digits mean sRGB. Eight digits mean sRGB with unpremultiplied alpha last. The format is explicit in the field name. All defined presets must provide the complete table.

| Token | Graphite | Dark | Bright |
|---|---|---|---|
| `canvas` | `#171717` | `#202020` | `#FAFAFA` |
| `explorer` | `#111111` | `#181818` | `#EEEEEE` |
| `surface` | `#222222` | `#2A2A2A` | `#FFFFFF` |
| `border` | `#343434` | `#414141` | `#CDCDCD` |
| `text` | `#DEDEDE` | `#E7E7E7` | `#242424` |
| `muted` | `#A2A2A2` | `#ABABAB` | `#595959` |
| `icon` | `#B9B9B9` | `#BFBFBF` | `#515151` |
| `hover` | `#303030` | `#383838` | `#E1E1E1` |
| `pressed` | `#404040` | `#494949` | `#D0D0D0` |
| `focus` | `#E3545B` | `#DCDCDC` | `#393939` |
| `accent` | `#FF858B` | `#F1F1F1` | `#222222` |
| `accent_fill` | `#C02F36` | `#DEDEDE` | `#313131` |
| `on_accent` | `#FFFFFF` | `#111111` | `#FFFFFF` |
| `action_hover` | `#D5373E` | `#FFFFFF` | `#131313` |
| `danger` | `#FF858B` | `#FFFFFF` | `#111111` |
| `status` | `#B0B0B0` | `#B7B7B7` | `#525252` |
| `tree_selected` | `#352124` | `#343434` | `#DCDCDC` |
| `tab_strip` | `#111111` | `#181818` | `#EEEEEE` |
| `tab_active` | `#222222` | `#2E2E2E` | `#FFFFFF` |
| `tab_indicator` | `#C02F36` | `#DCDCDC` | `#333333` |
| `popup` | `#222222` | `#292929` | `#FFFFFF` |
| `popup_border` | `#494949` | `#525252` | `#B7B7B7` |
| `tooltip` | `#262626` | `#303030` | `#FFFFFF` |
| `scrim_rgba` | `#00000068` | `#00000070` | `#00000024` |
| `result` | `#382427` | `#3D3D3D` | `#DADADA` |
| `caret` | `#FFFFFF` | `#FFFFFF` | `#101010` |
| `selection_rgba` | `#C83E4866` | `#FFFFFF36` | `#00000030` |
| `line_rgba` | `#FFFFFF09` | `#FFFFFF0A` | `#00000009` |
| `placeholder` | `#969696` | `#9B9B9B` | `#666666` |
| `find_rgba` | `#E7B24D38` | `#FFFFFF26` | `#00000021` |
| `find_active` | `#784E19` | `#616161` | `#B2B2B2` |
| `jump_rgba` | `#FF737440` | `#FFFFFF30` | `#00000028` |
| `jump_active` | `#773138` | `#626262` | `#BCBCBC` |
| `marker` | `#919191` | `#A0A0A0` | `#696969` |
| `heading` | `#F5F5F5` | `#FFFFFF` | `#101010` |
| `link` | `#FF898E` | `#FAFAFA` | `#131313` |
| `code` | `#F3B5A1` | `#F2F2F2` | `#242424` |
| `code_bg_rgba` | `#FFFFFF10` | `#FFFFFF10` | `#0000000E` |
| `tag` | `#E3B7BA` | `#D8D8D8` | `#303030` |
| `quote` | `#B1B1B1` | `#BCBCBC` | `#545454` |
| `rule` | `#494949` | `#545454` | `#B5B5B5` |
| `mark_rgba` | `#FFCC553D` | `#FFFFFF33` | `#00000030` |
| `alert_note` | `#95C6EE` | `#DCDCDC` | `#343434` |
| `alert_tip` | `#9ACCAE` | `#DCDCDC` | `#343434` |
| `alert_important` | `#C9B2EF` | `#FFFFFF` | `#111111` |
| `alert_warning` | `#EBBF75` | `#FFFFFF` | `#1F1F1F` |
| `alert_caution` | `#FF878C` | `#FFFFFF` | `#111111` |
| `grid` | `#575757` | `#606060` | `#AEAEAE` |
| `grid_shade_rgba` | `#FFFFFF0F` | `#FFFFFF10` | `#0000000C` |
| `cell_outline` | `#D15D63` | `#D6D6D6` | `#393939` |
| `scroll_thumb` | `#898989` | `#909090` | `#797979` |
| `media_grip` | `#FF8187` | `#F0F0F0` | `#303030` |

## Stage 1 visual review

[Open the nine-page comparison](evidence/s51/visual-review.pdf) · [Native Graphite frame](evidence/s51/graphite-note.png) · [Validation and limitations](s5-visual-validation.md)

The [desktop capture](https://github.com/nxway/nxmd/actions/runs/48976072738) used the same two tabs, fixture image and Markdown bytes for the published alpha and the three candidate palettes. Captures used Win32 window bounds at 96 DPI, with desktop margins clipped in the PDF. The comparison uses the unmodified executable in each case. The ridge illustration is a generated test attachment.

![Graphite with local image, responsive table, list, link and heading](evidence/s51/graphite-note.png)

### Review notes

- The shared 1014 × 710 scene keeps the document heading, image and table in the same positions. In Graphite, a slim red edge and tinted fill identify the open row. The visible header, image, table and list in the 700 × 710 view retain their order as the image shrinks and table cells wrap.
- Dark separates selection from the background by luminance. On Bright, the light rail and gray selected row keep saturation out of the text area. Neutral links are subtler than in Graphite. Review their discoverability, especially on Bright. The initial capture showed a raised status square. The [status refinement](evidence/s51/status/status-review.pdf) centers it in the label row and preserves its fixed 6 × 6 logical pixel size. The Windows caption is light across all three themes on this runner.
- Contrast ratios below use WCAG relative luminance of the base token pairs. Unit tests cover 13 pairs per palette at 4.5:1 or better. Translucent overlaps, custom Markdown colors, rasterization, visual acuity and individual displays can change perceived contrast.

| Foreground / background | Graphite | Dark | Bright |
|---|---:|---:|---:|
| Body / canvas | 13.33 | 13.18 | 14.87 |
| Muted / Explorer | 7.40 | 7.73 | 6.04 |
| Link / canvas | 7.87 | 15.61 | 17.80 |
| Primary action / hovered fill | 4.72 | 18.88 | 18.58 |
| Text / active Find | 5.38 | 5.01 | 7.32 |
| Text / active navigation | 6.84 | 4.93 | 8.17 |

The owner approved the overall visual direction, palettes, branding and interface geometry. The original nine-page comparison predates the status refinement. The native screenshots and simulated scale tests do not establish physical display, high-DPI taskbar or personal visual approval.
