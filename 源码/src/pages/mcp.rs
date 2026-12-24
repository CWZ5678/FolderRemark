use crate::*;

pub fn draw_json_line_color(hdc: HDC, s: &str, r: &mut RECT, font: HFONT, color: u32) {
    let is_key = s.trim_start().starts_with('"');
    let c = if s.trim().starts_with("//") { C_MUTED() } else if is_key { C_ACCENT_TEXT() } else { color };
    text_in(hdc, s, r, DT_LEFT | DT_TOP | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, font, c);
}

pub fn draw_mcp_page(st: &State, hdc: HDC) {
    let cx = st.px(SIDEBAR_W + CONTENT_PAD_X);
    let cw = st.cw - cx - st.px(CONTENT_PAD_X);
    let mcp_top = st.px(64.0);

    // 顶部卡片：左侧图标 + 标题与说明（右侧预留两颗按钮的位置），下方紧凑 JSON 预览
    let cfg_vis = !mod_is_hidden("mcp_config");
    let compact_h = st.ch < st.px(610.0);
    let card_h = if cfg_vis && !compact_h { st.px(132.0) } else { st.px(58.0) };
    let card = RECT { left: cx, top: mcp_top, right: cx + cw, bottom: mcp_top + card_h };
    round_box_ring(hdc, &card, st.px(10.0), C_SURFACE(), C_ROW_BORDER(), 1);
    let sq = RECT { left: card.left + st.px(12.0), top: card.top + st.px(11.0), right: card.left + st.px(48.0), bottom: card.top + st.px(47.0) };
    round_box(hdc, &sq, st.px(8.0), C_ACCENT_SOFT(), None);
    let mut rsi = sq;
    text_in(hdc, "AI", &mut rsi, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_page, C_ACCENT_TEXT());

    let title_r = card.right - st.px(252.0);
    let mut rt = RECT { left: sq.right + st.px(12.0), top: card.top + st.px(9.0), right: title_r, bottom: card.top + st.px(31.0) };
    text_in(hdc, tr("MCP 连接器"), &mut rt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_btn, C_TEXT());
    let mut rs = RECT { left: sq.right + st.px(12.0), top: card.top + st.px(30.0), right: title_r, bottom: card.top + st.px(49.0) };
    text_in(hdc, tr("AI 读写备注 · 只写 desktop.ini，不动文件"), &mut rs, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED());

    if cfg_vis && !compact_h {
        let code_r = RECT { left: card.left + st.px(12.0), top: card.top + st.px(52.0), right: card.right - st.px(12.0), bottom: card.bottom - st.px(10.0) };
        round_box(hdc, &code_r, st.px(7.0), C_BG(), Some(C_ROW_BORDER()));
        let l1 = "\"mcpServers\": { \"folder-remark\": {".to_string();
        let l2 = format!("  \"command\": \"{}\", \"args\": [\"--mcp\"]", st.exe.replace('\\', "\\\\"));
        let l3 = "} }".to_string();
        let lines = [l1, l2, l3];
        let lh = st.px(18.0);
        let mut ty = code_r.top + st.px(5.0);
        for l in &lines {
            let mut r = RECT { left: code_r.left + st.px(10.0), top: ty, right: code_r.right - st.px(8.0), bottom: ty + lh };
            draw_json_line_color(hdc, l, &mut r, st.font_mono, C_TEXT2());
            ty += lh;
        }
    }

    // 工具网格：2 列 × 6 行共 11 个
    let ty_hdr = card.bottom + st.px(11.0);
    let mut th = RECT { left: cx, top: ty_hdr, right: cx + cw - st.px(190.0), bottom: ty_hdr + st.px(20.0) };
    text_in(hdc, tr("内置 MCP 工具（11 个）"), &mut th, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_TEXT());
    if cw > st.px(540.0) {
        let mut ts = RECT { left: cx + cw - st.px(200.0), top: ty_hdr + st.px(2.0), right: cx + cw, bottom: ty_hdr + st.px(20.0) };
        text_in(hdc, tr("写入全部记入撤销历史"), &mut ts, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_MUTED());
    }

    let tools = [
        ("note_query", "Q", tr("查询指定文件夹备注")),
        ("note_list", "L", tr("列出子文件夹备注")),
        ("note_add", "A", tr("新增备注（已有则跳过）")),
        ("note_update", "U", tr("修改已有备注")),
        ("note_set", "S", tr("新增或覆盖备注")),
        ("note_delete", "D", tr("删除备注（可撤销）")),
        ("folder_inspect", "I", tr("目录体检/统计/关联/过时")),
        ("note_search", "F", tr("关键词与 #标签 搜索")),
        ("note_batch_set", "B", tr("整批校验后批量写入")),
        ("note_stats", "T", tr("标签分布与备注统计")),
        ("note_undo", "Z", tr("按批次或单目录回滚")),
    ];
    let gap = st.px(10.0);
    let chip_w = (cw - gap) / 2;
    let gy = if compact_h { st.px(6.0) } else { st.px(8.0) };
    let grid_top = ty_hdr + st.px(25.0);
    // 自适应窗口高度：矮窗口下自动压缩芯片间距与高度，避免与底部状态行重叠
    let avail_h = (st.ch - st.px(62.0)) - grid_top;
    let chip_h = ((avail_h - 5 * gy) / 6).clamp(st.px(30.0), st.px(42.0));
    for (i, (name, tag, desc)) in tools.iter().enumerate() {
        let col = (i % 2) as i32;
        let row = (i / 2) as i32;
        let l = cx + col * (chip_w + gap);
        let t = grid_top + row * (chip_h + gy);
        let r = RECT { left: l, top: t, right: l + chip_w, bottom: t + chip_h };
        round_box_ring(hdc, &r, st.px(9.0), C_SURFACE(), C_ROW_BORDER(), 1);
        let ts = (chip_h - st.px(12.0)).min(st.px(24.0));
        let ttop = r.top + (chip_h - ts) / 2;
        let tile = RECT { left: r.left + st.px(9.0), top: ttop, right: r.left + st.px(9.0) + ts, bottom: ttop + ts };
        let tile_bg = if i < 6 { C_PILL_BG() } else { C_ACCENT_SOFT() };
        round_box(hdc, &tile, st.px(6.0), tile_bg, None);
        let mut trc = tile;
        text_in(hdc, tag, &mut trc, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_ACCENT_TEXT());
        let by = r.top + (chip_h - st.px(35.0)).max(0) / 2;
        let mut rn = RECT { left: tile.right + st.px(10.0), top: by, right: r.right - st.px(6.0), bottom: by + st.px(19.0) };
        text_in(hdc, name, &mut rn, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_mono_b, C_TEXT());
        let mut rd = RECT { left: tile.right + st.px(10.0), top: by + st.px(17.0), right: r.right - st.px(6.0), bottom: by + st.px(34.0) };
        text_in(hdc, desc, &mut rd, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_MUTED());
    }

}
