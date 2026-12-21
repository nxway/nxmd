# <img src="assets/brand/c11.svg" width="54" alt=""> NXMD

**Your notes. Your files. Your machine.**

Native Rust Markdown editor using GPUI and zorite-editor. Local Markdown files are the storage format. No browser UI, account or cloud service.

Open a folder of Markdown files as a vault. Edit in Live Preview, follow local links, search across notes and use Back and Forward to retrace your steps. Your files stay on your machine.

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

## Working with a vault

The vault argument is optional. NXMD otherwise opens the last published workspace. Resize the sidebar by dragging its divider. Close tabs with ×, middle-click or Ctrl+W. Right-click a Markdown file to move, rename, save a copy or delete it recoverably. These actions target the clicked file.

* Live Preview covers heading styles, inline emphasis/code, lists, tasks, quotes, rules, links and tables with caret-aware source reveal.
* Debounced autosave, explicit save, UTF-8 loading, source-text persistence, external-change conflict detection and close prevention on failed dirty saves.
* Recent vaults, tab paths, active tab and sidebar preferences are stored outside the vault. If workspace saving fails in v0.4, restart can reopen older tabs or a previous vault.
* Paste or import PNG, JPEG, GIF and WebP images. NXMD copies them beside the note under unused names such as `image-1.png`. Image links resolve relative to the note with a vault-root fallback. Open images read-only in Explorer. Press F5 to refresh the tree manually.
* Folder creation, sidebar toggle and safe tab closing.
* Moving or renaming a note never replaces another file. Deleting a note keeps a recovery copy in `.nxmd-trash`.

Crash recovery, conflict review, retained backups and separate-copy recovery are described in [Saving and recovery on Windows](docs/reliability.md).

See [image behavior, safety limits and validation](docs/images.md) for Obsidian block embeds, background loading, cache limits and watcher behavior.

## Alpha limitations

Back up the vault and portable folder before upgrading. Large notes with deep Undo history can use substantial memory. Leaving a vault during a very large directory scan can briefly stall input. Image paste inserts at the caret even with a selection. Animated GIF and WebP files show the first frame. Physical file drops, IME combinations, displays and graphics drivers have limited coverage.

## Building from main

Main includes changes after v0.4.0-alpha. Graphite is the default. Launch `nxmd.exe --theme=dark` or `nxmd.exe --theme=bright` to change the palette for one process. Main also retries [workspace publication](docs/reliability.md) and can [remember Explorer folders and saved-note carets](docs/portable.md#remembering-explorer-folders). These builds verify a moved note before updating its tab. See [Windows Move safety](docs/reliability.md#moving-a-note-on-windows). **Back up before opting in. Older builds cannot read the upgraded workspace.** Use **Ctrl+,** for [Settings](docs/s5-settings.md), including custom colors, typography and destinations for new image attachments. Automatic window placement remains separate. See [Sprint 6](docs/s6.md) for list editing, block and table actions, GIF and WebP playback, web links, tab reordering and guarded folder changes in the development build.

Install Rust stable with the `x86_64-pc-windows-msvc` toolchain, Visual Studio 2022 C++ Build Tools and Windows SDK. From this directory:

```powershell
cargo test --locked --no-default-features
cargo build --locked --release
.\target\release\nxmd.exe C:\Notes
```

Keep the executable and adjacent data together. See [local link rules](docs/s4-local-links.md), [engineering documentation](docs/README.md), [roadmap](ROADMAP.md) and [working instructions](AGENTS.md).
