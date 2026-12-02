"""One bounded rendezvous in the disposable process. The production peek masks,
accelerator, TranslateMessage, dispatch and message ordering are unmodified."""
from pathlib import Path
import os
r=Path(os.environ['CARGO_HOME'])
assert r.name=='rs-private-registry'
p,=r.glob('registry/src/*/gpui-pre-windows-0.3.12/src/platform.rs')
s=p.read_text(encoding="utf-8")
a="        'tasks: loop {"
assert s.count(a)==1
s=s.replace(a,'''        if let Some(dir)=std::env::var_os("RS_GATE") {
            let dir=std::path::PathBuf::from(dir);
            if dir.join("armed").is_file() && std::fs::remove_file(dir.join("armed")).is_ok() {
                std::fs::write(dir.join("ready"),"ready").unwrap();
                rslog(format_args!("gate ready"));
                while !dir.join("sent").is_file() && start.elapsed()<std::time::Duration::from_secs(3) {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                rslog(format_args!("gate complete sent={} elapsed_us={}",dir.join("sent").exists(),start.elapsed().as_micros()));
            }
        }
'''+a)
a="                        if !self.translate_accelerator(msg) {"
assert s.count(a)==1
s=s.replace("let process_message = |msg: &_| {","let process_message = |msg: &MSG| {")
s=s.replace(a,'''                        if matches!(msg.message,0x100..=0x102) {
                            rslog(format_args!("filtered hwnd={:?} queue_ms={} msg={} key={}",msg.hwnd,msg.time,msg.message,msg.wParam.0));
                        }
'''+a)
p.write_text(s,encoding="utf-8")
# For the alignment control only, allow the driver to queue the two normal
# commands just after the real filtered loop translates the printable key.
s=p.read_text(encoding="utf-8")
a="                            _ = unsafe { TranslateMessage(msg) };"
assert s.count(a)==1
p.write_text(s.replace(a,a+'''
                            if msg.message==0x100 && msg.wParam.0==81 {
                                if let Some(dir)=std::env::var_os("RS_GATE") {
                                    let dir=std::path::PathBuf::from(dir);
                                    if dir.join("align").is_file() {
                                        rslog(format_args!("filtered translated q"));
                                        std::fs::write(dir.join("translated"),"q").unwrap();
                                        let wait=std::time::Instant::now();
                                        while !dir.join("commands").is_file() && wait.elapsed()<std::time::Duration::from_secs(3) {
                                            std::thread::sleep(std::time::Duration::from_millis(1));
                                        }
                                        rslog(format_args!("commands queued={}",dir.join("commands").is_file()));
                                    }
                                }
                            }'''),encoding='utf-8')
