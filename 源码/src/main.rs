// FolderRemark - 给 Windows 文件夹添加备注（写入 desktop.ini 的 InfoTip）
// 纯 Rust + Win32 raw-dylib，无第三方依赖。
#![cfg_attr(not(test), windows_subsystem = "windows")]
#![allow(non_snake_case, clippy::upper_case_acronyms)]

use core::ffi::c_void;
use core::ptr::{null, null_mut};

type HWND = *mut c_void;
type HANDLE = *mut c_void;
type HINSTANCE = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HBRUSH = *mut c_void;
type HPEN = *mut c_void;
type HFONT = *mut c_void;
type HGDIOBJ = *mut c_void;
type HDC = *mut c_void;
type HKEY = *mut c_void;
type WNDPROC = extern "system" fn(HWND, u32, usize, isize) -> isize;
type FARPROC = *const c_void;

const HKEY_CURRENT_USER: HKEY = 0x80000001usize as HKEY;
const HKEY_LOCAL_MACHINE: HKEY = 0x80000002usize as HKEY;

// ---------------- FFI ----------------
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn GetModuleFileNameW(hmod: HINSTANCE, buf: *mut u16, size: u32) -> u32;
    fn CreateFileW(
        name: *const u16, access: u32, share: u32, sec: *const c_void,
        disp: u32, flags: u32, tmpl: HANDLE,
    ) -> HANDLE;
    fn CloseHandle(h: HANDLE) -> i32;
    fn CreateMutexW(attrs: *const c_void, initial: i32, name: *const u16) -> HANDLE;
    fn GetFileAttributesW(name: *const u16) -> u32;
    fn SetFileAttributesW(name: *const u16, attrs: u32) -> i32;
    fn DeleteFileW(name: *const u16) -> i32;
    fn GetLastError() -> u32;
    fn GetStdHandle(n: u32) -> HANDLE;
    fn AttachConsole(pid: u32) -> i32;
    fn WriteConsoleW(h: HANDLE, buf: *const c_void, n: u32, written: *mut u32, res: *const c_void) -> i32;
    fn WriteFile(h: HANDLE, buf: *const c_void, n: u32, written: *mut u32, ov: *const c_void) -> i32;
    fn GetConsoleMode(h: HANDLE, mode: *mut u32) -> i32;
    fn MultiByteToWideChar(
        cp: u32, flags: u32, src: *const i8, srclen: i32, dst: *mut u16, dstlen: i32,
    ) -> i32;
    fn ExpandEnvironmentStringsW(src: *const u16, dst: *mut u16, size: u32) -> u32;
    fn GlobalAlloc(flags: u32, bytes: usize) -> HANDLE;
    fn GlobalLock(hmem: HANDLE) -> *mut c_void;
    fn GlobalUnlock(hmem: HANDLE) -> i32;
    fn GlobalFree(hmem: HANDLE) -> HANDLE;
    fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
    fn GetExitCodeProcess(h: HANDLE, code: *mut u32) -> i32;
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        exstyle: u32, class: *const u16, title: *const u16, style: u32,
        x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: HANDLE,
        inst: HINSTANCE, param: *const c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: HWND) -> i32;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn DispatchMessageW(msg: *const MSG) -> isize;
    fn PostQuitMessage(code: i32);
    fn SendMessageW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    fn SetWindowTextW(hwnd: HWND, text: *const u16) -> i32;
    fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    fn SetFocus(hwnd: HWND) -> HWND;
    fn DestroyWindow(hwnd: HWND) -> i32;
    fn LoadCursorW(inst: HINSTANCE, name: *const u16) -> HCURSOR;
    fn LoadIconW(inst: HINSTANCE, name: *const u16) -> HICON;
    fn MessageBoxW(hwnd: HWND, text: *const u16, cap: *const u16, ty: u32) -> i32;
    fn SetWindowLongPtrW(hwnd: HWND, idx: i32, val: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: HWND, idx: i32) -> isize;
    fn CallWindowProcW(proc: isize, hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    fn GetClientRect(hwnd: HWND, rc: *mut RECT) -> i32;
    fn InvalidateRect(hwnd: HWND, rc: *const RECT, erase: i32) -> i32;
    fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> i32;
    fn FillRect(hdc: HDC, rc: *const RECT, br: HBRUSH) -> i32;
    fn DrawTextW(hdc: HDC, text: *const u16, len: i32, rc: *mut RECT, fmt: u32) -> i32;
    fn TrackMouseEvent(tme: *mut TRACKMOUSEEVENT) -> i32;
    fn GetSystemMetrics(idx: i32) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn GetDC(hwnd: HWND) -> HDC;
    fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    fn AdjustWindowRectEx(rc: *mut RECT, style: u32, menu: i32, exstyle: u32) -> i32;
    fn GetKeyState(vk: i32) -> i16;
    fn SendMessageTimeoutW(
        hwnd: HWND, msg: u32, wp: usize, lp: isize, flags: u32, timeout: u32, result: *mut usize,
    ) -> isize;
    fn GetWindowRect(hwnd: HWND, rc: *mut RECT) -> i32;
    fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, winini: u32) -> i32;
    fn SetCursor(cur: HCURSOR) -> HCURSOR;
    fn OpenClipboard(hwnd: HWND) -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, mem: HANDLE) -> HANDLE;
    fn CloseClipboard() -> i32;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn ScreenToClient(hwnd: HWND, pt: *mut POINT) -> i32;
    fn SetForegroundWindow(hwnd: HWND) -> i32;
    fn GetCursorPos(pt: *mut POINT) -> i32;
    fn CreatePopupMenu() -> *mut c_void;
    fn AppendMenuW(menu: *mut c_void, flags: u32, id: usize, item: *const u16) -> i32;
    fn TrackPopupMenu(menu: *mut c_void, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const c_void) -> i32;
    fn DestroyMenu(menu: *mut c_void) -> i32;
    fn FindWindowW(class: *const u16, title: *const u16) -> HWND;
    fn PostMessageW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> i32;
    fn RegisterWindowMessageW(name: *const u16) -> u32;
}

#[link(name = "gdi32", kind = "raw-dylib")]
extern "system" {
    fn CreateFontW(
        height: i32, width: i32, esc: i32, ori: i32, weight: i32, italic: u32, underline: u32,
        strike: u32, charset: u32, out_prec: u32, clip_prec: u32, quality: u32, pitch: u32,
        face: *const u16,
    ) -> HFONT;
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn CreatePen(style: i32, width: i32, color: u32) -> HPEN;
    fn SelectObject(hdc: HDC, obj: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(obj: HGDIOBJ) -> i32;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn SetBkColor(hdc: HDC, color: u32) -> u32;
    fn RoundRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    fn Rectangle(hdc: HDC, l: i32, t: i32, r: i32, b: i32) -> i32;
    fn MoveToEx(hdc: HDC, x: i32, y: i32, pt: *mut POINT) -> i32;
    fn LineTo(hdc: HDC, x: i32, y: i32) -> i32;
    fn GetDeviceCaps(hdc: HDC, idx: i32) -> i32;
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn CreateCompatibleBitmap(hdc: HDC, w: i32, h: i32) -> HGDIOBJ;
    fn BitBlt(dst: HDC, x: i32, y: i32, w: i32, h: i32, src: HDC, sx: i32, sy: i32, rop: u32) -> i32;
    fn DeleteDC(hdc: HDC) -> i32;
}

#[link(name = "shell32", kind = "raw-dylib")]
extern "system" {
    fn SHChangeNotify(event: i32, flags: u32, item1: *const c_void, item2: *const c_void);
    fn SHBrowseForFolderW(bi: *mut BROWSEINFOW) -> *mut c_void;
    fn SHGetPathFromIDListW(pidl: *const c_void, path: *mut u16) -> i32;
    fn Shell_NotifyIconW(msg: u32, data: *const NOTIFYICONDATAW) -> i32;
    fn ShellExecuteExW(info: *mut SHELLEXECUTEINFOW) -> i32;
    fn ShellExecuteW(hwnd: HWND, verb: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> i32;
}

#[link(name = "urlmon", kind = "raw-dylib")]
extern "system" {
    fn URLDownloadToFileW(caller: *mut c_void, url: *const u16, file: *const u16, reserved: u32, cb: *mut c_void) -> i32;
}

#[link(name = "dwmapi", kind = "raw-dylib")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, pv: *const c_void, size: u32) -> i32;
}

#[link(name = "comdlg32", kind = "raw-dylib")]
extern "system" {
    fn GetOpenFileNameW(ofn: *mut OPENFILENAMEW) -> i32;
}

#[link(name = "ole32", kind = "raw-dylib")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
    fn CoUninitialize();
    fn CoTaskMemFree(pv: *const c_void);
}

#[link(name = "advapi32", kind = "raw-dylib")]
extern "system" {
    fn RegCreateKeyExW(
        hkey: HKEY, sub: *const u16, reserved: u32, class: *const u16, options: u32,
        sam: u32, sa: *const c_void, result: *mut HKEY, disp: *mut u32,
    ) -> i32;
    fn RegOpenKeyExW(hkey: HKEY, sub: *const u16, options: u32, sam: u32, result: *mut HKEY) -> i32;
    fn RegSetValueExW(hkey: HKEY, name: *const u16, reserved: u32, ty: u32, data: *const u8, size: u32) -> i32;
    fn RegDeleteTreeW(hkey: HKEY, sub: *const u16) -> i32;
    fn RegDeleteValueW(hkey: HKEY, name: *const u16) -> i32;
    fn RegCloseKey(hkey: HKEY) -> i32;
    fn RegGetValueW(
        hkey: HKEY, sub: *const u16, name: *const u16, flags: u32, ty: *mut u32,
        data: *mut c_void, size: *mut u32,
    ) -> i32;
    fn RegEnumKeyExW(
        hkey: HKEY, idx: u32, name: *mut u16, name_len: *mut u32, reserved: *mut u32,
        class: *mut u16, class_len: *mut u32, ft: *mut c_void,
    ) -> i32;
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn WindowFromPoint(pt: POINT) -> HWND;
    fn GetAncestor(hwnd: HWND, flags: u32) -> HWND;
    fn GetClassNameW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    fn IsIconic(hwnd: HWND) -> i32;
    fn GetDpiForWindow(hwnd: HWND) -> u32;
    fn PeekMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32, remove: u32) -> i32;
}

#[link(name = "ole32", kind = "raw-dylib")]
extern "system" {
    fn CoCreateInstance(rclsid: *const GUID, outer: *mut c_void, clsctx: u32, riid: *const GUID, ppv: *mut *mut c_void) -> i32;
}

#[link(name = "oleaut32", kind = "raw-dylib")]
extern "system" {
    fn SysFreeString(bstr: *mut u16);
    fn VariantClear(pvarg: *mut VARIANT);
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> HANDLE;
}

// ---------------- 结构体 ----------------
#[repr(C)]
struct POINT { x: i32, y: i32 }
#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
struct RECT { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
struct MSG { hwnd: HWND, message: u32, wparam: usize, lparam: isize, time: u32, pt: POINT }
#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC, erase: i32, rc_paint: RECT, restore: i32, inc_update: i32, reserved: [u8; 32],
}
#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32, style: u32, wnd_proc: usize, cls_extra: i32, wnd_extra: i32,
    inst: HINSTANCE, icon: HICON, cursor: HCURSOR, background: HBRUSH,
    menu_name: *const u16, class_name: *const u16, icon_sm: HICON,
}
#[repr(C)]
struct TRACKMOUSEEVENT { cb_size: u32, flags: u32, hwnd: HWND, hover_time: u32 }
#[repr(C)]
#[allow(dead_code)]
struct SHELLEXECUTEINFOW {
    cb_size: u32, f_mask: u32, hwnd: HWND,
    lp_verb: *const u16, lp_file: *const u16, lp_parameters: *const u16, lp_directory: *const u16,
    n_show: i32, h_inst_app: HINSTANCE, lp_id_list: *mut c_void, lp_class: *const u16,
    hkey_class: HKEY, dw_hot_key: u32, h_icon_or_monitor: HANDLE, h_process: HANDLE,
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<SHELLEXECUTEINFOW>() == 112);
#[repr(C)]
struct OPENFILENAMEW {
    l_struct_size: u32,
    hwnd_owner: HWND,
    h_instance: HINSTANCE,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: *const c_void,
    lp_template_name: *const u16,
    pv_reserved: *mut c_void,
    dw_reserved: u32,
    flags_ex: u32,
}
#[repr(C)]
struct BROWSEINFOW {
    hwnd_owner: HWND,
    pidl_root: *const c_void,
    psz_display_name: *mut u16,
    lpsz_title: *const u16,
    ul_flags: u32,
    lpfn: *const c_void,
    l_param: isize,
    i_image: i32,
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cb_size: u32,
    hwnd: HWND,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: HICON,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_version: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
    guid_item: [u8; 16],
    h_balloon_icon: HICON,
}

const _: () = assert!(std::mem::size_of::<NOTIFYICONDATAW>() == 976);

// ---------------- 常量 ----------------
const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_SETTINGCHANGE: u32 = 0x001A;
const WM_SETCURSOR: u32 = 0x0020;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SETFONT: u32 = 0x0030;
const WM_CTLCOLOREDIT: u32 = 0x0133;
const WM_NULL: u32 = 0;
const WM_SETTEXT: u32 = 0x000C;
const SPI_GETWORKAREA: u32 = 0x0030;
const WM_NCHITTEST: u32 = 0x0084;
const WM_NCLBUTTONDBLCLK: u32 = 0x00A3;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSCHAR: u32 = 0x0106;
const WM_APP: u32 = 0x8000;
const WM_APP_SHOW: u32 = WM_APP + 1;
const WM_TRAY: u32 = WM_APP + 2;
const WM_APP_MENU_DONE: u32 = WM_APP + 3;
const WM_APP_DESTROY: u32 = WM_APP + 4;
const WM_APP_UPDATE: u32 = WM_APP + 5;
const WM_APP_UPDATE_PACKAGE: u32 = WM_APP + 6;
const SEE_MASK_NOCLOSEPROCESS: u32 = 0x00000040;
const SEE_MASK_NOASYNC: u32 = 0x00000100;
const SEE_MASK_FLAG_NO_UI: u32 = 0x00000400;
const ERROR_CANCELLED: i32 = 1223;
const HTCLIENT: isize = 1;
const HTCAPTION: isize = 2;
const SW_MINIMIZE: i32 = 6;
const SW_RESTORE: i32 = 9;
const ERROR_ALREADY_EXISTS: u32 = 183;

const WS_OVERLAPPED: u32 = 0;
const WS_CAPTION: u32 = 0x00C00000;
const WS_SYSMENU: u32 = 0x00080000;
const WS_MINIMIZEBOX: u32 = 0x00020000;
const WS_CLIPCHILDREN: u32 = 0x02000000;
const WS_POPUP: u32 = 0x80000000;
const WS_VISIBLE: u32 = 0x10000000;
const WS_CHILD: u32 = 0x40000000;
const WS_VSCROLL: u32 = 0x00200000;
const WS_BORDER: u32 = 0x00800000;
const WS_TABSTOP: u32 = 0x00010000;
const WS_EX_CLIENTEDGE: u32 = 0x00000200;
const WS_EX_APPWINDOW: u32 = 0x00040000;
const ES_MULTILINE: u32 = 0x0004;
const ES_AUTOVSCROLL: u32 = 0x0040;
const ES_WANTRETURN: u32 = 0x1000;
const ES_NOHIDESEL: u32 = 0x0100;

const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const GWLP_WNDPROC: i32 = -4;
const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const IDC_ARROW: usize = 32512;
const IDC_HAND: usize = 32649;
const IDI_APPLICATION: usize = 32512;
const LOGPIXELSX: i32 = 88;

// 消息
const MN_SETFOCUS: u32 = 0x0007;
const EM_SETSEL: u32 = 0x00B1;
const EM_SETMARGINS: u32 = 0x00D3;
const EM_SETLIMITTEXT: u32 = 0x00C5;
const EC_LEFTMARGIN: usize = 0x0001;
const EC_RIGHTMARGIN: usize = 0x0002;

// GDI
const TRANSPARENT: i32 = 1;
const PS_SOLID: i32 = 0;
const DT_LEFT: u32 = 0x0000;
const DT_CENTER: u32 = 0x0001;
const DT_RIGHT: u32 = 0x0002;
const DT_VCENTER: u32 = 0x0004;
const DT_WORDBREAK: u32 = 0x0010;
const DT_SINGLELINE: u32 = 0x0020;
const DT_NOPREFIX: u32 = 0x0800;
const DT_END_ELLIPSIS: u32 = 0x8000;
const DT_PATH_ELLIPSIS: u32 = 0x4000;

// 文件属性
const INVALID_FILE_ATTRS: u32 = 0xFFFF_FFFF;
const FILE_ATTR_READONLY: u32 = 0x1;
const FILE_ATTR_HIDDEN: u32 = 0x2;
const FILE_ATTR_SYSTEM: u32 = 0x4;
const FILE_ATTR_DIRECTORY: u32 = 0x10;
const FILE_ATTR_NORMAL: u32 = 0x80;

// 颜色（入参按 RGB 写，转成 Win32 的 COLORREF 0x00BBGGRR）
const fn cref(v: u32) -> u32 {
    ((v & 0xFF) << 16) | (v & 0xFF00) | ((v >> 16) & 0xFF)
}
const C_WHITE: u32 = 0xFFFFFF;
const C_TEXT: u32 = cref(0x1F2329);
const C_MUTED: u32 = cref(0x6B7280);
const C_ACCENT: u32 = cref(0x2563EB);
const C_ACCENT_DARK: u32 = cref(0x1D4ED8);
const C_ACCENT_DARKER: u32 = cref(0x1E40AF);
const C_DANGER: u32 = cref(0xDC2626);
const C_DANGER_BG: u32 = cref(0xFEF2F2);
const C_DANGER_BORDER: u32 = cref(0xF1C6C6);
const C_SECONDARY_BG: u32 = cref(0xF3F4F6);
const C_SECONDARY_HOVER: u32 = cref(0xE8EBEF);
const C_SECONDARY_BORDER: u32 = cref(0xD5D9E0);
const C_DIVIDER: u32 = cref(0xEDF0F4);
const C_ROW_BG: u32 = cref(0xF7F8FA);
const C_ROW_HOVER: u32 = cref(0xEFF4FB);
const C_ROW_BORDER: u32 = cref(0xE3E7EE);
const C_CHECK_BORDER: u32 = cref(0xBFC6D2);
const C_GREEN: u32 = cref(0x15803D);
const C_SUCCESS_BG: u32 = cref(0xECFDF3);
const C_SUCCESS_BORDER: u32 = cref(0xBBF7D0);
const C_SUCCESS_DOT: u32 = cref(0x16A34A);
// v1.1 编辑器新版配色
const C_TITLE: u32 = cref(0x111827);
const C_TEXT2: u32 = cref(0x374151);
const C_FAINT: u32 = cref(0x9CA3AF);
const C_PLACEHOLDER: u32 = cref(0x9CA3AF);
const C_ACCENT_SOFT: u32 = cref(0xEAF1FF);
const C_INPUT_BG: u32 = cref(0xFBFCFD);
const C_INPUT_BORDER: u32 = cref(0xE2E6EC);
const C_PILL_BG: u32 = cref(0xF4F6F8);
const C_HOVER_LIGHT: u32 = cref(0xE9EBEF);
const C_PRESS_LIGHT: u32 = cref(0xDDE1E7);
const C_DANGER_PRESS: u32 = cref(0xFDE4E4);
// v1.4 外壳（侧栏 + 卡片）配色
const C_BG: u32 = cref(0xF5F6F8);
const C_CARD_HOVER: u32 = cref(0xFAFBFD);
const C_NAV_HOVER: u32 = cref(0xECEEF2);
const C_SWITCH_OFF: u32 = cref(0xD1D5DB);
const C_ICON_BG: u32 = cref(0xF1F3F6);
const C_WINDOW_BORDER: u32 = cref(0xD6DAE0);
const WM_COMMAND: u32 = 0x0111;

const BTN_SAVE: u32 = 1;
const BTN_CANCEL: u32 = 2;
const BTN_DELETE: u32 = 3;
const BTN_DONE: u32 = 4;
const BTN_ROW_MENU: u32 = 101;
const BTN_ROW_PATH: u32 = 102;
const BTN_COPY_MCP: u32 = 103;
const BTN_ROW_AUTOSTART: u32 = 104;
const BTN_ROW_EXPLORER: u32 = 106;
const BTN_PLUGIN_FILE: u32 = 107;
const BTN_PLUGIN_DIR: u32 = 108;
const BTN_ROW_CLOSESAVE: u32 = 109;
const BTN_ROW_SC_SAVE: u32 = 110;
const BTN_ROW_SC_CANCEL: u32 = 111;
const BTN_ROW_SC_DELETE: u32 = 112;
const BTN_SC_RESET: u32 = 113;
const BTN_ROW_HOVERDELAY: u32 = 114;
const BTN_HOVER_MINUS: u32 = 115;
const BTN_HOVER_PLUS: u32 = 116;
const BTN_CHECK_UPDATE: u32 = 117;
const BTN_CHROME_MIN: u32 = 120;
const BTN_CHROME_CLOSE: u32 = 121;
const BTN_PLUGIN_BASE: u32 = 200;
const BTN_NAV_BASE: u32 = 300;
const BTN_PLUGIN_REMOVE_BASE: u32 = 500;
const PLUGIN_REMOVE_W: f32 = 52.0;
const PLUGIN_REMOVE_H: f32 = 26.0;
const PLUGIN_REMOVE_GAP: f32 = 10.0;

// 统一外壳尺寸（逻辑像素，按 DPI 缩放；实际窗口按屏幕工作区自动收缩）
const WIN_W: f32 = 900.0;
const WIN_H: f32 = 600.0;
const WIN_MIN_W: f32 = 760.0;
const WIN_MIN_H: f32 = 500.0;
const WIN_FIT_MARGIN: f32 = 48.0;
const WIN_EDITOR_W: f32 = 440.0;
const WIN_EDITOR_H: f32 = 260.0;
const DRAG_H_MAIN: f32 = 44.0;
const DRAG_H_EDITOR: f32 = 40.0;
const CHROME_BTN_W: f32 = 34.0;
const CHROME_BTN_H: f32 = 28.0;
const SIDEBAR_W: f32 = 208.0;
const CONTENT_PAD_X: f32 = 28.0;
const PAGE_TOP: f32 = 62.0;
const CARD_H: f32 = 64.0;
const CARD_GAP: f32 = 10.0;
const ROW_ICON: f32 = 34.0;
const SWITCH_W: f32 = 40.0;
const SWITCH_H: f32 = 22.0;
const STEP_BTN: f32 = 28.0;
const STEP_VAL: f32 = 62.0;
const NAV_X: f32 = 12.0;
const NAV_TOP: f32 = 78.0;
const NAV_H: f32 = 42.0;
const NAV_GAP: f32 = 4.0;
const PLUGIN_ROW_GAP: f32 = 8.0;

const MAX_NOTE_CHARS: usize = 512;
const EDIT_RAW_LIMIT_CHARS: usize = MAX_NOTE_CHARS * 8;
const APP_VERSION: &str = "1.3";
// 全自动更新：读仓库 VERSION 判断版本，下载对应 Release 的 FolderRemark.zip 自动替换重启
const UPDATE_URL_MIRROR: &str = "https://hk.gh-proxy.com/https://raw.githubusercontent.com/CWZ5678/FolderRemark/main/VERSION";
const UPDATE_URL_DIRECT: &str = "https://raw.githubusercontent.com/CWZ5678/FolderRemark/main/VERSION";
const UPDATE_PKG_NAME: &str = "FolderRemark.zip";
const FOOTER_TEXT: &str = "v1.3 · 日常设置只写 HKCU / 文件夹 desktop.ini；开启现代右键菜单时需管理员确认";
const GWLP_USERDATA: i32 = -21;

// 托盘 / DWM
const NIM_ADD: u32 = 0;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 1;
const NIF_ICON: u32 = 2;
const NIF_TIP: u32 = 4;
const TPM_RIGHTBUTTON: u32 = 2;
const TPM_RETURNCMD: u32 = 0x0100;
const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWCP_ROUND: u32 = 2;
const TRAY_CMD_OPEN: usize = 1;
const TRAY_CMD_EXIT: usize = 2;


// ---------------- 小工具 ----------------
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn attach_console() {
    unsafe {
        AttachConsole(u32::MAX);
    }
}

fn console_out(s: &str) {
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

fn msgbox_err_owner(owner: HWND, text: &str) {
    unsafe {
        let t = wide(text);
        let c = wide("文件夹备注");
        MessageBoxW(owner, t.as_ptr(), c.as_ptr(), 0x10); // MB_ICONERROR
    }
}

fn msgbox_err(text: &str) {
    msgbox_err_owner(null_mut(), text);
}

fn confirm_yes(owner: HWND, text: &str, caption: &str) -> bool {
    unsafe {
        let t = wide(text);
        let c = wide(caption);
        MessageBoxW(owner, t.as_ptr(), c.as_ptr(), 0x4 | 0x30 /*MB_YESNO|MB_ICONWARNING*/) == 6 /*IDYES*/
    }
}

// ---------------- desktop.ini 读写 ----------------
fn decode_ini_bytes(b: &[u8]) -> String {
    if b.len() >= 2 && b[0] == 0xFF && b[1] == 0xFE {
        let u: Vec<u16> = b[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&u);
    }
    if b.len() >= 2 && b[0] == 0xFE && b[1] == 0xFF {
        let u: Vec<u16> = b[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&u);
    }
    if b.len() >= 3 && b[0] == 0xEF && b[1] == 0xBB && b[2] == 0xBF {
        return String::from_utf8_lossy(&b[3..]).into_owned();
    }
    if let Ok(s) = std::str::from_utf8(b) {
        return s.to_string();
    }
    // ANSI 回退
    unsafe {
        let n = MultiByteToWideChar(0, 0, b.as_ptr() as *const i8, b.len() as i32, null_mut(), 0);
        if n <= 0 {
            return String::new();
        }
        let mut buf: Vec<u16> = vec![0; n as usize];
        MultiByteToWideChar(0, 0, b.as_ptr() as *const i8, b.len() as i32, buf.as_mut_ptr(), n);
        String::from_utf16_lossy(&buf)
    }
}

fn encode_ini(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + text.len() * 2);
    out.push(0xFF);
    out.push(0xFE);
    for u in text.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

fn ini_path(dir: &str) -> String {
    format!("{}\\desktop.ini", dir.trim_end_matches('\\'))
}

fn read_ini(dir: &str) -> Option<String> {
    let p = ini_path(dir);
    std::fs::read(&p).ok().map(|b| decode_ini_bytes(&b))
}

fn key_of(line: &str) -> Option<(&str, &str)> {
    let t = line.trim();
    if t.is_empty() || t.starts_with(';') || t.starts_with('[') {
        return None;
    }
    let eq = t.find('=')?;
    Some((t[..eq].trim(), t[eq + 1..].trim()))
}

fn section_bounds(lines: &[String]) -> Option<(usize, usize)> {
    let mut start = None;
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t.starts_with('[') && t.ends_with(']') {
            if start.is_some() {
                return Some((start.unwrap(), i));
            }
            if t.eq_ignore_ascii_case("[.ShellClassInfo]") {
                start = Some(i);
            }
        }
    }
    start.map(|s| (s, lines.len()))
}

fn parse_note(ini: &str) -> String {
    let lines: Vec<String> = ini.split('\n').map(|l| l.trim_end_matches('\r').to_string()).collect();
    if let Some((s, e)) = section_bounds(&lines) {
        for l in &lines[s + 1..e] {
            if let Some((k, v)) = key_of(l) {
                if k.eq_ignore_ascii_case("InfoTip") {
                    return v.to_string();
                }
            }
        }
    }
    String::new()
}

