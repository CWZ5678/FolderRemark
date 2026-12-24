use crate::*;

pub const HKEY_CURRENT_USER: HKEY = 0x80000001usize as HKEY;

pub const HKEY_LOCAL_MACHINE: HKEY = 0x80000002usize as HKEY;


pub const WM_CREATE: u32 = 0x0001;

pub const WM_DESTROY: u32 = 0x0002;

pub const WM_PAINT: u32 = 0x000F;

pub const WM_CLOSE: u32 = 0x0010;

pub const WM_SETTINGCHANGE: u32 = 0x001A;

pub const WM_SETCURSOR: u32 = 0x0020;

pub const WM_MOUSEMOVE: u32 = 0x0200;

pub const WM_LBUTTONDOWN: u32 = 0x0201;

pub const WM_LBUTTONUP: u32 = 0x0202;

pub const WM_MOUSELEAVE: u32 = 0x02A3;

pub const WM_KEYDOWN: u32 = 0x0100;

pub const WM_KEYUP: u32 = 0x0101;

pub const WM_TIMER: u32 = 0x0113;

pub const WM_MOUSEWHEEL: u32 = 0x020A;

pub const WM_CHAR: u32 = 0x0102;

pub const WM_ERASEBKGND: u32 = 0x0014;

pub const WM_SETFONT: u32 = 0x0030;

pub const WM_CTLCOLOREDIT: u32 = 0x0133;

pub const WM_NULL: u32 = 0;

pub const WM_SETTEXT: u32 = 0x000C;

pub const SPI_GETWORKAREA: u32 = 0x0030;

pub const WM_NCHITTEST: u32 = 0x0084;

pub const WM_NCLBUTTONDBLCLK: u32 = 0x00A3;

pub const WM_SYSKEYDOWN: u32 = 0x0104;

pub const WM_SYSCHAR: u32 = 0x0106;

pub const WM_APP: u32 = 0x8000;

pub const WM_APP_SHOW: u32 = WM_APP + 1;

pub const WM_TRAY: u32 = WM_APP + 2;

pub const WM_APP_MENU_DONE: u32 = WM_APP + 3;

pub const WM_APP_DESTROY: u32 = WM_APP + 4;

pub const WM_APP_UPDATE: u32 = WM_APP + 5;

pub const WM_APP_UPDATE_PACKAGE: u32 = WM_APP + 6;

pub const WM_APP_THEME: u32 = WM_APP + 30;

pub const SEE_MASK_NOCLOSEPROCESS: u32 = 0x00000040;

pub const SEE_MASK_NOASYNC: u32 = 0x00000100;

pub const SEE_MASK_FLAG_NO_UI: u32 = 0x00000400;

pub const ERROR_CANCELLED: i32 = 1223;

pub const HTCLIENT: isize = 1;

pub const HTCAPTION: isize = 2;

pub const SW_MINIMIZE: i32 = 6;

pub const SW_RESTORE: i32 = 9;

pub const ERROR_ALREADY_EXISTS: u32 = 183;

pub const WS_OVERLAPPED: u32 = 0;

pub const WS_CAPTION: u32 = 0x00C00000;

pub const WS_SYSMENU: u32 = 0x00080000;

pub const WS_MINIMIZEBOX: u32 = 0x00020000;

pub const WS_CLIPCHILDREN: u32 = 0x02000000;

pub const WS_POPUP: u32 = 0x80000000;

pub const WS_VISIBLE: u32 = 0x10000000;

pub const WS_CHILD: u32 = 0x40000000;

pub const WS_VSCROLL: u32 = 0x00200000;

pub const WS_BORDER: u32 = 0x00800000;

pub const WS_TABSTOP: u32 = 0x00010000;

pub const WS_EX_CLIENTEDGE: u32 = 0x00000200;

pub const WS_EX_APPWINDOW: u32 = 0x00040000;

pub const ES_MULTILINE: u32 = 0x0004;

pub const ES_AUTOVSCROLL: u32 = 0x0040;

pub const ES_WANTRETURN: u32 = 0x1000;

pub const ES_NOHIDESEL: u32 = 0x0100;

pub const SW_HIDE: i32 = 0;

pub const SW_SHOW: i32 = 5;

pub const GWLP_WNDPROC: i32 = -4;

pub const SM_CXSCREEN: i32 = 0;

