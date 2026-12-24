use crate::*;

pub type HWND = *mut c_void;

pub type HANDLE = *mut c_void;

pub type HINSTANCE = *mut c_void;

pub type HICON = *mut c_void;

pub type HCURSOR = *mut c_void;

pub type HBRUSH = *mut c_void;

pub type HPEN = *mut c_void;

pub type HFONT = *mut c_void;

pub type HGDIOBJ = *mut c_void;

pub type HDC = *mut c_void;

pub type HKEY = *mut c_void;

pub type WNDPROC = extern "system" fn(HWND, u32, usize, isize) -> isize;

pub type FARPROC = *const c_void;

#[link(name = "kernel32", kind = "raw-dylib")]

extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    pub fn ExitProcess(code: u32);
    pub fn GetModuleFileNameW(hmod: HINSTANCE, buf: *mut u16, size: u32) -> u32;
    pub fn CreateFileW(
        name: *const u16, access: u32, share: u32, sec: *const c_void,
        disp: u32, flags: u32, tmpl: HANDLE,
    ) -> HANDLE;
    pub fn CloseHandle(h: HANDLE) -> i32;
    pub fn CreateMutexW(attrs: *const c_void, initial: i32, name: *const u16) -> HANDLE;
    pub fn GetFileAttributesW(name: *const u16) -> u32;
    pub fn GetFileAttributesExW(name: *const u16, level: u32, data: *mut c_void) -> i32;
    pub fn SetFileAttributesW(name: *const u16, attrs: u32) -> i32;
    pub fn DeleteFileW(name: *const u16) -> i32;
    pub fn GetLastError() -> u32;
    pub fn GetStdHandle(n: u32) -> HANDLE;
    pub fn AttachConsole(pid: u32) -> i32;
    pub fn WriteConsoleW(h: HANDLE, buf: *const c_void, n: u32, written: *mut u32, res: *const c_void) -> i32;
    pub fn WriteFile(h: HANDLE, buf: *const c_void, n: u32, written: *mut u32, ov: *const c_void) -> i32;
    pub fn GetConsoleMode(h: HANDLE, mode: *mut u32) -> i32;
    pub fn MultiByteToWideChar(
        cp: u32, flags: u32, src: *const i8, srclen: i32, dst: *mut u16, dstlen: i32,
    ) -> i32;
    pub fn ExpandEnvironmentStringsW(src: *const u16, dst: *mut u16, size: u32) -> u32;
    pub fn GlobalAlloc(flags: u32, bytes: usize) -> HANDLE;
    pub fn GlobalLock(hmem: HANDLE) -> *mut c_void;
    pub fn GlobalUnlock(hmem: HANDLE) -> i32;
    pub fn GlobalFree(hmem: HANDLE) -> HANDLE;
    pub fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
    pub fn GetExitCodeProcess(h: HANDLE, code: *mut u32) -> i32;
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    pub fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        exstyle: u32, class: *const u16, title: *const u16, style: u32,
        x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: HANDLE,
        inst: HINSTANCE, param: *const c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    pub fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    pub fn UpdateWindow(hwnd: HWND) -> i32;
    pub fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    pub fn TranslateMessage(msg: *const MSG) -> i32;
    pub fn DispatchMessageW(msg: *const MSG) -> isize;
    pub fn PostQuitMessage(code: i32);
    pub fn SendMessageW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    pub fn SetWindowTextW(hwnd: HWND, text: *const u16) -> i32;
    pub fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    pub fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn DestroyWindow(hwnd: HWND) -> i32;
    pub fn LoadCursorW(inst: HINSTANCE, name: *const u16) -> HCURSOR;
    pub fn LoadIconW(inst: HINSTANCE, name: *const u16) -> HICON;
    pub fn LoadImageW(inst: HINSTANCE, name: *const u16, ty: u32, cx: i32, cy: i32, fu_load: u32) -> *mut c_void;
    pub fn MessageBoxW(hwnd: HWND, text: *const u16, cap: *const u16, ty: u32) -> i32;
    pub fn SetWindowLongPtrW(hwnd: HWND, idx: i32, val: isize) -> isize;
    pub fn GetWindowLongPtrW(hwnd: HWND, idx: i32) -> isize;
    pub fn CallWindowProcW(proc: isize, hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    pub fn GetClientRect(hwnd: HWND, rc: *mut RECT) -> i32;
    pub fn InvalidateRect(hwnd: HWND, rc: *const RECT, erase: i32) -> i32;
    pub fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> i32;
    pub fn FillRect(hdc: HDC, rc: *const RECT, br: HBRUSH) -> i32;
    pub fn DrawTextW(hdc: HDC, text: *const u16, len: i32, rc: *mut RECT, fmt: u32) -> i32;
    pub fn TrackMouseEvent(tme: *mut TRACKMOUSEEVENT) -> i32;
    pub fn GetSystemMetrics(idx: i32) -> i32;
    pub fn SetProcessDPIAware() -> i32;
    pub fn GetDC(hwnd: HWND) -> HDC;
    pub fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    pub fn AdjustWindowRectEx(rc: *mut RECT, style: u32, menu: i32, exstyle: u32) -> i32;
    pub fn GetKeyState(vk: i32) -> i16;
    pub fn SendMessageTimeoutW(
        hwnd: HWND, msg: u32, wp: usize, lp: isize, flags: u32, timeout: u32, result: *mut usize,
    ) -> isize;
    pub fn GetWindowRect(hwnd: HWND, rc: *mut RECT) -> i32;
    pub fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, winini: u32) -> i32;
    pub fn SetCursor(cur: HCURSOR) -> HCURSOR;
    pub fn OpenClipboard(hwnd: HWND) -> i32;
    pub fn EmptyClipboard() -> i32;
    pub fn SetClipboardData(format: u32, mem: HANDLE) -> HANDLE;
    pub fn CloseClipboard() -> i32;
    pub fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    pub fn ScreenToClient(hwnd: HWND, pt: *mut POINT) -> i32;
    pub fn SetForegroundWindow(hwnd: HWND) -> i32;
    pub fn GetCursorPos(pt: *mut POINT) -> i32;
    pub fn CreatePopupMenu() -> *mut c_void;
    pub fn AppendMenuW(menu: *mut c_void, flags: u32, id: usize, item: *const u16) -> i32;
    pub fn TrackPopupMenu(menu: *mut c_void, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const c_void) -> i32;
    pub fn DestroyMenu(menu: *mut c_void) -> i32;
    pub fn FindWindowW(class: *const u16, title: *const u16) -> HWND;
    pub fn FindWindowExW(parent: HWND, after: HWND, class: *const u16, title: *const u16) -> HWND;
    pub fn PostMessageW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> i32;
    pub fn RegisterWindowMessageW(name: *const u16) -> u32;
}

