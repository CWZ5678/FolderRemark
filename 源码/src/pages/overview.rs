use crate::*;
use std::sync::{Mutex, OnceLock};

pub const BTN_OV_EXPORT_MENU: u32 = 919;

#[derive(Clone, Copy)]
pub struct OvMetrics {
    pub cx: i32, pub cw: i32,
    pub row1_y: i32, pub row1_h: i32,
    pub search_y: i32, pub search_h: i32,
    pub filter_y: i32, pub filter_h: i32,
    pub list_top: i32, pub list_bottom: i32,
    pub row_h: i32, pub row_pitch: i32,
    pub vis_slots: usize,
    pub detail_top: i32, pub detail_h: i32,
}

pub fn overview_metrics(w: i32, h: i32, sc: f32) -> OvMetrics {
    let px = |v: f32| (v * sc).round() as i32;
    let cx = px(SIDEBAR_W + CONTENT_PAD_X);
    let cw = (w - cx - px(CONTENT_PAD_X)).max(px(200.0));
    let row1_y = px(64.0);
    let row1_h = px(32.0);
    let search_y = px(104.0);
    let search_h = px(34.0);
    let filter_y = px(146.0);
    let filter_h = px(24.0);
    let list_top = px(178.0);
    let detail_h = px(52.0);
    let detail_top = h - px(60.0) - detail_h;
    let list_bottom = detail_top - px(8.0);
    let row_h = px(64.0);
    let row_pitch = px(72.0);
    let vis_slots = if list_bottom > list_top + row_h {
        (((list_bottom - list_top - row_h) / row_pitch).max(0) as usize) + 1
    } else { 1 }.min(20);
    OvMetrics { cx, cw, row1_y, row1_h, search_y, search_h, filter_y, filter_h, list_top, list_bottom, row_h, row_pitch, vis_slots, detail_top, detail_h }
}

pub fn overview_search_box_client_rect(st: &State, m: &OvMetrics) -> RECT {
    let sc = st.scale;
    let px = move |v: f32| (v * sc).round() as i32;
    RECT { left: m.cx + px(34.0), top: m.search_y + px(4.0), right: m.cx + m.cw - px(12.0), bottom: m.search_y + m.search_h - px(4.0) }
}

pub fn overview_query(st: &State) -> String {
    if st.ov_search.is_null() { String::new() } else { get_edit_text(st.ov_search) }
}

/// 纯过滤（总览列表缓存内层）：仅文本/标签筛选，不读磁盘
pub fn overview_filter_notes(items: &[NoteItem], q: &str, tag: &str) -> Vec<NoteItem> {
    filter_note_items(items, q, tag, 600)
}

type OvCacheKey = (u64, String, String, bool, String);
static OV_CACHE: OnceLock<Mutex<(OvCacheKey, std::sync::Arc<Vec<NoteItem>>)>> = OnceLock::new();

pub fn overview_filtered_items(st: &State) -> std::sync::Arc<Vec<NoteItem>> {
    let q = overview_query(st);
    let key: OvCacheKey = (index_generation(), q.clone(), st.ov_filter_tag.clone(), st.ov_stale_only, st.ov_backlinks_mode.clone().unwrap_or_default());
    let cell = OV_CACHE.get_or_init(|| Mutex::new((key.clone(), std::sync::Arc::new(Vec::new()))));
    if let Ok(mut g) = cell.lock() {
        if g.0 == key {
            return g.1.clone();
        }
        let all = index_notes_snapshot();
        let base: std::sync::Arc<Vec<NoteItem>> = match &st.ov_backlinks_mode {
            Some(target) => {
                let paths = note_backlinks_for(target, &all);
                std::sync::Arc::new(all.iter().filter(|it| paths.iter().any(|p| note_paths_match(p, &it.path))).cloned().collect())
            }
            None => all.clone(),
        };
        let mut list = if st.ov_backlinks_mode.is_none() { filter_index_arc(&all, &q, &st.ov_filter_tag, 600) } else { overview_filter_notes(&base, &q, &st.ov_filter_tag) };
        if st.ov_stale_only {
            list.retain(|it| stale_info_for(&it.path).is_some());
        }
        let arc_list = std::sync::Arc::new(list);
        *g = (key, arc_list.clone());
        return arc_list;
    }
    index_notes_snapshot()
}

