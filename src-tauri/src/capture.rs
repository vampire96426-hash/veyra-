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
