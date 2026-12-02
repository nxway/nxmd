//! A picker STA belongs to the platform. Each slot runs one request at a time.
//! Slots grow only for overlapping owners and are joined before platform teardown.
use std::{
    cell::{Cell, RefCell},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{SyncSender, sync_channel},
    },
    thread::{self, JoinHandle},
};

use anyhow::{Result, anyhow, ensure};
use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::{HANDLE, WAIT_OBJECT_0},
    System::{
        Com::{COWAIT_DEFAULT, CoWaitForMultipleHandles},
        Threading::{CreateEventW, INFINITE, SetEvent},
    },
    UI::WindowsAndMessaging::*,
};

use crate::dialog::{Apartment, DialogOwner};

pub(crate) type Job = Box<dyn FnOnce(Result<()>) + Send>;

struct Worker {
    wake: Arc<OwnedHandle>,
    jobs: SyncSender<Job>,
    thread: JoinHandle<()>,
    busy: Rc<Cell<bool>>,
}

pub(crate) struct Reservation(Rc<Cell<bool>>);

impl Drop for Reservation {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

impl Worker {
    fn start(closed: Arc<AtomicBool>) -> Result<Self> {
        let handle = unsafe { CreateEventW(None, false, false, None)? };
        let wake = Arc::new(unsafe { OwnedHandle::from_raw_handle(handle.0) });
        let event = wake.clone();
        let (jobs, inbox) = sync_channel::<Job>(1);
        let thread = thread::Builder::new()
            .name("windows-file-picker".into())
            .spawn(move || {
                let apartment = Apartment::new();
                let handles = [HANDLE(event.as_raw_handle())];
                while !closed.load(Ordering::Acquire) {
                    let ready = unsafe {
                        MsgWaitForMultipleObjectsEx(
                            Some(&handles),
                            INFINITE,
                            QS_ALLINPUT,
                            MWMO_INPUTAVAILABLE,
                        )
                    };
                    if ready == WAIT_OBJECT_0 {
                        if let Ok(job) = inbox.try_recv() {
                            job(apartment.as_ref().map(|_| ()).map_err(|e| anyhow!("{e:#}")));
                            if apartment.is_err() {
                                break;
                            }
                        }
                    } else if ready.0 == WAIT_OBJECT_0.0 + 1 {
                        let mut msg = MSG::default();
                        if unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() } {
                            if msg.message == WM_QUIT {
                                break;
                            }
                            unsafe {
                                let _ = TranslateMessage(&msg);
                                DispatchMessageW(&msg);
                            }
                        }
                    } else {
                        log::error!(
                            "Picker STA wait failed: {:?}",
                            windows::core::Error::from_thread()
                        );
                        break;
                    }
                }
            })?;
        Ok(Self {
            wake,
            jobs,
            thread,
            busy: Rc::new(Cell::new(false)),
        })
    }

    fn wake(&self) -> windows::core::Result<()> {
        unsafe { SetEvent(HANDLE(self.wake.as_raw_handle())) }
    }
}

pub(crate) struct PickerWorkers {
    workers: RefCell<Vec<Worker>>,
    pub(crate) closed: Arc<AtomicBool>,
    // Ownerless pickers share a lane. Real windows retain independent modal lifetimes.
    pub(crate) unowned: Rc<DialogOwner>,
}

impl PickerWorkers {
    pub(crate) fn new() -> Rc<Self> {
        Rc::new(Self {
            workers: RefCell::default(),
            closed: Arc::default(),
            unowned: DialogOwner::new(Default::default()),
        })
    }

    pub(crate) fn submit(&self, job: Job) -> Result<Reservation> {
        ensure!(
            !self.closed.load(Ordering::Acquire),
            "picker service has closed"
        );
        let mut workers = self.workers.borrow_mut();
        workers.retain(|w| !w.thread.is_finished());
        let index = match workers.iter().position(|w| !w.busy.get()) {
            Some(index) => index,
            None => {
                workers.push(Worker::start(self.closed.clone())?);
                workers.len() - 1
            }
        };
        let worker = &workers[index];
        worker
            .jobs
            .try_send(job)
            .map_err(|_| anyhow!("picker STA unavailable"))?;
        worker.busy.set(true);
        let reservation = Reservation(worker.busy.clone());
        worker.wake()?;
        Ok(reservation)
    }

    pub(crate) fn shutdown(&self) {
        self.closed.store(true, Ordering::Release);
        let workers = self.workers.take();
        for worker in &workers {
            worker.wake().log_err();
        }
        // An exiting shell dialog can still synchronously call its HWND owner.
        // Wait inside the foreground STA's COM modal loop before joining.
        for worker in workers {
            let handle = HANDLE(worker.thread.as_raw_handle());
            unsafe { CoWaitForMultipleHandles(COWAIT_DEFAULT.0 as u32, INFINITE, &[handle]) }
                .log_err();
            if worker.thread.join().is_err() {
                log::error!("Picker STA panicked");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc::channel, time::Duration};
    use windows::Win32::System::Threading::GetCurrentThreadId;

    #[test]
    fn idle_apartment_is_reused_and_overlapping_reservations_are_independent() {
        let _foreground_sta = Apartment::new().unwrap();
        let pool = PickerWorkers::new();
        let (receipt, reads) = channel();
        let submit = || {
            let tx = receipt.clone();
            pool.submit(Box::new(move |ready| {
                ready.unwrap();
                tx.send(unsafe { GetCurrentThreadId() }).unwrap();
            }))
            .unwrap()
        };
        let first = submit();
        let first_tid = reads.recv_timeout(Duration::from_secs(5)).unwrap();
        let second = submit();
        assert_ne!(
            reads.recv_timeout(Duration::from_secs(5)).unwrap(),
            first_tid
        );
        drop(first);
        let reused = submit();
        assert_eq!(
            reads.recv_timeout(Duration::from_secs(5)).unwrap(),
            first_tid
        );
        assert_eq!(pool.workers.borrow().len(), 2);
        drop((second, reused));
        pool.shutdown();
        assert!(pool.workers.borrow().is_empty());
        assert!(
            pool.submit(Box::new(|_| panic!("ran after shutdown")))
                .is_err()
        );
    }
}
