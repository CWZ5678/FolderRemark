use crate::*;

/// 16ms SetTimer 统一驱动的纯 GDI 动画推进与倒计时到期检查（空闲自动 KillTimer，零常驻开销）
pub fn on_timer_tick(st: &mut State) {
    let now = st.now_ms();
    let raw_dt = if st.last_tick_ms == 0 { 16.0 } else { now.saturating_sub(st.last_tick_ms) as f32 };
    st.last_tick_ms = now;
    let dt_ms = raw_dt.clamp(1.0, 64.0);
    let dt = dt_ms / 1000.0;
    let mut active = false;
    let mut layout_dirty = false;
    let mut repaint = false;
    let mut switches_moving = false;

    // 1) 弹簧开关物理（k=0.24, 阻尼 0.62：滑移带过冲回弹，圆钮宽度随速度拉伸）
    let mut targets: Vec<(u32, f32)> = Vec::new();
    if st.mode == Mode::Config {
        targets.push((BTN_DARK_MODE, if is_dark_mode() { 1.0 } else { 0.0 }));
        for b in &st.buttons {
            if !b.visible || b.kind != BtnKind::Row { continue; }
            match b.id {
                BTN_ROW_EXPLORER => targets.push((b.id, if st.explorer_on { 1.0 } else { 0.0 })),
                BTN_ROW_MENU => targets.push((b.id, if st.menu_on { 1.0 } else { 0.0 })),
                BTN_ROW_PATH => targets.push((b.id, if st.path_on { 1.0 } else { 0.0 })),
                BTN_ROW_CLOSESAVE => targets.push((b.id, if st.close_after_save { 1.0 } else { 0.0 })),
                BTN_ROW_AUTOSTART => targets.push((b.id, if st.autostart_on { 1.0 } else { 0.0 })),
                id if id >= BTN_PLUGIN_BASE && id < BTN_NAV_BASE => {
                    if let Some(p) = st.plugins.get((id - BTN_PLUGIN_BASE) as usize) {
                        targets.push((id, if p.on { 1.0 } else { 0.0 }));
                    }
                }
                _ => {}
            }
        }
    }
    let mut settled: Vec<u32> = Vec::new();
    let substeps = ((dt_ms / 5.0).ceil() as usize).max(1);
    let h_dt = dt / substeps as f32;
    for (id, tgt) in targets {
        if let Some(e) = st.sw_phys.get_mut(&id) {
            for _ in 0..substeps {
                let acc = (tgt - e.0) * 484.0 - e.1 * 24.2;
                e.1 += acc * h_dt;
                e.0 += e.1 * h_dt;
            }
            if (tgt - e.0).abs() < 0.003 && e.1.abs() < 0.02 {
                settled.push(id);
            } else {
                switches_moving = true;
                active = true;
            }
        }
    }
    for id in settled { st.sw_phys.remove(&id); }

    // 2) PATH 用法抽屉展开/收起
    let drawer_tgt = if st.path_drawer_open { 1.0f32 } else { 0.0f32 };
    if (drawer_tgt - st.path_drawer_prog).abs() > 0.004 {
        let k = 1.0 - (-16.0 * dt).exp();
        st.path_drawer_prog += (drawer_tgt - st.path_drawer_prog) * k;
        layout_dirty = true;
        active = true;
    } else if st.path_drawer_prog != drawer_tgt {
        st.path_drawer_prog = drawer_tgt;
        layout_dirty = true;
        repaint = true;
    }

    // 3) 悬停识别延迟与总开关联动变淡/恢复
    let dim_tgt = if st.explorer_on { 1.0f32 } else { 0.0f32 };
    if (dim_tgt - st.delay_dim).abs() > 0.008 {
        st.delay_dim += (dim_tgt - st.delay_dim) * (1.0 - (-14.0 * dt).exp());
        repaint = true;
        active = true;
    } else if st.delay_dim != dim_tgt {
        st.delay_dim = dim_tgt;
        repaint = true;
    }

    // 4) 插件详情抽屉高度动画
    if st.plugin_detail_idx.is_some() {
        if (1.0 - st.plugin_detail_prog).abs() > 0.008 {
            st.plugin_detail_prog += (1.0 - st.plugin_detail_prog) * (1.0 - (-14.0 * dt).exp());
            layout_dirty = true;
            active = true;
        } else if st.plugin_detail_prog != 1.0 {
            st.plugin_detail_prog = 1.0;
            layout_dirty = true;
        }
    }

    // 5) 侧栏蓝条滑动与页面入场位移
    let nav_tgt_y = st.px(NAV_TOP) as f32 + (page_index(st.page)) as f32 * (st.px(NAV_H) + st.px(NAV_GAP)) as f32 + (st.px(NAV_H) / 2) as f32;
    if st.nav_bar_t < 1.0 {
        st.nav_bar_t = (st.nav_bar_t + dt / 0.24).min(1.0);
        let t = 1.0 - (1.0 - st.nav_bar_t).powi(3);
        st.nav_bar_pos = st.nav_bar_from + (nav_tgt_y - st.nav_bar_from) * t;
        repaint = true;
        if st.nav_bar_t < 1.0 { active = true; }
    } else if (st.nav_bar_pos - nav_tgt_y).abs() > 0.5 {
        st.nav_bar_pos = nav_tgt_y;
        repaint = true;
    }
    if st.page_anim_t < 1.0 {
        st.page_anim_t = (st.page_anim_t + dt / 0.22).min(1.0);
        layout_dirty = true;
        if st.page_anim_t < 1.0 { active = true; }
    }

    // 6) 删除确认 3 秒倒计时条与超时取消
    if st.del_armed_until != 0 {
        if now >= st.del_armed_until {
            st.del_armed_until = 0;
            st.status = "已取消删除确认（3 秒内未二次确认，备注未删除）".to_string();
            st.status_ok = true;
            layout_dirty = true;
        } else {
            active = true;
            repaint = true; // 倒计时进度条持续刷新
        }
    }

    // 7) 到期后仅重绘一次的短暂反馈状态
    if st.undo_until != 0 && now >= st.undo_until {
        st.undo_until = 0;
        st.undo_text.clear();
        layout_dirty = true;
    }
    if st.rec_flash_until != 0 && now >= st.rec_flash_until {
        st.rec_flash_until = 0;
        st.rec_flash_slot = None;
        st.rec_state = if st.recording.is_some() { 0 } else { st.rec_state };
        st.rec_msg.clear();
        layout_dirty = true;
    }
    if st.sc_reset_until != 0 && now >= st.sc_reset_until { st.sc_reset_until = 0; repaint = true; }
    if st.mcp_copied_until != 0 && now >= st.mcp_copied_until { st.mcp_copied_until = 0; repaint = true; }
    if st.ai_prompt_copied_until != 0 && now >= st.ai_prompt_copied_until { st.ai_prompt_copied_until = 0; repaint = true; }
    if st.ov_copy_until != 0 && now >= st.ov_copy_until { st.ov_copy_until = 0; repaint = true; }
    if st.path_copied_until != 0 && now >= st.path_copied_until { st.path_copied_until = 0; repaint = true; }
    if st.save_anim_until != 0 && now >= st.save_anim_until { st.save_anim_until = 0; repaint = true; }

    // 8) 插件移除撤销条到期收起
    if st.plugin_undo.as_ref().map(|u| u.3 <= now).unwrap_or(false) {
        st.plugin_undo = None;
        layout_dirty = true;
    }

    // 9) 保存打勾动画结束后按 close_after_save 关窗
    if st.close_pending_at != 0 {
        if now >= st.close_pending_at {
            st.close_pending_at = 0;
            if !st.hwnd.is_null() {
                unsafe { KillTimer(st.hwnd, TIMER_ANIM); }
            }
            st.timer_on = false;
            request_destroy(st.hwnd);
            return;
        }
        active = true;
    }

    let perm = THEME_PERMILLE.load(std::sync::atomic::Ordering::Relaxed);
    if perm < 1000 {
        let next = (perm as f32 + dt_ms / 220.0 * 1000.0).min(1000.0).round() as u32;
        THEME_PERMILLE.store(next, std::sync::atomic::Ordering::Relaxed);
        repaint = true;
        if next < 1000 { active = true; }
    }

    if layout_dirty {
        st.layout();
        // 动画改变行位置时同步刷新悬停命中，避免鼠标不动时悬停框错位
        if st.mouse_x >= 0 && st.mouse_y >= 0 {
            let h = st.hit(st.mouse_x, st.mouse_y);
            st.hover = h;
        }
        repaint = true;
    } else if switches_moving {
        repaint = true;
    }

    if !active {
        unsafe { KillTimer(st.hwnd, TIMER_ANIM); }
        st.timer_on = false;
    }
    if repaint {
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
    }
}

