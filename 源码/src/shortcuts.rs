use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ScSlot { Save, Cancel, Delete, Quick }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ScKey { pub ctrl: bool, pub alt: bool, pub shift: bool, pub vk: u32 }

pub fn key_down(vk: i32) -> bool {
    (unsafe { GetKeyState(vk) } as u16) & 0x8000 != 0
}

pub fn mods_down() -> (bool, bool, bool) {
    (key_down(17), key_down(18), key_down(16))
}

pub fn is_modifier_vk(vk: u32) -> bool {
    matches!(vk, 16..=18 | 91 | 92 | 160..=165)
}

pub fn vk_to_name(vk: u32) -> Option<String> {
    let special = match vk {
        8 => Some("Backspace"), 9 => Some("Tab"), 13 => Some("Enter"), 27 => Some("Esc"),
        32 => Some("Space"), 46 => Some("Delete"), 33 => Some("PgUp"), 34 => Some("PgDn"),
        35 => Some("End"), 36 => Some("Home"), 37 => Some("Left"), 38 => Some("Up"),
        39 => Some("Right"), 40 => Some("Down"), 45 => Some("Insert"),
        112..=123 => Some(match vk {
            112 => "F1", 113 => "F2", 114 => "F3", 115 => "F4", 116 => "F5", 117 => "F6",
            118 => "F7", 119 => "F8", 120 => "F9", 121 => "F10", 122 => "F11", _ => "F12",
        }),
        _ => None,
    };
    if let Some(n) = special {
        return Some(n.to_string());
    }
    if (48..=57).contains(&vk) {
        return Some(((b'0' + (vk - 48) as u8) as char).to_string());
    }
    if (65..=90).contains(&vk) {
        return Some(((b'A' + (vk - 65) as u8) as char).to_string());
    }
    None
}

pub fn name_to_vk(name: &str) -> Option<u32> {
    let n = name.trim().to_ascii_uppercase();
    let special = match n.as_str() {
        "BACKSPACE" => Some(8), "TAB" => Some(9), "ENTER" | "RETURN" => Some(13), "ESC" | "ESCAPE" => Some(27),
        "SPACE" => Some(32), "DELETE" | "DEL" => Some(46), "PGUP" => Some(33), "PGDN" => Some(34),
        "END" => Some(35), "HOME" => Some(36), "LEFT" => Some(37), "UP" => Some(38),
        "RIGHT" => Some(39), "DOWN" => Some(40), "INSERT" | "INS" => Some(45),
        _ => None,
    };
    if let Some(v) = special {
        return Some(v);
    }
    if n.len() >= 2 && n.starts_with('F') {
        if let Ok(num) = n[1..].parse::<u32>() {
            if (1..=12).contains(&num) {
                return Some(111 + num);
            }
        }
    }
    if n.len() == 1 {
        let c = n.as_bytes()[0];
        if c.is_ascii_digit() {
            return Some(c as u32);
        }
        if c.is_ascii_uppercase() {
            return Some(c as u32);
        }
    }
    None
}

impl ScKey {
    pub fn parse(raw: &str) -> Option<ScKey> {
        let mut k = ScKey { ctrl: false, alt: false, shift: false, vk: 0 };
        let parts: Vec<&str> = raw.split('+').map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
        if parts.is_empty() {
            return None;
        }
        for part in &parts[..parts.len() - 1] {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => k.ctrl = true,
                "alt" => k.alt = true,
                "shift" => k.shift = true,
                _ => return None,
            }
        }
        k.vk = name_to_vk(parts[parts.len() - 1])?;
        if is_modifier_vk(k.vk) {
            return None;
        }
        Some(k)
    }

    pub fn format(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.ctrl { parts.push("Ctrl".to_string()); }
        if self.alt { parts.push("Alt".to_string()); }
        if self.shift { parts.push("Shift".to_string()); }
        parts.push(vk_to_name(self.vk).unwrap_or_else(|| "?".to_string()));
        parts.join("+")
    }

    pub fn label(&self) -> String {
        self.format().replace('+', " + ")
    }

    pub fn matches(&self, vk: u32) -> bool {
        let (c, a, s) = mods_down();
        self.vk == vk && self.ctrl == c && self.alt == a && self.shift == s
    }
}

pub fn sc_save_default() -> ScKey { ScKey { ctrl: true, alt: false, shift: false, vk: 13 } }

pub fn sc_cancel_default() -> ScKey { ScKey { ctrl: false, alt: false, shift: false, vk: 27 } }

pub fn sc_delete_default() -> ScKey { ScKey { ctrl: true, alt: false, shift: false, vk: 46 } }

pub fn sc_quick_default() -> ScKey { ScKey { ctrl: false, alt: true, shift: false, vk: 0x51 } }