#[link(name = "gdi32", kind = "raw-dylib")]
extern "system" {
    pub fn CreateFontW(
        height: i32, width: i32, esc: i32, ori: i32, weight: i32, italic: u32, underline: u32,
        strike: u32, charset: u32, out_prec: u32, clip_prec: u32, quality: u32, pitch: u32,
        face: *const u16,
    ) -> HFONT;
    pub fn CreateSolidBrush(color: u32) -> HBRUSH;
    pub fn CreatePen(style: i32, width: i32, color: u32) -> HPEN;
    pub fn SelectObject(hdc: HDC, obj: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(obj: HGDIOBJ) -> i32;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetTextColor(hdc: HDC, color: u32) -> u32;
    pub fn SetBkColor(hdc: HDC, color: u32) -> u32;
    pub fn RoundRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    pub fn Rectangle(hdc: HDC, l: i32, t: i32, r: i32, b: i32) -> i32;
    pub fn MoveToEx(hdc: HDC, x: i32, y: i32, pt: *mut POINT) -> i32;
    pub fn LineTo(hdc: HDC, x: i32, y: i32) -> i32;
    pub fn GetDeviceCaps(hdc: HDC, idx: i32) -> i32;
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn CreateCompatibleBitmap(hdc: HDC, w: i32, h: i32) -> HGDIOBJ;
    pub fn BitBlt(dst: HDC, x: i32, y: i32, w: i32, h: i32, src: HDC, sx: i32, sy: i32, rop: u32) -> i32;
    pub fn DeleteDC(hdc: HDC) -> i32;
}
#[link(name = "shell32", kind = "raw-dylib")]
extern "system" {
    pub fn SHChangeNotify(event: i32, flags: u32, item1: *const c_void, item2: *const c_void);
    pub fn SHBrowseForFolderW(bi: *mut BROWSEINFOW) -> *mut c_void;
    pub fn SHGetPathFromIDListW(pidl: *const c_void, path: *mut u16) -> i32;
    pub fn Shell_NotifyIconW(msg: u32, data: *const NOTIFYICONDATAW) -> i32;
    pub fn ShellExecuteExW(info: *mut SHELLEXECUTEINFOW) -> i32;
    pub fn ShellExecuteW(hwnd: HWND, verb: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> i32;
}

#[link(name = "urlmon", kind = "raw-dylib")]
extern "system" {
    pub fn URLDownloadToFileW(caller: *mut c_void, url: *const u16, file: *const u16, reserved: u32, cb: *mut c_void) -> i32;
}

#[link(name = "dwmapi", kind = "raw-dylib")]
extern "system" {
    pub fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, pv: *const c_void, size: u32) -> i32;
}

#[link(name = "comdlg32", kind = "raw-dylib")]
extern "system" {
    pub fn GetOpenFileNameW(ofn: *mut OPENFILENAMEW) -> i32;
}

#[link(name = "ole32", kind = "raw-dylib")]
extern "system" {
    pub fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
    pub fn CoUninitialize();
    pub fn CoTaskMemFree(pv: *const c_void);
}

#[link(name = "advapi32", kind = "raw-dylib")]
extern "system" {
    pub fn RegCreateKeyExW(
        hkey: HKEY, sub: *const u16, reserved: u32, class: *const u16, options: u32,
        sam: u32, sa: *const c_void, result: *mut HKEY, disp: *mut u32,
    ) -> i32;
    pub fn RegOpenKeyExW(hkey: HKEY, sub: *const u16, options: u32, sam: u32, result: *mut HKEY) -> i32;
    pub fn RegSetValueExW(hkey: HKEY, name: *const u16, reserved: u32, ty: u32, data: *const u8, size: u32) -> i32;
    pub fn RegDeleteTreeW(hkey: HKEY, sub: *const u16) -> i32;
    pub fn RegDeleteValueW(hkey: HKEY, name: *const u16) -> i32;
    pub fn RegCloseKey(hkey: HKEY) -> i32;
    pub fn RegGetValueW(
        hkey: HKEY, sub: *const u16, name: *const u16, flags: u32, ty: *mut u32,
        data: *mut c_void, size: *mut u32,
    ) -> i32;
    pub fn RegEnumKeyExW(
        hkey: HKEY, idx: u32, name: *mut u16, name_len: *mut u32, reserved: *mut u32,
        class: *mut u16, class_len: *mut u32, ft: *mut c_void,
    ) -> i32;
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    pub fn WindowFromPoint(pt: POINT) -> HWND;
    pub fn GetParent(hwnd: HWND) -> HWND;
    pub fn GetAncestor(hwnd: HWND, flags: u32) -> HWND;
    pub fn GetClassNameW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    pub fn IsIconic(hwnd: HWND) -> i32;
    pub fn GetDpiForWindow(hwnd: HWND) -> u32;
    pub fn PeekMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32, remove: u32) -> i32;
    pub fn SetTimer(hwnd: HWND, n_id_event: usize, u_elapse: u32, lp_timer_func: *const c_void) -> usize;
    pub fn KillTimer(hwnd: HWND, n_id_event: usize) -> i32;
    pub fn ClientToScreen(hwnd: HWND, lp_point: *mut POINT) -> i32;
}

