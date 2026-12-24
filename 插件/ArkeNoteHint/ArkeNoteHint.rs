#![windows_subsystem = "windows"]
// ArkeNoteHint — Rust 原生版 Arke 文件夹备注伴侣（零第三方 crate，rustc 直接构建）
// 功能：Arke 文件列表/侧边栏导航树悬停备注卡片、选中/进入备注卡片、Ctrl+Alt+N 热键、--quit 退出、单实例。

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::io::Read;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

type P = *mut c_void;
type HWND = P;
type HDC = P;

const WND_CLASS: &str = "ArkeNoteHintWnd";
const CTRL_TITLE: &str = "ArkeNoteHintControl";
const OVERLAY_TITLE: &str = "ArkeNoteHint";
const ARKE_EXE: &str = r"D:\Arke\arke.exe";
const REST_DELAY_MS: u128 = 220;
const NOTE_TTL_SECS: u64 = 1;
// 状态兜底轮询间隔 2.5s（代码中直接以毫秒比较）
const TOAST_SECS: u64 = 4;
const HOTKEY_SECS: u64 = 5;
const MAX_NOTE_CHARS: usize = 2000;

const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_DESTROY: u32 = 0x0002;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_NCHITTEST: u32 = 0x0084;
const WM_HOTKEY: u32 = 0x0312;
const WM_UI: u32 = 0x8001;

const SRCCOPY: u32 = 0x00CC0020;
const PS_SOLID: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
struct RECT { left: i32, top: i32, right: i32, bottom: i32 }

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct POINT { x: i32, y: i32 }

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct MSG { hwnd: P, message: u32, w_param: usize, l_param: isize, time: u32, pt: POINT, private: u32 }

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32, style: u32, lpfn_wndproc: usize,
    cb_cls_extra: i32, cb_wnd_extra: i32,
    h_instance: P, h_icon: P, h_cursor: P, hbr_background: P,
    lpsz_menu_name: *const u16, lpsz_class_name: *const u16, h_icon_sm: P,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct GUID { d1: u32, d2: u16, d3: u16, d4: [u8; 8] }

#[repr(C)]
#[derive(Clone, Copy)]
struct VARIANT { vt: u16, r1: u16, r2: u16, r3: u16, val: u64 }

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn WindowFromPoint(pt: POINT) -> HWND;
    fn GetAncestor(hwnd: HWND, flags: u32) -> HWND;
    fn GetForegroundWindow() -> HWND;
    fn GetClassNameW(hwnd: HWND, buf: *mut u16, n: i32) -> i32;
    fn IsIconic(hwnd: HWND) -> i32;
    fn GetCursorPos(pt: *mut POINT) -> i32;
    fn GetSystemMetrics(idx: i32) -> i32;
    fn GetDC(hwnd: HWND) -> HDC;
    fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    fn BeginPaint(hwnd: HWND, ps: *mut c_void) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const c_void) -> i32;
    fn DrawTextW(hdc: HDC, text: *const u16, count: i32, rc: *mut RECT, flags: u32) -> i32;
    fn CreateWindowExW(ex_style: u32, cls: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: P, inst: P, param: P) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn SetWindowRgn(hwnd: HWND, rgn: P, redraw: i32) -> i32;
    fn FindWindowW(cls: *const u16, name: *const u16) -> HWND;
    fn PostMessageW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> i32;
    fn DestroyWindow(hwnd: HWND) -> i32;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn DispatchMessageW(msg: *const MSG) -> isize;
    fn PostQuitMessage(code: i32) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn GetWindowRect(hwnd: HWND, rc: *mut RECT) -> i32;
    fn InvalidateRect(hwnd: HWND, rc: *const RECT, erase: i32) -> i32;
    fn RegisterHotKey(hwnd: HWND, id: i32, mods: u32, vk: u32) -> i32;
    fn FillRect(hdc: HDC, rc: *const RECT, br: P) -> i32;
    fn GetAsyncKeyState(vk: i32) -> i16;
}

#[link(name = "gdi32", kind = "raw-dylib")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> P;
    fn CreatePen(style: i32, width: i32, color: u32) -> P;
    fn CreateFontW(h: i32, w: i32, esc: i32, ori: i32, weight: i32, it: u32, ul: u32, so: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, face: *const u16) -> P;
    fn SelectObject(hdc: HDC, obj: P) -> P;
    fn DeleteObject(obj: P) -> i32;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn RoundRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32, rw: i32, rh: i32) -> i32;
    fn CreateRoundRectRgn(l: i32, t: i32, r: i32, b: i32, rw: i32, rh: i32) -> P;
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> i32;
    fn CreateCompatibleBitmap(hdc: HDC, w: i32, h: i32) -> P;
    fn BitBlt(ddc: HDC, x: i32, y: i32, w: i32, h: i32, sdc: HDC, sx: i32, sy: i32, rop: u32) -> i32;
    fn GetDeviceCaps(hdc: HDC, idx: i32) -> i32;
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> P;
    fn GetLogicalDrives() -> u32;
    fn CreateMutexW(sa: P, initial_owner: i32, name: *const u16) -> P;
    fn GetLastError() -> u32;
    fn CloseHandle(h: P) -> i32;
    fn WaitForSingleObject(h: P, ms: u32) -> u32;
    fn MultiByteToWideChar(cp: u32, flags: u32, src: *const u8, len: i32, dst: *mut u16, dlen: i32) -> i32;
}

#[link(name = "ole32", kind = "raw-dylib")]
extern "system" {
    fn CoInitializeEx(pv: P, coinit: u32) -> i32;
    fn CoCreateInstance(clsid: *const GUID, outer: P, ctx: u32, riid: *const GUID, ppv: *mut P) -> i32;
}

#[link(name = "oleaut32", kind = "raw-dylib")]
extern "system" {
    fn SysFreeString(b: *mut u16);
}

#[link(name = "winmm", kind = "raw-dylib")]
extern "system" {
    fn timeBeginPeriod(period: u32) -> u32;
    fn timeEndPeriod(period: u32) -> u32;
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
fn rgb(r: u32, g: u32, b: u32) -> u32 { r | (g << 8) | (b << 16) }

static CONTROL_HWND: AtomicIsize = AtomicIsize::new(0);
static OVERLAY_HWND: AtomicIsize = AtomicIsize::new(0);
static SCALE_BITS: AtomicU32 = AtomicU32::new(1.0f32.to_bits());
static HOTKEY_FLAG: AtomicBool = AtomicBool::new(false);
static WANT_GEN: AtomicU64 = AtomicU64::new(0);

fn scale() -> f32 { f32::from_bits(SCALE_BITS.load(Ordering::Relaxed)) }

fn request_state() { WANT_GEN.fetch_add(1, Ordering::Relaxed); }

// ---------------- UI 消息队列（工作线程 -> 主 UI 线程） ----------------
enum UiJob {
    Tip(String, i32, i32),
    Toast(String, usize),
    Hide(Option<&'static str>),
}

static UI_TX: OnceLock<mpsc::Sender<UiJob>> = OnceLock::new();
static UI_RX: OnceLock<Mutex<mpsc::Receiver<UiJob>>> = OnceLock::new();

fn post_ui(job: UiJob) {
    if let Some(tx) = UI_TX.get() {
        let _ = tx.send(job);
        let h = CONTROL_HWND.load(Ordering::SeqCst) as HWND;
        if !h.is_null() {
            unsafe { PostMessageW(h, WM_UI, 0, 0); }
        }
    }
}

fn req_hide(mode: Option<&'static str>) { post_ui(UiJob::Hide(mode)); }

// ---------------- 极简 JSON 解析（零 crate） ----------------
#[derive(Debug, Clone)]
enum Json {
    Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, k: &str) -> Option<&Json> {
        if let Json::Obj(pairs) = self { pairs.iter().find(|(kk, _)| kk == k).map(|(_, v)| v) } else { None }
    }
    fn as_str(&self) -> Option<&str> { if let Json::Str(s) = self { Some(s) } else { None } }
    fn as_arr(&self) -> Option<&[Json]> { if let Json::Arr(a) = self { Some(a) } else { None } }
    fn as_bool(&self) -> bool { matches!(self, Json::Bool(true)) }
    fn as_usize(&self) -> Option<usize> {
        match self {
            Json::Num(n) => Some(*n as usize),
            Json::Str(s) => {
                let t = s.trim();
                if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                    usize::from_str_radix(hex, 16).ok()
                } else { t.parse().ok() }
            }
            _ => None,
        }
    }
}

struct JParser<'a> { b: &'a [u8], i: usize }

