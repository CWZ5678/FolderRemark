use crate::*;

/// 窗口与模块自定义页（38 项）：窗口尺寸预设与步进、主窗/卡片各模块显隐与排序、卡片外观参数、中英文与双击 Ctrl 开关。

pub fn apply_main_win_size(st: &mut State, logical_w: i32, logical_h: i32) {
    let lw = logical_w.clamp(WIN_MIN_W as i32, 2200);
    let lh = logical_h.clamp(WIN_MIN_H as i32, 1600);
    let pw = st.px(lw as f32);
    let ph = st.px(lh as f32);
    unsafe {
        let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(st.hwnd, &mut rc);
        SetWindowPos(st.hwnd, null_mut(), rc.left, rc.top, pw, ph, 0x0004); // SWP_NOZORDER
    }
    st.cw = pw;
    st.ch = ph;
    st.layout();
    st.status = format!("主窗口尺寸已设为 {} × {}（已记忆，可直接拖窗口边缘微调）", lw, lh);
    st.status_ok = true;
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

pub fn ap_keys_for_tab(tab: u8) -> Vec<String> {
    match tab {
        1 => mod_all_ordered(G0_DEFAULT),
        _ => {
            let mut v = mod_all_ordered(G1_DEFAULT);
            v.extend(mod_all_ordered(G2_DEFAULT));
            v
        }
    }
}

fn mod_key_group(k: &str) -> u8 {
    if G1_DEFAULT.contains(&k) { 1 } else if G2_DEFAULT.contains(&k) { 2 } else { 0 }
}

pub fn mod_group_defaults(k: &str) -> &'static [&'static str] {
    match mod_key_group(k) {
        1 => G1_DEFAULT,
        2 => G2_DEFAULT,
        _ => G0_DEFAULT,
    }
}

fn mod_meta_by_key(k: &str) -> Option<&'static ModInfo> {
    MOD_CATALOG.iter().find(|m| m.key == k)
}