pub fn on_button(st: &mut State, id: u32) {
    if id == BTN_DARK_MODE {
        let next = !is_dark_mode();
        set_dark_mode(st, next, true, true);
        // 定向发给所有其它 FolderRemark 主窗/编辑小窗顶层窗口（含其它进程），不走系统广播队列
        unsafe {
            for cls_name in ["FolderRemarkMainWnd", "FolderRemarkEditorWnd"] {
                let wc = wide(cls_name);
                let mut h = FindWindowExW(std::ptr::null_mut(), std::ptr::null_mut(), wc.as_ptr(), std::ptr::null());
                while !h.is_null() {
                    if h != st.hwnd { PostMessageW(h, WM_APP_THEME, if next { 1 } else { 0 }, 0x4644_524B); }
                    h = FindWindowExW(std::ptr::null_mut(), h, wc.as_ptr(), std::ptr::null());
                }
            }
        }
        return;
    }
    // 录制中点到别的控件：先取消录制，再执行本次点击
    if st.recording.is_some() {
        let same = match (id, st.recording) {
            (BTN_ROW_SC_SAVE, Some(ScSlot::Save)) => true,
            (BTN_ROW_SC_CANCEL, Some(ScSlot::Cancel)) => true,
            (BTN_ROW_SC_DELETE, Some(ScSlot::Delete)) => true,
            (BTN_ROW_SC_QUICK, Some(ScSlot::Quick)) => true,
            _ => false,
        };
        if !same {
            st.recording = None;
            st.rec_state = 0;
            st.rec_preview = None;
            st.rec_msg.clear();
            st.rec_flash_until = 0;
            st.status = "已取消录制".to_string();
            st.status_ok = true;
        }
    }
    match id {
        BTN_SAVE => do_save(st),
        BTN_CANCEL | BTN_DONE => request_destroy(st.hwnd),
        BTN_DELETE => do_delete(st),
        BTN_ED_UNDO => undo_delete(st),
        BTN_COPY_ED_PATH => {
            if copy_text_clipboard(st.hwnd, &st.folder) {
                st.path_copied_until = st.now_ms() + 1500;
                st.status = "完整路径已复制".to_string();
                st.status_ok = true;
                st.ensure_timer();
            } else {
                st.status = "复制失败：无法访问剪贴板".to_string();
                st.status_ok = false;
            }
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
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
        BTN_PATH_USAGE => {
            st.path_drawer_open = !st.path_drawer_open;
            st.ensure_timer();
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_PATH_COPY => {
            if copy_text_clipboard(st.hwnd, "FolderRemark --set \"文件夹路径\" \"备注内容\"") {
                st.path_copied_until = st.now_ms() + 1500;
                st.status = "示例命令已复制，粘贴到终端替换路径与备注即可使用".to_string();
                st.status_ok = true;
            } else {
                st.status = "复制失败：无法访问剪贴板".to_string();
                st.status_ok = false;
            }
            st.ensure_timer();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_PLUGIN_FILE => import_plugin_menu(st),
        BTN_PLUGIN_DIR => import_plugin_folder(st),
        BTN_PLUGIN_UNDO => undo_remove_plugin(st),
        id if id >= BTN_NAV_BASE && id < BTN_NAV_BASE + PAGES.len() as u32 => {
            if let Some(p) = page_from_code(id - BTN_NAV_BASE) {
                switch_page(st, p);
            }
        }
        BTN_COPY_MCP => {
            if copy_text_clipboard(st.hwnd, &st.mcp_config) {
                st.mcp_copied_until = st.now_ms() + 1800;
                st.status = "MCP 配置已复制，粘贴到 AI 客户端的 MCP 设置里即可接入".to_string();
                st.status_ok = true;
                st.ensure_timer();
            } else {
                st.status = "复制失败：无法访问剪贴板".to_string();
                st.status_ok = false;
            }
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        id if id >= BTN_PLUGIN_DETAIL_BASE && id < BTN_PLUGIN_DETAIL_BASE + 100 => {
            let idx = (id - BTN_PLUGIN_DETAIL_BASE) as usize;
            if st.plugin_detail_idx == Some(idx) {
                st.plugin_detail_idx = None;
                st.plugin_detail_prog = 0.0;
            } else {
                st.plugin_detail_idx = Some(idx);
                st.plugin_detail_prog = 0.0;
            }
            st.ensure_timer();
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        id if id >= PAGE_BTN_EXTRA_BASE && id < PAGE_BTN_EXTRA_BASE + 100 => {
            let idx = (id - PAGE_BTN_EXTRA_BASE) as usize;
            if let Some(p) = st.plugins.get(idx) {
                if copy_text_clipboard(st.hwnd, &p.path) {
                    st.status = format!("已复制插件路径：{}", p.path);
                    st.status_ok = true;
                    unsafe { InvalidateRect(st.hwnd, null(), 0); }
                }
            }
        }
        id if id >= BTN_PLUGIN_REMOVE_BASE && id < BTN_PLUGIN_REMOVE_BASE + 100 => remove_plugin_at(st, (id - BTN_PLUGIN_REMOVE_BASE) as usize),
        id if id >= BTN_PLUGIN_BASE && id < BTN_NAV_BASE => toggle_plugin(st, (id - BTN_PLUGIN_BASE) as usize),

        BTN_ROW_SC_QUICK => toggle_record(st, ScSlot::Quick),
        // ---------- 编辑器增强：回滚、双向关联、历史复用 ----------
        BTN_ED_ROLLBACK => {
            match note_undo_dir_last(&st.folder) {
                Ok(restored) => {
                    let w = wide(&restored);
                    unsafe { SendMessageW(st.edit, WM_SETTEXT, 0, w.as_ptr() as isize); }
                    st.note_len = sanitize_note(&restored).chars().count();
                    st.note_exists = !restored.trim().is_empty();
                    st.undo_until = 0;
                    st.status = "已回滚并写回该文件夹上一次修改前的备注".to_string();
                    st.status_ok = true;
                    editor_refresh_aux(st);
                    st.layout();
                    unsafe { InvalidateRect(st.hwnd, null(), 0); }
                }
                Err(e) => {
                    st.status = format!("回滚失败：{}", e);
                    st.status_ok = false;
                    unsafe { InvalidateRect(st.hwnd, null(), 0); }
                }
            }
        }
        BTN_ED_LINK_ADD => {
            if let Some(dir) = pick_folder_dialog(st.hwnd, "选择要关联的文件夹（将以 @路径 形式写入备注）") {
                editor_insert_link(st, &dir);
            }
        }
        id if id >= BTN_ED_HIST_BASE && id < BTN_ED_HIST_BASE + 10 => {
            let j = (id - BTN_ED_HIST_BASE) as usize;
            if let Some(text) = st.ed_hist_chips.get(j).cloned() {
                editor_fill_edit_text(st, &text);
                st.status = "已填入历史/常用备注，确认无误后点「保存」生效".to_string();
                st.status_ok = true;
                unsafe { InvalidateRect(st.hwnd, null(), 0); }
            }
        }
        id if id >= BTN_ED_LINK_OPEN_BASE && id < BTN_ED_LINK_OPEN_BASE + 10 => {
            let j = (id - BTN_ED_LINK_OPEN_BASE) as usize;
            if let Some(p) = st.ed_links_parsed.get(j).cloned() {
                let ex = note_expand_env(&p);
                if dir_is_valid(&ex) {
                    open_folder_in_explorer(&ex);
                } else {
                    st.status = format!("关联的文件夹不存在：{}", ex);
                    st.status_ok = false;
                    unsafe { InvalidateRect(st.hwnd, null(), 0); }
                }
            }
        }
        // ---------- 总览、标签、过时筛选与撤销中心 ----------
        BTN_OV_TAB_NOTES => { st.ov_tab_undo = false; st.ov_scroll = 0; st.layout(); unsafe { InvalidateRect(st.hwnd, null(), 0); } }
        BTN_OV_TAB_UNDO => { st.ov_tab_undo = true; st.ov_scroll = 0; st.ov_undo_sel_idx = None; st.layout(); unsafe { InvalidateRect(st.hwnd, null(), 0); } }
        BTN_OV_SCAN => {
            let started = refresh_note_index_async(st.hwnd as usize, true);
            st.status = if started { "正在后台扫描桌面、文档与本地磁盘的备注索引，完成后自动刷新…".to_string() } else { "索引扫描正在进行中，请稍候…".to_string() };
            st.status_ok = true;
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_OV_EXPORT_MENU => overview_export_menu(st),
        BTN_OV_IMPORT => {
            match import_notes_file(st.hwnd) {
                Ok((ok_n, skip_n, batch)) => {
                    if ok_n > 0 {
                        st.status = format!("成功导入 {} 条备注（跳过 {} 条）· 批次 #{batch}，可在「撤销中心」整批回滚", ok_n, skip_n);
                        st.status_ok = true;
                    } else {
                        st.status = "已取消导入或没有可写入的备注记录".to_string();
                        st.status_ok = true;
                    }
                }
                Err(e) => {
                    st.status = format!("导入失败：{}", e);
                    st.status_ok = false;
                }
            }
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_OV_STALE_FILTER => { st.ov_stale_only = !st.ov_stale_only; st.ov_scroll = 0; st.layout(); unsafe { InvalidateRect(st.hwnd, null(), 0); } }
        BTN_OV_CLEAR_TAG => { st.ov_filter_tag.clear(); st.ov_scroll = 0; st.layout(); unsafe { InvalidateRect(st.hwnd, null(), 0); } }
        BTN_OV_EDIT_SEL => {
            let list = overview_filtered_items(st);
            if let Some(it) = overview_selected_item(st, &list) { overview_open_editor(&it.path); }
        }
        BTN_OV_OPEN_SEL => {
            let list = overview_filtered_items(st);
            if let Some(it) = overview_selected_item(st, &list) { open_folder_in_explorer(&it.path); }
        }
        BTN_OV_COPY_SEL => {
            let list = overview_filtered_items(st);
            if let Some(it) = overview_selected_item(st, &list) {
                if copy_text_clipboard(st.hwnd, &it.note) {
                    st.ov_copy_until = mono_ms() + 1500;
                    st.status = "备注内容已复制到剪贴板".to_string();
                    st.status_ok = true;
                    st.ensure_timer();
                } else {
                    st.status = "复制失败：无法访问剪贴板".to_string();
                    st.status_ok = false;
                }
                unsafe { InvalidateRect(st.hwnd, null(), 0); }
            }
        }
        BTN_OV_BACKLINKS => {
            if st.ov_backlinks_mode.is_some() {
                st.ov_backlinks_mode = None;
                st.status = "已返回全部备注列表".to_string();
                st.status_ok = true;
            } else {
                let list = overview_filtered_items(st);
                if let Some(it) = overview_selected_item(st, &list) {
                    let bls = note_backlinks_for(&it.path, &index_notes_snapshot());
                    if bls.is_empty() {
                        st.status = "暂未发现其它备注通过 @路径 引用此文件夹（可在其它备注里写 @目录路径 建立关联）".to_string();
                        st.status_ok = true;
                    } else {
                        st.ov_backlinks_mode = Some(it.path.clone());
                        st.status = format!("找到 {} 条引用此文件夹的备注，点右侧「返回全部」恢复", bls.len());
                        st.status_ok = true;
                    }
                }
            }
            st.ov_scroll = 0;
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_OV_UNDO_SEL => {
            if let Some(idx) = st.ov_undo_sel_idx {
                let (n, err) = note_undo_selected(&[idx]);
                st.ov_undo_sel_idx = None;
                st.status = if n > 0 { format!("已撤销该次备注修改（恢复原内容）{}", if err.is_empty() { String::new() } else { format!(" · {}", err) }) } else { err };
                st.status_ok = n > 0;
            } else {
                st.status = "请先在列表中点击选中一条撤销记录".to_string();
                st.status_ok = false;
            }
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_OV_UNDO_BATCH => {
            if let Some(idx) = st.ov_undo_sel_idx {
                let entries = undo_log_shared();
                if let Some(e) = entries.get(idx) {
                    let batch = e.batch;
                    let indices: Vec<usize> = entries.iter().enumerate().filter(|(_, x)| x.batch == batch).map(|(i, _)| i).collect();
                    let ok_go = indices.len() <= 1 || confirm_yes(st.hwnd, &format!("确认整批撤销 #批次 {} 的 {} 条备注修改？\n\n只会把备注回滚到该批次修改前的内容，不会移动、删除或改动任何用户文件。", batch, indices.len()), "整批回滚备注");
                    if ok_go {
                        let (n, err) = note_undo_selected(&indices);
                        st.ov_undo_sel_idx = None;
                        st.status = format!("整批回滚完成：共恢复 {} 条备注{}", n, if err.is_empty() { String::new() } else { format!(" · {}", err) });
                        st.status_ok = n > 0;
                    }
                }
            } else {
                st.status = "请先点击选中一条属于目标批次的记录".to_string();
                st.status_ok = false;
            }
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        id if id >= BTN_OV_TAGCHIP_BASE && id < BTN_OV_TAGCHIP_BASE + 10 => {
            let j = (id - BTN_OV_TAGCHIP_BASE) as usize;
            let list = overview_filtered_items(st);
            if let Some(it) = overview_selected_item(st, &list) {
                let tags = extract_tags(&it.note);
                if let Some(t) = tags.get(j) {
                    if st.ov_filter_tag.eq_ignore_ascii_case(t) { st.ov_filter_tag.clear(); } else { st.ov_filter_tag = t.clone(); }
                    st.ov_scroll = 0;
                    st.layout();
                    unsafe { InvalidateRect(st.hwnd, null(), 0); }
                }
            }
        }
        id if id >= BTN_OV_ROW_BASE && id < BTN_OV_TAGCHIP_BASE => {
            let slot = (id - BTN_OV_ROW_BASE) as usize;
            if !st.ov_tab_undo {
                let list = overview_filtered_items(st);
                if let Some(it) = list.get(slot) {
                    st.ov_sel_path = it.path.clone();
                    unsafe { InvalidateRect(st.hwnd, null(), 0); }
                }
            } else {
                let idx = st.ov_scroll + slot;
                let entries = undo_log_shared();
                if idx < entries.len() {
                    st.ov_undo_sel_idx = if st.ov_undo_sel_idx == Some(idx) { None } else { Some(idx) };
                    unsafe { InvalidateRect(st.hwnd, null(), 0); }
                }
            }
        }
        // ---------- AI 提示词复制与外观自定义页 ----------
        BTN_COPY_AI_PROMPT => {
            if copy_text_clipboard(st.hwnd, &ai_note_prompt_text()) {
                st.ai_prompt_copied_until = st.now_ms() + 2000;
                st.status = "AI 提示词已复制，粘贴给 AI 即可让它规范读写备注并在出错时自行回滚".to_string();
                st.status_ok = true;
                st.ensure_timer();
            } else {
                st.status = "复制失败：无法访问剪贴板".to_string();
                st.status_ok = false;
            }
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        id if id >= BTN_AP_TAB_BASE && id < BTN_AP_TAB_BASE + 3 => {
            st.ap_tab = (id - BTN_AP_TAB_BASE) as u8;
            st.ap_scroll = 0;
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_AP_W_MINUS | BTN_AP_W_PLUS => {
            let lw = (st.cw as f32 / st.scale).round() as i32 + if id == BTN_AP_W_PLUS { 40 } else { -40 };
            let lh = (st.ch as f32 / st.scale).round() as i32;
            apply_main_win_size(st, lw, lh);
        }
        BTN_AP_H_MINUS | BTN_AP_H_PLUS => {
            let lw = (st.cw as f32 / st.scale).round() as i32;
            let lh = (st.ch as f32 / st.scale).round() as i32 + if id == BTN_AP_H_PLUS { 40 } else { -40 };
            apply_main_win_size(st, lw, lh);
        }
        BTN_AP_WIN_COMPACT => apply_main_win_size(st, 760, 540),
        BTN_AP_WIN_DEFAULT => apply_main_win_size(st, 900, 600),
        BTN_AP_WIN_WIDE => apply_main_win_size(st, 1080, 640),
        BTN_AP_WIN_LARGE => apply_main_win_size(st, 1200, 760),
        BTN_AP_CF_MINUS | BTN_AP_CF_PLUS => {
            let mut c = card_cfg_load();
            c.font_px = (if id == BTN_AP_CF_PLUS { c.font_px.saturating_add(1) } else { c.font_px.saturating_sub(1) }).clamp(11, 24);
            card_cfg_save(c);
            st.layout();
            pinboard_refresh_theme();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_AP_CW_MINUS | BTN_AP_CW_PLUS => {
            let mut c = card_cfg_load();
            c.max_w = (c.max_w as i32 + if id == BTN_AP_CW_PLUS { 20 } else { -20 }).clamp(260, 680) as u32;
            card_cfg_save(c);
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_AP_CL_MINUS | BTN_AP_CL_PLUS => {
            let mut c = card_cfg_load();
            c.max_lines = (if id == BTN_AP_CL_PLUS { c.max_lines.saturating_add(1) } else { c.max_lines.saturating_sub(1) }).clamp(3, 24);
            card_cfg_save(c);
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_AP_CTHEME => {
            let mut c = card_cfg_load();
            c.theme = (c.theme + 1) % 3;
            card_cfg_save(c);
            pinboard_refresh_theme();
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_AP_LANG => {
            let to_en = !lang_is_en();
            set_language(to_en);
            st.status = if to_en { "Interface language switched to English".to_string() } else { "界面语言已切换为中文".to_string() };
            st.status_ok = true;
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_AP_DBLCTRL => {
            let on = DOUBLE_CTRL_ON.load(Ordering::Relaxed);
            set_double_ctrl_enabled(st, !on);
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }        BTN_AP_HOVER_PREVIEW => {
            let folder = index_notes_snapshot().first().map(|it| it.path.clone()).filter(|p| dir_is_valid(p))
                .or_else(|| std::env::var("USERPROFILE").ok().filter(|p| dir_is_valid(p)))
                .unwrap_or_else(|| "C:\\".to_string());
            request_hover_card_preview(folder);
            st.status = "已弹出悬停卡片预览：移入卡片可点击底部按钮，15 秒后自动消失".to_string();
            st.status_ok = true;
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        BTN_AP_MOD_UP | BTN_AP_MOD_DOWN => {
            let key = ap_selected_key(st);
            if !key.is_empty() {
                let defs = mod_group_defaults(&key);
                mod_move_in_group(defs, &key, if id == BTN_AP_MOD_UP { -1 } else { 1 });
                st.ap_sel_key = key.clone();
                st.layout();
                unsafe { InvalidateRect(st.hwnd, null(), 0); }
            }
        }
        BTN_AP_MODVIS_BASE => {
            let key = ap_selected_key(st);
            if !key.is_empty() {
                let hide = !mod_is_hidden(&key);
                mod_set_hidden(&key, hide);
                st.ap_sel_key = key.clone();
                st.status = format!("{}「{}」", if hide { "已隐藏模块" } else { "已恢复显示模块" }, key);
                st.status_ok = true;
                st.layout();
                unsafe { InvalidateRect(st.hwnd, null(), 0); }
            }
        }
        BTN_AP_MOD_RESET => {
            mod_reset_all();
            st.ap_sel_key.clear();
            st.ap_scroll = 0;
            st.status = "已恢复全部页面模块的默认显隐与排序".to_string();
            st.status_ok = true;
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        id if id >= BTN_AP_MODROW_BASE && id < BTN_AP_MODROW_BASE + 100 => {
            let slot = (id - BTN_AP_MODROW_BASE) as usize;
            let keys = ap_keys_for_tab(st.ap_tab);
            if let Some(k) = keys.get(st.ap_scroll + slot) {
                st.ap_sel_key = k.clone();
                unsafe { InvalidateRect(st.hwnd, null(), 0); }
            }
        }
        _ => {}
    }
}


