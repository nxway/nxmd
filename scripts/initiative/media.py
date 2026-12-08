"""Positive prepared, decoded image control using the existing real image-drain and window code."""

import sys
from pathlib import Path

root = Path(sys.argv[1])
p = root / "src/ui/navigation_acceptance_tests.rs"
s = p.read_text()
p.write_text(
    s.replace("fn acceptance_drain_image(", "pub(super) fn acceptance_drain_image(")
)
p = root / "src/ui/navigation_tests.rs"
s = p.read_text()
a = '    std::fs::copy(std::env::var_os("NXMD_PROFILE_NOTE").unwrap(), &path).unwrap();'
assert s.count(a) == 1
s = s.replace(
    a,
    a
    + """
    if std::env::var_os("NXMD_READY_MEDIA").is_some(){
        std::fs::copy(lab.dir.path().join("vault/pic.png"),path.with_file_name("asset.png")).unwrap();
    }
""",
)
a = '    point("open-return");'
assert s.count(a) == 1
s = s.replace(
    a,
    a
    + """
    if std::env::var_os("NXMD_READY_MEDIA").is_some(){
        assert_eq!(acceptance::acceptance_drain_image(&lab,"left/A.md",cx),(4,4));
        draw(cx);point("asset-ready");
    }
""",
)
p.write_text(s)
p = root / "vendor/zorite-editor/src/element.rs"
s = p.read_text()
a = "            for i in 0..n {\n                let w=&self.wrapped[i];"
assert s.count(a) == 1
p.write_text(
    s.replace(
        a,
        """            let media=self.widgets.iter().filter(|w|matches!(w,Some(Block::Image(_)))).count();
            let chips=self.widgets.iter().filter(|w|matches!(w,Some(Block::Chip{..}))).count();
            crate::memdiag::line(format_args!("{{\\"images\\":{media},\\"chips\\":{chips}}}"));
"""
        + a,
    )
)
