"""Reproduce the Windows icon from the C1.1 trace with Inkscape. No build-time dependency."""
from pathlib import Path
import struct
import subprocess
from tempfile import TemporaryDirectory
import xml.etree.ElementTree as ET

brand = Path(__file__).resolve().parents[1] / "assets/brand"
mark = ET.parse(brand / "c11.svg").find("{http://www.w3.org/2000/svg}path")
sizes = (16, 24, 32, 48, 64, 256)
side = 96

# Optical cuts of C1.1 in device pixels. Each pair is the N and the upper
# left arm of the X. Snap the stem and its gap to whole pixels. Mirror one
# arm about both axes so widening the cut never shifts it into one half.
small = {
    16: ("M1 5H3V11H1Z M4 5L7 8L5.75 9.25L4 7.5Z", "M6 5H9L10 6V7.25H8.25Z"),
    24: ("M2 7H5V17H2Z M6 7L11.5 12.5L9.5 14.5L6 11Z", "M9 7H13L15 9V11.25H13.25Z"),
    32: ("M3 10H7V22H3Z M8 10L15 17L12.5 19.5L8 15Z", "M12 10H17L20 13V15.25H17.25Z"),
}


def symbol(size):
    if size not in small:
        return f'<path transform="translate(10 30.5)" d="{mark.attrib["d"]}"/>'
    stem, arm = small[size]
    # The vertical cut occupies column 10, 15 or 20. The horizontal cut
    # spans equal parts of the two center rows on each even-size canvas.
    axis = 5 * size // 8 + 0.5
    arms = "".join(
        f'<path transform="translate({x} {y}) scale({sx} {sy})" d="{arm}"/>'
        for x, sx in [(0, 1), (2 * axis, -1)]
        for y, sy in [(0, 1), (size, -1)]
    )
    return f'<g transform="scale({side/size})"><path d="{stem}"/>{arms}</g>'


header = struct.pack("<HHH", 0, 1, len(sizes))
images = bytearray()
with TemporaryDirectory() as tmp:
    for size in sizes:
        radius = 22 if size == 16 else 18  # leave all four exterior pixels clear
        plate = f'<rect width="96" height="96" rx="{radius}" fill="#191A1C"/>'
        src = Path(tmp) / 'icon.svg'
        src.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}" '
                       f'width="{size}" height="{size}">{plate}<g fill="{mark.attrib["fill"]}">'
                       f'{symbol(size)}</g></svg>')
        png = Path(tmp) / 'icon.png'
        subprocess.run(["inkscape", str(src), "-o", str(png)], check=True)
        data = png.read_bytes()
        assert struct.unpack_from('>II', data, 16) == (size, size)
        header += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32,
                              len(data), 6 + 16 * len(sizes) + len(images))
        images += data
(brand / 'nxmd.ico').write_bytes(header + images)