impl<'a> JParser<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn val(&mut self) -> Option<Json> {
        self.ws();
        if self.i >= self.b.len() { return None; }
        match self.b[self.i] {
            b'"' => self.string().map(Json::Str),
            b'{' => self.obj(),
            b'[' => self.arr(),
            b't' => { if self.b[self.i..].starts_with(b"true") { self.i += 4; Some(Json::Bool(true)) } else { None } }
            b'f' => { if self.b[self.i..].starts_with(b"false") { self.i += 5; Some(Json::Bool(false)) } else { None } }
            b'n' => { if self.b[self.i..].starts_with(b"null") { self.i += 4; Some(Json::Null) } else { None } }
            _ => self.num(),
        }
    }
    fn string(&mut self) -> Option<String> {
        if self.b.get(self.i) != Some(&b'"') { return None; }
        self.i += 1;
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            match c {
                b'"' => return Some(out),
                b'\\' => {
                    let e = *self.b.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'), b'f' => out.push('\u{c}'), b'n' => out.push('\n'),
                        b'r' => out.push('\r'), b't' => out.push('\t'),
                        b'u' => {
                            if self.i + 4 > self.b.len() { return None; }
                            let hex = std::str::from_utf8(&self.b[self.i..self.i + 4]).ok()?;
                            let code = u32::from_str_radix(hex, 16).ok()?;
                            self.i += 4;
                            out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                        }
                        _ => return None,
                    }
                }
                _ => {
                    // 回退到 UTF-8 字符边界解码多字节字符
                    let start = self.i - 1;
                    let mut end = self.i;
                    while end < self.b.len() && (self.b[end] & 0xC0) == 0x80 { end += 1; }
                    if end > self.i { out.push_str(&String::from_utf8_lossy(&self.b[start..end])); self.i = end; }
                    else { out.push(c as char); }
                }
            }
        }
        None
    }
    fn num(&mut self) -> Option<Json> {
        let start = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
        if start == self.i { return None; }
        std::str::from_utf8(&self.b[start..self.i]).ok()?.parse().ok().map(Json::Num)
    }
    fn arr(&mut self) -> Option<Json> {
        self.i += 1;
        let mut v = Vec::new();
        loop {
            self.ws();
            if self.b.get(self.i) == Some(&b']') { self.i += 1; return Some(Json::Arr(v)); }
            v.push(self.val()?);
            self.ws();
            if self.b.get(self.i) == Some(&b',') { self.i += 1; continue; }
            if self.b.get(self.i) == Some(&b']') { self.i += 1; return Some(Json::Arr(v)); }
            return None;
        }
    }
    fn obj(&mut self) -> Option<Json> {
        self.i += 1;
        let mut v = Vec::new();
        loop {
            self.ws();
            if self.b.get(self.i) == Some(&b'}') { self.i += 1; return Some(Json::Obj(v)); }
            let k = self.string()?;
            self.ws();
            if self.b.get(self.i) != Some(&b':') { return None; }
            self.i += 1;
            let val = self.val()?;
            v.push((k, val));
            self.ws();
            if self.b.get(self.i) == Some(&b',') { self.i += 1; continue; }
            if self.b.get(self.i) == Some(&b'}') { self.i += 1; return Some(Json::Obj(v)); }
            return None;
        }
    }
}

fn parse_json(bytes: &[u8]) -> Option<Json> {
    let mut p = JParser { b: bytes, i: 0 };
    p.val()
}

// ---------------- Arke 状态（集成 API） ----------------
#[derive(Clone, Default)]
struct WinState { paths: Vec<String>, selection: Vec<String>, active: Option<String> }

struct SharedState { info: HashMap<usize, WinState>, active_hwnd: usize, seq: u64, last_ok: Instant }
static STATE_SHARED: OnceLock<Mutex<SharedState>> = OnceLock::new();

fn shared_state() -> &'static Mutex<SharedState> {
    STATE_SHARED.get_or_init(|| Mutex::new(SharedState { info: HashMap::new(), active_hwnd: 0, seq: 0, last_ok: Instant::now() }))
}

fn state_snapshot() -> (HashMap<usize, WinState>, usize, u64) {
    let s = shared_state().lock().unwrap_or_else(|e| e.into_inner());
    (s.info.clone(), s.active_hwnd, s.seq)
}

fn get_paths(hwnd: usize) -> Vec<String> {
    let s = shared_state().lock().unwrap_or_else(|e| e.into_inner());
    s.info.get(&hwnd).map(|w| w.paths.clone()).unwrap_or_default()
}

fn has_paths(hwnd: usize) -> bool {
    let s = shared_state().lock().unwrap_or_else(|e| e.into_inner());
    s.info.get(&hwnd).map(|w| !w.paths.is_empty()).unwrap_or(false)
}

fn state_seq_now() -> u64 {
    shared_state().lock().unwrap_or_else(|e| e.into_inner()).seq
}

fn state_age_secs() -> f64 {
    let s = shared_state().lock().unwrap_or_else(|e| e.into_inner());
    s.last_ok.elapsed().as_secs_f64()
}

fn query_state() -> Option<HashMap<usize, WinState>> {
    let mut child = Command::new(ARKE_EXE)
        .args(["--api", "{\"v\":1,\"cmd\":\"state\"}"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .creation_flags(0x0800_0000)
        .spawn().ok()?;
    let handle = child.as_raw_handle() as P;
    // 等待子进程退出，最多 2.5s；超时强制结束防挂死
    let wr = unsafe { WaitForSingleObject(handle, 2500) };
    if wr != 0 {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
    let mut buf = Vec::new();
    if let Some(mut so) = child.stdout.take() { let _ = so.read_to_end(&mut buf); }
    let status = child.wait().ok()?;
    if !status.success() { return None; }
    let root = parse_json(&buf)?;
    let mut out: HashMap<usize, WinState> = HashMap::new();
    let mut act_hwnd = 0usize;
    if let Some(wins) = root.get("windows").and_then(|j| j.as_arr()) {
        for w in wins {
            let hwnd = w.get("hwnd").and_then(|h| h.as_usize()).unwrap_or(0);
            if hwnd == 0 { continue; }
            let mut pane_paths: Vec<(i32, String)> = Vec::new();
            let mut selection: Vec<String> = Vec::new();
            let mut active_path: Option<String> = None;
            if let Some(tabs) = w.get("tabs").and_then(|t| t.as_arr()) {
                for tab in tabs {
                    if !tab.get("active").map(|a| a.as_bool()).unwrap_or(false) { continue; }
                    if let Some(panes) = tab.get("panes").and_then(|p| p.as_arr()) {
                        for pane in panes {
                            let is_act = pane.get("active").map(|a| a.as_bool()).unwrap_or(false);
                            if let Some(loc) = pane.get("location") {
                                if loc.get("kind").and_then(|k| k.as_str()) == Some("folder") {
                                    if let Some(p) = loc.get("path").and_then(|s| s.as_str()) {
                                        pane_paths.push((if is_act { 1 } else { 0 }, p.to_string()));
                                        if is_act { active_path = Some(p.to_string()); }
                                    }
                                }
                            }
                            if is_act {
                                if let Some(sel) = pane.get("selection").and_then(|s| s.as_arr()) {
                                    selection = sel.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
                                }
                            }
                        }
                    }
                }
            }
            pane_paths.sort_by_key(|(act, _)| -*act);
            if w.get("active").map(|a| a.as_bool()).unwrap_or(false) { act_hwnd = hwnd; }
            out.insert(hwnd, WinState { paths: pane_paths.into_iter().map(|(_, p)| p).collect(), selection, active: active_path });
        }
    }
    let mut s = shared_state().lock().unwrap_or_else(|e| e.into_inner());
    s.info = out.clone();
    if act_hwnd != 0 { s.active_hwnd = act_hwnd; }
    s.seq += 1;
    s.last_ok = Instant::now();
    Some(out)
}

fn class_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), 64) };
    if n <= 0 { String::new() } else { String::from_utf16_lossy(&buf[..n as usize]) }
}