/// 返回新的 desktop.ini 内容；None 表示文件应删除（没有其他内容了）
fn update_infotip(content: &str, note: Option<&str>) -> Option<String> {
    let mut lines: Vec<String> = content.split('\n').map(|l| l.trim_end_matches('\r').to_string()).collect();
    while lines.last().map(|l| l.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    match section_bounds(&lines) {
        Some((s, e)) => {
            let mut found: Option<usize> = None;
            for i in (s + 1)..e {
                if let Some((k, _)) = key_of(&lines[i]) {
                    if k.eq_ignore_ascii_case("InfoTip") {
                        found = Some(i);
                        break;
                    }
                }
            }
            match note {
                Some(n) => {
                    let entry = format!("InfoTip={}", n);
                    if let Some(i) = found {
                        lines[i] = entry;
                    } else {
                        lines.insert(e, entry);
                    }
                }
                None => {
                    if let Some(i) = found {
                        lines.remove(i);
                    }
                    // 如果该节只剩空行，整节删除
                    let (s2, e2) = section_bounds(&lines).unwrap();
                    let has_body = lines[s2 + 1..e2].iter().any(|l| !l.trim().is_empty());
                    if !has_body {
                        lines.drain(s2..e2);
                    }
                    if lines.iter().all(|l| l.trim().is_empty()) {
                        return None;
                    }
                }
            }
        }
        None => {
            if let Some(n) = note {
                if !lines.is_empty() {
                    lines.push(String::new());
                }
                lines.push("[.ShellClassInfo]".to_string());
                lines.push(format!("InfoTip={}", n));
            } else {
                if lines.iter().all(|l| l.trim().is_empty()) {
                    return None;
                }
            }
        }
    }
    let mut out = lines.join("\r\n");
    out.push_str("\r\n");
    Some(out)
}

fn notify_shell(dir: &str) {
    unsafe {
        let w = wide(dir);
        // SHCNE_UPDATEITEM = 0x2000, SHCNF_PATHW = 0x0005, SHCNF_FLUSH = 0x1000
        SHChangeNotify(0x2000, 0x0005 | 0x1000, w.as_ptr() as *const c_void, null());
        // 顺便通知父目录刷新
        let trimmed = dir.trim_end_matches('\\');
        if let Some(pos) = trimmed.rfind('\\') {
            let parent = if pos <= 2 { &trimmed[..pos + 1] } else { &trimmed[..pos] };
            let pw = wide(parent);
            SHChangeNotify(0x1000, 0x0005 | 0x1000, pw.as_ptr() as *const c_void, null()); // SHCNE_UPDATEDIR
        }
    }
}

fn sanitize_note(note: &str) -> String {
    let single: String = note.chars().map(|c| if c == '\r' || c == '\n' || c == '\t' { ' ' } else { c }).collect();
    let collapsed = single.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.trim().to_string()
}

fn dir_is_valid(dir: &str) -> bool {
    let w = wide(dir);
    unsafe {
        let a = GetFileAttributesW(w.as_ptr());
        a != INVALID_FILE_ATTRS && (a & FILE_ATTR_DIRECTORY) != 0
    }
}

/// 写入备注（note 为空等同于删除）
/// 写文件走同目录临时文件 + 原子替换，保留 desktop.ini 原有属性（只叠隐藏/系统）；
/// 删除后在 desktop.ini 已无其他内容时撤掉本程序为显示备注加的文件夹只读位；检查所有属性/删除返回值。
fn set_folder_note(dir: &str, note: &str) -> Result<(), String> {
    let dir = dir.trim_matches('"').trim().trim_end_matches('\\').to_string();
    let dir = if dir.len() == 2 && dir.ends_with(':') { format!("{}\\", dir) } else { dir };
    if !dir_is_valid(&dir) {
        return Err(format!("文件夹不存在或不是目录：\n{}", dir));
    }
    let note = sanitize_note(note);
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(format!("备注太长：{} 字（上限 {} 字）", note.chars().count(), MAX_NOTE_CHARS));
    }
    let existing = read_ini(&dir).unwrap_or_default();
    let new_content = update_infotip(&existing, if note.is_empty() { None } else { Some(&note) });
    let ini = ini_path(&dir);
    let wini = wide(&ini);
    let wdir = wide(&dir);
    unsafe {
        match new_content {
            Some(content) => {
                let old_attrs = GetFileAttributesW(wini.as_ptr());
                let had_old = old_attrs != INVALID_FILE_ATTRS;
                // 保留原文件属性（压缩/加密/稀疏等），只去掉 NORMAL/DIRECTORY 并叠加隐藏+系统
                let base_attrs = if had_old { old_attrs & !FILE_ATTR_DIRECTORY } else { 0 };
                let target_attrs = (base_attrs & !FILE_ATTR_NORMAL) | FILE_ATTR_HIDDEN | FILE_ATTR_SYSTEM;
                let tmp = format!("{}.frtmp", ini);
                let wtmp = wide(&tmp);
                // 清理上次异常残留的临时文件（忽略失败）
                let _ = DeleteFileW(wtmp.as_ptr());
                let bytes = encode_ini(&content);
                if let Err(e) = std::fs::write(&tmp, &bytes) {
                    let _ = DeleteFileW(wtmp.as_ptr());
                    return Err(format!("写入 desktop.ini 失败：{}", e));
                }
                if SetFileAttributesW(wtmp.as_ptr(), target_attrs) == 0 {
                    let err = std::io::Error::last_os_error();
                    let _ = DeleteFileW(wtmp.as_ptr());
                    return Err(format!("设置 desktop.ini 属性失败：{}", err));
                }
                // 旧文件若是只读，先临时去掉只读位，否则无法替换
                if had_old && (old_attrs & FILE_ATTR_READONLY) != 0 {
                    let _ = SetFileAttributesW(wini.as_ptr(), base_attrs & !FILE_ATTR_READONLY);
                }
                if let Err(e) = std::fs::rename(&tmp, &ini) {
                    let _ = DeleteFileW(wtmp.as_ptr());
                    if had_old && (old_attrs & FILE_ATTR_READONLY) != 0 {
                        let _ = SetFileAttributesW(wini.as_ptr(), base_attrs);
                    }
                    return Err(format!("替换 desktop.ini 失败：{}", e));
                }
                if SetFileAttributesW(wini.as_ptr(), target_attrs) == 0 {
                    return Err(format!("设置 desktop.ini 属性失败：{}", std::io::Error::last_os_error()));
                }
                // 文件夹需要只读属性，Explorer 才认这个自定义信息
                let da = GetFileAttributesW(wdir.as_ptr());
                if da != INVALID_FILE_ATTRS && (da & FILE_ATTR_READONLY) == 0 {
                    if SetFileAttributesW(wdir.as_ptr(), da | FILE_ATTR_READONLY) == 0 {
                        return Err(format!("设置文件夹属性失败：{}", std::io::Error::last_os_error()));
                    }
                }
            }
            None => {
                let a = GetFileAttributesW(wini.as_ptr());
                if a != INVALID_FILE_ATTRS {
                    let cleared = (a & !(FILE_ATTR_HIDDEN | FILE_ATTR_SYSTEM | FILE_ATTR_READONLY | FILE_ATTR_DIRECTORY)) | FILE_ATTR_NORMAL;
                    let _ = SetFileAttributesW(wini.as_ptr(), cleared);
                    if DeleteFileW(wini.as_ptr()) == 0 {
                        let err = std::io::Error::last_os_error();
                        if err.raw_os_error() != Some(2 /*ERROR_FILE_NOT_FOUND*/) {
                            let _ = SetFileAttributesW(wini.as_ptr(), a & !FILE_ATTR_DIRECTORY);
                            return Err(format!("删除 desktop.ini 失败：{}", err));
                        }
                    } else {
                        // desktop.ini 已整个删除（无其他内容）：撤掉文件夹只读位
                        let da = GetFileAttributesW(wdir.as_ptr());
                        if da != INVALID_FILE_ATTRS && (da & FILE_ATTR_READONLY) != 0 {
                            if SetFileAttributesW(wdir.as_ptr(), da & !FILE_ATTR_READONLY) == 0 {
                                return Err(format!("备注已删除，但恢复文件夹属性失败：{}", std::io::Error::last_os_error()));
                            }
                        }
                    }
                }
            }
        }
        notify_shell(&dir);
    }
    Ok(())
}

fn delete_folder_note(dir: &str) -> Result<(), String> {
    set_folder_note(dir, "")
}

fn get_folder_note(dir: &str) -> String {
    read_ini(dir).map(|s| parse_note(&s)).unwrap_or_default()
}

// ---------------- 注册表 / 右键菜单 / PATH ----------------
fn menu_subkey() -> String { "Software\\Classes\\Folder\\shell\\FolderRemark".to_string() }
fn menu_bg_subkey() -> String { "Software\\Classes\\Directory\\Background\\shell\\FolderRemark".to_string() }

fn reg_key_exists(sub: &str) -> bool {
    let wsub = wide(sub);
    let mut hk: HKEY = null_mut();
    unsafe {
        let rc = RegOpenKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, 0x20019, &mut hk);
        if rc == 0 {
            RegCloseKey(hk);
            true
        } else {
            false
        }
    }
}

fn menu_installed() -> bool {
    reg_key_exists(&menu_subkey()) && reg_key_exists(&menu_bg_subkey())
}

fn reg_set_str(hk: HKEY, name: Option<&str>, value: &str) -> i32 {
    let wv = wide(value);
    let (ptr, len): (*const u8, u32) = (wv.as_ptr() as *const u8, ((wv.len() - 1) * 2) as u32);
    unsafe {
        match name {
            Some(n) => {
                let wn = wide(n);
                RegSetValueExW(hk, wn.as_ptr(), 0, 1, ptr, len)
            }
            None => RegSetValueExW(hk, null(), 0, 1, ptr, len),
        }
    }
}

/// 在 HKCU 注册一个文件夹右键「备注(&X)」菜单项（folder 项传 "%1"，背景项传 "%V"）
fn install_menu_entry(base: &str, arg: &str, exe: &str) -> Result<(), String> {
    unsafe {
        let sub = wide(base);
        let mut hk: HKEY = null_mut();
        let rc = RegCreateKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, null(), 0, 0x0002 | 0x0004 /*QUERY_VALUE|SET_VALUE*/, null(), &mut hk, null_mut());
        if rc != 0 {
            return Err(format!("无法创建右键菜单注册表项（错误 {}）", rc));
        }
        reg_set_str(hk, None, "备注(&X)");
        RegCloseKey(hk);

        let cmd_sub = wide(&format!("{}\\command", base));
        let mut hk2: HKEY = null_mut();
        let rc = RegCreateKeyExW(HKEY_CURRENT_USER, cmd_sub.as_ptr(), 0, null(), 0, 0x0002 | 0x0004, null(), &mut hk2, null_mut());
        if rc != 0 {
            return Err(format!("无法创建右键菜单命令项（错误 {}）", rc));
        }
        reg_set_str(hk2, None, &format!("\"{}\" \"{}\"", exe, arg));
        RegCloseKey(hk2);
    }
    Ok(())
}

fn install_menu(exe: &str) -> Result<(), String> {
    install_menu_entry(&menu_subkey(), "%1", exe)?;
    install_menu_entry(&menu_bg_subkey(), "%V", exe)?;
    Ok(())
}

fn uninstall_menu() -> Result<(), String> {
    unsafe {
        let sub = wide(&menu_subkey());
        RegDeleteTreeW(HKEY_CURRENT_USER, sub.as_ptr());
        let sub2 = wide(&menu_bg_subkey());
        RegDeleteTreeW(HKEY_CURRENT_USER, sub2.as_ptr());
    }
    Ok(())
}

// ---------------- 现代右键菜单扩展（Windows 11 应用扩展稀疏包） ----------------
const CTX_PKGS_KEY: &str = "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\Repository\\Packages";
const CTX_PKG_PREFIX: &str = "FolderRemark.ContextMenu_";
const CTX_PREF_BASE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\ContextMenu\\Preferences";
const CTX_PREF_EXT_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\ContextMenu\\Preferences\\extensions";
const REG_VALUE_CTX_PFN: &str = "CtxMenuPfn";

/// 当前用户下是否注册过 FolderRemark.ContextMenu 稀疏包
fn ctx_pkg_installed() -> bool {
    unsafe {
        let sub = wide(CTX_PKGS_KEY);
        let mut hk: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, 0x20019, &mut hk) != 0 {
            return false;
        }
        let mut found = false;
        let mut idx: u32 = 0;
        loop {
            let mut name = [0u16; 256];
            let mut len: u32 = name.len() as u32;
            let rc = RegEnumKeyExW(hk, idx, name.as_mut_ptr(), &mut len, null_mut(), null_mut(), null_mut(), null_mut());
            if rc != 0 {
                break;
            }
            let txt = String::from_utf16_lossy(&name[..len as usize]);
            if txt.starts_with(CTX_PKG_PREFIX) {
                found = true;
                break;
            }
            idx += 1;
        }
        RegCloseKey(hk);
        found
    }
}

/// 从包注册目录名（Name_Version_Arch__PublisherId）推出包族名 Name_PublisherId
fn ctx_pkg_pfn_enum() -> Option<String> {
    unsafe {
        let sub = wide(CTX_PKGS_KEY);
        let mut hk: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, 0x20019, &mut hk) != 0 {
            return None;
        }
        let mut out = None;
        let mut idx: u32 = 0;
        loop {
            let mut name = [0u16; 256];
            let mut len: u32 = name.len() as u32;
            if RegEnumKeyExW(hk, idx, name.as_mut_ptr(), &mut len, null_mut(), null_mut(), null_mut(), null_mut()) != 0 {
                break;
            }
            let txt = String::from_utf16_lossy(&name[..len as usize]);
            if txt.starts_with(CTX_PKG_PREFIX) {
                if let Some(pos) = txt.find("__") {
                    let name_part = CTX_PKG_PREFIX.trim_end_matches('_');
                    out = Some(format!("{}_{}", name_part, &txt[pos + 2..]));
                }
                break;
            }
            idx += 1;
        }
        RegCloseKey(hk);
        out
    }
}

/// 优先用安装时记录的包族名，注册表枚举仅作兜底
fn ctx_pkg_pfn() -> Option<String> {
    match reg_sz_get(SETTINGS_SUBKEY, REG_VALUE_CTX_PFN) {
        Some(s) if s.starts_with(CTX_PKG_PREFIX) && !s.contains('\\') => Some(s),
        _ => ctx_pkg_pfn_enum(),
    }
}

fn ctx_pref_available() -> bool {
    reg_key_exists(CTX_PREF_BASE_KEY)
}

fn ctx_pref_path(pfn: &str) -> String {
    format!("{}\\{}", CTX_PREF_EXT_KEY, pfn)
}

/// 把本软件的应用扩展设为显示在主右键菜单（等同 设置→个性化→上下文菜单→应用扩展 里打开本应用）
fn ctx_promote_main_menu() -> bool {
    if !ctx_pref_available() {
        return false;
    }
    match ctx_pkg_pfn_enum().or_else(|| reg_sz_get(SETTINGS_SUBKEY, REG_VALUE_CTX_PFN)) {
        Some(pfn) => {
            let ok = reg_dword_set(&ctx_pref_path(&pfn), "Enabled", 1);
            if ok {
                let _ = reg_sz_set(SETTINGS_SUBKEY, REG_VALUE_CTX_PFN, &pfn);
            }
            ok
        }
        None => false,
    }
}

/// 扩展已安装且用户从未设置过主/子菜单偏好时，默认放到主菜单；用户手动改过（值为 0 等）则尊重不覆盖
fn ctx_pref_ensure_main() {
    if !ctx_pref_available() {
        return;
    }
    if let Some(pfn) = ctx_pkg_pfn() {
        let path = ctx_pref_path(&pfn);
        if reg_dword_get(&path, "Enabled").is_none() {
            let _ = reg_dword_set(&path, "Enabled", 1);
            let _ = reg_sz_set(SETTINGS_SUBKEY, REG_VALUE_CTX_PFN, &pfn);
        }
    }
}

/// 卸载/关闭时清掉本扩展的主菜单偏好项
fn ctx_pref_clear() {
    let pfn = ctx_pkg_pfn().or_else(|| reg_sz_get(SETTINGS_SUBKEY, REG_VALUE_CTX_PFN));
    if let Some(pfn) = pfn {
        let path = wide(&ctx_pref_path(&pfn));
        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, path.as_ptr()); }
    }
    unsafe {
        let sub = wide(SETTINGS_SUBKEY);
        let mut hk: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, 0x0002, &mut hk) == 0 {
            let val = wide(REG_VALUE_CTX_PFN);
            RegDeleteValueW(hk, val.as_ptr());
            RegCloseKey(hk);
        }
    }
}

/// 读取系统版本 build 号（Win11 为 22000+）
fn windows_build() -> u32 {
    unsafe {
        let sub = wide("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion");
        let name = wide("CurrentBuildNumber");
        let mut ty: u32 = 0;
        let mut size: u32 = 0;
        let rc = RegGetValueW(HKEY_LOCAL_MACHINE, sub.as_ptr(), name.as_ptr(), 0x2, &mut ty, null_mut(), &mut size);
        if rc != 0 || size == 0 {
            return 0;
        }
        let mut buf: Vec<u16> = vec![0; size as usize / 2 + 2];
        let mut size2 = (buf.len() * 2) as u32;
        let rc = RegGetValueW(HKEY_LOCAL_MACHINE, sub.as_ptr(), name.as_ptr(), 0x2, &mut ty, buf.as_mut_ptr() as *mut c_void, &mut size2);
        if rc != 0 {
            return 0;
        }
        String::from_utf16_lossy(&buf[..size2 as usize / 2])
            .trim_end_matches('\0')
            .parse::<u32>()
            .unwrap_or(0)
    }
}

fn modern_menu_supported() -> bool {
    windows_build() >= 22000
}

fn ctx_files_ready(exe_dir: &str) -> bool {
    let base = std::path::Path::new(exe_dir);
    base.join("ContextMenu.msix").is_file()
        && base.join("ContextMenu").join("FolderRemark.cer").is_file()
        && base.join("FolderRemarkContext.dll").is_file()
}

/// 开关真实状态：Win11 且组件齐全时只看应用扩展是否注册；缺组件/Win10 回退看传统注册表项
fn menu_on_actual(exe_dir: &str) -> bool {
    if modern_menu_supported() && ctx_files_ready(exe_dir) {
        ctx_pkg_installed()
    } else {
        menu_installed()
    }
}

fn run_ps_hidden(script: &str, base: &str) -> i32 {
    use std::os::windows::process::CommandExt;
    let prog = format!("{}{}", "power", "shell.exe");
    match std::process::Command::new(&prog)
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-Command", script])
        .env("FR_CTX_BASE", base)
        .creation_flags(0x0800_0000 /*CREATE_NO_WINDOW*/)
        .status()
    {
        Ok(st) => st.code().unwrap_or(1),
        Err(_) => -1,
    }
}

/// 提权实例：信任签名证书到本机存储 + 注册稀疏包（由主界面以 runas 启动）
fn ctx_install_run(exe_dir: &str) -> i32 {
    if !ctx_files_ready(exe_dir) {
        return 2;
    }
    let script = r#"$ErrorActionPreference='Stop'; try { $base=$env:FR_CTX_BASE; $cer=Join-Path $base 'ContextMenu\FolderRemark.cer'; $c=New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($cer); $tp=$c.Thumbprint; foreach($n in @('Root','TrustedPeople')){ $s=New-Object System.Security.Cryptography.X509Certificates.X509Store($n,'LocalMachine'); $s.Open('ReadWrite'); try { $has=$false; foreach($x in $s.Certificates){ if($x.Thumbprint -eq $tp){ $has=$true; break } }; if(-not $has){ $s.Add($c) } } finally { $s.Close() } }; Add-AppxPackage -Path (Join-Path $base 'ContextMenu.msix') -ExternalLocation $base -ForceUpdateFromAnyVersion -ErrorAction Stop; $p=Get-AppxPackage -Name 'FolderRemark.ContextMenu' -ErrorAction Stop; if(-not $p){ throw 'package not registered' }; exit 0 } catch { exit 1 }"#;
    run_ps_hidden(script, exe_dir)
}

/// 提权实例：按证书指纹从本机存储删掉本程序的签名证书（不清其它证书）
const PS_CTX_REMOVE_CERT: &str = r#"$base=$env:FR_CTX_BASE; if ($base) { $cer=Join-Path $base 'ContextMenu\FolderRemark.cer'; if (Test-Path $cer) { $c=New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($cer); $tp=$c.Thumbprint; foreach($n in @('Root','TrustedPeople')){ $s=New-Object System.Security.Cryptography.X509Certificates.X509Store($n,'LocalMachine'); $s.Open('ReadWrite'); try { $rm=@(); foreach($x in $s.Certificates){ if($x.Thumbprint -eq $tp){ $rm+=$x } }; foreach($x in $rm){ $s.Remove($x) } } finally { $s.Close() } } } }"#;

/// 提权实例：移除稀疏包并清理本程序安装的签名证书
fn ctx_uninstall_run(exe_dir: &str) -> i32 {
    let script = format!(
        r#"$ErrorActionPreference='Stop'; try {{ Get-AppxPackage -Name 'FolderRemark.ContextMenu' | ForEach-Object {{ Remove-AppxPackage -Package $_.PackageFullName -ErrorAction Stop }}; {}; exit 0 }} catch {{ exit 1 }}"#,
        PS_CTX_REMOVE_CERT
    );
    run_ps_hidden(&script, exe_dir)
}

/// 以管理员身份启动自身（UAC），等待其结束并返回 (是否成功, 退出码/错误码)
fn run_elevated_self(exe: &str, arg: &str) -> (bool, i32) {
    let verb = wide("runas");
    let file = wide(exe);
    let params = wide(arg);
    unsafe {
        let mut sei: SHELLEXECUTEINFOW = std::mem::zeroed();
        sei.cb_size = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        sei.f_mask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
        sei.hwnd = null_mut();
        sei.lp_verb = verb.as_ptr();
        sei.lp_file = file.as_ptr();
        sei.lp_parameters = params.as_ptr();
        sei.n_show = SW_HIDE;
        if ShellExecuteExW(&mut sei) == 0 {
            return (false, GetLastError() as i32);
        }
        if sei.h_process.is_null() {
            return (false, -1);
        }
        WaitForSingleObject(sei.h_process, 0xFFFFFFFF);
        let mut code: u32 = 1;
        GetExitCodeProcess(sei.h_process, &mut code);
        CloseHandle(sei.h_process);
        (code == 0, code as i32)
    }
}

fn normalize_entry(s: &str) -> String {
    s.trim().trim_matches('"').trim_end_matches('\\').to_ascii_lowercase()
}

fn get_user_path() -> (String, u32) {
    let sub = wide("Environment");
    let name = wide("Path");
    unsafe {
        let mut ty: u32 = 0;
        let mut size: u32 = 0;
        let flags = 0x2 | 0x4; // RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ
        let rc = RegGetValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr(), flags, &mut ty, null_mut(), &mut size);
        if rc != 0 || size == 0 {
            return (String::new(), 2);
        }
        let mut buf: Vec<u16> = vec![0; size as usize / 2 + 2];
        let mut size2 = (buf.len() * 2) as u32;
        let rc = RegGetValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr(), flags, &mut ty, buf.as_mut_ptr() as *mut c_void, &mut size2);
        if rc != 0 {
            return (String::new(), 2);
        }
        let len = (size2 as usize / 2).saturating_sub(1);
        let s = String::from_utf16_lossy(&buf[..len.min(buf.len())]);
        (s, if ty == 1 { 1 } else { 2 })
    }
}

fn set_user_path(value: &str, ty: u32) -> Result<(), String> {
    let sub = wide("Environment");
    unsafe {
        let mut hk: HKEY = null_mut();
        let rc = RegCreateKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, null(), 0, 0x0002 | 0x0004, null(), &mut hk, null_mut());
        if rc != 0 {
            return Err(format!("无法写入用户环境变量（错误 {}）", rc));
        }
        let wv = wide(value);
        let name = wide("Path");
        let data = wv.as_ptr() as *const u8;
        let len = ((wv.len() - 1) * 2) as u32;
        let rc = RegSetValueExW(hk, name.as_ptr(), 0, ty, data, len);
        RegCloseKey(hk);
        if rc != 0 {
            return Err(format!("写入 PATH 失败（错误 {}）", rc));
        }
        let env = wide("Environment");
        SendMessageTimeoutW(0xFFFFusize as HWND, WM_SETTINGCHANGE, 0, env.as_ptr() as isize, 0x0002, 1000, null_mut());
    }
    Ok(())
}

fn path_has_dir(path_value: &str, dir: &str) -> bool {
    let target = normalize_entry(dir);
    path_value.split(';').any(|e| !e.trim().is_empty() && normalize_entry(e) == target)
}

fn path_add_dir(dir: &str) -> Result<(), String> {
    let (cur, ty) = get_user_path();
    if path_has_dir(&cur, dir) {
        return Ok(());
    }
    let newv = if cur.trim().is_empty() { dir.to_string() } else if cur.trim_end().ends_with(';') { format!("{}{}", cur.trim_end(), dir) } else { format!("{};{}", cur.trim_end(), dir) };
    set_user_path(&newv, ty)
}

fn path_remove_dir(dir: &str) -> Result<(), String> {
    let (cur, ty) = get_user_path();
    let target = normalize_entry(dir);
    let kept: Vec<&str> = cur.split(';').filter(|e| !e.trim().is_empty() && normalize_entry(e) != target).collect();
    let newv = kept.join(";");
    set_user_path(&newv, ty)
}

// ---------------- 开机自启（HKCU Run） ----------------
const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn reg_run_get(name: &str) -> Option<String> {
    let sub = wide(RUN_SUBKEY);
    let nm = wide(name);
    unsafe {
        let mut ty: u32 = 0;
        let mut size: u32 = 0;
        let flags = 0x2 | 0x4; // RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ
        let rc = RegGetValueW(HKEY_CURRENT_USER, sub.as_ptr(), nm.as_ptr(), flags, &mut ty, null_mut(), &mut size);
        if rc != 0 || size == 0 {
            return None;
        }
        let mut buf: Vec<u16> = vec![0; size as usize / 2 + 2];
        let mut size2 = (buf.len() * 2) as u32;
        let rc = RegGetValueW(HKEY_CURRENT_USER, sub.as_ptr(), nm.as_ptr(), flags, &mut ty, buf.as_mut_ptr() as *mut c_void, &mut size2);
        if rc != 0 {
            return None;
        }
        let len = (size2 as usize / 2).saturating_sub(1);
        let s = String::from_utf16_lossy(&buf[..len.min(buf.len())]);
        if s.trim().is_empty() {
            None
        } else {
            Some(s)
        }
    }
}

fn reg_run_set(name: &str, value: &str) -> bool {
    let sub = wide(RUN_SUBKEY);
    let nm = wide(name);
    let wv = wide(value);
    unsafe {
        let mut hk: HKEY = null_mut();
        let rc = RegCreateKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, null(), 0, 0x0002, null(), &mut hk, null_mut());
        if rc != 0 {
            return false;
        }
        let rc = RegSetValueExW(hk, nm.as_ptr(), 0, 1, wv.as_ptr() as *const u8, ((wv.len() - 1) * 2) as u32);
        RegCloseKey(hk);
        rc == 0
    }
}

fn reg_run_delete(name: &str) -> bool {
    let sub = wide(RUN_SUBKEY);
    let nm = wide(name);
    unsafe {
        let mut hk: HKEY = null_mut();
        let rc = RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, 0x0002, &mut hk);
        if rc != 0 {
            return false;
        }
        let rc2 = RegDeleteValueW(hk, nm.as_ptr());
        RegCloseKey(hk);
        rc2 == 0 || rc2 == 2 // 2 = ERROR_FILE_NOT_FOUND，本来就没有也算成功
    }
}

// ---------------- 资源管理器悬停显示备注（内置，默认开启） ----------------
const EXPLORER_ADV_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const SETTINGS_SUBKEY: &str = r"Software\FolderRemark";
const REG_VALUE_EXPLORER_NOTE: &str = "ExplorerInfoTipOn";
const REG_VALUE_SHOW_INFOTIP: &str = "ShowInfoTip";
const REG_VALUE_INFOTIP_BEFORE_HINT: &str = "InfoTipBeforeHint";
const REG_VALUE_CLOSE_AFTER_SAVE: &str = "CloseAfterSave";
const REG_VALUE_HOVER_DELAY: &str = "HoverDelayMs";
const HOVER_DELAY_DEFAULT: u32 = 100;
const HOVER_DELAY_MIN: u32 = 40;
const HOVER_DELAY_MAX: u32 = 1000;
const HOVER_DELAY_STEP: u32 = 20;
const HINT_PLUGIN_NAME: &str = "ExplorerNoteHint";
const REG_VALUE_NOTE_CARD: &str = "NoteCardOn";

