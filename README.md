# nxmd

Native Rust Markdown editor using GPUI and zorite-editor. Local Markdown files are the storage format. No browser UI, account or cloud service.

See the [project roadmap](ROADMAP.md) for the active milestone, acceptance gates and backlog.

## Windows build

Install Rust stable with the `x86_64-pc-windows-msvc` toolchain, Visual Studio 2022 C++ Build Tools and Windows SDK. From this directory:

```powershell
cargo test --locked --no-default-features
cargo build --locked --release
.\target\release\nxmd.exe C:\Notes
```

Extract the executable into a writable folder. nxmd keeps sessions, recovery and logs in `data/` beside it. Close nxmd and move the whole folder to relocate the application. Existing Windows users can explicitly import their legacy profile before first launch. [Portable storage, migration and rollback](docs/portable.md)

The vault argument is optional; the previous session is restored otherwise. Ctrl+O opens a directory, Ctrl+N creates a note, Ctrl+S saves. Ctrl+W closes a tab; Ctrl+Shift+L toggles the sidebar. Standard editing shortcuts are supplied by zorite-editor. Right-click a Markdown file for rename/move, save as copy or recoverable deletion; these actions target the clicked file. Close tabs with their × button, middle-click or Ctrl+W. Drag the explorer divider to resize it; width and visibility are restored with the session. Save-as-copy refuses to overwrite existing files.

## Implemented integration

* Charcoal/sage native GPUI shell, embedded vector icons, compact virtualized explorer, Unicode-aware natural sorting (folders first), tooltips and horizontally scrollable tabs.
* Reused live Markdown editor: heading styles, inline emphasis/code, lists, tasks, quotes, rules, links and tables with caret-aware source reveal. Windows smoke coverage includes typing, selection, undo/redo and source preservation.
* Debounced autosave, explicit save, UTF-8 loading, source-text persistence, external-change conflict detection and close prevention on failed dirty saves.
* Recent vault history and tab paths persisted outside the vault; previous vault/tabs restore.
* Local image provider, PNG/JPEG/GIF/WebP import, image-clipboard handler and file-drop handler. Images are copied to `attachments`; names use exclusive creation. GIF/WebP rendering currently decodes the first frame. Path resolution supports note-relative paths and vault-root fallback. Supported image files also appear in the explorer and open in read-only image tabs. Native vault watching refreshes the tree automatically; F5 forces a refresh.
* Folder creation, sidebar toggle and safe tab closing.
* Non-overwriting note move/rename; note deletion retains a recovery copy in `.nxmd-trash`.

Crash recovery, conflict review, retained backups and separate-copy recovery are described in [Saving and recovery on Windows](docs/reliability.md).

See [image behavior, safety limits and validation](docs/images.md) for Obsidian block embeds, background loading, cache limits and watcher behavior.

## Still incomplete

Comprehensive IME and clipboard testing; folder rename/move/delete controls; tab reordering; recent-vault picker; settings UI and configurable attachments location; follow-link actions; virtualized large-document rendering. Image paste inserts at the caret rather than replacing a selection. Basic external-file-drop semantics need native OS testing.

This is an initial implementation, not a completed production release. See [foundation and safety decisions](docs/architecture.md). The Windows workflow records comparable process measurements; methodology and limitations are in the validation record.

## Tests

```sh
cargo test --locked --no-default-features
cargo check --locked
```

Core tests exercise byte preservation, external-conflict refusal, containment, collisions and relative image paths. They do not establish end-to-end editor correctness. Windows CI builds the locked release, audits PE dependencies, publishes the executable, and drives the real window through native-dialog, context-menu, tab, conflict and panic-log checks. See the observed run links in the validation record.

See [measured validation and remaining Windows acceptance](docs/validation.md).
