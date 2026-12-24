use crate::*;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// 双击 Ctrl 呼出总开关（默认开启，界面与卡片 / 快捷键页可关）
pub static DOUBLE_CTRL_ON: AtomicBool = AtomicBool::new(true);

static HOOK_STARTED: AtomicBool = AtomicBool::new(false);
static LAST_CTRL_UP_TICK: AtomicU64 = AtomicU64::new(0);
static OTHER_KEY_BETWEEN: AtomicBool = AtomicBool::new(true);

const VK_CONTROL_LL: u32 = 0x11;
const VK_LCONTROL_LL: u32 = 0xA2;
const VK_RCONTROL_LL: u32 = 0xA3;

fn is_ctrl_vk(vk: u32) -> bool { matches!(vk, VK_CONTROL_LL | VK_LCONTROL_LL | VK_RCONTROL_LL) }

/// 低层键盘钩子过程：检测“两次 Ctrl 抬起间隔 ≤ 320ms 且中间无其它按键”。
/// 忽略系统注入的合成按键，避免辅助工具或远控造成循环误触。
pub extern "system" fn qp_kb_hook_proc(n_code: i32, wp: usize, lp: isize) -> isize {
    unsafe {
        if n_code >= 0 && lp != 0 {
            let kb = &*(lp as *const KBDLLHOOKSTRUCT);
            if kb.flags & 0x1 == 0 { // LLKHF_INJECTED == 1
                let msg = wp as u32;
                if msg == 0x0101 || msg == 0x0105 { // WM_KEYUP / WM_SYSKEYUP
                    if is_ctrl_vk(kb.vk_code) {
                        let now = GetTickCount64();
                        let last = LAST_CTRL_UP_TICK.load(Ordering::Relaxed);
                        if !OTHER_KEY_BETWEEN.load(Ordering::Relaxed) && last != 0 && now.saturating_sub(last) <= 320 {
                            LAST_CTRL_UP_TICK.store(0, Ordering::Relaxed);
                            OTHER_KEY_BETWEEN.store(true, Ordering::Relaxed);
                            let main_hwnd = MAIN_HWND.load(Ordering::Relaxed);
                            if main_hwnd != 0 {
                                PostMessageW(main_hwnd as HWND, WM_APP_QUICK_TOGGLE, 0, 0);
                            } else {
                                let cls = wide("FolderRemarkQuickPickWnd");
                                let q = FindWindowW(cls.as_ptr(), null());
                                if !q.is_null() { PostMessageW(q, WM_APP_QUICK_TOGGLE, 0, 0); }
                            }
                        } else {
                            LAST_CTRL_UP_TICK.store(now, Ordering::Relaxed);
                            OTHER_KEY_BETWEEN.store(false, Ordering::Relaxed);
                        }
                    }
                } else if msg == 0x0100 || msg == 0x0104 { // WM_KEYDOWN / WM_SYSKEYDOWN
                    if !is_ctrl_vk(kb.vk_code) {
                        OTHER_KEY_BETWEEN.store(true, Ordering::Relaxed);
                    }
                }
            }
        }
        CallNextHookEx(null_mut(), n_code, wp, lp)
    }
}

/// 在独立线程跑消息循环挂接 WH_KEYBOARD_LL（阻塞在 GetMessage 上，空闲零 CPU），进程退出时系统自动回收钩子
pub fn start_double_ctrl_hook() {
    let on = reg_dword_get(SETTINGS_SUBKEY, REG_VALUE_DBL_CTRL).unwrap_or(1) != 0;
    DOUBLE_CTRL_ON.store(on, Ordering::Relaxed);
    if HOOK_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| unsafe {
        let hinst = GetModuleHandleW(null_mut());
        let hh = SetWindowsHookExW(13 /* WH_KEYBOARD_LL */, qp_kb_hook_proc as usize, hinst, 0);
        if hh.is_null() {
            return;
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(hh);
    });
}