pub fn slot_value_name(slot: ScSlot) -> &'static str {
    match slot {
        ScSlot::Save => SC_VALUE_SAVE,
        ScSlot::Cancel => SC_VALUE_CANCEL,
        ScSlot::Delete => SC_VALUE_DELETE,
        ScSlot::Quick => SC_VALUE_QUICK,
    }
}

pub fn slot_title(slot: ScSlot) -> &'static str {
    match slot {
        ScSlot::Save => "保存备注",
        ScSlot::Cancel => "取消 / 关闭备注",
        ScSlot::Delete => "删除备注",
        ScSlot::Quick => "快捷搜索浮窗",
    }
}

pub fn load_shortcut(slot: ScSlot) -> ScKey {
    let def = match slot {
        ScSlot::Save => sc_save_default(),
        ScSlot::Cancel => sc_cancel_default(),
        ScSlot::Delete => sc_delete_default(),
        ScSlot::Quick => sc_quick_default(),
    };
    reg_sz_get(SETTINGS_SUBKEY, slot_value_name(slot)).and_then(|s| ScKey::parse(&s)).unwrap_or(def)
}

pub fn save_shortcut(slot: ScSlot, key: &ScKey) -> bool {
    reg_sz_set(SETTINGS_SUBKEY, slot_value_name(slot), &key.format())
}

/// 合法的快捷键：Esc / F1–F12 可单按；其余键必须搭配 Ctrl 或 Alt（避免抢占普通文字输入）
pub fn shortcut_valid(k: &ScKey) -> bool {
    if is_modifier_vk(k.vk) || vk_to_name(k.vk).is_none() {
        return false;
    }
    if k.vk == 27 || (112..=123).contains(&k.vk) {
        return true;
    }
    k.ctrl || k.alt
}

pub fn state_shortcut(st: &State, slot: ScSlot) -> ScKey {
    match slot {
        ScSlot::Save => st.sc_save,
        ScSlot::Cancel => st.sc_cancel,
        ScSlot::Delete => st.sc_delete,
        ScSlot::Quick => st.sc_quick,
    }
}

pub fn shortcut_conflict(st: &State, slot: ScSlot, key: &ScKey) -> Option<&'static str> {
    for other in [ScSlot::Save, ScSlot::Cancel, ScSlot::Delete, ScSlot::Quick] {
        if other != slot && state_shortcut(st, other) == *key {
            return Some(slot_title(other));
        }
    }
    None
}

pub fn shortcut_matches(st: &State, slot: ScSlot, vk: u32) -> bool {
    state_shortcut(st, slot).matches(vk)
}


pub fn shortcut_parts(k: &ScKey) -> Vec<String> {
    let mut v = Vec::new();
    if k.ctrl { v.push("Ctrl".to_string()); }
    if k.alt { v.push("Alt".to_string()); }
    if k.shift { v.push("Shift".to_string()); }
    if k.vk != 0 {
        v.push(vk_to_name(k.vk).unwrap_or_else(|| "?".to_string()));
    }
    v
}

/// 绘制多个独立键帽（带底部轻阴影与「+」连接），返回整组左边界 x；style: 0 普通 1 录制蓝 2 错误红 3 冲突琥珀 4 成功绿
pub fn draw_keycaps(st: &State, hdc: HDC, parts: &[String], right_x: i32, cy: i32, style: u8) -> i32 {
    let (bg, border, txt) = match style {
        1 => (C_ACCENT_SOFT(), C_ACCENT(), C_ACCENT_TEXT()),
        2 => (C_DANGER_BG(), C_DANGER(), C_DANGER_TEXT()),
        3 => (C_AMBER_BG(), C_AMBER_ACCENT(), C_AMBER()),
        4 => (C_SUCCESS_BG(), C_GREEN(), C_GREEN_TEXT()),
        _ => (C_SURFACE(), C_SECONDARY_BORDER(), C_TEXT2()),
    };
    let h = st.px(28.0);
    let sep = st.px(22.0);
    let mut widths: Vec<i32> = parts.iter().map(|p| {
        if p.contains('…') { st.px(104.0) } else { ((est_text_px(p, 12.5 * st.scale) + 22.0 * st.scale) as i32).max(st.px(34.0)) }
    }).collect();
    if widths.is_empty() { widths.push(st.px(80.0)); }
    let total_w: i32 = widths.iter().sum::<i32>() + sep * (widths.len() as i32 - 1).max(0);
    let mut x = right_x - total_w;
    let leftmost = x;
    for (i, p) in parts.iter().enumerate() {
        let w = widths[i];
        if style == 0 {
            let sh = RECT { left: x, top: cy - h / 2 + st.px(2.0), right: x + w, bottom: cy + h / 2 + st.px(2.0) };
            round_box(hdc, &sh, st.px(6.0), C_KEYCAP_SHADOW(), None);
        }
        let rc = RECT { left: x, top: cy - h / 2, right: x + w, bottom: cy + h / 2 };
        round_box(hdc, &rc, st.px(6.0), bg, Some(border));
        let mut rt = rc;
        rt.left += st.px(4.0);
        rt.right -= st.px(4.0);
        text_in(hdc, p, &mut rt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, txt);
        x += w;
        if i + 1 < widths.len() {
            let mut rp = RECT { left: x, top: cy - h / 2, right: x + sep, bottom: cy + h / 2 };
            text_in(hdc, "+", &mut rp, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, C_MUTED());
            x += sep;
        }
    }
    leftmost
}

