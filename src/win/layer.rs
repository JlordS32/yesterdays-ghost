use super::wide;
use ghost::sprite::Image;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const CLASS: &str = "YesterdaysGhostLayer";

pub struct Canvas {
    pub dc: HDC,
    pub bitmap: HBITMAP,
    previous: HGDIOBJ,
    pixels: *mut u32,
    pub w: i32,
    pub h: i32,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        unsafe {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..std::mem::zeroed()
            };
            let dc = CreateCompatibleDC(null_mut());
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            assert!(!bitmap.is_null(), "Windows refused a {w}x{h} picture");
            let previous = SelectObject(dc, bitmap);
            Canvas {
                dc,
                bitmap,
                previous,
                pixels: bits.cast(),
                w,
                h,
            }
        }
    }

    pub fn of(image: &Image) -> Canvas {
        let mut canvas = Canvas::new(image.w, image.h);
        canvas.pixels_mut().copy_from_slice(&image.px);
        canvas
    }

    pub fn pixels_mut(&mut self) -> &mut [u32] {
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.pixels, (self.w * self.h) as usize)
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

pub struct Layer {
    hwnd: HWND,
    canvas: Canvas,
    placed: Option<(i32, i32, u8)>,
}

pub fn register() {
    unsafe {
        let name = wide(CLASS);
        let class = WNDCLASSW {
            lpfnWndProc: Some(DefWindowProcW),
            hInstance: GetModuleHandleW(null()),
            lpszClassName: name.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&class);
    }
}

impl Layer {
    pub fn new(image: &Image) -> Layer {
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW,
                wide(CLASS).as_ptr(),
                wide("Yesterday's ghost").as_ptr(),
                WS_POPUP,
                0,
                0,
                image.w,
                image.h,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        Layer {
            hwnd,
            canvas: Canvas::of(image),
            placed: None,
        }
    }

    pub fn set(&mut self, image: &Image) {
        self.canvas = Canvas::of(image);
        self.placed = self.placed.map(|(x, y, _)| (x, y, 0));
    }

    pub fn size(&self) -> (f32, f32) {
        (self.canvas.w as f32, self.canvas.h as f32)
    }

    pub fn place(&mut self, x: f32, y: f32, alpha: f32) {
        let spot = (
            x.round() as i32,
            y.round() as i32,
            (alpha * 255.0).round() as u8,
        );
        if spot.2 == 0 {
            return self.hide();
        }
        if self.placed == Some(spot) {
            return;
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: spot.2,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                null_mut(),
                &POINT {
                    x: spot.0,
                    y: spot.1,
                },
                &SIZE {
                    cx: self.canvas.w,
                    cy: self.canvas.h,
                },
                self.canvas.dc,
                &POINT { x: 0, y: 0 },
                0,
                &blend,
                ULW_ALPHA,
            );
            if self.placed.is_none() {
                let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
                SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags);
            }
        }
        self.placed = Some(spot);
    }

    pub fn center(&mut self, x: f32, y: f32, alpha: f32) {
        let (w, h) = self.size();
        self.place(x - w / 2.0, y - h / 2.0, alpha);
    }

    pub fn hide(&mut self) {
        if self.placed.take().is_some() {
            unsafe { ShowWindow(self.hwnd, SW_HIDE) };
        }
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.hwnd) };
    }
}

struct Font(HFONT);

impl Font {
    fn new(height: f32) -> Font {
        Font(unsafe {
            CreateFontW(
                -height.round() as i32,
                0,
                0,
                0,
                FW_SEMIBOLD as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET as _,
                OUT_DEFAULT_PRECIS as _,
                CLIP_DEFAULT_PRECIS as _,
                ANTIALIASED_QUALITY as _,
                0,
                wide("Segoe UI").as_ptr(),
            )
        })
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        unsafe { DeleteObject(self.0) };
    }
}

pub fn text_width(text: &str, height: f32) -> f32 {
    let (canvas, font, text) = (Canvas::new(1, 1), Font::new(height), wide(text));
    let mut size = SIZE { cx: 0, cy: 0 };
    unsafe {
        let previous = SelectObject(canvas.dc, font.0);
        GetTextExtentPoint32W(canvas.dc, text.as_ptr(), text.len() as i32 - 1, &mut size);
        SelectObject(canvas.dc, previous);
    }
    size.cx as f32
}

pub fn text_mask(text: &str, height: f32, w: i32, h: i32) -> Vec<u32> {
    let (mut canvas, font, text) = (Canvas::new(w, h), Font::new(height), wide(text));
    let mut area = RECT {
        left: 0,
        top: 0,
        right: w,
        bottom: h,
    };
    unsafe {
        let previous = SelectObject(canvas.dc, font.0);
        SetTextColor(canvas.dc, 0x00ff_ffff);
        SetBkMode(canvas.dc, TRANSPARENT as _);
        DrawTextW(
            canvas.dc,
            text.as_ptr(),
            -1,
            &mut area,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(canvas.dc, previous);
    }
    canvas.pixels_mut().to_vec()
}