#[repr(C)]
pub struct SIZE { pub cx: i32, pub cy: i32 }

#[link(name = "gdi32", kind = "raw-dylib")]
extern "system" {
    pub fn GetTextExtentPoint32W(hdc: HDC, lp_string: *const u16, cb: i32, lp_size: *mut SIZE) -> i32;
}

#[link(name = "ole32", kind = "raw-dylib")]
extern "system" {
    pub fn CoCreateInstance(rclsid: *const GUID, outer: *mut c_void, clsctx: u32, riid: *const GUID, ppv: *mut *mut c_void) -> i32;
}

#[link(name = "oleaut32", kind = "raw-dylib")]
extern "system" {
    pub fn SysFreeString(bstr: *mut u16);
    pub fn VariantClear(pvarg: *mut VARIANT);
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> HANDLE;
}


#[repr(C)]
pub struct POINT { pub x: i32, pub y: i32 }

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct RECT { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }

#[repr(C)]
pub struct MSG { pub hwnd: HWND, pub message: u32, pub wparam: usize, pub lparam: isize, pub time: u32, pub pt: POINT }

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC, pub erase: i32, pub rc_paint: RECT, pub restore: i32, pub inc_update: i32, pub reserved: [u8; 32],
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cb_size: u32, pub style: u32, pub wnd_proc: usize, pub cls_extra: i32, pub wnd_extra: i32,
    pub inst: HINSTANCE, pub icon: HICON, pub cursor: HCURSOR, pub background: HBRUSH,
    pub menu_name: *const u16, pub class_name: *const u16, pub icon_sm: HICON,
}

