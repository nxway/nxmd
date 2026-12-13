"""Emit the same strengthened patch for both detached builds."""
from pathlib import Path
from sys import stdout

original = Path(__file__).resolve().parents[1] / "s52-ia/settings-acceptance.patch"
text = original.read_text()
needle, = [line for line in text.splitlines() if "workspace closed with Bright preview" in line]
check = '+            assert_eq!(actual, theme::GRAPHITE, "workspace preview survived its owner");'
text = text.replace(needle, needle+"\n"+check)
text = text.replace("index d2a3138..45c1847", "index d2a3138..fd5248f")
stdout.write(text.replace("+418,905", "+418,906"))