pub fn set_double_ctrl_enabled(st: &mut State, on: bool) {
    DOUBLE_CTRL_ON.store(on, Ordering::Relaxed);
    reg_dword_set(SETTINGS_SUBKEY, REG_VALUE_DBL_CTRL, if on { 1 } else { 0 });
    st.status = if on { "已开启双击 Ctrl 呼出快捷搜索".to_string() } else { "已关闭双击 Ctrl 呼出快捷搜索".to_string() };
    st.status_ok = true;
    relayout(st);
}

pub fn sc_key_hotkey_mods(k: &ScKey) -> u32 {
    let mut m = 0x4000u32; // MOD_NOREPEAT：按住不连发
    if k.alt { m |= 0x0001; }
    if k.ctrl { m |= 0x0002; }
    if k.shift { m |= 0x0004; }
    m
}

/// 重新绑定全局快捷搜索热键。安全限制：全局注册必须含 Ctrl 或 Alt，避免把裸 F1/Esc 劫持为全局热键。
pub fn rebind_quick_hotkey(hwnd: HWND, key: ScKey) -> bool {
    if hwnd.is_null() { return false; }
    unsafe {
        UnregisterHotKey(hwnd, HOTKEY_QUICK_ID);
        if !key.ctrl && !key.alt { return false; }
        RegisterHotKey(hwnd, HOTKEY_QUICK_ID, sc_key_hotkey_mods(&key), key.vk) != 0
    }
}

// =========================================================================
// 快捷搜索浮窗本体（无边框圆角置顶、单行搜索框 + 标签色条结果列表）
// =========================================================================

pub struct QPState {
    pub hwnd: HWND,
    pub edit: HWND,
    pub inst: HINSTANCE,
    pub scale: f32,
    pub results: Vec<NoteItem>,
    pub sel: usize,
    pub scroll: usize,
    pub font_ui: HFONT,
    pub font_small: HFONT,
    pub font_btn: HFONT,
    pub exe: String,
}

static QP_HWND: AtomicIsize = AtomicIsize::new(0);
static QP_OLD_EDIT_PROC: AtomicIsize = AtomicIsize::new(0);
static QP_CLASS_INIT: OnceLock<bool> = OnceLock::new();

const QP_ROW_H: f32 = 50.0;
const QP_HEAD_H: f32 = 56.0;
const QP_FOOT_H: f32 = 32.0;
const QP_PAD: f32 = 8.0;
const QP_MAX_ROWS: usize = 7;
const QP_W: f32 = 640.0;

fn qp_rows_visible(res_len: usize) -> usize { res_len.min(QP_MAX_ROWS).max(1) }

fn qp_window_size(scale: f32, res_len: usize) -> (i32, i32) {
    let w = (QP_W * scale).round() as i32;
    let vis = qp_rows_visible(res_len) as f32;
    let h = ((QP_HEAD_H + QP_PAD + vis * QP_ROW_H + QP_FOOT_H + QP_PAD) * scale).round() as i32;
    (w, h)
}

fn qp_list_top(scale: f32) -> i32 { ((QP_HEAD_H + QP_PAD) * scale).round() as i32 }

fn qp_row_index_at(qp: &QPState, x: i32, y: i32) -> Option<usize> {
    let lt = qp_list_top(qp.scale);
    let row_h = (QP_ROW_H * qp.scale).round() as i32;
    if x < 0 || x >= (QP_W * qp.scale).round() as i32 || y < lt || y >= lt + row_h * qp_rows_visible(qp.results.len()) as i32 {
        return None;
    }
    let slot = (y - lt) / row_h;
    let idx = qp.scroll + slot as usize;
    if idx < qp.results.len() { Some(idx) } else { None }
}

fn qp_keep_sel_visible(qp: &mut QPState) {
    let vis = QP_MAX_ROWS;
    if qp.sel < qp.scroll {
        qp.scroll = qp.sel;
    } else if qp.sel >= qp.scroll + vis {
        qp.scroll = qp.sel + 1 - vis;
    }
    let max_scroll = qp.results.len().saturating_sub(QP_MAX_ROWS);
    qp.scroll = qp.scroll.min(max_scroll);
}

