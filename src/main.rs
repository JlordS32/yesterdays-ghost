#![windows_subsystem = "windows"]

#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Yesterday's ghost runs on Windows only for now.");
}
