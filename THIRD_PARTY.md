# Third-party notices

The editor is provided by zorite-editor (MIT), copyright 2026 Will Lehnertz.
The initial SyntaxStyle palette in src/theme.rs is adapted from its MIT-licensed demo:
https://github.com/packetThrower/zorite

MIT License

Copyright (c) 2026 Will Lehnertz

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

Native filesystem notifications use notify 8.2.2 (CC0-1.0):
https://github.com/notify-rs/notify
https://creativecommons.org/publicdomain/zero/1.0/legalcode

GPUI and the gpui-pre 0.3.12 Windows backend use Apache-2.0. The Windows
distribution includes the complete license in LICENSE-APACHE-2.0.txt and the
GPUI crates’ own license files in DEPENDENCY-NOTICES.txt.
https://github.com/zed-industries/zed/tree/main/crates/gpui

DEPENDENCY-NOTICES.txt indexes the locked Windows dependencies and their
redistribution texts. EMBEDDED-NOTICES.txt contains additional source-file
attributions and notices for embedded components. This software is based in
part on the work of the Independent JPEG Group. RUST-STANDARD-LIBRARY.html is supplied by the compiler
used to build the executable. The packaging step collects both.

Supplementary texts for crates whose archives omit their license files come
from the Taffy 0.15.1 source revision, the original SeaHash project, and the
Boost Software License 1.0 used by clipboard-win and error-code.

- https://github.com/DioxusLabs/taffy/blob/0064bd54cbe38bf1d8bcd6ec6ab0704d45fb048a/LICENSE
- https://github.com/redox-os/tfs/blob/master/LICENSE
- https://www.boost.org/LICENSE_1_0.txt

## Foundation distribution

nxmd's MIT license covers the application and its eleven repository SVG icons.
System fonts, Windows DLLs, the VC++ Redistributable and Microsoft development
tools are supplied separately. The ZIP contains one native executable. Compiled
Rust code, Rust standard-library code and Windows backend shaders are included
in it. The runtime import list and the locked Windows dependency tree ship with
the package.

nxmd also ships a local Apache-2.0 patch to gpui-pre 0.3.12. In
`src/text_system.rs`, nxmd changed the initial capacity of the per-line
decoration vector. Its source archive, checksum and update procedure are
recorded in [the patch notes](https://github.com/nxway/nxmd/blob/performance/gpui-decoration-capacity/docs/gpui-decoration-capacity.md).

The local gpui-pre-windows 0.3.12 fork carries Zed Industries' Apache-2.0
license. nxmd changed dialog.rs, gpui_windows.rs, platform.rs and window.rs,
and added picker.rs. Those changes cover keyboard ordering, OLE drop-target
retirement, persistent picker apartments and Open Vault's shell-history option.
The editor fork retains the MIT license for its source and palette. nxmd's
editor changes cover source preservation, committed edits, published layout,
navigation and responsive tables.

The build collects notices for the default Windows x64 application's Cargo
normal dependency graph, including transitive packages and procedural macros.
The index lists each package and version, its declared license expression and
the included texts. For dual-licensed crates that omit their texts and offer
Apache-2.0 as an alternative, the distribution includes Apache-2.0. Unicode
data notices accompany crates whose terms require them. The embedded notices
also cover the Microsoft Terminal shader adaptation and image codecs.
