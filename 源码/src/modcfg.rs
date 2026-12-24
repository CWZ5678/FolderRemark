use crate::*;
use std::sync::{Mutex, OnceLock};

/// 一个可自定义显隐/顺序的功能模块描述。group: 0 主界面, 1 编辑小窗, 2 悬停卡片。
pub struct ModInfo {
    pub key: &'static str,
    pub group: u8,
    pub zh: &'static str,
    pub en: &'static str,
    pub desc_zh: &'static str,
    pub desc_en: &'static str,
}

impl ModInfo {
    pub fn name(&self) -> &'static str { if lang_is_en() { self.en } else { self.zh } }
    pub fn desc(&self) -> &'static str { if lang_is_en() { self.desc_en } else { self.desc_zh } }
}

pub static MOD_CATALOG: &[ModInfo] = &[
    ModInfo { key: "gen_explorer", group: 0, zh: "常规 · 悬停显示备注卡片", en: "General · Hover note card", desc_zh: "鼠标悬停文件夹弹出备注卡片总开关", desc_en: "Master switch for folder hover cards" },
    ModInfo { key: "gen_delay", group: 0, zh: "常规 · 悬停识别延迟", en: "General · Hover delay", desc_zh: "悬停多久弹出卡片的毫秒步进设置", desc_en: "Hover delay millisecond stepper" },
    ModInfo { key: "gen_menu", group: 0, zh: "常规 · 右键菜单「备注」", en: "General · Context menu", desc_zh: "文件夹与空白处右键菜单入口", desc_en: "Context menu entry switch" },
    ModInfo { key: "gen_path", group: 0, zh: "常规 · 添加到用户 PATH", en: "General · Add to PATH", desc_zh: "命令行批量读写备注开关与用法", desc_en: "Command-line PATH switch and usage" },
    ModInfo { key: "gen_close_save", group: 0, zh: "常规 · 保存后关闭窗口", en: "General · Close after save", desc_zh: "编辑保存后的自动关窗偏好", desc_en: "Auto-close editor after saving" },
    ModInfo { key: "gen_update", group: 0, zh: "常规 · 检查更新按钮", en: "General · Update button", desc_zh: "常规页底部的检查更新入口", desc_en: "Check updates button at bottom" },
    ModInfo { key: "sc_save", group: 0, zh: "快捷键 · 保存备注", en: "Shortcuts · Save note", desc_zh: "保存备注热键录制行", desc_en: "Save note hotkey row" },
    ModInfo { key: "sc_cancel", group: 0, zh: "快捷键 · 取消/关闭", en: "Shortcuts · Cancel", desc_zh: "取消或关闭热键录制行", desc_en: "Cancel/close hotkey row" },
    ModInfo { key: "sc_delete", group: 0, zh: "快捷键 · 删除备注", en: "Shortcuts · Delete", desc_zh: "删除备注热键录制行", desc_en: "Delete note hotkey row" },
    ModInfo { key: "sc_quick", group: 0, zh: "快捷键 · 快捷搜索热键", en: "Shortcuts · Quick search key", desc_zh: "全局快捷搜索浮窗呼出热键", desc_en: "Global quick-search hotkey row" },
    ModInfo { key: "st_autostart", group: 0, zh: "启动 · 开机自动启动", en: "Startup · Launch at login", desc_zh: "登录后托盘常驻自启开关", desc_en: "Launch in tray at sign-in switch" },
    ModInfo { key: "st_plugins", group: 0, zh: "启动 · 插件管理区", en: "Startup · Plugins section", desc_zh: "插件导入按钮与插件列表", desc_en: "Plugin import and plugin list" },
    ModInfo { key: "mcp_config", group: 0, zh: "AI 访问 · MCP 配置卡片", en: "AI · MCP config card", desc_zh: "JSON 配置预览与复制按钮", desc_en: "JSON preview and copy buttons" },
    ModInfo { key: "ed_history", group: 1, zh: "编辑 · 历史与最近复用快捷条", en: "Editor · History & recent chips", desc_zh: "点击填入历史版本或最近常用备注，确认后再保存", desc_en: "Fill input with history/recent notes to review before saving" },
    ModInfo { key: "ed_links", group: 1, zh: "编辑 · 双向关联与标签预览", en: "Editor · Links & tag preview", desc_zh: "@路径 关联识别与「+ 关联」插入按钮", desc_en: "@path link detection and insert button" },
    ModInfo { key: "ed_rollback", group: 1, zh: "编辑 · 回滚上次修改按钮", en: "Editor · Revert last button", desc_zh: "一键把该文件夹最近一次修改回滚到改前内容", desc_en: "One-click revert of last note change for this folder" },
    ModInfo { key: "ed_meter", group: 1, zh: "编辑 · 字数进度条", en: "Editor · Character meter bar", desc_zh: "底部 512 字阈值彩色进度条（字数文本始终保留）", desc_en: "Color progress bar under character count" },
    ModInfo { key: "hc_tags", group: 2, zh: "卡片 · 彩色标签胶囊行", en: "Card · Color tag pills", desc_zh: "解析备注中的 #标签 并绘制彩色胶囊", desc_en: "Parse #tags in notes and draw colored pills" },
    ModInfo { key: "hc_stats", group: 2, zh: "卡片 · 实时目录统计行", en: "Card · Live folder stats", desc_zh: "文件数/子目录数/总体积（不计入备注 512 字）", desc_en: "Files, subfolders and size (not counted in 512 chars)" },
    ModInfo { key: "hc_stale", group: 2, zh: "卡片 · 过时提醒横幅", en: "Card · Stale note banner", desc_zh: "写入后目录文件数大幅变化时标黄轻提示（点击可更新基准）", desc_en: "Amber hint when folder contents changed a lot (click to reset baseline)" },
    ModInfo { key: "hc_actions", group: 2, zh: "卡片 · 底部操作按钮栏", en: "Card · Bottom action bar", desc_zh: "复制备注、钉住卡片与关闭按钮", desc_en: "Copy note, pin card and close buttons" },
];