pub const SM_CYSCREEN: i32 = 1;

pub const IDC_ARROW: usize = 32512;

pub const IDC_HAND: usize = 32649;

pub const IDI_APPLICATION: usize = 32512;

pub const LOGPIXELSX: i32 = 88;

// 消息

pub const MN_SETFOCUS: u32 = 0x0007;

pub const EM_SETSEL: u32 = 0x00B1;

pub const EM_SETMARGINS: u32 = 0x00D3;

pub const EM_SETLIMITTEXT: u32 = 0x00C5;

pub const EC_LEFTMARGIN: usize = 0x0001;

pub const EC_RIGHTMARGIN: usize = 0x0002;

// GDI

pub const TRANSPARENT: i32 = 1;

pub const PS_SOLID: i32 = 0;

pub const DT_TOP: u32 = 0x0000;
pub const DT_LEFT: u32 = 0x0000;

pub const DT_CENTER: u32 = 0x0001;

pub const DT_RIGHT: u32 = 0x0002;

pub const DT_VCENTER: u32 = 0x0004;

pub const DT_WORDBREAK: u32 = 0x0010;

pub const DT_SINGLELINE: u32 = 0x0020;

pub const DT_NOPREFIX: u32 = 0x0800;

pub const DT_END_ELLIPSIS: u32 = 0x8000;

pub const DT_PATH_ELLIPSIS: u32 = 0x4000;

// 文件属性

pub const INVALID_FILE_ATTRS: u32 = 0xFFFF_FFFF;

pub const FILE_ATTR_READONLY: u32 = 0x1;

pub const FILE_ATTR_HIDDEN: u32 = 0x2;

pub const FILE_ATTR_SYSTEM: u32 = 0x4;

pub const FILE_ATTR_DIRECTORY: u32 = 0x10;

pub const FILE_ATTR_NORMAL: u32 = 0x80;

// 颜色（入参按 RGB 写，转成 Win32 的 COLORREF 0x00BBGGRR）

pub const C_WHITE: u32 = 0xFFFFFF;

pub const WM_COMMAND: u32 = 0x0111;

pub const BTN_SAVE: u32 = 1;

pub const BTN_CANCEL: u32 = 2;

pub const BTN_DELETE: u32 = 3;

pub const BTN_DONE: u32 = 4;

pub const BTN_ROW_MENU: u32 = 101;

pub const BTN_ROW_PATH: u32 = 102;

pub const BTN_COPY_MCP: u32 = 103;

pub const BTN_ROW_AUTOSTART: u32 = 104;

pub const BTN_ROW_EXPLORER: u32 = 106;

pub const BTN_PLUGIN_FILE: u32 = 107;

pub const BTN_PLUGIN_DIR: u32 = 108;

pub const BTN_ROW_CLOSESAVE: u32 = 109;

pub const BTN_ROW_SC_SAVE: u32 = 110;

pub const BTN_ROW_SC_CANCEL: u32 = 111;

pub const BTN_ROW_SC_DELETE: u32 = 112;

pub const BTN_SC_RESET: u32 = 113;

pub const BTN_ROW_HOVERDELAY: u32 = 114;

pub const BTN_HOVER_MINUS: u32 = 115;

pub const BTN_HOVER_PLUS: u32 = 116;

pub const BTN_CHECK_UPDATE: u32 = 117;

pub const BTN_CHROME_MIN: u32 = 120;

pub const BTN_CHROME_CLOSE: u32 = 121;

pub const BTN_PLUGIN_BASE: u32 = 200;

pub const BTN_NAV_BASE: u32 = 300;

pub const BTN_PLUGIN_REMOVE_BASE: u32 = 500;

pub const BTN_PATH_USAGE: u32 = 118;

pub const BTN_PATH_COPY: u32 = 119;

pub const BTN_COPY_ED_PATH: u32 = 122;

pub const BTN_ED_UNDO: u32 = 123;

pub const BTN_PLUGIN_UNDO: u32 = 124;

pub const BTN_DARK_MODE: u32 = 125;

pub const BTN_PLUGIN_DETAIL_BASE: u32 = 700;

pub const PLUGIN_REMOVE_W: f32 = 42.0;

pub const PLUGIN_REMOVE_H: f32 = 24.0;

pub const PLUGIN_REMOVE_GAP: f32 = 6.0;

