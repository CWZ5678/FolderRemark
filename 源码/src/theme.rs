use crate::*;

pub const fn cref(v: u32) -> u32 {
    ((v & 0xFF) << 16) | (v & 0xFF00) | ((v >> 16) & 0xFF)
}

pub static DARK_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub static THEME_PREV_DARK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub static THEME_PERMILLE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1000);

#[inline]
pub fn is_dark_mode() -> bool { DARK_MODE.load(std::sync::atomic::Ordering::Relaxed) }

pub fn lerp_hex(a: u32, b: u32, t: f32) -> u32 {
    let ch = |sh: u32| -> u32 {
        let x = (a >> sh) & 0xFF;
        let y = (b >> sh) & 0xFF;
        (x as f32 + (y as f32 - x as f32) * t).round() as u32
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// 入参 light/dark 均为 0xRRGGBB；支持 220ms 深浅色主题交叉淡入淡出
#[inline]
pub fn cc(light: u32, dark: u32) -> u32 {
    let cur = if is_dark_mode() { dark } else { light };
    let perm = THEME_PERMILLE.load(std::sync::atomic::Ordering::Relaxed);
    let out = if perm >= 1000 {
        cur
    } else {
        let prev = if THEME_PREV_DARK.load(std::sync::atomic::Ordering::Relaxed) { dark } else { light };
        lerp_hex(prev, cur, perm as f32 / 1000.0)
    };
    cref(out)
}

pub fn system_dark_mode() -> bool {
    reg_dword_get(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme") == Some(0)
}

// 柔和纸感暖中性色 + Linear 低饱和靛蓝 #5E6AD2 点缀（参考 Fluent 弱填充与 Linear 色板）
pub fn C_SIDEBAR_BG() -> u32 { cc(0xF1F0EA, 0x1D1D21) }

pub fn C_SURFACE() -> u32 { cc(0xFFFFFF, 0x202024) }

pub fn C_ACCENT_TEXT() -> u32 { cc(0x4F58B8, 0xB0B6F7) }

pub fn C_DANGER_TEXT() -> u32 { cc(0xC43D3D, 0xF28585) }

pub fn C_GREEN_TEXT() -> u32 { cc(0x24795B, 0x6EE7B7) }

pub fn C_TEXT() -> u32 { cc(0x2C2B27, 0xE6E6E2) }

pub fn C_MUTED() -> u32 { cc(0x77756C, 0x9E9E98) }

pub fn C_ACCENT() -> u32 { cc(0x5E6AD2, 0x7B83E6) }

pub fn C_ACCENT_DARK() -> u32 { cc(0x5560C9, 0x6D75DE) }

pub fn C_ACCENT_DARKER() -> u32 { cc(0x4F58B8, 0x5E66CE) }

pub fn C_DANGER() -> u32 { cc(0xD84C4C, 0xE06565) }

pub fn C_DANGER_BG() -> u32 { cc(0xFCF1F0, 0x352324) }

pub fn C_DANGER_BORDER() -> u32 { cc(0xF3D8D6, 0x553335) }

pub fn C_SECONDARY_BG() -> u32 { cc(0xF0EFE9, 0x2A2A30) }

pub fn C_SECONDARY_HOVER() -> u32 { cc(0xE8E7DF, 0x323239) }

pub fn C_SECONDARY_BORDER() -> u32 { cc(0xE6E4DC, 0x383840) }

pub fn C_DIVIDER() -> u32 { cc(0xEFEEE8, 0x2B2B32) }

pub fn C_ROW_BG() -> u32 { cc(0xF7F7F4, 0x202025) }

pub fn C_ROW_HOVER() -> u32 { cc(0xF1F0FA, 0x262634) }

pub fn C_ROW_BORDER() -> u32 { cc(0xECEBE5, 0x2E2E36) }

pub fn C_CHECK_BORDER() -> u32 { cc(0xC4C2B8, 0x565662) }

pub fn C_GREEN() -> u32 { cc(0x2B8A67, 0x36B083) }

pub fn C_SUCCESS_BG() -> u32 { cc(0xEAF6EF, 0x1D362B) }

pub fn C_SUCCESS_BORDER() -> u32 { cc(0xCBEBD7, 0x2D5C46) }

pub fn C_SUCCESS_DOT() -> u32 { cc(0x2B8A67, 0x36B083) }

pub fn C_TITLE() -> u32 { cc(0x22221F, 0xF4F4F1) }

pub fn C_TEXT2() -> u32 { cc(0x4A4942, 0xCDCDC8) }

pub fn C_FAINT() -> u32 { cc(0x9C9A91, 0x74746E) }

pub fn C_PLACEHOLDER() -> u32 { cc(0x9C9A91, 0x74746E) }

pub fn C_ACCENT_SOFT() -> u32 { cc(0xEFEFFD, 0x2B2C48) }

pub fn C_INPUT_BG() -> u32 { cc(0xFFFFFF, 0x1B1B1F) }

pub fn C_INPUT_BORDER() -> u32 { cc(0xE6E5DD, 0x383842) }

pub fn C_PILL_BG() -> u32 { cc(0xF4F3EE, 0x2B2B32) }

pub fn C_HOVER_LIGHT() -> u32 { cc(0xE8E7DF, 0x303037) }

pub fn C_PRESS_LIGHT() -> u32 { cc(0xDEDCD3, 0x3A3A44) }

pub fn C_DANGER_PRESS() -> u32 { cc(0xF8E6E5, 0x462B2C) }

pub fn C_BG() -> u32 { cc(0xF7F7F4, 0x17171A) }

pub fn C_CARD_HOVER() -> u32 { cc(0xFBFAF7, 0x26262C) }

pub fn C_NAV_HOVER() -> u32 { cc(0xE8E7E0, 0x28282F) }

pub fn C_SWITCH_OFF() -> u32 { cc(0xD8D6CD, 0x4C4C58) }

pub fn C_ICON_BG() -> u32 { cc(0xF4F3EE, 0x2B2B33) }

pub fn C_WINDOW_BORDER() -> u32 { cc(0xE5E3DA, 0x32323B) }

pub fn C_AMBER() -> u32 { cc(0xB4741B, 0xFBBF24) }

pub fn C_AMBER_ACCENT() -> u32 { cc(0xD99A2B, 0xF59E0B) }

pub fn C_AMBER_BG() -> u32 { cc(0xFBF5E6, 0x352D1C) }

pub fn C_AMBER_BORDER() -> u32 { cc(0xF4E4BE, 0x5D4E2B) }

pub fn C_FOCUS_HALO() -> u32 { cc(0xE4E3FA, 0x34345E) }

pub fn C_NAV_ACTIVE_BG() -> u32 { cc(0xECEBFC, 0x2D2E4A) }

pub fn C_CODE_KEY() -> u32 { cc(0x4F58B8, 0xB0B6F7) }

pub fn C_CODE_STR() -> u32 { cc(0x2B8A67, 0x6EE7B7) }

pub fn C_CODE_PUNC() -> u32 { cc(0x77756C, 0x9E9E98) }

pub fn C_KEYCAP_SHADOW() -> u32 { cc(0xDEDCD4, 0x121215) }

pub fn C_TIP_DARK() -> u32 { cc(0x33322E, 0x35353F) }

pub fn C_DANGER_SOLID_HOVER() -> u32 { cc(0xC04141, 0xC75656) }

pub fn C_TOOL_BADGE_BG() -> u32 { cc(0xEFEFFD, 0x2B2C48) }

// v1.1 编辑器新版配色
// v1.4 外壳（侧栏 + 卡片）配色

pub fn make_font(px: i32, weight: i32, face: &str) -> HFONT {
    let w = wide(face);
    unsafe {
        CreateFontW(-px, 0, 0, 0, weight, 0, 0, 0, 1 /*DEFAULT_CHARSET*/, 0, 0, 5 /*CLEARTYPE_QUALITY*/, 0, w.as_ptr())
    }
}

pub fn text_in(hdc: HDC, s: &str, rc: &mut RECT, fmt: u32, font: HFONT, color: u32) {
    unsafe {
        let old = SelectObject(hdc, font);
        SetTextColor(hdc, color);
        SetBkMode(hdc, TRANSPARENT);
        let w = wide(s);
        DrawTextW(hdc, w.as_ptr(), -1, rc, fmt);
        SelectObject(hdc, old);
    }
}

// 线程内缓存复用画刷/画笔，避免每次绘制 Create/Delete（数量受颜色与线宽组合天然约束）

pub fn cached_brush(color: u32) -> HBRUSH {
    std::thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<u32, HBRUSH>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    CACHE.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(&b) = m.get(&color) {
            b
        } else {
            let b = unsafe { CreateSolidBrush(color) };
            m.insert(color, b);
            b
        }
    })
}

pub fn cached_pen(color: u32, width: i32) -> HPEN {
    std::thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<(u32, i32), HPEN>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let w = width.max(1);
    CACHE.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(&p) = m.get(&(color, w)) {
            p
        } else {
            let p = unsafe { CreatePen(PS_SOLID, w, color) };
            m.insert((color, w), p);
            p
        }
    })
}