pub fn layout_appearance(st: &mut State, page_dy: i32) {
    let px = |v: f32| (v * st.scale).round() as i32;
    let cx = px(SIDEBAR_W + CONTENT_PAD_X);
    let cw = (st.cw - cx - px(CONTENT_PAD_X)).max(px(200.0));
    let top = px(64.0) + page_dy;

    for (i, lbl) in ["窗口与外观", "主界面模块", "卡片与小窗"].iter().enumerate() {
        st.buttons.push(Btn { id: BTN_AP_TAB_BASE + i as u32, label: tr(lbl), kind: BtnKind::Custom, x: cx + i as i32 * (px(112.0) + px(8.0)), y: top, w: px(112.0), h: px(32.0), visible: true });
    }

    if st.ap_tab == 0 {
        let y0 = top + px(44.0);
        // 窗口预设胶囊
        let presets = [(BTN_AP_WIN_COMPACT, "紧凑"), (BTN_AP_WIN_DEFAULT, "默认 900×600"), (BTN_AP_WIN_WIDE, "宽屏"), (BTN_AP_WIN_LARGE, "大屏")];
        let widths = [px(106.0), px(118.0), px(120.0), px(120.0)];
        let mut x = cx + px(96.0);
        for (i, (id, lbl)) in presets.iter().enumerate() {
            st.buttons.push(Btn { id: *id, label: tr(lbl), kind: BtnKind::Custom, x, y: y0, w: widths[i], h: px(30.0), visible: true });
            x += widths[i] + px(8.0);
        }

        // 宽高步进器（− / ＋ 用小按钮，中间数值由页面绘制）
        let sy = top + px(84.0);
        let sb = px(28.0);
        let lbl_w = px(54.0);
        let val_w = px(64.0);
        // 宽组：从 cx+96 开始：[-][val][+] 然后 高组
        let bx0 = cx + px(96.0);
        st.buttons.push(Btn { id: BTN_AP_W_MINUS, label: "−", kind: BtnKind::Secondary, x: bx0, y: sy, w: sb, h: sb, visible: true });
        st.buttons.push(Btn { id: BTN_AP_W_PLUS, label: "+", kind: BtnKind::Secondary, x: bx0 + sb + val_w + px(6.0), y: sy, w: sb, h: sb, visible: true });
        let hx0 = bx0 + sb * 2 + val_w + px(46.0);
        st.buttons.push(Btn { id: BTN_AP_H_MINUS, label: "−", kind: BtnKind::Secondary, x: hx0, y: sy, w: sb, h: sb, visible: true });
        st.buttons.push(Btn { id: BTN_AP_H_PLUS, label: "+", kind: BtnKind::Secondary, x: hx0 + sb + val_w + px(6.0), y: sy, w: sb, h: sb, visible: true });
        let _ = (lbl_w,);

        // 语言与双击 Ctrl 开关（在右侧区域一行放两枚胶囊）
        let ry = sy + px(56.0);
        st.buttons.push(Btn { id: BTN_AP_LANG, label: if lang_is_en() { "中文（简体）" } else { "English" }, kind: BtnKind::Secondary, x: cx, y: ry, w: px(104.0), h: px(30.0), visible: true });
        st.buttons.push(Btn { id: BTN_AP_DBLCTRL, label: if DOUBLE_CTRL_ON.load(Ordering::Relaxed) { "双击 Ctrl：开" } else { "双击 Ctrl：关" }, kind: BtnKind::Secondary, x: cx + px(112.0), y: ry, w: px(118.0), h: px(30.0), visible: true });
        st.buttons.push(Btn { id: BTN_AP_HOVER_PREVIEW, label: tr("预览悬停卡片"), kind: BtnKind::Secondary, x: cx + px(238.0), y: ry, w: px(112.0), h: px(30.0), visible: true });

        // 卡片外观 2×2 步进器
        let grid_y = ry + px(44.0);
        let col_w = (cw / 2).max(px(180.0));
        let cf_lbls = ["字号", "宽度上限", "最大行数", "配色"];
        let cf_ids = [
            (BTN_AP_CF_MINUS, BTN_AP_CF_PLUS),
            (BTN_AP_CW_MINUS, BTN_AP_CW_PLUS),
            (BTN_AP_CL_MINUS, BTN_AP_CL_PLUS),
            (0u32, BTN_AP_CTHEME), // 配色是单键循环切换
        ];
        for i in 0..4 {
            let col = (i % 2) as i32;
            let row = (i / 2) as i32;
            let x = cx + col as i32 * (col_w + px(4.0));
            let y = grid_y + row * (px(36.0) + px(6.0));
            let lbl_w = px(72.0);
            if cf_ids[i].0 != 0 {
                st.buttons.push(Btn { id: cf_ids[i].0, label: "−", kind: BtnKind::Secondary, x: x + lbl_w, y, w: sb, h: sb, visible: true });
                st.buttons.push(Btn { id: cf_ids[i].1, label: "+", kind: BtnKind::Secondary, x: x + lbl_w + sb + val_w + px(4.0), y, w: sb, h: sb, visible: true });
            } else {
                st.buttons.push(Btn { id: cf_ids[i].1, label: "切换", kind: BtnKind::Secondary, x: x + lbl_w, y, w: px(140.0), h: sb, visible: true });
            }
        }
        let _ = cf_lbls;
    } else {
        let list_top = top + px(46.0);
        let detail_top = st.ch - px(60.0) - px(44.0);
        let row_h = px(44.0);
        let row_pitch = px(50.0);
        let vis_rows = if detail_top > list_top + row_h {
            (((detail_top - px(8.0) - list_top - row_h) / row_pitch).max(0) as usize) + 1
        } else { 1 }.min(30);
        let keys = ap_keys_for_tab(st.ap_tab);
        let max_off = keys.len().saturating_sub(vis_rows);
        if st.ap_scroll > max_off { st.ap_scroll = max_off; }
        for slot in 0..vis_rows {
            let idx = st.ap_scroll + slot;
            if idx >= keys.len() { break; }
            let y = list_top + (slot as i32) * row_pitch;
            st.buttons.push(Btn { id: BTN_AP_MODROW_BASE + slot as u32, label: "模块行", kind: BtnKind::Custom, x: cx, y, w: cw, h: row_h, visible: true });
        }

        // 底部动作栏：选中模块 上移 / 下移 / 显隐 + 恢复默认
        let bh = px(32.0);
        let by = detail_top + (px(44.0) - bh) / 2;
        let mut items = vec![
            (BTN_AP_MOD_UP, "上移", px(62.0)),
            (BTN_AP_MOD_DOWN, "下移", px(62.0)),
            (BTN_AP_MODVIS_BASE, "隐藏/显示", px(102.0)),
        ];
        items.push((BTN_AP_MOD_RESET, "恢复全部模块默认", px(144.0)));
        let tot: i32 = items.iter().map(|i| i.2).sum::<i32>() + px(8.0) * (items.len() as i32 - 1);
        let mut ax = cx + cw - tot;
        for (id, lbl, w) in items {
            let kind = if id == BTN_AP_MODVIS_BASE { BtnKind::Primary } else { BtnKind::Secondary };
            st.buttons.push(Btn { id, label: tr(lbl), kind, x: ax, y: by, w, h: bh, visible: true });
            ax += w + px(8.0);
        }
    }
}

