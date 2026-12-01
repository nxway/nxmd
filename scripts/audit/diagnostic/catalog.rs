
#[test]
fn f4_watcher_storm_manifest() -> anyhow::Result<()> {
    use std::collections::BTreeSet;
    let lab=tempfile::tempdir()?;
    for i in 0..1000 {fs::write(lab.path().join(format!("{i:04}.md")),b"ordinary")?;}
    let cat=Catalog::new(Vault::open(lab.path())?);
    wait(&cat,|s|s.directories.get(Path::new("")).is_some_and(|r|r.len()==1000));
    for batch in 0..10 {
        let scratch=lab.path().join(format!("storm{batch}"));
        fs::create_dir(&scratch)?;
        for i in 0..667 {
            let a=scratch.join(format!("{i}.md"));let b=a.with_extension("tmp");
            fs::write(&a,b"transient")?;fs::rename(a,&b)?;fs::remove_file(b)?;
        }
        fs::remove_dir(&scratch)?;
        let marker=format!("marker-{batch}.md");
        fs::write(lab.path().join(&marker),b"keep")?;
        let expected:BTreeSet<_>=fs::read_dir(lab.path())?.map(|e|PathBuf::from(e.unwrap().file_name())).collect();
        let clock=Instant::now();
        cat.refresh();
        loop {
            let s=cat.snapshot();
            let actual:BTreeSet<_>=s.directories.get(Path::new("")).into_iter().flat_map(|r|r.iter().map(|e|e.path.clone())).collect();
            if s.directories.len()==1 && actual==expected {break;}
            assert!(clock.elapsed()<Duration::from_secs(30),"catalog failed to converge in 30s");
            std::thread::sleep(Duration::from_millis(20));
        }
        eprintln!("F4 published catalog matches filesystem batch={batch} entries={} acknowledgement_ms={}",expected.len(),clock.elapsed().as_millis());
        fs::remove_file(lab.path().join(marker))?;
    }
    Ok(())
}
