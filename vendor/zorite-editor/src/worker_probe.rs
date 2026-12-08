//! Diagnostics for the isolated PERF-06 experiment.
use std::{sync::OnceLock, time::Instant};

pub(crate) fn mode() -> &'static str {
    static MODE: OnceLock<String> = OnceLock::new();
    MODE.get_or_init(|| std::env::var("NXMD_WORKER_MODE").unwrap_or_default())
}

fn phases() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("NXMD_WORKER_PHASES").is_some())
}

pub(crate) fn event(kind: &str, rev: u64, value: usize) {
    if phases() {
        println!("phase {kind} {rev} {value}");
    }
}

pub(crate) struct Timer(&'static str, u64, Option<Instant>);

impl Timer {
    pub(crate) fn new(kind: &'static str, revision: u64) -> Self {
        Self(kind, revision, phases().then(Instant::now))
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        if let Some(start) = self.2 {
            println!("phase {} {} {}", self.0, self.1, start.elapsed().as_nanos());
        }
    }
}
