// Linux diagnostic. Compare warmed whole-document actions with paired
// thread CPU and wall clocks. Build the editor crate at opt-level=2.
use super::*;
use std::time::Instant;

#[repr(C)]
struct Timespec {
    sec: i64,
    nsec: i64,
}
unsafe extern "C" {
    fn clock_gettime(id: i32, t: *mut Timespec) -> i32;
}
fn cpu_ns() -> u64 {
    let mut t = Timespec { sec: 0, nsec: 0 };
    assert_eq!(unsafe { clock_gettime(3, &mut t) }, 0); // Linux CLOCK_THREAD_CPUTIME_ID
    (t.sec as u64) * 1_000_000_000 + t.nsec as u64
}
fn duration(f: impl FnOnce()) -> (u64, u128) {
    let cpu = cpu_ns();
    let wall = Instant::now();
    f();
    (cpu_ns() - cpu, wall.elapsed().as_nanos())
}
#[gpui::test]
fn perf05_optimized_bulk(cx: &mut gpui::TestAppContext) {
    let initial = std::fs::read_to_string(std::env::var("PERF05_FIXTURE").unwrap()).unwrap();
    let next = initial.replace('a', "X");
    let view = cx.add_window(|w, cx| EditorState::new(w, cx));
    view.update(cx, |e, w, cx| {
        e.set_text(initial.clone(), cx);
        let mut data = Vec::with_capacity(24);
        for i in 0..26 {
            let edit = duration(|| e.replace_range(0..initial.len(), &next, cx));
            assert_eq!(e.committed_text(), next);
            let undo = duration(|| e.undo(&Undo, w, cx));
            assert_eq!(e.committed_text(), initial);
            let redo = duration(|| e.redo(&Redo, w, cx));
            assert_eq!(e.committed_text(), next);
            e.undo(&Undo, w, cx);
            if i >= 2 {
                data.push([edit, undo, redo]);
            }
        }
        for (i, row) in data.iter().enumerate() {
            println!(
                "P5 bulk {i} {} {} {} {} {} {}",
                row[0].0, row[0].1, row[1].0, row[1].1, row[2].0, row[2].1
            );
        }
    })
    .unwrap();
}
