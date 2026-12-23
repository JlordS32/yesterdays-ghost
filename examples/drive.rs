#[cfg(windows)]
fn main() {
    use std::{mem::zeroed, thread::sleep, time::Duration};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    let key = |code: u16, flags| unsafe {
        let mut input: INPUT = zeroed();
        input.r#type = INPUT_KEYBOARD;
        input.Anonymous.ki.wVk = code;
        input.Anonymous.ki.dwFlags = flags;
        SendInput(1, &input, size_of::<INPUT>() as i32);
    };
    let button = |flags| unsafe {
        let mut input: INPUT = zeroed();
        input.r#type = INPUT_MOUSE;
        input.Anonymous.mi.dwFlags = flags;
        SendInput(1, &input, size_of::<INPUT>() as i32);
    };
    let wait = |ms| sleep(Duration::from_millis(ms));

    for step in std::env::args().skip(1) {
        let mut words = step.split(' ');
        let name = words.next().unwrap_or("");
        let numbers: Vec<i32> = words.filter_map(|w| w.parse().ok()).collect();
        match (name, &numbers[..]) {
            ("wait", [ms]) => wait(*ms as u64),
            ("glide", [x, y, ms]) => {
                let mut from = unsafe { zeroed() };
                unsafe { GetCursorPos(&mut from) };
                let steps = (ms / 15).max(1);
                for i in 1..=steps {
                    let f = i as f32 / steps as f32;
                    let f = f * f * (3.0 - 2.0 * f);
                    let at = |a: i32, b: i32| a + ((b - a) as f32 * f) as i32;
                    unsafe { SetCursorPos(at(from.x, *x), at(from.y, *y)) };
                    wait(15);
                }
            }
            ("click", _) => {
                button(MOUSEEVENTF_LEFTDOWN);
                wait(40);
                button(MOUSEEVENTF_LEFTUP);
            }
            ("rightclick", _) => {
                button(MOUSEEVENTF_RIGHTDOWN);
                wait(40);
                button(MOUSEEVENTF_RIGHTUP);
            }
            ("menu", _) => unsafe {
                let class: Vec<u16> = "YesterdaysGhostApp\0".encode_utf16().collect();
                let app = FindWindowW(class.as_ptr(), std::ptr::null());
                assert!(!app.is_null(), "the app is not running");
                AllowSetForegroundWindow(ASFW_ANY);
                PostMessageW(app, WM_APP + 1, 0, WM_RBUTTONUP as isize);
                wait(500);
            },
            ("keys", codes) => {
                codes.iter().for_each(|c| key(*c as u16, 0));
                wait(40);
                codes
                    .iter()
                    .rev()
                    .for_each(|c| key(*c as u16, KEYEVENTF_KEYUP));
            }
            _ => panic!("unknown step: {step}"),
        }
    }
}

#[cfg(not(windows))]
fn main() {}