fn foreground_arke_hwnd() -> Option<HWND> {
    let fg = unsafe { GetForegroundWindow() };
    if fg.is_null() { return None; }
    if class_of(fg) == "ArkeWindow" && unsafe { IsIconic(fg) } == 0 { Some(fg) } else { None }
}

fn state_poller() {
    let mut last = Instant::now() - Duration::from_secs(60);
    let mut last_gen = WANT_GEN.load(Ordering::Relaxed);
    loop {
        let now = Instant::now();
        let gen = WANT_GEN.load(Ordering::Relaxed);
        let warm = now.duration_since(last).as_millis() >= 2500 && foreground_arke_hwnd().is_some();
        if gen != last_gen || warm {
            last_gen = gen;
            let _ = query_state();
            last = Instant::now();
        }
        thread::sleep(Duration::from_millis(80));
    }
}

// ---------------- 备注读取 ----------------
type NoteEntry = (Instant, Option<(u64, u64)>, Option<String>);
static NOTE_CACHE: OnceLock<Mutex<HashMap<String, NoteEntry>>> = OnceLock::new();

fn parse_note(text: &str) -> Option<String> {
    let mut in_sec = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_sec = line[1..line.len() - 1].trim().eq_ignore_ascii_case(".shellclassinfo");
            continue;
        }
        if !in_sec || line.starts_with(';') { continue; }
        if let Some(eq) = line.find('=') {
            if line[..eq].trim().eq_ignore_ascii_case("infotip") {
                let note = line[eq + 1..].split_whitespace().collect::<Vec<_>>().join(" ");
                if note.is_empty() || note.starts_with('@') { return None; }
                return Some(note);
            }
        }
    }
    None
}

fn decode_ini(b: &[u8]) -> String {
    if b.len() >= 2 && b[0] == 0xFF && b[1] == 0xFE {
        let u: Vec<u16> = b[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&u);
    }
    if b.len() >= 2 && b[0] == 0xFE && b[1] == 0xFF {
        let u: Vec<u16> = b[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&u);
    }
    if b.len() >= 3 && b.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(&b[3..]).into_owned();
    }
    if let Ok(s) = std::str::from_utf8(b) { return s.to_string(); }
    // GBK (CP936) 兜底，调用系统 MultiByteToWideChar
    unsafe {
        let n = MultiByteToWideChar(936, 0, b.as_ptr(), b.len() as i32, ptr::null_mut(), 0);
        if n > 0 {
            let mut buf = vec![0u16; n as usize];
            let m = MultiByteToWideChar(936, 0, b.as_ptr(), b.len() as i32, buf.as_mut_ptr(), n);
            if m > 0 { return String::from_utf16_lossy(&buf[..m as usize]); }
        }
    }
    String::from_utf8_lossy(b).into_owned()
}

fn folder_note(folder: &str) -> Option<String> {
    if folder.is_empty() { return None; }
    let ini = format!("{}\\desktop.ini", folder.trim_end_matches('\\'));
    let now = Instant::now();
    let cache = NOTE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    {
        let c = cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ent) = c.get(folder) {
            if ent.0.elapsed().as_secs() < NOTE_TTL_SECS {
                return ent.2.clone();
            }
        }
    }
    let meta = std::fs::metadata(&ini).ok();
    let stamp: Option<(u64, u64)> = match &meta {
        Some(m) if m.is_file() => {
            let mt = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_nanos() as u64).unwrap_or(0);
            Some((mt, m.len()))
        }
        _ => None,
    };
    if stamp.is_some() {
        let c = cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ent) = c.get(folder) {
            if ent.1 == stamp { return ent.2.clone(); }
        }
    }
    let mut note: Option<String> = None;
    if let Some((_, sz)) = stamp {
        if sz <= 65536 {
            if let Ok(bytes) = std::fs::read(&ini) {
                note = parse_note(&decode_ini(&bytes));
            }
        }
    }
    let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
    if c.len() > 2048 { c.clear(); }
    c.insert(folder.to_string(), (now, stamp, note.clone()));
    note
}

// ---------------- 列表路径解析（目录 mtime 缓存 O(1) 精确匹配） ----------------
static DIR_CACHE: OnceLock<Mutex<HashMap<String, (u64, std::sync::Arc<HashMap<String, String>>)>>> = OnceLock::new();
static RESOLVE_CACHE: OnceLock<Mutex<HashMap<(Vec<String>, String), (Instant, Option<String>)>>> = OnceLock::new();

fn dir_entries_map(base: &str) -> std::sync::Arc<HashMap<String, String>> {
    let stamp = std::fs::metadata(base).ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as u64).unwrap_or(0);
    let cache = DIR_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    {
        let c = cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((st, mp)) = c.get(base) {
            if *st == stamp { return mp.clone(); }
        }
    }
    let mut mp = HashMap::new();
    if let Ok(rd) = std::fs::read_dir(base) {
        for ent in rd.flatten() {
            let is_dir = ent.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if !is_dir { continue; }
            let name = ent.file_name().to_string_lossy().into_owned();
            let path = ent.path().to_string_lossy().into_owned();
            mp.insert(name, path);
        }
    }
    let arc = std::sync::Arc::new(mp);
    let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
    if c.len() > 128 { c.clear(); }
    c.insert(base.to_string(), (stamp, arc.clone()));
    arc
}

fn candidates(label: &str) -> Vec<&str> {
    let mut out = vec![label];
    for sep in [", ", "，", " (", "（"] {
        if let Some(i) = label.find(sep) {
            if i > 0 { out.push(&label[..i]); }
        }
    }
    out
}

fn resolve_folder(name: &str, hwnd: usize) -> Option<String> {
    if name.is_empty() { return None; }
    let paths = get_paths(hwnd);
    if paths.is_empty() { return None; }
    let key = (paths.clone(), name.to_string());
    let cache = RESOLVE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    {
        let c = cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((t, r)) = c.get(&key) {
            let ttl = if r.is_some() { Duration::from_secs(5) } else { Duration::from_millis(120) };
            if t.elapsed() < ttl { return r.clone(); }
        }
    }
    let mut result: Option<String> = None;
    let cands = candidates(name);
    for base in &paths {
        let mp = dir_entries_map(base);
        if mp.is_empty() { continue; }
        for c in &cands {
            if let Some(p) = mp.get(*c) { result = Some(p.clone()); break; }
        }
        if result.is_some() { break; }
        let mut best_len = 0usize;
        for (nm, p) in mp.iter() {
            if nm.len() <= best_len { continue; }
            for c in &cands {
                if let Some(rest) = c.strip_prefix(nm.as_str()) {
                    if rest.starts_with(',') || rest.starts_with('，') || rest.starts_with(" (") || rest.starts_with("（") || rest.starts_with(' ') {
                        best_len = nm.len();
                        result = Some(p.clone());
                        break;
                    }
                }
            }
        }
        if result.is_some() { break; }
        for pat in ["…", "..."] {
            if let Some(idx) = name.find(pat) {
                if idx >= 3 {
                    let pref = &name[..idx];
                    let mut found: Option<&String> = None;
                    let mut cnt = 0;
                    for (nm, p) in mp.iter() {
                        if nm.starts_with(pref) { cnt += 1; found = Some(p); }
                    }
                    if cnt == 1 { result = found.cloned(); }
                }
            }
        }
        if result.is_some() { break; }
    }
    let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
    if c.len() > 512 { c.clear(); }
    c.insert(key, (Instant::now(), result.clone()));
    result
}

