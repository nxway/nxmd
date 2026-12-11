from pathlib import Path
src=Path('scripts')
def once(s,old,new):
    assert s.count(old)==1,old
    return s.replace(old,new)
# Select the authorized original case. Retain the original widget assertions,
# per-side package checks, exact geometry comparison and frozen paired scorer.
orig=(src/'widget/score.py').read_text()
single=once(orig,"CASES=('peak-4096-plain','edit-100-plain','edit-dense','widget-decoded')","CASES=('widget-decoded',)")
lo=single.index("    values=r['launches']['peak-4096-plain']")
hi=single.index('    return r\n',lo)
(src/'widget/score-one.py').write_text(single[:lo]+single[hi:])
