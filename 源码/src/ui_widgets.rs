pub fn btn_rect(b: &Btn) -> RECT { RECT { left: b.x, top: b.y, right: b.x + b.w, bottom: b.y + b.h } }
use crate::*;

pub fn draw_nav_icon(hdc: HDC, page: Page, cx: i32, cy: i32, color: u32, s: f32) {
    let lw = ((1.6 * s).round() as i32).max(2);
    match page {
        Page::General => {
            icon_line(hdc, cx, cy, s, -8.0, -5.0, 8.0, -5.0, color, lw);
            icon_line(hdc, cx, cy, s, -8.0, 0.0, 8.0, 0.0, color, lw);
            icon_line(hdc, cx, cy, s, -8.0, 5.0, 8.0, 5.0, color, lw);
            icon_line(hdc, cx, cy, s, -2.0, -8.0, -2.0, -2.0, color, lw);
            icon_line(hdc, cx, cy, s, 3.0, -3.0, 3.0, 3.0, color, lw);
            icon_line(hdc, cx, cy, s, -3.0, 2.0, -3.0, 8.0, color, lw);
        }
        Page::Shortcuts => {
            icon_rect(hdc, cx, cy, s, -7.5, -5.5, 7.5, 5.5, color, lw);
            icon_line(hdc, cx, cy, s, -4.5, -1.5, -2.0, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, -1.5, 2.0, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, 4.0, -1.5, 4.5, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, 2.0, 4.0, 2.0, color, lw);
        }
        Page::Startup => {
            icon_line(hdc, cx, cy, s, 0.0, -8.0, 0.0, -1.0, color, lw);
            icon_line(hdc, cx, cy, s, -6.0, -4.0, -6.0, 5.0, color, lw);
            icon_line(hdc, cx, cy, s, -6.0, 5.0, 6.0, 5.0, color, lw);
            icon_line(hdc, cx, cy, s, 6.0, 5.0, 6.0, -4.0, color, lw);
        }
        Page::Mcp => {
            icon_line(hdc, cx, cy, s, 0.0, -8.0, 0.0, 8.0, color, lw);
            icon_line(hdc, cx, cy, s, -8.0, 0.0, 8.0, 0.0, color, lw);
            icon_line(hdc, cx, cy, s, -4.5, -4.5, 4.5, 4.5, color, lw);
            icon_line(hdc, cx, cy, s, 4.5, -4.5, -4.5, 4.5, color, lw);
        }
        Page::Overview => {
            icon_rect(hdc, cx, cy, s, -7.0, -7.0, 7.0, 7.0, color, lw);
            icon_line(hdc, cx, cy, s, -7.0, -1.5, 7.0, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, -1.5, -1.5, -1.5, 7.0, color, lw);
        }
        Page::Appearance => {
            icon_rect(hdc, cx, cy, s, -7.0, -5.5, 7.0, 5.5, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, -1.5, 4.0, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, -2.0, 2.0, 4.0, 2.0, color, lw);
        }
    }
}