/// 读 HKCU 下的 DWORD 值；不存在或读取失败返回 None
fn reg_dword_get(sub: &str, name: &str) -> Option<u32> {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut ty: u32 = 0;
        let mut val: u32 = 0;
        let mut size: u32 = std::mem::size_of::<u32>() as u32;
        let rc = RegGetValueW(
            HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), 0x10 /*RRF_RT_REG_DWORD*/,
            &mut ty, &mut val as *mut u32 as *mut c_void, &mut size,
        );
        if rc == 0 && size == 4 { Some(val) } else { None }
    }
}

/// 写 HKCU 下的 DWORD 值（覆盖）
fn reg_dword_set(sub: &str, name: &str, value: u32) -> bool {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut hk: HKEY = null_mut();
        let rc = RegCreateKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, null(), 0, 0x0002, null(), &mut hk, null_mut());
        if rc != 0 {
            return false;
        }
        let rc = RegSetValueExW(hk, wn.as_ptr(), 0, 4 /*REG_DWORD*/, &value as *const u32 as *const u8, 4);
        RegCloseKey(hk);
        rc == 0
    }
}

fn reg_dword_delete(sub: &str, name: &str) -> bool {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut hk: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, 0x0002, &mut hk) != 0 {
            return false;
        }
        let rc = RegDeleteValueW(hk, wn.as_ptr());
        RegCloseKey(hk);
        rc == 0
    }
}

/// 内置「资源管理器悬停备注卡片」开关（自身设置缺省为开）
fn note_card_on() -> bool {
    reg_dword_get(SETTINGS_SUBKEY, REG_VALUE_NOTE_CARD) != Some(0)
}

/// 资源管理器悬停提示当前是否开启（ShowInfoTip 缺失按系统默认视为开）
fn explorer_infotip_enabled() -> bool {
    reg_dword_get(EXPLORER_ADV_SUBKEY, REG_VALUE_SHOW_INFOTIP) != Some(0)
}

/// 校正系统原生悬停提示 ShowInfoTip：内置悬停卡片开启时记住并强制关闭原生提示，关闭时恢复
fn sync_explorer_infotip() -> bool {
    if note_card_on() {
        if reg_dword_get(SETTINGS_SUBKEY, REG_VALUE_INFOTIP_BEFORE_HINT).is_none() {
            let prev: u32 = if explorer_infotip_enabled() { 1 } else { 0 };
            let _ = reg_dword_set(SETTINGS_SUBKEY, REG_VALUE_INFOTIP_BEFORE_HINT, prev);
        }
        if explorer_infotip_enabled() {
            return reg_dword_set(EXPLORER_ADV_SUBKEY, REG_VALUE_SHOW_INFOTIP, 0);
        }
        return false;
    }
    if let Some(prev) = reg_dword_get(SETTINGS_SUBKEY, REG_VALUE_INFOTIP_BEFORE_HINT) {
        let _ = reg_dword_delete(SETTINGS_SUBKEY, REG_VALUE_INFOTIP_BEFORE_HINT);
        let want = prev != 0;
        if want != explorer_infotip_enabled() {
            return reg_dword_set(EXPLORER_ADV_SUBKEY, REG_VALUE_SHOW_INFOTIP, if want { 1 } else { 0 });
        }
    }
    false
}

// ---------------- 插件（登记引用导入，随 FolderRemark 自启） ----------------
const PLUGINS_SUBKEY_ROOT: &str = r"Software\FolderRemark\Plugins";

#[derive(Clone)]
struct Plugin { name: String, path: String, on: bool, missing: bool }

fn plugin_subkey(name: &str) -> String {
    format!("{}\\{}", PLUGINS_SUBKEY_ROOT, name)
}

fn find_pythonw() -> Option<String> {
    if let Ok(home) = std::env::var("LOCALAPPDATA") {
        let c = std::path::Path::new(&home).join("Programs").join("Python").join("Python313").join("pythonw.exe");
        if c.is_file() {
            return Some(c.to_string_lossy().into_owned());
        }
    }
    if let Ok(path) = std::env::var("PATH") {
        for d in path.split(';') {
            let d = d.trim().trim_matches('"');
            if d.is_empty() {
                continue;
            }
            let c = std::path::Path::new(d).join("pythonw.exe");
            if c.is_file() {
                return Some(c.to_string_lossy().into_owned());
            }
        }
    }
    None
}

/// 读 HKCU 下 REG_SZ 值
fn reg_sz_get(sub: &str, name: &str) -> Option<String> {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut ty: u32 = 0;
        let mut size: u32 = 0;
        let flags = 0x2 | 0x4; // RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ
        let rc = RegGetValueW(HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), flags, &mut ty, null_mut(), &mut size);
        if rc != 0 || size == 0 {
            return None;
        }
        let mut buf: Vec<u16> = vec![0; size as usize / 2 + 2];
        let mut size2 = (buf.len() * 2) as u32;
        let rc = RegGetValueW(HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), flags, &mut ty, buf.as_mut_ptr() as *mut c_void, &mut size2);
        if rc != 0 {
            return None;
        }
        let len = (size2 as usize / 2).saturating_sub(1);
        let s = String::from_utf16_lossy(&buf[..len.min(buf.len())]);
        if s.trim().is_empty() { None } else { Some(s) }
    }
}

/// 写 HKCU 下 REG_SZ 值（新建/覆盖）
fn reg_sz_set(sub: &str, name: &str, value: &str) -> bool {
    let wsub = wide(sub);
    unsafe {
        let mut hk: HKEY = null_mut();
        let rc = RegCreateKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, null(), 0, 0x0002, null(), &mut hk, null_mut());
        if rc != 0 {
            return false;
        }
        let rc = reg_set_str(hk, Some(name), value);
        RegCloseKey(hk);
        rc == 0
    }
}

fn plugin_is_ext(p: &std::path::Path) -> bool {
    matches!(
        p.extension().and_then(|s| s.to_str()).map(|s| s.to_ascii_lowercase()).as_deref(),
        Some("py") | Some("exe")
    )
}

/// 从单文件或文件夹解析出插件入口文件路径（.py / .exe）
fn plugin_entry_path(src: &str) -> Result<String, String> {
    let src = src.trim().trim_matches('"');
    let path = std::path::Path::new(src);
    if !path.exists() {
        return Err(format!("路径不存在：{}", src));
    }
    if path.is_dir() {
        let dir_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        for ext in ["py", "exe"] {
            let cand = path.join(format!("{}.{}", dir_name, ext));
            if cand.is_file() {
                return Ok(cand.to_string_lossy().into_owned());
            }
        }
        let mut found: Vec<String> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(path) {
            for e in rd.flatten() {
                let ep = e.path();
                if ep.is_file() && plugin_is_ext(&ep) {
                    found.push(ep.to_string_lossy().into_owned());
                }
            }
        }
        return match found.len() {
            1 => Ok(found.remove(0)),
            0 => Err("文件夹里没找到入口插件：需要与文件夹同名的 .py/.exe，或文件夹内只有一个 .py/.exe".to_string()),
            _ => Err(format!("文件夹里有多个候选插件（{} 个），请直接选择入口文件导入", found.len())),
        };
    }
    if plugin_is_ext(path) {
        Ok(path.to_string_lossy().into_owned())
    } else {
        Err("不支持的插件类型：只支持 .py 或 .exe".to_string())
    }
}

/// 登记一个插件（引用原路径，不复制文件）；新导入的插件默认关闭
fn plugin_add(src: &str) -> Result<String, String> {
    let entry = plugin_entry_path(src)?;
    let stem = std::path::Path::new(&entry).file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
    if stem.is_empty() {
        return Err("无法识别插件名".to_string());
    }
    if stem.eq_ignore_ascii_case("FolderRemark") {
        return Err("插件名不能与 FolderRemark 重名".to_string());
    }
    let sub = plugin_subkey(&stem);
    if let Some(old) = reg_sz_get(&sub, "Path") {
        if old.eq_ignore_ascii_case(&entry) {
            return Err(format!("插件 {} 已经导入过了", stem));
        }
        return Err(format!("已存在同名插件 {}（{}）", stem, old));
    }
    if !reg_sz_set(&sub, "Path", &entry) || !reg_dword_set(&sub, "On", 0) {
        return Err("写入插件配置失败：无法写入注册表".to_string());
    }
    Ok(stem)
}

/// 移除一个已导入插件：若处于开启先调 --quit 让插件退出，再删注册表登记（不删源文件）
fn plugin_remove(name: &str) -> Result<(), String> {
    let sub = plugin_subkey(name);
    let path = reg_sz_get(&sub, "Path");
    let on = reg_dword_get(&sub, "On") == Some(1);
    if on {
        if let Some(p) = path {
            plugin_quit(&p);
        }
    }
    unsafe {
        let wsub = wide(&sub);
        let rc = RegDeleteTreeW(HKEY_CURRENT_USER, wsub.as_ptr());
        if rc != 0 {
            return Err(format!("移除插件失败（注册表错误 {}）", rc));
        }
    }
    Ok(())
}

/// 列出已导入插件（读注册表，检查入口文件是否还在）
fn plugin_list() -> Vec<Plugin> {
    let mut names: Vec<String> = Vec::new();
    let wsub = wide(PLUGINS_SUBKEY_ROOT);
    unsafe {
        let mut hk: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, 0x20019, &mut hk) != 0 {
            return Vec::new();
        }
        let mut idx = 0u32;
        loop {
            let mut buf = [0u16; 256];
            let mut len = buf.len() as u32;
            let rc = RegEnumKeyExW(hk, idx, buf.as_mut_ptr(), &mut len, null_mut(), null_mut(), null_mut(), null_mut());
            if rc != 0 {
                break;
            }
            names.push(String::from_utf16_lossy(&buf[..len as usize]));
            idx += 1;
        }
        RegCloseKey(hk);
    }
    names.sort();
    let mut out = Vec::new();
    for name in names {
        let sub = plugin_subkey(&name);
        if let Some(path) = reg_sz_get(&sub, "Path") {
            let on = reg_dword_get(&sub, "On") == Some(1);
            let missing = !std::path::Path::new(&path).is_file();
            out.push(Plugin { name, path, on, missing });
        }
    }
    out
}

/// 返回 (启动程序, 是否 Python 脚本)
fn plugin_program(path: &str) -> Result<(String, bool), String> {
    let ext = std::path::Path::new(path)
        .extension().and_then(|s| s.to_str()).map(|s| s.to_ascii_lowercase()).unwrap_or_default();
    if ext == "py" {
        find_pythonw().map(|p| (p, true)).ok_or_else(|| "找不到 pythonw.exe，无法运行 Python 插件".to_string())
    } else if ext == "exe" {
        Ok((path.to_string(), false))
    } else {
        Err("不支持的插件类型：只支持 .py 或 .exe".to_string())
    }
}

fn plugin_spawn(path: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let (prog, is_py) = plugin_program(path)?;
    let mut cmd = std::process::Command::new(&prog);
    if is_py {
        cmd.arg(path);
    }
    cmd.creation_flags(0x0800_0000 /*CREATE_NO_WINDOW*/);
    cmd.spawn().map(|_| ()).map_err(|e| format!("启动插件失败：{}", e))
}

/// 让插件自行退出（插件约定支持 --quit 参数，如 ArkeNoteHint）
fn plugin_quit(path: &str) {
    use std::os::windows::process::CommandExt;
    if let Ok((prog, is_py)) = plugin_program(path) {
        let mut cmd = std::process::Command::new(&prog);
        if is_py {
            cmd.arg(path);
        }
        cmd.arg("--quit");
        cmd.creation_flags(0x0800_0000);
        let _ = cmd.spawn();
    }
}

/// 开机自启时拉起所有处于开启状态的插件
fn plugin_start_enabled() {
    for p in plugin_list() {
        if p.on && !p.missing {
            let _ = plugin_spawn(&p.path);
        }
    }
}

/// 一次性迁移旧版：把旧的 Run\ArkeNoteHint 或兄弟目录里的 ArkeNoteHint.py 登记为插件；
/// 旧的独立 Run 项不再使用（插件开机自启统一由 FolderRemark --startup 负责）。
fn plugin_migrate_legacy(exe_dir: &str) {
    let sub = plugin_subkey("ArkeNoteHint");
    let legacy_run = reg_run_get("ArkeNoteHint");
    if reg_sz_get(&sub, "Path").is_none() {
        let mut cand: Option<String> = None;
        if let Some(cmd) = &legacy_run {
            // 命令形如 "<pythonw>" "<script.py>"：取最后一个存在的 .py/.exe（跳过解释器）
            for seg in cmd.split('"') {
                let seg = seg.trim();
                let low = seg.to_ascii_lowercase();
                if (low.ends_with(".py") || low.ends_with(".exe")) && std::path::Path::new(seg).is_file() {
                    cand = Some(seg.to_string());
                }
            }
        }
        if cand.is_none() {
            if let Some(p) = std::path::Path::new(exe_dir).parent() {
                let s = p.join("ArkeNoteHint").join("ArkeNoteHint.py");
                if s.is_file() {
                    cand = Some(s.to_string_lossy().into_owned());
                }
            }
        }
        if let Some(entry) = cand {
            if reg_sz_set(&sub, "Path", &entry) {
                reg_dword_set(&sub, "On", if legacy_run.is_some() { 1 } else { 0 });
            }
        }
    }
    if legacy_run.is_some() {
        reg_run_delete("ArkeNoteHint");
    }
}

/// 保存/删除备注后是否关闭窗口（自身设置缺省为开，保持原有行为）
fn close_after_save_on() -> bool {
    reg_dword_get(SETTINGS_SUBKEY, REG_VALUE_CLOSE_AFTER_SAVE) != Some(0)
}

fn hover_delay_ms() -> u32 {
    match reg_dword_get(SETTINGS_SUBKEY, REG_VALUE_HOVER_DELAY) {
        Some(v) if (HOVER_DELAY_MIN..=HOVER_DELAY_MAX).contains(&v) => v,
        _ => HOVER_DELAY_DEFAULT,
    }
}

/// 旧版 ExplorerNoteHint 外部插件已内置：停止其进程并清掉插件登记
fn remove_legacy_hint_plugin() {
    let sub = plugin_subkey(HINT_PLUGIN_NAME);
    if let Some(p) = reg_sz_get(&sub, "Path") {
        if std::path::Path::new(&p).is_file() {
            plugin_quit(&p);
        }
    }
    let w = wide(&sub);
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, w.as_ptr()); }
}

/// 系统「打开文件」对话框：选单个插件文件（.py / .exe）
fn pick_plugin_file(owner: HWND) -> Option<String> {
    let mut buf: Vec<u16> = vec![0; 1024];
    let filter = wide("插件文件 (*.py;*.exe)\0*.py;*.exe\0所有文件 (*.*)\0*.*\0");
    let title = wide("选择要导入的插件文件");
    unsafe {
        let mut ofn: OPENFILENAMEW = std::mem::zeroed();
        ofn.l_struct_size = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwnd_owner = owner;
        ofn.lpstr_filter = filter.as_ptr();
        ofn.n_filter_index = 1;
        ofn.lpstr_file = buf.as_mut_ptr();
        ofn.n_max_file = buf.len() as u32;
        ofn.lpstr_title = title.as_ptr();
        ofn.flags = 0x0008_0000 | 0x0000_1000 | 0x0000_0800 | 0x8 | 0x4;
        if GetOpenFileNameW(&mut ofn) == 0 {
            return None;
        }
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    if end == 0 { None } else { Some(String::from_utf16_lossy(&buf[..end])) }
}

/// 系统「浏览文件夹」对话框：选插件文件夹
fn pick_plugin_folder(owner: HWND) -> Option<String> {
    let title = wide("选择插件文件夹（内含与文件夹同名的 .py/.exe，或只有一个 .py/.exe）");
    let mut display = vec![0u16; 260];
    unsafe {
        let hr = CoInitializeEx(null_mut(), 0x2 /*COINIT_APARTMENTTHREADED*/);
        let mut bi: BROWSEINFOW = std::mem::zeroed();
        bi.hwnd_owner = owner;
        bi.psz_display_name = display.as_mut_ptr();
        bi.lpsz_title = title.as_ptr();
        bi.ul_flags = 0x0001 | 0x0040; // BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE
        let pidl = SHBrowseForFolderW(&mut bi);
        let mut out: Option<String> = None;
        if !pidl.is_null() {
            let mut path = [0u16; 260];
            if SHGetPathFromIDListW(pidl, path.as_mut_ptr()) != 0 {
                let end = path.iter().position(|&c| c == 0).unwrap_or(path.len());
                out = Some(String::from_utf16_lossy(&path[..end]));
            }
            CoTaskMemFree(pidl);
        }
        if hr >= 0 {
            CoUninitialize();
        }
        out
    }
}


// ---------------- 快捷键（可自定义，存 HKCU\Software\FolderRemark） ----------------
const SC_VALUE_SAVE: &str = "ShortcutSave";
const SC_VALUE_CANCEL: &str = "ShortcutCancel";
const SC_VALUE_DELETE: &str = "ShortcutDelete";

#[derive(Clone, Copy, PartialEq)]
enum ScSlot { Save, Cancel, Delete }

#[derive(Clone, Copy, PartialEq, Debug)]
struct ScKey { ctrl: bool, alt: bool, shift: bool, vk: u32 }

fn key_down(vk: i32) -> bool {
    (unsafe { GetKeyState(vk) } as u16) & 0x8000 != 0
}

fn mods_down() -> (bool, bool, bool) {
    (key_down(17), key_down(18), key_down(16))
}

fn is_modifier_vk(vk: u32) -> bool {
    matches!(vk, 16..=18 | 91 | 92 | 160..=165)
}

fn vk_to_name(vk: u32) -> Option<String> {
    let special = match vk {
        8 => Some("Backspace"), 9 => Some("Tab"), 13 => Some("Enter"), 27 => Some("Esc"),
        32 => Some("Space"), 46 => Some("Delete"), 33 => Some("PgUp"), 34 => Some("PgDn"),
        35 => Some("End"), 36 => Some("Home"), 37 => Some("Left"), 38 => Some("Up"),
        39 => Some("Right"), 40 => Some("Down"), 45 => Some("Insert"),
        112..=123 => Some(match vk {
            112 => "F1", 113 => "F2", 114 => "F3", 115 => "F4", 116 => "F5", 117 => "F6",
            118 => "F7", 119 => "F8", 120 => "F9", 121 => "F10", 122 => "F11", _ => "F12",
        }),
        _ => None,
    };
    if let Some(n) = special {
        return Some(n.to_string());
    }
    if (48..=57).contains(&vk) {
        return Some(((b'0' + (vk - 48) as u8) as char).to_string());
    }
    if (65..=90).contains(&vk) {
        return Some(((b'A' + (vk - 65) as u8) as char).to_string());
    }
    None
}

fn name_to_vk(name: &str) -> Option<u32> {
    let n = name.trim().to_ascii_uppercase();
    let special = match n.as_str() {
        "BACKSPACE" => Some(8), "TAB" => Some(9), "ENTER" | "RETURN" => Some(13), "ESC" | "ESCAPE" => Some(27),
        "SPACE" => Some(32), "DELETE" | "DEL" => Some(46), "PGUP" => Some(33), "PGDN" => Some(34),
        "END" => Some(35), "HOME" => Some(36), "LEFT" => Some(37), "UP" => Some(38),
        "RIGHT" => Some(39), "DOWN" => Some(40), "INSERT" | "INS" => Some(45),
        _ => None,
    };
    if let Some(v) = special {
        return Some(v);
    }
    if n.len() >= 2 && n.starts_with('F') {
        if let Ok(num) = n[1..].parse::<u32>() {
            if (1..=12).contains(&num) {
                return Some(111 + num);
            }
        }
    }
    if n.len() == 1 {
        let c = n.as_bytes()[0];
        if c.is_ascii_digit() {
            return Some(c as u32);
        }
        if c.is_ascii_uppercase() {
            return Some(c as u32);
        }
    }
    None
}

impl ScKey {
    fn parse(raw: &str) -> Option<ScKey> {
        let mut k = ScKey { ctrl: false, alt: false, shift: false, vk: 0 };
        let parts: Vec<&str> = raw.split('+').map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
        if parts.is_empty() {
            return None;
        }
        for part in &parts[..parts.len() - 1] {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => k.ctrl = true,
                "alt" => k.alt = true,
                "shift" => k.shift = true,
                _ => return None,
            }
        }
        k.vk = name_to_vk(parts[parts.len() - 1])?;
        if is_modifier_vk(k.vk) {
            return None;
        }
        Some(k)
    }

    fn format(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.ctrl { parts.push("Ctrl".to_string()); }
        if self.alt { parts.push("Alt".to_string()); }
        if self.shift { parts.push("Shift".to_string()); }
        parts.push(vk_to_name(self.vk).unwrap_or_else(|| "?".to_string()));
        parts.join("+")
    }

    fn label(&self) -> String {
        self.format().replace('+', " + ")
    }

    fn matches(&self, vk: u32) -> bool {
        let (c, a, s) = mods_down();
        self.vk == vk && self.ctrl == c && self.alt == a && self.shift == s
    }
}

fn sc_save_default() -> ScKey { ScKey { ctrl: true, alt: false, shift: false, vk: 13 } }
fn sc_cancel_default() -> ScKey { ScKey { ctrl: false, alt: false, shift: false, vk: 27 } }
fn sc_delete_default() -> ScKey { ScKey { ctrl: true, alt: false, shift: false, vk: 46 } }

fn slot_value_name(slot: ScSlot) -> &'static str {
    match slot {
        ScSlot::Save => SC_VALUE_SAVE,
        ScSlot::Cancel => SC_VALUE_CANCEL,
        ScSlot::Delete => SC_VALUE_DELETE,
    }
}

fn slot_title(slot: ScSlot) -> &'static str {
    match slot {
        ScSlot::Save => "保存备注",
        ScSlot::Cancel => "取消 / 关闭备注",
        ScSlot::Delete => "删除备注",
    }
}

fn load_shortcut(slot: ScSlot) -> ScKey {
    let def = match slot {
        ScSlot::Save => sc_save_default(),
        ScSlot::Cancel => sc_cancel_default(),
        ScSlot::Delete => sc_delete_default(),
    };
    reg_sz_get(SETTINGS_SUBKEY, slot_value_name(slot)).and_then(|s| ScKey::parse(&s)).unwrap_or(def)
}

fn save_shortcut(slot: ScSlot, key: &ScKey) -> bool {
    reg_sz_set(SETTINGS_SUBKEY, slot_value_name(slot), &key.format())
}

/// 合法的快捷键：Esc / F1–F12 可单按；其余键必须搭配 Ctrl 或 Alt（避免抢占普通文字输入）
fn shortcut_valid(k: &ScKey) -> bool {
    if is_modifier_vk(k.vk) || vk_to_name(k.vk).is_none() {
        return false;
    }
    if k.vk == 27 || (112..=123).contains(&k.vk) {
        return true;
    }
    k.ctrl || k.alt
}

fn state_shortcut(st: &State, slot: ScSlot) -> ScKey {
    match slot {
        ScSlot::Save => st.sc_save,
        ScSlot::Cancel => st.sc_cancel,
        ScSlot::Delete => st.sc_delete,
    }
}

fn shortcut_conflict(st: &State, slot: ScSlot, key: &ScKey) -> Option<&'static str> {
    for other in [ScSlot::Save, ScSlot::Cancel, ScSlot::Delete] {
        if other != slot && state_shortcut(st, other) == *key {
            return Some(slot_title(other));
        }
    }
    None
}

fn shortcut_matches(st: &State, slot: ScSlot, vk: u32) -> bool {
    state_shortcut(st, slot).matches(vk)
}

// ---------------- 内置：资源管理器悬停备注卡片（原 ExplorerNoteHint 插件） ----------------
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

static HOVER_NOTE_ON: AtomicBool = AtomicBool::new(false);

#[repr(C)]
#[derive(Clone, Copy)]
struct GUID { d1: u32, d2: u16, d3: u16, d4: [u8; 8] }
const GUID_NULL: GUID = GUID { d1: 0, d2: 0, d3: 0, d4: [0; 8] };
const CLSID_SHELL_APP: GUID = GUID { d1: 0x13709620, d2: 0xC279, d3: 0x11CE, d4: [0xA4, 0x9E, 0x44, 0x45, 0x53, 0x54, 0x00, 0x00] };
const CLSID_CUIAUTOMATION: GUID = GUID { d1: 0xFF48DBA4, d2: 0x60EF, d3: 0x4201, d4: [0xAA, 0x87, 0x54, 0x10, 0x3E, 0xEF, 0x59, 0x4E] };
const IID_IDISPATCH: GUID = GUID { d1: 0x00020400, d2: 0, d3: 0, d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };
const IID_IUIAUTOMATION: GUID = GUID { d1: 0x30CBE57D, d2: 0xD9D0, d3: 0x452A, d4: [0xAB, 0x13, 0x7A, 0xC5, 0xAC, 0x48, 0x25, 0xEE] };

#[repr(C)]
#[derive(Clone, Copy)]
struct VARIANT {
    vt: u16,
    r1: u16,
    r2: u16,
    r3: u16,
    data: [usize; 2],
}
const _: () = assert!(std::mem::size_of::<VARIANT>() == 24);

#[repr(C)]
struct DISPPARAMS {
    rgvarg: *mut VARIANT,
    rgdispid_named_args: *mut i32,
    c_args: u32,
    c_named_args: u32,
}

fn variant_empty() -> VARIANT { VARIANT { vt: 0, r1: 0, r2: 0, r3: 0, data: [0, 0] } }
fn variant_i4(v: i32) -> VARIANT {
    let mut x = variant_empty();
    x.vt = 3;
    x.data[0] = v as u32 as usize;
    x
}

unsafe fn com_fn<T: Copy>(p: *mut c_void, idx: usize) -> T {
    let vt = *(p as *const *const usize);
    let fp = *vt.add(idx);
    std::mem::transmute_copy::<usize, T>(&fp)
}

unsafe fn com_release(p: *mut c_void) {
    if p.is_null() {
        return;
    }
    let f: unsafe extern "system" fn(*mut c_void) -> u32 = com_fn(p, 2);
    f(p);
}

unsafe fn variant_bstr_value(v: &VARIANT) -> Option<String> {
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

unsafe fn variant_int(v: &VARIANT) -> Option<i64> {
    match v.vt {
        2 => Some(v.data[0] as u16 as i16 as i64),
        3 => Some(v.data[0] as u32 as i32 as i64),
        20 | 21 => Some(v.data[0] as i64),
        _ => None,
    }
}

/// 通过 IDispatch 调用属性/方法（flags：2=PROPERTYGET，3=METHOD|PROPERTYGET）
unsafe fn disp_invoke(idisp: *mut c_void, name: &str, args: &[VARIANT], flags: u16) -> Option<VARIANT> {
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

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn url_to_path(url: &str) -> Option<String> {
    let low = url.to_ascii_lowercase();
    if !low.starts_with("file:") {
        return None;
    }
    let mut rest = &url[5..];
    let unc = rest.starts_with("//") && !rest.starts_with("///");
    if rest.starts_with("///") {
        rest = &rest[2..];
    } else if rest.starts_with("//") {
        rest = &rest[1..];
    }
    let dec = pct_decode(rest);
    let mut path = if unc {
        format!("\\\\{}", dec.trim_start_matches('/').replace('/', "\\"))
    } else {
        let d = if dec.starts_with('/') && dec.len() >= 3 && dec.as_bytes()[2] == b':' { &dec[1..] } else { dec.as_str() };
        d.replace('/', "\\")
    };
    while path.len() > 3 && path.ends_with('\\') {
        path.pop();
    }
    if path.ends_with(':') {
        path.push('\\');
    }
    Some(path)
}

fn reg_str_any(sub: &str, name: &str) -> Option<String> {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut ty: u32 = 0;
        let mut size: u32 = 0;
        let mut rc = RegGetValueW(HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), 0x2 | 0x4, &mut ty, null_mut(), &mut size);
        if rc != 0 || size == 0 {
            return None;
        }
        let mut buf: Vec<u16> = vec![0; size as usize / 2 + 2];
        let mut sz2 = (buf.len() * 2) as u32;
        rc = RegGetValueW(HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), 0x2 | 0x4, &mut ty, buf.as_mut_ptr() as *mut c_void, &mut sz2);
        if rc != 0 {
            return None;
        }
        let n = (sz2 as usize / 2).min(buf.len());
        Some(String::from_utf16_lossy(&buf[..n]).trim_end_matches('\0').to_string())
    }
}

