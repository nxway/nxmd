"""Supplemental observer for the original strict EOF assertion. Retain original failed traces separately."""

from pathlib import Path
import sys

p = Path(sys.argv[1]) / "src/ui/navigation_tests.rs"
s = p.read_text()
a = "        for dest in [len,0,len,0,len,0] {"
s = s.replace(
    a,
    """        let sampled=std::env::var_os("NXMD_ANCHOR_SAMPLE").is_some();
        let locs=if sampled {
            lab.view.update(cx,|s,_,cx|{
                let editor=s.tabs[index].editor().unwrap().read(cx);let source=editor.text();
                let mut locs=vec![];
                for fraction in [2,3,4] {
                    let pos=source.as_bytes()[..len/fraction].iter().rposition(|b|*b==10).unwrap_or(0);
                    locs.push(pos+1);locs.push(0);
                }
                locs.extend([len,0]);locs
            }).unwrap()
        }else{vec![len,0,len,0,len,0]};
        for dest in locs {""",
)
a = "            assert_eq!(receipt.status(),JumpStatus::Visible);\n            let (caret,bounds)="
assert s.count(a) == 1
p.write_text(
    s.replace(
        a,
        """            if sampled {
                let info=lab.view.update(cx,|s,_,cx|{
                    let e=s.tabs[index].editor().unwrap().read(cx);
                    (e.cursor(),e.caret_screen_bounds(),s.document_scroll.offset())
                }).unwrap();
                m::line(format_args!("{{\\"target\\":{dest},\\"status\\":\\"{:?}\\",\\"caret\\":{},\\"geometry\\":\\"{:?}\\",\\"scroll\\":\\"{:?}\\",\\"observe_ns\\":{}}}",receipt.status(),info.0,info.1,info.2,at.elapsed().as_nanos()));
                if receipt.status()!=JumpStatus::Visible {continue}
            }
            assert_eq!(receipt.status(),JumpStatus::Visible);
            let (caret,bounds)=""",
    )
)