pub fn overview_selected_item(st: &State, list: &[NoteItem]) -> Option<NoteItem> {
    if !st.ov_sel_path.is_empty() {
        if let Some(it) = list.iter().find(|it| note_paths_match(&it.path, &st.ov_sel_path)) {
            return Some(it.clone());
        }
    }
    list.first().cloned()
}

fn push_ov_btn(st: &mut State, id: u32, label: &'static str, kind: BtnKind, x: i32, y: i32, w: i32, h: i32, dy: i32) {
    st.buttons.push(Btn { id, label: tr(label), kind, x, y: y + dy, w, h, visible: true });
}

pub fn layout_overview(st: &mut State, page_dy: i32) {
    let m = overview_metrics(st.cw, st.ch, st.scale);
    let sc = st.scale;
    let px = move |v: f32| (v * sc).round() as i32;
    let gap = px(8.0);

    // 第一行：左侧标签切换，右侧导出/导入/刷新
    push_ov_btn(st, BTN_OV_TAB_NOTES, "备注列表", BtnKind::Custom, m.cx, m.row1_y, px(92.0), m.row1_h, page_dy);
    push_ov_btn(st, BTN_OV_TAB_UNDO, "撤销中心", BtnKind::Custom, m.cx + px(92.0) + gap, m.row1_y, px(92.0), m.row1_h, page_dy);

    let bh = px(32.0);
    let btn_y = m.row1_y;
    // 右侧按钮组（不随 dy 抖动的按钮同样走按钮绘制）
    let w_refresh = px(88.0);
    let w_exp = px(88.0);
    let w_imp = px(88.0);
    let total_r = w_refresh + w_exp + w_imp + gap * 2;
    let mut rx = m.cx + m.cw - total_r;
    push_ov_btn(st, BTN_OV_SCAN, "刷新扫描", BtnKind::Secondary, rx, btn_y, w_refresh, bh, page_dy);
    rx += w_refresh + gap;
    push_ov_btn(st, BTN_OV_EXPORT_MENU, "导出备份", BtnKind::Secondary, rx, btn_y, w_exp, bh, page_dy);
    rx += w_exp + gap;
    push_ov_btn(st, BTN_OV_IMPORT, "导入备份", BtnKind::Secondary, rx, btn_y, w_imp, bh, page_dy);

    // 过滤条：过时筛选 + 标签清除 + （可选）反链模式退出
    push_ov_btn(st, BTN_OV_STALE_FILTER, "只看可能过时", BtnKind::Custom, m.cx, m.filter_y, px(120.0), m.filter_h, page_dy);
    let mut fx = m.cx + px(120.0) + gap;
    if !st.ov_filter_tag.is_empty() {
        let w = px(48.0) + (st.ov_filter_tag.chars().count().min(14) as i32) * px(13.0);
        push_ov_btn(st, BTN_OV_CLEAR_TAG, "清除标签", BtnKind::Custom, fx, m.filter_y, w, m.filter_h, page_dy);
        fx += w + gap;
    }
    let _ = fx;

    if !st.ov_tab_undo {
        let list = overview_filtered_items(st);
        let total_pages = (list.len() + m.vis_slots - 1) / m.vis_slots.max(1);
        let max_page = total_pages.saturating_sub(1);
        if st.ov_scroll > max_page { st.ov_scroll = max_page; }
        // 页码式偏移：ov_scroll 存起始索引（滚轮一次步进 3）
        let start = st.ov_scroll.min(list.len().saturating_sub(1).max(0));
        st.ov_scroll = start;
        for i in 0..m.vis_slots {
            if start + i >= list.len() { break; }
            let y = m.list_top + (i as i32) * m.row_pitch;
            push_ov_btn(st, BTN_OV_ROW_BASE + i as u32, "备注条目", BtnKind::Custom, m.cx, y, m.cw, m.row_h, page_dy);
        }

        // 详情栏：右侧 4 个动作按钮（+ 可选重置基准）
        let sel = overview_selected_item(st, &list);
        let dy_top = m.detail_top + (m.detail_h - bh) / 2;
        let mut actions: Vec<(u32, &'static str, BtnKind, i32)> = Vec::new();
        actions.push((BTN_OV_EDIT_SEL, "编辑备注", BtnKind::Primary, px(88.0)));
        actions.push((BTN_OV_OPEN_SEL, "打开目录", BtnKind::Secondary, px(88.0)));
        actions.push((BTN_OV_COPY_SEL, "复制备注", BtnKind::Secondary, px(88.0)));
        actions.push((BTN_OV_BACKLINKS, if st.ov_backlinks_mode.is_some() { "返回全部" } else { "查反向引用" }, BtnKind::Secondary, px(96.0)));
        let sum_w: i32 = actions.iter().map(|a| a.3).sum::<i32>() + gap * (actions.len() as i32 - 1);
        let mut ax = m.cx + m.cw - sum_w;
        for (id, lbl, kind, w) in actions {
            push_ov_btn(st, id, lbl, kind, ax, dy_top, w, bh, page_dy);
            ax += w + gap;
        }

        // 选中备注的标签胶囊（最多 3 个，可点击筛选）
        if let Some(it) = sel {
            let tags = extract_tags(&it.note);
            let mut tx = m.cx;
            for (j, t) in tags.iter().take(3).enumerate() {
                let tw = px(44.0) + (t.chars().count().min(10) as i32) * px(12.0);
                if tx + tw > ax - px(10.0) { break; }
                push_ov_btn(st, BTN_OV_TAGCHIP_BASE + j as u32, "标签筛选", BtnKind::Custom, tx, dy_top + (bh - px(28.0)) / 2, tw, px(28.0), page_dy);
                tx += tw + (px(6.0));
            }
        }
    } else {
        // 撤销中心列表
        let entries = undo_log_shared();
        let max_off = entries.len().saturating_sub(m.vis_slots.max(1));
        if st.ov_scroll > max_off { st.ov_scroll = max_off; }
        for i in 0..m.vis_slots {
            if st.ov_scroll + i >= entries.len() { break; }
            let y = m.list_top + (i as i32) * m.row_pitch;
            push_ov_btn(st, BTN_OV_ROW_BASE + i as u32, "撤销记录", BtnKind::Custom, m.cx, y, m.cw, m.row_h, page_dy);
        }
        let dy_top = m.detail_top + (m.detail_h - bh) / 2;
        let w1 = px(112.0);
        let w2 = px(120.0);
        let total = w1 + w2 + gap;
        let mut ax = m.cx + m.cw - total;
        push_ov_btn(st, BTN_OV_UNDO_SEL, "撤销这条", BtnKind::Primary, ax, dy_top, w1, bh, page_dy);
        ax += w1 + gap;
        push_ov_btn(st, BTN_OV_UNDO_BATCH, "整批撤销", BtnKind::Secondary, ax, dy_top, w2, bh, page_dy);
    }
}

pub fn draw_overview_page(st: &State, hdc: HDC) {
    let sc = st.scale;
    let px = move |v: f32| (v * sc).round() as i32;
    let m = overview_metrics(st.cw, st.ch, st.scale);
    let find_btn = |id: u32| st.buttons.iter().find(|b| b.id == id && b.visible);
    let btn_idx = |id: u32| st.buttons.iter().position(|b| b.id == id && b.visible);
    let hovered = |id: u32| match (st.hover, btn_idx(id)) {
        (Some(hi), Some(bi)) => h_over_matches(st, hi, bi),
        _ => false,
    };

    // 搜索框卡片外框（子 EDIT 位于内部，聚焦时蓝框）
    let scard = RECT { left: m.cx, top: m.search_y, right: m.cx + m.cw, bottom: m.search_y + m.search_h };
    round_box(hdc, &scard, px(10.0), C_INPUT_BG(), Some(if st.ov_search_focused { C_ACCENT() } else { C_INPUT_BORDER() }));
    if !st.ov_search.is_null() {
        // 主题交叉淡入淡出由 WM_TIMER 逐帧重绘驱动（不走 layout），在这里按 perm 变化同步刷新子 EDIT 底色，
        // 确保 220ms 过渡最后一帧（perm=1000）后子框底色与卡片外框完全一致。
        static OV_SEARCH_LAST_PERM: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);
        let perm = THEME_PERMILLE.load(std::sync::atomic::Ordering::Relaxed);
        if OV_SEARCH_LAST_PERM.swap(perm, std::sync::atomic::Ordering::Relaxed) != perm {
            unsafe { InvalidateRect(st.ov_search, std::ptr::null(), 1); }
        }
    }
    unsafe { icon_magnifier_small(hdc, m.cx + px(17.0), m.search_y + m.search_h / 2, st.scale); }

    // 标签页胶囊（备注列表 / 撤销中心）
    for (id, active) in [(BTN_OV_TAB_NOTES, !st.ov_tab_undo), (BTN_OV_TAB_UNDO, st.ov_tab_undo)] {
        if let Some(b) = find_btn(id) {
            let r = btn_rect(b);
            let (bg, fg, brd) = if active {
                (C_NAV_ACTIVE_BG(), C_ACCENT_TEXT(), None)
            } else {
                (if hovered(id) { C_SECONDARY_HOVER() } else { C_SECONDARY_BG() }, C_TEXT2(), None)
            };
            round_box(hdc, &r, px(9.0), bg, brd);
            let mut rt = r;
            text_in(hdc, b.label, &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, fg);
            if id == BTN_OV_TAB_UNDO {
                // 右上角小计数点
                let cnt = undo_log_len();
                if cnt > 0 && !active {
                    let badge = RECT { right: r.right - px(4.0), left: r.right - px(26.0), top: r.top - px(4.0), bottom: r.top + px(12.0) };
                    round_box(hdc, &badge, px(7.0), C_AMBER_BG(), None);
                    let mut rb = badge;
                    let txt = if cnt > 99 { "99".to_string() } else { cnt.to_string() };
                    text_in(hdc, &txt, &mut rb, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_tiny, C_AMBER());
                }
            }
        }
    }

    // 过时过滤胶囊
    if let Some(b) = find_btn(BTN_OV_STALE_FILTER) {
        let r = btn_rect(b);
        let active = st.ov_stale_only;
        let (bg, fg, brd) = if active {
            (C_AMBER_BG(), C_AMBER(), None)
        } else if hovered(BTN_OV_STALE_FILTER) {
            (C_SECONDARY_HOVER(), C_TEXT(), None)
        } else {
            (C_SECONDARY_BG(), C_MUTED(), None)
        };
        round_box(hdc, &r, px(12.0), bg, brd);
        if active {
            let dot = RECT { left: r.left + px(10.0), top: r.top + (r.bottom - r.top) / 2 - px(3.5), right: r.left + px(17.0), bottom: r.top + (r.bottom - r.top) / 2 + px(3.5) };
            round_box(hdc, &dot, px(3.5), C_AMBER(), None);
        }
        let mut rt = r;
        rt.left += if active { px(4.0) } else { 0 };
        text_in(hdc, tr("只看可能过时"), &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, fg);
    }

    // 当前标签筛选胶囊
    if let Some(b) = find_btn(BTN_OV_CLEAR_TAG) {
        let r = btn_rect(b);
        let (bg, fg) = tag_color(&st.ov_filter_tag);
        round_box(hdc, &r, px(12.0), bg, None);
        let lbl = format!("× #{}", st.ov_filter_tag);
        let mut rt = r;
        text_in(hdc, &lbl, &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, fg);
    }

    // 过滤条右侧统计摘要
    {
        let stats = index_stats_cached();
        let right_lbl = if st.ov_tab_undo {
            let n = undo_log_len();
            format!("{} 条历史记录 · 重启后仍可撤销 · 仅回滚备注，不动任何文件", n)
        } else if index_is_scanning() {
            "正在后台扫描索引…".to_string()
        } else {
            if lang_is_en() { format!("{} noted folders · {} tags", stats.0, stats.2) } else { format!("共 {} 个带备注目录 · {} 个标签", stats.0, stats.2) }
        };
        let mut rr = RECT { left: m.cx + m.cw - px(300.0), top: m.filter_y, right: m.cx + m.cw, bottom: m.filter_y + m.filter_h };
        text_in(hdc, &right_lbl, &mut rr, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_MUTED());
    }

    let list = overview_filtered_items(st);
    let undo_entries = if st.ov_tab_undo { Some(undo_log_shared()) } else { None };

    // 列表行
    for b in st.buttons.iter().filter(|b| b.kind == BtnKind::Custom && b.id >= BTN_OV_ROW_BASE && b.id < BTN_OV_TAGCHIP_BASE && b.visible) {
        let slot = (b.id - BTN_OV_ROW_BASE) as usize;
        let r = btn_rect(b);
        let is_hover = hovered(b.id);
        if !st.ov_tab_undo {
            if slot >= list.len() { continue; }
            let it = &list[slot];
            let sel = st.ov_sel_path.is_empty() == false && note_paths_match(&st.ov_sel_path, &it.path);
            let bg = if sel { C_NAV_ACTIVE_BG() } else if is_hover { C_ROW_HOVER() } else { C_SURFACE() };
            round_box(hdc, &r, px(10.0), bg, None);
            let tags = extract_tags(&it.note);
            if sel {
                let strip = RECT { left: r.left + px(6.0), top: r.top + px(12.0), right: r.left + px(9.0), bottom: r.bottom - px(12.0) };
                round_box(hdc, &strip, px(1.5), C_ACCENT(), None);
            }

            // 过时角标（不占用备注本身 512 字）
            let stale = stale_info_for(&it.path);
            let tag_reserve = tags.len().min(2) as i32 * px(64.0) + if stale.is_some() { px(88.0) } else { 0 };
            let mut rn = RECT { left: r.left + px(20.0), top: r.top + px(7.0), right: r.right - px(12.0) - tag_reserve, bottom: r.top + px(30.0) };
            text_in(hdc, &it.note, &mut rn, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_btn, C_TITLE());
            let mut rp = RECT { left: r.left + px(20.0), top: r.top + px(33.0), right: r.right - px(12.0), bottom: r.bottom - px(5.0) };
            text_in(hdc, &it.path, &mut rp, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_PATH_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED());

            let mut tx = r.right - px(10.0);
            if let Some((base, cur)) = stale {
                let sr = RECT { left: tx - px(80.0), top: r.top + px(9.0), right: tx, bottom: r.top + px(27.0) };
                round_box(hdc, &sr, px(8.0), C_AMBER_BG(), None);
                let lbl = format!("可能过时 {}→{}", base, cur);
                let mut rt = sr;
                text_in(hdc, &lbl, &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_AMBER());
                tx = sr.left - px(6.0);
            }
            for t in tags.iter().take(2).rev() {
                let lbl = format!("#{}", t);
                let pw = ((lbl.chars().count().min(6) as f32 * 11.0 * st.scale).round() as i32) + px(18.0);
                let trc = RECT { left: tx - pw as i32, top: r.top + px(9.0), right: tx, bottom: r.top + px(27.0) };
                let (bg, fg) = tag_color(t);
                round_box(hdc, &trc, px(8.0), bg, None);
                let mut rt = trc;
                text_in(hdc, &lbl, &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, fg);
                tx = trc.left - px(6.0);
            }
        } else {
            // 撤销记录行
            let entries = undo_entries.as_ref().unwrap();
            let idx = st.ov_scroll + slot;
            if idx >= entries.len() { continue; }
            let e = &entries[idx];
            let sel = st.ov_undo_sel_idx == Some(idx);
            let bg = if sel { C_NAV_ACTIVE_BG() } else if is_hover { C_ROW_HOVER() } else { C_SURFACE() };
            round_box(hdc, &r, px(10.0), bg, None);
            if sel {
                let strip = RECT { left: r.left + px(6.0), top: r.top + px(12.0), right: r.left + px(9.0), bottom: r.bottom - px(12.0) };
                round_box(hdc, &strip, px(1.5), C_ACCENT(), None);
            }

            let mut rt = RECT { left: r.left + px(20.0), top: r.top + px(4.0), right: r.right - px(120.0), bottom: r.top + px(23.0) };
            let title = format!("{}  ·  #批次 {} · {} · {}", folder_title_name(&e.dir), e.batch, undo_src_label(e.src), fmt_epoch_utc8(e.ts as i64));
            text_in(hdc, &title, &mut rt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_TITLE());

            let old_show = if e.old_note.is_empty() { "(删除备注 / 原无备注)".to_string() } else { e.old_note.clone() };
            let mut ro = RECT { left: r.left + px(20.0), top: r.top + px(23.0), right: r.right - px(14.0), bottom: r.top + px(41.0) };
            text_in(hdc, &format!("撤销后恢复为：{}", old_show), &mut ro, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_GREEN_TEXT());
            let mut rp = RECT { left: r.left + px(20.0), top: r.top + px(42.0), right: r.right - px(14.0), bottom: r.bottom - px(2.0) };
            text_in(hdc, &format!("路径：{}  ·  当前：{}", e.dir, if e.new_note.is_empty() { "（空）" } else { &e.new_note }), &mut rp, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_MUTED());
        }
    }

    // 空列表提示
    let list_top = m.list_top;
    if (!st.ov_tab_undo && list.is_empty()) || (st.ov_tab_undo && undo_log_len() == 0) {
        let mut re = RECT { left: m.cx, top: list_top + px(28.0), right: m.cx + m.cw, bottom: list_top + px(96.0) };
        let msg = if st.ov_tab_undo {
            tr("撤销中心还是空的。\n以后每次新增、修改、删除或导入备注都会自动记一笔，重启后也能随时撤销（只回滚备注内容，不碰任何文件）。")
        } else {
            tr("索引里还没有匹配备注。\n点击右上角「刷新扫描」扫描桌面、文档与本地磁盘目录；或给文件夹右键「备注」写一条备注试试。")
        };
        text_in(hdc, msg, &mut re, DT_LEFT | DT_TOP | DT_WORDBREAK | DT_NOPREFIX, st.font_ui, C_MUTED());
    }

    // 滚动提示（简单页码文本放在详情栏左/右，支持滚轮翻页）
    if !st.ov_tab_undo {
        let sel = overview_selected_item(st, &list);
        if let Some(it) = sel {
            let tags = extract_tags(&it.note);
            for b in st.buttons.iter().filter(|b| b.id >= BTN_OV_TAGCHIP_BASE && b.id < BTN_OV_TAGCHIP_BASE + 10 && b.visible) {
                let j = (b.id - BTN_OV_TAGCHIP_BASE) as usize;
                if let Some(t) = tags.get(j) {
                    let r = btn_rect(b);
                    let (bg, fg) = tag_color(t);
                    let active = st.ov_filter_tag.eq_ignore_ascii_case(t);
                    round_box(hdc, &r, px(14.0), bg, if active { Some(fg) } else { None });
                    let lbl = format!("#{}", t);
                    let mut rt = r;
                    text_in(hdc, &lbl, &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, fg);
                }
            }
            // 反链模式提示或选中目录反向引用计数提示（放在过滤条 fx 右侧？放在详情栏标签右侧剩余空间）
            if st.ov_backlinks_mode.is_some() {
                let mut rb = RECT { left: m.cx + px(210.0), top: m.filter_y, right: m.cx + m.cw - px(310.0), bottom: m.filter_y + m.filter_h };
                text_in(hdc, tr("（正在显示反向引用来源，点「返回全部」恢复）"), &mut rb, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_tiny, C_ACCENT());
            }
        }

        // 复制反馈
        if let Some(b) = find_btn(BTN_OV_COPY_SEL) {
            let now = mono_ms();
            if st.ov_copy_until > now {
                let r = btn_rect(b);
                round_box(hdc, &r, px(10.0), C_SUCCESS_BG(), None);
                let mut rt = r;
                text_in(hdc, tr("✓ 已复制"), &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, C_GREEN_TEXT());
            }
        }
    } else {
        if let Some(idx) = st.ov_undo_sel_idx {
            let entries = undo_log_shared();
            if let Some(e) = entries.get(idx) {
                let batch_cnt = entries.iter().filter(|x| x.batch == e.batch).count();
                let mut ri = RECT { left: m.cx, top: m.detail_top + px(12.0), right: m.cx + m.cw - px(260.0), bottom: m.detail_top + m.detail_h - px(8.0) };
                text_in(hdc, &format!("已选 #批次 {}（同批共 {} 条）", e.batch, batch_cnt), &mut ri, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED());
            }
        }
    }
}