fn expand_env_wide(s: &str) -> String {
    let w = wide(s);
    let mut buf = vec![0u16; 1024];
    let n = unsafe { ExpandEnvironmentStringsW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) };
    if n > 0 && (n as usize) <= buf.len() {
        String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)])
    } else {
        s.to_string()
    }
}

fn utf16le_lossy(bytes: &[u8]) -> String {
    let mut units: Vec<u16> = Vec::with_capacity(bytes.len() / 2);
    for ch in bytes.chunks_exact(2) {
        units.push(u16::from_le_bytes([ch[0], ch[1]]));
    }
    String::from_utf16_lossy(&units)
}

fn strip_pin_label(label: &str) -> String {
    let t = label.trim();
    if t.ends_with(')') {
        if let Some(pos) = t.rfind('(') {
            let inside = t[pos + 1..t.len() - 1].trim().to_lowercase();
            if inside.starts_with("已固定") || inside.starts_with("pinned") {
                return t[..pos].trim().to_string();
            }
        }
    }
    t.to_string()
}

fn drive_root_of(label: &str) -> Option<String> {
    let b = label.as_bytes();
    for i in 0..b.len() {
        if b[i] == b'(' && i + 3 < b.len() && b[i + 1].is_ascii_alphabetic() && b[i + 2] == b':' && b[i + 3] == b')' {
            return Some(format!("{}:\\", (b[i + 1] as char).to_ascii_uppercase()));
        }
    }
    if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        return Some(format!("{}:\\", (b[0] as char).to_ascii_uppercase()));
    }
    None
}

struct HoverCache {
    known: HashMap<String, String>,
    known_t: Option<Instant>,
    quick: HashMap<String, String>,
    quick_t: Option<Instant>,
    win_cache: HashMap<usize, (Instant, Option<String>)>,
    note_cache: HashMap<String, (Instant, String)>,
    shell: *mut c_void,
}

fn refresh_known(cache: &mut HoverCache) {
    if let Some(t) = cache.known_t {
        if t.elapsed() < Duration::from_secs(30) {
            return;
        }
    }
    let mut mp: HashMap<String, String> = HashMap::new();
    let sub = r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";
    let pairs: [(&str, &[&str]); 5] = [
        ("Desktop", &["Desktop", "桌面"]),
        ("Personal", &["Documents", "文档"]),
        ("My Pictures", &["Pictures", "图片"]),
        ("My Music", &["Music", "音乐"]),
        ("My Video", &["Videos", "视频"]),
    ];
    for (val, names) in pairs {
        if let Some(p) = reg_str_any(sub, val) {
            let p = expand_env_wide(&p);
            if std::path::Path::new(&p).is_dir() {
                for n in names {
                    mp.insert(n.to_lowercase(), p.clone());
                }
            }
        }
    }
    if let Some(p) = reg_str_any(sub, "{374DE290-123F-4565-9164-39C4925E467B}") {
        let p = expand_env_wide(&p);
        if std::path::Path::new(&p).is_dir() {
            mp.insert("downloads".to_string(), p.clone());
            mp.insert("下载".to_string(), p);
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        let fallback: [(&[&str], &str); 6] = [
            (&["Desktop", "桌面"], "Desktop"),
            (&["Downloads", "下载"], "Downloads"),
            (&["Documents", "文档"], "Documents"),
            (&["Pictures", "图片"], "Pictures"),
            (&["Music", "音乐"], "Music"),
            (&["Videos", "视频"], "Videos"),
        ];
        for (names, rel) in fallback {
            let p = std::path::Path::new(&home).join(rel);
            if p.is_dir() {
                let s = p.to_string_lossy().into_owned();
                for n in names {
                    mp.entry(n.to_lowercase()).or_insert_with(|| s.clone());
                }
            }
        }
    }
    cache.known = mp;
    cache.known_t = Some(Instant::now());
}

fn refresh_quick(cache: &mut HoverCache) {
    if let Some(t) = cache.quick_t {
        if t.elapsed() < Duration::from_secs(10) {
            return;
        }
    }
    let mut mp: HashMap<String, String> = HashMap::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        let f = std::path::Path::new(&appdata).join(r"Microsoft\Windows\Recent\AutomaticDestinations\f01b4d95cf55d32a.automaticDestinations-ms");
        if let Ok(data) = std::fs::read(&f) {
            let s = utf16le_lossy(&data);
            let chars: Vec<char> = s.chars().collect();
            let mut i = 0usize;
            while i + 3 < chars.len() {
                let c0 = chars[i];
                if c0.is_ascii_alphabetic() && chars[i + 1] == ':' && chars[i + 2] == '\\' {
                    let mut j = i + 3;
                    let mut p = String::new();
                    p.push(c0);
                    p.push(':');
                    p.push('\\');
                    while j < chars.len() && p.chars().count() < 221 {
                        let c = chars[j];
                        if c == '\0' || c == '\r' || c == '\n' || c == '"' || c == '<' || c == '>' || c == '|' || c == '*' || c == '?' {
                            break;
                        }
                        p.push(c);
                        j += 1;
                    }
                    let trimmed = p.trim_end_matches('\\').to_string();
                    i = j.max(i + 1);
                    if trimmed.chars().count() < 4 {
                        continue;
                    }
                    let path = std::path::Path::new(&trimmed);
                    if !path.is_dir() {
                        continue;
                    }
                    if let Some(base) = path.file_name().and_then(|x| x.to_str()) {
                        let k = base.to_lowercase();
                        if !k.is_empty() {
                            mp.entry(k).or_insert_with(|| trimmed.clone());
                        }
                    }
                } else {
                    i += 1;
                }
            }
        }
    }
    cache.quick = mp;
    cache.quick_t = Some(Instant::now());
}

fn resolve_tree(names: &[String], cache: &mut HoverCache) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    refresh_known(cache);
    let mut path: Option<String> = None;
    for raw in names {
        let mut label = raw.trim().to_string();
        if label.is_empty() {
            continue;
        }
        if path.is_none() && matches!(label.as_str(), "此电脑" | "This PC" | "桌面" | "Desktop" | "主文件夹" | "Home" | "图库" | "Gallery" | "网络" | "Network" | "OneDrive") {
            continue;
        }
        label = strip_pin_label(&label);
        if label.is_empty() {
            continue;
        }
        if path.is_none() {
            if let Some(d) = drive_root_of(&label) {
                path = Some(d);
                continue;
            }
            let key = label.to_lowercase();
            if let Some(kp) = cache.known.get(&key).cloned() {
                if std::path::Path::new(&kp).is_dir() {
                    path = Some(kp);
                    continue;
                }
            }
            refresh_quick(cache);
            if let Some(qp) = cache.quick.get(&key).cloned() {
                if std::path::Path::new(&qp).is_dir() {
                    path = Some(qp);
                    continue;
                }
            }
            return None;
        } else {
            let base = path.clone().unwrap_or_default();
            let nxt = std::path::Path::new(&base).join(&label);
            if nxt.is_dir() {
                path = Some(nxt.to_string_lossy().into_owned());
            } else {
                return None;
            }
        }
    }
    match path {
        Some(p) if std::path::Path::new(&p).is_dir() => Some(p),
        _ => None,
    }
}

fn window_folder_path(hwnd: usize, cache: &mut HoverCache) -> Option<String> {
    if let Some((t, p)) = cache.win_cache.get(&hwnd) {
        if t.elapsed() < Duration::from_secs(1) {
            return p.clone();
        }
    }
    let mut path: Option<String> = None;
    unsafe {
        if cache.shell.is_null() {
            let mut p: *mut c_void = null_mut();
            let hr = CoCreateInstance(&CLSID_SHELL_APP, null_mut(), 0x17, &IID_IDISPATCH, &mut p);
            if hr >= 0 {
                cache.shell = p;
            }
        }
        if !cache.shell.is_null() {
            if let Some(mut wv) = disp_invoke(cache.shell, "Windows", &[], 3) {
                let wptr = if wv.vt == 9 { wv.data[0] as *mut c_void } else { null_mut() };
                if !wptr.is_null() {
                    let mut cnt = 0i64;
                    if let Some(mut cv) = disp_invoke(wptr, "Count", &[], 3) {
                        cnt = variant_int(&cv).unwrap_or(0);
                        VariantClear(&mut cv);
                    }
                    for i in 0..cnt {
                        let arg = variant_i4(i as i32);
                        if let Some(mut item) = disp_invoke(wptr, "Item", &[arg], 3) {
                            let iptr = if item.vt == 9 { item.data[0] as *mut c_void } else { null_mut() };
                            if !iptr.is_null() {
                                let mut wh: i64 = 0;
                                if let Some(mut hv) = disp_invoke(iptr, "HWND", &[], 3) {
                                    wh = variant_int(&hv).unwrap_or(0);
                                    VariantClear(&mut hv);
                                }
                                if wh != 0 && (wh as u64 & 0xFFFF_FFFF) == (hwnd as u64 & 0xFFFF_FFFF) {
                                    if let Some(mut uv) = disp_invoke(iptr, "LocationURL", &[], 3) {
                                        if let Some(u) = variant_bstr_value(&uv) {
                                            path = url_to_path(&u);
                                        }
                                        VariantClear(&mut uv);
                                    }
                                }
                            }
                            VariantClear(&mut item);
                        }
                        if path.is_some() {
                            break;
                        }
                    }
                }
                VariantClear(&mut wv);
            }
        }
    }
    if let Some(ref p) = path {
        if !std::path::Path::new(p).is_dir() {
            path = None;
        }
    }
    cache.win_cache.insert(hwnd, (Instant::now(), path.clone()));
    if cache.win_cache.len() > 64 {
        cache.win_cache.clear();
    }
    path
}

fn resolve_list(name: &str, hwnd: usize, cache: &mut HoverCache) -> Option<String> {
    let nm = name.trim();
    if nm.is_empty() {
        return None;
    }
    let base = window_folder_path(hwnd, cache)?;
    let mut cands: Vec<String> = vec![nm.to_string()];
    if let Some(pos) = nm.find(',') {
        cands.push(nm[..pos].trim().to_string());
    }
    for c in cands {
        if c.is_empty() {
            continue;
        }
        let p = std::path::Path::new(&base).join(&c);
        if p.is_dir() {
            return Some(p.to_string_lossy().into_owned());
        }
    }
    None
}

fn folder_note_cached(folder: &str, cache: &mut HoverCache) -> Option<String> {
    if let Some((t, n)) = cache.note_cache.get(folder) {
        if t.elapsed() < Duration::from_millis(300) {
            return if n.is_empty() { None } else { Some(n.clone()) };
        }
    }
    let note = get_folder_note(folder);
    cache.note_cache.insert(folder.to_string(), (Instant::now(), note.clone()));
    if cache.note_cache.len() > 512 {
        cache.note_cache.clear();
    }
    if note.is_empty() { None } else { Some(note) }
}

struct HoverCardState {
    text: String,
    visible: bool,
    pad_x: i32,
    pad_y: i32,
    scale: f32,
}

extern "system" fn hover_card_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        match msg {
            0x000F => {
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HoverCardState;
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                if !sp.is_null() {
                    let st = &*sp;
                    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    GetClientRect(hwnd, &mut rc);
                    let sc = if st.scale > 0.2 { st.scale } else { 1.0 };
                    let radius = (8.0 * sc).round().max(2.0) as i32;
                    round_box_ring(hdc, &rc, radius, 0x00FFFFFF, 0x00DDD1C9 /* BGR of C9D1DD */, 1);
                    let font = make_font((13.5 * sc).round() as i32, 400, "Microsoft YaHei UI");
                    let mut tr = RECT { left: st.pad_x, top: st.pad_y, right: rc.right - st.pad_x, bottom: rc.bottom - st.pad_y };
                    text_in(hdc, &st.text, &mut tr, 0x0010 | 0x0800, font, 0x0029231F /* BGR of 1F2329 */);
                    DeleteObject(font);
                }
                EndPaint(hwnd, &ps);
                0
            }
            0x0084 => -1, // WM_NCHITTEST -> HTTRANSPARENT
            0x0021 => 3,  // WM_MOUSEACTIVATE -> MA_NOACTIVATE
            0x0014 => 1,  // WM_ERASEBKGND
            0x0010 => {
                DestroyWindow(hwnd);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

fn hover_measure(text: &str, scale: f32) -> (i32, i32, i32, i32) {
    let pad_x = (12.0 * scale).round() as i32;
    let pad_y = (8.0 * scale).round() as i32;
    let max_w = (360.0 * scale).round().max(60.0) as i32;
    unsafe {
        let screen = GetDC(null_mut());
        let mem = CreateCompatibleDC(screen);
        let font = make_font((13.5 * scale).round().max(8.0) as i32, 400, "Microsoft YaHei UI");
        let old = SelectObject(mem, font);
        let mut rc = RECT { left: 0, top: 0, right: max_w, bottom: 0 };
        let w = wide(text);
        DrawTextW(mem, w.as_ptr(), -1, &mut rc, 0x0400 | 0x0010 | 0x0800);
        SelectObject(mem, old);
        DeleteObject(font);
        DeleteDC(mem);
        ReleaseDC(null_mut(), screen);
        let tw = (rc.right - rc.left).max(1);
        let th = (rc.bottom - rc.top).max(1);
        (tw + pad_x * 2, th + pad_y * 2, pad_x, pad_y)
    }
}

unsafe fn hover_show_card(card: HWND, sp: *mut HoverCardState, text: &str, cx: i32, cy: i32, scale: f32) {
    let (mut w, mut h, pad_x, pad_y) = hover_measure(text, scale);
    let sw = GetSystemMetrics(0);
    let sh = GetSystemMetrics(1);
    let mut left = cx + (16.0 * scale).round() as i32;
    let mut top = cy + (24.0 * scale).round() as i32;
    if left + w > sw - 8 {
        left = cx - w - (10.0 * scale).round() as i32;
    }
    if top + h > sh - 8 {
        top = cy - h - (12.0 * scale).round() as i32;
    }
    if left < 8 {
        left = 8;
    }
    if top < 8 {
        top = 8;
    }
    if left + w > sw - 8 {
        w = (sw - 8 - left).max(30);
    }
    let st = &mut *sp;
    let was = st.visible;
    st.text = text.to_string();
    st.pad_x = pad_x;
    st.pad_y = pad_y;
    st.scale = scale;
    st.visible = true;
    SetWindowPos(card, (-1isize) as HWND, left, top, w, h, 0x0010 | 0x0040);
    if !was {
        ShowWindow(card, 4); // SW_SHOWNOACTIVATE
    }
    InvalidateRect(card, null(), 0);
}

unsafe fn hover_hide_card(card: HWND, sp: *mut HoverCardState) {
    if !card.is_null() && !sp.is_null() && (*sp).visible {
        ShowWindow(card, 0);
        (*sp).visible = false;
    }
}

unsafe fn hover_pump() {
    let mut msg: MSG = std::mem::zeroed();
    while PeekMessageW(&mut msg, null_mut(), 0, 0, 1) != 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

unsafe fn explorer_root_at(x: i32, y: i32) -> Option<HWND> {
    let h = WindowFromPoint(POINT { x, y });
    if h.is_null() {
        return None;
    }
    let root = GetAncestor(h, 2);
    if root.is_null() {
        return None;
    }
    let mut buf = [0u16; 64];
    let n = GetClassNameW(root, buf.as_mut_ptr(), 64);
    if n <= 0 {
        return None;
    }
    let cls = String::from_utf16_lossy(&buf[..n as usize]);
    if (cls == "CabinetWClass" || cls == "ExploreWClass") && IsIconic(root) == 0 {
        Some(root)
    } else {
        None
    }
}

unsafe fn uia_read_element(el: *mut c_void) -> (i32, String, RECT, usize) {
    let f_ct: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 = com_fn(el, 21);
    let mut ctype: i32 = 0;
    f_ct(el, &mut ctype);
    let f_nm: unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> i32 = com_fn(el, 23);
    let mut bstr: *mut u16 = null_mut();
    let name = if f_nm(el, &mut bstr) >= 0 && !bstr.is_null() {
        let mut len = 0usize;
        while len < 8192 && *bstr.add(len) != 0 {
            len += 1;
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(bstr, len));
        SysFreeString(bstr);
        s
    } else {
        String::new()
    };
    let f_rc: unsafe extern "system" fn(*mut c_void, *mut RECT) -> i32 = com_fn(el, 43);
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    f_rc(el, &mut rect);
    let f_hw: unsafe extern "system" fn(*mut c_void, *mut usize) -> i32 = com_fn(el, 36);
    let mut hwnd: usize = 0;
    f_hw(el, &mut hwnd);
    (ctype, name, rect, hwnd)
}

fn rect_contains(r: &RECT, x: i32, y: i32) -> bool {
    r.right > r.left && r.left <= x && x < r.right && r.top <= y && y < r.bottom
}

#[derive(Clone, PartialEq)]
enum HoverKind {
    Side,
    List,
}

#[derive(Clone, PartialEq)]
struct HoverItem {
    kind: HoverKind,
    hwnd: usize,
    names: Vec<String>,
    rect: RECT,
}

unsafe fn hover_item_at(uia: *mut c_void, walker: *mut c_void, root: HWND, cx: i32, cy: i32) -> Option<HoverItem> {
    if uia.is_null() || walker.is_null() {
        return None;
    }
    let f_point: unsafe extern "system" fn(*mut c_void, POINT, *mut *mut c_void) -> i32 = com_fn(uia, 7);
    let mut el: *mut c_void = null_mut();
    if f_point(uia, POINT { x: cx, y: cy }, &mut el) < 0 || el.is_null() {
        return None;
    }
    let f_parent: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32 = com_fn(walker, 3);
    let mut chain: Vec<(i32, String, RECT, usize)> = Vec::new();
    let mut cur = el;
    for _ in 0..12 {
        if cur.is_null() {
            break;
        }
        let (ctype, name, rect, hwnd) = uia_read_element(cur);
        chain.push((ctype, name, rect, hwnd));
        let mut parent: *mut c_void = null_mut();
        let hr = f_parent(walker, cur, &mut parent);
        com_release(cur);
        if hr < 0 || parent.is_null() {
            cur = null_mut();
            break;
        }
        cur = parent;
    }
    if !cur.is_null() {
        com_release(cur);
    }
    let root_h = root as usize;
    if !chain.iter().any(|e| e.3 == root_h) {
        return None;
    }
    let tree_idx: Vec<usize> = chain.iter().enumerate().filter(|(_, e)| e.0 == 50024).map(|(i, _)| i).collect();
    if let Some(&first_idx) = tree_idx.first() {
        let r = chain[first_idx].2;
        if rect_contains(&r, cx, cy) {
            let names: Vec<String> = tree_idx.iter().rev().map(|&i| chain[i].1.clone()).collect();
            return Some(HoverItem { kind: HoverKind::Side, hwnd: root_h, names, rect: r });
        }
    }
    for (ctype, name, r, _) in chain.iter().take(4) {
        if *ctype == 50007 {
            if rect_contains(r, cx, cy) {
                return Some(HoverItem { kind: HoverKind::List, hwnd: root_h, names: vec![name.clone()], rect: *r });
            }
            break;
        }
    }
    None
}

unsafe fn hover_worker() {
    let _ = CoInitializeEx(null_mut(), 2); // COINIT_APARTMENTTHREADED
    let sp: *mut HoverCardState = Box::leak(Box::new(HoverCardState { text: String::new(), visible: false, pad_x: 12, pad_y: 8, scale: 1.0 }));
    let hinst = GetModuleHandleW(null_mut());
    let cls = wide("FolderRemarkHoverCard");
    let wc = WNDCLASSEXW {
        cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        wnd_proc: hover_card_proc as usize,
        cls_extra: 0,
        wnd_extra: 0,
        inst: hinst,
        icon: null_mut(),
        cursor: null_mut(),
        background: null_mut(),
        menu_name: null(),
        class_name: cls.as_ptr(),
        icon_sm: null_mut(),
    };
    RegisterClassExW(&wc);
    let title = wide("FolderRemarkHoverCard");
    let exstyle = 0x0000_0080 | 0x0000_0008 | 0x0800_0000 | 0x0000_0020;
    let card = CreateWindowExW(exstyle, cls.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, 10, 10, null_mut(), null_mut(), hinst, null_mut());
    if card.is_null() {
        return;
    }
    SetWindowLongPtrW(card, GWLP_USERDATA, sp as isize);
    let corner: u32 = 2;
    let _ = DwmSetWindowAttribute(card, DWMWA_WINDOW_CORNER_PREFERENCE, &corner as *const u32 as *const c_void, 4);

    let mut uia: *mut c_void = null_mut();
    if CoCreateInstance(&CLSID_CUIAUTOMATION, null_mut(), 1, &IID_IUIAUTOMATION, &mut uia) < 0 {
        uia = null_mut();
    }
    let mut walker: *mut c_void = null_mut();
    if !uia.is_null() {
        let f: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 = com_fn(uia, 14);
        if f(uia, &mut walker) < 0 {
            walker = null_mut();
        }
    }
    let mut cache = HoverCache {
        known: HashMap::new(),
        known_t: None,
        quick: HashMap::new(),
        quick_t: None,
        win_cache: HashMap::new(),
        note_cache: HashMap::new(),
        shell: null_mut(),
    };
    let mut cur: Option<HoverItem> = None;
    let mut enter_t = Instant::now();
    let mut shown: Option<HoverItem> = None;
    let mut last_q = Instant::now() - Duration::from_secs(1);
    let mut last_pos = (i32::MIN, i32::MIN);
    let mut cur_note: Option<String> = None;
    let mut last_resolve = Instant::now() - Duration::from_secs(10);
    let mut delay = hover_delay_ms();
    let mut delay_t = Instant::now();

    loop {
        hover_pump();
        if delay_t.elapsed() >= Duration::from_millis(500) {
            delay = hover_delay_ms();
            delay_t = Instant::now();
        }
        if !HOVER_NOTE_ON.load(Ordering::Relaxed) {
            hover_hide_card(card, sp);
            cur = None;
            shown = None;
            cur_note = None;
            std::thread::sleep(Duration::from_millis(80));
            continue;
        }
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let (cx, cy) = (pt.x, pt.y);
        let root = match explorer_root_at(cx, cy) {
            Some(h) => h,
            None => {
                if cur.is_some() || shown.is_some() {
                    cur = None;
                    shown = None;
                    cur_note = None;
                    hover_hide_card(card, sp);
                }
                std::thread::sleep(Duration::from_millis(25));
                continue;
            }
        };
        if walker.is_null() {
            std::thread::sleep(Duration::from_millis(60));
            continue;
        }
        let dpi = GetDpiForWindow(root);
        let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
        if (scale - (*sp).scale).abs() > 0.01 && (*sp).visible {
            hover_hide_card(card, sp);
        }
        let moved = cx != last_pos.0 || cy != last_pos.1;
        let q_due = last_q.elapsed() >= Duration::from_millis(if moved { 18 } else { 200 });
        if q_due {
            last_q = Instant::now();
            last_pos = (cx, cy);
            let item = hover_item_at(uia, walker, root, cx, cy);
            if item != cur {
                cur = item;
                enter_t = Instant::now();
                cur_note = None;
                last_resolve = Instant::now() - Duration::from_secs(10);
                if shown.is_some() {
                    shown = None;
                    hover_hide_card(card, sp);
                }
            }
        }
        let item_ref = match cur.as_ref() {
            Some(it) => it,
            None => {
                hover_hide_card(card, sp);
                std::thread::sleep(Duration::from_millis(25));
                continue;
            }
        };
        if cur_note.is_none() || last_resolve.elapsed() >= Duration::from_millis(800) {
            last_resolve = Instant::now();
            let folder = match item_ref.kind {
                HoverKind::Side => resolve_tree(&item_ref.names, &mut cache),
                HoverKind::List => resolve_list(item_ref.names.first().map(|s| s.as_str()).unwrap_or(""), item_ref.hwnd, &mut cache),
            };
            cur_note = match folder {
                Some(ref f) => folder_note_cached(f, &mut cache),
                None => None,
            };
        }
        let note = match cur_note.as_ref() {
            Some(n) => n,
            None => {
                if shown.is_some() {
                    shown = None;
                }
                hover_hide_card(card, sp);
                std::thread::sleep(Duration::from_millis(25));
                continue;
            }
        };
        if shown.as_ref() == cur.as_ref() {
            std::thread::sleep(Duration::from_millis(30));
            continue;
        }
        if enter_t.elapsed().as_millis() < delay as u128 {
            std::thread::sleep(Duration::from_millis(12));
            continue;
        }
        let text: String = if note.chars().count() > 2000 {
            let mut t: String = note.chars().take(2000).collect();
            t.push('…');
            t
        } else {
            note.clone()
        };
        hover_show_card(card, sp, &text, cx, cy, scale);
        shown = cur.clone();
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn start_hover_card_worker() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(250));
        unsafe { hover_worker(); }
    });
}

// ---------------- 字体/绘图 ----------------
fn make_font(px: i32, weight: i32, face: &str) -> HFONT {
    let w = wide(face);
    unsafe {
        CreateFontW(-px, 0, 0, 0, weight, 0, 0, 0, 1 /*DEFAULT_CHARSET*/, 0, 0, 5 /*CLEARTYPE_QUALITY*/, 0, w.as_ptr())
    }
}

fn text_in(hdc: HDC, s: &str, rc: &mut RECT, fmt: u32, font: HFONT, color: u32) {
    unsafe {
        let old = SelectObject(hdc, font);
        SetTextColor(hdc, color);
        SetBkMode(hdc, TRANSPARENT);
        let w = wide(s);
        DrawTextW(hdc, w.as_ptr(), -1, rc, fmt);
        SelectObject(hdc, old);
    }
}

fn fill_rect_color(hdc: HDC, rc: &RECT, color: u32) {
    unsafe {
        let br = CreateSolidBrush(color);
        FillRect(hdc, rc, br);
        DeleteObject(br);
    }
}

fn round_box(hdc: HDC, rc: &RECT, radius: i32, fill: u32, border: Option<u32>) {
    unsafe {
        let br = CreateSolidBrush(fill);
        let pen_color = border.unwrap_or(fill);
        let pen = CreatePen(PS_SOLID, 1, pen_color);
        let ob = SelectObject(hdc, br);
        let op = SelectObject(hdc, pen);
        RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius * 2, radius * 2);
        SelectObject(hdc, ob);
        SelectObject(hdc, op);
        DeleteObject(br);
        DeleteObject(pen);
    }
}

fn line(hdc: HDC, x1: i32, y1: i32, x2: i32, y2: i32, color: u32, width: i32) {
    unsafe {
        let pen = CreatePen(PS_SOLID, width.max(1), color);
        let op = SelectObject(hdc, pen);
        MoveToEx(hdc, x1, y1, null_mut());
        LineTo(hdc, x2, y2);
        SelectObject(hdc, op);
        DeleteObject(pen);
    }
}

fn round_box_ring(hdc: HDC, rc: &RECT, radius: i32, fill: u32, ring: u32, ring_w: i32) {
    round_box(hdc, rc, radius, ring, None);
    let w = ring_w.max(1);
    let inner = RECT { left: rc.left + w, top: rc.top + w, right: rc.right - w, bottom: rc.bottom - w };
    if inner.right > inner.left && inner.bottom > inner.top {
        round_box(hdc, &inner, (radius - w).max(1), fill, None);
    }
}

