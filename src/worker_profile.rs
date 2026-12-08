//! Single-thread phase totals for the PERF-06B diagnostic worker.
use std::{cell::RefCell, time::Instant};

thread_local! {
    static TOTALS: RefCell<Option<[u128; 4]>> = const { RefCell::new(None) };
}
pub fn reset() {
    TOTALS.with(|v| *v.borrow_mut() = Some([0; 4]));
}
pub fn finish() -> [u128; 4] {
    TOTALS.with(|v| v.borrow_mut().take().unwrap())
}
pub fn time<R>(phase: usize, work: impl FnOnce() -> R) -> R {
    let start = TOTALS.with(|v| v.borrow().is_some()).then(Instant::now);
    let result = work();
    if let Some(start) = start {
        TOTALS.with(|v| v.borrow_mut().as_mut().unwrap()[phase] += start.elapsed().as_nanos());
    }
    result
}
