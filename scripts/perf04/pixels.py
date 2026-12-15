"""Measure the 1-pixel-wide foreground caret over the final 81-dot row in exact-package frame captures."""
import json
import sys
from pathlib import Path
from PIL import Image

def measure(folder):
    observed = json.loads((folder / "observed.json").read_text(encoding="utf-8-sig"))
    assert observed["dpi"] == 96 and observed["client"] == [780, 360]
    x0, y0 = observed["origin"]
    viewport = [259, 82, 780, 332]
    result = {}
    pictures = ["direct-end.png", "history-end.png"]
    timed = (folder / "direct-17s.png").exists()
    if timed:
        pictures.extend(["direct-10s.png", "direct-17s.png", "after-left.png", "after-right.png"])
        view = (x0 + viewport[0], y0 + viewport[1], x0 + viewport[2], y0 + viewport[3])
        crops = [Image.open(folder / name).convert("RGB").crop(view).tobytes()
                 for name in ["direct-end.png", "direct-10s.png", "direct-17s.png"]]
        assert crops[0] == crops[1] == crops[2], "Keyboard paint changed within the observed period"
    for filename in pictures:
        rgb = Image.open(folder / filename).convert("RGB")
        candidates = []
        # The final line consists solely of periods. Compare the solid vertical
        # caret with the short punctuation glyphs using the application text color.
        for x in range(x0 + 300, x0 + viewport[2] - 25):
            run_start = None
            for y in range(y0 + 240, y0 + viewport[3] + 1):
                inside = rgb.getpixel((x, y)) == (220, 228, 221)
                if inside and run_start is None:
                    run_start = y
                if not inside and run_start is not None:
                    if y - run_start >= 20:
                        candidates.append((x - x0, run_start - y0, x + 1 - x0, y - y0))
                    run_start = None
        if filename.startswith("direct-") and not candidates:
            # This supplementary frame was recorded on a fixed timer. Preserve a missing paint.
            result[filename] = None
            continue
        assert len(candidates) == 1, (folder, filename, candidates)
        rect = candidates[0]
        assert rect[3] - rect[1] in (25, 26, 27)
        assert viewport[0] <= rect[0] <= rect[2] <= viewport[2] and viewport[1] <= rect[1] < rect[3] <= viewport[3]
        result[filename] = rect
    return dict(observed=observed, viewport=viewport, clientPixelBounds=result)

if __name__ == "__main__":
    print(json.dumps({Path(p).name:measure(Path(p)) for p in sys.argv[1:]}, indent=2))