// ---------------- 侧边栏路径解析 ----------------
fn known_localized(b: &str) -> &'static [&'static str] {
    match b {
        "desktop" => &["桌面"], "downloads" => &["下载"], "documents" => &["文档"],
        "pictures" => &["图片"], "music" => &["音乐"], "videos" => &["视频"],
        "favorites" => &["收藏夹"], "links" => &["链接"],
        "saved games" | "savedgames" => &["保存的游戏"], "contacts" => &["联系人"],
        "searches" => &["搜索"], "3d objects" => &["3D 对象"],
        _ => &[],
    }
}

struct SideCache { stamp: Option<(u64, u64)>, map: HashMap<String, String>, last_check: Instant }
static SIDE_CACHE: OnceLock<Mutex<SideCache>> = OnceLock::new();

fn side_map() -> HashMap<String, String> {
    let p = format!("{}\\Arke\\settings.json", std::env::var("APPDATA").unwrap_or_default());
    let cache = SIDE_CACHE.get_or_init(|| Mutex::new(SideCache { stamp: None, map: HashMap::new(), last_check: Instant::now() - Duration::from_secs(60) }));
    {
        let c = cache.lock().unwrap_or_else(|e| e.into_inner());
        if !c.map.is_empty() && c.last_check.elapsed().as_secs() < 2 {
            return c.map.clone();
        }
    }
    let meta = std::fs::metadata(&p).ok();
    let stamp = meta.as_ref().map(|m| (m.len(), m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_nanos() as u64).unwrap_or(0)));
    {
        let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
        if !c.map.is_empty() && c.stamp == stamp {
            c.last_check = Instant::now();
            return c.map.clone();
        }
    }
    load_side_map(&p, stamp)
}

fn add_side(m: &mut HashMap<String, String>, label: &str, path: &str) {
    if !label.is_empty() && !path.is_empty() { m.entry(label.to_string()).or_insert_with(|| path.to_string()); }
}

fn load_side_map(p: &str, stamp: Option<(u64, u64)>) -> HashMap<String, String> {
    let text = std::fs::read(p).ok().map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let root = parse_json(text.as_bytes()).unwrap_or(Json::Null);
    let mut m: HashMap<String, String> = HashMap::new();
    let add_place = |m: &mut HashMap<String, String>, path: &str, custom: Option<&str>| {
        let trimmed = path.trim_end_matches(|c| c == '\\' || c == '/');
        let bname = trimmed.rsplit(|c| c == '\\' || c == '/').next().unwrap_or("");
        if let Some(cn) = custom { if !cn.is_empty() { m.entry(cn.to_string()).or_insert_with(|| path.to_string()); } }
        if !bname.is_empty() { m.entry(bname.to_string()).or_insert_with(|| path.to_string()); }
        else if path.len() >= 2 {
            let dl = &path[..2];
            m.entry(format!("本地磁盘 ({})", dl)).or_insert_with(|| path.to_string());
            m.entry(format!("Local Disk ({})", dl)).or_insert_with(|| path.to_string());
            m.entry(dl.to_string()).or_insert_with(|| path.to_string());
        }
    };
    let names = root.get("favorite_names");
    let pnames = root.get("place_names");
    if let Some(arr) = root.get("pinned").and_then(|a| a.as_arr()) {
        for v in arr {
            if let Some(s) = v.as_str() {
                let custom = names.and_then(|o| o.get(s)).and_then(|j| j.as_str())
                    .or_else(|| pnames.and_then(|o| o.get(s)).and_then(|j| j.as_str()));
                add_place(&mut m, s, custom);
            }
        }
    }
    if let Some(arr) = root.get("quick_access_seen").and_then(|a| a.as_arr()) {
        for v in arr {
            if let Some(s) = v.as_str() {
                let trimmed = s.trim_end_matches(|c| c == '\\' || c == '/');
                let bname = trimmed.rsplit(|c| c == '\\' || c == '/').next().unwrap_or("").to_ascii_lowercase();
                for lbl in known_localized(&bname) { add_side(&mut m, lbl, s); }
                add_place(&mut m, s, None);
            }
        }
    }
    if let Ok(prof) = std::env::var("USERPROFILE") {
        let trimmed = prof.trim_end_matches(|c| c == '\\' || c == '/');
        let bname = trimmed.rsplit(|c| c == '\\' || c == '/').next().unwrap_or("");
        add_side(&mut m, bname, &prof);
    }
    let mask = unsafe { GetLogicalDrives() };
    for i in 0..26u32 {
        if mask & (1 << i) != 0 {
            let l = (b'A' + i as u8) as char;
            m.entry(format!("本地磁盘 ({}:)", l)).or_insert_with(|| format!("{}:\\", l));
            m.entry(format!("Local Disk ({}:)", l)).or_insert_with(|| format!("{}:\\", l));
            m.entry(format!("{}:", l)).or_insert_with(|| format!("{}:\\", l));
        }
    }
    let out = m.clone();
    let cache = SIDE_CACHE.get().unwrap();
    let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
    c.stamp = stamp; c.map = out.clone(); c.last_check = Instant::now();
    out
}

fn label_to_root(label: &str) -> Option<String> {
    let s = label.trim();
    if s.is_empty() { return None; }
    if let Some(p) = side_map().get(s) { return Some(p.clone()); }
    let b = s.as_bytes();
    // 形如 xxx (D:) 的盘符标签（含自定义卷标）
    for (i, &ch) in b.iter().enumerate() {
        if ch == b'(' && i + 4 == b.len() && b[i + 1].is_ascii_alphabetic() && b[i + 2] == b':' && b[i + 3] == b')' {
            return Some(format!("{}:\\", (b[i + 1] as char).to_ascii_uppercase()));
        }
    }
    if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        return Some(format!("{}:\\", (b[0] as char).to_ascii_uppercase()));
    }
    if b.len() == 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\' {
        return Some(format!("{}:\\", (b[0] as char).to_ascii_uppercase()));
    }
    None
}

fn resolve_sidebar(names: &[String]) -> Option<String> {
    let mut path: Option<String> = None;
    for n in names {
        let label = n.trim();
        if label.is_empty() { continue; }
        if path.is_none() {
            if let Some(root) = label_to_root(label) { path = Some(root); }
        } else if let Some(ref mut p) = path {
            if !p.ends_with('\\') { p.push('\\'); }
            p.push_str(label);
        }
    }
    path
}