#[inline]
pub fn to_argb(c: u32) -> u32 {
    let r = c & 0xFF;
    let g = (c >> 8) & 0xFF;
    let b = (c >> 16) & 0xFF;
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

pub fn cached_gp_brush(argb: u32) -> *mut c_void {
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<u32, *mut c_void>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    CACHE.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(&b) = m.get(&argb) { return b; }
        let mut b: *mut c_void = std::ptr::null_mut();
        unsafe { GdipCreateSolidFill(argb, &mut b); }
        m.insert(argb, b);
        b
    })
}

pub fn cached_gp_pen(argb: u32, width: f32, round_cap: bool) -> *mut c_void {
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<(u32, u32, bool), *mut c_void>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    CACHE.with(|m| {
        let mut m = m.borrow_mut();
        let key = (argb, width.to_bits(), round_cap);
        if let Some(&p) = m.get(&key) { return p; }
        let mut p: *mut c_void = std::ptr::null_mut();
        unsafe {
            GdipCreatePen1(argb, width, 2 /*UnitPixel*/, &mut p);
            if !p.is_null() {
                if round_cap {
                    GdipSetPenStartCap(p, 2); // LineCapRound
                    GdipSetPenEndCap(p, 2);
                }
                GdipSetPenLineJoin(p, 2); // LineJoinRound
            }
        }
        m.insert(key, p);
        p
    })
}