pub const TIMER_ANIM: usize = 0x51;

pub const PAGE_BTN_EXTRA_BASE: u32 = 800;

// 统一外壳尺寸（逻辑像素，按 DPI 缩放；实际窗口按屏幕工作区自动收缩）

pub const WIN_W: f32 = 900.0;

pub const WIN_H: f32 = 600.0;

pub const WIN_MIN_W: f32 = 760.0;

pub const WIN_MIN_H: f32 = 500.0;

pub const WIN_FIT_MARGIN: f32 = 48.0;

pub const WIN_EDITOR_W: f32 = 420.0;

pub const WIN_EDITOR_H: f32 = 272.0;

pub const ED_MIN_W: f32 = 384.0;

pub const ED_MIN_H: f32 = 240.0;

pub const DRAG_H_MAIN: f32 = 44.0;

pub const DRAG_H_EDITOR: f32 = 31.0;

pub const CHROME_BTN_W: f32 = 34.0;

pub const CHROME_BTN_H: f32 = 28.0;

pub const SIDEBAR_W: f32 = 208.0;

pub const CONTENT_PAD_X: f32 = 28.0;

pub const PAGE_TOP: f32 = 64.0;

pub const CARD_H: f32 = 64.0;

pub const CARD_GAP: f32 = 10.0;

pub const ROW_ICON: f32 = 34.0;

pub const SWITCH_W: f32 = 40.0;

pub const SWITCH_H: f32 = 22.0;

pub const STEP_BTN: f32 = 28.0;

pub const STEP_VAL: f32 = 56.0;

pub const NAV_X: f32 = 22.0;

pub const NAV_TOP: f32 = 76.0;

pub const NAV_H: f32 = 44.0;

pub const NAV_GAP: f32 = 6.0;

pub const PLUGIN_ROW_H: f32 = 60.0;

pub const PLUGIN_ROW_GAP: f32 = 8.0;

pub const MAX_NOTE_CHARS: usize = 512;

pub const EDIT_RAW_LIMIT_CHARS: usize = MAX_NOTE_CHARS * 8;

pub const APP_VERSION: &str = "1.3";
// 全自动更新：读仓库 VERSION 判断版本，下载对应 Release 的 FolderRemark.zip 自动替换重启

pub const UPDATE_URL_MIRROR: &str = "https://hk.gh-proxy.com/https://raw.githubusercontent.com/CWZ5678/FolderRemark/main/VERSION";

pub const UPDATE_URL_DIRECT: &str = "https://raw.githubusercontent.com/CWZ5678/FolderRemark/main/VERSION";

pub const UPDATE_PKG_NAME: &str = "FolderRemark.zip";

pub const FOOTER_TEXT: &str = "日常设置写入 HKCU，备注保存在各文件夹的 desktop.ini（纯本地，不上传）";

pub const GWLP_USERDATA: i32 = -21;

// 托盘 / DWM

pub const NIM_ADD: u32 = 0;

pub const NIM_DELETE: u32 = 2;

pub const NIF_MESSAGE: u32 = 1;

pub const NIF_ICON: u32 = 2;

pub const NIF_TIP: u32 = 4;

pub const TPM_RIGHTBUTTON: u32 = 2;

pub const TPM_RETURNCMD: u32 = 0x0100;

pub const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;

pub const DWMWCP_ROUND: u32 = 2;

pub const TRAY_CMD_OPEN: usize = 1;

pub const TRAY_CMD_EXIT: usize = 2;



pub const CTX_PKGS_KEY: &str = "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\Repository\\Packages";

pub const CTX_PKG_PREFIX: &str = "FolderRemark.ContextMenu_";

pub const CTX_PREF_BASE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\ContextMenu\\Preferences";

pub const CTX_PREF_EXT_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\ContextMenu\\Preferences\\extensions";

pub const REG_VALUE_CTX_PFN: &str = "CtxMenuPfn";

/// 提权实例：按证书指纹从本机存储删掉本程序的签名证书（不清其它证书）
pub const PS_CTX_REMOVE_CERT: &str = r#"$base=$env:FR_CTX_BASE; if ($base) { $cer=Join-Path $base 'ContextMenu\FolderRemark.cer'; if (Test-Path $cer) { $c=New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($cer); $tp=$c.Thumbprint; foreach($n in @('Root','TrustedPeople')){ $s=New-Object System.Security.Cryptography.X509Certificates.X509Store($n,'LocalMachine'); $s.Open('ReadWrite'); try { $rm=@(); foreach($x in $s.Certificates){ if($x.Thumbprint -eq $tp){ $rm+=$x } }; foreach($x in $rm){ $s.Remove($x) } } finally { $s.Close() } } } }"#;

