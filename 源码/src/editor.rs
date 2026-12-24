use crate::*;

fn short_link_label(p: &str) -> String {
    let t = p.trim_end_matches('\\');
    if let Some((_, last)) = t.rsplit_once('\\') {
        if !last.is_empty() && last.len() <= 24 { return last.to_string(); }
    }
    t.chars().take(14).collect()
}

pub fn draw_editor_compact(st: &State, hdc: HDC) {
    let w = st.cw;
    let cx = st.px(14.0);
    // 输入卡片：聚焦时画柔光蓝晕 + 主色描边（EDIT 子窗口嵌在卡片内，底部 22px 元信息底条）
    let card = st.editor_card;
    if st.edit_focused {
        let halo = RECT { left: card.left - st.px(3.0), top: card.top - st.px(3.0), right: card.right + st.px(3.0), bottom: card.bottom + st.px(3.0) };
        round_box(hdc, &halo, st.px(12.0), C_FOCUS_HALO(), None);
        round_box_ring(hdc, &card, st.px(10.0), C_INPUT_BG(), C_ACCENT(), st.px(2.0));
    } else {
        round_box_ring(hdc, &card, st.px(10.0), C_INPUT_BG(), C_INPUT_BORDER(), st.px(1.0));
    }
    // 主标题直接显示文件夹名
    let mut rt = RECT { left: cx, top: st.px(5.0), right: w - st.px(96.0), bottom: st.px(31.0) };
    text_in(hdc, &folder_title_name(&st.folder), &mut rt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_page, C_TITLE());
    let mut rp = RECT { left: cx, top: st.px(32.0), right: w - st.px(14.0) - st.px(44.0), bottom: st.px(50.0) };
    text_in(hdc, &st.folder, &mut rp, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX | DT_PATH_ELLIPSIS, st.font_small, C_MUTED());

    // 底条（位于 EDIT 子控件下方，不会被原生输入框遮挡）
    let now = st.now_ms();
    let meta_top = card.bottom - st.px(21.0);
    let cnt_right = card.right - st.px(10.0);
    let cnt_w = st.px(56.0);
    let mut rcc = RECT { left: cnt_right - cnt_w, top: meta_top, right: cnt_right, bottom: meta_top + st.px(14.0) };
    let (cnt_color, bar_color) = if st.note_len > MAX_NOTE_CHARS {
        (C_DANGER(), C_DANGER())
    } else if st.note_len >= MAX_NOTE_CHARS - 52 {
        (C_AMBER(), C_AMBER_ACCENT())
    } else {
        (C_MUTED(), C_ACCENT())
    };
    text_in(hdc, &format!("{} / {}", st.note_len, MAX_NOTE_CHARS), &mut rcc, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_tiny, cnt_color);
    if !mod_is_hidden("ed_meter") {
        let pb_t = meta_top + st.px(15.0);
        let pb = RECT { left: cnt_right - cnt_w, top: pb_t, right: cnt_right, bottom: pb_t + st.px(2.0) };
        round_box(hdc, &pb, st.px(1.0), C_SWITCH_OFF(), None);
        let mut fw = (cnt_w as f32 * (st.note_len as f32 / MAX_NOTE_CHARS as f32).clamp(0.0, 1.0)).round() as i32;
        if st.note_len > 0 { fw = fw.max(st.px(4.0)); }
        if fw >= 2 {
            let fr = RECT { left: pb.left, top: pb.top, right: pb.left + fw.min(cnt_w), bottom: pb.bottom };
            round_box(hdc, &fr, st.px(1.0), bar_color, None);
        }
    }
    let undo_btn_x = st.buttons.iter().find(|b| b.id == BTN_ED_UNDO && b.visible).map(|b| b.x);
    let left_limit = match undo_btn_x {
        Some(ux) => ux - st.px(4.0),
        None => cnt_right - cnt_w - st.px(8.0),
    };
    if !st.status.is_empty() {
        let mut rcs = RECT { left: card.left + st.px(10.0), top: meta_top, right: left_limit.max(card.left + st.px(50.0)), bottom: meta_top + st.px(16.0) };
        let scol = if st.status_ok {
            if st.status.starts_with("已保存") || st.status.starts_with("已撤销") || st.status.starts_with("已复制") || st.status.starts_with("已回滚") { C_GREEN_TEXT() } else { C_ACCENT_TEXT() }
        } else { C_DANGER() };
        text_in(hdc, &st.status, &mut rcs, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, scol);
    }

    // 辅助行位置公式与 state.rs layout_inner 严格一致
    let btn_y = st.ch - st.px(10.0) - st.px(28.0);
    let links_vis = !mod_is_hidden("ed_links");
    let hist_vis = !mod_is_hidden("ed_history");
    let links_top = btn_y - st.px(32.0);
    let hist_top = if links_vis { links_top - st.px(27.0) } else { links_top };

    if links_vis {
        let mut rlbl = RECT { left: cx, top: links_top, right: cx + st.px(30.0), bottom: links_top + st.px(22.0) };
        text_in(hdc, tr("关联"), &mut rlbl, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_tiny, C_MUTED());
        for b in st.buttons.iter().filter(|b| b.id >= BTN_ED_LINK_OPEN_BASE && b.id < BTN_ED_LINK_OPEN_BASE + 10 && b.visible) {
            let j = (b.id - BTN_ED_LINK_OPEN_BASE) as usize;
            if let Some(p) = st.ed_links_parsed.get(j) {
                let r = btn_rect(b);
                let hov = st.hover.map(|hi| st.buttons.get(hi).map(|x| x.id == b.id).unwrap_or(false)).unwrap_or(false);
                if hov {
                    round_box(hdc, &r, st.px(7.0), C_ACCENT_SOFT(), None);
                }
                let lbl = short_link_label(p);
                let mut rt = r;
                text_in(hdc, &lbl, &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_ACCENT_TEXT());
            }
        }
        if st.ed_links_parsed.is_empty() {
            let hint_r = st.buttons.iter().find(|b| b.id == BTN_ED_LINK_ADD).map(|b| b.x).unwrap_or(cx + st.px(140.0));
            let mut rh = RECT { left: cx + st.px(32.0), top: links_top, right: (hint_r - st.px(8.0)).max(cx + st.px(60.0)), bottom: links_top + st.px(22.0) };
            if rh.right - rh.left > st.px(40.0) {
                text_in(hdc, tr("用 @路径 或 #标签 串联备注"), &mut rh, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_FAINT());
            }
        }
    }

    if hist_vis {
        let mut rl = RECT { left: cx, top: hist_top, right: cx + st.px(68.0), bottom: hist_top + st.px(22.0) };
        text_in(hdc, tr("历史/常用"), &mut rl, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_MUTED());
        for b in st.buttons.iter().filter(|b| b.id >= BTN_ED_HIST_BASE && b.id < BTN_ED_HIST_BASE + 10 && b.visible) {
            let j = (b.id - BTN_ED_HIST_BASE) as usize;
            if let Some(txt) = st.ed_hist_chips.get(j) {
                let r = btn_rect(b);
                let hov = st.hover.map(|hi| st.buttons.get(hi).map(|x| x.id == b.id).unwrap_or(false)).unwrap_or(false);
                round_box(hdc, &r, st.px(11.0), if hov { C_ACCENT_SOFT() } else { C_PILL_BG() }, Some(if hov { C_ACCENT() } else { C_ROW_BORDER() }));
                let mut lbl: String = txt.chars().take(8).collect();
                if txt.chars().count() > 8 { lbl.push('…'); }
                let mut rt = r;
                text_in(hdc, &lbl, &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_ACCENT_TEXT());
            }
        }
    }
}

