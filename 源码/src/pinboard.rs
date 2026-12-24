use crate::*;
use std::sync::{Mutex, OnceLock};

/// 钉住的备注便签窗口：置顶悬浮、不抢焦点（MA_NOACTIVATE）、可拖可缩、一键复制/编辑/打开、位置持久化。
struct PinWinData {
    folder: String,
    note: String,
    hover_btn: u8, // 0 无, 1 复制, 2 编辑, 3 打开, 4 关闭
    copied_until: u64,
    font_b: HFONT,
    font_ui: HFONT,
    font_s: HFONT,
}

static PIN_CLASS_ONCE: OnceLock<bool> = OnceLock::new();
static PIN_WINS: OnceLock<Mutex<Vec<(usize, String)>>> = OnceLock::new(); // (hwnd_addr, note_path_key)
static PIN_CASCADE: OnceLock<Mutex<u32>> = OnceLock::new();

fn pin_list() -> &'static Mutex<Vec<(usize, String)>> {
    PIN_WINS.get_or_init(|| Mutex::new(Vec::new()))
}

// ---------- 位置与路径持久化（纯编解码，存 HKCU REG_BINARY） ----------

pub fn encode_pins_bin(entries: &[(String, i32, i32, i32, i32)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + entries.len() * 32);
    out.extend_from_slice(b"FRP1");
    out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (p, x, y, w, h) in entries {
        let b = p.as_bytes();
        let n = b.len().min(2048);
        out.extend_from_slice(&(*x).to_le_bytes());
        out.extend_from_slice(&(*y).to_le_bytes());
        out.extend_from_slice(&(*w).to_le_bytes());
        out.extend_from_slice(&(*h).to_le_bytes());
        out.extend_from_slice(&(n as u32).to_le_bytes());
        out.extend_from_slice(&b[..n]);
    }
    out
}

pub fn decode_pins_bin(data: &[u8]) -> Vec<(String, i32, i32, i32, i32)> {
    if data.len() < 8 || &data[0..4] != b"FRP1" { return Vec::new(); }
    let n = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
    if n > 500 { return Vec::new(); }
    let mut pos = 8usize;
    let mut out = Vec::new();
    for _ in 0..n {
        if pos + 20 > data.len() { break; }
        let x = i32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
        let y = i32::from_le_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]);
        let w = i32::from_le_bytes([data[pos + 8], data[pos + 9], data[pos + 10], data[pos + 11]]);
        let h = i32::from_le_bytes([data[pos + 12], data[pos + 13], data[pos + 14], data[pos + 15]]);
        let len = u32::from_le_bytes([data[pos + 16], data[pos + 17], data[pos + 18], data[pos + 19]]) as usize;
        pos += 20;
        if len > 2048 || pos + len > data.len() { break; }
        if let Ok(p) = String::from_utf8(data[pos..pos + len].to_vec()) {
            out.push((p, x, y, w, h));
        }
        pos += len;
    }
    out
}

fn pin_persist_positions() {
    let mut entries = Vec::new();
    if let Ok(list) = pin_list().lock() {
        for (hwnd_addr, _) in list.iter() {
            unsafe {
                let hwnd = *hwnd_addr as HWND;
                let d = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PinWinData;
                let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                if GetWindowRect(hwnd, &mut rc) != 0 {
                    let folder = if !d.is_null() { (*d).folder.clone() } else { String::new() };
                    if !folder.is_empty() {
                        entries.push((folder, rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top));
                    }
                }
            }
        }
    }
    let _ = reg_bin_set(SETTINGS_SUBKEY, "PinsBin", &encode_pins_bin(&entries));
}

fn pin_btn_rects(w: i32, h: i32, sc: f32) -> (RECT, RECT, RECT, RECT) {
    let bh = (26.0 * sc).round() as i32;
    let y = h - (38.0 * sc).round() as i32;
    let x = (14.0 * sc).round() as i32;
    let bw_copy = (86.0 * sc).round() as i32;
    let bw_edit = (66.0 * sc).round() as i32;
    let bw_open = (66.0 * sc).round() as i32;
    let copy_r = RECT { left: x, top: y, right: x + bw_copy, bottom: y + bh };
    let edit_r = RECT { left: copy_r.right + (8.0 * sc).round() as i32, top: y, right: copy_r.right + (8.0 * sc).round() as i32 + bw_edit, bottom: y + bh };
    let open_r = RECT { left: edit_r.right + (8.0 * sc).round() as i32, top: y, right: edit_r.right + (8.0 * sc).round() as i32 + bw_open, bottom: y + bh };
    let cs = (22.0 * sc).round() as i32;
    let close_r = RECT { left: w - (12.0 * sc).round() as i32 - cs, top: (7.0 * sc).round() as i32, right: w - (12.0 * sc).round() as i32, bottom: (7.0 * sc).round() as i32 + cs };
    (copy_r, edit_r, open_r, close_r)
}