pub const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

pub const EXPLORER_ADV_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";

pub const SETTINGS_SUBKEY: &str = r"Software\FolderRemark";

pub const REG_VALUE_EXPLORER_NOTE: &str = "ExplorerInfoTipOn";

pub const REG_VALUE_SHOW_INFOTIP: &str = "ShowInfoTip";

pub const REG_VALUE_INFOTIP_BEFORE_HINT: &str = "InfoTipBeforeHint";

pub const REG_VALUE_CLOSE_AFTER_SAVE: &str = "CloseAfterSave";

pub const REG_VALUE_HOVER_DELAY: &str = "HoverDelayMs";

pub const HOVER_DELAY_DEFAULT: u32 = 100;

pub const HOVER_DELAY_MIN: u32 = 40;

pub const HOVER_DELAY_MAX: u32 = 1000;

pub const HOVER_DELAY_STEP: u32 = 20;

pub const HINT_PLUGIN_NAME: &str = "ExplorerNoteHint";

pub const REG_VALUE_NOTE_CARD: &str = "NoteCardOn";

pub const PLUGINS_SUBKEY_ROOT: &str = r"Software\FolderRemark\Plugins";

pub const SC_VALUE_SAVE: &str = "ShortcutSave";

pub const SC_VALUE_CANCEL: &str = "ShortcutCancel";

pub const SC_VALUE_DELETE: &str = "ShortcutDelete";

pub const GUID_NULL: GUID = GUID { d1: 0, d2: 0, d3: 0, d4: [0; 8] };

pub const CLSID_SHELL_APP: GUID = GUID { d1: 0x13709620, d2: 0xC279, d3: 0x11CE, d4: [0xA4, 0x9E, 0x44, 0x45, 0x53, 0x54, 0x00, 0x00] };

pub const CLSID_CUIAUTOMATION: GUID = GUID { d1: 0xFF48DBA4, d2: 0x60EF, d3: 0x4201, d4: [0xAA, 0x87, 0x54, 0x10, 0x3E, 0xEF, 0x59, 0x4E] };

pub const IID_IDISPATCH: GUID = GUID { d1: 0x00020400, d2: 0, d3: 0, d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };

pub const IID_IUIAUTOMATION: GUID = GUID { d1: 0x30CBE57D, d2: 0xD9D0, d3: 0x452A, d4: [0xAB, 0x13, 0x7A, 0xC5, 0xAC, 0x48, 0x25, 0xEE] };

pub const PAGES: [Page; 6] = [Page::Overview, Page::General, Page::Shortcuts, Page::Startup, Page::Mcp, Page::Appearance];

pub const APP_ICON_ID: usize = 1;

pub const IMAGE_ICON: u32 = 1;

pub const LR_SHARED: u32 = 0x0000_8000;

pub const SM_CXICON_APP: i32 = 11;

pub const SM_CYICON_APP: i32 = 12;

pub const SM_CXSMICON_APP: i32 = 49;

pub const SM_CYSMICON_APP: i32 = 50;


// ---- v1.4 模块化与备注垂直扩展新增常量 ----
pub const WM_GETMINMAXINFO: u32 = 0x0024;
pub const WM_NCCALCSIZE: u32 = 0x0083;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_EXITSIZEMOVE: u32 = 0x0232;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_NCLBUTTONDOWN: u32 = 0x00A1;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MOUSEACTIVATE: u32 = 0x0021;
pub const WM_SETREDRAW: u32 = 0x000B;
pub const WM_SYSCOMMAND: u32 = 0x0112;

pub const HTLEFT: isize = 10;
pub const HTRIGHT: isize = 11;
pub const HTTOP: isize = 12;
pub const HTTOPLEFT: isize = 13;
pub const HTTOPRIGHT: isize = 14;
pub const HTBOTTOM: isize = 15;
pub const HTBOTTOMLEFT: isize = 16;
pub const HTBOTTOMRIGHT: isize = 17;

