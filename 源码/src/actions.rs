use crate::*;

pub fn set_dark_mode(st: &mut State, on: bool, persist: bool, animate: bool) {
    let old = is_dark_mode();
    if animate && old != on {
        THEME_PREV_DARK.store(old, std::sync::atomic::Ordering::Relaxed);
        THEME_PERMILLE.store(0, std::sync::atomic::Ordering::Relaxed);
    } else if !animate {
        THEME_PERMILLE.store(1000, std::sync::atomic::Ordering::Relaxed);
    }
    DARK_MODE.store(on, std::sync::atomic::Ordering::Relaxed);
    if persist {
        reg_dword_set(SETTINGS_SUBKEY, "DarkMode", if on { 1 } else { 0 });
    }
    if animate {
        st.start_switch_anim(BTN_DARK_MODE, old);
        st.ensure_timer();
    }
    st.layout();
    unsafe {
        let dark_attr: u32 = if on { 1 } else { 0 };
        if !st.hwnd.is_null() {
            DwmSetWindowAttribute(st.hwnd, 20, &dark_attr as *const u32 as *const c_void, 4);
            InvalidateRect(st.hwnd, std::ptr::null(), 0);
            UpdateWindow(st.hwnd);
        }
        if !st.edit.is_null() {
            InvalidateRect(st.edit, std::ptr::null(), 1);
            UpdateWindow(st.edit);
        }
        // 同步刷新同进程内打开的编辑小窗与悬浮卡片窗口
        for cls_name in ["FolderRemarkEditorWnd", "FolderRemarkHoverCard", "FolderRemarkPinWnd", "FolderRemarkQuickPickWnd"] {
            let wc = wide(cls_name);
            let mut h = FindWindowExW(std::ptr::null_mut(), std::ptr::null_mut(), wc.as_ptr(), std::ptr::null());
            while !h.is_null() {
                DwmSetWindowAttribute(h, 20, &dark_attr as *const u32 as *const c_void, 4);
                PostMessageW(h, WM_THEMECHANGE, 0, 0);
                InvalidateRect(h, std::ptr::null(), 0);
                UpdateWindow(h);
                h = FindWindowExW(std::ptr::null_mut(), h, wc.as_ptr(), std::ptr::null());
            }
        }
    }
}

