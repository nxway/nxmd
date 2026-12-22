//! Conservative Win32 animation gate. Never infer occlusion from keyboard focus.
//! Only pause on a containing client, not a bounding box of multiple windows.
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::{
        Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
        Gdi::GetWindowRgnBox,
    },
    UI::WindowsAndMessaging::*,
};

/// Non-owning, tied to the workspace. No hooks, window references or extra tasks.
pub(super) struct Coverage(Option<isize>);

impl Coverage {
    pub(super) fn new(window: &gpui::Window) -> Self {
        Self(
            HasWindowHandle::window_handle(window)
                .ok()
                .and_then(|h| match h.as_raw() {
                    RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
                    _ => None,
                }),
        )
    }

    pub(super) fn covered(&self) -> bool {
        let Some(id) = self.0 else { return false };
        let mut hwnd = id as HWND;
        let Some(target) = info(hwnd) else {
            return false;
        };

        // Bounded even if Z order changes during the walk. No messaging
        // another process. Any ambiguous evidence favors playback.
        for _ in 0..64 {
            hwnd = unsafe { GetWindow(hwnd, GW_HWNDPREV) };
            if hwnd.is_null() || hwnd == id as HWND {
                break;
            }
            let Some(other) = info(hwnd) else { continue };
            if !candidate(&target.rcClient, &other) {
                continue;
            }
            let mut cloaked = 0u32;
            let mut region = RECT::default();
            // The window manager reports zero for an unshaped window.
            // Ignore even rectangular custom regions, which may cut holes.
            unsafe {
                if GetWindowRgnBox(hwnd, &mut region) == 0
                    && DwmGetWindowAttribute(
                        hwnd,
                        DWMWA_CLOAKED as u32,
                        (&raw mut cloaked).cast(),
                        size_of::<u32>() as u32,
                    ) == 0
                    && cloaked == 0
                {
                    return true;
                }
            }
        }
        false
    }
}

fn info(hwnd: HWND) -> Option<WINDOWINFO> {
    let mut info = WINDOWINFO {
        cbSize: size_of::<WINDOWINFO>() as u32,
        ..Default::default()
    };
    (unsafe { GetWindowInfo(hwnd, &mut info) } != 0).then_some(info)
}

fn candidate(target: &RECT, other: &WINDOWINFO) -> bool {
    let rect = &other.rcClient; // screen coordinates, excluding shadows and nonclient borders
    other.dwStyle & (WS_VISIBLE | WS_MINIMIZE) == WS_VISIBLE
        && other.dwExStyle & (WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOREDIRECTIONBITMAP) == 0
        && rect.left <= target.left
        && rect.top <= target.top
        && rect.right >= target.right
        && rect.bottom >= target.bottom
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_complete_ordinary_cover_qualifies() {
        let screen = RECT {
            left: -500,
            top: -50,
            right: 200,
            bottom: 300,
        };
        let mut w = WINDOWINFO {
            dwStyle: WS_VISIBLE,
            rcClient: screen,
            ..Default::default()
        };
        assert!(candidate(&screen, &w));
        for style in [WS_EX_LAYERED, WS_EX_TRANSPARENT, WS_EX_NOREDIRECTIONBITMAP] {
            w.dwExStyle = style;
            assert!(!candidate(&screen, &w));
        }
        w.dwExStyle = 0;
        w.dwStyle |= WS_MINIMIZE;
        assert!(!candidate(&screen, &w));
        w.dwStyle = WS_VISIBLE;
        w.rcClient.left += 1;
        assert!(!candidate(&screen, &w));
    }
}
