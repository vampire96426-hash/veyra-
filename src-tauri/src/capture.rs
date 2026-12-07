#[derive(Debug, Clone)]
pub struct CapturedFrame {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// Computes normalized mean pixel difference [0.0, 1.0] using strided sampling
/// so we avoid running OCR when the screen region has not changed.
pub fn frame_diff_ratio(prev: &[u8], curr: &[u8]) -> f64 {
    if prev.len() != curr.len() || prev.is_empty() {
        return 1.0;
    }
    let step = 16; // sample every 4th BGRA pixel
    let mut diff_sum: u64 = 0;
    let mut samples: u64 = 0;
    let mut i = 0;
    while i + 2 < curr.len() {
        let db = (prev[i] as i32 - curr[i] as i32).unsigned_abs() as u64;
        let dg = (prev[i + 1] as i32 - curr[i + 1] as i32).unsigned_abs() as u64;
        let dr = (prev[i + 2] as i32 - curr[i + 2] as i32).unsigned_abs() as u64;
        diff_sum += db + dg + dr;
        samples += 3;
        i += step;
    }
    if samples == 0 {
        return 1.0;
    }
    (diff_sum as f64) / (samples as f64 * 255.0)
}

/// Upsizes small/medium frames 2x via bilinear interpolation so WinRT OCR reads
/// small or stylized game fonts (e.g. gothic/pixel) much more accurately.
pub fn upscale_bgra_2x(frame: &CapturedFrame) -> CapturedFrame {
    let w = frame.width as usize;
    let h = frame.height as usize;
    if w == 0 || h == 0 || w > 1400 || h > 900 || frame.bgra.len() < w * h * 4 {
        return frame.clone();
    }
    let nw = w * 2;
    let nh = h * 2;
    let mut out = vec![0u8; nw * nh * 4];

    for ny in 0..nh {
        let sy = (ny as f32) * 0.5;
        let y0 = (sy.floor() as usize).min(h - 1);
        let y1 = (y0 + 1).min(h - 1);
        let fy = sy - (y0 as f32);

        for nx in 0..nw {
            let sx = (nx as f32) * 0.5;
            let x0 = (sx.floor() as usize).min(w - 1);
            let x1 = (x0 + 1).min(w - 1);
            let fx = sx - (x0 as f32);

            let i00 = (y0 * w + x0) * 4;
            let i10 = (y0 * w + x1) * 4;
            let i01 = (y1 * w + x0) * 4;
            let i11 = (y1 * w + x1) * 4;
            let dst = (ny * nw + nx) * 4;

            for c in 0..3 {
                let top = frame.bgra[i00 + c] as f32 * (1.0 - fx) + frame.bgra[i10 + c] as f32 * fx;
                let bot = frame.bgra[i01 + c] as f32 * (1.0 - fx) + frame.bgra[i11 + c] as f32 * fx;
                let val = top * (1.0 - fy) + bot * fy;
                out[dst + c] = val.round().clamp(0.0, 255.0) as u8;
            }
            out[dst + 3] = 255;
        }
    }

    CapturedFrame {
        width: nw as u32,
        height: nh as u32,
        bgra: out,
    }
}

/// Samples dominant background color and contrasting foreground text color around/inside
/// a normalized bounding box `[0.0, 1.0]` inside `frame` for Lookupper-style seamless replacement.
pub fn sample_box_colors(
    frame: &CapturedFrame,
    norm_x: f64,
    norm_y: f64,
    norm_w: f64,
    norm_h: f64,
) -> (String, String) {
    let fw = frame.width as i32;
    let fh = frame.height as i32;
    if fw <= 4 || fh <= 4 || frame.bgra.len() < (fw * fh * 4) as usize {
        return ("#0f1420".to_string(), "#f8fafc".to_string());
    }

    let x0 = ((norm_x * fw as f64).round() as i32).clamp(0, fw - 1);
    let y0 = ((norm_y * fh as f64).round() as i32).clamp(0, fh - 1);
    let x1 = (((norm_x + norm_w) * fw as f64).round() as i32).clamp(x0 + 1, fw);
    let y1 = (((norm_y + norm_h) * fh as f64).round() as i32).clamp(y0 + 1, fh);

    // Sample perimeter ring (2px outside/at border) to estimate background color cleanly
    let bx0 = (x0 - 3).max(0);
    let by0 = (y0 - 3).max(0);
    let bx1 = (x1 + 3).min(fw - 1);
    let by1 = (y1 + 3).min(fh - 1);

    let mut bg_r: Vec<u8> = Vec::with_capacity(64);
    let mut bg_g: Vec<u8> = Vec::with_capacity(64);
    let mut bg_b: Vec<u8> = Vec::with_capacity(64);

    let step_x = ((bx1 - bx0) / 14).max(1);
    let step_y = ((by1 - by0) / 10).max(1);

    for px in (bx0..=bx1).step_by(step_x as usize) {
        for py in [by0, by1] {
            let idx = ((py * fw + px) * 4) as usize;
            bg_b.push(frame.bgra[idx]);
            bg_g.push(frame.bgra[idx + 1]);
            bg_r.push(frame.bgra[idx + 2]);
        }
    }
    for py in (by0..=by1).step_by(step_y as usize) {
        for px in [bx0, bx1] {
            let idx = ((py * fw + px) * 4) as usize;
            bg_b.push(frame.bgra[idx]);
            bg_g.push(frame.bgra[idx + 1]);
            bg_r.push(frame.bgra[idx + 2]);
        }
    }

    if bg_r.is_empty() {
        return ("#0f1420".to_string(), "#f8fafc".to_string());
    }

    bg_r.sort_unstable();
    bg_g.sort_unstable();
    bg_b.sort_unstable();
    let mid = bg_r.len() / 2;
    let br = bg_r[mid];
    let bg = bg_g[mid];
    let bb = bg_b[mid];

    // Find highest-contrast pixels inside the text box to estimate ink color
    let mut best_pixels: Vec<(u32, u8, u8, u8)> = Vec::new();
    let in_step_x = ((x1 - x0) / 18).max(1);
    let in_step_y = ((y1 - y0) / 10).max(1);
    for py in (y0..y1).step_by(in_step_y as usize) {
        for px in (x0..x1).step_by(in_step_x as usize) {
            let idx = ((py * fw + px) * 4) as usize;
            let b = frame.bgra[idx];
            let g = frame.bgra[idx + 1];
            let r = frame.bgra[idx + 2];
            let dist = (r as i32 - br as i32).unsigned_abs()
                + (g as i32 - bg as i32).unsigned_abs()
                + (b as i32 - bb as i32).unsigned_abs();
            if dist > 45 {
                best_pixels.push((dist, r, g, b));
            }
        }
    }

    let bg_lum = (0.299 * br as f64) + (0.587 * bg as f64) + (0.114 * bb as f64);
    let (fr, fg, fb) = if best_pixels.len() >= 3 {
        best_pixels.sort_unstable_by(|a, b| b.0.cmp(&a.0));
        let take_n = (best_pixels.len() / 3).max(2).min(best_pixels.len());
        let mut sr: u32 = 0;
        let mut sg: u32 = 0;
        let mut sb: u32 = 0;
        for &(_, r, g, b) in best_pixels.iter().take(take_n) {
            sr += r as u32;
            sg += g as u32;
            sb += b as u32;
        }
        (
            (sr / take_n as u32) as u8,
            (sg / take_n as u32) as u8,
            (sb / take_n as u32) as u8,
        )
    } else if bg_lum > 140.0 {
        (28, 24, 20)
    } else {
        (244, 246, 250)
    };

    // Guarantee crisp readable contrast between sampled bg and fg
    let fg_lum = (0.299 * fr as f64) + (0.587 * fg as f64) + (0.114 * fb as f64);
    let (final_fr, final_fg, final_fb) = if (bg_lum - fg_lum).abs() < 80.0 {
        if bg_lum > 135.0 {
            (26, 22, 18)
        } else {
            (246, 248, 252)
        }
    } else {
        (fr, fg, fb)
    };

    (
        format!("#{br:02x}{bg:02x}{bb:02x}"),
        format!("#{final_fr:02x}{final_fg:02x}{final_fb:02x}"),
    )
}

#[cfg(windows)]
mod win_impl {
    use super::CapturedFrame;
    use crate::models::WindowInfo;
    use std::ffi::c_void;
    use std::path::Path;
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM, POINT, RECT};
    use windows::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
        SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, SRCCOPY,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowRect,
        GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible, SetWindowDisplayAffinity, SM_CXSCREEN, SM_CYSCREEN,
        WINDOW_DISPLAY_AFFINITY,
    };

    const WDA_EXCLUDEFROMCAPTURE_FLAG: u32 = 0x00000011;

    struct DcGuard(HWND, HDC);
    impl Drop for DcGuard {
        fn drop(&mut self) {
            unsafe {
                ReleaseDC(self.0, self.1);
            }
        }
    }

    struct MemDcGuard(HDC);
    impl Drop for MemDcGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = DeleteDC(self.0);
            }
        }
    }

    struct BitmapGuard(HBITMAP);
    impl Drop for BitmapGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = DeleteObject(self.0);
            }
        }
    }

    fn process_exe_name(hwnd: HWND) -> String {
        let mut pid: u32 = 0;
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
        }
        if pid == 0 {
            return String::new();
        }
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) };
        let Ok(handle) = handle else {
            return String::new();
        };
        let mut buf = vec![0u16; 512];
        let mut len = buf.len() as u32;
        let ok = unsafe {
            QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_FORMAT(0),
                PWSTR(buf.as_mut_ptr()),
                &mut len,
            )
        };
        unsafe {
            let _ = CloseHandle(handle);
        }
        if ok.is_err() || len == 0 {
            return String::new();
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        Path::new(&full)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string()
    }

    fn is_ignored_system_exe(exe_name: &str) -> bool {
        let lower = exe_name.to_lowercase();
        matches!(
            lower.as_str(),
            "veyra-overlay-translator.exe"
                | "explorer.exe"
                | "textinputhost.exe"
                | "shellexperiencehost.exe"
                | "searchhost.exe"
                | "startmenuexperiencehost.exe"
                | "applicationframehost.exe"
        )
    }

    pub fn is_desktop_or_shell_foreground() -> bool {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            return true;
        }
        let exe = process_exe_name(hwnd).to_lowercase();
        exe.is_empty()
            || matches!(
                exe.as_str(),
                "explorer.exe"
                    | "veyra-overlay-translator.exe"
                    | "searchhost.exe"
                    | "shellexperiencehost.exe"
                    | "startmenuexperiencehost.exe"
            )
    }

    fn extract_window_info(hwnd: HWND) -> Option<WindowInfo> {
        unsafe {
            if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
                return None;
            }
            let title_len = GetWindowTextLengthW(hwnd);
            if title_len <= 0 {
                return None;
            }
            let mut title_buf = vec![0u16; (title_len + 1) as usize];
            let copied = GetWindowTextW(hwnd, &mut title_buf);
            if copied <= 0 {
                return None;
            }
            let title = String::from_utf16_lossy(&title_buf[..copied as usize])
                .trim()
                .to_string();
            if title.is_empty() || title.starts_with("Veyra") {
                return None;
            }
            let mut rect = RECT::default();
            if GetWindowRect(hwnd, &mut rect).is_err() {
                return None;
            }
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            if width < 180 || height < 120 {
                return None;
            }
            let exe_name = process_exe_name(hwnd);
            if is_ignored_system_exe(&exe_name) {
                return None;
            }
            Some(WindowInfo {
                hwnd: hwnd.0 as isize,
                title,
                exe_name,
                x: rect.left,
                y: rect.top,
                width,
                height,
            })
        }
    }

    /// Excludes the overlay window from Win32 BitBlt / DXGI screen capture
    /// so Veyra never captures or re-translates its own rendered subtitle cards.
    pub fn exclude_window_from_capture(hwnd_val: isize) -> bool {
        if hwnd_val == 0 {
            return false;
        }
        unsafe {
            SetWindowDisplayAffinity(
                HWND(hwnd_val as *mut c_void),
                WINDOW_DISPLAY_AFFINITY(WDA_EXCLUDEFROMCAPTURE_FLAG),
            )
            .is_ok()
        }
    }

    unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let list = &mut *(lparam.0 as *mut Vec<WindowInfo>);
        if let Some(info) = extract_window_info(hwnd) {
            list.push(info);
        }
        BOOL(1)
    }

    pub fn list_windows() -> Vec<WindowInfo> {
        let mut list = Vec::new();
        unsafe {
            let _ = EnumWindows(Some(enum_windows_proc), LPARAM(&mut list as *mut _ as isize));
        }
        list
    }

    pub fn get_foreground_window_info() -> Option<WindowInfo> {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            return None;
        }
        extract_window_info(hwnd)
    }

    pub fn get_window_rect_by_hwnd(hwnd_val: isize) -> Option<WindowInfo> {
        let hwnd = HWND(hwnd_val as *mut c_void);
        extract_window_info(hwnd)
    }

    pub fn get_primary_screen_size() -> (i32, i32) {
        unsafe {
            let w = GetSystemMetrics(SM_CXSCREEN).max(1280);
            let h = GetSystemMetrics(SM_CYSCREEN).max(720);
            (w, h)
        }
    }

    pub fn get_cursor_pos() -> (i32, i32) {
        let mut pt = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut pt);
        }
        (pt.x, pt.y)
    }

    pub fn capture_screen_region(
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> Result<CapturedFrame, String> {
        if width <= 8 || height <= 8 {
            return Err("Capture region is too small".to_string());
        }
        unsafe {
            let screen_dc = GetDC(HWND(std::ptr::null_mut()));
            if screen_dc.is_invalid() {
                return Err("GetDC(NULL) failed".to_string());
            }
            let _screen_guard = DcGuard(HWND(std::ptr::null_mut()), screen_dc);

            let mem_dc = CreateCompatibleDC(screen_dc);
            if mem_dc.is_invalid() {
                return Err("CreateCompatibleDC failed".to_string());
            }
            let _mem_guard = MemDcGuard(mem_dc);

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height, // top-down DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [Default::default()],
            };

            let mut bits_ptr: *mut c_void = std::ptr::null_mut();
            let hbitmap = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
                .map_err(|e| format!("CreateDIBSection failed: {e}"))?;
            let _bmp_guard = BitmapGuard(hbitmap);

            let old_obj = SelectObject(mem_dc, hbitmap);
            let blt_res = BitBlt(mem_dc, 0, 0, width, height, screen_dc, x, y, SRCCOPY);
            SelectObject(mem_dc, old_obj);
            blt_res.map_err(|e| format!("BitBlt failed: {e}"))?;

            if bits_ptr.is_null() {
                return Err("DIB bits pointer is null".to_string());
            }
            let byte_len = (width as usize) * (height as usize) * 4;
            let slice = std::slice::from_raw_parts(bits_ptr as *const u8, byte_len);
            Ok(CapturedFrame {
                width: width as u32,
                height: height as u32,
                bgra: slice.to_vec(),
            })
        }
    }
}

