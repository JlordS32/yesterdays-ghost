mod app;
mod layer;
mod shell;

use app::App;
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const WM_TRAY: u32 = WM_APP + 1;
const RACE_KEY: i32 = 1;
const TICK: usize = 1;
const TICK_MS: u32 = 10;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn with_app<T>(act: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|app| Some(act(app.try_borrow_mut().ok()?.as_mut()?)))
}

fn open_menu(hwnd: HWND) {
    let Some(items) = with_app(|app| app.menu()) else {
        return;
    };
    let picked = shell::menu(hwnd, &items);
    if with_app(|app| app.pick(picked)) == Some(true) {
        unsafe { DestroyWindow(hwnd) };
    }
}

unsafe extern "system" fn on_message(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            with_app(App::tick);
        }
        WM_HOTKEY => {
            with_app(App::toggle_race);
        }
        WM_TRAY if matches!(l as u32, WM_RBUTTONUP | WM_LBUTTONUP) => open_menu(hwnd),
        WM_ENDSESSION if w != 0 => {
            with_app(App::save);
        }
        WM_DESTROY => {
            with_app(App::save);
            APP.with(|app| app.take());
            unsafe { PostQuitMessage(0) };
        }
        _ => {
            if Some(msg) == with_app(|app| app.taskbar_created) {
                with_app(|app| app.tray.add());
            }
            return unsafe { DefWindowProcW(hwnd, msg, w, l) };
        }
    }
    0
}

pub fn run() {
    unsafe {
        let _only_one = CreateMutexW(null(), 0, wide("YesterdaysGhostRunning").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let text = wide("Yesterday's ghost is already running. Look for the ghost next to the clock.");
            MessageBoxW(null_mut(), text.as_ptr(), wide("Yesterday's ghost").as_ptr(), MB_OK);
            return;
        }
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        layer::register();
        let name = wide("YesterdaysGhostApp");
        let class = WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: GetModuleHandleW(null()),
            lpszClassName: name.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&class);
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            name.as_ptr(),
            wide("Yesterday's ghost").as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            class.hInstance,
            null(),
        );
        let hotkey = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        let has_key = RegisterHotKey(hwnd, RACE_KEY, hotkey, b'G' as u32) != 0;
        let scale = GetDpiForSystem() as f32 / 96.0;
        APP.with(|app| *app.borrow_mut() = Some(App::new(hwnd, scale, has_key)));
        SetTimer(hwnd, TICK, TICK_MS, None);

        let mut msg = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
