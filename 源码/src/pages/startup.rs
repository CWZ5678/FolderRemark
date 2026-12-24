use crate::*;

pub fn draw_startup_page(st: &State, hdc: HDC, cx: i32, cw: i32) {
    if mod_is_hidden("st_plugins") { return; }
    let mut rcp = RECT { left: cx, top: st.plugin_top, right: cx + st.px(44.0), bottom: st.plugin_top + st.px(30.0) };
    text_in(hdc, "插件", &mut rcp, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TITLE());
    let mut rch = RECT { left: cx + st.px(44.0), top: st.plugin_top, right: cx + cw - st.px(126.0), bottom: st.plugin_top + st.px(30.0) };
    text_in(hdc, &format!("共 {} 个 · 开启后随 FolderRemark 自启", st.plugins.len()), &mut rch, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED());

    // 行内「详情」抽屉背景与文字（位置从布局好的按钮矩形读取，天然对齐动画进度）
    for i in 0..st.plugins.len() {
        if st.plugin_detail_idx != Some(i) { continue; }
        if let Some(b) = st.buttons.iter().find(|b| b.id == BTN_PLUGIN_BASE + i as u32 && b.visible) {
            let extra = (st.plugin_detail_prog.clamp(0.0, 1.0) * st.px(48.0) as f32).round() as i32;
            if extra > st.px(8.0) {
                let panel = RECT { left: b.x + st.px(10.0), top: b.y + b.h + st.px(3.0), right: b.x + b.w - st.px(10.0), bottom: b.y + b.h + st.px(3.0) + extra - st.px(6.0) };
                round_box(hdc, &panel, st.px(8.0), C_BG(), Some(C_ROW_BORDER()));
                let cp_left = panel.right - st.px(82.0);
                if let Some(p) = st.plugins.get(i) {
                    let mut r1 = RECT { left: panel.left + st.px(12.0), top: panel.top + st.px(3.0), right: cp_left.max(panel.left + st.px(80.0)), bottom: panel.top + st.px(21.0) };
                    text_in(hdc, &format!("路径：{}", p.path), &mut r1, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_PATH_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_TEXT2());
                    let mtime = fmt_file_mtime(&p.path);
                    let mtime_txt = if mtime.is_empty() { "修改时间：文件当前不存在".to_string() } else { format!("修改时间：{}（仅登记引用，源文件未移动）", mtime) };
                    let mut r2 = RECT { left: panel.left + st.px(12.0), top: panel.top + st.px(20.0), right: panel.right - st.px(12.0), bottom: (panel.top + st.px(38.0)).min(panel.bottom) };
                    text_in(hdc, &mtime_txt, &mut r2, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_MUTED());
                }
            }
        }
    }

    if st.plugins.is_empty() {
        let empty = RECT { left: cx, top: st.plugin_list_top, right: cx + cw, bottom: st.plugin_list_top + st.px(64.0) };
        round_box(hdc, &empty, st.px(12.0), C_SURFACE(), Some(C_ROW_BORDER()));
        let mut rce = empty;
        text_in(hdc, "还没有插件：点右上角「导入插件 ▾」选择 .exe / .py 文件或所在文件夹", &mut rce, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED());
    }

    // 滚动条（插件超出一屏时可滚轮滚动）
    if st.plugin_max_scroll > 0 {
        let sb_x = cx + cw + st.px(8.0);
        let tr_top = st.plugin_list_top;
        let tr_h = st.plugin_list_bottom - tr_top;
        let track = RECT { left: sb_x, top: tr_top, right: sb_x + st.px(4.0), bottom: st.plugin_list_bottom };
        round_box(hdc, &track, st.px(2.0), C_ROW_BORDER(), None);
        let thumb_h = ((tr_h as f32) * (tr_h as f32 / (tr_h + st.plugin_max_scroll) as f32)).round().max(st.px(28.0) as f32) as i32;
        let off = if st.plugin_max_scroll > 0 { (st.plugin_scroll as f32 / st.plugin_max_scroll as f32 * (tr_h - thumb_h) as f32).round() as i32 } else { 0 };
        let thumb = RECT { left: sb_x, top: tr_top + off, right: sb_x + st.px(4.0), bottom: tr_top + off + thumb_h };
        round_box(hdc, &thumb, st.px(2.0), C_FAINT(), None);
    }

    // 移除插件后的底部撤销条（6 秒内可撤销找回注册项）
    if let Some((name, _, _, _)) = st.plugin_undo.as_ref().filter(|u| u.3 > st.now_ms()) {
        let snack = RECT { left: cx, top: st.plugin_list_bottom + st.px(5.0), right: cx + cw, bottom: st.plugin_list_bottom + st.px(35.0) };
        round_box_ring(hdc, &snack, st.px(8.0), C_SURFACE(), C_SECONDARY_BORDER(), st.px(1.0));
        let mut rs = RECT { left: snack.left + st.px(14.0), top: snack.top, right: snack.right - st.px(72.0), bottom: snack.bottom };
        text_in(hdc, &format!("已移除「{}」（源文件未删除）", name), &mut rs, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_TEXT2());
    }
}

