// FolderRemarkContext.dll — Windows 11 / 26H2 现代右键菜单“备注”命令（IExplorerCommand）
// 纯 Rust + raw-dylib，无第三方依赖。由稀疏包（FolderRemark.ContextMenu）注册，
// 菜单项“备注”出现在文件夹与文件夹空白处右键主菜单，并可在 设置 → 应用扩展 中管理。
#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use core::ffi::c_void;
use core::ptr::{null, null_mut};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

type HRESULT = i32;
type HWND = *mut c_void;
type HINSTANCE = *mut c_void;

const S_OK: HRESULT = 0;
const S_FALSE: HRESULT = 1;
const E_NOTIMPL: HRESULT = 0x8000_4001u32 as i32;
const E_NOINTERFACE: HRESULT = 0x8000_4002u32 as i32;
const E_INVALIDARG: HRESULT = 0x8007_0057u32 as i32;
const E_POINTER: HRESULT = 0x8000_4003u32 as i32;
const CLASS_E_NOAGGREGATION: HRESULT = 0x8004_0110u32 as i32;
const CLASS_E_CLASSNOTAVAILABLE: HRESULT = 0x8004_0111u32 as i32;

const SIGDN_FILESYSPATH: u32 = 0x8005_8000;

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetModuleHandleExW(flags: u32, name: *const u16, hmod: *mut HINSTANCE) -> i32;
    fn GetModuleFileNameW(hmod: HINSTANCE, buf: *mut u16, size: u32) -> u32;
}

#[link(name = "ole32", kind = "raw-dylib")]
extern "system" {
    fn CoTaskMemAlloc(cb: usize) -> *mut c_void;
    fn CoTaskMemFree(pv: *mut c_void);
}