#[repr(C)]
pub struct TRACKMOUSEEVENT { pub cb_size: u32, pub flags: u32, pub hwnd: HWND, pub hover_time: u32 }

#[repr(C)]
#[allow(dead_code)]
pub struct SHELLEXECUTEINFOW {
    pub cb_size: u32, pub f_mask: u32, pub hwnd: HWND,
    pub lp_verb: *const u16, pub lp_file: *const u16, pub lp_parameters: *const u16, pub lp_directory: *const u16,
    pub n_show: i32, pub h_inst_app: HINSTANCE, pub lp_id_list: *mut c_void, pub lp_class: *const u16,
    pub hkey_class: HKEY, pub dw_hot_key: u32, pub h_icon_or_monitor: HANDLE, pub h_process: HANDLE,
}

#[cfg(target_pointer_width = "64")]
pub const _: () = assert!(std::mem::size_of::<SHELLEXECUTEINFOW>() == 112);

#[repr(C)]
pub struct OPENFILENAMEW {
    pub l_struct_size: u32,
    pub hwnd_owner: HWND,
    pub h_instance: HINSTANCE,
    pub lpstr_filter: *const u16,
    pub lpstr_custom_filter: *mut u16,
    pub n_max_cust_filter: u32,
    pub n_filter_index: u32,
    pub lpstr_file: *mut u16,
    pub n_max_file: u32,
    pub lpstr_file_title: *mut u16,
    pub n_max_file_title: u32,
    pub lpstr_initial_dir: *const u16,
    pub lpstr_title: *const u16,
    pub flags: u32,
    pub n_file_offset: u16,
    pub n_file_extension: u16,
    pub lpstr_def_ext: *const u16,
    pub l_cust_data: isize,
    pub lpfn_hook: *const c_void,
    pub lp_template_name: *const u16,
    pub pv_reserved: *mut c_void,
    pub dw_reserved: u32,
    pub flags_ex: u32,
}

#[repr(C)]
pub struct BROWSEINFOW {
    pub hwnd_owner: HWND,
    pub pidl_root: *const c_void,
    pub psz_display_name: *mut u16,
    pub lpsz_title: *const u16,
    pub ul_flags: u32,
    pub lpfn: *const c_void,
    pub l_param: isize,
    pub i_image: i32,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cb_size: u32,
    pub hwnd: HWND,
    pub u_id: u32,
    pub u_flags: u32,
    pub u_callback_message: u32,
    pub h_icon: HICON,
    pub sz_tip: [u16; 128],
    pub dw_state: u32,
    pub dw_state_mask: u32,
    pub sz_info: [u16; 256],
    pub u_version: u32,
    pub sz_info_title: [u16; 64],
    pub dw_info_flags: u32,
    pub guid_item: [u8; 16],
    pub h_balloon_icon: HICON,
}

pub const _: () = assert!(std::mem::size_of::<NOTIFYICONDATAW>() == 976);


pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn attach_console() {
    unsafe {
        AttachConsole(u32::MAX);
    }
}

