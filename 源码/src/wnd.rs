use crate::*;

/// 无系统标题栏时的拖动区判定：顶部拖动带内且不压在自绘窗口按钮上则按标题栏处理
/// 纯函数：按窗口外框内坐标计算边框缩放命中码（便于单元测试与复用）
pub fn resize_border_hit(px: i32, py: i32, ww: i32, wh: i32, border: i32, corner: i32) -> isize {
    if px < 0 || py < 0 || px >= ww || py >= wh { return -1; } // -1 表示不在窗口内
    let on_l = px < border;
    let on_r = px >= ww - border;
    let on_t = py < border;
    let on_b = py >= wh - border;
    let in_cl = px < corner;
    let in_cr = px >= ww - corner;
    let in_ct = py < corner;
    let in_cb = py >= wh - corner;
    if (on_t && on_l) || (in_ct && in_cl) { return HTTOPLEFT; }
    if (on_t && on_r) || (in_ct && in_cr) { return HTTOPRIGHT; }
    if (on_b && on_l) || (in_cb && in_cl) { return HTBOTTOMLEFT; }
    if (on_b && on_r) || (in_cb && in_cr) { return HTBOTTOMRIGHT; }
    if on_l { return HTLEFT; }
    if on_r { return HTRIGHT; }
    if on_t { return HTTOP; }
    if on_b { return HTBOTTOM; }
    HTCLIENT
}

/// 无边框窗口命中测试：以窗口外框为基准做宽边框热区（默认 9px 边 / 13px 角），
/// 返回 HTLEFT 等非客户区码交给 Windows 原生缩放循环，光标自动变成双向缩放箭头。
pub fn hit_test_drag(st: &State, lp: isize) -> isize {
    unsafe {
        let sx = (lp & 0xFFFF) as i16 as i32;
        let sy = ((lp >> 16) & 0xFFFF) as i16 as i32;
        let mut wrc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(st.hwnd, &mut wrc);
        let ww = (wrc.right - wrc.left).max(1);
        let wh = (wrc.bottom - wrc.top).max(1);
        let px = sx - wrc.left;
        let py = sy - wrc.top;

        // 最大化时不允许边框拉伸，标题栏仍可拖动还原
        if IsZoomed(st.hwnd) == 0 {
            let bpx = ((9.0 * st.scale).round() as i32).max(6);
            let corner = ((13.0 * st.scale).round() as i32).max(10);
            let h = resize_border_hit(px, py, ww, wh, bpx, corner);
            if h != HTCLIENT && h != -1 { return h; }
        }
        if px < 0 || py < 0 || px >= ww || py >= wh { return HTCLIENT; }

        let drag_h = st.px(if st.mode == Mode::Editor { DRAG_H_EDITOR } else { DRAG_H_MAIN });
        if py >= drag_h { return HTCLIENT; }
        // 标题带内压在任意可见自绘按钮（含最小化/关闭/复制链接）上时不触发窗口拖动
        let cl_x = px;
        let cl_y = py;
        for b in st.buttons.iter() {
            if b.visible && cl_x >= b.x && cl_x < b.x + b.w && cl_y >= b.y && cl_y < b.y + b.h {
                return HTCLIENT;
            }
        }
        HTCAPTION
    }
}

