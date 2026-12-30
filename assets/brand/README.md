# NXMD · C1.1

![C1.1](c11.svg)

**Your notes. Your files. Your machine.**

This is a hand reconstruction of the owner-supplied C1.1 raster reference for S5.1. No original vector accompanied it. The large top mark is the geometry reference. The desktop and taskbar examples inform only the container and small-size treatment. The reference's lowercase sample lettering is superseded by **NXMD**. The C1.1 identifier is a design reference and never appears in the application title.

## Comparison

The supplied 336 × 756 image was inspected at its displayed scale. Coordinates below are approximate edge readings in that image. Subtract the top left at about (101, 12.5) to compare with the SVG. The guide lines in the [size proof](../../docs/evidence/s51/icon-proof.png) mark the outer bounds, stem gap and central cuts. This is a geometric comparison to a raster with antialiased edges, without any claim to an exact original vector or identical subpixels.

| Landmark | Reference, px | Reconstructed master, SVG units |
|---|---|---|
| Outer bounds | x 101–177, y 12.5–47.5 | 0–76 × 0–35 |
| Left stem and next edge | x 101–113, 115 | x 0–12, 14 |
| Descending diagonal, outer tip and return | (136, 33.5), (129, 40.5) | (35, 21), (28, 28) |
| X left and right shoulders | x 129–143, 163–177 | x 28–42, 62–76 |
| Central vertical cut | x 152–154 | x 51–53 |
| Central horizontal cut | y 29–31 | y 16.5–18.5 |

The six closed polygons use solid #C02F36. The empty channels are transparent. The window and welcome surfaces preserve the 76:35 aspect ratio and use the same red even on neutral presets. Keep the executable name and storage identifier lowercase.

## Public lettering

Use the uppercase horizontal lockup for [light backgrounds](nxmd-light.svg) or [dark backgrounds](nxmd-dark.svg). Both use the C1.1 mark and outlined letters without external fonts. The adjacent PNGs are for surfaces without SVG support.

## Production resources

- [c11.svg](c11.svg) is the source. The program embeds it directly. The transparent mark is also suitable for a repository header.
- [nxmd.ico](nxmd.ico) contains six independent PNG frames on graphite rounded tiles with transparent exterior corners. At 48, 64 and 256 px the master has a 10-unit horizontal inset in a 96-unit square. At 16, 24 and 32 px the generator uses pixel-aligned versions of C1.1 with 2, 3 and 4 px stems respectively. A one-pixel gap separates the stem from the diagonal. Reflecting one arm around both axes keeps the central cuts and all four arms of the X balanced. The tile is an icon treatment only.
- Regenerate from the repository root with Python 3 and Inkscape 1.4 using `python scripts/brand-icons.py`. Review the three small outlines alongside the master if editing the path. Run `cargo test --locked --bin nxmd windows_icon_contains_every_target_size` to check the embedded frames. Commit the ICO so the regular build does not depend on these tools.
- On x64 MSVC desktop builds, [build.rs](../../build.rs) uses Windows SDK rc.exe and [app.rc](app.rc). The pinned Windows backend requests resource group 1 and registers the resulting HICON on the native window class. The shell selects frames for its own surfaces and may cache old icon associations. Windows version strings track Cargo metadata.

At 100% the 16 px mark reads primarily as a silhouette. This is the most sensitive size for contrast and resampling. The inner breaks are clearer at 24 and 32 px. Inspect at native scale as well as magnified. Physical taskbar and high-DPI visual comfort require a separate desktop review.
