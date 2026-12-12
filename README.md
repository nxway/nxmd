# <img src="assets/brand/c11.svg" width="54" alt=""> NXMD

**Your notes. Your files. Your machine.**

Native Rust Markdown editor using GPUI and zorite-editor. Local Markdown files are the storage format. No browser UI, account or cloud service.

See the [project roadmap](ROADMAP.md) for the active milestone, acceptance gates and backlog.

Development builds include [Settings and Custom colors](docs/s5-settings.md). Use the gear beside Back or press **Ctrl+,**. Graphite is the default. Choose Dark, Bright or Custom, then save to keep your choice. See the [design system and icon sources](docs/s5-visual-foundation.md). The published alpha predates these changes.

## v0.4.0-alpha portable prerelease

[Download for Windows x64](https://github.com/nxway/nxmd/releases/download/v0.4.0-alpha/nxmd-v0.4.0-alpha-windows-x64.zip) · [Release notes and checksums](https://github.com/nxway/nxmd/releases/tag/v0.4.0-alpha)

Extract the entire Windows x64 ZIP into a writable folder and run **nxmd.exe**. Press Ctrl+O to choose a local vault. Keep the executable and its adjacent `data` directory together. The unsigned alpha targets Windows 10/11 x64 desktops. The automated Windows environment is Server 2025 x64. See the runtime guide for the Microsoft VC++ x64 runtime requirement and verify the SHA-256 checksums before running. [What’s new and known limitations](docs/search-navigation-alpha.md) · [Runtime and verification](docs/windows-release.md) · [Upgrading an existing installation](docs/portable.md)

**v0.4.0-alpha limitation.** Portable footprint verification is deferred for this executable. The tracing tool failed qualification before the application workload, leaving complete file and registry write destinations unverified. [Validation details](docs/release04-validation.md)

| Shortcut | Action |
|---|---|
| Ctrl+O / Ctrl+N | Open a vault / create a note |
| Ctrl+Shift+F | Search Markdown contents in the active vault. Use the arrow keys and Enter to open a result. |
| Ctrl+F | Find in the active Markdown note. Enter advances, Shift+Enter goes back, and Escape closes Find. |
| Ctrl+Alt+Left / Ctrl+Alt+Right | Back / Forward through document locations |
| Ctrl+P | Quick Open a note or image by name or relative path |
| Ctrl+click / Ctrl+Enter | Follow a local Markdown link or wikilink under the pointer / caret |
| Ctrl+S / Ctrl+W | Save / close the active tab |
| Ctrl+Shift+R / F5 | Review recovery drafts / refresh the explorer |
| Ctrl+Shift+L | Show or hide the sidebar |
| Ctrl+A / Ctrl+C / Ctrl+X / Ctrl+V | Select all / copy / cut / paste |
| Ctrl+Z / Ctrl+Shift+Z or Ctrl+Y | Undo / redo |
| Ctrl+B / Ctrl+I / Ctrl+E | Bold / italic / inline code |
| Ctrl+Home / Ctrl+End | Move to the start / end of the document. Add Shift to select. |

Vault Search keeps focus in the query when you open a result. Click the note to edit it. Search runs locally without a persistent index. [Search limits](docs/s4-vault-search.md) · [Large-note memory measurements](docs/performance-program-report.md)

## Windows build

Install Rust stable with the `x86_64-pc-windows-msvc` toolchain, Visual Studio 2022 C++ Build Tools and Windows SDK. From this directory:

```powershell
cargo test --locked --no-default-features
cargo build --locked --release
.\target\release\nxmd.exe C:\Notes
```

Extract the executable into a writable folder. NXMD keeps sessions, recovery and logs in `data/` beside it. Close NXMD and move the whole folder to relocate the application. Existing Windows users can explicitly import their legacy profile before first launch. [Portable storage, migration and rollback](docs/portable.md)

The vault argument is optional; the previous session is restored otherwise. Ctrl+O opens a directory, Ctrl+N creates a note, Ctrl+S saves. Ctrl+W closes a tab; Ctrl+Shift+L toggles the sidebar. Standard editing shortcuts are supplied by zorite-editor. Right-click a Markdown file for rename/move, save as copy or recoverable deletion; these actions target the clicked file. Close tabs with their × button, middle-click or Ctrl+W. Drag the explorer divider to resize it; width and visibility are restored with the session. Save-as-copy refuses to overwrite existing files.

## Implemented integration

* Charcoal/sage native GPUI shell, embedded vector icons, compact virtualized explorer, Unicode-aware natural sorting (folders first), tooltips and horizontally scrollable tabs.
* Reused live Markdown editor: heading styles, inline emphasis/code, lists, tasks, quotes, rules, links and tables with caret-aware source reveal. Windows smoke coverage includes typing, selection, undo/redo and source preservation.
* Debounced autosave, explicit save, UTF-8 loading, source-text persistence, external-change conflict detection and close prevention on failed dirty saves.
* Recent vault history and tab paths persisted outside the vault; previous vault/tabs restore.
* Local image provider, PNG/JPEG/GIF/WebP import, image-clipboard handler and file-drop handler. Images are copied beside the receiving note under collision-safe names such as `image-1.png`. GIF/WebP rendering currently decodes the first frame. Path resolution supports note-relative paths and vault-root fallback. Supported image files also appear in the explorer and open in read-only image tabs. Native vault watching refreshes the tree automatically; F5 forces a refresh.
* Folder creation, sidebar toggle and safe tab closing.
* Non-overwriting note move/rename; note deletion retains a recovery copy in `.nxmd-trash`.

Crash recovery, conflict review, retained backups and separate-copy recovery are described in [Saving and recovery on Windows](docs/reliability.md).

See [image behavior, safety limits and validation](docs/images.md) for Obsidian block embeds, background loading, cache limits and watcher behavior.

## Still incomplete

Broader IME, clipboard and physical-display coverage; folder rename/move/delete controls; tab reordering; recent-vault picker; settings UI and configurable attachments location; virtualized large-document rendering. Image paste inserts at the caret rather than replacing a selection. Basic external-file-drop semantics need native OS testing.

Foundation engineering is accepted. The runtime audit received a **CONDITIONAL PASS** for the measured package and workloads. Physical testing of this update is deferred. See [foundation and safety decisions](docs/architecture.md). The Windows workflow records comparable process measurements; methodology and limitations are in the validation record.

## Tests

```sh
cargo test --locked --no-default-features
cargo check --locked
```

Core tests exercise byte preservation, external-conflict refusal, containment, collisions and relative image paths. They do not establish end-to-end editor correctness. Windows CI builds the locked release, audits PE dependencies, publishes the executable, and drives the real window through native-dialog, context-menu, tab, conflict and panic-log checks. See the observed run links in the validation record.

See [measured validation and remaining Windows acceptance](docs/validation.md).

[Local link rules](docs/s4-local-links.md) · [Previous Foundation notes](docs/foundation-alpha.md)