pub fn get_edit_text(edit: HWND) -> String {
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

/// 根据输入框最新文本刷新关联预览与历史/最近常用快捷胶囊（不写盘）
pub fn editor_refresh_aux(st: &mut State) {
    if st.edit.is_null() { return; }
    let t = get_edit_text(st.edit);
    st.ed_links_parsed = extract_links(&t).into_iter().map(|p| note_expand_env(&p)).collect();
    let log = undo_log_shared();
    let mut chips: Vec<String> = Vec::new();
    for s in note_history_versions(&log, &st.folder, 4) {
        let c = s.trim().to_string();
        if !c.is_empty() && c != t.trim() && !chips.iter().any(|x| x == &c) { chips.push(c); }
    }
    for (s, _) in recent_frequent_notes(&log, 8) {
        let c = s.trim().to_string();
        if !c.is_empty() && c != t.trim() && !chips.iter().any(|x| x == &c) { chips.push(c); }
    }
    chips.truncate(3);
    st.ed_hist_chips = chips;
}

pub fn editor_fill_edit_text(st: &mut State, text: &str) {
    if st.edit.is_null() { return; }
    let w = wide(text);
    unsafe {
        SendMessageW(st.edit, WM_SETTEXT, 0, w.as_ptr() as isize);
        let len = GetWindowTextLengthW(st.edit);
        SendMessageW(st.edit, EM_SETSEL, len as usize, len as isize);
        SetFocus(st.edit);
    }
    st.note_len = sanitize_note(text).chars().count();
    editor_refresh_aux(st);
    st.layout();
}

/// 在输入框末尾插入 @关联路径（只改草稿，确认点「保存」才写本目录）；可选同时写入对方备注形成双向关联
pub fn editor_insert_link(st: &mut State, folder_path: &str) {
    let np = note_norm_path(folder_path);
    if !dir_is_valid(&np) {
        st.status = format!("关联目录不存在：{}", np);
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    let token = if np.contains(' ') { format!("@\"{}\"", np) } else { format!("@{}", np) };
    let cur = get_edit_text(st.edit);
    let already = st.ed_links_parsed.iter().any(|p| note_paths_match(p, &np));
    if already || cur.contains(&token) {
        st.status = "该目录已在当前备注的关联列表里".to_string();
        st.status_ok = true;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    let next = if cur.trim().is_empty() { token.clone() } else { format!("{} {}", cur.trim_end(), token) };
    let clean_next = sanitize_note(&next);
    if clean_next.chars().count() > MAX_NOTE_CHARS {
        st.status = format!("备注已达 512 字上限，无法再加入关联（当前约 {} 字）", clean_next.chars().count());
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }

    // 双向关联询问：对方原备注是否已有指向本目录的链接
    let self_tok = if st.folder.contains(' ') { format!("@\"{}\"", st.folder) } else { format!("@{}", st.folder) };
    let other_old = get_folder_note(&np);
    let other_has_back = extract_links(&other_old).iter().any(|p| note_paths_match(&note_expand_env(p), &st.folder));
    let mut other_note_ok = false;
    if !other_has_back {
        let other_next = if other_old.trim().is_empty() { self_tok.clone() } else { format!("{} {}", other_old.trim_end(), self_tok) };
        let clean_other = sanitize_note(&other_next);
        if clean_other.chars().count() <= MAX_NOTE_CHARS {
            let want = confirm_yes(st.hwnd, &format!("是否同时在对方文件夹备注中追加指向本目录的关联？\n\n对方目录：{}\n追加内容：{}\n\n对方原有备注会保留，并记入撤销历史；本目录输入框中的草稿仍需点「保存」生效。", np, self_tok), "双向关联确认");
            if want {
                if note_apply(&np, &clean_other, SRC_MANUAL, next_undo_batch()).is_ok() {
                    other_note_ok = true;
                }
            }
        } else {
            other_note_ok = false;
        }
    }
    editor_fill_edit_text(st, &next);
    st.status = if other_note_ok {
        "已插入关联，并已双向写入对方备注（本备注点「保存」后生效）".to_string()
    } else if other_has_back {
        "已在本备注插入关联；对方备注已包含指向本目录的关联".to_string()
    } else {
        "已插入关联路径到草稿，点「保存」后生效".to_string()
    };
    st.status_ok = true;
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

pub fn do_save(st: &mut State) {
    if st.close_pending_at != 0 {
        return;
    }
    let text = get_edit_text(st.edit);
    let note = sanitize_note(&text);
    if note.chars().count() > MAX_NOTE_CHARS {
        msgbox_err_owner(st.hwnd, &format!("备注太长：{} 字，上限 {} 字。\n请精简后再保存。", note.chars().count(), MAX_NOTE_CHARS));
        return;
    }
    let res = note_apply(&st.folder, &note, SRC_MANUAL, next_undo_batch());
    match res {
        Ok(_) => {
            let now = st.now_ms();
            st.del_armed_until = 0;
            st.undo_until = 0;
            st.undo_text.clear();
            st.note_exists = !note.is_empty();
            st.save_anim_until = now + 650;
            st.status = if note.is_empty() { "已清空备注并保存".to_string() } else { "已保存备注".to_string() };
            st.status_ok = true;
            editor_refresh_aux(st);
            if st.close_after_save {
                st.close_pending_at = now + 520;
            }
            st.ensure_timer();
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        Err(e) => msgbox_err_owner(st.hwnd, &e),
    }
}

pub fn do_delete(st: &mut State) {
    let now = st.now_ms();
    if st.del_armed_until == 0 || now >= st.del_armed_until {
        st.del_armed_until = now + 3000;
        st.undo_until = 0;
        st.undo_text.clear();
        st.status = "再点一次「确认删除」执行；按 Esc 或 3 秒无操作自动取消".to_string();
        st.status_ok = false;
        st.ensure_timer();
        st.layout();
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    let backup = get_edit_text(st.edit);
    match note_apply(&st.folder, "", SRC_MANUAL, next_undo_batch()) {
        Ok(_) => {
            st.del_armed_until = 0;
            if !st.edit.is_null() {
                let empty = wide("");
                unsafe { SendMessageW(st.edit, WM_SETTEXT, 0, empty.as_ptr() as isize); }
            }
            st.note_len = 0;
            st.note_exists = false;
            editor_refresh_aux(st);
            if backup.trim().is_empty() {
                st.undo_until = 0;
                st.undo_text.clear();
                st.status = "已删除备注（可在撤销中心随时恢复）".to_string();
            } else {
                st.undo_text = backup;
                st.undo_until = now + 5000;
                st.status = "已删除备注（5 秒内可点「撤销」写回）".to_string();
            }
            st.status_ok = true;
            st.ensure_timer();
            st.layout();
            unsafe { InvalidateRect(st.hwnd, null(), 0); }
        }
        Err(e) => {
            st.del_armed_until = 0;
            st.layout();
            msgbox_err_owner(st.hwnd, &e);
        }
    }
}

pub fn undo_delete(st: &mut State) {
    let now = st.now_ms();
    if st.undo_until == 0 || now >= st.undo_until || st.undo_text.is_empty() {
        return;
    }
    let text = st.undo_text.clone();
    let clean = sanitize_note(&text);
    if set_folder_note(&st.folder, &clean).is_ok() {
        if !st.edit.is_null() {
            let w = wide(&text);
            unsafe { SendMessageW(st.edit, WM_SETTEXT, 0, w.as_ptr() as isize); }
        }
        st.note_len = clean.chars().count();
        st.note_exists = !clean.is_empty();
        st.undo_until = 0;
        st.undo_text.clear();
        index_upsert_note(&st.folder, &clean);
        editor_refresh_aux(st);
        st.status = "已撤销删除，备注已写回".to_string();
        st.status_ok = true;
        st.layout();
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
    } else {
        st.status = "撤销失败：无法写回 desktop.ini".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
    }
}

pub extern "system" fn edit_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let sp = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut State;
    if sp.is_null() {
        return 0;
    }
    let st = unsafe { &mut *sp };
    if msg == WM_PAINT {
        let ret = unsafe { CallWindowProcW(st.edit_old_proc, hwnd, msg, wp, lp) };
        if st.mode == Mode::Editor && !st.edit_focused {
            let empty = unsafe { GetWindowTextLengthW(hwnd) == 0 };
            if empty {
                unsafe {
                    let hdc = GetDC(hwnd);
                    if !hdc.is_null() {
                        let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                        GetClientRect(hwnd, &mut rc);
                        rc.left += st.px(2.0);
                        rc.top += st.px(1.0);
                        rc.right -= st.px(6.0);
                        text_in(hdc, "写点备注，支持 #标签 与 @路径 关联…", &mut rc, DT_LEFT | DT_WORDBREAK | DT_NOPREFIX, st.font_ui, C_PLACEHOLDER());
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
