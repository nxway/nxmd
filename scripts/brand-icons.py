"""Reproduce the Windows icon from the C1.1 trace with Inkscape. No build-time dependency."""
from pathlib import Path
import struct
import subprocess
from tempfile import TemporaryDirectory

brand = Path(__file__).resolve().parents[1] / "assets/brand"
mark = (brand / "c11.svg").read_text().split("<path", 1)[1].split("/>")[0]
sizes = (16, 24, 32, 48, 64, 256)
header = struct.pack("<HHH", 0, 1, len(sizes))
images = bytearray()
with TemporaryDirectory() as tmp:
    for size in sizes:
        # Keep the six islands optically separate at small sizes by snapping
        # the two central cuts and the stem gap to whole device pixels.
        shape = '<path' + mark + '/>'
        if size <= 32:
            gap = 96 / size
            shape = shape.replace('H12V35', f'H{14-gap}V35')
            shape = shape.replace('51', str(52-gap/2)).replace('53', str(52+gap/2))
            shape = shape.replace('16.5', str(17.5-gap)).replace('18.5', '17.5')
        # Render the same graphite tile directly at every device size.
        side = 96
        radius = 22 if size == 16 else 18  # leave all four exterior pixels clear
        plate = f'<rect width="96" height="96" rx="{radius}" fill="#191A1C"/>'
        src = Path(tmp) / 'icon.svg'
        src.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}" '
                       f'width="{size}" height="{size}">{plate}<g transform="translate('
                       f'{(side-76)/2} {(side-35)/2})">{shape}</g></svg>')
        png = Path(tmp) / 'icon.png'
        subprocess.run(["inkscape", str(src), "-o", str(png)], check=True)
        data = png.read_bytes()
        assert struct.unpack_from('>II', data, 16) == (size, size)
        header += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32,
                              len(data), 6 + 16 * len(sizes) + len(images))
        images += data
(brand / 'nxmd.ico').write_bytes(header + images)
