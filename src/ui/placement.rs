//! Only the root workspace subscribes. Position messages replace a sample,
//! never a Session. The normal publisher tick owns all delayed work.
use nxmd::config::Placement;

#[derive(Clone, Debug)]
struct Display {
    device: String,
    primary: bool,
    dpi: u32,
    // SCREEN coordinates. Work may be inset on the left or top.
    origin: (i32, i32),
    work: (i32, i32, i32, i32),
    min_track: (i32, i32),
}

fn scale(n: i64, to: u32, from: u32) -> i64 {
    let v = n * i64::from(to);
    (v + v.signum() * i64::from(from) / 2) / i64::from(from)
}

fn choose<'a>(screens: &'a [Display], name: &str) -> Option<&'a Display> {
    screens
        .iter()
        .find(|d| d.device == name)
        .or_else(|| screens.iter().find(|d| d.primary))
}

impl Display {
    // WINDOWPLACEMENT for a top-level non-tool window uses workspace
    // coordinates. The taskbar offset applies once, not once per restart.
    fn normal(&self, p: &Placement) -> (i32, i32, i32, i32) {
        let fit = |pos, length, origin: i32, start: i32, end: i32, min, floor| {
            let span = i64::from(end) - i64::from(start);
            let physical = |value: i32| scale(i64::from(value), self.dpi, 96);
            let length = physical(length)
                .max(physical(floor))
                .max(i64::from(min))
                .min(span);
            let offset = physical(pos).clamp(0, span - length);
            let left = i64::from(origin) + offset;
            (left as i32, (left + length) as i32)
        };
        let (l, t, r, b) = self.work;
        let (x, right) = fit(p.x, p.width, self.origin.0, l, r, self.min_track.0, 480);
        let (y, bottom) = fit(p.y, p.height, self.origin.1, t, b, self.min_track.1, 320);
        (x, y, right, bottom)
    }

    fn capture(&self, rect: (i32, i32, i32, i32), maximized: bool) -> Option<Placement> {
        let dip =
            |a: i32, b: i32| i32::try_from(scale(i64::from(a) - i64::from(b), 96, self.dpi)).ok();
        let (l, t, r, b) = rect;
        let width = dip(r, l)?;
        let height = dip(b, t)?;
        if width <= 0 || height <= 0 {
            return None;
        }
        Some(Placement {
            display: self.device.clone(),
            width,
            height,
            x: dip(l, self.origin.0)?,
            y: dip(t, self.origin.1)?,
            maximized,
        })
    }
}

#[cfg(windows)]
mod native {
    use super::*;
    use crate::ui::Workspace;
    use gpui::{App, Window, WindowHandle};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM, RECT},
        Graphics::Gdi::{
            EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST,
            MONITORINFOEXW, MonitorFromWindow,
        },
        UI::{
            HiDpi::{GetDpiForMonitor, GetSystemMetricsForDpi, MDT_EFFECTIVE_DPI},
            WindowsAndMessaging::*,
        },
    };

    fn handle(window: &Window) -> Option<HWND> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
            _ => None,
        }
    }

    fn display(m: HMONITOR) -> Option<Display> {
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        let (mut dpi, mut y) = (0, 0);
        // SAFETY: the display owns no resources borrowed from Win32. Both
        // output structures are sized for the requested functions.
        unsafe {
            if m.is_null()
                || GetMonitorInfoW(m, &mut info.monitorInfo) == 0
                || GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dpi, &mut y) < 0
                || !(48..=960).contains(&dpi)
            {
                return None;
            }
            let work = info.monitorInfo.rcWork;
            let screen = info.monitorInfo.rcMonitor;
            if work.right <= work.left || work.bottom <= work.top {
                return None;
            }
            let len = info.szDevice.iter().position(|&n| n == 0)?;
            if len == 0 {
                return None;
            }
            Some(Display {
                device: String::from_utf16(&info.szDevice[..len]).ok()?,
                primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
                dpi,
                origin: (screen.left, screen.top),
                work: (work.left, work.top, work.right, work.bottom),
                min_track: (
                    GetSystemMetricsForDpi(SM_CXMINTRACK, dpi),
                    GetSystemMetricsForDpi(SM_CYMINTRACK, dpi),
                ),
            })
        }
    }

    unsafe extern "system" fn collect(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> i32 {
        if let Some(d) = display(m) {
            // SAFETY: EnumDisplayMonitors calls synchronously, one callback at a time.
            unsafe { (&mut *(data as *mut Vec<Display>)).push(d) };
        }
        1
    }

    fn restore(hwnd: HWND, p: &Placement) -> Option<()> {
        let mut screens: Vec<Display> = Vec::new();
        // SAFETY: caller uses the live workspace HWND on the window thread.
        // Neither the stack pointer nor any handle is retained by the callback.
        unsafe {
            if EnumDisplayMonitors(
                null_mut(),
                null(),
                Some(collect),
                (&mut screens as *mut Vec<Display>) as LPARAM,
            ) == 0
            {
                return None;
            }
            let (left, top, right, bottom) = choose(&screens, &p.display)?.normal(p);
            let normal = WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                showCmd: SW_SHOWNORMAL as u32,
                ptMinPosition: windows_sys::Win32::Foundation::POINT { x: -1, y: -1 },
                ptMaxPosition: windows_sys::Win32::Foundation::POINT { x: -1, y: -1 },
                rcNormalPosition: RECT {
                    left,
                    top,
                    right,
                    bottom,
                },
                ..Default::default()
            };
            if SetWindowPlacement(hwnd, &normal) == 0 {
                return None;
            }
            if p.maximized {
                ShowWindow(hwnd, SW_MAXIMIZE);
            }
        }
        Some(())
    }

    pub(super) fn sample(window: &Window) -> Option<Placement> {
        let hwnd = handle(window)?;
        let mut state = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        // SAFETY: the window retains its handle throughout this synchronous read.
        unsafe {
            if IsIconic(hwnd) != 0 || GetWindowPlacement(hwnd, &mut state) == 0 {
                return None;
            }
            let r = state.rcNormalPosition;
            display(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST))?.capture(
                (r.left, r.top, r.right, r.bottom),
                state.showCmd == SW_SHOWMAXIMIZED as u32,
            )
        }
    }

    pub(crate) fn attach(main: WindowHandle<Workspace>, cx: &mut App) {
        // Win32 changes can synchronously re-enter GPUI. Release both GPUI
        // borrows first. No await separates handle lookup, placement and arming.
        cx.spawn(async move |cx| {
            let Ok((Some(hwnd), stored)) =
                main.update(cx, |s, w, _| (handle(w), s.publisher.placement().cloned()))
            else {
                return;
            };
            if let Some(p) = stored
                && restore(hwnd, &p).is_none()
            {
                log::warn!("Could not restore the main window");
                return;
            }
            let _ = main.update(cx, |s, w, cx| {
                s.placement.last = sample(w);
                s.placement.observer =
                    Some(cx.observe_window_bounds(w, |s, w, _| s.placement.observe(w)));
            });
        })
        .detach();
    }
}