#[link(name = "shell32", kind = "raw-dylib")]
extern "system" {
    fn ShellExecuteW(
        hwnd: HWND,
        op: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> HINSTANCE;
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn AllowSetForegroundWindow(pid: u32) -> i32;
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct GUID {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const fn guid(a: u32, b: u16, c: u16, d: [u8; 8]) -> GUID {
    GUID { data1: a, data2: b, data3: c, data4: d }
}

const IID_IUNKNOWN: GUID = guid(0, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_ICLASSFACTORY: GUID = guid(1, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_IEXPLORERCOMMAND: GUID =
    guid(0xa08c_e4d0, 0xfa25, 0x44ab, [0xb5, 0x7c, 0xc7, 0xb1, 0xc3, 0x23, 0xe0, 0xb9]);
const CLSID_FOLDERREMARK_NOTE: GUID =
    guid(0x5B2E_7C1A, 0x3F4D, 0x4E8B, [0x9C, 0x2A, 0x7D, 0x61, 0xE0, 0xF4, 0xA9, 0xB3]);
const GUID_NULL: GUID = guid(0, 0, 0, [0; 8]);

// ---------------- 字符串 / 路径小工具 ----------------
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn co_str(s: &str) -> *mut u16 {
    let w = wide(s);
    let bytes = w.len() * 2;
    unsafe {
        let p = CoTaskMemAlloc(bytes) as *mut u16;
        if p.is_null() {
            return null_mut();
        }
        std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len());
        p
    }
}

fn read_wide_ptr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    unsafe {
        while *p.add(len) != 0 && len < 32768 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

fn dll_dir() -> Option<PathBuf> {
    let mut hmod: HINSTANCE = null_mut();
    let ok = unsafe {
        GetModuleHandleExW(
            0x4 | 0x2, // FROM_ADDRESS | UNCHANGED_REFCOUNT
            DllGetClassObject as *const () as *const u16,
            &mut hmod,
        )
    };
    if ok == 0 || hmod.is_null() {
        return None;
    }
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(hmod, buf.as_mut_ptr(), buf.len() as u32) };
    if n == 0 {
        return None;
    }
    let path = PathBuf::from(OsString::from_wide(&buf[..n as usize]));
    path.parent().map(|p| p.to_path_buf())
}

fn quote_arg(p: &str) -> String {
    if p.ends_with('\\') {
        format!("\"{}\\\"", p)
    } else {
        format!("\"{}\"", p)
    }
}

fn launch_folder(folder: &str) -> bool {
    if folder.is_empty() {
        return false;
    }
    let dir = match dll_dir() {
        Some(d) => d,
        None => return false,
    };
    let exe = dir.join("FolderRemark.exe");
    if !exe.is_file() {
        return false;
    }
    let exe_w = wide(&exe.to_string_lossy());
    let params_w = wide(&quote_arg(folder));
    let op_w = wide("open");
    unsafe {
        // 把前台激活权限让给即将启动的 FolderRemark.exe（调用方无前台权限时失败也无害）
        AllowSetForegroundWindow(0xFFFF_FFFF);
        let r = ShellExecuteW(null_mut(), op_w.as_ptr(), exe_w.as_ptr(), params_w.as_ptr(), null(), 1);
        (r as usize) > 32
    }
}

// ---------------- COM 接口表 ----------------
#[repr(C)]
struct IShellItemArrayVtbl {
    qi: *const c_void,
    addref: *const c_void,
    release: *const c_void,
    bind_to_handler: *const c_void,
    get_property_store: *const c_void,
    get_property_description_list: *const c_void,
    get_attributes: *const c_void,
    get_count: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
    get_item_at: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HRESULT,
    enum_items: *const c_void,
}

#[repr(C)]
struct IShellItemVtbl {
    qi: *const c_void,
    addref: *const c_void,
    release: *const c_void,
    bind_to_handler: *const c_void,
    get_parent: *const c_void,
    get_display_name: unsafe extern "system" fn(*mut c_void, u32, *mut *mut u16) -> HRESULT,
    get_attributes: *const c_void,
    compare: *const c_void,
}

fn first_selected_path(items: *mut c_void) -> Option<String> {
    if items.is_null() {
        return None;
    }
    unsafe {
        let vt = *(items as *const *const IShellItemArrayVtbl);
        if vt.is_null() {
            return None;
        }
        let mut count: u32 = 0;
        if ((*vt).get_count)(items, &mut count) != S_OK || count == 0 {
            return None;
        }
        let mut item: *mut c_void = null_mut();
        if ((*vt).get_item_at)(items, 0, &mut item) != S_OK || item.is_null() {
            return None;
        }
        let ivt = *(item as *const *const IShellItemVtbl);
        if ivt.is_null() {
            return None;
        }
        let mut psz: *mut u16 = null_mut();
        let hr = ((*ivt).get_display_name)(item, SIGDN_FILESYSPATH, &mut psz);
        if hr != S_OK || psz.is_null() {
            return None;
        }
        let s = read_wide_ptr(psz);
        CoTaskMemFree(psz as *mut c_void);
        if s.is_empty() { None } else { Some(s) }
    }
}

// ---------------- IExplorerCommand 实现 ----------------
#[repr(C)]
struct Cmd {
    vtbl: *const CmdVtbl,
    refcount: u32,
}

#[repr(C)]
struct CmdVtbl {
    qi: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    addref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_title: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut u16) -> HRESULT,
    get_icon: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut u16) -> HRESULT,
    get_tool_tip: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut u16) -> HRESULT,
    get_canonical_name: unsafe extern "system" fn(*mut c_void, *mut GUID) -> HRESULT,
    get_state: unsafe extern "system" fn(*mut c_void, *mut c_void, i32, *mut u32) -> HRESULT,
    invoke: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> HRESULT,
    get_flags: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
    enum_sub_commands: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
}

unsafe extern "system" fn cmd_qi(this: *mut c_void, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    if riid.is_null() || ppv.is_null() {
        return E_POINTER;
    }
    let iid = *riid;
    if iid == IID_IUNKNOWN || iid == IID_IEXPLORERCOMMAND {
        *ppv = this;
        cmd_addref(this);
        S_OK
    } else {
        *ppv = null_mut();
        E_NOINTERFACE
    }
}

unsafe extern "system" fn cmd_addref(this: *mut c_void) -> u32 {
    let obj = this as *mut Cmd;
    (*obj).refcount += 1;
    (*obj).refcount
}

unsafe extern "system" fn cmd_release(this: *mut c_void) -> u32 {
    let obj = this as *mut Cmd;
    (*obj).refcount -= 1;
    let rc = (*obj).refcount;
    if rc == 0 {
        drop(Box::from_raw(obj));
    }
    rc
}

unsafe extern "system" fn cmd_get_title(_this: *mut c_void, _items: *mut c_void, out: *mut *mut u16) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    *out = co_str("备注");
    if (*out).is_null() { E_INVALIDARG } else { S_OK }
}

unsafe extern "system" fn cmd_get_icon(_this: *mut c_void, _items: *mut c_void, out: *mut *mut u16) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    // 不指定自定义图标：用宿主默认/应用图标
    *out = co_str(&format!("{},0", {
        let exe = dll_dir().map(|d| d.join("FolderRemark.exe")).unwrap_or_default();
        exe.to_string_lossy().into_owned()
    }));
    if (*out).is_null() { E_INVALIDARG } else { S_OK }
}

unsafe extern "system" fn cmd_get_tool_tip(_this: *mut c_void, _items: *mut c_void, out: *mut *mut u16) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    *out = co_str("编辑这个文件夹的备注");
    if (*out).is_null() { E_INVALIDARG } else { S_OK }
}

unsafe extern "system" fn cmd_get_canonical_name(_this: *mut c_void, out: *mut GUID) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    *out = CLSID_FOLDERREMARK_NOTE;
    S_OK
}

