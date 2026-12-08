//! Disposable attribution build only. Payload accounting excludes the tag/header itself.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fs::File;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
pub const N: usize = 20;
pub const NAMES: [&str; N] = [
    "other",
    "open/read",
    "editor/source",
    "parse/regions",
    "line index",
    "shape pass",
    "row arrays",
    "runs/maps",
    "text shaping",
    "glyph Rc",
    "table projection",
    "table metrics",
    "grid blocks",
    "prepaint",
    "paint/publication",
    "undo payload",
    "mutate",
    "checkpoint/save",
    "clipboard",
    "find",
];
static LIVE: [AtomicUsize; N] = [const { AtomicUsize::new(0) }; N];
static GROSS: [AtomicUsize; N] = [const { AtomicUsize::new(0) }; N];
static COUNT: [AtomicUsize; N] = [const { AtomicUsize::new(0) }; N];
static TOTAL: AtomicUsize = AtomicUsize::new(0);
static HEADER: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static PEAK_VECTOR: Mutex<(usize, [usize; N])> = Mutex::new((0, [0; N]));
thread_local! {static OWNER:Cell<usize>=const{Cell::new(0)};}
pub struct Scope(usize);
pub fn scope(i: usize) -> Scope {
    Scope(OWNER.try_with(|v| v.replace(i)).unwrap_or(0))
}
impl Drop for Scope {
    fn drop(&mut self) {
        let _ = OWNER.try_with(|v| v.set(self.0));
    }
}
struct Alloc;
#[global_allocator]
static ALLOCATOR: Alloc = Alloc;
fn extended(l: Layout) -> Option<(Layout, usize)> {
    let off = l.align().max(size_of::<usize>());
    Some((
        Layout::from_size_align(
            l.size().checked_add(off)?,
            l.align().max(align_of::<usize>()),
        )
        .ok()?,
        off,
    ))
}
fn grow(i: usize, n: usize) {
    LIVE[i].fetch_add(n, Relaxed);
    GROSS[i].fetch_add(n, Relaxed);
    let total = TOTAL.fetch_add(n, Relaxed) + n;
    if total > PEAK.load(Relaxed) {
        PEAK.fetch_max(total, Relaxed);
        if let Ok(mut p) = PEAK_VECTOR.try_lock() {
            if total > p.0 + 256 * 1024 {
                *p = (total, std::array::from_fn(|i| LIVE[i].load(Relaxed)));
            }
        }
    }
}
unsafe impl GlobalAlloc for Alloc {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        unsafe {
            let Some((e, off)) = extended(l) else {
                return std::ptr::null_mut();
            };
            let p = System.alloc(e);
            if p.is_null() {
                return p;
            }
            let i = OWNER.try_with(Cell::get).unwrap_or(0);
            (p as *mut usize).write(i);
            COUNT[i].fetch_add(1, Relaxed);
            HEADER.fetch_add(off, Relaxed);
            grow(i, l.size());
            p.add(off)
        }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe {
            let (e, off) = extended(l).unwrap();
            let raw = p.sub(off);
            let i = (raw as *const usize).read();
            LIVE[i].fetch_sub(l.size(), Relaxed);
            COUNT[i].fetch_sub(1, Relaxed);
            TOTAL.fetch_sub(l.size(), Relaxed);
            HEADER.fetch_sub(off, Relaxed);
            System.dealloc(raw, e);
        }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        unsafe {
            let (e, off) = extended(l).unwrap();
            let Some(size) = n.checked_add(off) else {
                return std::ptr::null_mut();
            };
            let raw = p.sub(off);
            let i = (raw as *const usize).read();
            let q = System.realloc(raw, e, size);
            if q.is_null() {
                return q;
            }
            if n >= l.size() {
                grow(i, n - l.size())
            } else {
                let d = l.size() - n;
                LIVE[i].fetch_sub(d, Relaxed);
                TOTAL.fetch_sub(d, Relaxed);
            }
            q.add(off)
        }
    }
}
static OUTPUT: OnceLock<Option<Mutex<File>>> = OnceLock::new();
fn output() -> Option<&'static Mutex<File>> {
    OUTPUT
        .get_or_init(|| {
            std::env::var_os("NXMD_HEAP_TRACE").map(|p| Mutex::new(File::create_new(p).unwrap()))
        })
        .as_ref()
}
pub fn line(f: std::fmt::Arguments<'_>) {
    if let Some(lock) = output() {
        let mut w = lock.lock().unwrap();
        w.write_fmt(f).unwrap();
        w.write_all(b"\n").unwrap();
    }
}
pub fn stamp(stage: &str) {
    if output().is_none() {
        return;
    }
    let live: [usize; N] = std::array::from_fn(|i| LIVE[i].load(Relaxed));
    let gross: [usize; N] = std::array::from_fn(|i| GROSS[i].load(Relaxed));
    let counts: [usize; N] = std::array::from_fn(|i| COUNT[i].load(Relaxed));
    let (at, peakvec) = *PEAK_VECTOR.lock().unwrap();
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    line(format_args!(
        "{{\"ms\":{ms},\"stage\":{stage:?},\"total\":{},\"peak\":{},\"header\":{},\"live\":{live:?},\"gross\":{gross:?},\"objects\":{counts:?},\"peak_sample\":{at},\"peak_live\":{peakvec:?}}}",
        TOTAL.load(Relaxed),
        PEAK.load(Relaxed),
        HEADER.load(Relaxed)
    ));
}
pub struct End(pub &'static str);
impl Drop for End {
    fn drop(&mut self) {
        stamp(self.0);
    }
}