#[cfg(windows)]
pub(crate) use native::attach;

#[cfg(windows)]
#[derive(Default)]
pub(super) struct Tracker {
    observer: Option<gpui::Subscription>,
    last: Option<Placement>,
    changed: bool,
}

#[cfg(windows)]
impl Tracker {
    fn observe(&mut self, w: &gpui::Window) {
        if let Some(p) = native::sample(w)
            && self.last.as_ref() != Some(&p)
        {
            self.last = Some(p);
            self.changed = true;
        }
    }
}

#[cfg(windows)]
impl super::Workspace {
    pub(super) fn stage_window(&mut self, closing: Option<&gpui::Window>) {
        if self.placement.observer.is_none() || !self.publisher.remembers_window() {
            return;
        }
        if let Some(w) = closing {
            self.placement.observe(w);
        }
        if (closing.is_some() || self.placement.changed)
            && let Some(p) = self.placement.last.clone()
        {
            self.placement.changed = false;
            self.publisher
                .moved(&self.session, p, std::time::Instant::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn screen() -> Display {
        Display {
            device: "left".into(),
            primary: false,
            dpi: 144,
            origin: (-1920, -120),
            work: (-1890, -60, 0, 960),
            min_track: (164, 28),
        }
    }
    fn saved() -> Placement {
        Placement {
            display: "left".into(),
            x: 120,
            y: 48,
            width: 920,
            height: 680,
            maximized: true,
        }
    }
    #[test]
    fn negative_origin_top_and_left_taskbar_clamp_without_creeping() {
        let d = screen();
        let p = saved();
        let q = d.normal(&p);
        assert_eq!(q, (-1740, -120, -360, 900));
        // Add the work-area inset to convert workspace to screen coordinates.
        assert_eq!(
            (q.0 + 30, q.1 + 60, q.2 + 30, q.3 + 60),
            (-1710, -60, -330, 960)
        );
        let next = d.capture(q, true).unwrap();
        assert_eq!(next.y, 0);
        assert_eq!(next.x, 120);
        assert!(next.maximized);
        assert_eq!(d.normal(&next), q);
    }
    #[test]
    fn missing_monitor_current_dpi_and_normal_size_are_independent_of_zoom() {
        let mut d = screen();
        d.primary = true;
        d.device = "primary".into();
        d.origin = (0, 0);
        d.work = (0, 0, 3840, 2160);
        let mut p = saved();
        for dpi in [96, 120, 144, 168, 192] {
            d.dpi = dpi;
            let screens = [screen(), d.clone()];
            assert_eq!(choose(&screens, "left").unwrap().origin, (-1920, -120));
            let monitor = choose(&screens, "gone").unwrap();
            let rect = monitor.normal(&p);
            assert_eq!(rect.2 - rect.0, 920 * dpi as i32 / 96);
            assert_eq!(rect.3 - rect.1, 680 * dpi as i32 / 96);
            let restored = monitor.capture(rect, false).unwrap();
            assert!(!restored.maximized);
            assert_eq!(restored.display, "primary");
            assert_eq!(restored.width, 920);
            assert_eq!(monitor.normal(&restored), rect);
            p.maximized = !p.maximized;
        }
        assert!(choose(&[], "none").is_none());
    }
    #[test]
    fn extreme_values_tiny_work_area_and_min_track() {
        let mut d = screen();
        let mut p = saved();
        p.x = i32::MIN;
        p.y = i32::MAX;
        p.width = i32::MAX;
        p.height = 1;
        d.min_track = (800, 620);
        assert_eq!(d.normal(&p), (-1920, 280, -30, 900));
        p.width = 1;
        assert_eq!(d.normal(&p).2, -1120);
        d.work = (-1920, -120, -1590, 50);
        assert_eq!(d.normal(&p), (-1920, -120, -1590, 50));
        assert!(d.capture((10, 20, 10, 20), false).is_none());
    }
}
