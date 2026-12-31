//! All unsafe code is constrained to native window/GDI lifetimes in this module.
use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use windows::{
    Win32::{
        Foundation::{HANDLE, HINSTANCE, HWND, POINT, SIZE},
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::w,
};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub anchor: Anchor,
    pub enabled: bool,
    pub foreground_only: bool,
    pub size: u32,
    pub spacing: u32,
    pub y: i32,
    pub x: i32,
    pub opacity: u8,
    pub gold: [u8; 3],
    pub red: [u8; 3],
    pub counters: bool,
    pub glow: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            anchor: Anchor::Custom,
            enabled: true,
            foreground_only: true,
            size: 100,
            spacing: 28,
            y: 30,
            x: 0,
            opacity: 255,
            gold: [255, 215, 0],
            red: [255, 68, 68],
            counters: true,
            glow: true,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Anchor {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
    #[default]
    Custom,
}
impl Anchor {
    pub const ALL: [Self; 9] = [
        Self::TopLeft,
        Self::TopCenter,
        Self::TopRight,
        Self::CenterLeft,
        Self::CenterRight,
        Self::BottomLeft,
        Self::BottomCenter,
        Self::BottomRight,
        Self::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::TopLeft => "Haut gauche",
            Self::TopCenter => "Haut centre",
            Self::TopRight => "Haut droite",
            Self::CenterLeft => "Gauche",
            Self::CenterRight => "Droite",
            Self::BottomLeft => "Bas gauche",
            Self::BottomCenter => "Bas centre",
            Self::BottomRight => "Bas droite",
            Self::Custom => "Autre…",
        }
    }
}
/// Position an overlay inside a monitor or game viewport, including negative monitor origins.
pub fn position(monitor: [i32; 4], image: [u32; 2], s: &Settings) -> [i32; 2] {
    let [left, top, right, bottom] = monitor.map(i64::from);
    let max_x = (right - left - i64::from(image[0])).max(0);
    let max_y = (bottom - top - i64::from(image[1])).max(0);
    let margin_x = 24.min(max_x / 2);
    let margin_y = 24.min(max_y / 2);
    let x = match s.anchor {
        Anchor::TopLeft | Anchor::CenterLeft | Anchor::BottomLeft => margin_x,
        Anchor::TopRight | Anchor::CenterRight | Anchor::BottomRight => max_x - margin_x,
        Anchor::Custom => max_x / 2 + i64::from(s.x),
        _ => max_x / 2,
    };
    let y = match s.anchor {
        Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight => margin_y,
        Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => max_y - margin_y,
        Anchor::Custom => i64::from(s.y),
        _ => max_y / 2,
    };
    [
        (left + x.clamp(0, max_x)) as i32,
        (top + y.clamp(0, max_y)) as i32,
    ]
}
#[derive(Clone)]
pub struct Item {
    pub mask: RgbaImage,
    pub count: usize,
    pub color: [u8; 3],
}
pub fn render(items: &[Item], s: &Settings, demo: bool) -> RgbaImage {
    let count = items.len().min(20) as u32;
    let width = (count * (s.size + s.spacing) + 32).max(64);
    let height = s.size + 56;
    let mut out = RgbaImage::new(width, height);
    for (i, item) in items.iter().take(20).enumerate() {
        let mask = image::imageops::thumbnail(&item.mask, s.size, s.size);
        let x = 16 + i as u32 * (s.size + s.spacing);
        let y = 16 + (s.size - mask.height()) / 2;
        if s.glow {
            let alpha = image::imageops::blur(&mask, 4.0);
            stamp(&mut out, &alpha, x, y, item.color, s.opacity / 3);
        }
        stamp(&mut out, &mask, x, y, item.color, s.opacity);
        if s.counters {
            text(
                &mut out,
                &format!("X{}", item.count),
                x + s.size / 2 - 8,
                s.size + 24,
                item.color,
                2,
            );
        }
    }
    if demo {
        text(&mut out, "DEMO", 4, 2, [255, 255, 255], 1);
    }
    out
}
fn stamp(out: &mut RgbaImage, mask: &RgbaImage, x: u32, y: u32, color: [u8; 3], opacity: u8) {
    for (mx, my, p) in mask.enumerate_pixels() {
        if x + mx >= out.width() || y + my >= out.height() {
            continue;
        }
        let alpha = (u32::from(p[3]) * u32::from(opacity) / 255) as u8;
        if alpha == 0 {
            continue;
        }
        let dst = out.get_pixel_mut(x + mx, y + my);
        let old = dst[3] as f32 / 255.;
        let a = alpha as f32 / 255.;
        let combined = a + old * (1. - a);
        let mut rgb = [0; 3];
        for c in 0..3 {
            rgb[c] = ((color[c] as f32 * a + dst[c] as f32 * old * (1. - a)) / combined) as u8;
        }
        *dst = Rgba([rgb[0], rgb[1], rgb[2], (combined * 255.) as u8]);
    }
}
fn text(out: &mut RgbaImage, t: &str, x: u32, y: u32, c: [u8; 3], scale: u32) {
    let patterns = [
        ('0', [7, 5, 5, 5, 7]),
        ('1', [2, 6, 2, 2, 7]),
        ('2', [7, 1, 7, 4, 7]),
        ('3', [7, 1, 7, 1, 7]),
        ('4', [5, 5, 7, 1, 1]),
        ('5', [7, 4, 7, 1, 7]),
        ('6', [7, 4, 7, 5, 7]),
        ('7', [7, 1, 1, 1, 1]),
        ('8', [7, 5, 7, 5, 7]),
        ('9', [7, 5, 7, 1, 7]),
        ('X', [5, 5, 2, 5, 5]),
        ('D', [6, 5, 5, 5, 6]),
        ('E', [7, 4, 6, 4, 7]),
        ('M', [17, 27, 21, 17, 17]),
        ('O', [7, 5, 5, 5, 7]),
    ];
    let mut cursor = x;
    for ch in t.chars() {
        if let Some((_, rows)) = patterns.iter().find(|(a, _)| *a == ch) {
            let wide = if ch == 'M' { 5 } else { 3 };
            for (dy, row) in rows.iter().enumerate() {
                for dx in 0..wide {
                    if row & (1 << (wide - 1 - dx)) != 0 {
                        for sy in 0..scale {
                            for sx in 0..scale {
                                let px = cursor + dx * scale + sx;
                                let py = y + dy as u32 * scale + sy;
                                if px < out.width() && py < out.height() {
                                    out.put_pixel(px, py, Rgba([c[0], c[1], c[2], 255]));
                                }
                            }
                        }
                    }
                }
            }
            cursor += (wide + 1) * scale;
        }
    }
}
pub struct Overlay {
    hwnd: HWND,
    pub hotkey_errors: Vec<String>,
}
impl Overlay {
    pub fn new() -> Result<Self, String> {
        // SAFETY: class name is static; DefWindowProcW owns no Rust state; window destroyed in Drop.
        unsafe {
            let module = GetModuleHandleW(None).map_err(|e| e.to_string())?;
            let class = w!("COTWRareHunterOverlay");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: HINSTANCE(module.0),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TOPMOST,
                class,
                w!("COTW Rare Hunter Overlay"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                HINSTANCE(module.0),
                None,
            )
            .map_err(|e| e.to_string())?;
            let mut hotkey_errors = Vec::new();
            for (id, key) in [(8, VK_F8), (9, VK_F9), (10, VK_F10)] {
                if let Err(e) = RegisterHotKey(hwnd, id, MOD_NOREPEAT, key.0 as u32) {
                    hotkey_errors.push(format!("F{id} : {e}"));
                }
            }
            Ok(Self {
                hwnd,
                hotkey_errors,
            })
        }
    }
    pub fn hotkeys(&self) -> Vec<u32> {
        HOTKEYS.with(|q| std::mem::take(&mut *q.borrow_mut()))
    }
    pub fn hide(&self) {
        // SAFETY: HWND remains live until Drop; SW_HIDE cannot activate it.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
    pub fn show(&self, img: &RgbaImage, s: &Settings) -> Result<(), String> {
        if img.width() == 0 || img.height() == 0 || img.width() > 8192 || img.height() > 2048 {
            return Err("Dimensions overlay refusées".into());
        }
        // SAFETY: DIB is allocated for width*height*4 bytes; handles restored before deletion;
        // source pixels are converted to premultiplied BGRA, per UpdateLayeredWindow contract.
        unsafe {
            let screen = GetDC(None);
            if screen.is_invalid() {
                return Err("GetDC".into());
            }
            let mem = CreateCompatibleDC(screen);
            if mem.is_invalid() {
                ReleaseDC(None, screen);
                return Err("CreateCompatibleDC".into());
            }
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: img.width() as i32,
                    biHeight: -(img.height() as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let bitmap = match CreateDIBSection(
                screen,
                &info,
                DIB_RGB_COLORS,
                &mut bits,
                HANDLE::default(),
                0,
            ) {
                Ok(b) => b,
                Err(e) => {
                    let _ = DeleteDC(mem);
                    ReleaseDC(None, screen);
                    return Err(e.to_string());
                }
            };
            let old = SelectObject(mem, bitmap);
            let dst = std::slice::from_raw_parts_mut(
                bits.cast::<u8>(),
                img.width() as usize * img.height() as usize * 4,
            );
            for (p, d) in img.pixels().zip(dst.as_chunks_mut::<4>().0.iter_mut()) {
                let a = p[3] as u16;
                d.copy_from_slice(&[
                    (p[2] as u16 * a / 255) as u8,
                    (p[1] as u16 * a / 255) as u8,
                    (p[0] as u16 * a / 255) as u8,
                    p[3],
                ]);
            }
            let monitor = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let _ = GetMonitorInfoW(monitor, &mut mi);
            let [x, y] = position(
                [
                    mi.rcMonitor.left,
                    mi.rcMonitor.top,
                    mi.rcMonitor.right,
                    mi.rcMonitor.bottom,
                ],
                [img.width(), img.height()],
                s,
            );
            let pos = POINT { x, y };
            let size = SIZE {
                cx: img.width() as i32,
                cy: img.height() as i32,
            };
            let zero = POINT::default();
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let result = UpdateLayeredWindow(
                self.hwnd,
                screen,
                Some(&pos),
                Some(&size),
                mem,
                Some(&zero),
                windows::Win32::Foundation::COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            SelectObject(mem, old);
            let _ = DeleteObject(bitmap);
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            result.map_err(|e| e.to_string())?;
            let _ = SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                pos.x,
                pos.y,
                size.cx,
                size.cy,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            Ok(())
        }
    }
}
impl Drop for Overlay {
    fn drop(&mut self) {
        // SAFETY: hotkeys and HWND were created on this UI thread and are released once.
        unsafe {
            for id in [8, 9, 10] {
                let _ = UnregisterHotKey(self.hwnd, id);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eight_anchors_fit_a_monitor_left_of_the_primary_display() {
        for (anchor, expected) in [
            (Anchor::TopLeft, [-1896, 24]),
            (Anchor::TopCenter, [-1060, 24]),
            (Anchor::TopRight, [-224, 24]),
            (Anchor::CenterLeft, [-1896, 490]),
            (Anchor::CenterRight, [-224, 490]),
            (Anchor::BottomLeft, [-1896, 956]),
            (Anchor::BottomCenter, [-1060, 956]),
            (Anchor::BottomRight, [-224, 956]),
        ] {
            let s = Settings {
                anchor,
                ..Default::default()
            };
            assert_eq!(position([-1920, 0, 0, 1080], [200, 100], &s), expected);
        }
    }
    #[test]
    fn custom_offsets_are_preserved_and_clamped_to_the_screen() {
        let mut s = Settings {
            x: 100,
            y: 80,
            ..Default::default()
        };
        assert_eq!(position([0, 0, 1920, 1080], [200, 100], &s), [960, 80]);
        s.x = i32::MAX;
        s.y = i32::MAX;
        assert_eq!(position([0, 0, 1920, 1080], [200, 100], &s), [1720, 980]);
        assert_eq!(position([0, 0, 100, 50], [200, 100], &s), [0, 0]);
    }
    #[test]
    fn transparent_pixels_stay_transparent() {
        let i = Item {
            mask: RgbaImage::from_pixel(1, 1, Rgba([255, 255, 255, 255])),
            count: 2,
            color: [255, 215, 0],
        };
        let r = render(&[i], &Settings::default(), false);
        assert_eq!(r.get_pixel(0, 0)[3], 0);
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    w: windows::Win32::Foundation::WPARAM,
    l: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    if msg == WM_HOTKEY {
        HOTKEYS.with(|q| q.borrow_mut().push(w.0 as u32));
        return windows::Win32::Foundation::LRESULT(0);
    }
    // SAFETY: forwards an unmodified Win32 window message to its default handler.
    unsafe { DefWindowProcW(hwnd, msg, w, l) }
}

thread_local! { static HOTKEYS: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) }; }

#[cfg(test)]
mod native_tests {
    use super::*;
    #[test]
    fn native_layered_window_contract() {
        let o = Overlay::new().expect("création fenêtre native");
        let s = Settings::default();
        let image = RgbaImage::from_pixel(100, 50, Rgba([255, 215, 0, 100]));
        // SAFETY: this test inspects the live window owned by Overlay.
        unsafe {
            let foreground = GetForegroundWindow();
            let styles = GetWindowLongPtrW(o.hwnd, GWL_EXSTYLE) as u32;
            for expected in [
                WS_EX_LAYERED,
                WS_EX_TRANSPARENT,
                WS_EX_NOACTIVATE,
                WS_EX_TOOLWINDOW,
                WS_EX_TOPMOST,
            ] {
                assert_eq!(styles & expected.0, expected.0);
            }
            o.show(&image, &s).expect("UpdateLayeredWindow");
            assert_eq!(
                foreground,
                GetForegroundWindow(),
                "l’overlay ne vole pas le focus"
            );
        }
        o.hide();
    }
}