fn qp_refresh_results(qp: &mut QPState) {
    let q = get_edit_text(qp.edit);
    let items = index_notes_snapshot();
    let mut res = filter_index_arc(&items, &q, "", 120);
    if res.is_empty() {
        let t = q.trim();
        if let Some(tag) = t.strip_prefix('#') {
            res = filter_index_arc(&items, "", tag, 120);
        }
    }
    qp.results = res;
    qp.sel = qp.sel.min(qp.results.len().saturating_sub(1));
    qp_keep_sel_visible(qp);
    if !qp.hwnd.is_null() {
        let (w, h) = qp_window_size(qp.scale, qp.results.len());
        unsafe {
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetWindowRect(qp.hwnd, &mut rc);
            SetWindowPos(qp.hwnd, (-1isize) as HWND, rc.left, rc.top, w, h, 0x0002 | 0x0004 | 0x0010); // SWP_NOMOVE | SWP_NOACTIVATE（后两个保留原 z 序位移动）
            InvalidateRect(qp.hwnd, null(), 0);
        }
    }
}

pub fn open_folder_in_explorer(path: &str) {
    if path.trim().is_empty() { return; }
    unsafe {
        let w = wide(path);
        ShellExecuteW(null_mut(), null(), w.as_ptr(), null(), null(), 1);
    }
}

fn qp_activate(qp: &mut QPState, open_folder: bool) {
    let item = match qp.results.get(qp.sel) {
        Some(it) => it.clone(),
        None => return,
    };
    unsafe { ShowWindow(qp.hwnd, SW_HIDE); }
    if open_folder {
        open_folder_in_explorer(&item.path);
    } else {
        let _ = std::process::Command::new(&qp.exe).arg(&item.path).spawn();
    }
}

