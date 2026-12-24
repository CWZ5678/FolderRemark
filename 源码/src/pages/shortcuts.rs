use crate::*;

pub fn draw_shortcuts_page(st: &State, hdc: HDC, cx: i32, cw: i32) {
    let reset_bot = st.buttons.iter().find(|b| b.id == BTN_SC_RESET).map(|b| b.y + b.h).unwrap_or(st.px(320.0));
    let bar = RECT { left: cx, top: reset_bot + st.px(14.0), right: cx + cw, bottom: reset_bot + st.px(48.0) };
    round_box(hdc, &bar, st.px(8.0), C_SURFACE(), Some(C_ROW_BORDER()));
    let dot = st.px(6.0);
    let dcy = (bar.top + bar.bottom) / 2 - dot / 2;
    let dr = RECT { left: bar.left + st.px(14.0), top: dcy, right: bar.left + st.px(14.0) + dot, bottom: dcy + dot };
    round_box(hdc, &dr, dot / 2, C_ACCENT(), None);
    let mut r = RECT { left: bar.left + st.px(28.0), top: bar.top, right: bar.right - st.px(12.0), bottom: bar.bottom };
    text_in(hdc, "规则：普通按键需搭配 Ctrl 或 Alt，F1–F12 可单按；录制中按 Esc 取消", &mut r, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, C_MUTED());
}

