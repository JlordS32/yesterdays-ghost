use super::layer::Canvas;
use super::{wide, WM_TRAY};
use ghost::sprite::Image;
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "YesterdaysGhost";

pub struct Tray {
    data: NOTIFYICONDATAW,
}

impl Tray {
    pub fn new(hwnd: HWND, image: &Image) -> Tray {
        let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = hwnd;
        data.uID = 1;
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = WM_TRAY;
        data.hIcon = icon(image);
        let tray = Tray { data };
        tray.add();
        tray
    }

    pub fn add(&self) {
        unsafe { Shell_NotifyIconW(NIM_ADD, &self.data) };
    }

    pub fn tip(&mut self, text: &str) {
        let mut tip = [0; 128];
        for (slot, unit) in tip[..127].iter_mut().zip(text.encode_utf16()) {
            *slot = unit;
        }
        if tip != self.data.szTip {
            self.data.szTip = tip;
            unsafe { Shell_NotifyIconW(NIM_MODIFY, &self.data) };
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.data);
            DestroyIcon(self.data.hIcon);
        }
    }
}

fn icon(image: &Image) -> HICON {
    let side = image.w.max(image.h);
    let mut square = Image { w: side, h: side, px: vec![0; (side * side) as usize] };
    let left = (side - image.w) / 2;
    for y in 0..image.h {
        for x in 0..image.w {
            square.px[(y * side + x + left) as usize] = image.px[(y * image.w + x) as usize];
        }
    }
    let color = Canvas::of(&square);
    unsafe {
        let mask = CreateBitmap(side, side, 1, 1, null());
        let info = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: color.bitmap,
        };
        let icon = CreateIconIndirect(&info);
        DeleteObject(mask);
        icon
    }
}

pub struct Item {
    pub id: usize,
    pub text: &'static str,
    pub ticked: bool,
}

pub fn menu(hwnd: HWND, items: &[Item]) -> usize {
    unsafe {
        let menu = CreatePopupMenu();
        for item in items {
            let flags = MF_STRING | if item.ticked { MF_CHECKED } else { 0 };
            AppendMenuW(menu, flags, item.id, wide(item.text).as_ptr());
        }
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        SetForegroundWindow(hwnd);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let picked = TrackPopupMenu(menu, flags, at.x, at.y, 0, hwnd, null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        picked as usize
    }
}

pub fn open_folder(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let dir = wide(&dir.to_string_lossy());
    let open = wide("open");
    unsafe {
        ShellExecuteW(null_mut(), open.as_ptr(), dir.as_ptr(), null(), null(), SW_SHOWNORMAL);
    }
}

fn run_command() -> Vec<u16> {
    let exe = std::env::current_exe().unwrap_or_default();
    wide(&format!("\"{}\"", exe.to_string_lossy()))
}

pub fn starts_with_windows() -> bool {
    let mut value = [0u16; 1024];
    let mut bytes = size_of_val(&value) as u32;
    let found = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(RUN_KEY).as_ptr(),
            wide(RUN_NAME).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            value.as_mut_ptr().cast(),
            &mut bytes,
        )
    } == 0;
    found && value[..bytes as usize / 2] == run_command()[..]
}

pub fn start_with_windows(on: bool) {
    let (key, name, command) = (wide(RUN_KEY), wide(RUN_NAME), run_command());
    unsafe {
        if on {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                command.as_ptr().cast(),
                size_of_val(&command[..]) as u32,
            );
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr());
        }
    }
}