pub fn slot_of_row_id(id: u32) -> Option<ScSlot> {
    match id {
        BTN_ROW_SC_SAVE => Some(ScSlot::Save),
        BTN_ROW_SC_CANCEL => Some(ScSlot::Cancel),
        BTN_ROW_SC_DELETE => Some(ScSlot::Delete),
        BTN_ROW_SC_QUICK => Some(ScSlot::Quick),
        _ => None,
    }
}

/// 快捷键行：多键帽 + 行内录制/非法红/冲突琥珀/成功绿即时提示
pub fn draw_sc_row(st: &State, hdc: HDC, b: &Btn, rc: &RECT, hovered: bool) {
    let cy = (rc.top + rc.bottom) / 2;
    let (_, title, normal_desc, icon) = row_meta(st, b.id);
    round_box(hdc, rc, st.px(12.0), if hovered { C_ROW_HOVER() } else { C_SURFACE() }, None);
    let is = st.px(ROW_ICON);
    let tile = RECT { left: b.x + st.px(16.0), top: b.y + (b.h - is) / 2, right: b.x + st.px(16.0) + is, bottom: b.y + (b.h - is) / 2 + is };
    draw_row_icon(hdc, icon, &tile, st.scale, if hovered { C_ACCENT_TEXT() } else { C_TEXT2() });

    let slot = slot_of_row_id(b.id).unwrap();
    let now = st.now_ms();
    let is_rec = st.recording == Some(slot);
    let flash = st.rec_flash_slot == Some(slot) && now < st.rec_flash_until;
    let (k_style, parts) = if flash {
        let stl = match st.rec_state { 1 => 2, 2 => 3, 3 => 4, _ => 1 };
        let pts = if st.rec_state == 1 || st.rec_state == 2 {
            st.rec_bad_key.as_ref().map(shortcut_parts).unwrap_or_else(|| shortcut_parts(&state_shortcut(st, slot)))
        } else {
            shortcut_parts(&state_shortcut(st, slot))
        };
        (stl, pts)
    } else if is_rec {
        let pts = match &st.rec_preview {
            Some(pk) => {
                let p = shortcut_parts(pk);
                if p.is_empty() { vec!["按下快捷键…".to_string()] } else { p }
            }
            None => vec!["按下快捷键…".to_string()],
        };
        (1u8, pts)
    } else {
        (0u8, shortcut_parts(&state_shortcut(st, slot)))
    };
    let kr_left = draw_keycaps(st, hdc, &parts, rc.right - st.px(18.0), cy, k_style);

    let (desc, dcol) = if flash && st.rec_state == 3 {
        (if st.rec_msg.is_empty() { format!("已设为 {}", state_shortcut(st, slot).label()) } else { st.rec_msg.clone() }, C_GREEN_TEXT())
    } else if is_rec || flash {
        match st.rec_state {
            1 => (if st.rec_msg.is_empty() { "普通按键需搭配 Ctrl 或 Alt（Esc、F1–F12 可单按）".to_string() } else { st.rec_msg.clone() }, C_DANGER()),
            2 => (if st.rec_msg.is_empty() { "与已有快捷键冲突，请换一个组合".to_string() } else { st.rec_msg.clone() }, C_AMBER()),
            _ => ("正在录制：按下组合键（按 Esc 取消）".to_string(), C_ACCENT()),
        }
    } else {
        (normal_desc, C_MUTED())
    };
    let text_l = b.x + st.px(64.0);
    let text_r = (kr_left - st.px(14.0)).max(text_l + st.px(80.0));
    let mut rct = RECT { left: text_l, top: b.y + st.px(11.0), right: text_r, bottom: b.y + st.px(31.0) };
    text_in(hdc, &title, &mut rct, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_btn, C_TITLE());
    let mut rcd = RECT { left: text_l, top: b.y + st.px(32.0), right: text_r, bottom: b.y + st.px(52.0) };
    text_in(hdc, &desc, &mut rcd, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, if dcol == C_MUTED() { st.font_small } else { st.font_small }, dcol);
}