/// 在当前绘制上下文挂上一个抗锯齿 GpGraphics，期间所有 round_box/line 自动走 GDI+ 浮点抗锯齿
pub fn with_gp<F: FnOnce()>(hdc: HDC, f: F) {
    unsafe {
        let mut g: *mut c_void = std::ptr::null_mut();
        if GdipCreateFromHDC(hdc, &mut g) == 0 && !g.is_null() {
            GdipSetSmoothingMode(g, 4); // SmoothingModeAntiAlias
            let prev = GP_CUR.with(|c| { let p = c.get(); c.set(g); p });
            f();
            GP_CUR.with(|c| c.set(prev));
            GdipDeleteGraphics(g);
            return;
        }
    }
    f();
}

unsafe fn gp_build_round_path(p: *mut c_void, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.max(0.0).min(w / 2.0).min(h / 2.0);
    if r <= 0.2 {
        GdipAddPathRectangle(p, x, y, w, h);
    } else {
        let d = r * 2.0;
        GdipAddPathArc(p, x, y, d, d, 180.0, 90.0);
        GdipAddPathArc(p, x + w - d, y, d, d, 270.0, 90.0);
        GdipAddPathArc(p, x + w - d, y + h - d, d, d, 0.0, 90.0);
        GdipAddPathArc(p, x, y + h - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(p);
    }
}

thread_local! { static GP_ROUND_POOL: std::cell::Cell<*mut c_void> = const { std::cell::Cell::new(std::ptr::null_mut()) }; }
struct GpRoundPoolCleanup;
impl Drop for GpRoundPoolCleanup {
    fn drop(&mut self) {
        GP_ROUND_POOL.with(|c| { let p = c.get(); if !p.is_null() { unsafe { GdipDeletePath(p); } c.set(std::ptr::null_mut()); } });
    }
}
thread_local! { static GP_ROUND_POOL_GUARD: GpRoundPoolCleanup = const { GpRoundPoolCleanup }; }

/// 每线程复用一个 GpPath（非泛型单槽，GdipResetPath 复用几何缓冲），消除每个圆角框 CreatePath/DeletePath 开销。
/// brush 非空则填充，pen 非空则描边。
pub unsafe fn pooled_round_draw(g: *mut c_void, x: f32, y: f32, w: f32, h: f32, r: f32, brush: *mut c_void, pen: *mut c_void) {
    if g.is_null() { return; }
    GP_ROUND_POOL_GUARD.with(|_| {});
    let mut p = GP_ROUND_POOL.with(|c| c.replace(std::ptr::null_mut()));
    if p.is_null() || GdipResetPath(p) != 0 {
        if !p.is_null() { GdipDeletePath(p); p = std::ptr::null_mut(); }
        if GdipCreatePath(0, &mut p) != 0 || p.is_null() { return; }
    }
    gp_build_round_path(p, x, y, w, h, r);
    if !brush.is_null() { GdipFillPath(g, brush, p); }
    if !pen.is_null() { GdipDrawPath(g, pen, p); }
    GP_ROUND_POOL.with(|c| c.set(p));
}

pub unsafe fn gp_round_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
    let mut p: *mut c_void = std::ptr::null_mut();
    if GdipCreatePath(0, &mut p) != 0 || p.is_null() { return std::ptr::null_mut(); }
    gp_build_round_path(p, x, y, w, h, r);
    p
}