fn pt_in_rc(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn pin_draw(d: &PinWinData, hwnd: HWND, hdc: HDC) {
    let cfg = card_cfg_load();
    let cols = note_card_colors_for(card_theme_is_dark(&cfg));
    let sc = (unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0).max(0.5);
    unsafe {
        let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetClientRect(hwnd, &mut rc);
        let w = rc.right.max(1);
        let h = rc.bottom.max(1);
        fill_rect_color(hdc, &rc, cols.bg);
        // 顶部柔和强调条
        let accent_strip = RECT { left: 0, top: 0, right: w, bottom: (3.0 * sc).round() as i32 };
        fill_rect_color(hdc, &accent_strip, cols.accent);
        let now = unsafe { GetTickCount64() };

        let (_, _, _, close_r) = pin_btn_rects(w, h, sc);
        if d.hover_btn == 4 {
            round_box(hdc, &close_r, (5.0 * sc) as i32, cols.hover, None);
        }
        let mut rcl = close_r;
        text_in(hdc, "×", &mut rcl, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, d.font_ui, cols.muted);

        // 标题（文件夹名）
        let mut rt = RECT { left: (14.0 * sc).round() as i32, top: (8.0 * sc).round() as i32, right: close_r.left - (8.0 * sc).round() as i32, bottom: (36.0 * sc).round() as i32 };
        text_in(hdc, &folder_title_name(&d.folder), &mut rt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, d.font_b, cols.title);
        line(hdc, (12.0 * sc) as i32, (39.0 * sc).round() as i32, w - (12.0 * sc) as i32, (39.0 * sc).round() as i32, cols.border, 1);

        // 标签胶囊行（最多 1 行）
        let tags = extract_tags(&d.note);
        let mut y_cursor = (48.0 * sc).round() as i32;
        if !tags.is_empty() {
            let mut tx = (14.0 * sc).round() as i32;
            for t in tags.iter().take(4) {
                let lbl = format!("#{}", t);
                let pw = ((lbl.chars().count() as f32) * 11.0 * sc + 16.0 * sc).round() as i32;
                if tx + pw > w - (14.0 * sc) as i32 { break; }
                let trc = RECT { left: tx, top: y_cursor, right: tx + pw, bottom: y_cursor + (20.0 * sc).round() as i32 };
                let (bg, fg) = tag_color_for(t, card_theme_is_dark(&cfg));
                round_box(hdc, &trc, (8.0 * sc) as i32, bg, None);
                let mut rtxt = trc;
                text_in(hdc, &lbl, &mut rtxt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, d.font_s, fg);
                tx += pw + (6.0 * sc).round() as i32;
            }
            y_cursor += (28.0 * sc).round() as i32;
        }

        // 备注正文
        let mut rbody = RECT {
            left: (14.0 * sc).round() as i32,
            top: y_cursor,
            right: w - (14.0 * sc).round() as i32,
            bottom: h - (48.0 * sc).round() as i32,
        };
        if rbody.bottom > rbody.top {
            let body = if d.note.trim().is_empty() { "（备注已被清空或删除）".to_string() } else { d.note.clone() };
            text_in(hdc, &body, &mut rbody, DT_LEFT | DT_WORDBREAK | DT_END_ELLIPSIS | DT_NOPREFIX, d.font_ui, if d.note.trim().is_empty() { cols.muted } else { cols.text });
        }

        // 底部按钮
        let (copy_r, edit_r, open_r, _) = pin_btn_rects(w, h, sc);
        let copied = d.copied_until > now;
        for (r, lbl, hb, id_hover) in [(copy_r, if copied { "✓ 已复制" } else { "复制备注" }, 1u8, 1u8), (edit_r, "编辑", 2u8, 2u8), (open_r, "打开", 3u8, 3u8)] {
            let _ = id_hover;
            let is_hot = d.hover_btn == hb;
            let (bg, fg, brd) = if copied && hb == 1 {
                (cols.green_bg, cols.green_fg, None)
            } else {
                (if is_hot { cols.accent_bg } else { cols.bg }, if is_hot { cols.accent } else { cols.text }, Some(cols.border))
            };
            round_box(hdc, &r, (7.0 * sc) as i32, bg, brd);
            let mut rr = r;
            text_in(hdc, lbl, &mut rr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, d.font_s, fg);
        }
        // 外框 1px
        line(hdc, 0, 0, w - 1, 0, cols.border, 1);
        line(hdc, 0, h - 1, w - 1, h - 1, cols.border, 1);
        line(hdc, 0, 0, 0, h - 1, cols.border, 1);
        line(hdc, w - 1, 0, w - 1, h - 1, cols.border, 1);
    }
}

pub extern "system" fn pin_wnd_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let dp = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut PinWinData;
    match msg {
        WM_ERASEBKGND => 1,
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
            if !dp.is_null() {
                with_gp(mem, || pin_draw(&*dp, hwnd, mem));
            }
            BitBlt(hdc, 0, 0, w, h, mem, 0, 0, 0x00CC0020);
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
            EndPaint(hwnd, &ps);
            0
        },
        WM_MOUSEACTIVATE => 3, // MA_NOACTIVATE：点击按钮不抢走当前软件键盘焦点
        WM_NCCALCSIZE => {
            if wp != 0 { 0 } else { unsafe { DefWindowProcW(hwnd, msg, wp, lp) } }
        },
        WM_GETMINMAXINFO => unsafe {
            if lp != 0 {
                let mmi = &mut *(lp as *mut MINMAXINFO);
                let sc = GetDpiForWindow(hwnd) as f32 / 96.0;
                mmi.pt_min_track_size.x = (264.0 * sc).round() as i32;
                mmi.pt_min_track_size.y = (126.0 * sc).round() as i32;
            }
            0
        },
        WM_NCHITTEST => {
            let sx = (lp & 0xFFFF) as i16 as i32;
            let sy = ((lp >> 16) & 0xFFFF) as i16 as i32;
            unsafe {
                let mut wrc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                GetWindowRect(hwnd, &mut wrc);
                let sc = GetDpiForWindow(hwnd) as f32 / 96.0;
                let ww = (wrc.right - wrc.left).max(1);
                let wh = (wrc.bottom - wrc.top).max(1);
                let px = sx - wrc.left;
                let py = sy - wrc.top;
                let b = (8.0 * sc).round() as i32;
                let corner = (13.0 * sc).round() as i32;
                let (_, _, _, cr) = pin_btn_rects(ww, wh, sc);
                // 关闭按钮优先于右上角热区
                if pt_in_rc(&cr, px, py) { return HTCLIENT; }
                let hit = resize_border_hit(px, py, ww, wh, b, corner);
                if hit != -1 && hit != HTCLIENT { return hit; }
                if px < 0 || py < 0 || px >= ww || py >= wh { return HTCLIENT; }
                let hdr = (38.0 * sc).round() as i32;
                if py >= 0 && py < hdr { return HTCAPTION; }
            }
            HTCLIENT
        },
        WM_MOUSEMOVE => {
            if !dp.is_null() {
                let d = unsafe { &mut *dp };
                let x = (lp & 0xFFFF) as i16 as i32;
                let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                let sc = unsafe { GetDpiForWindow(hwnd) as f32 / 96.0 };
                let mut w = 0; let mut h = 0;
                unsafe { let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 }; GetClientRect(hwnd, &mut rc); w = rc.right; h = rc.bottom; }
                let (cr, er, orr, xr) = pin_btn_rects(w, h, sc);
                let hb = if pt_in_rc(&cr, x, y) { 1 } else if pt_in_rc(&er, x, y) { 2 } else if pt_in_rc(&orr, x, y) { 3 } else if pt_in_rc(&xr, x, y) { 4 } else { 0 };
                if hb != d.hover_btn {
                    d.hover_btn = hb;
                    unsafe { InvalidateRect(hwnd, null(), 0); }
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_LBUTTONUP => {
            if !dp.is_null() {
                let d = unsafe { &mut *dp };
                let x = (lp & 0xFFFF) as i16 as i32;
                let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                unsafe {
                    let sc = GetDpiForWindow(hwnd) as f32 / 96.0;
                    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    GetClientRect(hwnd, &mut rc);
                    let (cr, er, orr, xr) = pin_btn_rects(rc.right, rc.bottom, sc);
                    if pt_in_rc(&cr, x, y) {
                        copy_text_clipboard(hwnd, &d.note);
                        d.copied_until = GetTickCount64() + 1500;
                        SetTimer(hwnd, TIMER_ANIM, 500, null());
                        InvalidateRect(hwnd, null(), 0);
                    } else if pt_in_rc(&er, x, y) {
                        // 打开该文件夹编辑小窗进程
                        let exe = current_exe();
                        let _ = std::process::Command::new(exe).arg(&d.folder).spawn();
                    } else if pt_in_rc(&orr, x, y) {
                        open_folder_in_explorer(&d.folder);
                    } else if pt_in_rc(&xr, x, y) {
                        DestroyWindow(hwnd);
                    }
                }
            }
            0
        }
        WM_TIMER => {
            if !dp.is_null() {
                let d = unsafe { &mut *dp };
                let latest = get_folder_note(&d.folder);
                if latest != d.note {
                    d.note = latest;
                    unsafe { InvalidateRect(hwnd, null(), 0); }
                }
                let now = unsafe { GetTickCount64() };
                if d.copied_until != 0 && now >= d.copied_until {
                    d.copied_until = 0;
                    unsafe { InvalidateRect(hwnd, null(), 0); }
                }
            }
            0
        }
        WM_THEMECHANGE | WM_SETTINGCHANGE => {
            unsafe { InvalidateRect(hwnd, null(), 0); }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_EXITSIZEMOVE | WM_SIZE => {
            if msg == WM_EXITSIZEMOVE {
                pin_persist_positions();
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_CLOSE => {
            unsafe { DestroyWindow(hwnd); }
            0
        }
        WM_DESTROY => unsafe {
            KillTimer(hwnd, TIMER_ANIM);
            if !dp.is_null() {
                let d = Box::from_raw(dp);
                if !d.font_b.is_null() { DeleteObject(d.font_b); }
                if !d.font_ui.is_null() { DeleteObject(d.font_ui); }
                if !d.font_s.is_null() { DeleteObject(d.font_s); }
                if let Ok(mut list) = pin_list().lock() {
                    list.retain(|(ha, _)| *ha != hwnd as usize);
                }
            }
            pin_persist_positions();
            DefWindowProcW(hwnd, msg, wp, lp)
        },
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

pub fn pinboard_create_window(folder: &str, x: i32, y: i32, w: i32, h: i32) -> HWND {
    unsafe {
        let cfg = card_cfg_load();
        let _ = cfg;
        let sc = GetDpiForWindow(GetForegroundWindow()) as f32 / 96.0;
        let scale = if sc > 0.3 { sc } else { 1.0 };
        let note = get_folder_note(folder);
        let title_s = format!("钉住备注 — {}", folder_title_name(folder));
        let wtitle = wide(&title_s);
        let cls = wide("FolderRemarkPinWnd");
        let lw = if w > 0 { w } else { (340.0 * scale).round() as i32 };
        let lh = if h > 0 { h } else { (218.0 * scale).round() as i32 };
        let d = Box::new(PinWinData {
            folder: note_norm_path(folder),
            note,
            hover_btn: 0,
            copied_until: 0,
            font_b: make_font((13.5 * scale).round() as i32, 700, "Microsoft YaHei UI"),
            font_ui: make_font((13.0 * scale).round() as i32, 400, "Microsoft YaHei UI"),
            font_s: make_font((12.0 * scale).round() as i32, 400, "Microsoft YaHei UI"),
        });
        let dptr = Box::into_raw(d);
        let exstyle = 0x0008 | 0x0080; // TOPMOST | TOOLWINDOW
        let hwnd = CreateWindowExW(exstyle, cls.as_ptr(), wtitle.as_ptr(), WS_POPUP | WS_THICKFRAME | WS_CLIPCHILDREN, x, y, lw, lh, null_mut(), null_mut(), GetModuleHandleW(null_mut()), null_mut());
        if hwnd.is_null() {
            drop(Box::from_raw(dptr));
            return null_mut();
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, dptr as isize);
        let corner: u32 = DWMWCP_ROUND;
        DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corner as *const u32 as *const c_void, 4);
        if let Ok(mut list) = pin_list().lock() {
            list.push((hwnd as usize, note_path_key(folder)));
        }
        ShowWindow(hwnd, 4); // SW_SHOWNOACTIVATE
        SetTimer(hwnd, TIMER_ANIM, 2000, null());
        pin_persist_positions();
        hwnd
    }
}

pub fn ensure_pin_class() {
    PIN_CLASS_ONCE.get_or_init(|| unsafe {
        let cls = wide("FolderRemarkPinWnd");
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0x0002_0000, // CS_DROPSHADOW
            wnd_proc: pin_wnd_proc as usize,
            cls_extra: 0, wnd_extra: 0,
            inst: GetModuleHandleW(null_mut()),
            icon: app_icon(false),
            cursor: LoadCursorW(null_mut(), IDC_ARROW as *const u16),
            background: null_mut(), menu_name: null(),
            class_name: cls.as_ptr(), icon_sm: app_icon(true),
        };
        RegisterClassExW(&wc);
        true
    });
}

/// 钉住一个文件夹备注（重复钉同一文件夹时直接把原窗口提到最前）
pub fn pin_folder_note(folder: &str) {
    ensure_pin_class();
    let key = note_path_key(folder);
    let mut existing_hwnd: HWND = null_mut();
    if let Ok(list) = pin_list().lock() {
        if let Some((ha, _)) = list.iter().find(|(_, k)| k == &key) {
            existing_hwnd = *ha as HWND;
        }
    }
    unsafe {
        if !existing_hwnd.is_null() {
            ShowWindow(existing_hwnd, SW_SHOW);
            BringWindowToTop(existing_hwnd);
            SetWindowPos(existing_hwnd, (-1isize) as HWND, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010);
            return;
        }
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        let mut cascade = PIN_CASCADE.get_or_init(|| Mutex::new(0)).lock().map(|mut n| { let v = *n; *n = (*n + 1) % 8; v }).unwrap_or(0) as i32;
        let step = (26.0 * cascade as f32) as i32;
        let x = (pt.x - (120.0 * cascade as f32 * 0.0) as i32 - 160 + step).clamp(8, (sw - 360).max(8));
        let y = (pt.y + 30 + step).clamp(8, (sh - 240).max(8));
        pinboard_create_window(folder, x, y, 0, 0);
    }
}

/// 启动时恢复上次未取消的钉住窗口
pub fn restore_pinned_windows() {
    let raw = reg_bin_get(SETTINGS_SUBKEY, "PinsBin").unwrap_or_default();
    let entries = decode_pins_bin(&raw);
    if entries.is_empty() { return; }
    ensure_pin_class();
    for (path, x, y, w, h) in entries {
        if !dir_is_valid(&path) { continue; }
        // 若恢复时已存在（例如消息重入）则跳过
        let key = note_path_key(&path);
        let exists = pin_list().lock().map(|l| l.iter().any(|(_, k)| k == &key)).unwrap_or(false);
        if !exists {
            pinboard_create_window(&path, x, y, w, h);
        }
    }
}

pub fn pinboard_refresh_theme() {
    if let Ok(list) = pin_list().lock() {
        for (ha, _) in list.iter() {
            unsafe { InvalidateRect(*ha as HWND, null(), 0); }
        }
    }
}

pub const WM_THEMECHANGE: u32 = 0x0031;

static PENDING_PINS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// 供悬停卡等其他线程调用：投递到主窗 UI 线程统一创建钉住便签窗
pub fn pin_folder_note_enqueue(folder: &str) {
    if folder.trim().is_empty() { return; }
    if let Ok(mut q) = PENDING_PINS.lock() {
        if q.iter().any(|x| note_paths_match(x, folder)) { return; }
        q.push(folder.to_string());
    }
    let mh = MAIN_HWND.load(Ordering::Relaxed) as HWND;
    if !mh.is_null() {
        unsafe { PostMessageW(mh, WM_APP_PIN_ADD, 0, 0); }
    }
}

/// 在主窗 UI 线程中排空待钉队列
pub fn pinboard_drain_pending() {
    let items: Vec<String> = match PENDING_PINS.lock() {
        Ok(mut q) => { let v = q.drain(..).collect(); v }
        Err(_) => Vec::new(),
    };
    for p in items { pin_folder_note(&p); }
}