fn qp_draw(qp: &QPState, hdc: HDC) {
    let sc = qp.scale;
    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { GetClientRect(qp.hwnd, &mut rc); }
    let w = rc.right.max(1);
    let h = rc.bottom.max(1);
    let full = RECT { left: 0, top: 0, right: w, bottom: h };
    fill_rect_color(hdc, &full, C_BG());
    let card = RECT { left: 1, top: 1, right: w - 2, bottom: h - 2 };
    round_box_ring(hdc, &card, (12.0 * sc) as i32, C_SURFACE(), C_ACCENT(), (1.4 * sc).round() as i32);

    // 左侧放大镜图标
    let cx = (24.0 * sc).round() as i32;
    let cy = (27.0 * sc).round() as i32;
    let r = (7.0 * sc).round() as i32;
    unsafe { icon_ring_placeholder(hdc, cx, cy, r, sc); }

    // 分隔线
    let head_bot = (QP_HEAD_H * sc).round() as i32;
    line(hdc, (14.0 * sc) as i32, head_bot, w - (14.0 * sc) as i32, head_bot, C_ROW_BORDER(), 1);

    // 结果列表
    let row_h = (QP_ROW_H * sc).round() as i32;
    let list_top = qp_list_top(sc);
    let vis = qp_rows_visible(qp.results.len());
    for slot in 0..vis {
        let idx = qp.scroll + slot;
        if idx >= qp.results.len() { break; }
        let it = &qp.results[idx];
        let selected = idx == qp.sel;
        let y = list_top + slot as i32 * row_h;
        let rr = RECT { left: (10.0 * sc) as i32, top: y + (2.0 * sc) as i32, right: w - (10.0 * sc) as i32, bottom: y + row_h - (2.0 * sc) as i32 };
        if selected {
            round_box(hdc, &rr, (9.0 * sc) as i32, C_NAV_ACTIVE_BG(), None);
            let tags = extract_tags(&it.note);
            let accent = tags.first().map(|t| tag_color(t).1).unwrap_or_else(|| C_ACCENT());
            let strip = RECT { left: rr.left + (4.0 * sc) as i32, top: rr.top + (9.0 * sc) as i32, right: rr.left + (7.0 * sc) as i32, bottom: rr.bottom - (9.0 * sc) as i32 };
            round_box(hdc, &strip, (1.5 * sc) as i32, accent, None);
        } else if extract_tags(&it.note).len() > 0 {
            // 非选中行左侧也给一条柔和标签色条（第 3 项）
            let tags = extract_tags(&it.note);
            let accent = tag_color(&tags[0]).0;
            let strip = RECT { left: rr.left + (4.0 * sc) as i32, top: rr.top + (12.0 * sc) as i32, right: rr.left + (7.0 * sc) as i32, bottom: rr.bottom - (12.0 * sc) as i32 };
            round_box(hdc, &strip, (1.5 * sc) as i32, accent, None);
        }
        let mut rn = RECT { left: rr.left + (16.0 * sc) as i32, top: rr.top + (3.0 * sc) as i32, right: rr.right - (90.0 * sc) as i32, bottom: rr.top + (26.0 * sc) as i32 };
        text_in(hdc, &it.note, &mut rn, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, qp.font_ui, C_TEXT());
        let mut rp = RECT { left: rr.left + (16.0 * sc) as i32, top: rr.top + (24.0 * sc) as i32, right: rr.right - (12.0 * sc) as i32, bottom: rr.bottom - (2.0 * sc) as i32 };
        text_in(hdc, &it.path, &mut rp, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_PATH_ELLIPSIS | DT_NOPREFIX, qp.font_small, C_MUTED());

        // 右侧标签胶囊（最多 2 个）
        let tags = extract_tags(&it.note);
        let mut tx = rr.right - (12.0 * sc) as i32;
        for t in tags.iter().take(2).rev() {
            let lbl = format!("#{}", t);
            let pw = (lbl.chars().count() as f32 * 12.0 * sc) + (16.0 * sc);
            let pr = RECT { left: (tx as f32 - pw) as i32, top: rr.top + (12.0 * sc) as i32, right: tx, bottom: rr.top + (32.0 * sc) as i32 };
            let (bg, fg) = tag_color(t);
            round_box(hdc, &pr, (8.0 * sc) as i32, bg, None);
            let mut rtxt = pr;
            text_in(hdc, &lbl, &mut rtxt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, qp.font_small, fg);
            tx = pr.left - (6.0 * sc) as i32;
        }
    }

    if qp.results.is_empty() {
        let empty_top = list_top + (10.0 * sc) as i32;
        let mut re = RECT { left: (28.0 * sc) as i32, top: empty_top, right: w - (20.0 * sc) as i32, bottom: empty_top + (30.0 * sc) as i32 };
        text_in(hdc, tr("还没有匹配备注。点「刷新 / 扫描」索引常用目录，或在文件夹右键「备注」添加。"), &mut re, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, qp.font_small, C_MUTED());
    }

    // 底部提示行
    let foot_top = h - (QP_FOOT_H * sc).round() as i32;
    let mut rf = RECT { left: (20.0 * sc) as i32, top: foot_top, right: w - (16.0 * sc) as i32, bottom: h - 2 };
    let foot = format!("{} 条结果   ·   ↑↓ 选择   Enter 编辑   Ctrl+Enter 打开文件夹   Esc 关闭", qp.results.len());
    text_in(hdc, &foot, &mut rf, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, qp.font_small, C_MUTED());
}

/// 画放大镜圆圈（用 GDI Ellipse，圆角抗锯齿外框由 GDI+ 卡片保证）
unsafe fn icon_ring_placeholder(hdc: HDC, cx: i32, cy: i32, r: i32, sc: f32) {
    let pen = CreatePen(0, (1.8 * sc).round() as i32, C_ACCENT());
    let old_p = SelectObject(hdc, pen);
    let old_b = SelectObject(hdc, GetStockObject(5)); // NULL_BRUSH = 5
    Ellipse(hdc, cx - r, cy - r, cx + r, cy + r);
    line(hdc, cx + r - 1, cy + r - 1, cx + r + (5.0 * sc) as i32, cy + r + (5.0 * sc) as i32, C_ACCENT(), (2.0 * sc).round() as i32);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(pen);
}