pub fn console_out(s: &str) {
    unsafe {
        let h = GetStdHandle(0xFFFF_FFF5); // STD_OUTPUT_HANDLE = -11
        if h.is_null() || h == (-1isize) as HANDLE {
            return;
        }
        let mut mode: u32 = 0;
        if GetConsoleMode(h, &mut mode) != 0 {
            let w: Vec<u16> = s.encode_utf16().collect();
            let mut written: u32 = 0;
            WriteConsoleW(h, w.as_ptr() as *const c_void, w.len() as u32, &mut written, null());
        } else {
            let mut written: u32 = 0;
            WriteFile(h, s.as_ptr() as *const c_void, s.len() as u32, &mut written, null());
        }
    }
}

pub fn msgbox_err_owner(owner: HWND, text: &str) {
    unsafe {
        let t = wide(text);
        let c = wide("文件夹备注");
        MessageBoxW(owner, t.as_ptr(), c.as_ptr(), 0x10); // MB_ICONERROR
    }
}

pub fn msgbox_err(text: &str) {
    msgbox_err_owner(null_mut(), text);
}

pub fn confirm_yes(owner: HWND, text: &str, caption: &str) -> bool {
    unsafe {
        let t = wide(text);
        let c = wide(caption);
        MessageBoxW(owner, t.as_ptr(), c.as_ptr(), 0x4 | 0x30 /*MB_YESNO|MB_ICONWARNING*/) == 6 /*IDYES*/
    }
}


#[repr(C)]
#[derive(Clone, Copy)]
pub struct GUID { pub d1: u32, pub d2: u16, pub d3: u16, pub d4: [u8; 8] }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VARIANT {
    pub vt: u16,
    pub r1: u16,
    pub r2: u16,
    pub r3: u16,
    pub data: [usize; 2],
}

pub const _: () = assert!(std::mem::size_of::<VARIANT>() == 24);

#[repr(C)]
pub struct DISPPARAMS {
    pub rgvarg: *mut VARIANT,
    pub rgdispid_named_args: *mut i32,
    pub c_args: u32,
    pub c_named_args: u32,
}

pub fn variant_empty() -> VARIANT { VARIANT { vt: 0, r1: 0, r2: 0, r3: 0, data: [0, 0] } }

pub fn variant_i4(v: i32) -> VARIANT {
    let mut x = variant_empty();
    x.vt = 3;
    x.data[0] = v as u32 as usize;
    x
}

pub unsafe fn com_fn<T: Copy>(p: *mut c_void, idx: usize) -> T {
    let vt = *(p as *const *const usize);
    let fp = *vt.add(idx);
    std::mem::transmute_copy::<usize, T>(&fp)
}

pub unsafe fn com_release(p: *mut c_void) {
    if p.is_null() {
        return;
    }
    let f: unsafe extern "system" fn(*mut c_void) -> u32 = com_fn(p, 2);
    f(p);
}

pub unsafe fn variant_bstr_value(v: &VARIANT) -> Option<String> {
    if v.vt != 8 {
        return None;
    }
    let p = v.data[0] as *const u16;
    if p.is_null() {
        return None;
    }
    let mut len = 0usize;
    while len < 8192 && *p.add(len) != 0 {
        len += 1;
    }
    Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, len)))
}

pub unsafe fn variant_int(v: &VARIANT) -> Option<i64> {
    match v.vt {
        2 => Some(v.data[0] as u16 as i16 as i64),
        3 => Some(v.data[0] as u32 as i32 as i64),
        20 | 21 => Some(v.data[0] as i64),
        _ => None,
    }
}