/// 头部小块：浅蓝圆角底 + 白色便签纸轮廓 + 三条强调色文字线
fn draw_note_tile(hdc: HDC, rc: &RECT, s: f32) {
    round_box(hdc, rc, (11.0 * s).round() as i32, C_ACCENT_SOFT, None);
    let px0 = rc.left + (11.5 * s).round() as i32;
    let py0 = rc.top + (9.0 * s).round() as i32;
    let pw = (21.0 * s).round() as i32;
    let ph = (26.0 * s).round() as i32;
    let doc = RECT { left: px0, top: py0, right: px0 + pw, bottom: py0 + ph };
    let rw = (1.5 * s).round().max(1.0) as i32;
    round_box_ring(hdc, &doc, (4.0 * s).round() as i32, C_WHITE, C_ACCENT, rw);
    let lw = (1.6 * s).round().max(1.0) as i32;
    let lx1 = px0 + (5.0 * s).round() as i32;
    let lx2 = px0 + (16.0 * s).round() as i32;
    let lx3 = px0 + (12.0 * s).round() as i32;
    let ly1 = py0 + (9.0 * s).round() as i32;
    let ly2 = py0 + (14.0 * s).round() as i32;
    let ly3 = py0 + (19.0 * s).round() as i32;
    line(hdc, lx1, ly1, lx2, ly1, C_ACCENT, lw);
    line(hdc, lx1, ly2, lx2, ly2, C_ACCENT, lw);
    line(hdc, lx1, ly3, lx3, ly3, C_ACCENT, lw);
}

/// 小文件夹图标（约 16×14 逻辑像素）
fn draw_folder_icon(hdc: HDC, x: i32, y: i32, s: f32, color: u32, bg: u32) {
    let tab = RECT {
        left: x,
        top: y + (1.5 * s).round() as i32,
        right: x + (8.0 * s).round() as i32,
        bottom: y + (6.0 * s).round() as i32,
    };
    round_box(hdc, &tab, (1.6 * s).round() as i32, color, None);
    let body = RECT {
        left: x,
        top: y + (4.0 * s).round() as i32,
        right: x + (16.5 * s).round() as i32,
        bottom: y + (14.5 * s).round() as i32,
    };
    let rw = (1.3 * s).round().max(1.0) as i32;
    round_box_ring(hdc, &body, (2.8 * s).round() as i32, bg, color, rw);
}

#[derive(Clone, Copy, PartialEq)]
enum BtnKind { Primary, Secondary, Danger, Row, Nav, Chrome }

#[derive(Clone)]
struct Btn {
    x: i32, y: i32, w: i32, h: i32,
    id: u32, label: &'static str, kind: BtnKind, visible: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Config, Editor }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { General = 0, Shortcuts = 1, Startup = 2, Mcp = 3 }

const PAGES: [Page; 4] = [Page::General, Page::Shortcuts, Page::Startup, Page::Mcp];

fn page_from_code(code: u32) -> Option<Page> {
    match code {
        0 => Some(Page::General),
        1 => Some(Page::Shortcuts),
        2 => Some(Page::Startup),
        3 => Some(Page::Mcp),
        _ => None,
    }
}

struct State {
    mode: Mode,
    page: Page,
    close_after_save: bool,
    recording: Option<ScSlot>,
    hover_delay: u32,
    sc_save: ScKey,
    sc_cancel: ScKey,
    sc_delete: ScKey,
    tray_added: bool,
    tray_icon: HICON,
    wm_taskbar_created: u32,
    mutex: HANDLE,
    back_dc: HDC,
    back_bmp: HGDIOBJ,
    back_old: HGDIOBJ,
    hwnd: HWND,
    edit: HWND,
    edit_old_proc: isize,
    inst: HINSTANCE,
    folder: String,
    exe: String,
    exe_dir: String,
    scale: f32,
    cw: i32,
    ch: i32,
    font_page: HFONT,
    font_ui: HFONT,
    font_small: HFONT,
    font_btn: HFONT,
    font_mono: HFONT,
    mcp_config: String,
    edit_bg: HBRUSH,
    hand_cursor: HCURSOR,
    arrow_cursor: HCURSOR,
    buttons: Vec<Btn>,
    hover: Option<usize>,
    pressed: Option<usize>,
    tracking: bool,
    explorer_on: bool,
    menu_on: bool,
    menu_busy: bool,
    update_busy: bool,
    update_latest: String,
    path_on: bool,
    autostart_on: bool,
    plugins: Vec<Plugin>,
    plugins_shown: usize,
    plugin_top: i32,
    mcp_top: i32,
    editor_card: RECT,
    editor_edit: RECT,
    note_exists: bool,
    status: String,
    status_ok: bool,
    edit_focused: bool,
    note_len: usize,
}

impl State {
    fn px(&self, v: f32) -> i32 { (v * self.scale).round() as i32 }

    fn layout(&mut self) {
        self.buttons.clear();
        let w = self.cw;
        let h = self.ch;
        // 右上角窗口按钮（自绘标题栏）：最小化 / 关闭
        let cbw = self.px(CHROME_BTN_W);
        let cbh = self.px(CHROME_BTN_H);
        let close_x = if self.mode == Mode::Editor { w - self.px(8.0) - cbw } else { w - self.px(10.0) - cbw };
        let min_x = close_x - self.px(4.0) - cbw;
        let cy = if self.mode == Mode::Editor { self.px(7.0) } else { self.px(8.0) };
        self.buttons.push(Btn { x: min_x, y: cy, w: cbw, h: cbh, id: BTN_CHROME_MIN, label: "min", kind: BtnKind::Chrome, visible: true });
        self.buttons.push(Btn { x: close_x, y: cy, w: cbw, h: cbh, id: BTN_CHROME_CLOSE, label: "close", kind: BtnKind::Chrome, visible: true });

        if self.mode == Mode::Editor {
            // 右键备注小窗：只有标题、路径、输入框、计数、按钮
            let cx = self.px(16.0);
            let cw = w - self.px(32.0);
            let btn_h = self.px(34.0);
            let btn_y = h - self.px(12.0) - btn_h;
            let card_top = self.px(80.0);
            let card_bottom = btn_y - self.px(26.0);
            self.editor_card = RECT { left: cx, top: card_top, right: cx + cw, bottom: card_bottom };
            let ix = self.px(10.0);
            let iy = self.px(10.0);
            self.editor_edit = RECT {
                left: self.editor_card.left + ix,
                top: self.editor_card.top + iy,
                right: self.editor_card.right - ix,
                bottom: self.editor_card.bottom - iy,
            };
            let bw_del = self.px(100.0);
            let bw_save = self.px(88.0);
            let bw_cancel = self.px(76.0);
            let x_save = cx + cw - bw_save;
            let x_cancel = x_save - self.px(8.0) - bw_cancel;
            self.buttons.push(Btn { x: cx, y: btn_y, w: bw_del, h: btn_h, id: BTN_DELETE, label: "删除备注", kind: BtnKind::Danger, visible: self.note_exists });
            self.buttons.push(Btn { x: x_cancel, y: btn_y, w: bw_cancel, h: btn_h, id: BTN_CANCEL, label: "取消", kind: BtnKind::Secondary, visible: true });
            self.buttons.push(Btn { x: x_save, y: btn_y, w: bw_save, h: btn_h, id: BTN_SAVE, label: "保存", kind: BtnKind::Primary, visible: true });
            return;
        }

        // 侧栏导航
        let nav_x = self.px(NAV_X);
        let nav_w = self.px(SIDEBAR_W - NAV_X * 2.0);
        let nav_h = self.px(NAV_H);
        let nav_gap = self.px(NAV_GAP);
        let mut ny = self.px(NAV_TOP);
        for p in PAGES.iter() {
            self.buttons.push(Btn { x: nav_x, y: ny, w: nav_w, h: nav_h, id: BTN_NAV_BASE + *p as u32, label: "", kind: BtnKind::Nav, visible: true });
            ny += nav_h + nav_gap;
        }
        // 内容区
        let cx = self.px(SIDEBAR_W + CONTENT_PAD_X);
        let cw = w - cx - self.px(CONTENT_PAD_X);
        match self.page {
            Page::General => {
                let rh = self.px(CARD_H);
                let gap = self.px(CARD_GAP);
                let mut y = self.px(PAGE_TOP);
                for id in [BTN_ROW_EXPLORER, BTN_ROW_HOVERDELAY, BTN_ROW_MENU, BTN_ROW_PATH, BTN_ROW_CLOSESAVE] {
                    self.buttons.push(Btn { x: cx, y, w: cw, h: rh, id, label: "", kind: BtnKind::Row, visible: true });
                    if id == BTN_ROW_HOVERDELAY {
                        let sb = self.px(STEP_BTN);
                        let sy = y + (rh - sb) / 2;
                        let plus_x = cx + cw - self.px(18.0) - sb;
                        let minus_x = plus_x - self.px(STEP_VAL) - self.px(4.0) - sb;
                        self.buttons.push(Btn { x: minus_x, y: sy, w: sb, h: sb, id: BTN_HOVER_MINUS, label: "-", kind: BtnKind::Secondary, visible: true });
                        self.buttons.push(Btn { x: plus_x, y: sy, w: sb, h: sb, id: BTN_HOVER_PLUS, label: "+", kind: BtnKind::Secondary, visible: true });
                    }
                    y += rh + gap;
                }
                self.buttons.push(Btn {
                    x: cx, y: y + self.px(2.0), w: self.px(120.0), h: self.px(34.0),
                    id: BTN_CHECK_UPDATE, label: "检查更新", kind: BtnKind::Secondary, visible: true,
                });
            }
            Page::Shortcuts => {
                let rh = self.px(CARD_H);
                let gap = self.px(CARD_GAP);
                let mut y = self.px(PAGE_TOP);
                for id in [BTN_ROW_SC_SAVE, BTN_ROW_SC_CANCEL, BTN_ROW_SC_DELETE] {
                    self.buttons.push(Btn { x: cx, y, w: cw, h: rh, id, label: "", kind: BtnKind::Row, visible: true });
                    y += rh + gap;
                }
                self.buttons.push(Btn { x: cx, y: y + self.px(2.0), w: self.px(112.0), h: self.px(34.0), id: BTN_SC_RESET, label: "恢复默认", kind: BtnKind::Secondary, visible: true });
            }
            Page::Startup => {
                let rh = self.px(CARD_H);
                let mut y = self.px(PAGE_TOP);
                self.buttons.push(Btn { x: cx, y, w: cw, h: rh, id: BTN_ROW_AUTOSTART, label: "", kind: BtnKind::Row, visible: true });
                y += rh + self.px(16.0);
                self.plugin_top = y;
                let pbh = self.px(30.0);
                let pbw_file = self.px(88.0);
                let pbw_dir = self.px(100.0);
                self.buttons.push(Btn { x: cx + cw - pbw_file, y, w: pbw_file, h: pbh, id: BTN_PLUGIN_FILE, label: "导入文件", kind: BtnKind::Secondary, visible: true });
                self.buttons.push(Btn { x: cx + cw - pbw_file - self.px(8.0) - pbw_dir, y, w: pbw_dir, h: pbh, id: BTN_PLUGIN_DIR, label: "导入文件夹", kind: BtnKind::Secondary, visible: true });
                let limit = h - self.px(64.0);
                let mut py = y + self.px(38.0);
                let n = self.plugins.len();
                let mut shown = 0usize;
                for i in 0..n {
                    if py + rh > limit {
                        break;
                    }
                    self.buttons.push(Btn { x: cx, y: py, w: cw, h: rh, id: BTN_PLUGIN_BASE + i as u32, label: "", kind: BtnKind::Row, visible: true });
                    let block_l = switch_block_left(self, cx + cw);
                    let rm_w = self.px(PLUGIN_REMOVE_W);
                    let rm_h = self.px(PLUGIN_REMOVE_H);
                    let rm_x = block_l - self.px(PLUGIN_REMOVE_GAP) - rm_w;
                    let rm_y = py + (rh - rm_h) / 2;
                    self.buttons.push(Btn { x: rm_x, y: rm_y, w: rm_w, h: rm_h, id: BTN_PLUGIN_REMOVE_BASE + i as u32, label: "移除", kind: BtnKind::Danger, visible: true });
                    py += rh + self.px(PLUGIN_ROW_GAP);
                    shown += 1;
                }
                self.plugins_shown = shown;
            }
            Page::Mcp => {
                self.mcp_top = self.px(PAGE_TOP);
                self.buttons.push(Btn {
                    x: cx + cw - self.px(16.0) - self.px(96.0),
                    y: self.mcp_top + self.px(16.0),
                    w: self.px(96.0),
                    h: self.px(32.0),
                    id: BTN_COPY_MCP,
                    label: "复制配置",
                    kind: BtnKind::Primary,
                    visible: true,
                });
            }
        }
    }

    fn hit(&self, x: i32, y: i32) -> Option<usize> {
        // 逆序遍历：后加入（后绘制、位于上层）的按钮优先命中，供卡片内嵌步进按钮使用
        for (i, b) in self.buttons.iter().enumerate().rev() {
            if b.visible && x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h {
                return Some(i);
            }
        }
        None
    }
}

fn page_label(p: Page) -> &'static str {
    match p {
        Page::General => "常规",
        Page::Shortcuts => "快捷键",
        Page::Startup => "启动与扩展",
        Page::Mcp => "AI 访问",
    }
}

#[derive(Clone, Copy, PartialEq)]
enum RowIcon { Explorer, Menu, Path, CloseSave, Autostart, Plugin, Shortcut, Timer }

enum RowCtl { Switch(bool), Key(String), Stepper(u32) }

fn icon_line(hdc: HDC, cx: i32, cy: i32, s: f32, x1: f32, y1: f32, x2: f32, y2: f32, color: u32, w: i32) {
    let p1x = cx + (x1 * s).round() as i32;
    let p1y = cy + (y1 * s).round() as i32;
    let p2x = cx + (x2 * s).round() as i32;
    let p2y = cy + (y2 * s).round() as i32;
    line(hdc, p1x, p1y, p2x, p2y, color, w);
}

fn icon_rect(hdc: HDC, cx: i32, cy: i32, s: f32, l: f32, t: f32, r: f32, b: f32, color: u32, w: i32) {
    icon_line(hdc, cx, cy, s, l, t, r, t, color, w);
    icon_line(hdc, cx, cy, s, r, t, r, b, color, w);
    icon_line(hdc, cx, cy, s, r, b, l, b, color, w);
    icon_line(hdc, cx, cy, s, l, b, l, t, color, w);
}

fn draw_nav_icon(hdc: HDC, page: Page, cx: i32, cy: i32, color: u32, s: f32) {
    let lw = ((1.6 * s).round() as i32).max(2);
    match page {
        Page::General => {
            icon_line(hdc, cx, cy, s, -8.0, -5.0, 8.0, -5.0, color, lw);
            icon_line(hdc, cx, cy, s, -8.0, 0.0, 8.0, 0.0, color, lw);
            icon_line(hdc, cx, cy, s, -8.0, 5.0, 8.0, 5.0, color, lw);
            icon_line(hdc, cx, cy, s, -2.0, -8.0, -2.0, -2.0, color, lw);
            icon_line(hdc, cx, cy, s, 3.0, -3.0, 3.0, 3.0, color, lw);
            icon_line(hdc, cx, cy, s, -3.0, 2.0, -3.0, 8.0, color, lw);
        }
        Page::Shortcuts => {
            icon_rect(hdc, cx, cy, s, -7.5, -5.5, 7.5, 5.5, color, lw);
            icon_line(hdc, cx, cy, s, -4.5, -1.5, -2.0, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, -1.5, 2.0, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, 4.0, -1.5, 4.5, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, 2.0, 4.0, 2.0, color, lw);
        }
        Page::Startup => {
            icon_line(hdc, cx, cy, s, 0.0, -8.0, 0.0, -1.0, color, lw);
            icon_line(hdc, cx, cy, s, -6.0, -4.0, -6.0, 5.0, color, lw);
            icon_line(hdc, cx, cy, s, -6.0, 5.0, 6.0, 5.0, color, lw);
            icon_line(hdc, cx, cy, s, 6.0, 5.0, 6.0, -4.0, color, lw);
        }
        Page::Mcp => {
            icon_line(hdc, cx, cy, s, 0.0, -8.0, 0.0, 8.0, color, lw);
            icon_line(hdc, cx, cy, s, -8.0, 0.0, 8.0, 0.0, color, lw);
            icon_line(hdc, cx, cy, s, -4.5, -4.5, 4.5, 4.5, color, lw);
            icon_line(hdc, cx, cy, s, 4.5, -4.5, -4.5, 4.5, color, lw);
        }
    }
}

fn draw_row_icon(hdc: HDC, icon: RowIcon, tile: &RECT, s: f32, color: u32) {
    let cx = (tile.left + tile.right) / 2;
    let cy = (tile.top + tile.bottom) / 2;
    let lw = ((1.5 * s).round() as i32).max(2);
    match icon {
        RowIcon::Explorer => {
            icon_rect(hdc, cx, cy, s, -7.0, -6.0, 7.0, 4.0, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, 4.0, 0.0, 7.0, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, 7.0, 4.0, 7.0, color, lw);
        }
        RowIcon::Menu => {
            icon_rect(hdc, cx, cy, s, -7.0, -6.0, 7.0, 6.0, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, -2.0, 4.0, -2.0, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, 2.0, 4.0, 2.0, color, lw);
        }
        RowIcon::Path => {
            icon_line(hdc, cx, cy, s, -6.0, -4.0, -1.0, 0.0, color, lw);
            icon_line(hdc, cx, cy, s, -1.0, 0.0, -6.0, 4.0, color, lw);
            icon_line(hdc, cx, cy, s, 2.0, 4.5, 7.0, 4.5, color, lw);
        }
        RowIcon::CloseSave => {
            icon_rect(hdc, cx, cy, s, -7.0, -6.0, 7.0, 6.0, color, lw);
            icon_line(hdc, cx, cy, s, -7.0, -2.0, 7.0, -2.0, color, lw);
            icon_line(hdc, cx, cy, s, -2.0, 2.5, 0.0, 4.5, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, 4.5, 4.0, 0.5, color, lw);
        }
        RowIcon::Autostart => {
            icon_line(hdc, cx, cy, s, 0.0, -8.0, 0.0, -1.0, color, lw);
            icon_line(hdc, cx, cy, s, -6.0, -4.0, -6.0, 5.0, color, lw);
            icon_line(hdc, cx, cy, s, -6.0, 5.0, 6.0, 5.0, color, lw);
            icon_line(hdc, cx, cy, s, 6.0, 5.0, 6.0, -4.0, color, lw);
        }
        RowIcon::Plugin => {
            icon_line(hdc, cx, cy, s, -3.0, -7.0, -3.0, -3.0, color, lw);
            icon_line(hdc, cx, cy, s, 3.0, -7.0, 3.0, -3.0, color, lw);
            icon_rect(hdc, cx, cy, s, -6.0, -3.0, 6.0, 4.0, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, 4.0, 0.0, 8.0, color, lw);
        }
        RowIcon::Shortcut => {
            icon_rect(hdc, cx, cy, s, -7.0, -5.5, 7.0, 5.5, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, -1.5, -1.5, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, 1.0, -1.5, 4.0, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, -3.0, 2.0, 3.0, 2.0, color, lw);
        }
        RowIcon::Timer => {
            icon_rect(hdc, cx, cy, s, -6.5, -6.5, 6.5, 6.5, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, -4.0, 0.0, 0.5, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, 0.5, 3.5, 2.5, color, lw);
        }
    }
}

fn draw_switch(hdc: HDC, x: i32, y: i32, w: i32, h: i32, on: bool) {
    let rc = RECT { left: x, top: y, right: x + w, bottom: y + h };
    round_box(hdc, &rc, h / 2, if on { C_ACCENT } else { C_SWITCH_OFF }, None);
    let pad = (2.0 * h as f32 / 22.0).round() as i32;
    let d = h - pad * 2;
    let kx = if on { x + w - pad - d } else { x + pad };
    let knob = RECT { left: kx, top: y + pad, right: kx + d, bottom: y + pad + d };
    round_box(hdc, &knob, d / 2, C_WHITE, None);
}

fn est_text_px(label: &str, font_px: f32) -> f32 {
    label.chars().map(|c| if c == ' ' { 0.35 } else if c.is_ascii() { 0.62 } else { 1.0 }).sum::<f32>() * font_px
}

/// 参考图的开关样式：状态圆点徽标 +「开/关」文字 + 蓝色滑块；返回文字区右边界
/// 开关组（徽标+开关）左边界：供布局与绘制共用，保证「移除」按钮与开关区间距一致
fn switch_block_left(st: &State, right: i32) -> i32 {
    let sw_w = st.px(SWITCH_W);
    let sw_x = right - st.px(18.0) - sw_w;
    let pad = st.px(9.0);
    let dot = st.px(6.0);
    let gap = st.px(5.0);
    let tw = est_text_px("已开启", 12.5 * st.scale).ceil() as i32;
    let bw = pad * 2 + dot + gap + tw;
    sw_x - st.px(30.0) - bw
}

fn draw_switch_row(st: &State, hdc: HDC, rc: &RECT, checked: bool, busy: bool) -> i32 {
    let sw_w = st.px(SWITCH_W);
    let sw_h = st.px(SWITCH_H);
    let sw_x = rc.right - st.px(18.0) - sw_w;
    let sw_y = rc.top + ((rc.bottom - rc.top) - sw_h) / 2;
    let cy = (rc.top + rc.bottom) / 2;
    let (lbl, lcol) = if checked { ("开", C_TEXT2) } else { ("关", C_MUTED) };
    let mut rl = RECT { left: sw_x - st.px(26.0), top: rc.top, right: sw_x - st.px(8.0), bottom: rc.bottom };
    text_in(hdc, lbl, &mut rl, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, lcol);

    let (badge_txt, dot_col, bg_col, bd_col, tx_col) = if busy {
        ("处理中", C_ACCENT, C_ACCENT_SOFT, C_ACCENT_SOFT, C_ACCENT)
    } else if checked {
        ("已开启", C_SUCCESS_DOT, C_SUCCESS_BG, C_SUCCESS_BORDER, C_GREEN)
    } else {
        ("未开启", C_FAINT, C_SECONDARY_BG, C_ROW_BORDER, C_MUTED)
    };
    let bh = st.px(24.0);
    let pad = st.px(9.0);
    let dot = st.px(6.0);
    let gap = st.px(5.0);
    let tw = est_text_px(badge_txt, 12.5 * st.scale).ceil() as i32;
    let bw = pad * 2 + dot + gap + tw;
    let br = RECT {
        left: sw_x - st.px(30.0) - bw,
        top: cy - bh / 2,
        right: sw_x - st.px(30.0),
        bottom: cy - bh / 2 + bh,
    };
    round_box_ring(hdc, &br, bh / 2, bg_col, bd_col, st.px(1.0));
    let dcx = br.left + pad;
    let dot_rc = RECT { left: dcx, top: cy - dot / 2, right: dcx + dot, bottom: cy - dot / 2 + dot };
    round_box(hdc, &dot_rc, dot / 2, dot_col, None);
    let mut rt = RECT { left: dcx + dot + gap, top: br.top, right: br.right - pad, bottom: br.bottom };
    text_in(hdc, badge_txt, &mut rt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, tx_col);
    draw_switch(hdc, sw_x, sw_y, sw_w, sw_h, checked);
    br.left - st.px(12.0)
}

fn keycap_rect(st: &State, label: &str, right_x: i32, cy: i32, recording: bool) -> RECT {
    let h = st.px(28.0);
    let tw = est_text_px(label, 13.0 * st.scale);
    let w = ((tw + 28.0 * st.scale) as i32).max(st.px(68.0));
    let _ = recording;
    RECT { left: right_x - w, top: cy - h / 2, right: right_x, bottom: cy - h / 2 + h }
}

fn draw_keycap(st: &State, hdc: HDC, rc: &RECT, label: &str, recording: bool) {
    let bg = if recording { C_ACCENT_SOFT } else { C_WHITE };
    let border = if recording { C_ACCENT } else { C_SECONDARY_BORDER };
    round_box(hdc, rc, st.px(7.0), bg, Some(border));
    let mut r = *rc;
    r.left += st.px(6.0);
    r.right -= st.px(6.0);
    text_in(hdc, label, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, if recording { st.font_ui } else { st.font_btn }, if recording { C_ACCENT } else { C_TEXT2 });
}

fn shortcut_label_for(st: &State, slot: ScSlot) -> String {
    if st.recording == Some(slot) {
        "按下快捷键…".to_string()
    } else {
        state_shortcut(st, slot).label()
    }
}

fn row_meta(st: &State, id: u32) -> (RowCtl, String, String, RowIcon) {
    if id >= BTN_PLUGIN_BASE {
        return match st.plugins.get((id - BTN_PLUGIN_BASE) as usize) {
            Some(p) => {
                let d = if p.missing { format!("文件不存在：{}", p.path) } else { p.path.clone() };
                (RowCtl::Switch(p.on), p.name.clone(), d, RowIcon::Plugin)
            }
            None => (RowCtl::Switch(false), String::new(), String::new(), RowIcon::Plugin),
        };
    }
    match id {
        BTN_ROW_EXPLORER => {
            let desc = if st.explorer_on {
                "已开启：悬停资源管理器文件列表或侧边栏的文件夹，弹出备注卡片（内置；系统原生悬停提示已关闭）"
            } else {
                "已关闭：悬停资源管理器文件夹不显示备注卡片"
            };
            (RowCtl::Switch(st.explorer_on), "资源管理器悬停显示备注（备注卡片）".to_string(), desc.to_string(), RowIcon::Explorer)
        }
        BTN_ROW_HOVERDELAY => (RowCtl::Stepper(st.hover_delay), "悬停识别延迟".to_string(), "鼠标停在文件夹上多久弹出备注卡片（40–1000 ms）".to_string(), RowIcon::Timer),
        BTN_ROW_MENU => {
            let desc = if st.menu_busy {
                "正在处理：请在弹出的管理员确认窗口中点「是」"
            } else if st.menu_on {
                "已开启：文件夹或空白处右键 → 「备注」；关闭需再次管理员确认"
            } else {
                "开启：文件夹或空白处右键出现「备注」；需管理员确认一次"
            };
            (RowCtl::Switch(st.menu_on), "右键菜单显示「备注」".to_string(), desc.to_string(), RowIcon::Menu)
        }
        BTN_ROW_PATH => (RowCtl::Switch(st.path_on), "添加到用户 PATH 环境变量".to_string(), "在终端里用 FolderRemark --set \"文件夹\" \"备注\" 批量写入".to_string(), RowIcon::Path),
        BTN_ROW_CLOSESAVE => (RowCtl::Switch(st.close_after_save), "保存备注后关闭窗口".to_string(), "开（默认）：保存或删除后关闭；关：留在编辑页并在底部提示".to_string(), RowIcon::CloseSave),
        BTN_ROW_AUTOSTART => (RowCtl::Switch(st.autostart_on), "开机自动启动 FolderRemark".to_string(), "登录后运行 --startup 并常驻托盘，点托盘图标打开主界面".to_string(), RowIcon::Autostart),
        BTN_ROW_SC_SAVE => (RowCtl::Key(shortcut_label_for(st, ScSlot::Save)), "保存备注".to_string(), "编辑备注时按下即保存（默认 Ctrl + Enter）".to_string(), RowIcon::Shortcut),
        BTN_ROW_SC_CANCEL => (RowCtl::Key(shortcut_label_for(st, ScSlot::Cancel)), "取消 / 关闭备注".to_string(), "编辑时放弃修改并关闭小窗；主界面隐藏到托盘（默认 Esc）".to_string(), RowIcon::Shortcut),
        BTN_ROW_SC_DELETE => (RowCtl::Key(shortcut_label_for(st, ScSlot::Delete)), "删除备注".to_string(), "仅已有备注时生效（默认 Ctrl + Delete）".to_string(), RowIcon::Shortcut),
        _ => (RowCtl::Switch(false), String::new(), String::new(), RowIcon::Plugin),
    }
}

