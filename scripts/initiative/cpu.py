"""Measure thread CPU separately from wall clocks in the disposable Linux test backend."""

from pathlib import Path
import sys

d = Path(sys.argv[1]) / "vendor/zorite-editor/src"
p = d / "memdiag.rs"
s = p.read_text()
i = s.index("pub struct Clock(")
p.write_text(
    s[:i]
    + r"""
#[repr(C)]struct ThreadTime {seconds:std::ffi::c_long, nanos:std::ffi::c_long}
unsafe extern "C" {fn clock_gettime(id:i32, out:*mut ThreadTime)->i32;}
fn thread_ns()->u64{
    let mut t=ThreadTime{seconds:0,nanos:0};
    assert_eq!(unsafe{clock_gettime(3,&mut t)},0);
    t.seconds as u64*1_000_000_000+t.nanos as u64
}
pub struct Clock(&'static str,std::time::Instant,u64);
impl Clock{pub fn start(tag:&'static str)->Self{Self(tag,std::time::Instant::now(),thread_ns())}}
impl Drop for Clock{
    fn drop(&mut self){
        line(format_args!("{{\"span\":{:?},\"ns\":{},\"thread_cpu_ns\":{}}}",self.0,self.1.elapsed().as_nanos(),thread_ns()-self.2));
    }
}
"""
)
for path in [d / "lib.rs", d / "element.rs"]:
    s = path.read_text()
    import re

    s, n = re.subn(
        r'crate::memdiag::Clock\("([^"]+)",std::time::Instant::now\(\)\)',
        r'crate::memdiag::Clock::start("\1")',
        s,
    )
    assert n == 2
    path.write_text(s)
