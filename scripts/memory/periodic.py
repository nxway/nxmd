"""Add a bounded-lifetime sample thread to an already instrumented disposable checkout."""
from pathlib import Path
import sys
root=Path(sys.argv[1]).resolve()
assert root!=Path(__file__).resolve().parents[2] and (root/"vendor/zorite-editor/src/memdiag.rs").exists()
p=root/'src/main.rs';s=p.read_text();assert s.count('fn main() {')==1
p.write_text(s.replace('fn main() {','''fn main() {
    if std::env::var_os("NXMD_HEAP_TRACE").is_some(){
        std::thread::spawn(||for _ in 0..3600{
            zorite_editor::memdiag::stamp("periodic");
            std::thread::sleep(std::time::Duration::from_millis(100));
        });
    }''',1))
