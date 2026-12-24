use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum BtnKind { Primary, Secondary, Danger, Row, Nav, Chrome, Link, Custom }

#[derive(Clone)]
pub struct Btn {
    pub x: i32, pub y: i32, pub w: i32, pub h: i32,
    pub id: u32, pub label: &'static str, pub kind: BtnKind, pub visible: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mode { Config, Editor }

/// 枚举判别值保持稳定编码（用于导航按钮 ID 偏移），排序顺序以 PAGES 数组为准
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page { General = 0, Shortcuts = 1, Startup = 2, Mcp = 3, Overview = 4, Appearance = 5 }

pub fn page_from_code(code: u32) -> Option<Page> {
    match code {
        0 => Some(Page::General),
        1 => Some(Page::Shortcuts),
        2 => Some(Page::Startup),
        3 => Some(Page::Mcp),
        4 => Some(Page::Overview),
        5 => Some(Page::Appearance),
        _ => None,
    }
}

/// 页面在侧栏 PAGES 中的位置（用于蓝色指示条位置与导航动画，不能用枚举判别值）
pub fn page_index(p: Page) -> usize {
    PAGES.iter().position(|&x| x == p).unwrap_or(0)
}

pub fn page_label(p: Page) -> &'static str {
    tr(match p {
        Page::General => "常规",
        Page::Shortcuts => "快捷键",
        Page::Startup => "启动与扩展",
        Page::Mcp => "AI 访问",
        Page::Overview => "备注总览",
        Page::Appearance => "界面与卡片",
    })
}

#[derive(Clone, Copy, PartialEq)]
pub enum RowIcon { Explorer, Menu, Path, CloseSave, Autostart, Plugin, Shortcut, Timer }

pub enum RowCtl { Switch(bool), Key(String), Stepper(u32) }

pub fn page_subtitle(p: Page) -> &'static str {
    tr(match p {
        Page::General => "悬停看备注，右键写备注",
        Page::Shortcuts => "点击右侧键帽即可改键，录制自动校验",
        Page::Startup => "开机启动与插件扩展",
        Page::Mcp => "让 AI 客户端直接读写文件夹备注",
        Page::Overview => "搜索备注、标签与关联，撤销或备份",
        Page::Appearance => "窗口尺寸、模块显隐与卡片外观",
    })
}

pub fn row_meta(st: &State, id: u32) -> (RowCtl, String, String, RowIcon) {
    if id >= BTN_PLUGIN_BASE && id < BTN_NAV_BASE {
        return match st.plugins.get((id - BTN_PLUGIN_BASE) as usize) {
            Some(p) => {
                let d = if p.missing { format!("{}：{}", tr("文件不存在"), p.path) } else { p.path.clone() };
                (RowCtl::Switch(p.on), p.name.clone(), d, RowIcon::Plugin)
            }
            None => (RowCtl::Switch(false), String::new(), String::new(), RowIcon::Plugin),
        };
    }
    match id {
        BTN_ROW_EXPLORER => (RowCtl::Switch(st.explorer_on), trl("资源管理器悬停显示备注"), trl("鼠标停在文件夹上弹出备注卡片（开启时关闭系统原生悬停提示）"), RowIcon::Explorer),
        BTN_ROW_HOVERDELAY => (RowCtl::Stepper(st.hover_delay), trl("悬停识别延迟"), trl(if st.explorer_on { "鼠标停在文件夹上多久弹出备注卡片（40–1000 ms）" } else { "已随上方开关禁用；开启「资源管理器悬停显示备注」后可调" }), RowIcon::Timer),
        BTN_ROW_MENU => {
            let desc = if st.menu_busy {
                tr("正在处理：请在弹出的管理员确认窗口中点「是」")
            } else {
                tr("在文件夹或空白处右键出现「备注」（开关变更需管理员确认）")
            };
            (RowCtl::Switch(st.menu_on), trl("右键菜单显示「备注」"), desc.to_string(), RowIcon::Menu)
        }
        BTN_ROW_PATH => (RowCtl::Switch(st.path_on), trl("添加到用户 PATH 环境变量"), trl("在终端用命令批量读写备注；点右侧「用法」展开示例"), RowIcon::Path),
        BTN_ROW_CLOSESAVE => (RowCtl::Switch(st.close_after_save), trl("保存备注后关闭窗口"), trl("保存打勾动画后收起小窗；删除备注始终保留窗口供撤销"), RowIcon::CloseSave),
        BTN_ROW_AUTOSTART => (RowCtl::Switch(st.autostart_on), trl("开机自动启动 FolderRemark"), trl("登录后运行 --startup 并常驻托盘，点托盘图标打开主界面"), RowIcon::Autostart),
        BTN_ROW_SC_SAVE => (RowCtl::Key(state_shortcut(st, ScSlot::Save).label()), trl("保存备注"), trl("编辑备注时按下即保存（默认 Ctrl + Enter）"), RowIcon::Shortcut),
        BTN_ROW_SC_CANCEL => (RowCtl::Key(state_shortcut(st, ScSlot::Cancel).label()), trl("取消 / 关闭备注"), trl("编辑时放弃修改并关闭小窗（默认 Esc）"), RowIcon::Shortcut),
        BTN_ROW_SC_DELETE => (RowCtl::Key(state_shortcut(st, ScSlot::Delete).label()), trl("删除备注"), trl("触发删除两段确认：先进入确认，再确认一次才删除"), RowIcon::Shortcut),
        BTN_ROW_SC_QUICK => (RowCtl::Key(state_shortcut(st, ScSlot::Quick).label()), trl("快捷搜索浮窗"), trl("随时呼出备注搜索框：支持全局热键或双击 Ctrl（默认 Alt + Q）"), RowIcon::Shortcut),
        _ => (RowCtl::Switch(false), String::new(), String::new(), RowIcon::Plugin),
    }
}
