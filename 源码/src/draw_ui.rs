use crate::*;

pub fn draw_ui(st: &State, hdc: HDC) {
    let w = st.cw;
    let h = st.ch;
    let full = RECT { left: 0, top: 0, right: w, bottom: h };
    fill_rect_color(hdc, &full, C_BG());
    let now = st.now_ms();

    if st.mode == Mode::Editor {
        draw_editor_compact(st, hdc);
    } else {
        // 一体式浅暖色侧栏：与内容区通过极淡分割线区分，去掉「悬浮白卡套灰底」双层外框
        let side = RECT { left: 0, top: 0, right: st.px(SIDEBAR_W), bottom: h };
        fill_rect_color(hdc, &side, C_SIDEBAR_BG());
        line(hdc, st.px(SIDEBAR_W), 0, st.px(SIDEBAR_W), h, C_ROW_BORDER(), 1);
        let tile = RECT { left: st.px(20.0), top: st.px(22.0), right: st.px(60.0), bottom: st.px(62.0) };
        draw_note_tile(hdc, &tile, st.scale);
        let mut rb = RECT { left: st.px(66.0), top: st.px(22.0), right: st.px(SIDEBAR_W - 10.0), bottom: st.px(62.0) };
        text_in(hdc, "文件夹备注", &mut rb, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TITLE());
        // 版本号全窗口只出现这一次（左下角）
        let mut rv = RECT { left: st.px(24.0), top: h - st.px(40.0), right: st.px(SIDEBAR_W - 12.0), bottom: h - st.px(22.0) };
        text_in(hdc, &format!("v{}", APP_VERSION), &mut rv, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_tiny, C_FAINT());



        let cx = st.px(SIDEBAR_W + CONTENT_PAD_X);
        let cw = w - cx - st.px(CONTENT_PAD_X);
        let mut rt = RECT { left: cx, top: st.px(14.0), right: cx + cw - st.px(84.0), bottom: st.px(40.0) };
        text_in(hdc, page_label(st.page), &mut rt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_page, C_TITLE());
        let mut rs = RECT { left: cx, top: st.px(39.0), right: cx + cw, bottom: st.px(59.0) };
        text_in(hdc, page_subtitle(st.page), &mut rs, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED());

        match st.page {
            Page::General => {
                // PATH 行内「用法」抽屉面板背景与示例
                if st.path_drawer_prog > 0.03 {
                    if let Some(b) = st.buttons.iter().find(|b| b.id == BTN_ROW_PATH) {
                        let rb_y = b.y + b.h;
                        let extra = (st.path_drawer_prog.clamp(0.0, 1.0) * st.px(62.0) as f32).round() as i32;
                        let panel = RECT { left: b.x, top: rb_y + st.px(5.0), right: b.x + b.w, bottom: rb_y + st.px(5.0) + (extra - st.px(4.0)).max(st.px(2.0)) };
                        if panel.bottom > panel.top + st.px(8.0) {
                            round_box(hdc, &panel, st.px(8.0), C_NAV_ACTIVE_BG(), Some(C_ROW_BORDER()));
                            let accent = RECT { left: panel.left + st.px(6.0), top: panel.top + st.px(10.0), right: panel.left + st.px(9.0), bottom: panel.bottom - st.px(10.0) };
                            if accent.bottom > accent.top {
                                round_box(hdc, &accent, st.px(1.5), C_ACCENT(), None);
                            }
                            if extra >= st.px(46.0) {
                                let cp_left = st.buttons.iter().find(|x| x.id == BTN_PATH_COPY).map(|c| c.x).unwrap_or(panel.right - st.px(90.0));
                                let mut r1 = RECT { left: panel.left + st.px(18.0), top: panel.top + st.px(6.0), right: cp_left - st.px(10.0), bottom: panel.top + st.px(26.0) };
                                text_in(hdc, "FolderRemark --set \"D:\\资料\" \"季度归档\"", &mut r1, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_mono, C_CODE_KEY());
                                let mut r2 = RECT { left: panel.left + st.px(18.0), top: panel.top + st.px(26.0), right: panel.right - st.px(14.0), bottom: panel.bottom - st.px(4.0) };
                                text_in(hdc, "也可右键菜单「备注」图形化编辑（新开的终端生效）", &mut r2, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_MUTED());
                            }
                        }
                    }
                }
            }
            Page::Shortcuts => draw_shortcuts_page(st, hdc, cx, cw),
            Page::Startup => draw_startup_page(st, hdc, cx, cw),
            Page::Mcp => draw_mcp_page(st, hdc),
            Page::Overview => draw_overview_page(st, hdc),
            Page::Appearance => draw_appearance_page(st, hdc),
        }
    }

    // 按钮 + 侧栏导航 + 自绘窗口按钮
    for (i, b) in st.buttons.iter().enumerate() {
        if !b.visible {
            continue;
        }
        let hovered = st.hover == Some(i);
        let pressed = st.pressed == Some(i);
        let rc = RECT { left: b.x, top: b.y, right: b.x + b.w, bottom: b.y + b.h };
        if b.id == BTN_DARK_MODE {
            draw_dark_mode_btn(st, hdc, b, hovered, pressed, &rc);
            continue;
        }
        match b.kind {
            BtnKind::Custom => {} // 页面绘制函数已自绘完成
            BtnKind::Nav => {
                let page = if b.id >= BTN_NAV_BASE { page_from_code(b.id - BTN_NAV_BASE) } else { None };
                let active = page == Some(st.page);
                if active {
                    round_box(hdc, &rc, st.px(10.0), C_NAV_ACTIVE_BG(), None);
                } else if hovered {
                    round_box(hdc, &rc, st.px(10.0), C_NAV_HOVER(), None);
                }
                if let Some(p) = page {
                    // 图标直接置于胶囊底上，不再叠一层白色小方块底托
                    draw_nav_icon(hdc, p, b.x + st.px(21.0), b.y + b.h / 2, if active { C_ACCENT() } else if hovered { C_TEXT2() } else { C_MUTED() }, st.scale);
                    let mut rl = RECT { left: b.x + st.px(42.0), top: b.y, right: b.x + b.w - st.px(8.0), bottom: b.y + b.h };
                    text_in(hdc, page_label(p), &mut rl, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, if active { st.font_btn } else { st.font_ui }, if active { C_ACCENT_TEXT() } else { C_TEXT2() });
                }
            }
            BtnKind::Row => {
                if slot_of_row_id(b.id).is_some() {
                    draw_sc_row(st, hdc, b, &rc, hovered);
                    continue;
                }
                let (ctl, title, desc, icon) = row_meta(st, b.id);
                let is_plugin_row = b.id >= BTN_PLUGIN_BASE && b.id < BTN_NAV_BASE;
                let is_dim_row = b.id == BTN_ROW_HOVERDELAY && st.delay_dim < 0.999;
                let dim = if b.id == BTN_ROW_HOVERDELAY { st.delay_dim.clamp(0.0, 1.0) } else { 1.0 };
                let bg = if is_dim_row { lerp_color(C_SURFACE(), C_BG(), (1.0 - dim) * 0.65) } else if hovered && !matches!(b.id, BTN_ROW_HOVERDELAY) { C_ROW_HOVER() } else { C_SURFACE() };
                // 柔和无边框卡片：用白/暖底与浅靛蓝悬停底色区分层级，不再画蓝描边
                round_box(hdc, &rc, st.px(12.0), bg, None);
                let is = st.px(ROW_ICON);
                let tile = RECT {
                    left: b.x + st.px(16.0),
                    top: b.y + (b.h - is) / 2,
                    right: b.x + st.px(16.0) + is,
                    bottom: b.y + (b.h - is) / 2 + is,
                };
                draw_row_icon(hdc, icon, &tile, st.scale, lerp_color(if hovered { C_ACCENT_TEXT() } else { C_TEXT2() }, C_FAINT(), 1.0 - dim));

                let text_l = b.x + st.px(64.0);
                let mut text_r = rc.right - st.px(14.0);
                match &ctl {
                    RowCtl::Switch(checked) => {
                        let sw_w = st.px(SWITCH_W);
                        let sw_h = st.px(SWITCH_H);
                        let sw_x = rc.right - st.px(18.0) - sw_w;
                        let sw_y = (rc.top + rc.bottom - sw_h) / 2;
                        let (pos, vel) = st.switch_visual(b.id, *checked);
                        draw_switch_pos(hdc, sw_x, sw_y, sw_w, sw_h, pos, vel);
                        text_r = sw_x - st.px(14.0);
                        if b.id == BTN_PATH_USAGE || b.id == BTN_ROW_PATH {
                            // 给「用法」链接留出固定位置，描述永不与之重叠
                            text_r = (sw_x - st.px(10.0) - st.px(48.0) - st.px(10.0)).min(text_r);
                        }
                        if is_plugin_row {
                            let detail_x = sw_x - st.px(12.0) - st.px(44.0);
                            let rm_x = detail_x - st.px(4.0) - st.px(PLUGIN_REMOVE_W);
                            text_r = rm_x - st.px(10.0);
                        }
                    }
                    RowCtl::Key(_) => {}
                    RowCtl::Stepper(_) => {
                        let sb = st.px(STEP_BTN);
                        let sv = st.px(STEP_VAL);
                        let minus_x = b.x + b.w - st.px(18.0) - sb - sv - sb;
                        text_r = minus_x - st.px(14.0);
                    }
                }
                let mut rct = RECT { left: text_l, top: b.y + st.px(11.0), right: text_r, bottom: b.y + st.px(31.0) };
                text_in(hdc, &title, &mut rct, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_btn, lerp_color(C_TITLE(), C_FAINT(), 1.0 - dim));
                let desc_right = if is_plugin_row {
                    if let Some(_) = st.plugins.get((b.id - BTN_PLUGIN_BASE) as usize).filter(|p| p.missing) {
                        // 文件缺失红标贴在描述行右侧，描述文字自然截断在标签左边
                        let bw = est_text_px("文件不存在", 11.5 * st.scale).ceil() as i32 + st.px(18.0);
                        let bh = st.px(20.0);
                        let bt = b.y + st.px(33.0);
                        let br = RECT { left: text_r - bw, top: bt, right: text_r, bottom: (bt + bh).min(b.y + b.h - st.px(4.0)) };
                        round_box(hdc, &br, br.bottom - br.top, C_DANGER_BG(), Some(C_DANGER_BORDER()));
                        let mut rbt = br;
                        rbt.left += st.px(2.0);
                        rbt.right -= st.px(2.0);
                        text_in(hdc, "文件不存在", &mut rbt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_tiny, C_DANGER());
                        text_r - bw - st.px(8.0)
                    } else { text_r }
                } else { text_r };
                let mut rcd = RECT { left: text_l, top: b.y + st.px(32.0), right: desc_right.max(text_l + st.px(40.0)), bottom: b.y + st.px(52.0) };
                text_in(hdc, &desc, &mut rcd, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, lerp_color(C_MUTED(), C_FAINT(), 1.0 - dim));
            }
            BtnKind::Chrome => {
                let is_close = b.label == "close";
                if hovered {
                    let bg = if is_close { C_DANGER_BG() } else { C_NAV_HOVER() };
                    round_box(hdc, &rc, st.px(7.0), bg, None);
                }
                let col = if is_close && hovered { C_DANGER() } else { C_TEXT2() };
                let cx0 = b.x + b.w / 2;
                let cy0 = b.y + b.h / 2;
                let d = st.px(5.0);
                let lw = ((1.2 * st.scale).round() as i32).max(2);
                if is_close {
                    line(hdc, cx0 - d, cy0 - d, cx0 + d, cy0 + d, col, lw);
                    line(hdc, cx0 - d, cy0 + d, cx0 + d, cy0 - d, col, lw);
                } else {
                    line(hdc, cx0 - d, cy0, cx0 + d, cy0, col, lw);
                }
            }
            BtnKind::Primary => {
                if (b.id == BTN_COPY_MCP || b.id == BTN_COPY_AI_PROMPT) && ((b.id == BTN_COPY_MCP && st.mcp_copied_until > now) || (b.id == BTN_COPY_AI_PROMPT && st.ai_prompt_copied_until > now)) {
                    round_box(hdc, &rc, st.px(9.0), C_GREEN(), None);
                    let mut r = rc;
                    text_in(hdc, "✓ 已复制", &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_WHITE);
                } else if b.id == BTN_SAVE && st.save_anim_until > now {
                    round_box(hdc, &rc, st.px(9.0), C_GREEN(), None);
                    let mut r = rc;
                    text_in(hdc, "✓ 已保存", &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_WHITE);
                } else {
                    let fill = if pressed { C_ACCENT_DARKER() } else if hovered { C_ACCENT_DARK() } else { C_ACCENT() };
                    round_box(hdc, &rc, st.px(9.0), fill, None);
                    let mut r = rc;
                    text_in(hdc, tr(b.label), &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_WHITE);
                }
            }
            BtnKind::Secondary => {
                if b.id == BTN_COPY_MCP && st.mcp_copied_until > now {
                    round_box(hdc, &rc, st.px(9.0), C_SUCCESS_BG(), Some(C_SUCCESS_BORDER()));
                    let mut r = rc;
                    text_in(hdc, "✓ 已复制", &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_GREEN_TEXT());
                    continue;
                }
                if b.id == BTN_HOVER_MINUS {
                    // 连体步进器三个分段共享同一个外框：只在 minus 段绘制一次完整控件，避免后画分段覆盖文字
                    draw_stepper_seg(st, hdc, b, hovered, pressed);
                    continue;
                }
                if b.id == BTN_HOVER_PLUS || (b.id == BTN_ROW_HOVERDELAY && b.label == "val") {
                    continue;
                }
                if b.id == BTN_SC_RESET && st.sc_reset_until > now {
                    round_box(hdc, &rc, st.px(9.0), C_SUCCESS_BG(), Some(C_SUCCESS_BORDER()));
                    let mut r = rc;
                    text_in(hdc, "✓ 已恢复默认", &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_GREEN_TEXT());
                    continue;
                }
                if b.id == BTN_PATH_COPY && st.path_copied_until > now {
                    round_box(hdc, &rc, st.px(8.0), C_SUCCESS_BG(), Some(C_SUCCESS_BORDER()));
                    let mut r = rc;
                    text_in(hdc, "已复制", &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_GREEN_TEXT());
                    continue;
                }
                // Fluent 弱填充风格次级按钮：默认柔和暖灰填充、无边框，悬停底色递进
                let fill = if pressed { C_PRESS_LIGHT() } else if hovered { C_SECONDARY_HOVER() } else if b.id == BTN_PATH_COPY { C_SURFACE() } else { C_SECONDARY_BG() };
                round_box(hdc, &rc, st.px(8.0), fill, None);
                let mut r = rc;
                text_in(hdc, tr(b.label), &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, if hovered { C_TITLE() } else { C_TEXT2() });
            }
            BtnKind::Danger => {
                if b.id == BTN_DELETE && st.del_armed_until > now {
                    // 两段确认中的实心红按钮 + 底部 3 秒倒计时进度条
                    let fill = if hovered || pressed { C_DANGER_SOLID_HOVER() } else { C_DANGER() };
                    round_box(hdc, &rc, st.px(9.0), fill, None);
                    let mut rt = RECT { left: rc.left, top: rc.top, right: rc.right, bottom: rc.bottom - st.px(6.0) };
                    text_in(hdc, "确认删除", &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_WHITE);
                    let bx0 = rc.left + st.px(10.0);
                    let bw_total = (rc.right - rc.left) - st.px(20.0);
                    let pb_top = rc.bottom - st.px(7.0);
                    let ptr = RECT { left: bx0, top: pb_top, right: bx0 + bw_total, bottom: pb_top + st.px(3.0) };
                    round_box(hdc, &ptr, st.px(1.0), C_DANGER_SOLID_HOVER(), None);
                    let rem = ((st.del_armed_until - now) as f32 / 3000.0).clamp(0.0, 1.0);
                    let fw = (bw_total as f32 * rem).round() as i32;
                    if fw >= 2 {
                        let fr = RECT { left: bx0, top: pb_top, right: bx0 + fw, bottom: ptr.bottom };
                        round_box(hdc, &fr, st.px(1.0), C_WHITE, None);
                    }
                } else if b.id == BTN_DELETE {
                    // 低调幽灵红按钮：默认无底色，悬停淡红底
                    let fill = if pressed { C_DANGER_PRESS() } else if hovered { C_DANGER_BG() } else { C_BG() };
                    round_box(hdc, &rc, st.px(9.0), fill, if hovered { Some(C_DANGER_BORDER()) } else { None });
                    let mut r = rc;
                    text_in(hdc, "删除备注", &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_DANGER_TEXT());
                } else {
                    let fill = if pressed { C_DANGER_PRESS() } else if hovered { C_DANGER_BG() } else { C_SURFACE() };
                    round_box(hdc, &rc, st.px(9.0), fill, Some(C_DANGER_BORDER()));
                    let mut r = rc;
                    text_in(hdc, tr(b.label), &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_DANGER_TEXT());
                }
            }
            BtnKind::Link => {
                let is_rm = b.id >= BTN_PLUGIN_REMOVE_BASE && b.id < BTN_PLUGIN_REMOVE_BASE + 100;
                if hovered {
                    round_box(hdc, &rc, st.px(6.0), if is_rm { C_DANGER_BG() } else { C_ACCENT_SOFT() }, None);
                }
                if b.id == BTN_PATH_USAGE || (b.id >= BTN_PLUGIN_DETAIL_BASE && b.id < BTN_PLUGIN_DETAIL_BASE + 100) {
                    let open = if b.id == BTN_PATH_USAGE {
                        st.path_drawer_open
                    } else {
                        st.plugin_detail_idx == Some((b.id - BTN_PLUGIN_DETAIL_BASE) as usize)
                    };
                    let lbl = if open { "收起" } else if b.id == BTN_PATH_USAGE { "用法" } else { "详情" };
                    let mut r = RECT { left: b.x + st.px(3.0), top: b.y, right: b.x + b.w - st.px(12.0), bottom: b.y + b.h };
                    text_in(hdc, lbl, &mut r, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_ACCENT_TEXT());
                    draw_chevron(hdc, b.x + b.w - st.px(9.0), b.y + b.h / 2, if open { 1 } else { 0 }, C_ACCENT_TEXT(), st.scale);
                } else {
                    let (lbl, col) = if is_rm {
                        ("移除", if hovered { C_DANGER_TEXT() } else { C_MUTED() })
                    } else if b.id == BTN_COPY_ED_PATH {
                        if st.path_copied_until > now { ("已复制", C_GREEN_TEXT()) } else { ("复制", C_ACCENT_TEXT()) }
                    } else {
                        (b.label, C_ACCENT_TEXT())
                    };
                    let mut r = rc;
                    text_in(hdc, lbl, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, col);
                }
            }
        }
    }

    // MCP 复制成功的 TeachingTip 浮层：位于复制按钮正下方、右对齐按钮边缘，完全收在窗口内不压标题
    if st.mcp_copied_until > now {
        if let Some(b) = st.buttons.iter().find(|x| x.id == BTN_COPY_MCP) {
            let bw = st.px(246.0);
            let bh = st.px(30.0);
            let tip_right = (b.x + b.w).min(w - st.px(20.0));
            let tip_left = (tip_right - bw).max(st.px(SIDEBAR_W + CONTENT_PAD_X));
            let top = b.y + b.h + st.px(8.0);
            let tip = RECT { left: tip_left, top, right: tip_left + bw, bottom: top + bh };
            round_box(hdc, &tip, st.px(8.0), C_TIP_DARK(), None);
            let mut rt = tip;
            text_in(hdc, "已复制到剪贴板，去 AI 客户端粘贴即可", &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_tiny, C_WHITE);
        }
    }

    // AI 提示词复制成功 TeachingTip
    if st.ai_prompt_copied_until > now {
        if let Some(b) = st.buttons.iter().find(|x| x.id == BTN_COPY_AI_PROMPT && x.visible) {
            let bw = st.px(266.0);
            let bh = st.px(30.0);
            let tip_right = (b.x + b.w).min(w - st.px(16.0));
            let tip_left = (tip_right - bw).max(st.px(SIDEBAR_W + CONTENT_PAD_X));
            let top = b.y + b.h + st.px(8.0);
            let tip = RECT { left: tip_left, top, right: tip_left + bw, bottom: top + bh };
            round_box(hdc, &tip, st.px(8.0), C_TIP_DARK(), None);
            let mut rt = tip;
            text_in(hdc, "AI 提示词已复制，粘贴给 AI 即可规范读写与自纠错", &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_tiny, C_WHITE);
        }
    }

    // 无系统标题栏：自绘 1px 窗口边框
    line(hdc, 0, 0, w - 1, 0, C_WINDOW_BORDER(), 1);
    line(hdc, 0, h - 1, w - 1, h - 1, C_WINDOW_BORDER(), 1);
    line(hdc, 0, 0, 0, h - 1, C_WINDOW_BORDER(), 1);
    line(hdc, w - 1, 0, w - 1, h - 1, C_WINDOW_BORDER(), 1);

    // 主界面：状态提示 + 页脚
    if st.mode == Mode::Config {
        let cx = st.px(SIDEBAR_W + CONTENT_PAD_X);
        let cw = w - cx - st.px(CONTENT_PAD_X);
        if !st.status.is_empty() {
            let mut rcs = RECT { left: cx, top: h - st.px(54.0), right: cx + cw, bottom: h - st.px(34.0) };
            text_in(hdc, &st.status, &mut rcs, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, if st.status_ok { C_ACCENT_TEXT() } else { C_DANGER_TEXT() });
        }
        let mut rcf = RECT { left: cx, top: h - st.px(28.0), right: cx + cw, bottom: h - st.px(10.0) };
        text_in(hdc, tr(FOOTER_TEXT), &mut rcf, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED());
    }
}


