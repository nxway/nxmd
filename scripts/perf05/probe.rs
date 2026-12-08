// Injected in the editor test crate of both diagnostic binaries.
use super::*;
use gpui::AppContext as _;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

struct CountRequested;
static LIVE: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static COUNTED: CountRequested = CountRequested;
unsafe impl GlobalAlloc for CountRequested {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            LIVE.fetch_add(layout.size(), Ordering::Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, old: Layout, size: usize) -> *mut u8 {
        let out = unsafe { System.realloc(p, old, size) };
        if !out.is_null() {
            LIVE.fetch_add(size, Ordering::Relaxed);
            LIVE.fetch_sub(old.size(), Ordering::Relaxed);
        }
        out
    }
}

fn unhex(s: &str) -> String {
    let v = (0..s.len())
        .step_by(2)
        .map(|p| u8::from_str_radix(&s[p..p + 2], 16).unwrap())
        .collect();
    String::from_utf8(v).unwrap()
}

#[gpui::test]
fn perf05_sequence(cx: &mut gpui::TestAppContext) {
    let input = std::fs::read_to_string(std::env::var("PERF05_SEQUENCE").unwrap()).unwrap();
    let editor =
        cx.add_window(|w, cx| EditorState::new(w, cx).with_text("\u{feff}A\r\nאe\u{301}👩‍💻\n"));
    let (events, _subscription) = remediation_tests::count_durable_events(editor, cx);
    let initial = editor.update(cx, |e, _, _| e.content_gen).unwrap();
    for (i, line) in input.lines().enumerate() {
        let v: Vec<_> = line.split('\t').collect();
        let n = |i: usize| v[i].parse::<usize>().unwrap();
        let range = n(1)..n(2);
        let text = unhex(v[4]);
        editor
            .update(cx, |e, w, cx| {
                match v[0] {
                    "select" => {
                        e.set_cursor(range.start, cx);
                        e.set_selected_range(range.clone());
                        e.selection_reversed = n(3) != 0;
                    }
                    "mark" => e.replace_and_mark_text_in_range(None, &text, None, w, cx),
                    "cancel" => e.unmark_text(w, cx),
                    "commit" => e.replace_text_in_range(None, &text, w, cx),
                    "command" => e.replace_range(range.clone(), &text, cx),
                    "native" => {
                        let utf16 = e.range_to_utf16(&range);
                        e.replace_text_in_range(Some(utf16), &text, w, cx)
                    }
                    "undo" => e.undo(&Undo, w, cx),
                    "redo" => e.redo(&Redo, w, cx),
                    other => panic!("unknown {other}"),
                }
                assert_eq!(e.committed_text(), unhex(v[5]), "event {i} {}", v[0]);
                let display = unhex(v[6]);
                assert_eq!(e.text(), display, "display {i}");
                assert_eq!(
                    (&e.selected_range, e.selection_reversed),
                    (&(n(7)..n(8)), n(9) != 0),
                    "selection {i}"
                );
                let marked = (v[10] != "-1").then(|| n(10)..n(11));
                assert_eq!(e.marked_range, marked, "marked {i}");
                assert_eq!(
                    (e.undo_stack.len(), e.redo_stack.len()),
                    (n(12), n(13)),
                    "depths {i}"
                );
                let expected: Vec<_> = std::iter::once(0)
                    .chain(display.match_indices('\n').map(|(i, _)| i + 1))
                    .collect();
                assert_eq!(e.line_starts(), expected, "index {i}");
                assert_eq!(
                    e.content_gen - initial,
                    n(15) as u64,
                    "display generation {i}"
                );
            })
            .unwrap();
        assert_eq!(events.get(), n(14), "durable generation {i}");
    }
    println!("P5 sequence {}", input.lines().count());
}