// ---------------- 置顶卡片窗口（双缓冲，仅主线程操作） ----------------
struct OvState { text: String, visible: bool, w: i32, h: i32, pad_x: i32, pad_y: i32, mode: &'static str }
thread_local! {
    static OV: RefCell<OvState> = RefCell::new(OvState { text: String::new(), visible: false, w: 10, h: 10, pad_x: 12, pad_y: 8, mode: "" });
}

struct GdiCache { memdc: HDC, membm: P, w: i32, h: i32, font: P, brush: P, pen: P, rgn_w: i32, rgn_h: i32 }
thread_local! {
    static GDI: RefCell<GdiCache> = RefCell::new(GdiCache { memdc: ptr::null_mut(), membm: ptr::null_mut(), w: 0, h: 0, font: ptr::null_mut(), brush: ptr::null_mut(), pen: ptr::null_mut(), rgn_w: 0, rgn_h: 0 });
}

fn make_font(px: f32) -> P {
    let face = wide("Microsoft YaHei UI");
    unsafe { CreateFontW(-((px).round() as i32), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr()) }
}

fn shared_font() -> P {
    GDI.with(|g| {
        let mut r = g.borrow_mut();
        if r.font.is_null() { r.font = make_font(13.5 * scale()); }
        r.font
    })
}

fn measure_tip(text: &str) -> (i32, i32, i32, i32) {
    let s = scale();
    let pad_x = (12.0 * s).round() as i32;
    let pad_y = (8.0 * s).round() as i32;
    let max_w = (360.0 * s).round() as i32;
    let hdc_screen = unsafe { GetDC(ptr::null_mut()) };
    let hdc = unsafe { CreateCompatibleDC(hdc_screen) };
    let font = shared_font();
    let old = unsafe { SelectObject(hdc, font) };
    let mut rc = RECT { left: 0, top: 0, right: max_w, bottom: 0 };
    let wtext = wide(text);
    unsafe { DrawTextW(hdc, wtext.as_ptr(), -1, &mut rc, 0x0400 | 0x0010 | 0x0800); }
    unsafe { SelectObject(hdc, old); DeleteDC(hdc); ReleaseDC(ptr::null_mut(), hdc_screen); }
    ((rc.right - rc.left).max(1) + pad_x * 2, (rc.bottom - rc.top).max(1) + pad_y * 2, pad_x, pad_y)
}

fn draw_card(hdc: HDC) {
    let (text, w, h, pad_x, pad_y) = OV.with(|o| {
        let o = o.borrow();
        (o.text.clone(), o.w, o.h, o.pad_x, o.pad_y)
    });
    if w <= 0 || h <= 0 { return; }
    let s = scale();
    let (memdc, brush, pen, font) = GDI.with(|g| {
        let mut r = g.borrow_mut();
        if r.memdc.is_null() { r.memdc = unsafe { CreateCompatibleDC(hdc) }; }
        if r.membm.is_null() || r.w != w || r.h != h {
            let nbm = unsafe { CreateCompatibleBitmap(hdc, w, h) };
            unsafe { SelectObject(r.memdc, nbm); }
            if !r.membm.is_null() { unsafe { DeleteObject(r.membm); } }
            r.membm = nbm; r.w = w; r.h = h;
        }
        if r.brush.is_null() { r.brush = unsafe { CreateSolidBrush(rgb(255, 255, 255)) }; }
        if r.pen.is_null() { r.pen = unsafe { CreatePen(PS_SOLID, (1.0 * s).round().max(1.0) as i32, rgb(0xC9, 0xD1, 0xDD)) }; }
        (r.memdc, r.brush, r.pen, r.font)
    });
    let font = if font.is_null() { shared_font() } else { font };
    let full = RECT { left: 0, top: 0, right: w, bottom: h };
    unsafe { FillRect(memdc, &full, brush); }
    let ob = unsafe { SelectObject(memdc, brush) };
    let op = unsafe { SelectObject(memdc, pen) };
    let rad = (8.0 * s).round() as i32;
    unsafe { RoundRect(memdc, 0, 0, w, h, rad * 2, rad * 2); }
    unsafe { SelectObject(memdc, ob); SelectObject(memdc, op); }
    let of = unsafe { SelectObject(memdc, font) };
    unsafe { SetBkMode(memdc, 1); SetTextColor(memdc, rgb(0x1F, 0x23, 0x29)); }
    let mut rc = RECT { left: pad_x, top: pad_y, right: w - pad_x, bottom: h - pad_y };
    let wt = wide(&text);
    unsafe { DrawTextW(memdc, wt.as_ptr(), -1, &mut rc, 0x0010 | 0x0800); }
    unsafe { SelectObject(memdc, of); }
    unsafe { BitBlt(hdc, 0, 0, w, h, memdc, 0, 0, SRCCOPY); }
}

fn cleanup_gdi() {
    GDI.with(|g| {
        let mut r = g.borrow_mut();
        unsafe {
            if !r.membm.is_null() { DeleteObject(r.membm); r.membm = ptr::null_mut(); }
            if !r.memdc.is_null() { DeleteDC(r.memdc); r.memdc = ptr::null_mut(); }
            if !r.font.is_null() { DeleteObject(r.font); r.font = ptr::null_mut(); }
            if !r.brush.is_null() { DeleteObject(r.brush); r.brush = ptr::null_mut(); }
            if !r.pen.is_null() { DeleteObject(r.pen); r.pen = ptr::null_mut(); }
        }
        r.rgn_w = 0; r.rgn_h = 0;
    });
}

fn place_card(text: &str, size: (i32, i32, i32, i32), left: i32, top: i32, mode: &'static str) {
    let (mut left, mut top, w, h) = (left, top, size.0, size.1);
    let s = scale();
    let sw = unsafe { GetSystemMetrics(0) };
    let sh = unsafe { GetSystemMetrics(1) };
    if left + w > sw - 8 { left = sw - 8 - w; }
    if top + h > sh - 8 { top = sh - 8 - h; }
    if left < 8 { left = 8; }
    if top < 8 { top = 8; }
    OV.with(|o| {
        let mut r = o.borrow_mut();
        r.text = text.to_string(); r.w = w; r.h = h;
        r.pad_x = size.2; r.pad_y = size.3; r.mode = mode;
    });
    let ov = OVERLAY_HWND.load(Ordering::SeqCst) as HWND;
    let need_rgn = GDI.with(|g| {
        let mut r = g.borrow_mut();
        if r.rgn_w != w || r.rgn_h != h { r.rgn_w = w; r.rgn_h = h; true } else { false }
    });
    unsafe {
        if need_rgn {
            let hrgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, (16.0 * s).round() as i32, (16.0 * s).round() as i32);
            SetWindowRgn(ov, hrgn, 1); // 系统接管 hrgn 所有权
        }
        SetWindowPos(ov, (-1isize) as HWND, left, top, w, h, 0x0010 | 0x0040);
    }
    let was_vis = OV.with(|o| o.borrow().visible);
    if !was_vis {
        unsafe { ShowWindow(ov, 4); } // SW_SHOWNOACTIVATE
        OV.with(|o| o.borrow_mut().visible = true);
    } else {
        unsafe { InvalidateRect(ov, ptr::null(), 0); }
    }
}

fn show_tip(text: &str, cx: i32, cy: i32) {
    let s = scale();
    let size = measure_tip(text);
    let mut left = cx + (16.0 * s).round() as i32;
    let mut top = cy + (24.0 * s).round() as i32;
    if left + size.0 > unsafe { GetSystemMetrics(0) } - 8 { left = cx - size.0 - (10.0 * s).round() as i32; }
    if top + size.1 > unsafe { GetSystemMetrics(1) } - 8 { top = cy - size.1 - (12.0 * s).round() as i32; }
    place_card(text, size, left, top, "hover");
}

fn show_toast(text: &str, hwnd: HWND) {
    let s = scale();
    let size = measure_tip(text);
    let mut left = unsafe { GetSystemMetrics(0) } - size.0 - (36.0 * s).round() as i32;
    let mut top = unsafe { GetSystemMetrics(1) } - size.1 - (96.0 * s).round() as i32;
    if !hwnd.is_null() {
        let mut rc = RECT::default();
        if unsafe { GetWindowRect(hwnd, &mut rc) } != 0 {
            left = rc.right - size.0 - (26.0 * s).round() as i32;
            top = rc.bottom - size.1 - (72.0 * s).round() as i32;
            if left < rc.left + 12 { left = rc.left + 12; }
            if top < rc.top + 12 { top = rc.top + 12; }
        }
    }
    place_card(text, size, left, top, "toast");
}

