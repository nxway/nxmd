"""Private second ablation: pre-size the existing ten per-row vectors, keeping every element."""
import sys
from pathlib import Path
r=Path(sys.argv[1]).resolve();assert r!=Path(__file__).resolve().parents[2] and (r/'private-gpui').exists()
p=r/'vendor/zorite-editor/src/element.rs';s=p.read_text()
needle='let mut out = ShapedDoc::default();';assert s.count(needle)==1
names='wrapped heights widgets backgrounds tables maps marks inline_maths wrap_rows rtl_rows'.split()
code='\n    if std::env::var_os("NXMD_EXPERIMENT_EXACT_ROWS").is_some(){let _owner=crate::memdiag::scope(6); let n=editor.line_starts().len();'
p.write_text(s.replace(needle,needle+code+''.join(f'out.{name}.reserve_exact(n);' for name in names)+'}\n'))
