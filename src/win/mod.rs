mod app;
mod banner;
mod contest;
mod layer;
mod monitors;
mod shell;
mod spirit;

use app::{Act, App};
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const WM_TRAY: u32 = WM_APP + 1;
pub const RACE_KEY: i32 = 1;
pub const LEAVE_KEY: i32 = 2;
const TICK: usize = 1;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn with_app<T>(act: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|app| Some(act(app.try_borrow_mut().ok()?.as_mut()?)))
}

fn tick(hwnd: HWND) {
    if let Some(Some(pause)) = with_app(App::tick) {
        unsafe { SetTimer(hwnd, TICK, pause, None) };
    }
}

fn open_menu(hwnd: HWND) {
    let Some(entries) = with_app(|app| app.menu()) else {
        return;
    };
    match shell::menu(hwnd, &entries) {
        Some(Act::Quit) => unsafe {
            DestroyWindow(hwnd);
        },
        Some(Act::Forget) => {
            let question =
                "Delete every recording, your best run and your streak? This can't be undone.";
            if shell::confirm(hwnd, question) {
                with_app(App::forget);
            }
        }
        Some(act) => {
            with_app(|app| app.pick(act));
        }
        None => {}
    }
}

unsafe extern "system" fn on_message(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => tick(hwnd),
        WM_HOTKEY if w as i32 == RACE_KEY => {
            with_app(App::race_key);
            tick(hwnd);
        }
        WM_HOTKEY => {
            with_app(App::leave_race);
        }
        WM_TRAY if matches!(l as u32, WM_RBUTTONUP | WM_LBUTTONUP) => {
            open_menu(hwnd);
            tick(hwnd);
        }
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
            let text =
                wide("Yesterday's Ghost is already running. Look for the ghost by the clock. It may be behind the ^ arrow.");
            let style = MB_OK | MB_ICONINFORMATION;
            MessageBoxW(
                null_mut(),
                text.as_ptr(),
                wide("Yesterday's Ghost").as_ptr(),
                style,
            );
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
            wide("Yesterday's Ghost").as_ptr(),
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
        APP.with(|app| *app.borrow_mut() = Some(App::new(hwnd)));
        tick(hwnd);

        let mut msg = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
