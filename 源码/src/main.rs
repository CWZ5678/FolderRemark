// FolderRemark - 给 Windows 文件夹添加备注（写入 desktop.ini 的 InfoTip）
// 纯 Rust + Win32 raw-dylib，无第三方依赖。按职责拆分为 src/ 下的独立模块。
#![cfg_attr(not(test), windows_subsystem = "windows")]
#![allow(non_snake_case, clippy::upper_case_acronyms, dead_code)]

pub use core::ffi::c_void;
pub use core::ptr::{null, null_mut};
pub use std::collections::HashMap;
pub use std::sync::atomic::{AtomicBool, Ordering};
pub use std::time::{Duration, Instant};

pub mod actions;
pub mod consts;
pub mod draw_ui;
pub mod editor;
pub mod events;
pub mod hover;
pub mod ini;
pub mod mcp;
pub mod plugins;
pub mod registry;
pub mod shell;
pub mod shortcuts;
pub mod state;
pub mod theme;
pub mod ui_types;
pub mod ui_widgets;
pub mod update;
pub mod util;
pub mod win32;
pub mod wnd;
pub mod pages;
pub mod i18n;
pub mod modcfg;
pub mod noteindex;
pub mod backup;
pub mod pinboard;
pub mod quickpick;
pub mod bench;

pub use actions::*;
pub use consts::*;
pub use draw_ui::*;
pub use editor::*;
pub use events::*;
pub use hover::*;
pub use ini::*;
pub use mcp::*;
pub use plugins::*;
pub use registry::*;
pub use shell::*;
pub use shortcuts::*;
pub use state::*;
pub use theme::*;
pub use ui_types::*;
pub use ui_widgets::*;
pub use update::*;
pub use util::*;
pub use win32::*;
pub use wnd::*;
pub use i18n::*;
pub use modcfg::*;
pub use noteindex::*;
pub use backup::*;
pub use pinboard::*;
pub use quickpick::*;
pub use pages::overview::{draw_overview_page, layout_overview, overview_metrics, overview_search_box_client_rect, overview_query, overview_filtered_items, overview_selected_item, overview_export_menu, run_export_notes, overview_open_editor, sync_overview_search_box, BTN_OV_EXPORT_MENU};
pub use pages::appearance::{apply_main_win_size, layout_appearance, draw_appearance_page, ap_selected_key, ap_keys_for_tab, mod_group_defaults};
pub use pages::mcp::{draw_json_line_color, draw_mcp_page};
pub use pages::shortcuts::draw_shortcuts_page;
pub use pages::startup::draw_startup_page;

pub fn print_help() {
    console_out(&format!("FolderRemark {} — 给 Windows 文件夹添加备注（写入 desktop.ini 的 InfoTip）\r\n\r\n", APP_VERSION));
    console_out("用法：\r\n");
    console_out("  FolderRemark                      打开设置界面（常规 / 快捷键 / 启动与扩展 / AI 访问）\r\n");
    console_out("  FolderRemark \"<文件夹>\"           打开该文件夹的备注编辑小窗\r\n");
    console_out("  FolderRemark --set \"<文件夹>\" \"<备注>\"    写入/更新备注（备注传空字符串则删除）\r\n");
    console_out("  FolderRemark --view \"<文件夹>\"            读取备注\r\n");
    console_out("  FolderRemark --delete \"<文件夹>\"          删除备注\r\n");
    console_out("  FolderRemark --startup                     登录自启：校正悬停设置、拉起已开启插件后常驻托盘\r\n");
    console_out("  FolderRemark --install | --uninstall      添加/移除旧式（传统）文件夹右键菜单\r\n");
    console_out("  FolderRemark --ctx-install | --ctx-uninstall  内部参数：注册/移除 Win11 现代右键菜单扩展（需管理员）\r\n");
    console_out("  FolderRemark --mcp                        以 MCP 服务器（stdio）运行，供 AI 客户端增删改查备注\r\n");
    console_out("  FolderRemark --version                     显示版本\r\n");
    console_out("  FolderRemark --help                       显示本帮助\r\n\r\n");
    console_out("说明：备注保存在该文件夹的 desktop.ini（UTF-16）中，随文件夹移动；\r\n");
    console_out("      资源管理器鼠标悬停可见，详细信息视图可添加「备注」列显示。\r\n");
}