pub fn draw_row_icon(hdc: HDC, icon: RowIcon, tile: &RECT, s: f32, color: u32) {
    let cx = (tile.left + tile.right) / 2;
    let cy = (tile.top + tile.bottom) / 2;
    let lw = ((1.5 * s).round() as i32).max(2);
    match icon {
        RowIcon::Explorer => {
            icon_rect(hdc, cx, cy, s, -7.0, -6.0, 7.0, 4.0, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, 4.0, 0.0, 7.0, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, 7.0, 4.0, 7.0, color, lw);
        }
        RowIcon::Menu => {
            icon_rect(hdc, cx, cy, s, -7.0, -6.0, 7.0, 6.0, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, -2.0, 4.0, -2.0, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, 2.0, 4.0, 2.0, color, lw);
        }
        RowIcon::Path => {
            icon_line(hdc, cx, cy, s, -6.0, -4.0, -1.0, 0.0, color, lw);
            icon_line(hdc, cx, cy, s, -1.0, 0.0, -6.0, 4.0, color, lw);
            icon_line(hdc, cx, cy, s, 2.0, 4.5, 7.0, 4.5, color, lw);
        }
        RowIcon::CloseSave => {
            icon_rect(hdc, cx, cy, s, -7.0, -6.0, 7.0, 6.0, color, lw);
            icon_line(hdc, cx, cy, s, -7.0, -2.0, 7.0, -2.0, color, lw);
            icon_line(hdc, cx, cy, s, -2.0, 2.5, 0.0, 4.5, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, 4.5, 4.0, 0.5, color, lw);
        }
        RowIcon::Autostart => {
            icon_line(hdc, cx, cy, s, 0.0, -8.0, 0.0, -1.0, color, lw);
            icon_line(hdc, cx, cy, s, -6.0, -4.0, -6.0, 5.0, color, lw);
            icon_line(hdc, cx, cy, s, -6.0, 5.0, 6.0, 5.0, color, lw);
            icon_line(hdc, cx, cy, s, 6.0, 5.0, 6.0, -4.0, color, lw);
        }
        RowIcon::Plugin => {
            icon_line(hdc, cx, cy, s, -3.0, -7.0, -3.0, -3.0, color, lw);
            icon_line(hdc, cx, cy, s, 3.0, -7.0, 3.0, -3.0, color, lw);
            icon_rect(hdc, cx, cy, s, -6.0, -3.0, 6.0, 4.0, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, 4.0, 0.0, 8.0, color, lw);
        }
        RowIcon::Shortcut => {
            icon_rect(hdc, cx, cy, s, -7.0, -5.5, 7.0, 5.5, color, lw);
            icon_line(hdc, cx, cy, s, -4.0, -1.5, -1.5, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, 1.0, -1.5, 4.0, -1.5, color, lw);
            icon_line(hdc, cx, cy, s, -3.0, 2.0, 3.0, 2.0, color, lw);
        }
        RowIcon::Timer => {
            icon_rect(hdc, cx, cy, s, -6.5, -6.5, 6.5, 6.5, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, -4.0, 0.0, 0.5, color, lw);
            icon_line(hdc, cx, cy, s, 0.0, 0.5, 3.5, 2.5, color, lw);
        }
    }
}

pub fn draw_dark_mode_btn(st: &State, hdc: HDC, b: &Btn, hovered: bool, _pressed: bool, rc: &RECT) {
    let pill_bg = if hovered { C_NAV_HOVER() } else { C_SIDEBAR_BG() };
    if hovered {
        round_box(hdc, rc, st.px(8.0), pill_bg, None);
    }
    let g = GP_CUR.with(|c| c.get());
    if !g.is_null() {
        // 小月牙图标（两个浮点椭圆叠加）
        unsafe {
            let r = st.px(6.2) as f32;
            let mx = b.x as f32 + st.px(13.0) as f32;
            let my = (rc.top + rc.bottom) as f32 / 2.0;
            GdipFillEllipse(g, cached_gp_brush(to_argb(C_TEXT2())), mx - r, my - r, r * 2.0, r * 2.0);
            GdipFillEllipse(g, cached_gp_brush(to_argb(pill_bg)), mx - r + r * 0.62, my - r - r * 0.32, r * 2.0, r * 2.0);
        }
    }
    let mut rt = RECT { left: b.x + st.px(25.0), top: b.y, right: b.x + b.w - st.px(46.0), bottom: b.y + b.h };
    text_in(hdc, tr("深色模式"), &mut rt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_ui, C_TEXT2());
    let sw_w = st.px(36.0);
    let sw_h = st.px(20.0);
    let sx = b.x + b.w - sw_w - st.px(6.0);
    let sy = b.y + (b.h - sw_h) / 2;
    let (pos, vel) = st.switch_visual(BTN_DARK_MODE, is_dark_mode());
    draw_switch_pos(hdc, sx, sy, sw_w, sw_h, pos, vel);
}

pub fn est_text_px(label: &str, font_px: f32) -> f32 {
    label.chars().map(|c| if c == ' ' { 0.35 } else if c.is_ascii() { 0.62 } else { 1.0 }).sum::<f32>() * font_px
}