fn h_over_matches(st: &State, hover_idx: usize, btn_idx: usize) -> bool {
    // st.hover 在悬停检测里是按钮下标或 -1 编码；保持与 events.rs 一致
    let _ = st;
    hover_idx == btn_idx
}

unsafe fn icon_magnifier_small(hdc: HDC, cx: i32, cy: i32, sc: f32) {
    let r = (4.8 * sc).round() as i32;
    let rc = RECT { left: cx - r - px1(sc), top: cy - r - px1(sc), right: cx + r - px1(sc), bottom: cy + r - px1(sc) };
    round_box_ring(hdc, &rc, r, C_INPUT_BG(), C_MUTED(), 1);
    line_f(hdc, cx as f32 + 3.2 * sc, cy as f32 + 3.4 * sc, cx as f32 + 6.6 * sc, cy as f32 + 6.8 * sc, C_MUTED(), 1.6 * sc);
}
fn px1(sc: f32) -> i32 { (sc).round() as i32 }

pub fn overview_export_menu(st: &mut State) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() { return; }
        let f1 = wide("导出为 JSON（完整备份，推荐）");
        let f2 = wide("导出为 CSV（Excel 可直接打开）");
        let f3 = wide("导出为 Markdown（便于阅读和粘贴）");
        AppendMenuW(menu, 0, 9901, f1.as_ptr());
        AppendMenuW(menu, 0, 9902, f2.as_ptr());
        AppendMenuW(menu, 0, 9903, f3.as_ptr());
        let mut pt = st.buttons.iter().find(|b| b.id == BTN_OV_EXPORT_MENU).map(|b| POINT { x: b.x, y: b.y + b.h + 4 }).unwrap_or(POINT { x: 100, y: 100 });
        ClientToScreen(st.hwnd, &mut pt);
        SetForegroundWindow(st.hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD, pt.x, pt.y, 0, st.hwnd, null());
        DestroyMenu(menu);
        PostMessageW(st.hwnd, WM_NULL, 0, 0);
        let kind = match cmd {
            9901 => 0,
            9902 => 1,
            9903 => 2,
            _ => return,
        };
        run_export_notes(st, kind);
    }
}