pub fn cli_set(args: &[String]) {
    if args.len() < 3 {
        console_out("用法：FolderRemark --set \"<文件夹>\" \"<备注>\"\r\n");
        std::process::exit(2);
    }
    let dir = &args[1];
    let note = args[2..].join(" ");
    match note_apply(dir, &note, SRC_MANUAL, next_undo_batch()) {
        Ok(_) => {
            if sanitize_note(&note).is_empty() {
                console_out(&format!("已删除备注：{}\r\n", dir));
            } else {
                console_out(&format!("已写入备注：{} => {}\r\n", dir, sanitize_note(&note)));
            }
        }
        Err(e) => {
            console_out(&format!("失败：{}\r\n", e.replace('\n', " ")));
            std::process::exit(1);
        }
    }
}

pub fn expand_path_arg(a: &str) -> String {
    if a.contains('%') {
        let w = wide(a);
        let mut buf: Vec<u16> = vec![0; 1024];
        unsafe {
            let n = ExpandEnvironmentStringsW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32);
            if n > 0 && (n as usize) <= buf.len() {
                return String::from_utf16_lossy(&buf[..n as usize - 1]);
            }
        }
    }
    a.to_string()
}

pub fn main() {
    let args: Vec<String> = std::env::args_os().skip(1).map(|s| s.to_string_lossy().into_owned()).collect();
    let exe = current_exe();
    let exe_dir = std::path::Path::new(&exe).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();

    if args.is_empty() {
        run_gui(Mode::Config, String::new(), exe, exe_dir, false);
        return;
    }
    match args[0].as_str() {
        "--help" | "-h" | "/?" => {
            attach_console();
            print_help();
        }
        "--version" => {
            attach_console();
            console_out(&format!("FolderRemark {}\r\n", APP_VERSION));
        }
        "--bench" => {
            bench::run_perf_bench();
            // 报告已落盘，由内核直接结束进程，跳过 CRT atexit 与 GDI+ 退出清理互斥
            unsafe { crate::win32::ExitProcess(0); }
        }
        "--mcp" => {
            run_mcp();
        }
        "--apply-update" => {
            run_apply_update(&args);
            std::process::exit(0);
        }
        "--ctx-install" => {
            let code = ctx_install_run(&exe_dir);
            std::process::exit(code);
        }
        "--ctx-uninstall" => {
            let code = ctx_uninstall_run(&exe_dir);
            std::process::exit(code);
        }
        "--startup" => {
            let _ = sync_explorer_infotip();
            // 自启后不退出：进入任务栏托盘，点托盘图标打开主界面（run_gui 内会拉起已开启插件）
            run_gui(Mode::Config, String::new(), exe, exe_dir, true);
        }
        "--set" => {
            attach_console();
            cli_set(&args);
        }
        "--view" => {
            attach_console();
            if args.len() < 2 {
                console_out("用法：FolderRemark --view \"<文件夹>\"\r\n");
                std::process::exit(2);
            }
            let dir = expand_path_arg(&args[1]);
            let note = get_folder_note(&dir);
            if note.is_empty() {
                console_out("(无备注)\r\n");
            } else {
                console_out(&format!("{}\r\n", note));
            }
        },
        "--delete" => {
            attach_console();
            if args.len() < 2 {
                console_out("用法：FolderRemark --delete \"<文件夹>\"\r\n");
                std::process::exit(2);
            }
            let dir = expand_path_arg(&args[1]);
            match note_apply(&dir, "", SRC_MANUAL, next_undo_batch()) {
                Ok(_) => console_out(&format!("已删除备注：{}\r\n", dir)),
                Err(e) => {
                    console_out(&format!("失败：{}\r\n", e.replace('\n', " ")));
                    std::process::exit(1);
                }
            }
        },
        "--install" => {
            attach_console();
            match install_menu(&exe) {
                Ok(()) => console_out("已添加文件夹右键菜单「备注」\r\n"),
                Err(e) => {
                    console_out(&format!("失败：{}\r\n", e));
                    std::process::exit(1);
                }
            }
        },
        "--uninstall" => {
            attach_console();
            match uninstall_menu() {
                Ok(()) => console_out("已移除文件夹右键菜单\r\n"),
                Err(e) => {
                    console_out(&format!("失败：{}\r\n", e));
                    std::process::exit(1);
                }
            }
        },
        a if a.starts_with("--") => {
            attach_console();
            console_out(&format!("未知参数：{}\r\n\r\n", a));
            print_help();
            std::process::exit(2);
        },
        path => {
            let dir = expand_path_arg(path.trim_matches('"'));
            if !dir_is_valid(&dir) {
                msgbox_err(&format!("文件夹不存在或不是目录：\n{}", dir));
                std::process::exit(1);
            }
            run_gui(Mode::Editor, dir, exe, exe_dir, false);
        }
    }
}

#[cfg(test)]
mod tests;