/// 通过 IDispatch 调用属性/方法（flags：2=PROPERTYGET，3=METHOD|PROPERTYGET）
pub unsafe fn disp_invoke(idisp: *mut c_void, name: &str, args: &[VARIANT], flags: u16) -> Option<VARIANT> {
    if idisp.is_null() {
        return None;
    }
    let getids: unsafe extern "system" fn(*mut c_void, *const GUID, *const *const u16, u32, u32, *mut i32) -> i32 = com_fn(idisp, 5);
    let wname = wide(name);
    let names: [*const u16; 1] = [wname.as_ptr()];
    let mut dispid: i32 = 0;
    if getids(idisp, &GUID_NULL, names.as_ptr(), 1, 0x0400, &mut dispid) < 0 {
        return None;
    }
    let invoke: unsafe extern "system" fn(*mut c_void, i32, *const GUID, u32, u16, *mut DISPPARAMS, *mut VARIANT, *mut c_void, *mut u32) -> i32 = com_fn(idisp, 6);
    let mut rev: Vec<VARIANT> = args.iter().rev().cloned().collect();
    let mut dp = DISPPARAMS {
        rgvarg: if rev.is_empty() { null_mut() } else { rev.as_mut_ptr() },
        rgdispid_named_args: null_mut(),
        c_args: rev.len() as u32,
        c_named_args: 0,
    };
    let mut res = variant_empty();
    let hr = invoke(idisp, dispid, &GUID_NULL, 0x0400, flags, &mut dp, &mut res, null_mut(), null_mut());
    if hr < 0 { None } else { Some(res) }
}

pub fn utf16le_lossy(bytes: &[u8]) -> String {
    let mut units: Vec<u16> = Vec::with_capacity(bytes.len() / 2);
    for ch in bytes.chunks_exact(2) {
        units.push(u16::from_le_bytes([ch[0], ch[1]]));
    }
    String::from_utf16_lossy(&units)
}

#[repr(C)]
pub struct GdiplusStartupInput {
    pub version: u32,
    pub debug_event_callback: *const c_void,
    pub suppress_background_thread: i32,
    pub suppress_external_codecs: i32,
}