pub static G0_DEFAULT: &[&str] = &[
    "gen_explorer", "gen_delay", "gen_menu", "gen_path", "gen_close_save", "gen_update",
    "sc_save", "sc_cancel", "sc_delete", "sc_quick", "st_autostart", "st_plugins", "mcp_config",
];
pub static G1_DEFAULT: &[&str] = &["ed_history", "ed_links", "ed_rollback", "ed_meter"];
pub static G2_DEFAULT: &[&str] = &["hc_tags", "hc_stats", "hc_stale", "hc_actions"];

pub fn group_default_keys(group: u8) -> &'static [&'static str] {
    match group {
        0 => G0_DEFAULT,
        1 => G1_DEFAULT,
        _ => G2_DEFAULT,
    }
}

// ---------- 纯函数（可独立单测） ----------

pub fn parse_csv_keys(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in s.split(',') {
        let t = p.trim();
        if !t.is_empty() && !out.iter().any(|x| x == t) {
            out.push(t.to_string());
        }
    }
    out
}

pub fn format_csv_keys(items: &[String]) -> String {
    items.join(",")
}

/// 按保存的顺序排列默认 key；未在 order 中出现的新模块自动排在默认位置之后（升级新增模块不丢失）
pub fn ordered_keys_from(defaults: &[&str], order_csv: &str) -> Vec<String> {
    let ord = parse_csv_keys(order_csv);
    let mut out: Vec<String> = Vec::new();
    for k in &ord {
        if defaults.contains(&k.as_str()) && !out.iter().any(|x| x == k) {
            out.push(k.clone());
        }
    }
    for &d in defaults {
        if !out.iter().any(|x| x == d) {
            out.push(d.to_string());
        }
    }
    out
}

/// 在组内把 key 移动 delta 个位置（-1 上移，+1 下移），其它组的相对顺序保持不变
pub fn move_key_in_group(group_members_ordered: &[String], key: &str, delta: i32) -> Vec<String> {
    let mut v = group_members_ordered.to_vec();
    if let Some(pos) = v.iter().position(|k| k == key) {
        let np = (pos as i32 + delta).clamp(0, v.len() as i32 - 1) as usize;
        if np != pos {
            let item = v.remove(pos);
            v.insert(np, item);
        }
    }
    v
}

pub fn hidden_list_with(hidden_csv: &str, key: &str, hide: bool) -> Vec<String> {
    let mut v = parse_csv_keys(hidden_csv);
    let has = v.iter().any(|k| k == key);
    if hide && !has {
        v.push(key.to_string());
    } else if !hide && has {
        v.retain(|k| k != key);
    }
    v
}

// ---------- 缓存 + 注册表读写 ----------