pub fn qp_handle_nav_key(qp: &mut QPState, vk: u32) -> bool {
    match vk {
        38 /*Up*/ => {
            if !qp.results.is_empty() {
                qp.sel = if qp.sel == 0 { qp.results.len() - 1 } else { qp.sel - 1 };
                qp_keep_sel_visible(qp);
                unsafe { InvalidateRect(qp.hwnd, null(), 0); }
            }
            true
        }
        40 /*Down*/ => {
            if !qp.results.is_empty() {
                qp.sel = (qp.sel + 1) % qp.results.len();
                qp_keep_sel_visible(qp);
                unsafe { InvalidateRect(qp.hwnd, null(), 0); }
            }
            true
        }
        13 /*Enter*/ => {
            let ctrl = unsafe { GetKeyState(0x11) } < 0;
            qp_activate(qp, ctrl);
            true
        }
        27 /*Esc*/ => {
            unsafe { ShowWindow(qp.hwnd, SW_HIDE); }
            true
        }
        _ => false,
    }
}

pub extern "system" fn qp_edit_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
        let qp_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut QPState;
        if !qp_ptr.is_null() {
            if qp_handle_nav_key(unsafe { &mut *qp_ptr }, wp as u32) {
                return 0;
            }
        }
    }
    if msg == WM_CHAR {
        let c = wp as u32;
        if c == 13 || c == 27 { return 0; } // 吞掉回车/Esc 默认蜂鸣
    }
    let old = QP_OLD_EDIT_PROC.load(Ordering::Relaxed);
    if old != 0 {
        unsafe { CallWindowProcW(old, hwnd, msg, wp, lp) }
    } else {
        unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
    }
}