static OV_SEARCH_OLD_PROC: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// 总览搜索框键盘：Esc 清空或退出焦点，↑↓ 选择条目并保持滚动可见，Enter 打开对应目录编辑小窗
pub extern "system" fn ov_search_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    if msg == 0x0014 {
        // WM_ERASEBKGND：显式按当前主题色擦除，避免主题化 EDIT 在深色模式下用白底覆盖
        unsafe {
            let mut cr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetClientRect(hwnd, &mut cr);
            FillRect(wp as HDC, &cr, cached_brush(C_INPUT_BG()));
        }
        return 1;
    }
    let sp = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut State;
    if !sp.is_null() && msg == WM_KEYDOWN {
        let st = unsafe { &mut *sp };
        let vk = wp as u32;
        if vk == 0x1B {
            if !st.ov_filter_tag.is_empty() || st.ov_backlinks_mode.is_some() {
                st.ov_filter_tag.clear();
                st.ov_backlinks_mode = None;
                st.ov_scroll = 0;
                st.layout();
                unsafe { InvalidateRect(st.hwnd, null(), 0); }
            } else if unsafe { GetWindowTextLengthW(hwnd) } > 0 {
                let e = wide("");
                unsafe { SendMessageW(hwnd, WM_SETTEXT, 0, e.as_ptr() as isize); }
            } else {
                unsafe { SetFocus(st.hwnd); }
            }
            return 0;
        }
        if vk == 0x28 || vk == 0x26 {
            let items = overview_filtered_items(st);
            if !items.is_empty() {
                let cur = items.iter().position(|it| note_paths_match(&it.path, &st.ov_sel_path)).map(|v| v as i32).unwrap_or(-1);
                let ni = if vk == 0x28 { (cur + 1).min(items.len() as i32 - 1) } else { (cur - 1).max(0) }.max(0);
                let vis = overview_metrics(st.cw, st.ch, st.scale).vis_slots.max(1) as i32;
                let start = st.ov_scroll as i32;
                if ni < start { st.ov_scroll = ni as usize; }
                else if ni >= start + vis { st.ov_scroll = (ni - vis + 1) as usize; }
                st.ov_sel_path = items[ni as usize].path.clone();
                st.layout();
                unsafe { InvalidateRect(st.hwnd, null(), 0); }
            }
            return 0;
        }
        if vk == 0x0D {
            let items = overview_filtered_items(st);
            if let Some(it) = items.iter().find(|it| note_paths_match(&it.path, &st.ov_sel_path)).or_else(|| items.first()) {
                overview_open_editor(&it.path);
            }
            return 0;
        }
    }
    unsafe { CallWindowProcW(OV_SEARCH_OLD_PROC.load(Ordering::Relaxed), hwnd, msg, wp, lp) }
}