pub const WS_THICKFRAME: u32 = 0x00040000;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const EM_SETCUEBANNER: u32 = 0x1501;
pub const EM_GETSEL: u32 = 0x00B0;
pub const EM_REPLACESEL: u32 = 0x00C2;

pub const WM_APP_QUICK_TOGGLE: u32 = WM_APP + 40;
pub const WM_APP_PIN_ADD: u32 = WM_APP + 41;
pub const WM_APP_INDEX_DONE: u32 = WM_APP + 42;
pub const WM_APP_PIN_REFRESH: u32 = WM_APP + 43;

pub const HOTKEY_QUICK_ID: i32 = 0x4601;
pub const TRAY_CMD_QUICK: usize = 3;
pub const SC_VALUE_QUICK: &str = "ShortcutQuick";
pub const REG_VALUE_DBL_CTRL: &str = "DoubleCtrlOn";

pub const BTN_ROW_SC_QUICK: u32 = 126;
pub const BTN_COPY_AI_PROMPT: u32 = 900;

// 总览页按钮
pub const BTN_OV_TAB_NOTES: u32 = 901;
pub const BTN_OV_TAB_UNDO: u32 = 902;
pub const BTN_OV_SCAN: u32 = 903;
pub const BTN_OV_EXPORT_JSON: u32 = 904;
pub const BTN_OV_EXPORT_CSV: u32 = 905;
pub const BTN_OV_EXPORT_MD: u32 = 906;
pub const BTN_OV_IMPORT: u32 = 907;
pub const BTN_OV_STALE_FILTER: u32 = 908;
pub const BTN_OV_EDIT_SEL: u32 = 911;
pub const BTN_OV_OPEN_SEL: u32 = 912;
pub const BTN_OV_COPY_SEL: u32 = 913;
pub const BTN_OV_BACKLINKS: u32 = 914;
pub const BTN_OV_SNAP_RESET: u32 = 915;
pub const BTN_OV_UNDO_SEL: u32 = 916;
pub const BTN_OV_UNDO_BATCH: u32 = 917;
pub const BTN_OV_CLEAR_TAG: u32 = 918;
pub const BTN_OV_ROW_BASE: u32 = 2000;
pub const BTN_OV_TAGCHIP_BASE: u32 = 2100;

// 界面与卡片页按钮
pub const BTN_AP_TAB_BASE: u32 = 3100;
pub const BTN_AP_MOD_UP: u32 = 3110;
pub const BTN_AP_MOD_DOWN: u32 = 3111;
pub const BTN_AP_MOD_RESET: u32 = 3112;
pub const BTN_AP_W_MINUS: u32 = 3113;
pub const BTN_AP_W_PLUS: u32 = 3114;
pub const BTN_AP_H_MINUS: u32 = 3115;
pub const BTN_AP_H_PLUS: u32 = 3116;
pub const BTN_AP_WIN_DEFAULT: u32 = 3117;
pub const BTN_AP_WIN_WIDE: u32 = 3118;
pub const BTN_AP_WIN_LARGE: u32 = 3119;
pub const BTN_AP_WIN_COMPACT: u32 = 3139;
pub const BTN_AP_CF_MINUS: u32 = 3120;
pub const BTN_AP_CF_PLUS: u32 = 3121;
pub const BTN_AP_CW_MINUS: u32 = 3122;
pub const BTN_AP_CW_PLUS: u32 = 3123;
pub const BTN_AP_CL_MINUS: u32 = 3124;
pub const BTN_AP_CL_PLUS: u32 = 3125;
pub const BTN_AP_CTHEME: u32 = 3126;
pub const BTN_AP_LANG: u32 = 3127;
pub const BTN_AP_DBLCTRL: u32 = 3128;
pub const BTN_AP_HOVER_PREVIEW: u32 = 3129;
pub const BTN_AP_MODVIS_BASE: u32 = 3140;
pub const BTN_AP_MODROW_BASE: u32 = 3160;

// 编辑小窗增强按钮
pub const BTN_ED_ROLLBACK: u32 = 3001;
pub const BTN_ED_LINK_ADD: u32 = 3002;
pub const BTN_ED_HIST_BASE: u32 = 3010;
pub const BTN_ED_LINK_OPEN_BASE: u32 = 3020;
pub const WM_ACTIVATE: u32 = 0x0006;