fn draw_chip_pill(st: &State, hdc: HDC, r: RECT, text: &str, active: bool, hover: bool, font: HFONT) {
    let px = |v: f32| (v * st.scale).round() as i32;
    let (bg, fg, brd) = if active {
        (C_ACCENT(), C_WHITE, None)
    } else if hover {
        (C_ROW_HOVER(), C_TEXT(), Some(C_ROW_BORDER()))
    } else {
        (C_SURFACE(), C_TEXT(), Some(C_ROW_BORDER()))
    };
    round_box(hdc, &r, px(9.0), bg, brd);
    let mut rt = r;
    text_in(hdc, text, &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, font, fg);
}

pub fn draw_appearance_page(st: &State, hdc: HDC) {
    let px = |v: f32| (v * st.scale).round() as i32;
    let cx = px(SIDEBAR_W + CONTENT_PAD_X);
    let cw = (st.cw - cx - px(CONTENT_PAD_X)).max(px(200.0));
    let hovered = |id: u32| match st.hover {
        Some(hi) => st.buttons.get(hi).map(|b| b.id == id).unwrap_or(false),
        None => false,
    };
    let find_r = |id: u32| st.buttons.iter().find(|b| b.id == id && b.visible).map(|b| RECT { left: b.x, top: b.y, right: b.x + b.w, bottom: b.y + b.h });

    for (i, title) in ["窗口与外观", "主界面模块", "卡片与小窗"].iter().enumerate() {
        let id = BTN_AP_TAB_BASE + i as u32;
        if let Some(r) = find_r(id) {
            draw_chip_pill(st, hdc, r, tr(title), st.ap_tab == i as u8, hovered(id), st.font_btn);
        }
    }

    if st.ap_tab == 0 {
        // 窗口尺寸行标签与数值
        let y0 = find_r(BTN_AP_WIN_COMPACT).map(|r| r.top).unwrap_or(px(108.0));
        let mut rl = RECT { left: cx, top: y0, right: cx + px(92.0), bottom: y0 + px(30.0) };
        text_in(hdc, tr("窗口尺寸"), &mut rl, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TITLE());

        let mut outer_rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe { GetWindowRect(st.hwnd, &mut outer_rc); }
        let cur_lw = ((outer_rc.right - outer_rc.left) as f32 / st.scale).round() as i32;
        let cur_lh = ((outer_rc.bottom - outer_rc.top) as f32 / st.scale).round() as i32;
        let presets = [(BTN_AP_WIN_COMPACT, 760, 540), (BTN_AP_WIN_DEFAULT, 900, 600), (BTN_AP_WIN_WIDE, 1080, 640), (BTN_AP_WIN_LARGE, 1200, 760)];
        for (id, pw, ph) in presets {
            if let Some(r) = find_r(id) {
                let lbl = format!("{} {}×{}", tr(if id == BTN_AP_WIN_DEFAULT { "默认" } else if id == BTN_AP_WIN_COMPACT { "紧凑" } else if id == BTN_AP_WIN_WIDE { "宽屏" } else { "大屏" }), pw, ph);
                let active = cur_lw == pw && cur_lh == ph;
                draw_chip_pill(st, hdc, r, &lbl, active, hovered(id), st.font_small);
            }
        }

        if let Some(wm) = find_r(BTN_AP_W_MINUS) {
            let mut rwl = RECT { left: cx, top: wm.top, right: cx + px(92.0), bottom: wm.bottom };
            text_in(hdc, tr("窗口宽高"), &mut rwl, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TITLE());
            let wr = RECT { left: wm.right, top: wm.top, right: wm.right + px(66.0), bottom: wm.bottom };
            let mut rw = wr;
            text_in(hdc, &format!("{} px", cur_lw), &mut rw, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_TEXT());
            if let Some(hm) = find_r(BTN_AP_H_MINUS) {
                let hl = RECT { left: hm.left - px(22.0), top: hm.top, right: hm.left, bottom: hm.bottom };
                let mut hl2 = hl;
                text_in(hdc, "高", &mut hl2, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_MUTED());
                let hv = RECT { left: hm.right, top: hm.top, right: hm.right + px(66.0), bottom: hm.bottom };
                let mut rh = hv;
                text_in(hdc, &format!("{} px", cur_lh), &mut rh, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_TEXT());
            }
            let mut rtip = RECT { left: cx, top: wm.bottom + px(4.0), right: cx + cw, bottom: wm.bottom + px(22.0) };
            text_in(hdc, tr("步进每次调整 40px · 也可直接拖动窗口四边或四角自由缩放（最小 760×500）"), &mut rtip, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_MUTED());
        }

        // 语言与双击 Ctrl 右侧说明：不占额外行高，同时提示下方卡片参数实时预览
        if let Some(lr) = find_r(BTN_AP_HOVER_PREVIEW) {
            let mut rll = RECT { left: lr.right + px(12.0), top: lr.top, right: cx + cw, bottom: lr.bottom };
            text_in(hdc, tr("卡片参数实时预览"), &mut rll, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_MUTED());
        }

        if let Some(cfm) = find_r(BTN_AP_CF_MINUS) {

            let cfg = card_cfg_load();
            let col_w = (cw / 2).max(px(180.0));
            let sb = px(28.0);
            let val_w = px(64.0);
            let items = [
                ("正文字号", format!("{} px", cfg.font_px)),
                ("宽度上限", format!("{} px", cfg.max_w)),
                ("最大行数", format!("{} 行", cfg.max_lines)),
                ("配色主题", match cfg.theme { 1 => tr("固定浅色").to_string(), 2 => tr("固定深色").to_string(), _ => tr("跟随系统").to_string() }),
            ];
            for i in 0..4 {
                let x = cx + (i % 2) as i32 * (col_w + px(4.0));
                let y = cfm.top + (i / 2) as i32 * (px(36.0) + px(6.0));
                let mut rlbl = RECT { left: x, top: y, right: x + px(70.0), bottom: y + sb };
                text_in(hdc, tr(items[i].0), &mut rlbl, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_TEXT2());
                if i < 3 {
                    let vr = RECT { left: x + px(72.0) + sb, top: y, right: x + px(72.0) + sb + val_w + px(4.0), bottom: y + sb };
                    let mut rv = vr;
                    text_in(hdc, &items[i].1, &mut rv, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_TEXT());
                }
            }

            // 实时预览卡片
            let prev_top = cfm.top + (px(36.0) + px(6.0)) * 2 + px(14.0);
            let prev_bottom = st.ch - px(68.0);
            if prev_bottom - prev_top > px(56.0) {
                let cfg_w = (cfg.max_w as f32 / 680.0 * (cw as f32) * 0.92).clamp(cw as f32 * 0.42, cw as f32 * 0.96) as i32;
                let (pbg, ptext, ptitle, pborder) = if card_theme_is_dark(&cfg) {
                    (0x1F2025u32, 0xECEEF2u32, 0xF5F6FAu32, 0x3A3E48u32)
                } else {
                    (0xFFFFFFu32, 0x242B3Du32, 0x182033u32, 0xDDE3EEu32)
                };
                let pr = RECT { left: cx, top: prev_top, right: (cx + cfg_w).min(cx + cw), bottom: prev_bottom };
                round_box(hdc, &pr, px(10.0), pbg, Some(pborder));
                let mut rt = RECT { left: pr.left + px(14.0), top: pr.top + px(6.0), right: pr.right - px(10.0), bottom: pr.top + px(28.0) };
                let f_title = make_font((12.0 * st.scale).round() as i32, 700, "Microsoft YaHei UI");
                text_in(hdc, tr("示例：设计素材库 — 实时预览卡片外观"), &mut rt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, f_title, ptitle);
                if !f_title.is_null() { unsafe { DeleteObject(f_title); } }

                let f_body = make_font(((cfg.font_px as f32 * st.scale).min(21.0)).round() as i32, 400, "Microsoft YaHei UI");
                let body_h = ((cfg.font_px as f32 * 1.38 * cfg.max_lines.min(4) as f32) * st.scale).round() as i32;
                let mut rb = RECT { left: pr.left + px(14.0), top: pr.top + px(28.0), right: pr.right - px(12.0), bottom: (pr.top + px(32.0) + body_h).min(pr.bottom - px(8.0)) };
                text_in(hdc, &tr("#设计 #素材 这里是一条备注预览：调整上方字号、行数和配色主题会立即反映在这张卡片上；把鼠标移回文件夹即可看到真实效果。"), &mut rb, DT_LEFT | DT_TOP | DT_WORDBREAK | DT_END_ELLIPSIS | DT_NOPREFIX, f_body, ptext);
                if !f_body.is_null() { unsafe { DeleteObject(f_body); } }
            }
        }
    } else {
        let list_top = find_r(BTN_AP_TAB_BASE).map(|r| r.bottom + px(14.0)).unwrap_or(px(110.0));
        let keys = ap_keys_for_tab(st.ap_tab);
        let sel_key = if keys.iter().any(|k| k == &st.ap_sel_key) {
            st.ap_sel_key.clone()
        } else {
            keys.get(st.ap_scroll).cloned().unwrap_or_default()
        };

        for b in st.buttons.iter().filter(|b| b.id >= BTN_AP_MODROW_BASE && b.id < BTN_AP_MODROW_BASE + 100 && b.visible) {
            let slot = (b.id - BTN_AP_MODROW_BASE) as usize;
            let idx = st.ap_scroll + slot;
            if idx >= keys.len() { continue; }
            let key = &keys[idx];
            if let Some(m) = mod_meta_by_key(key) {
                let is_sel = *key == sel_key;
                let hidden = mod_is_hidden(key);
                let r = btn_rect(b);
                let (bg, brd) = if is_sel {
                    (C_NAV_ACTIVE_BG(), None)
                } else if hovered(b.id) {
                    (C_ROW_HOVER(), None)
                } else {
                    (C_SURFACE(), None)
                };
                round_box(hdc, &r, px(9.0), bg, brd);

                // 左侧序号标签（组标签）
                let group_tag = match m.group { 0 => tr("主界面"), 1 => tr("小窗"), _ => tr("卡片") };
                let gr = RECT { left: r.left + px(10.0), top: r.top + px(11.0), right: r.left + px(62.0), bottom: r.bottom - px(11.0) };
                round_box(hdc, &gr, px(7.0), C_TOOL_BADGE_BG(), None);
                let mut rgt = gr;
                text_in(hdc, group_tag, &mut rgt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_tiny, C_ACCENT_TEXT());

                let mut rn = RECT { left: gr.right + px(10.0), top: r.top + px(3.0), right: r.right - px(86.0), bottom: r.top + px(25.0) };
                text_in(hdc, m.name(), &mut rn, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_btn, if hidden { C_MUTED() } else { C_TITLE() });
                let mut rd = RECT { left: gr.right + px(10.0), top: r.top + px(22.0), right: r.right - px(86.0), bottom: r.bottom - px(2.0) };
                text_in(hdc, m.desc(), &mut rd, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_MUTED());

                // 右侧显隐小胶囊
                let sw = RECT { right: r.right - px(12.0), left: r.right - px(76.0), top: r.top + px(10.0), bottom: r.bottom - px(10.0) };
                let (sbg, sfg) = if hidden { (C_PILL_BG(), C_MUTED()) } else { (C_SUCCESS_BG(), C_GREEN_TEXT()) };
                round_box(hdc, &sw, px(11.0), sbg, None);
                let mut rsw = sw;
                text_in(hdc, if hidden { tr("已隐藏") } else { tr("显示中") }, &mut rsw, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_tiny, sfg);
            }
        }

        // 滚动位置提示（右下底栏左侧）
        {
            let left_reserved = px(62.0) + px(62.0) + px(102.0) + px(144.0) + px(24.0) + px(14.0);
            let by_cap = st.ch - px(104.0) + px(6.0);
            let mut rs = RECT { left: cx, top: by_cap, right: (cx + cw - left_reserved).max(cx + px(40.0)), bottom: by_cap + px(32.0) };
            text_in(hdc, &format!("{} {}–{} / {} 项", tr("模块"), st.ap_scroll + 1, (st.ap_scroll + 10).min(keys.len()), keys.len()), &mut rs, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_MUTED());
        }
    }
}

pub fn ap_selected_key(st: &State) -> String {
    let keys = ap_keys_for_tab(st.ap_tab);
    if keys.iter().any(|k| k == &st.ap_sel_key) {
        st.ap_sel_key.clone()
    } else {
        keys.get(st.ap_scroll).cloned().unwrap_or_default()
    }
}