/// 连体步进器（由 minus 按钮触发绘制一次完整控件）：- | 数值 | + 合并外框、分段悬停高亮与下方量程进度条
pub fn draw_stepper_seg(st: &State, hdc: HDC, b: &Btn, _hovered: bool, _pressed: bool) {
    let dim = st.delay_dim.clamp(0.0, 1.0);
    let sb = st.px(STEP_BTN);
    let sv = st.px(STEP_VAL);
    let g_left = b.x;
    let g_right = g_left + sb + sv + sb;
    let outer = RECT { left: g_left, top: b.y, right: g_right, bottom: b.y + b.h };
    let bg = lerp_color(C_SURFACE(), C_BG(), 1.0 - dim);
    let border = lerp_color(C_SECONDARY_BORDER(), C_FAINT(), (1.0 - dim) * 0.7);
    round_box(hdc, &outer, st.px(7.0), bg, Some(border));

    // 分段悬停/按压高亮（通过 st.hover / st.pressed 定位 minus / plus 段）
    let seg_state = |id: u32| -> (bool, bool) {
        let idx = st.buttons.iter().position(|x| x.id == id);
        (idx.is_some() && st.hover == idx, idx.is_some() && st.pressed == idx)
    };
    let (mh, mp) = seg_state(BTN_HOVER_MINUS);
    let (ph, pp) = seg_state(BTN_HOVER_PLUS);
    if dim > 0.5 {
        if mh || mp {
            let hr = RECT { left: g_left + st.px(2.0), top: b.y + st.px(2.0), right: g_left + sb - 1, bottom: b.y + b.h - st.px(2.0) };
            round_box(hdc, &hr, st.px(4.0), if mp { C_PRESS_LIGHT() } else { C_HOVER_LIGHT() }, None);
        }
        if ph || pp {
            let hr = RECT { left: g_right - sb + 1, top: b.y + st.px(2.0), right: g_right - st.px(2.0), bottom: b.y + b.h - st.px(2.0) };
            round_box(hdc, &hr, st.px(4.0), if pp { C_PRESS_LIGHT() } else { C_HOVER_LIGHT() }, None);
        }
    }
    // 分隔线两端留出圆角内边距，不顶出外框
    line(hdc, g_left + sb, b.y + st.px(5.0), g_left + sb, b.y + b.h - st.px(5.0), border, 1);
    line(hdc, g_left + sb + sv, b.y + st.px(5.0), g_left + sb + sv, b.y + b.h - st.px(5.0), border, 1);

    let tcol = lerp_color(C_TEXT2(), C_FAINT(), 1.0 - dim);
    let mut rm = RECT { left: g_left, top: b.y, right: g_left + sb, bottom: b.y + b.h };
    text_in(hdc, "−", &mut rm, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, tcol);
    let mut rv = RECT { left: g_left + sb, top: b.y, right: g_left + sb + sv, bottom: b.y + b.h };
    text_in(hdc, &st.hover_delay.to_string(), &mut rv, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, lerp_color(C_TITLE(), C_FAINT(), 1.0 - dim));
    let mut rp = RECT { left: g_right - sb, top: b.y, right: g_right, bottom: b.y + b.h };
    text_in(hdc, "+", &mut rp, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_btn, tcol);

    let pb_top = b.y + b.h + st.px(6.0);
    let frac = ((st.hover_delay as f32 - HOVER_DELAY_MIN as f32) / (HOVER_DELAY_MAX as f32 - HOVER_DELAY_MIN as f32)).clamp(0.0, 1.0);
    let ptr = RECT { left: g_left, top: pb_top, right: g_right, bottom: pb_top + st.px(3.0) };
    round_box(hdc, &ptr, st.px(1.5), lerp_color(C_SWITCH_OFF(), C_ROW_BORDER(), 1.0 - dim), None);
    let fw = ((g_right - g_left) as f32 * frac).round() as i32;
    if fw >= 4 {
        let fr = RECT { left: g_left, top: pb_top, right: g_left + fw, bottom: ptr.bottom };
        round_box(hdc, &fr, st.px(1.5), lerp_color(C_ACCENT(), C_FAINT(), 1.0 - dim), None);
    }
}