// 基准测试旧版路径对照直接调用 gp_round_path（每次新建并删除）

pub fn line_f(hdc: HDC, x1: f32, y1: f32, x2: f32, y2: f32, color: u32, width: f32) {
    let g = GP_CUR.with(|c| c.get());
    if !g.is_null() {
        unsafe {
            let pen = cached_gp_pen(to_argb(color), width.max(0.6), width >= 1.8);
            GdipDrawLine(g, pen, x1, y1, x2, y2);
        }
        return;
    }
    line(hdc, x1.round() as i32, y1.round() as i32, x2.round() as i32, y2.round() as i32, color, width.round() as i32);
}

pub fn fill_rect_color(hdc: HDC, rc: &RECT, color: u32) {
    unsafe {
        let br = cached_brush(color);
        FillRect(hdc, rc, br);
    }
}

/// 画一条线：在 GDI+ 上下文内走抗锯齿 GpPen（缓存复用），否则走 GDI cached_pen
pub fn line(hdc: HDC, x1: i32, y1: i32, x2: i32, y2: i32, color: u32, w: i32) {
    let g = GP_CUR.with(|c| c.get());
    unsafe {
        if !g.is_null() {
            GdipDrawLine(g, cached_gp_pen(to_argb(color), w.max(1) as f32, false), x1 as f32, y1 as f32, x2 as f32, y2 as f32);
        } else {
            let pen = cached_pen(color, w.max(1));
            let op = SelectObject(hdc, pen);
            MoveToEx(hdc, x1, y1, std::ptr::null_mut());
            LineTo(hdc, x2, y2);
            SelectObject(hdc, op);
        }
    }
}