pub extern "system" fn qp_wnd_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let qp_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut QPState;
    match msg {
        WM_PAINT => unsafe {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetClientRect(hwnd, &mut rc);
            let w = rc.right.max(1);
            let h = rc.bottom.max(1);
            let mem = CreateCompatibleDC(hdc);
            let bmp = CreateCompatibleBitmap(hdc, w, h);
            let old = SelectObject(mem, bmp);
            if !qp_ptr.is_null() {
                let qp = &*qp_ptr;
                with_gp(mem, || qp_draw(qp, mem));
            }
            BitBlt(hdc, 0, 0, w, h, mem, 0, 0, 0x00CC0020);
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
            EndPaint(hwnd, &ps);
            0
        },
        WM_ERASEBKGND => 1,
        WM_MOUSEACTIVATE => 1, // MA_ACTIVATE
        WM_MOUSEMOVE => {
            if !qp_ptr.is_null() {
                let qp = unsafe { &mut *qp_ptr };
                let x = (lp & 0xFFFF) as i16 as i32;
                let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                if let Some(idx) = qp_row_index_at(qp, x, y) {
                    if qp.sel != idx {
                        qp.sel = idx;
                        unsafe { InvalidateRect(hwnd, null(), 0); }
                    }
                }
            }
            0
        }
        WM_LBUTTONUP => {
            if !qp_ptr.is_null() {
                let qp = unsafe { &mut *qp_ptr };
                let x = (lp & 0xFFFF) as i16 as i32;
                let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                if let Some(idx) = qp_row_index_at(qp, x, y) {
                    qp.sel = idx;
                    let ctrl = unsafe { GetKeyState(0x11) } < 0;
                    qp_activate(qp, ctrl);
                }
            }
            0
        }
        WM_MOUSEWHEEL => {
            if !qp_ptr.is_null() {
                let qp = unsafe { &mut *qp_ptr };
                let delta = ((wp >> 16) & 0xFFFF) as i16 as i32;
                if !qp.results.is_empty() {
                    if delta > 0 { qp.sel = qp.sel.saturating_sub(1); } else { qp.sel = (qp.sel + 1).min(qp.results.len() - 1); }
                    qp_keep_sel_visible(qp);
                    unsafe { InvalidateRect(hwnd, null(), 0); }
                }
            }
            0
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            if !qp_ptr.is_null() && qp_handle_nav_key(unsafe { &mut *qp_ptr }, wp as u32) {
                return 0;
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_CTLCOLOREDIT => {
            unsafe {
                let hdc = wp as HDC;
                SetBkColor(hdc, C_INPUT_BG());
                SetTextColor(hdc, C_TEXT());
            }
            unsafe { cached_brush(C_INPUT_BG()) as isize }
        }
        WM_COMMAND => {
            let id = (wp & 0xFFFF) as u32;
            let code = ((wp >> 16) & 0xFFFF) as u32;
            if id == 1 && code == 0x0300 && !qp_ptr.is_null() {
                let qp = unsafe { &mut *qp_ptr };
                qp.sel = 0;
                qp.scroll = 0;
                qp_refresh_results(qp);
        if !qp.edit.is_null() { unsafe { InvalidateRect(qp.edit, null(), 0); } }
            }
            0
        }
        WM_ACTIVATE => {
            if (wp & 0xFFFF) == 0 { // WA_INACTIVE：点击外部自动收起
                unsafe { ShowWindow(hwnd, SW_HIDE); }
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_APP_QUICK_TOGGLE => {
            quickpick_toggle_by_hwnd(hwnd);
            0
        }
        WM_CLOSE => {
            unsafe { ShowWindow(hwnd, SW_HIDE); }
            0
        }
        WM_DESTROY => {
            // 绝不 PostQuitMessage：浮窗关闭只隐藏自身
            QP_HWND.store(0, Ordering::Relaxed);
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

pub fn ensure_quickpick_window(st: &State) -> HWND {
    unsafe {
        if QP_HWND.load(Ordering::Relaxed) != 0 {
            return QP_HWND.load(Ordering::Relaxed) as HWND;
        }
        let inst = st.inst;
        QP_CLASS_INIT.get_or_init(|| {
            let cls = wide("FolderRemarkQuickPickWnd");
            let wc = WNDCLASSEXW {
                cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: 0x0002_0000, // CS_DROPSHADOW
                wnd_proc: qp_wnd_proc as usize,
                cls_extra: 0, wnd_extra: 0, inst,
                icon: app_icon(false),
                cursor: LoadCursorW(null_mut(), IDC_ARROW as *const u16),
                background: null_mut(), menu_name: null(),
                class_name: cls.as_ptr(), icon_sm: app_icon(true),
            };
            RegisterClassExW(&wc);
            true
        });
        let qp = Box::new(QPState {
            hwnd: null_mut(), edit: null_mut(), inst,
            scale: st.scale, results: Vec::new(), sel: 0, scroll: 0,
            font_ui: make_font((14.0 * st.scale).round() as i32, 400, "Microsoft YaHei UI"),
            font_small: make_font((11.5 * st.scale).round() as i32, 400, "Microsoft YaHei UI"),
            font_btn: make_font((13.0 * st.scale).round() as i32, 600, "Microsoft YaHei UI"),
            exe: st.exe.clone(),
        });
        let qptr = Box::into_raw(qp);
        let cls = wide("FolderRemarkQuickPickWnd");
        let title = wide("快捷搜索备注");
        let (w, h) = qp_window_size(st.scale, 0);
        let exstyle = 0x0008 | 0x0080; // WS_EX_TOPMOST | WS_EX_TOOLWINDOW
        let hwnd = CreateWindowExW(exstyle, cls.as_ptr(), title.as_ptr(), WS_POPUP | 0x0200_0000, 0, 0, w, h, null_mut(), null_mut(), inst, null_mut());
        if hwnd.is_null() {
            drop(Box::from_raw(qptr));
            return null_mut();
        }
        (*qptr).hwnd = hwnd;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, qptr as isize);
        let da: u32 = if is_dark_mode() { 1 } else { 0 };
        DwmSetWindowAttribute(hwnd, 20, &da as *const u32 as *const c_void, 4);
        let corner: u32 = DWMWCP_ROUND;
        DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corner as *const u32 as *const c_void, 4);

        // 搜索框子控件：宽度留出左侧放大镜位置，带原生占位提示
        let e_left = (46.0 * st.scale).round() as i32;
        let e_top = (13.0 * st.scale).round() as i32;
        let e_h = (30.0 * st.scale).round() as i32;
        let e_w = w - e_left - (18.0 * st.scale).round() as i32;
        let cue = wide("搜索备注内容、路径或 #标签…");
        let edit = CreateWindowExW(0, wide("EDIT").as_ptr(), null(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL, e_left, e_top, e_w, e_h, hwnd, 1usize as HANDLE, inst, null_mut());
        if !edit.is_null() {
            (*qptr).edit = edit;
            SetWindowLongPtrW(edit, GWLP_USERDATA, qptr as isize);
            SendMessageW(edit, WM_SETFONT, (*qptr).font_ui as usize, 1);
            SendMessageW(edit, EM_SETCUEBANNER, 1, cue.as_ptr() as isize);
            let op = SetWindowLongPtrW(edit, GWLP_WNDPROC, qp_edit_proc as usize as isize);
            QP_OLD_EDIT_PROC.store(op, Ordering::Relaxed);
        }
        QP_HWND.store(hwnd as isize, Ordering::Relaxed);
        hwnd
    }
}

pub fn quickpick_toggle(st: &State) {
    unsafe {
        let hwnd = ensure_quickpick_window(st);
        if hwnd.is_null() { return; }
        let qp = &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QPState);
        if IsWindowVisible(hwnd) != 0 {
            ShowWindow(hwnd, SW_HIDE);
            return;
        }
        qp_refresh_results(qp);
        if !qp.edit.is_null() { unsafe { InvalidateRect(qp.edit, null(), 0); } }
        let (w, h) = qp_window_size(qp.scale, qp.results.len());
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        let x = ((sw - w) / 2).max(0);
        let y = ((sh as f32) * 0.26).round() as i32;
        // 置顶显示并抢前台焦点（由全局热键/双击 Ctrl 触发时有前台权限）
        SetWindowPos(hwnd, (-1isize) as HWND, x, y, w, h, 0x0040); // SWP_SHOWWINDOW
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        BringWindowToTop(hwnd);
        if !qp.edit.is_null() {
            SetFocus(qp.edit);
            SendMessageW(qp.edit, EM_SETSEL, 0, -1);
        }
        InvalidateRect(hwnd, null(), 0);
    }
}

pub fn quickpick_toggle_by_hwnd(qp_hwnd: HWND) {
    unsafe {
        if qp_hwnd.is_null() { return; }
        let qp = &mut *(GetWindowLongPtrW(qp_hwnd, GWLP_USERDATA) as *mut QPState);
        if IsWindowVisible(qp_hwnd) != 0 {
            ShowWindow(qp_hwnd, SW_HIDE);
            return;
        }
        qp_refresh_results(qp);
        if !qp.edit.is_null() { unsafe { InvalidateRect(qp.edit, null(), 0); } }
        let (w, h) = qp_window_size(qp.scale, qp.results.len());
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        SetWindowPos(qp_hwnd, (-1isize) as HWND, ((sw - w) / 2).max(0), ((sh as f32) * 0.26).round() as i32, w, h, 0x0040);
        ShowWindow(qp_hwnd, SW_SHOW);
        SetForegroundWindow(qp_hwnd);
        if !qp.edit.is_null() {
            SetFocus(qp.edit);
            SendMessageW(qp.edit, EM_SETSEL, 0, -1);
        }
        InvalidateRect(qp_hwnd, null(), 0);
    }
}

/// 供外部进程或钩子直接呼出（无需 &State）
pub fn quickpick_toggle_existing() {
    unsafe {
        let cls = wide("FolderRemarkQuickPickWnd");
        let q = FindWindowW(cls.as_ptr(), null());
        if !q.is_null() {
            PostMessageW(q, WM_APP_QUICK_TOGGLE, 0, 0);
        }
    }
}

static QP_MUTEX_GUARD: OnceLock<Mutex<()>> = OnceLock::new();
