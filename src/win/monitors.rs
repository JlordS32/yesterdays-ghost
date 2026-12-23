use ghost::screens::Screen;
use std::ptr::{null, null_mut};
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

unsafe extern "system" fn add(monitor: HMONITOR, _: HDC, area: *mut RECT, list: LPARAM) -> BOOL {
    unsafe {
        let screens = &mut *(list as *mut Vec<Screen>);
        let area = &*area;
        let (mut dpi, mut dpi_y) = (96, 96);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
        screens.push(Screen {
            x: area.left,
            y: area.top,
            w: area.right - area.left,
            h: area.bottom - area.top,
            scale: dpi.max(48) as f32 / 96.0,
        });
    }
    1
}

pub fn screens() -> Vec<Screen> {
    let mut screens: Vec<Screen> = Vec::new();
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(add), &raw mut screens as LPARAM) };
    screens.sort_by_key(|s| (s.x, s.y) != (0, 0));
    screens
}
