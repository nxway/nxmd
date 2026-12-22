//! One wake-up for all visible animations. Loads and frame advances share
//! the workspace's serial decode slot and the same cache/atlas retirement.
use super::*;
use nxmd::images::animation::DisplayFrame;

impl Workspace {
    pub(super) fn arm_playback(&mut self, cx: &mut Context<Self>) {
        let due = self.images.borrow().deadline();
        let Some((deadline, id)) = due else {
            self.animation_wake = None;
            return;
        };
        if self.image_task.is_some() {
            return; // the worker completion will re-arm
        }
        let now = Instant::now();
        // An occluded player keeps its current frame and original due time.
        // Recheck with the existing single wake, only when a frame is due.
        // Never delay an exposed frame or submit work for a retired player.
        #[cfg(windows)]
        let deadline = if deadline <= now && self.coverage.covered() {
            now + Duration::from_millis(100)
        } else {
            deadline
        };
        if deadline > now {
            if self
                .animation_wake
                .as_ref()
                .is_none_or(|(t, _)| *t != deadline)
            {
                let task = cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(deadline.saturating_duration_since(Instant::now()))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.animation_wake = None;
                        this.arm_playback(cx);
                    });
                });
                self.animation_wake = Some((deadline, task));
            }
            return;
        }
        self.animation_wake = None;
        let Some(cursor) = self.images.borrow_mut().advance(id) else {
            return;
        };
        let job = cx.background_executor().spawn(async move { cursor.read() });
        self.image_task = Some(cx.spawn(async move |this, cx| {
            let frame = job.await;
            let _ = this.update(cx, |this, cx| {
                this.image_task = None;
                let failed = frame.is_err();
                if this.images.borrow_mut().publish(id, frame, Instant::now()) {
                    if failed {
                        this.status = this
                            .images
                            .borrow_mut()
                            .last_error
                            .take()
                            .unwrap_or_default();
                        log::warn!("{}", this.status);
                        cx.notify();
                    } else if let Some(editor) = this.tabs.get(this.active).and_then(Tab::editor) {
                        // Same canvas, no presentation or source revision change.
                        editor.update(cx, |_, cx| cx.notify());
                    } else {
                        cx.notify();
                    }
                }
                this.drop_retired_images(cx);
                this.arm_playback(cx);
            });
        }));
    }

    pub(super) fn drop_retired_images(&self, cx: &mut Context<Self>) {
        for image in self.images.borrow_mut().take_retired() {
            cx.drop_image(image, None);
        }
    }

    pub(super) fn load_image(path: &Path) -> anyhow::Result<DisplayFrame> {
        DisplayFrame::open(nxmd::images::read(path)?)
    }
}