fn sample(phase: &str, e: &EditorState) {
    let allocated = LIVE.load(Ordering::Relaxed);
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let anon_kib = status
        .lines()
        .find(|line| line.starts_with("RssAnon:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    println!(
        "P5 memory {phase} {} {} {} {} {allocated} {anon_kib}",
        e.undo_stack.len(),
        e.redo_stack.len(),
        e.content.capacity(),
        history_bytes(e)
    );
}

fn timings(action: &str, values: &[u128]) {
    println!("P5 timings {action} {values:?}");
}

#[gpui::test]
fn perf05_saturation(cx: &mut gpui::TestAppContext) {
    let initial = std::fs::read_to_string(std::env::var("PERF05_FIXTURE").unwrap()).unwrap();
    let view = cx.add_window(|w, cx| EditorState::new(w, cx));
    view.update(cx, |e, w, cx| {
        let mut mirror = initial.clone();
        let mut ops = Vec::with_capacity(256);
        let mut edits = Vec::with_capacity(256);
        let mut backwards = Vec::with_capacity(256);
        let mut forwards = Vec::with_capacity(256);
        e.set_text(initial.clone(), cx);
        sample("empty", e);
        for i in 0..256 {
            let at = (i * 1009 + 17) % (mirror.len() - 1);
            let take = i % 2;
            let old = mirror[at..at + take].to_owned();
            let put = if old == "~" { "." } else { "~" };
            let t = Instant::now();
            e.replace_range(at..at + take, put, cx);
            edits.push(t.elapsed().as_nanos());
            mirror.replace_range(at..at + take, put);
            ops.push((at, old, put));
            assert_eq!(e.committed_text(), mirror);
        }
        assert_eq!(e.undo_stack.len(), 256);
        sample("saturated", e);
        for (at, old, put) in ops.iter().rev() {
            let t = Instant::now();
            e.undo(&Undo, w, cx);
            backwards.push(t.elapsed().as_nanos());
            mirror.replace_range(*at..*at + put.len(), old);
            assert_eq!(e.committed_text(), mirror);
        }
        assert_eq!(e.committed_text(), initial);
        assert_eq!(e.redo_stack.len(), 256);
        sample("all_redo", e);
        for (at, old, put) in &ops {
            let t = Instant::now();
            e.redo(&Redo, w, cx);
            forwards.push(t.elapsed().as_nanos());
            mirror.replace_range(*at..*at + old.len(), put);
            assert_eq!(e.committed_text(), mirror);
        }
        assert_eq!(e.undo_stack.len(), 256);
        sample("roundtrip", e);
        e.set_text("", cx);
        sample("reset", e);
        timings("edit", &edits);
        timings("undo", &backwards);
        timings("redo", &forwards);
    })
    .unwrap();
}

#[gpui::test]
fn perf05_large_replacement(cx: &mut gpui::TestAppContext) {
    let initial = std::fs::read_to_string(std::env::var("PERF05_FIXTURE").unwrap()).unwrap();
    let next = initial.replace('a', "X");
    assert_ne!(initial, next);
    let view = cx.add_window(|w, cx| EditorState::new(w, cx));
    view.update(cx, |e, w, cx| {
        e.set_text(initial.clone(), cx);
        let mut edits = vec![];
        let mut backwards = vec![];
        let mut forwards = vec![];
        for i in 0..26 {
            let t = Instant::now();
            e.replace_range(0..initial.len(), &next, cx);
            let edit = t.elapsed().as_nanos();
            assert_eq!(e.committed_text(), next);
            if i == 2 {
                sample("large", e);
            }
            let t = Instant::now();
            e.undo(&Undo, w, cx);
            let undo = t.elapsed().as_nanos();
            assert_eq!(e.committed_text(), initial);
            let t = Instant::now();
            e.redo(&Redo, w, cx);
            let redo = t.elapsed().as_nanos();
            assert_eq!(e.committed_text(), next);
            e.undo(&Undo, w, cx);
            assert_eq!(e.undo_stack.len(), 0);
            if i >= 2 {
                edits.push(edit);
                backwards.push(undo);
                forwards.push(redo);
            }
        }
        timings("replace", &edits);
        timings("undo_large", &backwards);
        timings("redo_large", &forwards);
    })
    .unwrap();
}

#[gpui::test]
fn perf05_multi_splice_command(cx: &mut gpui::TestAppContext) {
    let source = "\u{feff}<mark style=\"background:#ff0000\">界</mark>\r\n";
    let stripped = "\u{feff}界\r\n";
    let expected = "\u{feff}==界==\r\n";
    let editor = cx.add_window(|w, cx| EditorState::new(w, cx).with_text(source));
    let (events, _subscription) = remediation_tests::count_durable_events(editor, cx);
    let at = source.find('界').unwrap();
    editor
        .update(cx, |e, w, cx| {
            e.set_selected_range(at..at + 3);
            e.selection_reversed = true;
            e.highlight(&Highlight, w, cx);
            assert_eq!(e.text(), expected);
            assert_eq!(e.undo_stack.len(), 2);
        })
        .unwrap();
    assert_eq!(events.get(), 1);
    editor
        .update(cx, |e, w, cx| {
            e.undo(&Undo, w, cx);
            assert_eq!(e.text(), stripped);
            assert_eq!(e.selected_range, 6..6);
            e.undo(&Undo, w, cx);
            assert_eq!(e.text(), source);
            assert_eq!(e.selected_range, at + 3..at + 3);
            assert!(!e.selection_reversed);
            e.redo(&Redo, w, cx);
            assert_eq!(e.text(), stripped);
            e.redo(&Redo, w, cx);
            assert_eq!(e.text(), expected);
        })
        .unwrap();
    assert_eq!(events.get(), 5);
    println!(
        "P5 command one action, two intermediate states, five durable notifications including travel"
    );
}
