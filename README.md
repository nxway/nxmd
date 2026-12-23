<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/nxmd-dark.svg">
    <img alt="NXMD" width="300" src="assets/brand/nxmd-light.svg">
  </picture>
</p>

<h3 align="center">Your notes. Your files. Your machine.</h3>

<p align="center">
  A lightweight, fully portable Markdown editor for Windows, built with Rust.<br>
  <strong>No installation. No accounts. No cloud.</strong>
</p>

<p align="center">
  <a href="https://github.com/nxway/nxmd/releases/download/v0.5.0-beta/nxmd-0.5-beta-windows-x64.zip"><strong>Download 0.5 Beta for Windows x64 · ZIP · 7.47 MiB</strong></a><br>
  <a href="https://github.com/nxway/nxmd/releases/tag/v0.5.0-beta">Release notes and checksums</a> ·
  <a href="docs/windows-install.md">Install or upgrade</a> · <a href="docs/beta/gallery.md">See it in action</a>
</p>

![NXMD in Graphite with an open field journal, local illustration and task list](docs/beta/hero.png)

Open a folder of Markdown files and start writing. Live Preview formats the note as you work. Move into a link or select the start of a quote to see the Markdown behind it. Your files stay readable in any text editor.

## Inside NXMD

| Tools | What you can do |
| --- | --- |
| **Write** | Style text inline, check off tasks and edit headings, lists, quotes and code blocks. Drag paragraphs into place or use the keyboard. Undo and redo edits. |
| **Work with tables** | Edit cells directly, drag a divider to resize or open the row and column controls. |
| **Organize** | Create notes and folders, reorder tabs and reopen recent vaults. Resume saved work with your tabs, sidebar and expanded folders. |
| **Navigate** | Jump to a file with Quick Open. Find text in one note or search your vault. Follow Markdown links and wiki links, then go back. |
| **Illustrate** | Paste an image, choose an attachment folder, embed a local file or open the viewer. Animated GIF and WebP files play within the [media limits](docs/images.md). |
| **Customize** | Pick Graphite, Dark or Bright, or edit all 61 Custom colors. Exchange themes as JSON. Choose a local font and adjust line height, spacing, padding and reading width. |

[![Editing a note in Live Preview](docs/beta/writing.gif)](docs/beta/gallery.md)

[Watch the short demos](docs/beta/gallery.md) · [Editing guide](docs/s6.md) · [Personalize NXMD](docs/s5-settings.md)

## Fully portable

Take your editor with you. Extract the complete ZIP to a writable folder on your desktop, an external drive or a USB stick. NXMD keeps preferences, your custom theme, workspace and recovery drafts in `data` alongside `nxmd.exe`. Close the app before moving the folder or ejecting a drive.

Your vault is an independent folder of ordinary Markdown files and attachments. Back it up separately. If a drive letter or path changes, open the folder again with **Ctrl+O**. You can edit offline without a subscription. Windows and its dialogs may keep their own history.

## Lightweight and efficient

The Windows x64 download is **7.47 MiB**. Local edits store reversible changes for Undo. NXMD watches your vault for changes and checks open files for conflicts. Large rewrites, many open notes and animated images can use more resources. [How we measured](docs/beta/checks.md)

## Getting started

1. From the [NXMD 0.5 Beta release](https://github.com/nxway/nxmd/releases/tag/v0.5.0-beta), download `nxmd-0.5-beta-windows-x64.zip` and `SHA256SUMS.txt`.
2. [Verify the checksums](docs/windows-install.md), extract the whole archive into a new writable folder and run `nxmd.exe`.
3. Press **Ctrl+O** and choose a folder. An empty folder works. Press **Ctrl+N** to create your first note.

### Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| Open a vault · New note · Save now | Ctrl+O · Ctrl+N · Ctrl+S |
| Quick Open · Find · Search vault | Ctrl+P · Ctrl+F · Ctrl+Shift+F |
| Follow a link · Back · Forward | Ctrl+Enter · Ctrl+Alt+Left · Ctrl+Alt+Right |
| Move a block · Open context actions | Alt+Up or Down · Shift+F10 |
| Next tab · Reopen a closed tab | Ctrl+Tab · Ctrl+Shift+T |
| Toggle sidebar · Settings | Ctrl+Shift+L · Ctrl+, |
| Review recovery drafts | Ctrl+Shift+R |

## System requirements

Windows 10 or 11 x64, a Direct3D-compatible graphics driver and writable storage with file locks and atomic renames. Some systems need the [Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist). No NXMD installer or Rust installation is needed.

**This beta is unsigned.** SmartScreen may warn about an unfamiliar application. Verify the source and hashes. If unsure, stop and follow your local security policy.

## Updating and backups

Coming from **v0.4.0-alpha**? Review pending drafts, close NXMD and back up your installation and vaults. Extract the beta into a separate folder. Copy your old `data` into the fresh folder **before first launch**. Keep the original installation.

New installations use workspace v5. Existing users can choose **Remember positions… → Upgrade workspace** in Explorer. Earlier versions cannot read an upgraded workspace. [Read the upgrade and rollback steps](docs/windows-install.md#upgrading-from-v040-alpha) before switching.

## Known beta limitations

- Local autosave and recovery checkpoints help protect changes. The last keystrokes may be missing after an interruption. If NXMD detects a conflict, keep both versions and compare them before replacing a file.
- Reading positions are approximate. Reflow, an external edit or an image loading can change where a note opens. Very long notes can be slow to reveal the end.
- A folder move can be refused if links or recovery records would be unsafe. NXMD does not rewrite links automatically.
- Windows graphics resource growth with repeated folder dialogs remains under investigation on one configuration. [Known issues](docs/backlog.md)

## Documentation and feedback

[Windows guide](docs/windows-install.md) · [Portable data and recovery](docs/portable.md) · [Beta notes](docs/beta-notes.md) · [Engineering index](docs/README.md) · [Roadmap](ROADMAP.md)

[Report a bug, suggest a feature or share a performance issue](https://github.com/nxway/nxmd/issues/new/choose). Include your Windows version and a small example made with disposable notes. Remove private text, file paths and personal information before posting.

## License

Open source under the [MIT License](LICENSE). See [third-party notices](THIRD_PARTY.md) for bundled components.