pub fn round_box(hdc: HDC, rc: &RECT, radius: i32, fill: u32, border: Option<u32>) {
    let g = GP_CUR.with(|c| c.get());
    if !g.is_null() {
        unsafe {
            let inset = if border.is_some() { 0.5 } else { 0.0 };
            let x = rc.left as f32 + inset;
            let y = rc.top as f32 + inset;
            let w = (rc.right - rc.left) as f32 - inset * 2.0;
            let h = (rc.bottom - rc.top) as f32 - inset * 2.0;
            if w <= 0.5 || h <= 0.5 { return; }
            let br = cached_gp_brush(to_argb(fill));
            let pn = match border { Some(bc) => cached_gp_pen(to_argb(bc), 1.0, false), None => std::ptr::null_mut() };
            pooled_round_draw(g, x, y, w, h, (radius as f32 - inset).max(0.0), br, pn);
            return;
        }
    }
    unsafe {
        let br = cached_brush(fill);
        let pen = cached_pen(border.unwrap_or(fill), 1);
        let ob = SelectObject(hdc, br);
        let op = SelectObject(hdc, pen);
        RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius * 2, radius * 2);
        SelectObject(hdc, ob);
        SelectObject(hdc, op);
    }
}
pub fn round_box_ring(hdc: HDC, rc: &RECT, radius: i32, fill: u32, ring: u32, ring_w: i32) {
    let g = GP_CUR.with(|c| c.get());
    if !g.is_null() {
        unsafe {
            let rw = ring_w.max(1) as f32;
            let inset = rw / 2.0;
            let x = rc.left as f32 + inset;
            let y = rc.top as f32 + inset;
            let w = (rc.right - rc.left) as f32 - inset * 2.0;
            let h = (rc.bottom - rc.top) as f32 - inset * 2.0;
            if w <= 0.5 || h <= 0.5 { return; }
            pooled_round_draw(g, x, y, w, h, (radius as f32 - inset).max(0.0), cached_gp_brush(to_argb(fill)), cached_gp_pen(to_argb(ring), rw, false));
            return;
        }
    }
    round_box(hdc, rc, radius, ring, None);
    let w = ring_w.max(1);
    let inner = RECT { left: rc.left + w, top: rc.top + w, right: rc.right - w, bottom: rc.bottom - w };
    if inner.right > inner.left && inner.bottom > inner.top {
        round_box(hdc, &inner, (radius - w).max(1), fill, None);
    }
}

/// 品牌图标：柔和靛蓝实心圆角块 + 简洁便签线条（去掉内层白框与描边，更轻盈干净）
pub fn draw_note_tile(hdc: HDC, rc: &RECT, s: f32) {
    round_box(hdc, rc, (10.0 * s).round() as i32, C_ACCENT(), None);
    let g = GP_CUR.with(|c| c.get());
    if !g.is_null() {
        unsafe {
            let pen = cached_gp_pen(0xFFFFFFFFu32, 2.0 * s, false);
            let x1 = rc.left as f32 + 11.0 * s;
            let x2 = rc.right as f32 - 11.0 * s;
            let x3 = x2 - 4.0 * s;
            let y1 = rc.top as f32 + 11.0 * s;
            let y2 = rc.top as f32 + 17.0 * s;
            let y3 = rc.top as f32 + 23.0 * s;
            GdipDrawLine(g, pen, x1, y1, x2, y1);
            GdipDrawLine(g, pen, x1, y2, x2, y2);
            GdipDrawLine(g, pen, x1, y3, x3, y3);
        }
    }
}

/// 小文件夹图标（约 16×14 逻辑像素）
pub fn draw_folder_icon(hdc: HDC, x: i32, y: i32, s: f32, color: u32, bg: u32) {
    let tab = RECT {
        left: x,
        top: y + (1.5 * s).round() as i32,
        right: x + (8.0 * s).round() as i32,
        bottom: y + (6.0 * s).round() as i32,
    };
    round_box(hdc, &tab, (1.6 * s).round() as i32, color, None);
    let body = RECT {
        left: x,
        top: y + (4.0 * s).round() as i32,
        right: x + (16.5 * s).round() as i32,
        bottom: y + (14.5 * s).round() as i32,
    };
    let rw = (1.3 * s).round().max(1.0) as i32;
    round_box_ring(hdc, &body, (2.8 * s).round() as i32, bg, color, rw);
}

pub fn icon_line(hdc: HDC, cx: i32, cy: i32, s: f32, x1: f32, y1: f32, x2: f32, y2: f32, color: u32, w: i32) {
    line_f(hdc, cx as f32 + x1 * s, cy as f32 + y1 * s, cx as f32 + x2 * s, cy as f32 + y2 * s, color, w as f32);
}