struct ModState {
    hidden_csv: String,
    order_csv: String,
}

static MOD_STATE: OnceLock<Mutex<ModState>> = OnceLock::new();

fn mod_cell() -> &'static Mutex<ModState> {
    MOD_STATE.get_or_init(|| {
        let hidden_csv = reg_sz_get(SETTINGS_SUBKEY, "HiddenModules").unwrap_or_default();
        MOD_HIDDEN_MASK.store(hidden_mask_from_csv(&hidden_csv), std::sync::atomic::Ordering::Relaxed);
        Mutex::new(ModState {
            hidden_csv,
            order_csv: reg_sz_get(SETTINGS_SUBKEY, "ModOrder").unwrap_or_default(),
        })
    })
}

pub fn modcfg_reload() {
    let cell = mod_cell();
    if let Ok(mut s) = cell.lock() {
        s.hidden_csv = reg_sz_get(SETTINGS_SUBKEY, "HiddenModules").unwrap_or_default();
        s.order_csv = reg_sz_get(SETTINGS_SUBKEY, "ModOrder").unwrap_or_default();
        MOD_HIDDEN_MASK.store(hidden_mask_from_csv(&s.hidden_csv), std::sync::atomic::Ordering::Relaxed);
    }
}

static MOD_HIDDEN_MASK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// 纯函数：把隐藏模块 CSV 编译成按 MOD_CATALOG 下标排列的 u32 位掩码（目录共 23 个 key，远小于 32）
pub fn hidden_mask_from_csv(csv: &str) -> u32 {
    let keys = parse_csv_keys(csv);
    let mut mask = 0u32;
    for (i, m) in MOD_CATALOG.iter().enumerate() {
        if keys.iter().any(|k| k == m.key) {
            mask |= 1u32 << i;
        }
    }
    mask
}

pub(crate) fn legacy_mod_is_hidden_key(key: &str) -> bool {
    let cell = mod_cell();
    let csv = cell.lock().map(|s| s.hidden_csv.clone()).unwrap_or_default();
    parse_csv_keys(&csv).iter().any(|k| k == key)
}

pub fn mod_is_hidden(key: &str) -> bool {
    // 先触发 OnceLock 初始化（已初始化后是一次无锁原子读），再读锁-free 位掩码：不再每次锁 Mutex/克隆/切分 CSV
    mod_cell();
    if let Some(idx) = MOD_CATALOG.iter().position(|m| m.key == key) {
        return (MOD_HIDDEN_MASK.load(std::sync::atomic::Ordering::Relaxed) & (1u32 << idx)) != 0;
    }
    // 目录外 key 兜底：仅按逗号切片比对，零堆分配
    if let Ok(s) = mod_cell().lock() {
        return s.hidden_csv.split(',').any(|t| t.trim() == key);
    }
    false
}

/// 页面布局用：按自定义顺序返回可见模块 key 列表
pub fn mod_visible_ordered(defaults: &[&str]) -> Vec<String> {
    let csv = mod_cell().lock().map(|s| s.order_csv.clone()).unwrap_or_default();
    ordered_keys_from(defaults, &csv).into_iter().filter(|k| !mod_is_hidden(k)).collect()
}

/// 外观设置页用：按自定义顺序返回全部模块（含已隐藏的，供用户重新开启）
pub fn mod_all_ordered(defaults: &[&str]) -> Vec<String> {
    let csv = mod_cell().lock().map(|s| s.order_csv.clone()).unwrap_or_default();
    ordered_keys_from(defaults, &csv)
}

pub fn mod_set_hidden(key: &str, hide: bool) {
    let cell = mod_cell();
    let next_csv = if let Ok(mut s) = cell.lock() {
        let v = hidden_list_with(&s.hidden_csv, key, hide);
        let joined = format_csv_keys(&v);
        s.hidden_csv = joined.clone();
        MOD_HIDDEN_MASK.store(hidden_mask_from_csv(&s.hidden_csv), std::sync::atomic::Ordering::Relaxed);
        joined
    } else { return };
    reg_sz_set(SETTINGS_SUBKEY, "HiddenModules", &next_csv);
}

pub fn mod_move_in_group(defaults: &[&str], key: &str, delta: i32) {
    let cell = mod_cell();
    let next_csv = if let Ok(mut s) = cell.lock() {
        let ordered = ordered_keys_from(defaults, &s.order_csv);
        let moved = move_key_in_group(&ordered, key, delta);
        let joined = format_csv_keys(&moved);
        s.order_csv = joined.clone();
        joined
    } else { return };
    reg_sz_set(SETTINGS_SUBKEY, "ModOrder", &next_csv);
}