fn draw_editor_compact(st: &State, hdc: HDC) {
    let w = st.cw;
    // 自绘标题栏文字（右上角最小化/关闭由按钮循环绘制）
    let mut rt = RECT { left: st.px(16.0), top: st.px(4.0), right: w - st.px(90.0), bottom: st.px(40.0) };
    text_in(hdc, "编辑备注", &mut rt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_page, C_TITLE);

    // 路径胶囊
    let pill = RECT { left: st.px(16.0), top: st.px(42.0), right: w - st.px(16.0), bottom: st.px(70.0) };
    round_box(hdc, &pill, st.px(8.0), C_WHITE, Some(C_ROW_BORDER));
    let fx = pill.left + st.px(10.0);
    let fy = pill.top + (pill.bottom - pill.top - st.px(13.0)) / 2;
    draw_folder_icon(hdc, fx, fy, st.scale, C_MUTED, C_WHITE);
    let mut rc = RECT { left: fx + st.px(22.0), top: pill.top, right: pill.right - st.px(10.0), bottom: pill.bottom };
    text_in(hdc, &st.folder, &mut rc, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_PATH_ELLIPSIS | DT_NOPREFIX, st.font_small, C_TEXT2);

    // 输入卡片底（真正的多行文本框是无边框子窗口，嵌在卡片内）
    let card = st.editor_card;
    if st.edit_focused {
        round_box_ring(hdc, &card, st.px(10.0), C_INPUT_BG, C_ACCENT, st.px(2.0));
    } else {
        round_box_ring(hdc, &card, st.px(10.0), C_INPUT_BG, C_INPUT_BORDER, st.px(1.0));
    }

    // 元信息行：左侧状态提示（保存后不关闭时才出现）+ 右侧字数统计
    let meta_y = card.bottom + st.px(6.0);
    let cnt = format!("{} / {}", st.note_len, MAX_NOTE_CHARS);
    let cnt_right = w - st.px(16.0);
    let mut rcc = RECT { left: cnt_right - st.px(80.0), top: meta_y, right: cnt_right, bottom: meta_y + st.px(16.0) };
    let cnt_color = if st.note_len > MAX_NOTE_CHARS - 32 { C_DANGER } else { C_FAINT };
    text_in(hdc, &cnt, &mut rcc, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, cnt_color);
    if !st.status.is_empty() {
        let mut rcs = RECT { left: st.px(16.0), top: meta_y, right: cnt_right - st.px(84.0), bottom: meta_y + st.px(16.0) };
        text_in(hdc, &st.status, &mut rcs, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, if st.status_ok { C_ACCENT } else { C_DANGER });
    }
}

fn draw_shortcuts_page(st: &State, hdc: HDC, cx: i32, cw: i32) {
    let _ = cw;
    let rows_bottom = st.px(PAGE_TOP + 3.0 * (CARD_H + CARD_GAP) + 2.0 + 34.0);
    let mut rc = RECT { left: cx, top: rows_bottom + st.px(14.0), right: cx + st.px(520.0), bottom: rows_bottom + st.px(32.0) };
    text_in(hdc, "点击右侧按键帽重新录制；录制中按 Esc 取消，需搭配 Ctrl / Alt（Esc、F1–F12 可单按）", &mut rc, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED);
}

fn draw_startup_page(st: &State, hdc: HDC, cx: i32, cw: i32) {
    let mut rcp = RECT { left: cx, top: st.plugin_top, right: cx + cw - st.px(204.0), bottom: st.plugin_top + st.px(30.0) };
    text_in(hdc, "插件", &mut rcp, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TITLE);
    let mut rch = RECT { left: cx + st.px(40.0), top: st.plugin_top, right: cx + cw - st.px(204.0), bottom: st.plugin_top + st.px(30.0) };
    text_in(hdc, "开启后随 FolderRemark 自启", &mut rch, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED);
    if st.plugins.is_empty() {
        let empty = RECT { left: cx, top: st.plugin_top + st.px(38.0), right: cx + cw, bottom: st.plugin_top + st.px(84.0) };
        round_box_ring(hdc, &empty, st.px(12.0), C_WHITE, C_ROW_BORDER, st.px(1.0));
        let mut rce = RECT { left: empty.left + st.px(16.0), top: empty.top, right: empty.right - st.px(16.0), bottom: empty.bottom };
        text_in(hdc, "还没有插件：点右侧按钮导入 .py / .exe，开启后随软件自启", &mut rce, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED);
    } else if st.plugins.len() > st.plugins_shown {
        let more = format!("还有 {} 个插件未显示（窗口高度受限）", st.plugins.len() - st.plugins_shown);
        let mut rcm = RECT { left: cx, top: st.px(24.0), right: cx + cw - st.px(92.0), bottom: st.px(46.0) };
        text_in(hdc, &more, &mut rcm, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_MUTED);
    }
}

fn draw_mcp_page(st: &State, hdc: HDC, cx: i32, cw: i32) {
    let card = RECT { left: cx, top: st.mcp_top, right: cx + cw, bottom: st.ch - st.px(66.0) };
    round_box(hdc, &card, st.px(12.0), C_WHITE, Some(C_ROW_BORDER));
    let is = st.px(ROW_ICON);
    let tile = RECT { left: card.left + st.px(16.0), top: card.top + st.px(14.0), right: card.left + st.px(16.0) + is, bottom: card.top + st.px(14.0) + is };
    round_box(hdc, &tile, st.px(9.0), C_ICON_BG, None);
    draw_row_icon(hdc, RowIcon::Plugin, &tile, st.scale, C_TEXT2);
    let text_l = card.left + st.px(64.0);
    let mut rct = RECT { left: text_l, top: card.top + st.px(10.0), right: card.right - st.px(130.0), bottom: card.top + st.px(32.0) };
    text_in(hdc, "MCP 连接器", &mut rct, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TITLE);
    let mut rcd = RECT { left: text_l, top: card.top + st.px(32.0), right: card.right - st.px(130.0), bottom: card.top + st.px(52.0) };
    text_in(hdc, "让 AI 客户端增删改查备注：复制配置粘贴到 MCP 设置即可（stdio）", &mut rcd, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED);
    let code = RECT { left: card.left + st.px(16.0), top: card.top + st.px(64.0), right: card.right - st.px(16.0), bottom: card.bottom - st.px(16.0) };
    round_box_ring(hdc, &code, st.px(8.0), C_BG, C_INPUT_BORDER, st.px(1.0));
    let lh = st.px(17.0);
    let mut ty = code.top + st.px(10.0);
    for line_txt in st.mcp_config.lines() {
        if ty + lh > code.bottom - st.px(4.0) {
            break;
        }
        let mut rl = RECT { left: code.left + st.px(12.0), top: ty, right: code.right - st.px(12.0), bottom: ty + lh };
        text_in(hdc, line_txt, &mut rl, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_mono, C_TEXT2);
        ty += lh;
    }
}

fn draw_ui(st: &State, hdc: HDC) {
    let w = st.cw;
    let h = st.ch;
    let full = RECT { left: 0, top: 0, right: w, bottom: h };
    fill_rect_color(hdc, &full, C_BG);

    if st.mode == Mode::Editor {
        draw_editor_compact(st, hdc);
    } else {
        // 侧栏品牌行
        let tile = RECT { left: st.px(18.0), top: st.px(24.0), right: st.px(46.0), bottom: st.px(52.0) };
        draw_note_tile(hdc, &tile, st.scale);
        let mut rb = RECT { left: st.px(54.0), top: st.px(24.0), right: st.px(SIDEBAR_W - 8.0), bottom: st.px(52.0) };
        text_in(hdc, "文件夹备注", &mut rb, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TITLE);

        let cx = st.px(SIDEBAR_W + CONTENT_PAD_X);
        let cw = w - cx - st.px(CONTENT_PAD_X);

        // 页面标题
        let mut rt = RECT { left: cx, top: st.px(22.0), right: cx + cw - st.px(84.0), bottom: st.px(48.0) };
        text_in(hdc, page_label(st.page), &mut rt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_page, C_TITLE);

        match st.page {
            Page::General => {
                let rows_bottom = st.px(PAGE_TOP + 5.0 * (CARD_H + CARD_GAP) + 2.0 + 34.0);
                let mut rv = RECT {
                    left: cx + st.px(132.0), top: rows_bottom - st.px(34.0),
                    right: cx + cw, bottom: rows_bottom,
                };
                let txt = format!("当前版本 v{}", APP_VERSION);
                text_in(hdc, &txt, &mut rv, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_MUTED);
            }
            Page::Shortcuts => draw_shortcuts_page(st, hdc, cx, cw),
            Page::Startup => draw_startup_page(st, hdc, cx, cw),
            Page::Mcp => draw_mcp_page(st, hdc, cx, cw),
        }
    }

    // 按钮 + 侧栏导航 + 自绘窗口按钮
    for (i, b) in st.buttons.iter().enumerate() {
        if !b.visible {
            continue;
        }
        let hovered = st.hover == Some(i);
        let pressed = st.pressed == Some(i);
        let rc = RECT { left: b.x, top: b.y, right: b.x + b.w, bottom: b.y + b.h };
        match b.kind {
            BtnKind::Nav => {
                let page = if b.id >= BTN_NAV_BASE { page_from_code(b.id - BTN_NAV_BASE) } else { None };
                let active = page == Some(st.page);
                if active {
                    round_box(hdc, &rc, st.px(10.0), C_WHITE, Some(C_ROW_BORDER));
                    let bar = RECT { left: b.x, top: b.y + st.px(11.0), right: b.x + st.px(3.0), bottom: b.y + b.h - st.px(11.0) };
                    round_box(hdc, &bar, st.px(2.0), C_ACCENT, None);
                } else if hovered {
                    round_box(hdc, &rc, st.px(10.0), C_NAV_HOVER, None);
                }
                if let Some(p) = page {
                    draw_nav_icon(hdc, p, b.x + st.px(25.0), b.y + b.h / 2, if active { C_ACCENT } else { C_MUTED }, st.scale);
                    let mut rl = RECT { left: b.x + st.px(44.0), top: b.y, right: b.x + b.w - st.px(8.0), bottom: b.y + b.h };
                    text_in(hdc, page_label(p), &mut rl, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, if active { st.font_btn } else { st.font_ui }, if active { C_TITLE } else { C_TEXT2 });
                }
            }
            BtnKind::Row => {
                let (ctl, title, desc, icon) = row_meta(st, b.id);
                let bg = if hovered { C_CARD_HOVER } else { C_WHITE };
                let border = if hovered { C_ACCENT } else { C_ROW_BORDER };
                round_box(hdc, &rc, st.px(12.0), bg, Some(border));
                let is = st.px(ROW_ICON);
                let tile = RECT {
                    left: b.x + st.px(16.0),
                    top: b.y + (b.h - is) / 2,
                    right: b.x + st.px(16.0) + is,
                    bottom: b.y + (b.h - is) / 2 + is,
                };
                round_box(hdc, &tile, st.px(9.0), C_ICON_BG, None);
                draw_row_icon(hdc, icon, &tile, st.scale, C_TEXT2);
                let text_l = b.x + st.px(64.0);
                let cy = b.y + b.h / 2;
                let text_r = match &ctl {
                    RowCtl::Switch(checked) => {
                        let busy = b.id == BTN_ROW_MENU && st.menu_busy;
                        let mut r = draw_switch_row(st, hdc, &rc, *checked, busy);
                        if b.id >= BTN_PLUGIN_BASE && b.id < BTN_NAV_BASE {
                            let block_l = switch_block_left(st, b.x + b.w);
                            let rm_x = block_l - st.px(PLUGIN_REMOVE_GAP) - st.px(PLUGIN_REMOVE_W);
                            r = r.min(rm_x - st.px(10.0));
                        }
                        r
                    }
                    RowCtl::Key(label) => {
                        let right_x = b.x + b.w - st.px(18.0);
                        let recording = match b.id {
                            BTN_ROW_SC_SAVE => st.recording == Some(ScSlot::Save),
                            BTN_ROW_SC_CANCEL => st.recording == Some(ScSlot::Cancel),
                            BTN_ROW_SC_DELETE => st.recording == Some(ScSlot::Delete),
                            _ => false,
                        };
                        let kr = keycap_rect(st, label, right_x, cy, recording);
                        draw_keycap(st, hdc, &kr, label, recording);
                        kr.left - st.px(12.0)
                    }
                    RowCtl::Stepper(ms) => {
                        let sb = st.px(STEP_BTN);
                        let plus_x = b.x + b.w - st.px(18.0) - sb;
                        let val_right = plus_x - st.px(4.0);
                        let val_left = val_right - st.px(STEP_VAL);
                        let txt = format!("{} ms", ms);
                        let mut rv = RECT { left: val_left, top: b.y, right: val_right, bottom: b.y + b.h };
                        text_in(hdc, &txt, &mut rv, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TITLE);
                        val_left - st.px(12.0)
                    }
                };
                let mut rct = RECT { left: text_l, top: b.y + st.px(11.0), right: text_r, bottom: b.y + st.px(31.0) };
                text_in(hdc, &title, &mut rct, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TITLE);
                let mut rcd = RECT { left: text_l, top: b.y + st.px(32.0), right: text_r, bottom: b.y + st.px(52.0) };
                text_in(hdc, &desc, &mut rcd, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED);
            }
            BtnKind::Chrome => {
                let is_close = b.label == "close";
                if hovered {
                    let bg = if is_close { C_DANGER_BG } else { C_NAV_HOVER };
                    round_box(hdc, &rc, st.px(7.0), bg, None);
                }
                let col = if is_close && hovered { C_DANGER } else { C_TEXT2 };
                let cx0 = b.x + b.w / 2;
                let cy0 = b.y + b.h / 2;
                let d = st.px(5.0);
                let lw = ((1.2 * st.scale).round() as i32).max(2);
                if is_close {
                    line(hdc, cx0 - d, cy0 - d, cx0 + d, cy0 + d, col, lw);
                    line(hdc, cx0 - d, cy0 + d, cx0 + d, cy0 - d, col, lw);
                } else {
                    line(hdc, cx0 - d, cy0, cx0 + d, cy0, col, lw);
                }
            }
            BtnKind::Primary => {
                let fill = if pressed { C_ACCENT_DARKER } else if hovered { C_ACCENT_DARK } else { C_ACCENT };
                round_box(hdc, &rc, st.px(9.0), fill, None);
                text_in(hdc, b.label, &mut { RECT { left: b.x, top: b.y, right: b.x + b.w, bottom: b.y + b.h } }, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_WHITE);
            }
            BtnKind::Secondary => {
                let fill = if pressed { C_PRESS_LIGHT } else if hovered { C_HOVER_LIGHT } else { C_WHITE };
                let border = if hovered { C_SECONDARY_BORDER } else { C_ROW_BORDER };
                round_box(hdc, &rc, st.px(9.0), fill, Some(border));
                text_in(hdc, b.label, &mut { RECT { left: b.x, top: b.y, right: b.x + b.w, bottom: b.y + b.h } }, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TEXT2);
            }
            BtnKind::Danger => {
                let fill = if pressed { C_DANGER_PRESS } else if hovered { C_DANGER_BG } else { C_WHITE };
                round_box(hdc, &rc, st.px(9.0), fill, Some(C_DANGER_BORDER));
                text_in(hdc, b.label, &mut { RECT { left: b.x, top: b.y, right: b.x + b.w, bottom: b.y + b.h } }, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_DANGER);
            }
        }
    }

    // 无系统标题栏：自绘 1px 窗口边框
    line(hdc, 0, 0, w - 1, 0, C_WINDOW_BORDER, 1);
    line(hdc, 0, h - 1, w - 1, h - 1, C_WINDOW_BORDER, 1);
    line(hdc, 0, 0, 0, h - 1, C_WINDOW_BORDER, 1);
    line(hdc, w - 1, 0, w - 1, h - 1, C_WINDOW_BORDER, 1);

    // 主界面：状态提示 + 页脚
    if st.mode == Mode::Config {
        let cx = st.px(SIDEBAR_W + CONTENT_PAD_X);
        let cw = w - cx - st.px(CONTENT_PAD_X);
        if !st.status.is_empty() {
            let mut rcs = RECT { left: cx, top: h - st.px(54.0), right: cx + cw, bottom: h - st.px(34.0) };
            text_in(hdc, &st.status, &mut rcs, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, if st.status_ok { C_ACCENT } else { C_DANGER });
        }
        let mut rcf = RECT { left: cx, top: h - st.px(28.0), right: cx + cw, bottom: h - st.px(10.0) };
        text_in(hdc, FOOTER_TEXT, &mut rcf, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED);
    }
}

// ---------------- 剪贴板 / MCP 配置生成 ----------------
fn copy_text_clipboard(hwnd: HWND, text: &str) -> bool {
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
        for _ in 0..4 {
            if OpenClipboard(hwnd) != 0 {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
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

/// 把 "v1.3" / "1.3.0" 之类版本号解析为 (主, 次, 修订)，失败返回 None
fn parse_version(s: &str) -> Option<(u32, u32, u32)> {
    let t = s.trim().trim_start_matches(|c: char| c == 'v' || c == 'V');
    let t = t.split(|c: char| !c.is_ascii_digit() && c != '.').next().unwrap_or("");
    let mut it = t.split('.').filter(|x| !x.is_empty());
    let a = it.next()?.parse::<u32>().ok()?;
    let b = it.next().unwrap_or("0").parse::<u32>().ok()?;
    let c = it.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((a, b, c))
}

/// latest 是否比 current 新
fn version_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// 从 VERSION 文件内容提取版本号（取首个非空行）
fn parse_version_file(text: &str) -> Option<String> {
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        return parse_version(t).map(|_| t.to_string());
    }
    None
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// 按当前 exe 位置生成 MCP 客户端配置（JSON，可直接粘贴）
fn mcp_config_json(exe: &str) -> String {
    format!(
        "{{\n  \"mcpServers\": {{\n    \"folder-remark\": {{\n      \"command\": \"{}\",\n      \"args\": [\"--mcp\"]\n    }}\n  }}\n}}",
        json_escape(exe)
    )
}

// ---------------- MCP 服务器（stdio JSON-RPC 2.0） ----------------
#[derive(Clone, Debug)]
enum JVal {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<JVal>),
    Obj(Vec<(String, JVal)>),
}

impl JVal {
    fn get(&self, key: &str) -> Option<&JVal> {
        match self {
            JVal::Obj(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            JVal::Str(s) => Some(s),
            _ => None,
        }
    }
}

struct JParser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> JParser<'a> {
    fn new(s: &'a str) -> Self {
        Self { b: s.as_bytes(), i: 0 }
    }
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }
    fn parse(&mut self) -> Result<JVal, String> {
        self.ws();
        let v = self.value()?;
        self.ws();
        if self.i != self.b.len() {
            return Err("trailing data".to_string());
        }
        Ok(v)
    }
    fn lit(&mut self, l: &[u8]) -> Result<(), String> {
        if self.b[self.i..].starts_with(l) {
            self.i += l.len();
            Ok(())
        } else {
            Err("bad literal".to_string())
        }
    }
    fn hex4(&mut self) -> Result<u16, String> {
        if self.i + 4 > self.b.len() {
            return Err("bad unicode escape".to_string());
        }
        let s = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|_| "bad unicode escape".to_string())?;
        let v = u16::from_str_radix(s, 16).map_err(|_| "bad unicode escape".to_string())?;
        self.i += 4;
        Ok(v)
    }
    fn string(&mut self) -> Result<String, String> {
        if self.i >= self.b.len() || self.b[self.i] != b'"' {
            return Err("expected string".to_string());
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            if self.i >= self.b.len() {
                return Err("unterminated string".to_string());
            }
            let c = self.b[self.i];
            if c == b'"' {
                self.i += 1;
                return Ok(out);
            }
            if c == b'\\' {
                self.i += 1;
                if self.i >= self.b.len() {
                    return Err("bad escape".to_string());
                }
                let e = self.b[self.i];
                self.i += 1;
                match e {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let u = self.hex4()?;
                        if (0xD800..0xDC00).contains(&u) {
                            if self.i + 1 < self.b.len() && self.b[self.i] == b'\\' && self.b[self.i + 1] == b'u' {
                                self.i += 2;
                                let lo = self.hex4()?;
                                if (0xDC00..0xE000).contains(&lo) {
                                    let cp = 0x10000 + (((u - 0xD800) as u32) << 10) + (lo - 0xDC00) as u32;
                                    out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                                } else {
                                    out.push('\u{FFFD}');
                                }
                            } else {
                                out.push('\u{FFFD}');
                            }
                        } else {
                            out.push(char::from_u32(u as u32).unwrap_or('\u{FFFD}'));
                        }
                    }
                    _ => return Err("bad escape".to_string()),
                }
            } else if c < 0x80 {
                out.push(c as char);
                self.i += 1;
            } else {
                let rest = std::str::from_utf8(&self.b[self.i..]).map_err(|_| "bad utf8".to_string())?;
                let ch = rest.chars().next().ok_or_else(|| "bad utf8".to_string())?;
                out.push(ch);
                self.i += ch.len_utf8();
            }
        }
    }
    fn value(&mut self) -> Result<JVal, String> {
        self.ws();
        if self.i >= self.b.len() {
            return Err("unexpected end".to_string());
        }
        match self.b[self.i] {
            b'n' => {
                self.lit(b"null")?;
                Ok(JVal::Null)
            }
            b't' => {
                self.lit(b"true")?;
                Ok(JVal::Bool(true))
            }
            b'f' => {
                self.lit(b"false")?;
                Ok(JVal::Bool(false))
            }
            b'"' => Ok(JVal::Str(self.string()?)),
            b'[' => {
                self.i += 1;
                let mut a = Vec::new();
                self.ws();
                if self.i < self.b.len() && self.b[self.i] == b']' {
                    self.i += 1;
                    return Ok(JVal::Arr(a));
                }
                loop {
                    a.push(self.value()?);
                    self.ws();
                    if self.i >= self.b.len() {
                        return Err("unterminated array".to_string());
                    }
                    match self.b[self.i] {
                        b',' => self.i += 1,
                        b']' => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err("bad array".to_string()),
                    }
                }
                Ok(JVal::Arr(a))
            }
            b'{' => {
                self.i += 1;
                let mut m = Vec::new();
                self.ws();
                if self.i < self.b.len() && self.b[self.i] == b'}' {
                    self.i += 1;
                    return Ok(JVal::Obj(m));
                }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    if self.i >= self.b.len() || self.b[self.i] != b':' {
                        return Err("expected :".to_string());
                    }
                    self.i += 1;
                    let v = self.value()?;
                    m.push((k, v));
                    self.ws();
                    if self.i >= self.b.len() {
                        return Err("unterminated object".to_string());
                    }
                    match self.b[self.i] {
                        b',' => self.i += 1,
                        b'}' => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err("bad object".to_string()),
                    }
                }
                Ok(JVal::Obj(m))
            }
            b'-' | b'0'..=b'9' => {
                let st = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                    self.i += 1;
                }
                Ok(JVal::Num(String::from_utf8_lossy(&self.b[st..self.i]).into_owned()))
            }
            _ => Err("unexpected token".to_string()),
        }
    }
}

const MCP_TOOLS_JSON: &str = r#"[
  {
    "name": "note_query",
    "description": "查询某个文件夹的备注（保存在该文件夹 desktop.ini 的 InfoTip）。返回是否存在备注及备注内容。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string", "description": "文件夹完整路径，例如 D://GAME" }
      },
      "required": ["path"]
    }
  },
  {
    "name": "note_list",
    "description": "列出某个文件夹下所有带备注的直接子文件夹（不递归）。用于浏览哪些文件夹写了备注。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string", "description": "要查看的文件夹完整路径" }
      },
      "required": ["path"]
    }
  },
  {
    "name": "note_add",
    "description": "给文件夹新增备注。仅当该文件夹还没有备注时成功；已有备注会报错，请改用 note_update 或 note_set。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string", "description": "文件夹完整路径" },
        "note": { "type": "string", "description": "备注内容（单行，最多 512 字）" }
      },
      "required": ["path", "note"]
    }
  },
  {
    "name": "note_update",
    "description": "修改文件夹已有的备注。仅当该文件夹已有备注时成功；没有备注会报错，请改用 note_add 或 note_set。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string", "description": "文件夹完整路径" },
        "note": { "type": "string", "description": "新的备注内容（单行，最多 512 字）" }
      },
      "required": ["path", "note"]
    }
  },
  {
    "name": "note_set",
    "description": "新增或覆盖文件夹备注（upsert）。适合不确定是否已有备注时使用；note 不能为空，删除请用 note_delete。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string", "description": "文件夹完整路径" },
        "note": { "type": "string", "description": "备注内容（单行，最多 512 字）" }
      },
      "required": ["path", "note"]
    }
  },
  {
    "name": "note_delete",
    "description": "删除文件夹的备注（移除 desktop.ini 中的 InfoTip；若文件没有其它内容会连同 desktop.ini 一并删除）。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string", "description": "文件夹完整路径" }
      },
      "required": ["path"]
    }
  }
]"#;

/// 去掉 JSON 文本里字符串外的空白/换行，保证每条消息是单行（stdio 传输要求）
fn minify_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_str = false;
    let mut esc = false;
    for c in s.chars() {
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
        } else {
            match c {
                '"' => {
                    in_str = true;
                    out.push(c);
                }
                ' ' | '\n' | '\r' | '\t' => {}
                _ => out.push(c),
            }
        }
    }
    out
}

fn mcp_text_result(id: &str, text: &str, is_err: bool) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{},"result":{{"content":[{{"type":"text","text":"{}"}}],"isError":{}}}}}"#,
        id,
        json_escape(text),
        if is_err { "true" } else { "false" }
    )
}

fn mcp_path_arg(args: &JVal) -> Result<String, String> {
    let raw = args.get("path").and_then(|v| v.as_str()).ok_or_else(|| "缺少参数 path（文件夹完整路径）".to_string())?;
    let p = raw.trim().trim_matches('"').trim_end_matches('\\').to_string();
    if p.is_empty() {
        return Err("参数 path 不能为空".to_string());
    }
    let p = if p.len() == 2 && p.ends_with(':') { format!("{}\\", p) } else { p };
    Ok(p)
}

fn mcp_note_arg(args: &JVal) -> Result<String, String> {
    let raw = args.get("note").and_then(|v| v.as_str()).ok_or_else(|| "缺少参数 note（备注内容）".to_string())?;
    let n = sanitize_note(raw);
    if n.is_empty() {
        return Err("备注内容不能为空；如需删除备注请使用 note_delete".to_string());
    }
    if n.chars().count() > MAX_NOTE_CHARS {
        return Err(format!("备注太长：{} 字（上限 {} 字）", n.chars().count(), MAX_NOTE_CHARS));
    }
    Ok(n)
}

fn mcp_call_tool(name: &str, args: &JVal) -> Result<String, String> {
    match name {
        "note_query" => {
            let p = mcp_path_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let note = get_folder_note(&p);
            if note.trim().is_empty() {
                Ok(format!("没有备注\n文件夹：{}", p))
            } else {
                Ok(format!("文件夹：{}\n备注：{}", p, note))
            }
        }
        "note_list" => {
            let p = mcp_path_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let rd = std::fs::read_dir(&p).map_err(|e| format!("读取目录失败：{}", e))?;
            let mut rows: Vec<String> = Vec::new();
            for ent in rd.flatten() {
                let is_dir = ent.file_type().map(|t| t.is_dir()).unwrap_or(false);
                if !is_dir {
                    continue;
                }
                let ds = ent.path().to_string_lossy().into_owned();
                let note = get_folder_note(&ds);
                if !note.trim().is_empty() {
                    rows.push(format!("{}  ——  {}", ds, note));
                    if rows.len() >= 200 {
                        break;
                    }
                }
            }
            if rows.is_empty() {
                Ok(format!("{} 下的子文件夹都没有备注。", p))
            } else {
                Ok(format!("{} 下有备注的子文件夹（{} 个）：\n{}", p, rows.len(), rows.join("\n")))
            }
        }
        "note_add" => {
            let p = mcp_path_arg(args)?;
            let n = mcp_note_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let cur = get_folder_note(&p);
            if !cur.trim().is_empty() {
                return Err(format!("该文件夹已有备注，未做修改。可改用 note_update 修改，或先 note_delete 再 note_add。\n当前备注：{}", cur));
            }
            set_folder_note(&p, &n)?;
            Ok(format!("已新增备注\n文件夹：{}\n备注：{}", p, n))
        }
        "note_update" => {
            let p = mcp_path_arg(args)?;
            let n = mcp_note_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let cur = get_folder_note(&p);
            if cur.trim().is_empty() {
                return Err("该文件夹暂无备注，无法修改。请改用 note_add 或 note_set 新增。".to_string());
            }
            set_folder_note(&p, &n)?;
            Ok(format!("已更新备注\n文件夹：{}\n原备注：{}\n新备注：{}", p, cur, n))
        }
        "note_set" => {
            let p = mcp_path_arg(args)?;
            let n = mcp_note_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let existed = !get_folder_note(&p).trim().is_empty();
            set_folder_note(&p, &n)?;
            Ok(format!("{}备注\n文件夹：{}\n备注：{}", if existed { "已更新" } else { "已新增" }, p, n))
        }
        "note_delete" => {
            let p = mcp_path_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let existed = !get_folder_note(&p).trim().is_empty();
            set_folder_note(&p, "")?;
            if existed {
                Ok(format!("已删除备注\n文件夹：{}", p))
            } else {
                Ok(format!("该文件夹本来就没有备注：{}", p))
            }
        }
        other => Err(format!("未知工具：{}", other)),
    }
}