/// 开启/关闭右键菜单：Win11 且有伴生组件时走应用扩展（提权一次），否则回退传统注册表菜单
pub fn start_menu_change(st: &mut State, install: bool) {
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

pub fn on_menu_done(st: &mut State, wp: usize, lp: isize) {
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

pub fn toggle_menu(st: &mut State) {
    if st.menu_busy {
        return;
    }
    start_menu_change(st, !st.menu_on);
}

pub fn toggle_path(st: &mut State) {
    let old_on = st.path_on;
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
    if st.path_on != old_on {
        st.start_switch_anim(BTN_ROW_PATH, old_on);
    }
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

pub fn toggle_autostart(st: &mut State) {
    let old_on = st.autostart_on;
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
    st.start_switch_anim(BTN_ROW_AUTOSTART, old_on);
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

/// 插件数量变化后只重建布局/命中区（窗口尺寸固定）
pub fn relayout(st: &mut State) {
    st.hover = None;
    st.pressed = None;
    st.layout();
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

/// 切页：清理悬停/录制状态并按当前页重建按钮布局，同时触发导航指示条滑动与入场微动效
pub fn switch_page(st: &mut State, page: Page) {
    if st.page == page {
        return;
    }
    st.page = page;
    st.hover = None;
    st.pressed = None;
    st.status.clear();
    st.status_ok = true;
    if st.recording.is_some() {
        st.recording = None;
        st.status = "已取消录制".to_string();
        st.status_ok = true;
    }
    st.rec_state = 0;
    st.rec_preview = None;
    st.rec_msg.clear();
    st.rec_flash_until = 0;
    st.rec_flash_slot = None;
    st.plugin_scroll = 0;
    st.ov_scroll = 0;
    st.ap_scroll = 0;
    sync_overview_search_box(st);
    st.nav_bar_from = if st.nav_bar_pos > 0.0 { st.nav_bar_pos } else { st.px(NAV_TOP) as f32 + st.px(NAV_H) as f32 / 2.0 };
    st.nav_bar_t = 0.0;
    st.page_anim_t = 0.0;
    st.ensure_timer();
    st.layout();
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

pub fn hide_main_to_tray(st: &mut State) {
    unsafe { ShowWindow(st.hwnd, SW_HIDE); }
    st.hover = None;
    st.pressed = None;
    st.recording = None;
    st.rec_preview = None;
    st.rec_state = 0;
}

pub fn show_main_window(st: &mut State) {
    st.recording = None;
    st.rec_preview = None;
    st.rec_state = 0;
    unsafe {
        ShowWindow(st.hwnd, SW_SHOW);
        ShowWindow(st.hwnd, SW_RESTORE);
        SetForegroundWindow(st.hwnd);
        InvalidateRect(st.hwnd, null(), 0);
    }
}

/// 延后销毁窗口：避免在持有 &mut State 的调用栈里同步 DestroyWindow 重入窗口过程
pub fn request_destroy(hwnd: HWND) {
    unsafe { PostMessageW(hwnd, WM_APP_DESTROY, 0, 0); }
}

pub fn close_or_hide(st: &mut State) {
    if st.mode == Mode::Config {
        hide_main_to_tray(st);
    } else {
        request_destroy(st.hwnd);
    }
}

pub fn toggle_record(st: &mut State, slot: ScSlot) {
    st.rec_preview = None;
    st.rec_state = 0;
    st.rec_msg.clear();
    st.rec_flash_until = 0;
    st.rec_flash_slot = None;
    if st.recording == Some(slot) {
        st.recording = None;
        st.status = "已取消录制".to_string();
        st.status_ok = true;
    } else {
        st.recording = Some(slot);
        st.status = format!("正在录制「{}」：按下新快捷键，Esc 取消", slot_title(slot));
        st.status_ok = true;
    }
    st.layout();
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

pub fn reset_shortcuts(st: &mut State) {
    for (slot, key) in [(ScSlot::Save, sc_save_default()), (ScSlot::Cancel, sc_cancel_default()), (ScSlot::Delete, sc_delete_default()), (ScSlot::Quick, sc_quick_default())] {
        let _ = save_shortcut(slot, &key);
    }
    st.sc_save = sc_save_default();
    st.sc_cancel = sc_cancel_default();
    st.sc_delete = sc_delete_default();
    st.sc_quick = sc_quick_default();
    rebind_quick_hotkey(st.hwnd, st.sc_quick);
    st.recording = None;
    st.rec_preview = None;
    st.rec_state = 0;
    st.rec_msg.clear();
    st.sc_reset_until = st.now_ms() + 1500;
    st.status = "已恢复默认快捷键（含快捷搜索 Alt + Q）".to_string();
    st.status_ok = true;
    st.ensure_timer();
    st.layout();
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

/// 录制态按键处理（返回 true 表示已消费）：修饰键实时点亮键帽；非法/冲突就地变红或琥珀；成功绿色确认
pub fn handle_record_key(st: &mut State, vk: u32) -> bool {
    let slot = match st.recording {
        Some(s) => s,
        None => return false,
    };
    let (mut c, mut a, mut s) = mods_down();
    if matches!(vk, 0x10 | 0xA0 | 0xA1) { s = true; }
    if matches!(vk, 0x11 | 0xA2 | 0xA3) { c = true; }
    if matches!(vk, 0x12 | 0xA4 | 0xA5) { a = true; }
    if is_modifier_vk(vk) {
        st.rec_preview = Some(ScKey { ctrl: c, alt: a, shift: s, vk: 0 });
        st.rec_state = 0;
        st.rec_msg.clear();
        st.ensure_timer();
        st.layout();
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return true;
    }
    if vk == 27 && !c && !a && !s {
        st.recording = None;
        st.rec_preview = None;
        st.rec_state = 0;
        st.rec_msg.clear();
        st.rec_flash_until = 0;
        st.rec_flash_slot = None;
        st.status = "已取消录制".to_string();
        st.status_ok = true;
        st.layout();
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return true;
    }
    if vk_to_name(vk).is_none() {
        return true;
    }
    let key = ScKey { ctrl: c, alt: a, shift: s, vk };
    if !shortcut_valid(&key) {
        st.rec_state = 1;
        st.rec_bad_key = Some(key);
        st.rec_preview = None;
        st.rec_flash_slot = Some(slot);
        st.rec_flash_until = st.now_ms() + 1800;
        st.rec_msg = "该键需搭配 Ctrl 或 Alt（Esc、F1–F12 可单按）".to_string();
        st.status = "该键会抢占文字输入：请搭配 Ctrl 或 Alt（Esc / F1–F12 可单按）".to_string();
        st.status_ok = false;
        st.ensure_timer();
        st.layout();
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return true;
    }
    if let Some(other) = shortcut_conflict(st, slot, &key) {
        st.rec_state = 2;
        st.rec_bad_key = Some(key);
        st.rec_preview = None;
        st.rec_flash_slot = Some(slot);
        st.rec_flash_until = st.now_ms() + 2000;
        st.rec_msg = format!("与「{}」冲突，请换一个", other);
        st.status = format!("与「{}」快捷键冲突，请换一个", other);
        st.status_ok = false;
        st.ensure_timer();
        st.layout();
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return true;
    }
    if !save_shortcut(slot, &key) {
        st.rec_state = 1;
        st.rec_msg = "保存失败：无法写入注册表".to_string();
        st.status = "设置失败：无法写入注册表".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return true;
    }
    match slot {
        ScSlot::Save => st.sc_save = key,
        ScSlot::Cancel => st.sc_cancel = key,
        ScSlot::Delete => st.sc_delete = key,
        ScSlot::Quick => {
            st.sc_quick = key;
            rebind_quick_hotkey(st.hwnd, key);
        }
    }
    st.recording = None;
    st.rec_preview = None;
    st.rec_state = 3;
    st.rec_bad_key = None;
    st.rec_flash_slot = Some(slot);
    st.rec_flash_until = st.now_ms() + 1500;
    st.rec_msg = format!("已设为 {}", key.label());
    st.status = format!("「{}」快捷键已设为 {}", slot_title(slot), key.label());
    st.status_ok = true;
    st.ensure_timer();
    st.layout();
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
    true
}

/// 非录制态的快捷键分发（主界面 / 编辑小窗 / 编辑框共用）
pub fn handle_window_shortcut(st: &mut State, vk: u32) -> bool {
    if st.mode == Mode::Editor {
        // 删除确认态下 Esc 优先只取消删除确认，不误关小窗
        if vk == 27 && st.del_armed_until != 0 {
            st.del_armed_until = 0;
            st.status = "已取消删除确认（备注未删除）".to_string();
            st.status_ok = true;
            st.ensure_timer();
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
            return true;
        }
        if st.close_pending_at != 0 {
            return true;
        }
        if shortcut_matches(st, ScSlot::Save, vk) {
            on_button(st, BTN_SAVE);
            return true;
        }
        if shortcut_matches(st, ScSlot::Cancel, vk) {
            on_button(st, BTN_CANCEL);
            return true;
        }
        if shortcut_matches(st, ScSlot::Delete, vk) && (st.note_exists || st.del_armed_until > st.now_ms()) {
            on_button(st, BTN_DELETE);
            return true;
        }
        return false;
    }
    if shortcut_matches(st, ScSlot::Quick, vk) {
        quickpick_toggle(st);
        return true;
    }
    if shortcut_matches(st, ScSlot::Cancel, vk) {
        hide_main_to_tray(st);
        return true;
    }
    false
}

pub fn tray_add(st: &mut State) {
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

pub fn tray_remove(st: &mut State) {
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

pub fn tray_popup_menu(st: &mut State) {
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

pub fn import_plugin_from(st: &mut State, src: &str) {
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

pub fn import_plugin_file(st: &mut State) {
    if let Some(path) = pick_plugin_file(st.hwnd) {
        import_plugin_from(st, &path);
    }
}

pub fn import_plugin_folder(st: &mut State) {
    if let Some(dir) = pick_plugin_folder(st.hwnd) {
        import_plugin_from(st, &dir);
    }
}

pub fn adjust_hover_delay(st: &mut State, plus: bool) {
    if !st.explorer_on {
        st.status = "悬停显示备注当前已关闭：请先开启第一行「资源管理器悬停显示备注」再调整延迟".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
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

pub fn toggle_plugin(st: &mut State, idx: usize) {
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
    st.start_switch_anim(BTN_PLUGIN_BASE + idx as u32, on);
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

pub fn toggle_close_after_save(st: &mut State) {
    let want = !st.close_after_save;
    if reg_dword_set(SETTINGS_SUBKEY, REG_VALUE_CLOSE_AFTER_SAVE, if want { 1 } else { 0 }) {
        let old = st.close_after_save;
        st.close_after_save = want;
        st.status = if want {
            "已开启：保存打勾动画后关闭小窗（删除仍保留供撤销）".to_string()
        } else {
            "已关闭：保存后留在编辑页并提示".to_string()
        };
        st.status_ok = true;
        st.start_switch_anim(BTN_ROW_CLOSESAVE, old);
    } else {
        st.status = "设置失败：无法写入注册表".to_string();
        st.status_ok = false;
    }
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

pub fn toggle_explorer_row(st: &mut State) {
    let turn_on = !st.explorer_on;
    if !reg_dword_set(SETTINGS_SUBKEY, REG_VALUE_NOTE_CARD, if turn_on { 1 } else { 0 }) {
        st.status = "设置失败：无法写入注册表".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    let old = st.explorer_on;
    st.explorer_on = turn_on;
    HOVER_NOTE_ON.store(turn_on, Ordering::SeqCst);
    let _ = sync_explorer_infotip();
    st.status = if turn_on {
        "已开启资源管理器悬停备注卡片（内置）".to_string()
    } else {
        "已关闭资源管理器悬停备注卡片（下方识别延迟已联动禁用）".to_string()
    };
    st.status_ok = true;
    st.start_switch_anim(BTN_ROW_EXPLORER, old);
    st.ensure_timer();
    st.layout();
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

/// 低调移除插件：不弹模态确认框，移除 HKCU 登记后在列表底部给出 6 秒「撤销」（源文件从不删除）
pub fn remove_plugin_at(st: &mut State, idx: usize) {
    let (name, path, was_on) = match st.plugins.get(idx) {
        Some(p) => (p.name.clone(), p.path.clone(), p.on),
        None => return,
    };
    if let Err(e) = plugin_remove(&name) {
        st.status = e;
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    st.plugin_undo = Some((name.clone(), path, was_on, st.now_ms() + 6000));
    st.plugin_detail_idx = None;
    st.plugin_detail_prog = 0.0;
    st.plugins = plugin_list();
    st.hover = None;
    st.pressed = None;
    st.status = format!("已移除插件：{}（源文件未删除，可在下方撤销）", name);
    st.status_ok = true;
    st.ensure_timer();
    st.layout();
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

/// 撤销移除插件：按备份的 Path / On 值恢复原 HKCU 注册项（若原本开启则重新拉起）
pub fn undo_remove_plugin(st: &mut State) {
    let now = st.now_ms();
    if let Some((name, path, was_on, until)) = st.plugin_undo.take() {
        if until > now {
            let sub = plugin_subkey(&name);
            reg_sz_set(&sub, "Path", &path);
            reg_dword_set(&sub, "On", if was_on { 1 } else { 0 });
            if was_on {
                let _ = plugin_spawn(&path);
            }
            st.status = format!("已撤销移除，插件「{}」已恢复", name);
            st.status_ok = true;
        }
    }
    st.plugins = plugin_list();
    relayout(st);
}

/// 导入插件下拉菜单：把原来的「导入文件」「导入文件夹」两个按钮收成一个菜单按钮
pub fn import_plugin_menu(st: &mut State) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let f = wide("从文件导入（.exe / .py）…");
        let d = wide("从文件夹导入…");
        AppendMenuW(menu, 0, BTN_PLUGIN_FILE as usize, f.as_ptr());
        AppendMenuW(menu, 0, BTN_PLUGIN_DIR as usize, d.as_ptr());
        let mut pt = if let Some(b) = st.buttons.iter().find(|b| b.id == BTN_PLUGIN_FILE) {
            POINT { x: b.x, y: b.y + b.h + 4 }
        } else {
            POINT { x: 0, y: 0 }
        };
        ClientToScreen(st.hwnd, &mut pt);
        SetForegroundWindow(st.hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD, pt.x, pt.y, 0, st.hwnd, null());
        DestroyMenu(menu);
        PostMessageW(st.hwnd, WM_NULL, 0, 0);
        if cmd as u32 == BTN_PLUGIN_FILE {
            import_plugin_file(st);
        } else if cmd as u32 == BTN_PLUGIN_DIR {
            import_plugin_folder(st);
        }
    }
}

