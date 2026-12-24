use crate::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// 界面语言：0 = 简体中文（默认），1 = English。持久化在 HKCU\Software\FolderRemark\Language。
pub static LANG_MODE: AtomicU32 = AtomicU32::new(0);

pub fn init_language() {
    let v = reg_dword_get(SETTINGS_SUBKEY, "Language").unwrap_or(0);
    LANG_MODE.store(if v == 1 { 1 } else { 0 }, Ordering::Relaxed);
}

pub fn lang_is_en() -> bool {
    LANG_MODE.load(Ordering::Relaxed) == 1
}

pub fn set_language(en: bool) {
    LANG_MODE.store(if en { 1 } else { 0 }, Ordering::Relaxed);
    reg_dword_set(SETTINGS_SUBKEY, "Language", if en { 1 } else { 0 });
}

/// 纯查表函数：lang=0 返回中文原文，lang=1 查英文表（未收录回退中文）。独立纯函数便于无竞态单测。
pub fn tr_for(lang: u32, zh: &str) -> &str {
    if lang != 1 {
        return zh;
    }
    for &(k, v) in EN_PAIRS.iter() {
        if k == zh {
            return v;
        }
    }
    zh
}

/// 供 &'static str 按钮标签、导航标题、副标题直接使用（返回类型不变，零分配）
pub fn tr(zh: &'static str) -> &'static str {
    tr_for(LANG_MODE.load(Ordering::Relaxed), zh)
}

/// 供动态 String 文案（如 row_meta 描述）使用
pub fn trl(zh: &str) -> String {
    tr_for(LANG_MODE.load(Ordering::Relaxed), zh).to_string()
}

pub static EN_PAIRS: &[(&str, &str)] = &[
    ("文件夹备注", "Folder Note"),
    ("版本 v", "Ver. v"),
    ("备注总览", "Notes"),
    ("常规", "General"),
    ("快捷键", "Shortcuts"),
    ("启动与扩展", "Startup & Plugins"),
    ("AI 访问", "AI Access"),
    ("界面与卡片", "Appearance"),
    ("搜索备注、标签与关联，撤销或备份", "Search notes and tags, undo edits or back up"),
    ("悬停看备注，右键写备注", "Preview on hover, edit from the right-click menu"),
    ("点击右侧键帽即可改键，录制自动校验", "Click keycaps to re-record, validated on save"),
    ("开机启动与插件扩展", "Startup at sign-in and plugins"),
    ("让 AI 客户端直接读写文件夹备注", "Let AI clients read and write folder notes"),
    ("窗口尺寸、模块显隐与卡片外观", "Window size, modules and card appearance"),
    ("深色模式", "Dark Mode"),
    ("日常设置写入 HKCU，备注保存在各文件夹的 desktop.ini（纯本地，不上传）", "Settings in HKCU; notes in desktop.ini (100% local, never uploaded)"),
    ("资源管理器悬停显示备注", "Show note on Explorer hover"),
    ("鼠标停在文件夹上弹出备注卡片（开启时关闭系统原生悬停提示）", "Pop up a note card over folders (disables native Explorer tooltips while on)"),
    ("悬停识别延迟", "Hover Delay"),
    ("鼠标停在文件夹上多久弹出备注卡片（40–1000 ms）", "How long to hover before showing the card (40–1000 ms)"),
    ("已随上方开关禁用；开启「资源管理器悬停显示备注」后可调", "Disabled by the hover switch above"),
    ("右键菜单显示「备注」", "Show 'Note' in context menu"),
    ("正在处理：请在弹出的管理员确认窗口中点「是」", "Working... approve the administrator prompt"),
    ("在文件夹或空白处右键出现「备注」（开关变更需管理员确认）", "Add 'Note' to folder/background right-click menu (requires admin)"),
    ("添加到用户 PATH 环境变量", "Add to User PATH"),
    ("在终端用命令批量读写备注；点右侧「用法」展开示例", "Read/write notes from terminal; click 'Usage' for examples"),
    ("保存备注后关闭窗口", "Close window after saving"),
    ("保存打勾动画后收起小窗；删除备注始终保留窗口供撤销", "Close editor after the save check animation; deletion always keeps it open to undo"),
    ("开机自动启动 FolderRemark", "Launch FolderRemark at sign-in"),
    ("登录后运行 --startup 并常驻托盘，点托盘图标打开主界面", "Runs --startup in tray on sign-in; click tray icon for main window"),
    ("保存备注", "Save Note"),
    ("编辑备注时按下即保存（默认 Ctrl + Enter）", "Save while editing (default Ctrl + Enter)"),
    ("取消 / 关闭备注", "Cancel / Close"),
    ("编辑时放弃修改并关闭小窗（默认 Esc）", "Discard changes and close editor (default Esc)"),
    ("删除备注", "Delete Note"),
    ("触发删除两段确认：先进入确认，再确认一次才删除", "Two-step confirmation before deleting"),
    ("快捷搜索浮窗", "Quick Search Palette"),
    ("随时呼出备注搜索框：支持全局热键或双击 Ctrl（默认 Alt + Q）", "Summon note search from anywhere via global hotkey or double Ctrl (default Alt+Q)"),
    ("保存", "Save"),
    ("取消", "Cancel"),
    ("确认删除", "Confirm Delete"),
    ("检查更新", "Check Updates"),
    ("恢复默认", "Reset"),
    ("✓ 已恢复默认", "✓ Restored"),
    ("✓ 已保存", "✓ Saved"),
    ("✓ 已复制", "✓ Copied"),
    ("已复制", "Copied"),
    ("复制", "Copy"),
    ("用法", "Usage"),
    ("收起", "Collapse"),
    ("详情", "Details"),
    ("复制路径", "Copy Path"),
    ("导入插件 ▾", "Import Plugin ▾"),
    ("插件", "Plugins"),
    ("移除", "Remove"),
    ("撤销", "Undo"),
    ("复制配置", "Copy Config"),
    ("复制 AI 提示词", "Copy AI Prompt"),
    ("MCP 连接器", "MCP Connector"),
    ("让 AI 增删改查备注：复制 JSON 粘贴到 MCP 设置即可", "Let AI read and edit notes: paste JSON into MCP settings"),
    ("复制 AI 提示词", "Copy AI Prompt"),
    ("✓ 提示词已复制", "✓ Prompt Copied"),
    ("MCP 配置已复制，粘贴到 AI 客户端的 MCP 设置里即可接入", "MCP config copied; paste it into your AI client MCP settings"),
    ("规则：普通按键需搭配 Ctrl 或 Alt，F1–F12 可单按；录制中按 Esc 取消", "Rule: normal keys need Ctrl or Alt; F1–F12 standalone; Esc cancels recording"),
    ("写点备注，鼠标悬停文件夹时就能看到…", "Write a note to see it when hovering this folder..."),
    ("回滚上次", "Revert Last"),
    ("+ 关联", "+ Link"),
    ("保存后关闭", "Close after save"),
    ("历史版本", "History"),
    ("最近常用", "Recent"),
    ("关联路径", "Links"),
    ("双击 Ctrl 呼出快捷搜索", "Double-Ctrl opens quick search"),
    ("开启后，任意界面连续快速按两下 Ctrl 即可弹出备注搜索框", "Press Ctrl twice quickly anywhere to pop up note search"),
    ("主界面模块", "Main Window Modules"),
    ("编辑小窗模块", "Editor Modules"),
    ("悬停卡片模块", "Hover Card Modules"),
    ("上移", "Move Up"),
    ("下移", "Move Down"),
    ("恢复全部默认模块", "Reset All Modules"),
    ("窗口尺寸", "Window Size"),
    ("默认 900×600", "Default 900x600"),
    ("宽敞 1080×720", "Wide 1080x720"),
    ("大屏 1280×800", "Large 1280x800"),
    ("紧凑 800×540", "Compact 800x540"),
    ("直接拖动主窗口或编辑小窗边缘也可自定义宽高，会自动记忆。", "Drag window borders to resize freely; size is remembered."),
    ("卡片外观", "Card Appearance"),
    ("正文字号", "Font Size"),
    ("最大宽度", "Max Width"),
    ("最多行数", "Max Lines"),
    ("配色方案", "Color Theme"),
    ("跟随系统", "Follow System"),
    ("固定浅色", "Light"),
    ("固定深色", "Dark"),
    ("语言 / Language", "Language / 语言"),
    ("切换为 English", "切换到中文"),
    ("模块显隐与顺序", "Module Visibility & Order"),
    ("模块", "Module"),
    ("已隐藏", "Hidden"),
    ("已显示", "Shown"),
    ("已开启", "On"),
    ("已关闭", "Off"),
    ("显示", "Show"),
    ("隐藏", "Hide"),
    ("界面与卡片", "Appearance"),
    ("编辑备注", "Edit Note"),
    ("打开文件夹", "Open Folder"),
    ("备注列表", "Notes"),
    ("撤销中心", "Undo Center"),
    ("刷新 / 扫描", "Scan / Refresh"),
        ("导入备份", "Import"),
    ("导出备份", "Export"),
    ("刷新扫描", "Refresh"),
    ("打开目录", "Open"),
    ("导出 JSON", "Export JSON"),
    ("导出 CSV", "Export CSV"),
    ("导出 Markdown", "Export Markdown"),
    ("只看可能过时", "Possibly Stale"),
    ("全部备注", "All Notes"),
    ("清除标签", "Clear Tag"),
    ("查反向引用", "Backlinks"),
    ("重置过时基准", "Reset Baseline"),
    ("复制备注", "Copy Note"),
    ("撤销选中这条", "Undo Selected"),
    ("整批撤销该批次", "Undo Whole Batch"),
    ("还没有匹配备注。点「刷新 / 扫描」索引常用目录，或在文件夹右键「备注」添加。", "No matching notes. Click 'Scan / Refresh' to index folders, or right-click a folder -> Note."),
    ("选中行查看标签与关联；点击下方标签胶囊可按标签筛选。", "Select a row to see tags & links; click tag chips to filter."),
    ("按 Ctrl 或双击 Ctrl 随时呼出；Enter 编辑，Ctrl+Enter 打开文件夹，Esc 关闭", "Global hotkey / double Ctrl; Enter to edit, Ctrl+Enter to open folder, Esc to close"),
];