#[cfg(not(windows))]
mod win_impl {
    use super::CapturedFrame;
    use crate::models::WindowInfo;

    pub fn exclude_window_from_capture(_hwnd_val: isize) -> bool {
        false
    }
    pub fn is_desktop_or_shell_foreground() -> bool {
        false
    }
    pub fn list_windows() -> Vec<WindowInfo> {
        vec![]
    }
    pub fn get_foreground_window_info() -> Option<WindowInfo> {
        None
    }
    pub fn get_window_rect_by_hwnd(_hwnd_val: isize) -> Option<WindowInfo> {
        None
    }
    pub fn get_primary_screen_size() -> (i32, i32) {
        (1920, 1080)
    }
    pub fn get_cursor_pos() -> (i32, i32) {
        (960, 540)
    }
    pub fn capture_screen_region(
        _x: i32,
        _y: i32,
        _w: i32,
        _h: i32,
    ) -> Result<CapturedFrame, String> {
        Err("Screen capture is only implemented on Windows".to_string())
    }
}

pub use win_impl::{
    capture_screen_region, exclude_window_from_capture, get_cursor_pos, get_foreground_window_info,
    get_primary_screen_size, get_window_rect_by_hwnd, is_desktop_or_shell_foreground, list_windows,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upscales_and_samples_parchment_colors() {
        // 20x20 cream parchment frame (#e5dfd2) with dark ink pixels (#201a14) in center
        let w = 20u32;
        let h = 20u32;
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let idx = ((y * w + x) * 4) as usize;
                let is_ink = (6..=13).contains(&x) && (8..=11).contains(&y);
                if is_ink {
                    bgra[idx] = 0x14;
                    bgra[idx + 1] = 0x1a;
                    bgra[idx + 2] = 0x20;
                } else {
                    bgra[idx] = 0xd2;
                    bgra[idx + 1] = 0xdf;
                    bgra[idx + 2] = 0xe5;
                }
                bgra[idx + 3] = 255;
            }
        }
        let frame = CapturedFrame { width: w, height: h, bgra };
        let up = upscale_bgra_2x(&frame);
        assert_eq!(up.width, 40);
        assert_eq!(up.height, 40);

        let (bg, fg) = sample_box_colors(&frame, 0.25, 0.25, 0.5, 0.5);
        assert_eq!(bg, "#e5dfd2");
        assert_eq!(fg, "#201a14");
    }
}