#[link(name = "gdiplus")]
extern "system" {
    pub fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> i32;
    pub fn GdiplusShutdown(token: usize);
    pub fn GdipCreateFromHDC(hdc: HDC, g: *mut *mut c_void) -> i32;
    pub fn GdipDeleteGraphics(g: *mut c_void);
    pub fn GdipSetSmoothingMode(g: *mut c_void, mode: i32) -> i32;
    pub fn GdipCreatePath(fill_mode: i32, p: *mut *mut c_void) -> i32;
    pub fn GdipDeletePath(p: *mut c_void);
    pub fn GdipResetPath(p: *mut c_void) -> i32;
    pub fn GdipAddPathArc(p: *mut c_void, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> i32;
    pub fn GdipAddPathRectangle(p: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub fn GdipClosePathFigure(p: *mut c_void) -> i32;
    pub fn GdipFillPath(g: *mut c_void, b: *mut c_void, p: *mut c_void) -> i32;
    pub fn GdipDrawPath(g: *mut c_void, pen: *mut c_void, p: *mut c_void) -> i32;
    pub fn GdipCreateSolidFill(argb: u32, b: *mut *mut c_void) -> i32;
    pub fn GdipCreatePen1(argb: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    pub fn GdipSetPenStartCap(pen: *mut c_void, cap: i32) -> i32;
    pub fn GdipSetPenEndCap(pen: *mut c_void, cap: i32) -> i32;
    pub fn GdipSetPenLineJoin(pen: *mut c_void, join: i32) -> i32;
    pub fn GdipDrawLine(g: *mut c_void, pen: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    pub fn GdipFillEllipse(g: *mut c_void, b: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
}

#[link(name = "winmm")]
extern "system" {
    pub fn timeBeginPeriod(period: u32) -> u32;
    pub fn timeEndPeriod(period: u32) -> u32;
}

thread_local! {
    pub static GP_CUR: std::cell::Cell<*mut c_void> = std::cell::Cell::new(std::ptr::null_mut());
}

pub fn copy_text_clipboard(hwnd: HWND, text: &str) -> bool {
    let w = wide(text);
    let bytes = w.len() * 2;
    unsafe {
        let hmem = GlobalAlloc(0x0002 /*GMEM_MOVEABLE*/, bytes);
        if hmem.is_null() {
            return false;
        }
        let ptr = GlobalLock(hmem);
        if ptr.is_null() {
            GlobalFree(hmem);
            return false;
        }
        std::ptr::copy_nonoverlapping(w.as_ptr() as *const u8, ptr as *mut u8, bytes);
        GlobalUnlock(hmem);
        let mut ok = false;
        let mut opened = false;
        for _ in 0..8 {
            if OpenClipboard(hwnd) != 0 {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        if opened {
            EmptyClipboard();
            if !SetClipboardData(13 /*CF_UNICODETEXT*/, hmem).is_null() {
                ok = true; // 所有权移交给剪贴板
            }
            CloseClipboard();
        }
        if !ok {
            GlobalFree(hmem);
        }
        ok
    }
}

pub fn current_exe() -> String {
    unsafe {
        let mut buf: Vec<u16> = vec![0; 1024];
        let n = GetModuleFileNameW(null_mut(), buf.as_mut_ptr(), buf.len() as u32);
        String::from_utf16_lossy(&buf[..n as usize])
    }
}

/// 从 exe 自身资源加载应用图标（LR_SHARED 共享句柄无需 DestroyIcon），缺失时回退系统图标
pub unsafe fn app_icon(sm: bool) -> HICON {
    let inst = GetModuleHandleW(null_mut());
    let (cx, cy) = if sm {
        (GetSystemMetrics(SM_CXSMICON_APP), GetSystemMetrics(SM_CYSMICON_APP))
    } else {
        (GetSystemMetrics(SM_CXICON_APP), GetSystemMetrics(SM_CYICON_APP))
    };
    let h = LoadImageW(inst, APP_ICON_ID as *const u16, IMAGE_ICON, cx, cy, LR_SHARED) as HICON;
    if h.is_null() {
        LoadIconW(null_mut(), IDI_APPLICATION as *const u16)
    } else {
        h
    }
}


// ---- v1.4 补充 Win32 FFI 与结构体（独立 extern 块，不与上方声明冲突） ----
#[repr(C)]
pub struct MINMAXINFO {
    pub pt_reserved: POINT,
    pub pt_max_size: POINT,
    pub pt_max_position: POINT,
    pub pt_min_track_size: POINT,
    pub pt_max_track_size: POINT,
}

#[repr(C)]
pub struct KBDLLHOOKSTRUCT {
    pub vk_code: u32,
    pub scan_code: u32,
    pub flags: u32,
    pub time: u32,
    pub extra_info: usize,
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
    pub fn RegisterHotKey(hwnd: HWND, id: i32, modifiers: u32, vk: u32) -> i32;
    pub fn UnregisterHotKey(hwnd: HWND, id: i32) -> i32;
    pub fn SetWindowsHookExW(idHook: i32, lpfn: usize, hMod: HINSTANCE, dwThreadId: u32) -> HANDLE;
    pub fn UnhookWindowsHookEx(hhk: HANDLE) -> i32;
    pub fn CallNextHookEx(hhk: HANDLE, nCode: i32, wParam: usize, lParam: isize) -> isize;
    pub fn BringWindowToTop(hwnd: HWND) -> i32;
    pub fn GetForegroundWindow() -> HWND;
    pub fn IsWindowVisible(hwnd: HWND) -> i32;
}

#[link(name = "comdlg32", kind = "raw-dylib")]
extern "system" {
    pub fn GetSaveFileNameW(ofn: *mut OPENFILENAMEW) -> i32;
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    pub fn GetLogicalDrives() -> u32;
    pub fn GetDriveTypeW(root_path_name: *const u16) -> u32;
    pub fn GetTickCount64() -> u64;
}
#[link(name = "gdi32", kind = "raw-dylib")]
extern "system" {
    pub fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    pub fn GetStockObject(i: i32) -> HGDIOBJ;
}

// ---- 无边框原生缩放（NCCALCSIZE + NCHITTEST）辅助 FFI ----
#[repr(C)]
pub struct MONITORINFO {
    pub cb_size: u32,
    pub rc_monitor: RECT,
    pub rc_work: RECT,
    pub dw_flags: u32,
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    pub fn IsZoomed(hwnd: HWND) -> i32;
    pub fn MonitorFromWindow(hwnd: HWND, dwflags: u32) -> HANDLE;
    pub fn GetMonitorInfoW(hmon: HANDLE, lpmi: *mut MONITORINFO) -> i32;
}