unsafe extern "system" fn cmd_get_state(
    _this: *mut c_void,
    _items: *mut c_void,
    _slow: i32,
    state: *mut u32,
) -> HRESULT {
    if state.is_null() {
        return E_POINTER;
    }
    *state = 0; // ECS_ENABLED
    S_OK
}

unsafe extern "system" fn cmd_invoke(_this: *mut c_void, items: *mut c_void, _bc: *mut c_void) -> HRESULT {
    if let Some(path) = first_selected_path(items) {
        let _ = launch_folder(&path);
    }
    S_OK
}

unsafe extern "system" fn cmd_get_flags(_this: *mut c_void, flags: *mut u32) -> HRESULT {
    if flags.is_null() {
        return E_POINTER;
    }
    *flags = 0; // ECF_DEFAULT
    S_OK
}

unsafe extern "system" fn cmd_enum_sub_commands(_this: *mut c_void, out: *mut *mut c_void) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    *out = null_mut();
    E_NOTIMPL
}

static CMD_VTBL: CmdVtbl = CmdVtbl {
    qi: cmd_qi,
    addref: cmd_addref,
    release: cmd_release,
    get_title: cmd_get_title,
    get_icon: cmd_get_icon,
    get_tool_tip: cmd_get_tool_tip,
    get_canonical_name: cmd_get_canonical_name,
    get_state: cmd_get_state,
    invoke: cmd_invoke,
    get_flags: cmd_get_flags,
    enum_sub_commands: cmd_enum_sub_commands,
};

// ---------------- IClassFactory 实现 ----------------
#[repr(C)]
struct Factory {
    vtbl: *const FactoryVtbl,
    refcount: u32,
}

#[repr(C)]
struct FactoryVtbl {
    qi: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    addref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    create_instance: unsafe extern "system" fn(*mut c_void, *mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    lock_server: unsafe extern "system" fn(*mut c_void, i32) -> HRESULT,
}

unsafe extern "system" fn factory_qi(this: *mut c_void, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    if riid.is_null() || ppv.is_null() {
        return E_POINTER;
    }
    let iid = *riid;
    if iid == IID_IUNKNOWN || iid == IID_ICLASSFACTORY {
        *ppv = this;
        factory_addref(this);
        S_OK
    } else {
        *ppv = null_mut();
        E_NOINTERFACE
    }
}

unsafe extern "system" fn factory_addref(this: *mut c_void) -> u32 {
    let obj = this as *mut Factory;
    (*obj).refcount += 1;
    (*obj).refcount
}

unsafe extern "system" fn factory_release(this: *mut c_void) -> u32 {
    let obj = this as *mut Factory;
    (*obj).refcount -= 1;
    let rc = (*obj).refcount;
    if rc == 0 {
        drop(Box::from_raw(obj));
    }
    rc
}

unsafe extern "system" fn factory_create_instance(
    _this: *mut c_void,
    outer: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    if riid.is_null() || ppv.is_null() {
        return E_POINTER;
    }
    let cmd = Box::into_raw(Box::new(Cmd { vtbl: &CMD_VTBL, refcount: 1 })) as *mut c_void;
    let hr = cmd_qi(cmd, riid, ppv);
    if hr != S_OK {
        drop(Box::from_raw(cmd as *mut Cmd));
    }
    hr
}

unsafe extern "system" fn factory_lock_server(_this: *mut c_void, _lock: i32) -> HRESULT {
    S_OK
}

static FACTORY_VTBL: FactoryVtbl = FactoryVtbl {
    qi: factory_qi,
    addref: factory_addref,
    release: factory_release,
    create_instance: factory_create_instance,
    lock_server: factory_lock_server,
};

// ---------------- DLL 导出 ----------------
#[no_mangle]
pub extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    unsafe {
        if rclsid.is_null() || riid.is_null() || ppv.is_null() {
            return E_POINTER;
        }
        if *rclsid != CLSID_FOLDERREMARK_NOTE {
            *ppv = null_mut();
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        let f = Box::into_raw(Box::new(Factory { vtbl: &FACTORY_VTBL, refcount: 1 })) as *mut c_void;
        let hr = factory_qi(f, riid, ppv);
        if hr != S_OK {
            drop(Box::from_raw(f as *mut Factory));
        }
        hr
    }
}

#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    // 保持 DLL 常驻，避免对象释放竞态
    S_FALSE
}

#[no_mangle]
pub extern "system" fn DllMain(_hinst: HINSTANCE, _reason: u32, _reserved: *mut c_void) -> i32 {
    1
}

// 供单元/自测用（非导出要求）
#[allow(dead_code)]
fn _unused() {
    let _ = (E_NOTIMPL, GUID_NULL, null::<u16>());
}