pub extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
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
        WM_GETMINMAXINFO => {
            unsafe {
                let mmi = &mut *(lp as *mut MINMAXINFO);
                if st.mode == Mode::Editor {
                    mmi.pt_min_track_size.x = (ED_MIN_W * st.scale).round() as i32;
                    mmi.pt_min_track_size.y = (ED_MIN_H * st.scale).round() as i32;
                } else {
                    mmi.pt_min_track_size.x = (WIN_MIN_W * st.scale).round() as i32;
                    mmi.pt_min_track_size.y = (WIN_MIN_H * st.scale).round() as i32;
                }
                // 最大化与最大拖拽尺寸贴合当前显示器工作区（避免压任务栏/越出屏幕）
                let hm = MonitorFromWindow(hwnd, 2);
                if !hm.is_null() {
                    let mut mi = MONITORINFO {
                        cb_size: std::mem::size_of::<MONITORINFO>() as u32,
                        rc_monitor: RECT { left: 0, top: 0, right: 0, bottom: 0 },
                        rc_work: RECT { left: 0, top: 0, right: 0, bottom: 0 },
                        dw_flags: 0,
                    };
                    if GetMonitorInfoW(hm, &mut mi) != 0 {
                        mmi.pt_max_position.x = mi.rc_work.left;
                        mmi.pt_max_position.y = mi.rc_work.top;
                        mmi.pt_max_size.x = mi.rc_work.right - mi.rc_work.left;
                        mmi.pt_max_size.y = mi.rc_work.bottom - mi.rc_work.top;
                        mmi.pt_max_track_size.x = mi.rc_work.right - mi.rc_work.left;
                        mmi.pt_max_track_size.y = mi.rc_work.bottom - mi.rc_work.top;
                    }
                }
            }
            0
        }
        WM_NCCALCSIZE => {
            // 无边框自绘窗口：客户区覆盖整个外框，消除原生厚边框白条/黑边，同时保留 WS_THICKFRAME 原生缩放能力
            if wp != 0 { 0 } else { unsafe { DefWindowProcW(hwnd, msg, wp, lp) } }
        }
        WM_SIZE => {
            if wp != 1 {
                unsafe {
                    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    GetClientRect(hwnd, &mut rc);
                    let nw = rc.right.max(1);
                    let nh = rc.bottom.max(1);
                    if nw != st.cw || nh != st.ch {
                        st.cw = nw;
                        st.ch = nh;
                        st.layout();
                        if st.mode == Mode::Editor && !st.edit.is_null() {
                            let er = st.editor_edit;
                            MoveWindow(st.edit, er.left, er.top, er.right - er.left, er.bottom - er.top, 1);
                        }
                    }
                    InvalidateRect(hwnd, null(), 0);
                }
            }
            0
        }
        WM_EXITSIZEMOVE => {
            unsafe {
                let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                GetClientRect(hwnd, &mut rc);
                let lw = ((rc.right as f32 / st.scale).round() as u32).max(320);
                let lh = ((rc.bottom as f32 / st.scale).round() as u32).max(240);
                if st.mode == Mode::Editor {
                    reg_dword_set(SETTINGS_SUBKEY, "EdWinW", lw);
                    reg_dword_set(SETTINGS_SUBKEY, "EdWinH", lh);
                } else if st.mode == Mode::Config {
                    reg_dword_set(SETTINGS_SUBKEY, "MainWinW", lw);
                    reg_dword_set(SETTINGS_SUBKEY, "MainWinH", lh);
                }
            }
            0
        }
        WM_HOTKEY => {
            if wp as i32 == HOTKEY_QUICK_ID {
                quickpick_toggle(st);
            }
            0
        }
        WM_APP_QUICK_TOGGLE => {
            quickpick_toggle(st);
            0
        }
        WM_APP_PIN_ADD => {
            pinboard_drain_pending();
            0
        }
        WM_APP_INDEX_DONE => {
            st.layout();
            unsafe { InvalidateRect(hwnd, null(), 0); }
            0
        }
        WM_THEMECHANGE => {
            pinboard_refresh_theme();
            unsafe { InvalidateRect(hwnd, null(), 0); }
            0
        }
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
                }
                if !st.back_dc.is_null() && (st.back_bmp.is_null() || st.back_w != bw || st.back_h != bh) {
                    if !st.back_bmp.is_null() {
                        if !st.back_old.is_null() { SelectObject(st.back_dc, st.back_old); }
                        DeleteObject(st.back_bmp);
                        st.back_bmp = null_mut();
                        st.back_old = null_mut();
                    }
                    st.back_bmp = CreateCompatibleBitmap(hdc, bw, bh);
                    if !st.back_bmp.is_null() {
                        st.back_old = SelectObject(st.back_dc, st.back_bmp);
                        st.back_w = bw;
                        st.back_h = bh;
                    }
                }
                if !st.back_dc.is_null() && !st.back_bmp.is_null() {
                    with_gp(st.back_dc, || draw_ui(st, st.back_dc));
                    // 只把系统标记的脏矩形贴回屏幕，局部悬停重绘时像素拷贝量从整窗降为几个按钮区域
                    let r = ps.rc_paint;
                    let l = r.left.clamp(0, bw - 1);
                    let t = r.top.clamp(0, bh - 1);
                    let rr = r.right.clamp(l + 1, bw);
                    let bb = r.bottom.clamp(t + 1, bh);
                    BitBlt(hdc, l, t, rr - l, bb - t, st.back_dc, l, t, 0x00CC0020 /*SRCCOPY*/);
                } else {
                    with_gp(hdc, || draw_ui(st, hdc));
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
            st.mouse_x = x;
            st.mouse_y = y;
            let h = st.hit(x, y);
            if h != st.hover {
                let old_h = st.hover;
                st.hover = h;
                unsafe {
                    let mut ok = true;
                    for idx in [old_h, h] {
                        if let Some(i) = idx {
                            if let Some(b) = st.buttons.get(i) {
                                let rc = RECT { left: b.x - 3, top: b.y - 3, right: b.x + b.w + 3, bottom: b.y + b.h + 3 };
                                InvalidateRect(hwnd, &rc, 0);
                            } else {
                                ok = false;
                            }
                        }
                    }
                    if !ok { InvalidateRect(hwnd, null(), 0); }
                }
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
            if let Some(i) = st.hover {
                st.hover = None;
                unsafe {
                    if let Some(b) = st.buttons.get(i) {
                        let rc = RECT { left: b.x - 3, top: b.y - 3, right: b.x + b.w + 3, bottom: b.y + b.h + 3 };
                        InvalidateRect(hwnd, &rc, 0);
                    } else {
                        InvalidateRect(hwnd, null(), 0);
                    }
                }
            }
            0
        }
        WM_TIMER => {
            if wp == TIMER_ANIM {
                on_timer_tick(st);
            }
            0
        }
        WM_APP_THEME => {
            if lp == 0x4644_524B && (wp == 0 || wp == 1) && (wp == 1) != is_dark_mode() {
                set_dark_mode(st, wp == 1, false, true);
            }
            0
        }
        WM_SETTINGCHANGE => {
            if reg_dword_get(SETTINGS_SUBKEY, "DarkMode").is_none() {
                let sys = system_dark_mode();
                if sys != is_dark_mode() {
                    set_dark_mode(st, sys, false, true);
                }
            }
            0
        }
        WM_KEYUP => {
            let vk = wp as u32;
            if st.recording.is_some() && is_modifier_vk(vk) {
                let (mut c, mut a, mut s) = mods_down();
                if matches!(vk, 0x10 | 0xA0 | 0xA1) { s = false; }
                if matches!(vk, 0x11 | 0xA2 | 0xA3) { c = false; }
                if matches!(vk, 0x12 | 0xA4 | 0xA5) { a = false; }
                st.rec_preview = if c || a || s { Some(ScKey { ctrl: c, alt: a, shift: s, vk: 0 }) } else { None };
                unsafe { InvalidateRect(hwnd, null(), 0); }
            }
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wp >> 16) & 0xFFFF) as i16 as i32;
            if st.mode == Mode::Config && st.page == Page::Startup && st.plugin_max_scroll > 0 {
                let step = st.px(68.0);
                st.plugin_scroll = (st.plugin_scroll - delta.signum() * step).clamp(0, st.plugin_max_scroll);
                st.layout();
                unsafe { InvalidateRect(hwnd, null(), 0); }
            } else if st.mode == Mode::Config && st.page == Page::Overview {
                st.ov_scroll = if delta > 0 { st.ov_scroll.saturating_sub(2) } else { st.ov_scroll + 2 };
                st.layout();
                unsafe { InvalidateRect(hwnd, null(), 0); }
            } else if st.mode == Mode::Config && st.page == Page::Appearance {
                st.ap_scroll = if delta > 0 { st.ap_scroll.saturating_sub(1) } else { st.ap_scroll + 1 };
                st.layout();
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
                st.rec_state = 0;
                st.rec_preview = None;
                st.rec_msg.clear();
                st.rec_flash_until = 0;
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
            let matched = match (pressed, up) {
                (Some(pi), Some(ui)) if pi < st.buttons.len() && ui < st.buttons.len() => {
                    if pi == ui || st.buttons[pi].id == st.buttons[ui].id { Some(ui) } else { None }
                }
                _ => None,
            };
            if let Some(i) = matched {
                st.click_x = x;
                st.click_y = y;
                let id = st.buttons[i].id;
                on_button(st, id);
            } else {
                unsafe { InvalidateRect(hwnd, null(), 0); }
            }
            0
        }
        WM_SETCURSOR => {
            if (lp & 0xFFFF) as u32 == 1 /*HTCLIENT*/ {
                let dis_step = !st.explorer_on && st.hover.and_then(|i| st.buttons.get(i)).map(|b| b.id == BTN_HOVER_MINUS || b.id == BTN_HOVER_PLUS).unwrap_or(false);
                if st.hover.is_some() && !dis_step {
                    unsafe { SetCursor(st.hand_cursor); }
                    return 1;
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_CTLCOLOREDIT => {
            let hdc = wp as HDC;
            unsafe {
                SetBkColor(hdc, C_INPUT_BG());
                SetTextColor(hdc, C_TEXT());
            }
            cached_brush(C_INPUT_BG()) as isize
        }
        WM_COMMAND => {
            let id = (wp & 0xFFFF) as u32;
            let code = ((wp >> 16) & 0xFFFF) as u32;
            if st.mode == Mode::Editor && id == 1 && !st.edit.is_null() {
                match code {
                    0x0300 => {
                        // EN_CHANGE：按保存时同样的空白折叠规则统计字数，保证与实际保存一致
                        let n = sanitize_note(&get_edit_text(st.edit)).chars().count();
                        st.note_len = n;
                        editor_refresh_aux(st);
                        st.layout();
                        unsafe { InvalidateRect(hwnd, null(), 0); }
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
            } else if st.mode == Mode::Config && id == 2 && !st.ov_search.is_null() {
                match code {
                    0x0300 => {
                        st.ov_scroll = 0;
                        st.ov_backlinks_mode = None;
                        st.layout();
                        unsafe { InvalidateRect(hwnd, null(), 0); }
                    }
                    0x0100 => {
                        st.ov_search_focused = true;
                        unsafe { InvalidateRect(hwnd, null(), 0); }
                    }
                    0x0200 => {
                        st.ov_search_focused = false;
                        unsafe { InvalidateRect(hwnd, null(), 0); }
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
            if st.timer_on {
                unsafe { KillTimer(hwnd, TIMER_ANIM); }
                st.timer_on = false;
            }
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

/// 按当前屏幕工作区与 DPI 计算固定窗口逻辑尺寸：默认 900×600，工作区放不下时等比缩小（有下限）
pub fn initial_window_size(scale: f32) -> (f32, f32) {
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

// 内嵌应用图标（icon.rc 中资源 ID = 1，由 build.cmd 通过 rc.exe 嵌入）

pub fn run_gui(mode: Mode, folder: String, exe: String, exe_dir: String, start_hidden: bool) {
    unsafe {
        SetProcessDPIAware();
        timeBeginPeriod(1); // 将系统计时器分辨率提至 1ms，避免 16ms 定时器被量化成 31.25ms 造成掉帧
        let mut gp_token: usize = 0;
        let gp_in = GdiplusStartupInput { version: 1, debug_event_callback: null(), suppress_background_thread: 0, suppress_external_codecs: 0 };
        GdiplusStartup(&mut gp_token, &gp_in, null_mut());
        let init_dark = reg_dword_get(SETTINGS_SUBKEY, "DarkMode").map(|v| v != 0).unwrap_or_else(system_dark_mode);
        DARK_MODE.store(init_dark, std::sync::atomic::Ordering::Relaxed);
        THEME_PREV_DARK.store(init_dark, std::sync::atomic::Ordering::Relaxed);
        THEME_PERMILLE.store(1000, std::sync::atomic::Ordering::Relaxed);
        init_language();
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
        let icon = app_icon(false);
        let icon_sm = app_icon(true);

        let class_str = if mode == Mode::Editor { "FolderRemarkEditorWnd" } else { "FolderRemarkMainWnd" };
        let class_name = wide(class_str);
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0x00020000 /*CS_DROPSHADOW*/,
            wnd_proc: wnd_proc as usize,
            cls_extra: 0, wnd_extra: 0, inst, icon, cursor: arrow,
            background: null_mut(), menu_name: null(), class_name: class_name.as_ptr(), icon_sm,
        };
        RegisterClassExW(&wc);

        let (logical_w, logical_h) = match mode {
            Mode::Editor => {
                let lw = reg_dword_get(SETTINGS_SUBKEY, "EdWinW").map(|v| (v as f32).clamp(ED_MIN_W, 1200.0)).unwrap_or(WIN_EDITOR_W);
                let lh = reg_dword_get(SETTINGS_SUBKEY, "EdWinH").map(|v| (v as f32).clamp(ED_MIN_H, 1400.0)).unwrap_or(WIN_EDITOR_H);
                (lw, lh)
            }
            Mode::Config => {
                let (bw, bh) = initial_window_size(scale);
                let lw = reg_dword_get(SETTINGS_SUBKEY, "MainWinW").map(|v| (v as f32).clamp(WIN_MIN_W, 2200.0)).unwrap_or(bw);
                let lh = reg_dword_get(SETTINGS_SUBKEY, "MainWinH").map(|v| (v as f32).clamp(WIN_MIN_H, 1600.0)).unwrap_or(bh);
                (lw, lh)
            }
        };
        let cw = (logical_w * scale).round() as i32;
        let ch = (logical_h * scale).round() as i32;
        let style = WS_POPUP | WS_MINIMIZEBOX | WS_CLIPCHILDREN | WS_THICKFRAME;
        let exstyle = WS_EX_APPWINDOW;
        let win_w = cw;
        let win_h = ch;
        let sx = GetSystemMetrics(SM_CXSCREEN);
        let sy = GetSystemMetrics(SM_CYSCREEN);
        let x = (sx - win_w) / 2;
        let y = (sy - win_h) / 2;

        // 只有主界面需要设置项与插件列表；右键小窗只加载快捷键
        let mut plugins0: Vec<Plugin> = Vec::new();
        let mut menu_on0 = false;
        if mode == Mode::Config {
            // 现代菜单是否安装：整段初始化只查一次（未安装时全表枚举较慢，原逻辑重复查了 3 次）
            let modern_ready = modern_menu_supported() && ctx_files_ready(&exe_dir);
            let ctx_inst = if modern_ready { ctx_pkg_installed() } else { false };
            // Win11 且应用扩展组件齐全时，清掉旧版留下的传统注册表项，避免与新菜单重复/状态混淆
            if modern_ready && !ctx_inst && menu_installed() {
                let _ = uninstall_menu();
            }
            if modern_ready && ctx_inst {
                ctx_pref_ensure_main();
            }
            plugin_migrate_legacy(&exe_dir);
            remove_legacy_hint_plugin();
            plugins0 = plugin_list();
            let _ = sync_explorer_infotip();
            menu_on0 = if modern_ready { ctx_inst } else { menu_installed() };
        }
        let taskbar_msg = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        let mcp_config = mcp_config_json(&exe);
        let mut st = Box::new(State {
            mode,
            page: if mode == Mode::Config { Page::Overview } else { Page::General },
            close_after_save: close_after_save_on(),
            recording: None,
            hover_delay: hover_delay_ms(),
            sc_save: load_shortcut(ScSlot::Save),
            sc_cancel: load_shortcut(ScSlot::Cancel),
            sc_delete: load_shortcut(ScSlot::Delete),
            sc_quick: load_shortcut(ScSlot::Quick),
            tray_added: false,
            tray_icon: icon_sm,
            wm_taskbar_created: taskbar_msg,
            mutex,
            back_dc: null_mut(), back_bmp: null_mut(), back_old: null_mut(), back_w: 0, back_h: 0,
            hwnd: null_mut(), edit: null_mut(), edit_old_proc: 0, inst,
            folder: folder.clone(), exe, exe_dir,
            scale, cw, ch,
            font_page: make_font((16.0 * scale).round() as i32, 700, "Microsoft YaHei UI"),
            font_ui: make_font((14.0 * scale).round() as i32, 400, "Microsoft YaHei UI"),
            font_small: make_font((12.5 * scale).round() as i32, 400, "Microsoft YaHei UI"),
            font_btn: make_font((14.0 * scale).round() as i32, 600, "Microsoft YaHei UI"),
            font_mono: make_font((11.5 * scale).round() as i32, 400, "Consolas"),
            font_mono_b: make_font((11.5 * scale).round() as i32, 700, "Consolas"),
            font_tiny: make_font((11.5 * scale).round() as i32, 400, "Microsoft YaHei UI"),
            mcp_config,
            edit_bg: CreateSolidBrush(C_INPUT_BG()),
            hand_cursor: hand, arrow_cursor: arrow,
            buttons: Vec::new(), hover: None, pressed: None, tracking: false,
            mouse_x: -1, mouse_y: -1,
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
            t0: std::time::Instant::now(), last_tick_ms: 0, timer_on: false,
            sw_phys: std::collections::HashMap::new(),
            path_drawer_open: false, path_drawer_prog: 0.0, path_copied_until: 0,
            delay_dim: if note_card_on() { 1.0 } else { 0.0 },
            nav_bar_pos: 0.0, nav_bar_from: 0.0, nav_bar_t: 1.0, page_anim_t: 1.0,
            plugin_scroll: 0, plugin_list_top: 0, plugin_list_bottom: 0, plugin_max_scroll: 0,
            plugin_detail_idx: None, plugin_detail_prog: 0.0,
            plugin_undo: None,
            rec_state: 0, rec_flash_until: 0, rec_flash_slot: None,
            rec_bad_key: None, rec_preview: None, rec_msg: String::new(),
            sc_reset_until: 0, mcp_copied_until: 0,
            del_armed_until: 0, undo_until: 0, undo_text: String::new(),
            save_anim_until: 0, close_pending_at: 0,
            ov_search: null_mut(), ov_search_focused: false, ov_scroll: 0, ov_sel_path: String::new(),
            ov_tab_undo: false, ov_filter_tag: String::new(), ov_stale_only: false, ov_backlinks_mode: None,
            ov_undo_sel_idx: None, ov_copy_until: 0,
            ap_tab: 0, ap_scroll: 0, ap_sel_key: String::new(),
            ai_prompt_copied_until: 0, click_x: -1, click_y: -1,
            ed_hist_chips: Vec::new(), ed_links_parsed: Vec::new(),
        });
        st.path_on = path_has_dir(&get_user_path().0, &st.exe_dir);
        st.nav_bar_pos = (st.px(NAV_TOP) + (page_index(st.page) as i32) * (st.px(NAV_H) + st.px(NAV_GAP)) + st.px(NAV_H) / 2) as f32;
        st.layout();

        let title_s = if mode == Mode::Editor { format!("{} — 编辑备注", folder_title_name(&folder)) } else { "文件夹备注".to_string() };
        let wt = wide(&title_s);
        let hwnd = CreateWindowExW(exstyle, class_name.as_ptr(), wt.as_ptr(), style, x, y, win_w, win_h, null_mut(), null_mut(), inst, null_mut());
        st.hwnd = hwnd;
        if !hwnd.is_null() { MAIN_HWND.store(hwnd as usize, Ordering::Relaxed); }
        if !hwnd.is_null() { let da: u32 = if is_dark_mode() { 1 } else { 0 }; DwmSetWindowAttribute(hwnd, 20, &da as *const u32 as *const c_void, 4); }
        // State 指针挂到窗口的 GWLP_USERDATA（替代全局 STATE_PTR）
        let st_ptr: *mut State = &mut *st as *mut State;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, st_ptr as isize);
        // 显式设置大小图标，保证任务栏 / Alt+Tab 使用应用图标
        SendMessageW(hwnd, 0x0080 /*WM_SETICON*/, 1 /*ICON_BIG*/, icon as isize);
        SendMessageW(hwnd, 0x0080 /*WM_SETICON*/, 0 /*ICON_SMALL*/, icon_sm as isize);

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
            editor_refresh_aux(&mut st);
            st.layout();
            let er2 = st.editor_edit;
            MoveWindow(edit, er2.left, er2.top, er2.right - er2.left, er2.bottom - er2.top, 1);
        }

        // 总览页内嵌搜索框（ID=2，初始隐藏，由 sync_overview_search_box 按页显隐与定位）
        if mode == Mode::Config {
            let ov_edit = CreateWindowExW(
                0,
                wide("EDIT").as_ptr(),
                null(),
                WS_CHILD | WS_TABSTOP | ES_AUTOHSCROLL,
                0, 0, 10, 10, hwnd, 2usize as HANDLE, inst, null_mut(),
            );
            st.ov_search = ov_edit;
            if !ov_edit.is_null() {
                SetWindowLongPtrW(ov_edit, GWLP_USERDATA, st_ptr as isize);
                SendMessageW(ov_edit, WM_SETFONT, st.font_ui as usize, 1);
                let cue = wide(tr("搜索备注内容、目录路径或 #标签…"));
                SendMessageW(ov_edit, EM_SETCUEBANNER, 1, cue.as_ptr() as isize);
                OV_SEARCH_OLD_PROC.store(SetWindowLongPtrW(ov_edit, GWLP_WNDPROC, ov_search_proc as usize as isize), Ordering::Relaxed);
            }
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
            // 已开启插件移到后台线程拉起，避免同步 CreateProcess 阻塞首屏（--startup 隐藏启动同样立即拉起）
            std::thread::spawn(|| plugin_start_enabled());
            HOVER_NOTE_ON.store((*raw).explorer_on, Ordering::SeqCst);
            start_hover_card_worker();
            rebind_quick_hotkey(hwnd, (*raw).sc_quick);
            start_double_ctrl_hook();
            restore_pinned_windows();
            let hval = hwnd as usize;
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(250));
                refresh_note_index_async(hval, true);
            });
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        GdiplusShutdown(gp_token);
        timeEndPeriod(1);
        // 进程退出，资源交给系统回收
        let _ = raw;
    }
}


