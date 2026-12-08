#[gpui::test]
fn memory_owner_probe(cx: &mut TestAppContext) {
    use std::io::Write;
    use zorite_editor::memdiag as m;
    cx.update(|cx| {
        zorite_editor::bind_keys(cx);
        crate::ui::bind_workspace_keys(cx);
    });
    let lab = Fixture::new(cx);
    let path = lab.dir.path().join("vault/left/A.md");
    std::fs::copy(std::env::var_os("NXMD_PROFILE_NOTE").unwrap(), &path).unwrap();
    let hash = nxmd::recovery::fingerprint(&std::fs::read(&path).unwrap());
    let draw = |cx: &mut TestAppContext| {
        cx.update_window(lab.view.into(), |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap()
    };
    let point = |s: &str| {
        m::stamp(s);
        if let Ok(r) = std::fs::read_to_string("/proc/self/smaps_rollup") {
            let mut o = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(std::env::var("NXMD_PROC_TRACE").unwrap())
                .unwrap();
            writeln!(o, "{s}\n{r}").unwrap();
        }
    };
    draw(cx);
    point("neutral");
    let index = lab
        .view
        .update(cx, |s, w, cx| {
            s.navigate(s.document("left/A.md".into()), w, cx)
                .unwrap()
                .tab
        })
        .unwrap();
    point("open-return");
    draw(cx);
    point("draw-1");
    draw(cx);
    point("draw-2");
    draw(cx);
    point("settled");
    if std::env::var_os("NXMD_HEAP_EDIT").is_some() {
        lab.view
            .update(cx, |s, _, cx| {
                let editor = s.tabs[index].editor().unwrap().clone();
                editor.update(cx, |e, cx| e.replace_range(0..0, "x", cx));
            })
            .unwrap();
        draw(cx);
        point("edited");
        lab.view
            .update(cx, |s, _, cx| s.checkpoint_now(index, cx).unwrap())
            .unwrap();
        point("draft");
        lab.view
            .update(cx, |s, _, cx| assert!(s.save_tab(index, cx)))
            .unwrap();
        point("saved");
        cx.simulate_keystrokes(lab.view.into(), "ctrl-z");
        cx.run_until_parked();
        draw(cx);
        lab.view
            .update(cx, |s, _, cx| assert!(s.save_tab(index, cx)))
            .unwrap();
        point("undo");
    }
    lab.view
        .update(cx, |s, w, cx| s.close_index(index, w, cx))
        .unwrap();
    draw(cx);
    cx.run_until_parked();
    point("closed");
    assert_eq!(
        nxmd::recovery::fingerprint(&std::fs::read(path).unwrap()),
        hash
    );
    #[cfg(target_os = "linux")]
    {
        unsafe extern "C" {
            fn malloc_trim(pad: usize) -> i32;
        }
        unsafe {
            malloc_trim(0);
        }
        point("diagnostic-trim");
    }
}