fn run_mcp() {
    use std::io::{BufRead, Write};
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let req = match JParser::new(line).parse() {
            Ok(v) => v,
            Err(_) => {
                let _ = writeln!(out, r#"{{"jsonrpc":"2.0","id":null,"error":{{"code":-32700,"message":"Parse error"}}}}"#);
                let _ = out.flush();
                continue;
            }
        };
        let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
        let id_opt = match req.get("id") {
            None => None,
            Some(JVal::Num(n)) => Some(n.clone()),
            Some(JVal::Str(s)) => Some(format!("\"{}\"", json_escape(s))),
            Some(JVal::Null) => Some("null".to_string()),
            Some(_) => Some("null".to_string()),
        };
        // 通知（无 id）或 notifications/* 不需要回复
        if id_opt.is_none() || method.starts_with("notifications/") {
            continue;
        }
        let id = id_opt.unwrap();
        let params = req.get("params");
        let reply = match method {
            "initialize" => {
                let pv = params.and_then(|p| p.get("protocolVersion")).and_then(|v| v.as_str()).unwrap_or("2024-11-05");
                format!(
                    r#"{{"jsonrpc":"2.0","id":{},"result":{{"protocolVersion":"{}","capabilities":{{"tools":{{}}}},"serverInfo":{{"name":"folder-remark","version":"{}"}},"instructions":"管理 Windows 文件夹备注（写入该文件夹 desktop.ini 的 InfoTip，最多 512 字）。工具：note_query 查询、note_list 列出目录下带备注的子文件夹、note_add 新增、note_update 修改、note_set 新增或覆盖、note_delete 删除。path 用文件夹完整路径（如 D://GAME）。"}}}}"#,
                    id,
                    json_escape(pv),
                    APP_VERSION
                )
            }
            "ping" => format!(r#"{{"jsonrpc":"2.0","id":{},"result":{{}}}}"#, id),
            "tools/list" => format!(r#"{{"jsonrpc":"2.0","id":{},"result":{{"tools":{}}}}}"#, id, minify_json(MCP_TOOLS_JSON)),
            "tools/call" => {
                let name = params.and_then(|p| p.get("name")).and_then(|v| v.as_str()).unwrap_or("");
                let empty = JVal::Obj(Vec::new());
                let args = params.and_then(|p| p.get("arguments")).unwrap_or(&empty);
                match mcp_call_tool(name, args) {
                    Ok(text) => mcp_text_result(&id, &text, false),
                    Err(text) => mcp_text_result(&id, &text, true),
                }
            }
            other => format!(
                r#"{{"jsonrpc":"2.0","id":{},"error":{{"code":-32601,"message":"Method not found: {}"}}}}"#,
                id,
                json_escape(other)
            ),
        };
        let _ = writeln!(out, "{}", reply);
        let _ = out.flush();
    }
}

// ---------------- 动作 ----------------
fn get_edit_text(edit: HWND) -> String {
    unsafe {
        let n = GetWindowTextLengthW(edit);
        if n <= 0 {
            return String::new();
        }
        let mut buf: Vec<u16> = vec![0; n as usize + 1];
        let got = GetWindowTextW(edit, buf.as_mut_ptr(), n + 1);
        String::from_utf16_lossy(&buf[..got as usize])
    }
}

fn do_save(st: &mut State) {
    let text = get_edit_text(st.edit);
    let note = sanitize_note(&text);
    if note.chars().count() > MAX_NOTE_CHARS {
        msgbox_err_owner(st.hwnd, &format!("备注太长：{} 字，上限 {} 字。\n请精简后再保存。", note.chars().count(), MAX_NOTE_CHARS));
        return;
    }
    let res = set_folder_note(&st.folder, &note);
    match res {
        Ok(()) => {
            if st.close_after_save {
                request_destroy(st.hwnd);
            } else {
                st.note_exists = !note.is_empty();
                st.status = if note.is_empty() { "已删除备注".to_string() } else { "已保存备注".to_string() };
                st.status_ok = true;
                st.layout();
                unsafe { InvalidateRect(st.hwnd, null(), 0); }
            }
        }
        Err(e) => msgbox_err_owner(st.hwnd, &e),
    }
}

fn do_delete(st: &mut State) {
    match delete_folder_note(&st.folder) {
        Ok(()) => {
            if st.close_after_save {
                request_destroy(st.hwnd);
            } else {
                st.note_exists = false;
                if !st.edit.is_null() {
                    let empty = wide("");
                    unsafe { SendMessageW(st.edit, WM_SETTEXT, 0, empty.as_ptr() as isize); }
                }
                st.note_len = 0;
                st.status = "已删除备注".to_string();
                st.status_ok = true;
                st.layout();
                unsafe { InvalidateRect(st.hwnd, null(), 0); }
            }
        }
        Err(e) => msgbox_err(&e),
    }
}

/// 开启/关闭右键菜单：Win11 且有伴生组件时走应用扩展（提权一次），否则回退传统注册表菜单
fn start_menu_change(st: &mut State, install: bool) {
    if st.menu_busy {
        return;
    }
    let modern = modern_menu_supported() && ctx_files_ready(&st.exe_dir);
    if install && !modern {
        let missed = modern_menu_supported();
        match install_menu(&st.exe) {
            Ok(()) => {
                st.menu_on = menu_on_actual(&st.exe_dir);
                st.status = if missed {
                    "已开启（传统模式）：缺少应用扩展组件，Windows 11 主菜单不显示，位于「显示更多选项」".to_string()
                } else {
                    "已开启：右键文件夹或空白处 → 「备注」".to_string()
                };
                st.status_ok = true;
            }
            Err(e) => {
                st.status = e;
                st.status_ok = false;
            }
        }
        unsafe { InvalidateRect(st.hwnd, null(), 1); }
        return;
    }
    if !install && !ctx_pkg_installed() {
        let res = uninstall_menu();
        st.menu_on = menu_on_actual(&st.exe_dir);
        match res {
            Ok(()) => {
                st.status = "已关闭文件夹右键菜单".to_string();
                st.status_ok = true;
            }
            Err(e) => {
                st.status = e;
                st.status_ok = false;
            }
        }
        unsafe { InvalidateRect(st.hwnd, null(), 1); }
        return;
    }
    st.menu_busy = true;
    st.status = if install {
        "正在请求管理员权限注册右键菜单扩展…（请在弹出的窗口中点「是」）".to_string()
    } else {
        "正在请求管理员权限移除右键菜单扩展…（请在弹出的窗口中点「是」）".to_string()
    };
    st.status_ok = true;
    let hwnd_raw = st.hwnd as usize;
    let exe = st.exe.clone();
    std::thread::spawn(move || {
        let arg = if install { "--ctx-install" } else { "--ctx-uninstall" };
        let (ok, code) = run_elevated_self(&exe, arg);
        let wp: usize = (if ok { 1 } else { 0 }) | (if install { 2 } else { 0 });
        unsafe { PostMessageW(hwnd_raw as HWND, WM_APP_MENU_DONE, wp, code as isize); }
    });
    unsafe { InvalidateRect(st.hwnd, null(), 1); }
}

fn on_menu_done(st: &mut State, wp: usize, lp: isize) {
    let ok = (wp & 1) != 0;
    let install = (wp & 2) != 0;
    st.menu_busy = false;
    if ok {
        // 现代扩展接管后清掉传统注册表项，避免「显示更多选项」里出现重复「备注」
        let _ = uninstall_menu();
        st.menu_on = menu_on_actual(&st.exe_dir);
        if install {
            let promoted = if st.menu_on { ctx_promote_main_menu() } else { false };
            if st.menu_on {
                st.status = if promoted {
                    "已开启：右键主菜单已出现「备注」；若未立即出现，请重启资源管理器或重新登录".to_string()
                } else {
                    "已开启：右键「备注」已注册（位于「应用扩展」子菜单，可在 设置 → 个性化 → 上下文菜单 中设为显示在主菜单）".to_string()
                };
                st.status_ok = true;
            } else {
                st.status = "已请求注册，但尚未检测到应用扩展生效，请重启资源管理器或重新登录后重试".to_string();
                st.status_ok = false;
            }
        } else {
            ctx_pref_clear();
            st.menu_on = false;
            st.status = "已关闭文件夹右键菜单".to_string();
            st.status_ok = true;
        }
    } else {
        st.menu_on = menu_on_actual(&st.exe_dir);
        let code = lp as i32;
        if code == ERROR_CANCELLED || code == 5 {
            st.status = "已取消：未获得管理员权限，右键菜单保持原状".to_string();
        } else if install {
            st.status = format!("注册右键菜单扩展失败（错误 {}），可稍后重试", code);
        } else {
            st.status = format!("移除右键菜单扩展失败（错误 {}）", code);
        }
        st.status_ok = false;
    }
    unsafe { InvalidateRect(st.hwnd, null(), 1); }
}

fn toggle_menu(st: &mut State) {
    if st.menu_busy {
        return;
    }
    start_menu_change(st, !st.menu_on);
}

fn toggle_path(st: &mut State) {
    if st.path_on {
        match path_remove_dir(&st.exe_dir) {
            Ok(()) => {
                st.path_on = false;
                st.status = "已从用户 PATH 中移除".to_string();
                st.status_ok = true;
            }
            Err(e) => {
                st.status = e;
                st.status_ok = false;
            }
        }
    } else {
        match path_add_dir(&st.exe_dir) {
            Ok(()) => {
                st.path_on = true;
                st.status = "已加入用户 PATH（新开的终端里生效）".to_string();
                st.status_ok = true;
            }
            Err(e) => {
                st.status = e;
                st.status_ok = false;
            }
        }
    }
    unsafe { InvalidateRect(st.hwnd, null(), 1); }
}

fn toggle_autostart(st: &mut State) {
    if st.autostart_on {
        if reg_run_delete("FolderRemark") {
            st.autostart_on = false;
            st.status = "已关闭 FolderRemark 开机自启".to_string();
            st.status_ok = true;
        } else {
            st.status = "关闭开机自启失败：无法写入注册表 Run 项".to_string();
            st.status_ok = false;
        }
    } else {
        let cmd = format!("\"{}\" --startup", st.exe);
        if reg_run_set("FolderRemark", &cmd) {
            st.autostart_on = true;
            st.status = "已开启 FolderRemark 开机自启（下次登录生效）".to_string();
            st.status_ok = true;
        } else {
            st.status = "开启开机自启失败：无法写入注册表 Run 项".to_string();
            st.status_ok = false;
        }
    }
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

/// 插件数量变化后只重建布局/命中区（窗口尺寸固定）
fn relayout(st: &mut State) {
    st.hover = None;
    st.pressed = None;
    st.layout();
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

/// 切页：清理悬停/录制状态并按当前页重建按钮布局
fn switch_page(st: &mut State, page: Page) {
    if st.page == page {
        return;
    }
    st.page = page;
    st.hover = None;
    st.pressed = None;
    if st.recording.is_some() {
        st.recording = None;
        st.status = "已取消录制".to_string();
        st.status_ok = true;
    }
    st.layout();
    unsafe { InvalidateRect(st.hwnd, null(), 1); }
}

fn hide_main_to_tray(st: &mut State) {
    unsafe { ShowWindow(st.hwnd, SW_HIDE); }
    st.hover = None;
    st.pressed = None;
    st.recording = None;
}

fn show_main_window(st: &mut State) {
    st.recording = None;
    unsafe {
        ShowWindow(st.hwnd, SW_SHOW);
        ShowWindow(st.hwnd, SW_RESTORE);
        SetForegroundWindow(st.hwnd);
        InvalidateRect(st.hwnd, null(), 1);
    }
}

/// 延后销毁窗口：避免在持有 &mut State 的调用栈里同步 DestroyWindow 重入窗口过程
fn request_destroy(hwnd: HWND) {
    unsafe { PostMessageW(hwnd, WM_APP_DESTROY, 0, 0); }
}

fn close_or_hide(st: &mut State) {
    if st.mode == Mode::Config {
        hide_main_to_tray(st);
    } else {
        request_destroy(st.hwnd);
    }
}

fn toggle_record(st: &mut State, slot: ScSlot) {
    if st.recording == Some(slot) {
        st.recording = None;
        st.status = "已取消录制".to_string();
        st.status_ok = true;
    } else {
        st.recording = Some(slot);
        st.status = format!("正在录制「{}」：按下新快捷键，Esc 取消", slot_title(slot));
        st.status_ok = true;
    }
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

fn reset_shortcuts(st: &mut State) {
    for (slot, key) in [(ScSlot::Save, sc_save_default()), (ScSlot::Cancel, sc_cancel_default()), (ScSlot::Delete, sc_delete_default())] {
        let _ = save_shortcut(slot, &key);
    }
    st.sc_save = sc_save_default();
    st.sc_cancel = sc_cancel_default();
    st.sc_delete = sc_delete_default();
    st.recording = None;
    st.status = "已恢复默认快捷键（Ctrl + Enter / Esc / Ctrl + Delete）".to_string();
    st.status_ok = true;
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

/// 录制态按键处理（返回 true 表示已消费）
fn handle_record_key(st: &mut State, vk: u32) -> bool {
    let slot = match st.recording {
        Some(s) => s,
        None => return false,
    };
    if is_modifier_vk(vk) {
        return true;
    }
    let (c, a, s) = mods_down();
    if vk == 27 && !c && !a && !s {
        st.recording = None;
        st.status = "已取消录制".to_string();
        st.status_ok = true;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return true;
    }
    if vk_to_name(vk).is_none() {
        return true;
    }
    let key = ScKey { ctrl: c, alt: a, shift: s, vk };
    if !shortcut_valid(&key) {
        st.status = "该键会抢占文字输入：请搭配 Ctrl 或 Alt（Esc / F1–F12 可单按）".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return true;
    }
    if let Some(other) = shortcut_conflict(st, slot, &key) {
        st.status = format!("与「{}」快捷键冲突，请换一个", other);
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return true;
    }
    if !save_shortcut(slot, &key) {
        st.status = "设置失败：无法写入注册表".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return true;
    }
    match slot {
        ScSlot::Save => st.sc_save = key,
        ScSlot::Cancel => st.sc_cancel = key,
        ScSlot::Delete => st.sc_delete = key,
    }
    st.recording = None;
    st.status = format!("「{}」快捷键已设为 {}", slot_title(slot), key.label());
    st.status_ok = true;
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
    true
}

/// 非录制态的快捷键分发（主界面 / 编辑小窗 / 编辑框共用）
fn handle_window_shortcut(st: &mut State, vk: u32) -> bool {
    if st.mode == Mode::Editor {
        if shortcut_matches(st, ScSlot::Save, vk) {
            on_button(st, BTN_SAVE);
            return true;
        }
        if shortcut_matches(st, ScSlot::Cancel, vk) {
            on_button(st, BTN_CANCEL);
            return true;
        }
        if shortcut_matches(st, ScSlot::Delete, vk) && st.note_exists {
            on_button(st, BTN_DELETE);
            return true;
        }
        return false;
    }
    if shortcut_matches(st, ScSlot::Cancel, vk) {
        hide_main_to_tray(st);
        return true;
    }
    false
}

fn tray_add(st: &mut State) {
    if st.tray_added {
        return;
    }
    let mut tip: [u16; 128] = [0; 128];
    for (i, c) in "文件夹备注 - 点击打开主界面".encode_utf16().take(127).enumerate() {
        tip[i] = c;
    }
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hwnd = st.hwnd;
    nid.u_id = 1;
    nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.u_callback_message = WM_TRAY;
    nid.h_icon = st.tray_icon;
    nid.sz_tip = tip;
    st.tray_added = unsafe { Shell_NotifyIconW(NIM_ADD, &nid) } != 0;
}

fn tray_remove(st: &mut State) {
    if !st.tray_added {
        return;
    }
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hwnd = st.hwnd;
    nid.u_id = 1;
    unsafe { Shell_NotifyIconW(NIM_DELETE, &nid); }
    st.tray_added = false;
}

fn tray_popup_menu(st: &mut State) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let open_w = wide("打开主界面");
        let exit_w = wide("退出");
        AppendMenuW(menu, 0, TRAY_CMD_OPEN, open_w.as_ptr());
        AppendMenuW(menu, 0, TRAY_CMD_EXIT, exit_w.as_ptr());
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(st.hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD, pt.x, pt.y, 0, st.hwnd, null());
        DestroyMenu(menu);
        PostMessageW(st.hwnd, WM_NULL, 0, 0);
        if cmd > 0 && cmd as usize == TRAY_CMD_OPEN {
            show_main_window(st);
        } else if cmd > 0 && cmd as usize == TRAY_CMD_EXIT {
            PostMessageW(st.hwnd, WM_APP_DESTROY, 0, 0);
        }
    }
}

/// 无系统标题栏时的拖动区判定：顶部拖动带内且不压在自绘窗口按钮上则按标题栏处理
fn hit_test_drag(st: &State, lp: isize) -> isize {
    unsafe {
        let mut pt = POINT { x: (lp & 0xFFFF) as i16 as i32, y: ((lp >> 16) & 0xFFFF) as i16 as i32 };
        ScreenToClient(st.hwnd, &mut pt);
        let drag_h = st.px(if st.mode == Mode::Editor { DRAG_H_EDITOR } else { DRAG_H_MAIN });
        if pt.y < 0 || pt.y >= drag_h || pt.x < 0 || pt.x >= st.cw {
            return HTCLIENT;
        }
        for b in st.buttons.iter() {
            if b.visible && b.kind == BtnKind::Chrome && pt.x >= b.x && pt.x < b.x + b.w && pt.y >= b.y && pt.y < b.y + b.h {
                return HTCLIENT;
            }
        }
        HTCAPTION
    }
}

fn import_plugin_from(st: &mut State, src: &str) {
    match plugin_add(src) {
        Ok(name) => {
            st.status = format!("已导入插件：{}（未启用，勾选即可开启）", name);
            st.status_ok = true;
        }
        Err(e) => {
            st.status = e;
            st.status_ok = false;
        }
    }
    st.plugins = plugin_list();
    relayout(st);
}

fn import_plugin_file(st: &mut State) {
    if let Some(path) = pick_plugin_file(st.hwnd) {
        import_plugin_from(st, &path);
    }
}

fn import_plugin_folder(st: &mut State) {
    if let Some(dir) = pick_plugin_folder(st.hwnd) {
        import_plugin_from(st, &dir);
    }
}

fn adjust_hover_delay(st: &mut State, plus: bool) {
    let cur = st.hover_delay;
    let next = if plus {
        (cur.saturating_add(HOVER_DELAY_STEP)).min(HOVER_DELAY_MAX)
    } else {
        cur.saturating_sub(HOVER_DELAY_STEP).max(HOVER_DELAY_MIN)
    };
    if next == cur {
        return;
    }
    if reg_dword_set(SETTINGS_SUBKEY, REG_VALUE_HOVER_DELAY, next) {
        st.hover_delay = next;
        st.status = format!("悬停识别延迟已设为 {} ms", next);
        st.status_ok = true;
    } else {
        st.status = "设置失败：无法写入注册表".to_string();
        st.status_ok = false;
    }
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

fn toggle_plugin(st: &mut State, idx: usize) {
    let (name, path, on, missing) = match st.plugins.get(idx) {
        Some(p) => (p.name.clone(), p.path.clone(), p.on, p.missing),
        None => return,
    };
    if missing {
        st.status = format!("插件文件不存在：{}", path);
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    let turn_on = !on;
    let sub = plugin_subkey(&name);
    if !reg_dword_set(&sub, "On", if turn_on { 1 } else { 0 }) {
        st.status = "设置失败：无法写入注册表".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    if turn_on {
        if let Err(e) = plugin_spawn(&path) {
            reg_dword_set(&sub, "On", 0);
            st.status = e;
            st.status_ok = false;
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
            return;
        }
        st.plugins[idx].on = true;
        st.status = format!("已开启插件：{}", name);
        st.status_ok = true;
    } else {
        plugin_quit(&path);
        st.plugins[idx].on = false;
        st.status = format!("已关闭插件：{}", name);
        st.status_ok = true;
    }
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

fn toggle_close_after_save(st: &mut State) {
    let want = !st.close_after_save;
    if reg_dword_set(SETTINGS_SUBKEY, REG_VALUE_CLOSE_AFTER_SAVE, if want { 1 } else { 0 }) {
        st.close_after_save = want;
        st.status = if want {
            "已开启：保存或删除备注后关闭窗口".to_string()
        } else {
            "已关闭：保存或删除备注后留在编辑页并提示".to_string()
        };
        st.status_ok = true;
    } else {
        st.status = "设置失败：无法写入注册表".to_string();
        st.status_ok = false;
    }
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

fn toggle_explorer_row(st: &mut State) {
    let turn_on = !st.explorer_on;
    if !reg_dword_set(SETTINGS_SUBKEY, REG_VALUE_NOTE_CARD, if turn_on { 1 } else { 0 }) {
        st.status = "设置失败：无法写入注册表".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    st.explorer_on = turn_on;
    HOVER_NOTE_ON.store(turn_on, Ordering::SeqCst);
    let _ = sync_explorer_infotip();
    st.status = if turn_on {
        "已开启资源管理器悬停备注卡片（内置）".to_string()
    } else {
        "已关闭资源管理器悬停备注卡片".to_string()
    };
    st.status_ok = true;
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}
fn remove_plugin_at(st: &mut State, idx: usize) {
    let (name, path) = match st.plugins.get(idx) {
        Some(p) => (p.name.clone(), p.path.clone()),
        None => return,
    };
    let msg = format!("确定移除插件「{}」吗？\n只从 FolderRemark 的插件列表移除登记，不会删除源文件：\n{}", name, path);
    if !confirm_yes(st.hwnd, &msg, "移除插件") {
        return;
    }
    if let Err(e) = plugin_remove(&name) {
        st.status = e;
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    st.plugins = plugin_list();
    st.hover = None;
    st.pressed = None;
    st.status = format!("已移除插件：{}（源文件未删除）", name);
    st.status_ok = true;
    st.layout();
    unsafe { InvalidateRect(st.hwnd, null(), 1); }
}

/// 后台线程：下载 VERSION 文件并通知主线程。hwnd 用 usize 传递，版本字符串用裸指针传递。
fn check_update_async(hwnd_raw: usize) {
    let tmp = std::env::temp_dir().join("FolderRemark_VERSION.txt");
    let file = wide(&tmp.to_string_lossy());
    let mut latest: Option<String> = None;
    for url in [UPDATE_URL_MIRROR, UPDATE_URL_DIRECT] {
        let u = wide(url);
        let hr = unsafe {
            URLDownloadToFileW(null_mut(), u.as_ptr(), file.as_ptr(), 0, null_mut())
        };
        if hr != 0 {
            continue;
        }
        if let Ok(bytes) = std::fs::read(&tmp) {
            let text = String::from_utf8_lossy(&bytes);
            if let Some(v) = parse_version_file(&text) {
                latest = Some(v);
                break;
            }
        }
    }
    let _ = std::fs::remove_file(&tmp);
    let ptr = match latest {
        Some(v) => Box::into_raw(Box::new(v)) as *mut c_void,
        None => null_mut(),
    };
    unsafe {
        PostMessageW(hwnd_raw as HWND, WM_APP_UPDATE, 1, ptr as isize);
    }
}

fn start_update_check(st: &mut State) {
    if st.update_busy {
        return;
    }
    st.update_busy = true;
    st.status = "正在检查更新…".to_string();
    st.status_ok = true;
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
    let hwnd_raw = st.hwnd as usize;
    std::thread::spawn(move || check_update_async(hwnd_raw));
}

/// 更新包下载地址：优先 gh-proxy 镜像，失败回退 GitHub 直连
fn update_zip_urls(ver: &str) -> [String; 2] {
    let rel = format!("https://github.com/CWZ5678/FolderRemark/releases/download/v{}/{}", ver, UPDATE_PKG_NAME);
    [format!("https://hk.gh-proxy.com/{}", rel), rel]
}

/// 后台线程：下载新版 zip 并解压到临时 staging 目录，成功后通知主线程
fn download_update_async(hwnd_raw: usize, ver: String) {
    let tmp_zip = std::env::temp_dir().join("FolderRemark_update.zip");
    let stage = std::env::temp_dir().join("FolderRemark_update_stage");
    let _ = std::fs::remove_dir_all(&stage);
    let zip_w = wide(&tmp_zip.to_string_lossy());
    let mut ok = false;
    for url in update_zip_urls(&ver) {
        let u = wide(&url);
        let hr = unsafe { URLDownloadToFileW(null_mut(), u.as_ptr(), zip_w.as_ptr(), 0, null_mut()) };
        if hr == 0 && std::fs::metadata(&tmp_zip).map(|m| m.len() > 1000).unwrap_or(false) {
            ok = true;
            break;
        }
    }
    if ok {
        let script = format!(
            "$ErrorActionPreference='Stop'; Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
            tmp_zip.to_string_lossy().replace('\'', "''"),
            stage.to_string_lossy().replace('\'', "''")
        );
        let rc = run_ps_hidden(&script, "");
        if rc != 0 || !stage.join("FolderRemark.exe").is_file() {
            ok = false;
        }
    }
    let _ = std::fs::remove_file(&tmp_zip);
    let lp: isize = if ok {
        Box::into_raw(Box::new(ver)) as isize
    } else {
        0
    };
    unsafe {
        PostMessageW(hwnd_raw as HWND, WM_APP_UPDATE_PACKAGE, if ok { 1 } else { 0 }, lp);
    }
}

/// 收到后台版本检查结果：有新版则自动进入下载更新
fn on_update_result(st: &mut State, latest_ptr: isize) {
    st.update_busy = false;
    if latest_ptr == 0 {
        st.status = "检查更新失败：网络不可用或暂时无法访问 GitHub".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    let latest = unsafe { Box::from_raw(latest_ptr as *mut String) };
    let latest_s = (*latest).clone();
    st.update_latest = latest_s.clone();
    if version_newer(&latest_s, APP_VERSION) {
        st.update_busy = true;
        st.status = format!("发现新版本 v{}，正在下载更新…", latest_s);
        st.status_ok = true;
        let hwnd_raw = st.hwnd as usize;
        std::thread::spawn(move || download_update_async(hwnd_raw, latest_s));
    } else {
        st.status = format!("已是最新版本 v{}", APP_VERSION);
        st.status_ok = true;
    }
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

/// 收到更新包结果：启动 staging 目录里的新程序执行替换，然后退出当前进程
fn on_update_package(st: &mut State, wp: usize, lp: isize) {
    if wp == 0 || lp == 0 {
        st.update_busy = false;
        st.status = "自动更新失败：下载或解压更新包出错，可稍后重试".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    let ver = unsafe { Box::from_raw(lp as *mut String) };
    let stage = std::env::temp_dir().join("FolderRemark_update_stage");
    let stage_exe = stage.join("FolderRemark.exe");
    if !stage_exe.is_file() {
        st.update_busy = false;
        st.status = "自动更新失败：更新包中缺少主程序".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    st.status = format!("新版本 v{} 已下载，正在重启并应用更新…", ver);
    st.status_ok = true;
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
    let stage_s = stage.to_string_lossy().into_owned();
    let target_s = st.exe_dir.clone();
    let exe_s = st.exe.clone();
    let pid = std::process::id();
    let hwnd_raw = st.hwnd as usize;
    std::thread::spawn(move || {
        let mut cmd = std::process::Command::new(&stage_exe);
        cmd.args(["--apply-update", &stage_s, &target_s, &pid.to_string(), &exe_s]);
        let _ = cmd.spawn();
        std::thread::sleep(std::time::Duration::from_millis(150));
        unsafe { PostMessageW(hwnd_raw as HWND, WM_APP_DESTROY, 0, 0); }
    });
}

/// 递归复制目录内容（覆盖目标同名文件）；文件被短暂占用时重试
fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &to)?;
        } else {
            let mut last: Option<std::io::Error> = None;
            for _ in 0..30 {
                match std::fs::copy(entry.path(), &to) {
                    Ok(_) => {
                        last = None;
                        break;
                    }
                    Err(e) => {
                        last = Some(e);
                        std::thread::sleep(std::time::Duration::from_millis(200));
                    }
                }
            }
            if let Some(e) = last {
                return Err(e);
            }
        }
    }
    Ok(())
}

/// 更新辅助进程（新版本 exe 以 --apply-update 启动）：等旧进程退出 → 覆盖安装目录 → 重启新程序
fn run_apply_update(args: &[String]) {
    if args.len() < 4 {
        return;
    }
    let stage = std::path::PathBuf::from(&args[1]);
    let target = std::path::PathBuf::from(&args[2]);
    let parent_pid: u32 = args[3].parse().unwrap_or(0);
    let target_exe = if args.len() >= 5 && !args[4].is_empty() {
        args[4].clone()
    } else {
        target.join("FolderRemark.exe").to_string_lossy().into_owned()
    };
    unsafe {
        if parent_pid != 0 {
            let h = OpenProcess(0x0010_0000 /*SYNCHRONIZE*/, 0, parent_pid);
            if !h.is_null() {
                WaitForSingleObject(h, 15000);
                CloseHandle(h);
            }
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(250));
    let _ = copy_dir_all(&stage, &target);
    let _ = std::process::Command::new(&target_exe).spawn();
    let _ = std::fs::remove_dir_all(&stage);
}

fn on_button(st: &mut State, id: u32) {
    // 录制中点到别的控件：先取消录制，再执行本次点击
    if st.recording.is_some() {
        let same = match (id, st.recording) {
            (BTN_ROW_SC_SAVE, Some(ScSlot::Save)) => true,
            (BTN_ROW_SC_CANCEL, Some(ScSlot::Cancel)) => true,
            (BTN_ROW_SC_DELETE, Some(ScSlot::Delete)) => true,
            _ => false,
        };
        if !same {
            st.recording = None;
            st.status = "已取消录制".to_string();
            st.status_ok = true;
        }
    }
    match id {
        BTN_SAVE => do_save(st),
        BTN_CANCEL | BTN_DONE => request_destroy(st.hwnd),
        BTN_DELETE => do_delete(st),
        BTN_CHROME_MIN => unsafe { ShowWindow(st.hwnd, SW_MINIMIZE); },
        BTN_CHROME_CLOSE => close_or_hide(st),
        BTN_ROW_SC_SAVE => toggle_record(st, ScSlot::Save),
        BTN_ROW_SC_CANCEL => toggle_record(st, ScSlot::Cancel),
        BTN_ROW_SC_DELETE => toggle_record(st, ScSlot::Delete),
        BTN_SC_RESET => reset_shortcuts(st),
        BTN_ROW_EXPLORER => toggle_explorer_row(st),
        BTN_ROW_HOVERDELAY => {}
        BTN_HOVER_MINUS => adjust_hover_delay(st, false),
        BTN_HOVER_PLUS => adjust_hover_delay(st, true),
        BTN_ROW_MENU => toggle_menu(st),
        BTN_ROW_PATH => toggle_path(st),
        BTN_ROW_AUTOSTART => toggle_autostart(st),
        BTN_ROW_CLOSESAVE => toggle_close_after_save(st),
        BTN_CHECK_UPDATE => start_update_check(st),
        BTN_PLUGIN_FILE => import_plugin_file(st),
        BTN_PLUGIN_DIR => import_plugin_folder(st),
        id if id >= BTN_NAV_BASE && id < BTN_NAV_BASE + 4 => {
            if let Some(p) = page_from_code(id - BTN_NAV_BASE) {
                switch_page(st, p);
            }
        }
        BTN_COPY_MCP => {
            if copy_text_clipboard(st.hwnd, &st.mcp_config) {
                st.status = "MCP 配置已复制，粘贴到 AI 客户端的 MCP 设置里即可接入".to_string();
                st.status_ok = true;
            } else {
                st.status = "复制失败：无法访问剪贴板".to_string();
                st.status_ok = false;
            }
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        id if id >= BTN_PLUGIN_REMOVE_BASE && id < BTN_PLUGIN_REMOVE_BASE + 100 => remove_plugin_at(st, (id - BTN_PLUGIN_REMOVE_BASE) as usize),
        id if id >= BTN_PLUGIN_BASE && id < BTN_NAV_BASE => toggle_plugin(st, (id - BTN_PLUGIN_BASE) as usize),
        _ => {}
    }
}

// ---------------- 窗口过程 ----------------
extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    // 延后销毁：在取 &mut State 之前处理，避免重入产生别名可变引用
    if msg == WM_APP_DESTROY {
        unsafe { DestroyWindow(hwnd); }
        return 0;
    }
    let sp = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut State;
    if sp.is_null() {
        return unsafe { DefWindowProcW(hwnd, msg, wp, lp) };
    }
    let st = unsafe { &mut *sp };
    // 资源管理器重启后重建托盘图标
    if st.wm_taskbar_created != 0 && msg == st.wm_taskbar_created {
        if st.mode == Mode::Config && st.tray_added {
            st.tray_added = false;
            tray_add(st);
        }
        return 0;
    }
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            unsafe {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                // 双缓冲：整窗先画到内存位图再一次性贴到窗口，消除悬停重绘时的闪烁
                let mut crc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                GetClientRect(hwnd, &mut crc);
                let bw = crc.right.max(1);
                let bh = crc.bottom.max(1);
                if st.back_dc.is_null() {
                    st.back_dc = CreateCompatibleDC(hdc);
                    if !st.back_dc.is_null() {
                        st.back_bmp = CreateCompatibleBitmap(hdc, bw, bh);
                        if !st.back_bmp.is_null() {
                            st.back_old = SelectObject(st.back_dc, st.back_bmp);
                        }
                    }
                }
                if !st.back_dc.is_null() && !st.back_bmp.is_null() {
                    draw_ui(st, st.back_dc);
                    BitBlt(hdc, 0, 0, bw, bh, st.back_dc, 0, 0, 0x00CC0020 /*SRCCOPY*/);
                } else {
                    draw_ui(st, hdc);
                }
                EndPaint(hwnd, &ps);
            }
            0
        }
        WM_NCHITTEST => hit_test_drag(st, lp),
        WM_NCLBUTTONDBLCLK => 0,
        WM_APP_SHOW => {
            if st.mode == Mode::Config {
                show_main_window(st);
            }
            0
        }
        WM_APP_MENU_DONE => {
            on_menu_done(st, wp, lp);
            0
        }
        WM_APP_UPDATE => {
            on_update_result(st, lp);
            0
        }
        WM_APP_UPDATE_PACKAGE => {
            on_update_package(st, wp, lp);
            0
        }
        WM_TRAY => {
            let ev = (lp & 0xFFFF) as u32;
            if ev == 0x0202 /*WM_LBUTTONUP*/ || ev == 0x0203 /*WM_LBUTTONDBLCLK*/ {
                show_main_window(st);
            } else if ev == 0x0205 /*WM_RBUTTONUP*/ {
                tray_popup_menu(st);
            }
            0
        }
        WM_MOUSEMOVE => {
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            let h = st.hit(x, y);
            if h != st.hover {
                st.hover = h;
                unsafe { InvalidateRect(hwnd, null(), 0); }
            }
            if !st.tracking {
                let mut tme = TRACKMOUSEEVENT { cb_size: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, flags: 0x2 /*TME_LEAVE*/, hwnd, hover_time: 0 };
                unsafe { TrackMouseEvent(&mut tme); }
                st.tracking = true;
            }
            0
        }
        WM_MOUSELEAVE => {
            st.tracking = false;
            if st.hover.is_some() {
                st.hover = None;
                unsafe { InvalidateRect(hwnd, null(), 0); }
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            let hit = st.hit(x, y);
            if hit.is_none() && st.recording.is_some() {
                st.recording = None;
                st.status = "已取消录制".to_string();
                st.status_ok = true;
            }
            st.pressed = hit;
            unsafe { InvalidateRect(hwnd, null(), 0); }
            0
        }
        WM_LBUTTONUP => {
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            let up = st.hit(x, y);
            let pressed = st.pressed.take();
            if pressed.is_some() && pressed == up {
                if let Some(i) = up {
                    let id = st.buttons[i].id;
                    on_button(st, id);
                }
            } else {
                unsafe { InvalidateRect(hwnd, null(), 0); }
            }
            0
        }
        WM_SETCURSOR => {
            if (lp & 0xFFFF) as u32 == 1 /*HTCLIENT*/ && st.hover.is_some() {
                unsafe { SetCursor(st.hand_cursor); }
                return 1;
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_CTLCOLOREDIT => {
            let hdc = wp as HDC;
            unsafe {
                SetBkColor(hdc, C_INPUT_BG);
                SetTextColor(hdc, C_TEXT);
            }
            st.edit_bg as isize
        }
        WM_COMMAND => {
            let id = (wp & 0xFFFF) as u32;
            let code = ((wp >> 16) & 0xFFFF) as u32;
            if st.mode == Mode::Editor && id == 1 && !st.edit.is_null() {
                match code {
                    0x0300 => {
                        // EN_CHANGE：按保存时同样的空白折叠规则统计字数，保证与实际保存一致
                        let n = sanitize_note(&get_edit_text(st.edit)).chars().count();
                        if n != st.note_len {
                            st.note_len = n;
                            unsafe { InvalidateRect(hwnd, null(), 0); }
                        }
                    }
                    0x0100 => {
                        // EN_SETFOCUS
                        st.edit_focused = true;
                        unsafe {
                            InvalidateRect(hwnd, null(), 0);
                            InvalidateRect(st.edit, null(), 1);
                        }
                    }
                    0x0200 => {
                        // EN_KILLFOCUS
                        st.edit_focused = false;
                        unsafe {
                            InvalidateRect(hwnd, null(), 0);
                            InvalidateRect(st.edit, null(), 1);
                        }
                    }
                    _ => {}
                }
            }
            0
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let vk = wp as u32;
            if st.recording.is_some() {
                handle_record_key(st, vk);
                return 0;
            }
            if handle_window_shortcut(st, vk) {
                return 0;
            }
            // 未命中的系统键（如 Alt+F4）交回系统处理，不再一律吞掉
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_SYSCHAR => {
            if st.recording.is_some() { 0 } else { unsafe { DefWindowProcW(hwnd, msg, wp, lp) } }
        }
        WM_DESTROY => {
            tray_remove(st);
            unsafe {
                if !st.back_dc.is_null() {
                    SelectObject(st.back_dc, st.back_old);
                    if !st.back_bmp.is_null() {
                        DeleteObject(st.back_bmp);
                    }
                    DeleteDC(st.back_dc);
                }
            }
            st.back_dc = null_mut();
            st.back_bmp = null_mut();
            st.back_old = null_mut();
            if !st.mutex.is_null() {
                unsafe { CloseHandle(st.mutex); }
                st.mutex = null_mut();
            }
            unsafe { PostQuitMessage(0); }
            0
        }
        WM_CLOSE => {
            close_or_hide(st);
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

extern "system" fn edit_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let sp = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut State;
    if sp.is_null() {
        return 0;
    }
    let st = unsafe { &mut *sp };
    if msg == WM_PAINT {
        let ret = unsafe { CallWindowProcW(st.edit_old_proc, hwnd, msg, wp, lp) };
        // 空且未聚焦时在文本框里画占位提示（多行 EDIT 不支持 EM_SETCUEBANNER）
        if st.mode == Mode::Editor && !st.edit_focused {
            let empty = unsafe { GetWindowTextLengthW(hwnd) == 0 };
            if empty {
                unsafe {
                    let hdc = GetDC(hwnd);
                    if !hdc.is_null() {
                        let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                        GetClientRect(hwnd, &mut rc);
                        rc.left += st.px(1.0);
                        rc.top += st.px(1.0);
                        rc.right -= st.px(6.0);
                        text_in(hdc, "写点备注，鼠标悬停文件夹时就能看到…", &mut rc, DT_LEFT | DT_WORDBREAK | DT_NOPREFIX, st.font_ui, C_PLACEHOLDER);
                        ReleaseDC(hwnd, hdc);
                    }
                }
            }
        }
        return ret;
    }
    if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
        let vk = wp as u32;
        if handle_window_shortcut(st, vk) {
            return 0;
        }
    }
    let ret = unsafe { CallWindowProcW(st.edit_old_proc, hwnd, msg, wp, lp) };
    ret
}

// ---------------- GUI 启动 ----------------
fn current_exe() -> String {
    unsafe {
        let mut buf: Vec<u16> = vec![0; 1024];
        let n = GetModuleFileNameW(null_mut(), buf.as_mut_ptr(), buf.len() as u32);
        String::from_utf16_lossy(&buf[..n as usize])
    }
}

/// 按当前屏幕工作区与 DPI 计算固定窗口逻辑尺寸：默认 900×600，工作区放不下时等比缩小（有下限）
fn initial_window_size(scale: f32) -> (f32, f32) {
    let (mut lw, mut lh) = (WIN_W, WIN_H);
    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rc as *mut RECT as *mut c_void, 0) };
    if ok != 0 {
        let ww = (rc.right - rc.left) as f32;
        let wh = (rc.bottom - rc.top) as f32;
        let margin = WIN_FIT_MARGIN * scale;
        let max_w = (ww - margin).max(WIN_MIN_W * scale);
        let max_h = (wh - margin).max(WIN_MIN_H * scale);
        let pw = lw * scale;
        let ph = lh * scale;
        if pw > max_w || ph > max_h {
            let k = (max_w / pw).min(max_h / ph);
            lw = (lw * k).max(WIN_MIN_W).floor();
            lh = (lh * k).max(WIN_MIN_H).floor();
        }
    }
    (lw, lh)
}

fn run_gui(mode: Mode, folder: String, exe: String, exe_dir: String, start_hidden: bool) {
    unsafe {
        SetProcessDPIAware();
        let hdc = GetDC(null_mut());
        let dpi = GetDeviceCaps(hdc, LOGPIXELSX);
        ReleaseDC(null_mut(), hdc);
        let scale = if dpi <= 0 { 1.0 } else { dpi as f32 / 96.0 };

        // 主界面单实例：已有托盘实例时，普通启动唤出已有主界面，--startup 重复触发直接退出
        let mut mutex: HANDLE = null_mut();
        if mode == Mode::Config {
            let mname = wide("Local\\FolderRemarkMainInstance");
            mutex = CreateMutexW(null_mut(), 0, mname.as_ptr());
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let cls = wide("FolderRemarkMainWnd");
                let existing = FindWindowW(cls.as_ptr(), null());
                if !existing.is_null() && !start_hidden {
                    PostMessageW(existing, WM_APP_SHOW, 0, 0);
                }
                if !mutex.is_null() {
                    CloseHandle(mutex);
                }
                return;
            }
        }

        let inst = GetModuleHandleW(null_mut());
        let arrow = LoadCursorW(null_mut(), IDC_ARROW as *const u16);
        let hand = LoadCursorW(null_mut(), IDC_HAND as *const u16);
        let icon = LoadIconW(null_mut(), IDI_APPLICATION as *const u16);

        let class_str = if mode == Mode::Editor { "FolderRemarkEditorWnd" } else { "FolderRemarkMainWnd" };
        let class_name = wide(class_str);
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0x00020000 /*CS_DROPSHADOW*/,
            wnd_proc: wnd_proc as usize,
            cls_extra: 0, wnd_extra: 0, inst, icon, cursor: arrow,
            background: null_mut(), menu_name: null(), class_name: class_name.as_ptr(), icon_sm: icon,
        };
        RegisterClassExW(&wc);

        let (logical_w, logical_h) = match mode {
            Mode::Editor => (WIN_EDITOR_W, WIN_EDITOR_H),
            Mode::Config => initial_window_size(scale),
        };
        let cw = (logical_w * scale).round() as i32;
        let ch = (logical_h * scale).round() as i32;
        let style = WS_POPUP | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let exstyle = WS_EX_APPWINDOW;
        let mut rc = RECT { left: 0, top: 0, right: cw, bottom: ch };
        AdjustWindowRectEx(&mut rc, style, 0, exstyle);
        let win_w = rc.right - rc.left;
        let win_h = rc.bottom - rc.top;
        let sx = GetSystemMetrics(SM_CXSCREEN);
        let sy = GetSystemMetrics(SM_CYSCREEN);
        let x = (sx - win_w) / 2;
        let y = (sy - win_h) / 2;

        // 只有主界面需要设置项与插件列表；右键小窗只加载快捷键
        let mut plugins0: Vec<Plugin> = Vec::new();
        if mode == Mode::Config {
            // Win11 且应用扩展组件齐全时，清掉旧版留下的传统注册表项，避免与新菜单重复/状态混淆
            if modern_menu_supported() && ctx_files_ready(&exe_dir) && !ctx_pkg_installed() && menu_installed() {
                let _ = uninstall_menu();
            }
            if modern_menu_supported() && ctx_pkg_installed() {
                ctx_pref_ensure_main();
            }
            plugin_migrate_legacy(&exe_dir);
            remove_legacy_hint_plugin();
            plugins0 = plugin_list();
            let _ = sync_explorer_infotip();
            // 每次主界面启动都把「已开启」的插件拉起来（ArkeNoteHint 自带单实例防重复）
            plugin_start_enabled();
        }
        let taskbar_msg = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        let mcp_config = mcp_config_json(&exe);
        let menu_on0 = if mode == Mode::Config { menu_on_actual(&exe_dir) } else { false };
        let mut st = Box::new(State {
            mode,
            page: Page::General,
            close_after_save: close_after_save_on(),
            recording: None,
            hover_delay: hover_delay_ms(),
            sc_save: load_shortcut(ScSlot::Save),
            sc_cancel: load_shortcut(ScSlot::Cancel),
            sc_delete: load_shortcut(ScSlot::Delete),
            tray_added: false,
            tray_icon: icon,
            wm_taskbar_created: taskbar_msg,
            mutex,
            back_dc: null_mut(), back_bmp: null_mut(), back_old: null_mut(),
            hwnd: null_mut(), edit: null_mut(), edit_old_proc: 0, inst,
            folder: folder.clone(), exe, exe_dir,
            scale, cw, ch,
            font_page: make_font((16.0 * scale).round() as i32, 700, "Microsoft YaHei UI"),
            font_ui: make_font((14.0 * scale).round() as i32, 400, "Microsoft YaHei UI"),
            font_small: make_font((12.5 * scale).round() as i32, 400, "Microsoft YaHei UI"),
            font_btn: make_font((14.0 * scale).round() as i32, 600, "Microsoft YaHei UI"),
            font_mono: make_font((11.5 * scale).round() as i32, 400, "Consolas"),
            mcp_config,
            edit_bg: CreateSolidBrush(C_INPUT_BG),
            hand_cursor: hand, arrow_cursor: arrow,
            buttons: Vec::new(), hover: None, pressed: None, tracking: false,
            explorer_on: note_card_on(),
            menu_on: menu_on0, menu_busy: false,
            update_busy: false, update_latest: String::new(),
            path_on: false,
            autostart_on: reg_run_get("FolderRemark").is_some(),
            plugins: plugins0, plugins_shown: 0, plugin_top: 0, mcp_top: 0,
            editor_card: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            editor_edit: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            note_exists: false,
            status: String::new(), status_ok: true,
            edit_focused: false, note_len: 0,
        });
        st.path_on = path_has_dir(&get_user_path().0, &st.exe_dir);
        st.layout();

        let title = if mode == Mode::Editor { "编辑备注" } else { "文件夹备注" };
        let wt = wide(title);
        let hwnd = CreateWindowExW(exstyle, class_name.as_ptr(), wt.as_ptr(), style, x, y, win_w, win_h, null_mut(), null_mut(), inst, null_mut());
        st.hwnd = hwnd;
        // State 指针挂到窗口的 GWLP_USERDATA（替代全局 STATE_PTR）
        let st_ptr: *mut State = &mut *st as *mut State;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, st_ptr as isize);

        // Win11 圆角（Win10 自动忽略）
        let corner: u32 = DWMWCP_ROUND;
        DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corner as *const u32 as *const c_void, 4);

        // 编辑器：放多行文本框（无边框，嵌在输入卡片内）
        if mode == Mode::Editor {
            let note_text = get_folder_note(&folder);
            st.note_exists = !note_text.trim().is_empty();
            st.note_len = sanitize_note(&note_text).chars().count();
            let er = st.editor_edit;
            let etext = wide(&note_text);
            let edit = CreateWindowExW(
                0,
                wide("EDIT").as_ptr(),
                etext.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN | ES_NOHIDESEL,
                er.left, er.top, er.right - er.left, er.bottom - er.top, hwnd, 1usize as HANDLE, inst, null_mut(),
            );
            st.edit = edit;
            SetWindowLongPtrW(edit, GWLP_USERDATA, st_ptr as isize);
            SendMessageW(edit, WM_SETFONT, st.font_ui as usize, 1);
            SendMessageW(edit, EM_SETLIMITTEXT, EDIT_RAW_LIMIT_CHARS, 0);
            let lm = st.px(2.0);
            SendMessageW(edit, EM_SETMARGINS, EC_LEFTMARGIN | EC_RIGHTMARGIN, ((lm << 16) | lm) as isize);
            st.edit_old_proc = SetWindowLongPtrW(edit, GWLP_WNDPROC, edit_proc as usize as isize);
            // 删除备注按钮可见性依赖 note_exists，重建一次布局
            st.layout();
        }

        // 主界面：添加托盘图标（自启隐藏时也常驻托盘）
        if mode == Mode::Config {
            tray_add(&mut st);
        }

        let raw = Box::into_raw(st);

        if mode == Mode::Editor {
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            if !(*raw).edit.is_null() {
                let ed = (*raw).edit;
                SetFocus(ed);
                // 光标放到已有备注末尾，方便继续补充
                let tlen = GetWindowTextLengthW(ed);
                SendMessageW(ed, EM_SETSEL, tlen as usize, tlen as isize);
            }
        } else if !start_hidden {
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            SetForegroundWindow(hwnd);
            // 启动时后台静默检查更新（隐藏自启不检查，避免打扰）
            start_update_check(&mut *raw);
        }
        if mode == Mode::Config {
            HOVER_NOTE_ON.store((*raw).explorer_on, Ordering::SeqCst);
            start_hover_card_worker();
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        // 进程退出，资源交给系统回收
        let _ = raw;
    }
}

// ---------------- 命令行 ----------------
fn print_help() {
    console_out(&format!("FolderRemark {} — 给 Windows 文件夹添加备注（写入 desktop.ini 的 InfoTip）\r\n\r\n", APP_VERSION));
    console_out("用法：\r\n");
    console_out("  FolderRemark                      打开设置界面（常规 / 快捷键 / 启动与扩展 / AI 访问）\r\n");
    console_out("  FolderRemark \"<文件夹>\"           打开该文件夹的备注编辑小窗\r\n");
    console_out("  FolderRemark --set \"<文件夹>\" \"<备注>\"    写入/更新备注（备注传空字符串则删除）\r\n");
    console_out("  FolderRemark --view \"<文件夹>\"            读取备注\r\n");
    console_out("  FolderRemark --delete \"<文件夹>\"          删除备注\r\n");
    console_out("  FolderRemark --startup                     登录自启：校正悬停设置、拉起已开启插件后常驻托盘\r\n");
    console_out("  FolderRemark --install | --uninstall      添加/移除旧式（传统）文件夹右键菜单\r\n");
    console_out("  FolderRemark --ctx-install | --ctx-uninstall  内部参数：注册/移除 Win11 现代右键菜单扩展（需管理员）\r\n");
    console_out("  FolderRemark --mcp                        以 MCP 服务器（stdio）运行，供 AI 客户端增删改查备注\r\n");
    console_out("  FolderRemark --version                     显示版本\r\n");
    console_out("  FolderRemark --help                       显示本帮助\r\n\r\n");
    console_out("说明：备注保存在该文件夹的 desktop.ini（UTF-16）中，随文件夹移动；\r\n");
    console_out("      资源管理器鼠标悬停可见，详细信息视图可添加「备注」列显示。\r\n");
}

fn cli_set(args: &[String]) {
    if args.len() < 3 {
        console_out("用法：FolderRemark --set \"<文件夹>\" \"<备注>\"\r\n");
        std::process::exit(2);
    }
    let dir = &args[1];
    let note = args[2..].join(" ");
    match set_folder_note(dir, &note) {
        Ok(()) => {
            if sanitize_note(&note).is_empty() {
                console_out(&format!("已删除备注：{}\r\n", dir));
            } else {
                console_out(&format!("已写入备注：{} => {}\r\n", dir, sanitize_note(&note)));
            }
        }
        Err(e) => {
            console_out(&format!("失败：{}\r\n", e.replace('\n', " ")));
            std::process::exit(1);
        }
    }
}

fn expand_path_arg(a: &str) -> String {
    if a.contains('%') {
        let w = wide(a);
        let mut buf: Vec<u16> = vec![0; 1024];
        unsafe {
            let n = ExpandEnvironmentStringsW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32);
            if n > 0 && (n as usize) <= buf.len() {
                return String::from_utf16_lossy(&buf[..n as usize - 1]);
            }
        }
    }
    a.to_string()
}

fn main() {
    let args: Vec<String> = std::env::args_os().skip(1).map(|s| s.to_string_lossy().into_owned()).collect();
    let exe = current_exe();
    let exe_dir = std::path::Path::new(&exe).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();

    if args.is_empty() {
        run_gui(Mode::Config, String::new(), exe, exe_dir, false);
        return;
    }
    match args[0].as_str() {
        "--help" | "-h" | "/?" => {
            attach_console();
            print_help();
        }
        "--version" => {
            attach_console();
            console_out(&format!("FolderRemark {}\r\n", APP_VERSION));
        }
        "--mcp" => {
            run_mcp();
        }
        "--apply-update" => {
            run_apply_update(&args);
            std::process::exit(0);
        }
        "--ctx-install" => {
            let code = ctx_install_run(&exe_dir);
            std::process::exit(code);
        }
        "--ctx-uninstall" => {
            let code = ctx_uninstall_run(&exe_dir);
            std::process::exit(code);
        }
        "--startup" => {
            let _ = sync_explorer_infotip();
            // 自启后不退出：进入任务栏托盘，点托盘图标打开主界面（run_gui 内会拉起已开启插件）
            run_gui(Mode::Config, String::new(), exe, exe_dir, true);
        }
        "--set" => {
            attach_console();
            cli_set(&args);
        }
        "--view" => {
            attach_console();
            if args.len() < 2 {
                console_out("用法：FolderRemark --view \"<文件夹>\"\r\n");
                std::process::exit(2);
            }
            let dir = expand_path_arg(&args[1]);
            let note = get_folder_note(&dir);
            if note.is_empty() {
                console_out("(无备注)\r\n");
            } else {
                console_out(&format!("{}\r\n", note));
            }
        },
        "--delete" => {
            attach_console();
            if args.len() < 2 {
                console_out("用法：FolderRemark --delete \"<文件夹>\"\r\n");
                std::process::exit(2);
            }
            let dir = expand_path_arg(&args[1]);
            match delete_folder_note(&dir) {
                Ok(()) => console_out(&format!("已删除备注：{}\r\n", dir)),
                Err(e) => {
                    console_out(&format!("失败：{}\r\n", e.replace('\n', " ")));
                    std::process::exit(1);
                }
            }
        },
        "--install" => {
            attach_console();
            match install_menu(&exe) {
                Ok(()) => console_out("已添加文件夹右键菜单「备注」\r\n"),
                Err(e) => {
                    console_out(&format!("失败：{}\r\n", e));
                    std::process::exit(1);
                }
            }
        },
        "--uninstall" => {
            attach_console();
            match uninstall_menu() {
                Ok(()) => console_out("已移除文件夹右键菜单\r\n"),
                Err(e) => {
                    console_out(&format!("失败：{}\r\n", e));
                    std::process::exit(1);
                }
            }
        },
        a if a.starts_with("--") => {
            attach_console();
            console_out(&format!("未知参数：{}\r\n\r\n", a));
            print_help();
            std::process::exit(2);
        },
        path => {
            let dir = expand_path_arg(path.trim_matches('"'));
            if !dir_is_valid(&dir) {
                msgbox_err(&format!("文件夹不存在或不是目录：\n{}", dir));
                std::process::exit(1);
            }
            run_gui(Mode::Editor, dir, exe, exe_dir, false);
        }
    }
}

#[cfg(test)]
mod tests;
