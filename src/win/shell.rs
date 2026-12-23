use super::layer::Canvas;
use super::{wide, WM_TRAY};
use ghost::sprite::Image;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const RUN_NAME: &str = "YesterdaysGhost";

pub struct Tray {
    data: NOTIFYICONDATAW,
    added: bool,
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
        let mut tray = Tray { data, added: false };
        tray.add();
        tray
    }

    pub fn add(&mut self) {
        self.added = unsafe { Shell_NotifyIconW(NIM_ADD, &self.data) } != 0;
    }

    pub fn draw(&mut self, image: &Image) {
        let old = std::mem::replace(&mut self.data.hIcon, icon(image));
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &self.data);
            DestroyIcon(old);
        }
    }

    pub fn tip(&mut self, text: &str) {
        if !self.added {
            self.add();
        }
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
    let mut square = Image {
        w: side,
        h: side,
        px: vec![0; (side * side) as usize],
    };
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

pub enum Entry<T> {
    Item {
        act: T,
        text: String,
        ticked: bool,
    },
    Group {
        text: &'static str,
        entries: Vec<Entry<T>>,
    },
    Line,
}

fn fill<T: Copy>(menu: HMENU, entries: &[Entry<T>], acts: &mut Vec<T>) {
    for entry in entries {
        unsafe {
            match entry {
                Entry::Item { act, text, ticked } => {
                    acts.push(*act);
                    let flags = MF_STRING | if *ticked { MF_CHECKED } else { 0 };
                    AppendMenuW(menu, flags, acts.len(), wide(text).as_ptr());
                }
                Entry::Group { text, entries } => {
                    let inner = CreatePopupMenu();
                    fill(inner, entries, acts);
                    AppendMenuW(menu, MF_POPUP, inner as usize, wide(text).as_ptr());
                }
                Entry::Line => {
                    AppendMenuW(menu, MF_SEPARATOR, 0, null());
                }
            }
        }
    }
}

pub fn menu<T: Copy>(hwnd: HWND, entries: &[Entry<T>]) -> Option<T> {
    let mut acts = Vec::new();
    unsafe {
        let menu = CreatePopupMenu();
        fill(menu, entries, &mut acts);
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        SetForegroundWindow(hwnd);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let picked = TrackPopupMenu(menu, flags, at.x, at.y, 0, hwnd, null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        acts.get((picked as usize).wrapping_sub(1)).copied()
    }
}

pub fn confirm(hwnd: HWND, question: &str) -> bool {
    let style = MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_TOPMOST;
    let (question, title) = (wide(question), wide("Yesterday's Ghost"));
    unsafe { MessageBoxW(hwnd, question.as_ptr(), title.as_ptr(), style) == IDYES }
}

pub fn open(path: &Path) {
    let (path, verb) = (wide(&path.to_string_lossy()), wide("open"));
    unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            path.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn pictures_dir() -> Option<PathBuf> {
    let mut text = null_mut();
    unsafe {
        let found = SHGetKnownFolderPath(&FOLDERID_Pictures, 0, null_mut(), &mut text) == 0;
        let path = found.then(|| {
            let length = (0..).take_while(|&i| *text.add(i) != 0).count();
            PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(
                text, length,
            )))
        });
        CoTaskMemFree(text.cast());
        path
    }
}

pub fn full_screen() -> bool {
    let mut state = 0;
    let known = unsafe { SHQueryUserNotificationState(&mut state) } == 0;
    known
        && matches!(
            state,
            QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
        )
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
    found && value[..bytes as usize / 2] == run_command()[..] && !blocked_in_task_manager()
}

fn blocked_in_task_manager() -> bool {
    let mut value = [0u8; 64];
    let mut bytes = size_of_val(&value) as u32;
    let found = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(APPROVED_KEY).as_ptr(),
            wide(RUN_NAME).as_ptr(),
            RRF_RT_REG_BINARY,
            null_mut(),
            value.as_mut_ptr().cast(),
            &mut bytes,
        )
    } == 0;
    found && value[0] & 1 == 1
}

pub fn start_with_windows(on: bool) {
    let (key, name, command) = (wide(RUN_KEY), wide(RUN_NAME), run_command());
    unsafe {
        if on {
            RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                wide(APPROVED_KEY).as_ptr(),
                name.as_ptr(),
            );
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