pub fn mod_reset_all() {
    reg_sz_set(SETTINGS_SUBKEY, "HiddenModules", "");
    reg_sz_set(SETTINGS_SUBKEY, "ModOrder", "");
    modcfg_reload();
}

// ---------- 悬停卡片外观自定义（38 项） ----------
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardAppearance {
    pub font_px: u32,    // 11..=24，默认 14
    pub max_w: u32,      // 260..=680 逻辑像素，默认 380
    pub max_lines: u32,  // 3..=24，默认 10
    pub theme: u32,      // 0 跟随系统 / 1 固定浅色 / 2 固定深色
}

pub fn card_cfg_clamped(font_px: u32, max_w: u32, max_lines: u32, theme: u32) -> CardAppearance {
    CardAppearance {
        font_px: font_px.clamp(11, 24),
        max_w: max_w.clamp(260, 680),
        max_lines: max_lines.clamp(3, 24),
        theme: match theme { 0 | 1 | 2 => theme, _ => 0 },
    }
}

pub fn card_cfg_load() -> CardAppearance {
    card_cfg_clamped(
        reg_dword_get(SETTINGS_SUBKEY, "CardFontPx").unwrap_or(14),
        reg_dword_get(SETTINGS_SUBKEY, "CardMaxW").unwrap_or(380),
        reg_dword_get(SETTINGS_SUBKEY, "CardMaxLines").unwrap_or(10),
        reg_dword_get(SETTINGS_SUBKEY, "CardTheme").unwrap_or(0),
    )
}

pub fn card_cfg_save(c: CardAppearance) {
    let v = card_cfg_clamped(c.font_px, c.max_w, c.max_lines, c.theme);
    reg_dword_set(SETTINGS_SUBKEY, "CardFontPx", v.font_px);
    reg_dword_set(SETTINGS_SUBKEY, "CardMaxW", v.max_w);
    reg_dword_set(SETTINGS_SUBKEY, "CardMaxLines", v.max_lines);
    reg_dword_set(SETTINGS_SUBKEY, "CardTheme", v.theme);
    if let Some(c) = CARD_CFG_CACHE.get() { if let Ok(mut g) = c.lock() { g.0 = unsafe { GetTickCount64() }; g.1 = v; } }
}

pub fn card_theme_is_dark(c: &CardAppearance) -> bool {
    match c.theme {
        1 => false,
        2 => true,
        _ => is_dark_mode(),
    }
}

pub static CARD_CFG_CACHE: OnceLock<Mutex<(u64, CardAppearance)>> = OnceLock::new();
pub fn card_cfg_cached() -> CardAppearance {
    let now = unsafe { GetTickCount64() };
    let cell = CARD_CFG_CACHE.get_or_init(|| Mutex::new((0, card_cfg_load())));
    if let Ok(mut g) = cell.lock() {
        if now.saturating_sub(g.0) > 800 {
            g.1 = card_cfg_load();
            g.0 = now;
        }
        return g.1;
    }
    card_cfg_load()
}

/// 配色：用于钉住窗口等独立卡片配色板（不随全局深色调色板强绑）
pub struct NoteCardColors {
    pub bg: u32, pub border: u32, pub text: u32, pub title: u32, pub muted: u32,
    pub accent: u32, pub accent_bg: u32, pub hover: u32, pub green_bg: u32, pub green_fg: u32,
}

pub fn note_card_colors_for(dark: bool) -> NoteCardColors {
    if dark {
        NoteCardColors {
            bg: 0x222227, border: 0x36363E, text: 0xE4E4DF, title: 0xF4F4F1, muted: 0xA0A09A,
            accent: 0x8E96EE, accent_bg: 0x2E2F4C, hover: 0x292932, green_bg: 0x193829, green_fg: 0x6EE7A8,
        }
    } else {
        NoteCardColors {
            bg: 0xFFFFFF, border: 0xECEBE5, text: 0x45443E, title: 0x22221F, muted: 0x77756C,
            accent: 0x5E6AD2, accent_bg: 0xEFEFFD, hover: 0xF1F0FA, green_bg: 0xEAF6EF, green_fg: 0x24795B,
        }
    }
}