pub fn icon_rect(hdc: HDC, cx: i32, cy: i32, s: f32, l: f32, t: f32, r: f32, b: f32, color: u32, w: i32) {
    let g = GP_CUR.with(|c| c.get());
    if !g.is_null() {
        unsafe {
            let x = cx as f32 + l * s;
            let y = cy as f32 + t * s;
            pooled_round_draw(g, x, y, (r - l) * s, (b - t) * s, 1.8 * s, std::ptr::null_mut(), cached_gp_pen(to_argb(color), w as f32, true));
            return;
        }
    }
    icon_line(hdc, cx, cy, s, l, t, r, t, color, w);
    icon_line(hdc, cx, cy, s, r, t, r, b, color, w);
    icon_line(hdc, cx, cy, s, r, b, l, b, color, w);
    icon_line(hdc, cx, cy, s, l, b, l, t, color, w);
}

pub fn draw_switch(hdc: HDC, x: i32, y: i32, w: i32, h: i32, on: bool) {
    draw_switch_pos(hdc, x, y, w, h, if on { 1.0 } else { 0.0 }, 0.0);
}

/// 纯 GDI 弹簧开关：颜色插值 + 圆钮滑移拉伸（不引第三方框架，16ms 定时器推进）
pub fn draw_switch_pos(hdc: HDC, x: i32, y: i32, w: i32, h: i32, pos: f32, vel: f32) {
    let rc = RECT { left: x, top: y, right: x + w, bottom: y + h };
    let track = lerp_color(C_SWITCH_OFF(), C_ACCENT(), pos.clamp(0.0, 1.0));
    round_box(hdc, &rc, h / 2, track, None);
    let pad_f = (2.0 * h as f32 / 22.0).max(1.0);
    let d_f = (h as f32 - pad_f * 2.0).max(4.0);
    let travel = (w as f32 - pad_f * 2.0 - d_f).max(0.0);
    let cx_f = x as f32 + pad_f + d_f / 2.0 + travel * pos;
    // vel 单位为「比例/秒」：按真实速度计算拉伸，避免整数像素跳动毛刺
    let stretch_f = (vel.abs() * h as f32 * 0.014).min(h as f32 * 0.34);
    let kw_f = d_f + stretch_f;
    let mut kx_f = cx_f - kw_f / 2.0;
    kx_f = kx_f.max(x as f32 + pad_f).min(x as f32 + w as f32 - pad_f - kw_f);
    let ky_f = y as f32 + pad_f;
    let g = GP_CUR.with(|c| c.get());
    if !g.is_null() {
        unsafe {
            let knob_c = if is_dark_mode() { cref(0xF3F4F6) } else { C_WHITE };
            GdipFillEllipse(g, cached_gp_brush(to_argb(knob_c)), kx_f, ky_f, kw_f, d_f);
            return;
        }
    }
    let kw = kw_f.round() as i32;
    let d = d_f.round() as i32;
    let kx = kx_f.round() as i32;
    let knob = RECT { left: kx, top: y + pad_f as i32, right: kx + kw, bottom: y + pad_f as i32 + d };
    round_box(hdc, &knob, d / 2, C_WHITE, None);
}

pub fn lerp_color(c1: u32, c2: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |s: u32| -> u32 {
        let a = (c1 >> s) & 0xFF;
        let b = (c2 >> s) & 0xFF;
        (a as f32 + (b as f32 - a as f32) * t).round() as u32
    };
    ch(0) | (ch(8) << 8) | (ch(16) << 16)
}

pub fn draw_chevron(hdc: HDC, x: i32, cy: i32, dir: u8, color: u32, s: f32) {
    // dir: 0 右(›), 1 上(^)
    let lw = ((1.3 * s).round() as i32).max(1);
    if dir == 1 {
        line(hdc, x - 3, cy + 2, x, cy - 2, color, lw);
        line(hdc, x, cy - 2, x + 3, cy + 2, color, lw);
    } else {
        line(hdc, x - 2, cy - 4, x + 2, cy, color, lw);
        line(hdc, x + 2, cy, x - 2, cy + 4, color, lw);
    }
}