pub fn run_export_notes(st: &mut State, kind: u8) {
    match export_notes_file(st.hwnd, kind) {
        Ok(n) if n > 0 => {
            st.status = format!("已导出 {} 条备注（仅备份路径与备注，不移动任何文件）", n);
            st.status_ok = true;
        }
        Ok(_) => {
            st.status = "已取消导出".to_string();
            st.status_ok = true;
        }
        Err(e) => {
            st.status = e;
            st.status_ok = false;
        }
    }
}

pub fn overview_open_editor(path: &str) {
    let exe = current_exe();
    let _ = std::process::Command::new(exe).arg(path).spawn();
}

pub fn sync_overview_search_box(st: &mut State) {
    unsafe {
        if st.mode != Mode::Config || st.ov_search.is_null() { return; }
        if st.page != Page::Overview {
            if IsWindowVisible(st.ov_search) != 0 { ShowWindow(st.ov_search, SW_HIDE); }
            return;
        }

        let m = overview_metrics(st.cw, st.ch, st.scale);
        let r = overview_search_box_client_rect(st, &m);
        let mut cur = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(st.ov_search, &mut cur);
        let mut tl = POINT { x: r.left, y: r.top };
        ClientToScreen(st.hwnd, &mut tl);
        if cur.left != tl.x || cur.top != tl.y || (cur.right - cur.left) != (r.right - r.left) || (cur.bottom - cur.top) != (r.bottom - r.top) {
            MoveWindow(st.ov_search, r.left, r.top, r.right - r.left, r.bottom - r.top, 1);
        }
        if IsWindowVisible(st.ov_search) == 0 {
            ShowWindow(st.ov_search, SW_SHOW);
        }
    }
}