fn hide_card(mode: Option<&str>) {
    let (vis, cur_mode) = OV.with(|o| { let r = o.borrow(); (r.visible, r.mode) });
    if !vis { return; }
    if let Some(m) = mode { if cur_mode != m { return; } }
    let ov = OVERLAY_HWND.load(Ordering::SeqCst) as HWND;
    unsafe { ShowWindow(ov, 0); }
    OV.with(|o| { let mut r = o.borrow_mut(); r.visible = false; r.mode = ""; });
}

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: usize, _lp: isize) -> isize {
    unsafe {
        match msg {
            WM_UI => {
                if let Some(rx) = UI_RX.get() {
                    loop {
                        let job = { rx.lock().unwrap_or_else(|e| e.into_inner()).try_recv() };
                        match job {
                            Ok(UiJob::Tip(t, x, y)) => show_tip(&t, x, y),
                            Ok(UiJob::Toast(t, h)) => show_toast(&t, h as HWND),
                            Ok(UiJob::Hide(m)) => hide_card(m),
                            Err(_) => break,
                        }
                    }
                }
                0
            }
            WM_PAINT => {
                let mut ps = [0u8; 80];
                let hdc = BeginPaint(hwnd, ps.as_mut_ptr() as *mut c_void);
                let (ov_now, vis) = { let ov_h = OVERLAY_HWND.load(Ordering::SeqCst); (ov_h == hwnd as isize, OV.with(|o| o.borrow().visible)) };
                if ov_now && vis { draw_card(hdc); }
                EndPaint(hwnd, ps.as_ptr() as *const c_void);
                0
            }
            WM_NCHITTEST => -1,
            WM_MOUSEACTIVATE => 3,
            WM_ERASEBKGND => 1,
            WM_HOTKEY => { HOTKEY_FLAG.store(true, Ordering::SeqCst); 0 }
            WM_CLOSE => { DestroyWindow(hwnd); 0 }
            WM_DESTROY => {
                if hwnd as isize == CONTROL_HWND.load(Ordering::SeqCst) {
                    cleanup_gdi();
                    PostQuitMessage(0);
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, _lp),
        }
    }
}

// ---------------- UIA 原生 COM（vtable 槽位经 comtypes 接口核对并原型实测） ----------------
struct Com(P);
impl Com { fn p(&self) -> P { self.0 } }
impl Drop for Com {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                let f: extern "system" fn(P) -> u32 = std::mem::transmute(*(*(self.0 as *const *const usize)).add(2));
                f(self.0);
            }
        }
    }
}

unsafe fn com_slot(obj: P, slot: usize) -> usize { *(*(obj as *const *const usize)).add(slot) }

fn bstr_to_string(b: *mut u16) -> String {
    if b.is_null() { return String::new(); }
    unsafe {
        let mut len = 0usize;
        while len < 8192 && *b.add(len) != 0 { len += 1; }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(b, len));
        SysFreeString(b);
        s
    }
}

fn cached_ct(el: P) -> i32 {
    let mut ct = 0i32;
    unsafe {
        let f: extern "system" fn(P, *mut i32) -> i32 = std::mem::transmute(com_slot(el, 53));
        f(el, &mut ct);
    }
    ct
}

fn cached_name(el: P) -> String {
    let mut b: *mut u16 = ptr::null_mut();
    unsafe {
        let f: extern "system" fn(P, *mut *mut u16) -> i32 = std::mem::transmute(com_slot(el, 55));
        if f(el, &mut b) >= 0 { return bstr_to_string(b); }
    }
    String::new()
}

fn cached_rect(el: P) -> RECT {
    let mut r = RECT::default();
    unsafe {
        let f: extern "system" fn(P, *mut RECT) -> i32 = std::mem::transmute(com_slot(el, 75));
        f(el, &mut r);
    }
    r
}

struct CachedItem { el: Com, kind: u8, label: String, names: Option<Vec<String>>, rect: RECT } // kind 1=list, 2=side

#[derive(Clone, PartialEq)]
struct HoverItem { kind: u8, hwnd: usize, names: Vec<String>, rect: RECT }
impl HoverItem { fn key(&self) -> (u8, usize, Vec<String>) { (self.kind, self.hwnd, self.names.clone()) } }

fn root_arke_at(x: i32, y: i32) -> Option<HWND> {
    let h = unsafe { WindowFromPoint(POINT { x, y }) };
    if h.is_null() { return None; }
    let root = unsafe { GetAncestor(h, 2) };
    if root.is_null() { return None; }
    if class_of(root) == "ArkeWindow" && unsafe { IsIconic(root) } == 0 { Some(root) } else { None }
}

fn format_note_lines(items: &[(String, String)]) -> String {
    if items.len() == 1 { return items[0].1.clone(); }
    let mut lines: Vec<String> = items.iter().take(6).map(|(n, t)| format!("{}：{}", n, t)).collect();
    if items.len() > 6 { lines.push(format!("…… 另有 {} 个", items.len() - 6)); }
    lines.join("\n")
}

fn basename_of(p: &str) -> String {
    let t = p.trim_end_matches(|c| c == '\\' || c == '/');
    t.rsplit(|c| c == '\\' || c == '/').next().unwrap_or(t).to_string()
}

fn hover_worker() {
    unsafe { CoInitializeEx(ptr::null_mut(), 2); }
    let clsid = GUID { d1: 0xff48dba4, d2: 0x60ef, d3: 0x4201, d4: [0xaa, 0x87, 0x54, 0x10, 0x3e, 0xef, 0x59, 0x4e] };
    let iid_uia = GUID { d1: 0x30cbe57d, d2: 0xd9d0, d3: 0x452a, d4: [0xab, 0x13, 0x7a, 0xc5, 0xac, 0x48, 0x25, 0xee] };
    let mut uia: P = ptr::null_mut();
    unsafe { CoCreateInstance(&clsid, ptr::null_mut(), 1, &iid_uia, &mut uia); }
    if uia.is_null() { return; }

    // CacheRequest: ControlType(30003) + Name(30005) + BoundingRectangle(30001)
    let mut cr_raw: P = ptr::null_mut();
    unsafe {
        let f: extern "system" fn(P, *mut P) -> i32 = std::mem::transmute(com_slot(uia, 20));
        f(uia, &mut cr_raw);
    }
    if cr_raw.is_null() { return; }
    let cr = Com(cr_raw);
    for pid in [30003i32, 30005, 30001] {
        unsafe { let f: extern "system" fn(P, i32) -> i32 = std::mem::transmute(com_slot(cr.p(), 3)); f(cr.p(), pid); }
    }
    let mk_cond = |ctid: i32| -> Option<Com> {
        let v = VARIANT { vt: 3, r1: 0, r2: 0, r3: 0, val: ctid as u64 };
        let mut c: P = ptr::null_mut();
        unsafe {
            let f: extern "system" fn(P, i32, VARIANT, *mut P) -> i32 = std::mem::transmute(com_slot(uia, 23));
            if f(uia, 30003, v, &mut c) >= 0 && !c.is_null() { Some(Com(c)) } else { None }
        }
    };
    let c1 = match mk_cond(50007) { Some(c) => c, None => return };
    let c2 = match mk_cond(50024) { Some(c) => c, None => return };
    let mut cond_raw: P = ptr::null_mut();
    unsafe {
        let f: extern "system" fn(P, P, P, *mut P) -> i32 = std::mem::transmute(com_slot(uia, 28));
        if f(uia, c1.p(), c2.p(), &mut cond_raw) < 0 || cond_raw.is_null() { return; }
    }
    drop(c1); drop(c2);
    let cond = Com(cond_raw);

    let mut walker_raw: P = ptr::null_mut();
    unsafe { let f: extern "system" fn(P, *mut P) -> i32 = std::mem::transmute(com_slot(uia, 14)); f(uia, &mut walker_raw); }
    if walker_raw.is_null() { return; }
    let walker = Com(walker_raw);

    let mut uia_roots: HashMap<usize, Com> = HashMap::new();
    let mut snap_items: Vec<CachedItem> = Vec::new();
    let mut snap_root: usize = 0;
    let mut snap_ts = Instant::now() - Duration::from_secs(60);

    let do_snapshot = |root: HWND, uia_roots: &mut HashMap<usize, Com>, uia: P, cond: &Com, cr: &Com| -> Vec<CachedItem> {
        if !uia_roots.contains_key(&(root as usize)) {
            if uia_roots.len() >= 4 { uia_roots.clear(); }
            let mut raw: P = ptr::null_mut();
            let ok = unsafe {
                let f: extern "system" fn(P, HWND, *mut P) -> i32 = std::mem::transmute(com_slot(uia, 6));
                f(uia, root, &mut raw) >= 0 && !raw.is_null()
            };
            if ok { uia_roots.insert(root as usize, Com(raw)); }
        }
        let root_ptr = match uia_roots.get(&(root as usize)) { Some(c) => c.p(), None => return Vec::new() };
        let mut arr_raw: P = ptr::null_mut();
        let ok_arr = unsafe {
            let f: extern "system" fn(P, i32, P, P, *mut P) -> i32 = std::mem::transmute(com_slot(root_ptr, 8));
            f(root_ptr, 4, cond.p(), cr.p(), &mut arr_raw) >= 0 && !arr_raw.is_null()
        };
        if !ok_arr {
            uia_roots.remove(&(root as usize));
            return Vec::new();
        }
        let arr = Com(arr_raw);
        let mut len = 0i32;
        unsafe { let f: extern "system" fn(P, *mut i32) -> i32 = std::mem::transmute(com_slot(arr.p(), 3)); f(arr.p(), &mut len); }
        let mut items = Vec::new();
        for i in 0..len {
            let mut el_raw: P = ptr::null_mut();
            let got = unsafe { let f: extern "system" fn(P, i32, *mut P) -> i32 = std::mem::transmute(com_slot(arr.p(), 4)); f(arr.p(), i, &mut el_raw) >= 0 && !el_raw.is_null() };
            if !got { continue; }
            let el = Com(el_raw);
            let ct = cached_ct(el.p());
            let label = cached_name(el.p());
            if label.is_empty() { continue; }
            let r = cached_rect(el.p());
            let rw = r.right - r.left; let rh = r.bottom - r.top;
            if rw <= 0 || rh <= 0 { continue; }
            let kind = if ct == 50007 { 1u8 } else { 2u8 };
            let names = if kind == 1 { Some(vec![label.clone()]) } else { None };
            items.push(CachedItem { el, kind, label, names, rect: r });
        }
        items
    };

    let side_names = |entry: &mut CachedItem, walker: &Com, cr: &Com| -> Vec<String> {
        if let Some(ref ns) = entry.names { return ns.clone(); }
        let mut parents: Vec<String> = Vec::new();
        let mut held: Vec<Com> = Vec::new();
        let mut cur = entry.el.p();
        let mut in_nav = false;
        for _ in 0..16 {
            let mut p_raw: P = ptr::null_mut();
            let ok = unsafe {
                let f: extern "system" fn(P, P, P, *mut P) -> i32 = std::mem::transmute(com_slot(walker.p(), 9));
                f(walker.p(), cur, cr.p(), &mut p_raw) >= 0 && !p_raw.is_null()
            };
            if !ok { break; }
            let pct = cached_ct(p_raw);
            if pct == 50023 || pct == 50032 {
                if pct == 50023 { in_nav = true; }
                let _guard = Com(p_raw);
                break;
            }
            if pct == 50024 {
                let nm = cached_name(p_raw);
                if !nm.is_empty() { parents.push(nm); }
            }
            cur = p_raw;
            held.push(Com(p_raw)); // 所有权留在 held 直到本轮遍历结束，保证 cur 指针有效
        }
        drop(held);
        let mut names: Vec<String> = Vec::new();
        if in_nav {
            names.extend(parents.into_iter().rev());
            names.push(entry.label.clone());
        }
        entry.names = Some(names.clone());
        names
    };

    let mut cur: Option<HoverItem> = None;
    let mut cur_key: Option<(u8, usize, Vec<String>)> = None;
    let mut enter_t = Instant::now();
    let mut shown_key: Option<(u8, usize, Vec<String>)> = None;
    let mut last_want = Instant::now() - Duration::from_secs(60);
    let mut last_click_q = Instant::now() - Duration::from_secs(60);
    let mut last_no_note_hide = Instant::now() - Duration::from_secs(60);
    let mut prev_lb = false;
    let mut toast_until: Option<Instant> = None;
    let mut last_seq = 0u64;
    let mut last_folder: Option<String> = None;
    let mut last_sel: Vec<String> = Vec::new();

    loop {
        let now = Instant::now();

        // 1) 状态快照：仅在 seq 变化时读取并克隆数据，避免空转复制字符串
        let seq = state_seq_now();
        if seq != last_seq {
            let (info, act_hwnd, _) = state_snapshot();
            last_seq = seq;
            if let Some(c) = RESOLVE_CACHE.get() { c.lock().unwrap_or_else(|e| e.into_inner()).clear(); }
            let act = info.get(&act_hwnd).or_else(|| info.values().next());
            if let Some(act) = act {
                let folder = act.active.clone();
                let sel = act.selection.clone();
                let first = last_folder.is_none() && last_sel.is_empty();
                if !first && folder != last_folder {
                    if let Some(ref f) = folder {
                        if let Some(n) = folder_note(f) {
                            post_ui(UiJob::Toast(format_note_lines(&[(f.clone(), n)]), act_hwnd));
                            toast_until = Some(Instant::now() + Duration::from_secs(TOAST_SECS));
                        }
                    }
                }
                if !first && sel != last_sel {
                    let mut items = Vec::new();
                    for p in &sel {
                        if std::path::Path::new(p).is_dir() {
                            if let Some(n) = folder_note(p) { items.push((basename_of(p), n)); }
                        }
                    }
                    if !items.is_empty() {
                        post_ui(UiJob::Toast(format_note_lines(&items), act_hwnd));
                        toast_until = Some(Instant::now() + Duration::from_secs(TOAST_SECS));
                    }
                }
                last_folder = folder;
                last_sel = sel;
            }
        }

        // 2) 热键 Ctrl+Alt+N
        if HOTKEY_FLAG.swap(false, Ordering::SeqCst) {
            let seq0 = state_seq_now();
            request_state();
            let t_wait = Instant::now();
            while t_wait.elapsed() < Duration::from_millis(350) {
                if state_seq_now() != seq0 { break; }
                thread::sleep(Duration::from_millis(20));
            }
            let (info2, act_hwnd2, _) = state_snapshot();
            let act = info2.get(&act_hwnd2).or_else(|| info2.values().next());
            let mut text: Option<String> = None;
            if let Some(a) = act {
                let mut items = Vec::new();
                for p in &a.selection {
                    if std::path::Path::new(p).is_dir() {
                        if let Some(n) = folder_note(p) { items.push((basename_of(p), n)); }
                    }
                }
                if items.is_empty() {
                    if let Some(ref af) = a.active {
                        if let Some(n) = folder_note(af) { items.push(("当前文件夹".to_string(), n)); }
                    }
                }
                if !items.is_empty() { text = Some(format_note_lines(&items)); }
            }
            let text = text.unwrap_or_else(|| "（没有备注）".to_string());
            post_ui(UiJob::Toast(text, act_hwnd2));
            toast_until = Some(Instant::now() + Duration::from_secs(HOTKEY_SECS));
        }

        // 3) 悬停检测（快照内存命中）
        let mut pt = POINT::default();
        unsafe { GetCursorPos(&mut pt); }
        let (cx, cy) = (pt.x, pt.y);
        let root = match root_arke_at(cx, cy) {
            Some(r) => r,
            None => {
                if cur.is_some() || shown_key.is_some() {
                    cur = None; cur_key = None; shown_key = None;
                    req_hide(Some("hover"));
                }
                if let Some(tu) = toast_until {
                    if now >= tu { req_hide(Some("toast")); toast_until = None; }
                }
                thread::sleep(Duration::from_millis(40));
                continue;
            }
        };

        let lb = unsafe { GetAsyncKeyState(0x01) } as u16 & 0x8000 != 0;
        if lb && !prev_lb {
            snap_ts = now - Duration::from_secs(60);
            if now.duration_since(last_click_q).as_secs_f64() > 0.6 {
                request_state();
                last_click_q = now;
            }
        }
        prev_lb = lb;

        let cur_rect_ok = match cur {
            Some(ref c) => { let r = c.rect; r.left <= cx && cx < r.right && r.top <= cy && cy < r.bottom }
            None => false,
        };
        if root as usize != snap_root || (snap_items.is_empty() && now.duration_since(snap_ts).as_millis() >= 250) {
            snap_items = do_snapshot(root, &mut uia_roots, uia, &cond, &cr);
            snap_root = root as usize;
            snap_ts = Instant::now();
        } else if now.duration_since(snap_ts).as_millis() >= 120 && (!cur_rect_ok || now.duration_since(snap_ts).as_secs() >= 1) {
            snap_items = do_snapshot(root, &mut uia_roots, uia, &cond, &cr);
            snap_root = root as usize;
            snap_ts = Instant::now();
        }

        let mut best_idx: Option<usize> = None;
        let mut best_area: i64 = i64::MAX;
        for (i, it) in snap_items.iter().enumerate() {
            let r = it.rect;
            if r.left <= cx && cx < r.right && r.top <= cy && cy < r.bottom {
                let area = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
                if area < best_area { best_area = area; best_idx = Some(i); }
            }
        }

        let item: Option<HoverItem> = if let Some(idx) = best_idx {
            let entry = &mut snap_items[idx];
            if entry.kind == 2 {
                let names = side_names(entry, &walker, &cr);
                if names.is_empty() { None }
                else { Some(HoverItem { kind: 2, hwnd: root as usize, names, rect: entry.rect }) }
            } else {
                Some(HoverItem { kind: 1, hwnd: root as usize, names: vec![entry.label.clone()], rect: entry.rect })
            }
        } else { None };
        let item_k = item.as_ref().map(|i| i.key());

        if item_k != cur_key {
            cur = item;
            cur_key = item_k;
            enter_t = now;
            if shown_key.is_some() { req_hide(Some("hover")); }
            shown_key = None;
            if cur.is_some() && !has_paths(root as usize) && now.duration_since(last_want).as_secs_f64() > 1.2 {
                request_state();
                last_want = now;
            }
        }

        let c = match cur {
            Some(ref c) => c.clone(),
            None => {
                if let Some(tu) = toast_until {
                    if now >= tu { req_hide(Some("toast")); toast_until = None; }
                }
                thread::sleep(Duration::from_millis(15));
                continue;
            }
        };
        if shown_key.as_ref() == Some(&c.key()) {
            thread::sleep(Duration::from_millis(20));
            continue;
        }
        let folder = if c.kind == 2 { resolve_sidebar(&c.names) } else { resolve_folder(c.names.first().map(|s| s.as_str()).unwrap_or(""), c.hwnd) };
        if c.kind == 1 && folder.is_none() && now.duration_since(last_want).as_secs_f64() > 1.2 && (!has_paths(c.hwnd) || state_age_secs() > 5.0) {
            request_state();
            last_want = now;
        }
        let note = match &folder { Some(f) => folder_note(f), None => None };
        let note = match note {
            Some(n) => n,
            None => {
                if now.duration_since(last_no_note_hide).as_secs_f64() >= 0.3 {
                    req_hide(Some("hover"));
                    last_no_note_hide = now;
                }
                thread::sleep(Duration::from_millis(20));
                continue;
            }
        };
        let text: String = if note.chars().count() > MAX_NOTE_CHARS {
            let mut t: String = note.chars().take(MAX_NOTE_CHARS).collect();
            t.push('…'); t
        } else { note };
        if now.duration_since(enter_t).as_millis() < REST_DELAY_MS {
            thread::sleep(Duration::from_millis(5));
            continue;
        }
        post_ui(UiJob::Tip(text, cx, cy));
        shown_key = Some(c.key());
        toast_until = None;
        thread::sleep(Duration::from_millis(20));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cls = wide(WND_CLASS);
    if args.iter().any(|a| a == "--quit") {
        unsafe {
            let t = wide(CTRL_TITLE);
            let h = FindWindowW(cls.as_ptr(), t.as_ptr());
            if !h.is_null() { PostMessageW(h, WM_CLOSE, 0, 0); }
        }
        return;
    }
    unsafe {
        let t = wide(CTRL_TITLE);
        if !FindWindowW(cls.as_ptr(), t.as_ptr()).is_null() { return; }
    }
    let mutex_name = wide("Local\\ArkeNoteHintSingleInstance");
    let mtx = unsafe { CreateMutexW(ptr::null_mut(), 1, mutex_name.as_ptr()) };
    unsafe { if GetLastError() == 183 { if !mtx.is_null() { CloseHandle(mtx); } return; } }

    unsafe { SetProcessDPIAware(); timeBeginPeriod(1); }
    let hdc = unsafe { GetDC(ptr::null_mut()) };
    let dpi = unsafe { GetDeviceCaps(hdc, 88) };
    unsafe { ReleaseDC(ptr::null_mut(), hdc); }
    let sc = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
    SCALE_BITS.store(sc.to_bits(), Ordering::Relaxed);

    let (tx, rx) = mpsc::channel::<UiJob>();
    let _ = UI_TX.set(tx);
    let _ = UI_RX.set(Mutex::new(rx));

    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let mut wc = WNDCLASSEXW {
        cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0x0020, // CS_HREDRAW? 保持与原版一致的 0x20（CS_HREDRAW 值不同也无碍，不刷新背景）
        lpfn_wndproc: wnd_proc as *const () as usize,
        cb_cls_extra: 0, cb_wnd_extra: 0,
        h_instance: hinst, h_icon: ptr::null_mut(), h_cursor: ptr::null_mut(), hbr_background: ptr::null_mut(),
        lpsz_menu_name: ptr::null(), lpsz_class_name: cls.as_ptr(), h_icon_sm: ptr::null_mut(),
    };
    wc.style = 0;
    unsafe { RegisterClassExW(&wc); }

    let t_ctrl = wide(CTRL_TITLE);
    let t_ov = wide(OVERLAY_TITLE);
    let control = unsafe { CreateWindowExW(0, cls.as_ptr(), t_ctrl.as_ptr(), 0x8000_0000, 0, 0, 0, 0, ptr::null_mut(), ptr::null_mut(), hinst, ptr::null_mut()) };
    if control.is_null() { return; }
    CONTROL_HWND.store(control as isize, Ordering::SeqCst);

    let exstyle = 0x0000_0080 | 0x0000_0008 | 0x0800_0000 | 0x0000_0020;
    let overlay = unsafe { CreateWindowExW(exstyle, cls.as_ptr(), t_ov.as_ptr(), 0x8000_0000, 0, 0, 10, 10, ptr::null_mut(), ptr::null_mut(), hinst, ptr::null_mut()) };
    if overlay.is_null() { return; }
    OVERLAY_HWND.store(overlay as isize, Ordering::SeqCst);

    unsafe { RegisterHotKey(control, 1, 0x0002 | 0x0001 | 0x4000, 0x4E); }

    thread::spawn(state_poller);
    thread::spawn(hover_worker);

    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        timeEndPeriod(1);
        if !mtx.is_null() { CloseHandle(mtx); }
    }
}
