# FolderRemark 迭代基线（首次建立：2026-12-17）

范围：`FolderRemark/src/main.rs`（单文件；v1.3，2026-12-17 已做统一外壳界面重构）。行号为基线时快照，漂移后以函数名为准。

> 2026-12-17 评审整改第一批（按优化清单落地，行为保持既有要求）：
> - P0-1 `decode_ini_bytes` UTF-16BE 改为 `from_be_bytes([c[0], c[1]])`。
> - P0-2/P0-5 `set_folder_note` 重写：写同目录临时文件 `desktop.ini.frtmp` → 设属性 → `std::fs::rename` 原子替换；保留原 desktop.ini 属性（去掉 NORMAL/DIRECTORY 后叠 HIDDEN|SYSTEM）；删除分支清理隐藏/系统/只读属性、检查 `DeleteFileW` 返回值，`desktop.ini` 整个删除时撤掉文件夹只读位；设置属性失败返回 Err。
> - P0-3 悬停提示联动：`sync_explorer_infotip` 在卡片插件激活时把接管前 `ShowInfoTip` 存入 `InfoTipBeforeHint`（旧版污染的 `ExplorerInfoTipOn=0` 按 1 处理并修正为 1），再强制 0；插件关闭/移除后按记录恢复（无记录维持现状，旧污染恢复 1）；`toggle_plugin` 不再写 `ExplorerInfoTipOn=0`；新增 `hint_plugin_present`/`reg_dword_delete`。
> - P0-4 去掉全局 `STATE_PTR`/`AtomicPtr`：State 指针挂到主窗口与 EDIT 的 `GWLP_USERDATA`；新增 `WM_APP_DESTROY=WM_APP+4` 与 `request_destroy()`，保存/删除关闭、取消按钮、编辑小窗关闭、托盘退出全部改为 PostMessage 延后销毁，`wnd_proc` 在取 `&mut State` 前处理该消息，消除同步 DestroyWindow 重入 UB。
> - P0-6 去掉 `handle_window_shortcut` 两处 `|| vk == 27` 硬编码（录制态 Esc 取消保留）。
> - P0-7 插件可移除：数据层 `plugin_remove(name)`（On 先 `--quit`，再 `RegDeleteTreeW`），UI 插件行右侧加「移除」按钮（`BTN_PLUGIN_REMOVE_BASE=500`，Danger 小按钮，`switch_block_left` 统一布局/绘制留位），`remove_plugin_at` 二次确认（`confirm_yes`）并刷新列表/提示/悬停状态；移除 ExplorerNoteHint 时重算 hint_plugin/explorer_on 并 sync。
> - P0-8/P1-9 EN_CHANGE 字数统计与初始 note_len 改用 `sanitize_note` 后计数；编辑框 `EM_SETLIMITTEXT` 设为 `MAX_NOTE_CHARS*8`（`EDIT_RAW_LIMIT_CHARS`）。
> - P0-9/P0-10 `ctx_pkg_pfn` 优先读已保存 `CtxMenuPfn`、枚举版拆为 `ctx_pkg_pfn_enum` 供 promote 用；安装脚本末尾校验 `Get-AppxPackage`；卸载脚本按证书指纹从 LocalMachine Root/TrustedPeople 删除本程序证书（`PS_CTX_REMOVE_CERT`），离线 `install/uninstall_context_menu.cmd` 同步更新（安装写主菜单偏好）。
> - P1-5 `APP_VERSION="1.3"`、`FOOTER_TEXT`（说明 UAC 例外）集中；`print_help`/`--version`/MCP `serverInfo.version` 统一；帮助补 `--startup/--ctx-*/--version` 说明。
> - P2-4 `WM_SYSKEYDOWN` 未命中快捷键时交回 DefWindowProc / EDIT 默认过程，恢复 Alt+F4；剪贴板打开最多重试 4 次×30ms；`msgbox_err_owner` 让保存/删除错误框以主窗为 owner。
> - P1-7 新增 `src/tests.rs` + `test.cmd`：`#![cfg_attr(not(test), windows_subsystem = "windows")]`，11 个测试（UTF-16 LE/BE 解码、编码往返、InfoTip 合并/删除/新建、sanitize、快捷键 parse/format/valid、normalize/json_escape、set_folder_note 属性保留+原子覆盖+删除清只读、保留他键、非法目录）全部通过；已实测主界面/启动页/编辑小窗快捷键与延后销毁/提示恢复/移除插件 UI 正常。

> 2026-12-17 追加④：现代菜单默认放到一级主菜单：26H2 的 设置→个性化→上下文菜单→应用扩展 偏好存于 `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\ContextMenu\Preferences\extensions\<PFN>\Enabled`。FolderRemark 新增 `ctx_pkg_pfn()`（从 AppModel Packages 子键 `FolderRemark.ContextMenu_<ver>_x64__<pub>` 推 `FolderRemark.ContextMenu_<pub>`）、`ctx_pref_available`、`ctx_pref_path`、`ctx_promote_main_menu`（Enabled=1 + 记 `CtxMenuPfn`）、`ctx_pref_ensure_main`（仅偏好缺失时补 1，尊重用户改动）、`ctx_pref_clear`（删偏好键+CtxMenuPfn）；调用点：Config 启动已装扩展时 ensure、`on_menu_done` 安装成功 promote、卸载成功 clear。实测手工写 Enabled=1 后右键主菜单直接出现「备注」。ExplorerNoteHint.py：重写卡片绘制为 2 倍超采样背景/圆角描边（CreateCompatibleBitmap/StretchBlt HALFTONE）+ 原生分辨率 ClearType 文字；Win11 用 DwmSetWindowAttribute(33,DWMWCP_ROUND) 替代 SetWindowRgn 消除圆角锯齿，失败回退 region；DPI 改为 Per-Monitor v2（SetProcessDpiAwarenessContext(-4)/shcore fallback）并按资源管理器窗口 `GetDpiForWindow` 动态更新 SCALE。已重拍 preview_explorer_hint.png（平滑圆角+清晰文字）。另：本机 ConsentPromptBehaviorAdmin=0，提权不弹 UAC 框直接生效；自动化会话内 ShellExecuteEx(runas) 被安全策略直接取消（状态提示「已取消：未获得管理员权限」），故开关关闭的端到端点击未能在自动化中完成。

> 2026-12-17 追加③（现代右键菜单并入设置开关）：常规页 `BTN_ROW_MENU` 改为「右键菜单显示『备注』」唯一开关，默认如实反映系统（Win11 且 `ctx_files_ready` 时看 `ctx_pkg_installed()` 应用扩展是否注册，否则看传统注册表键 `menu_installed()`，由 `menu_on_actual(exe_dir)` 统一）；去掉启动自动补装传统菜单；`toggle_menu` → `start_menu_change(st, install)`：现代可用时后台线程 `run_elevated_self(exe, "--ctx-install"/"--ctx-uninstall")`（`ShellExecuteExW runas` + `SEE_MASK_NOCLOSEPROCESS|NOASYNC|FLAG_NO_UI`，等待退出码）→ `PostMessage(WM_APP_MENU_DONE)` → `on_menu_done` 更新 `menu_on`/状态（成功安装后清掉传统键避免重复；取消 1223/5 保持原状）；不可用时直接写/删传统键（无需 UAC）。提权实例由 main 分派 `--ctx-install` / `--ctx-uninstall` → `ctx_install_run`/`ctx_uninstall_run`（隐藏 PowerShell：证书加入 LocalMachine Root+TrustedPeople + `Add-AppxPackage -ExternalLocation <exe_dir>` / `Remove-AppxPackage`；失败返回非 0）。新增 `State.menu_busy`、`WM_APP_MENU_DONE = WM_APP+3`、`ctx_pkg_installed`/`windows_build`/`modern_menu_supported`/`ctx_files_ready`/`menu_on_actual`、`SHELLEXECUTEINFOW`(112B 断言)、`WaitForSingleObject`/`GetExitCodeProcess`/`ShellExecuteExW`。UI：`draw_switch_row` 参考图样式（状态圆点徽标：绿已开启/灰未开启/蓝处理中 + 「开/关」+ 蓝色滑块）。启动时若 Win11 组件齐全但未装扩展，自动清掉旧版遗留传统键。实测：状态读取、回退模式开关切换（开→传统菜单/关→移除）、取消/失败提示路径、非管理员 `--ctx-install` 返回 1、`--ctx-uninstall` 返回 0；UAC 同意后的实际注册需用户点击开关验证。

> 2026-12-17 追加②：Windows 11/26H2 现代右键菜单：新增 `FolderRemark/ctx/src/lib.rs` 编译 `FolderRemarkContext.dll`（raw COM：IClassFactory + IExplorerCommand，CLSID 5B2E7C1A-3F4D-4E8B-9C2A-7D61E0F4A9B3，GetTitle「备注」，Invoke 取 IShellItemArray→IShellItem::GetDisplayName(SIGDN_FILESYSPATH)→ShellExecuteW 启动同目录 FolderRemark.exe）；稀疏包 `ContextMenu.msix`（AppxManifest.xml: uap10:AllowExternalContent + Application Executable=FolderRemark.exe + desktop4 windows.fileExplorerContextMenus（Directory、Directory\Background）+ com SurrogateServer Path=FolderRemarkContext.dll；Identity FolderRemark.ContextMenu Publisher CN=FolderRemark），自签名证书 CN=FolderRemark 存于当前用户 My；`install_context_menu.cmd` 需管理员（导入 LocalMachine Root/TrustedPeople + Add-AppxPackage -ExternalLocation D://Tools//FolderRemark）。DLL COM 方法已用 ctypes 实测（GetTitle/GetIcon/GetToolTip/GetState/Invoke mock 均正常）；msix 已签名但本环境无管理员，尚未安装到系统。

> 2026-12-17 追加：新增插件 `D://Tools//ExplorerNoteHint//ExplorerNoteHint.py`（资源管理器文件列表 + 侧边栏悬停备注卡片，复用 ArkeNoteHint 卡片窗口；UIA ListItem/TreeItem + Shell COM 当前目录 + 盘符/已知文件夹/快速访问 JumpList 路径映射；读 `HoverDelayMs`）。FolderRemark：`sync_explorer_infotip` 在 `hint_plugin_on()` 时强制关闭原生 `ShowInfoTip`；常规页新增 `BTN_ROW_HOVERDELAY`（`RowCtl::Stepper`，`BTN_HOVER_MINUS/PLUS`，`hit()` 逆序命中、`adjust_hover_delay`，`HoverDelayMs` 默认 100，范围 40–1000 步长 20）；`BTN_ROW_EXPLORER` 在 `hint_plugin` 存在时开关 ExplorerNoteHint 插件并同步 `explorer_on`；`toggle_plugin` 对 ExplorerNoteHint 联动；右键菜单新增 `Directory\Background\shell\FolderRemark`（`%V`）且主界面启动自动补装（`menu_installed` 检查两个键）。

> 2026-12-17 修复：WM_PAINT 改为内存位图双缓冲（State.back_dc/back_bmp/back_old，BitBlt SRCCOPY，销毁时释放）消除悬停/切页闪烁；主界面启动统一在 run_gui(Config) 里调用 `plugin_start_enabled()`（`--startup` 分支不再单独调用，避免重复拉起）。

> 2026-12-17 二次界面改版（同版本号）：右键备注改为独立精简小窗（`Mode::Editor`，逻辑 440×260，`draw_editor_compact`，无侧栏/设置）；主界面侧栏变为 常规/快捷键/启动与扩展/AI 访问；新增快捷键段（`ScKey`/`ScSlot`/`load_shortcut`/`save_shortcut`/`shortcut_valid`，`handle_record_key`、`handle_window_shortcut`，注册表 `ShortcutSave/ShortcutCancel/ShortcutDelete`）；去掉系统标题栏（`WS_POPUP`、自绘 `BtnKind::Chrome` 最小化/关闭、`WM_NCHITTEST` 拖动带 `hit_test_drag`、DWM 圆角）；托盘（`NOTIFYICONDATAW`/`tray_add/tray_remove/tray_popup_menu`、`WM_APP_SHOW`/`WM_TRAY`、`TaskbarCreated` 重建、主界面单实例互斥 `Local\\FolderRemarkMainInstance`、关闭隐藏到托盘、`--startup` 隐藏常驻）。

> 2026-12-17 界面重构后的关键变化：编辑/设置合并为同一窗口（`Page::{Editor,General,Startup,Mcp}` + `Page` 侧栏导航 `BTN_NAV_BASE`），窗口尺寸固定且按屏幕工作区自动算（`initial_window_size`，`config_logical_height`/`fit_config_height` 已删除），`State::layout` 成为唯一几何来源（`editor_card`/`editor_edit` 存于 State，EDIT 子窗口在 `run_gui` 按 `st.editor_edit` 创建），切页走 `switch_page`（显示/隐藏 EDIT、清 hover/pressed、重建布局），新增常规页开关 `BTN_ROW_CLOSESAVE`（`CloseAfterSave`）。
邻接组件：`D:\Tools\ArkeNoteHint`（Python，读取 desktop.ini，仅通过文件格式耦合，不共享代码）。本基线只覆盖 Rust 侧。

---

## A. 结构地图

### A1. 文件内分区（一个 section = 一个逻辑模块）

| 段 | 行区间 | 职责 | 层 |
|---|---|---|---|
| FFI 声明 | 27–148 | kernel32 / user32 / gdi32 / shell32 / advapi32 的 `raw-dylib` 外部函数 | 平台 |
| Win32 结构体 | 150–168 | POINT / RECT / MSG / PAINTSTRUCT / WNDCLASSEXW / TRACKMOUSEEVENT | 平台 |
| 常量 | 170–291 | 消息、窗口样式、文件属性、颜色 `C_*`、按钮 ID `BTN_*`、`MAX_NOTE_CHARS`、`STATE_PTR` | 配置/主题 |
| 小工具 | 293–328 | `wide` / `attach_console` / `console_out` / `msgbox_err` | 平台 |
| **数据层：desktop.ini** | 330–557 | `decode_ini_bytes` `encode_ini` `ini_path` `read_ini` `key_of` `section_bounds` `parse_note` `update_infotip` `notify_shell` `sanitize_note` `dir_is_valid` `set_folder_note` `delete_folder_note` `get_folder_note` | 数据 |
| **设置存储：注册表/PATH/自启** | 559–793 | 菜单：`menu_subkey` `menu_installed` `reg_set_str` `install_menu` `uninstall_menu`；PATH：`normalize_entry` `get_user_path` `set_user_path` `path_has_dir` `path_add_dir` `path_remove_dir`；Run：`RUN_SUBKEY` `reg_run_get/set/delete` `arke_note_setup` | 数据 |
| **资源管理器悬停备注（内置）** | 795–865 | `EXPLORER_ADV_SUBKEY` `SETTINGS_SUBKEY` `REG_VALUE_EXPLORER_NOTE` `REG_VALUE_SHOW_INFOTIP`、`reg_dword_get/set`、`explorer_note_on`、`explorer_infotip_enabled`、`sync_explorer_infotip`（自身开关缺省=开；on 保证 `ShowInfoTip=1`，off 写 0） | 设置存储 |
| **插件（引用导入，随 FolderRemark 自启）** | 870–1188 | `PLUGINS_SUBKEY_ROOT`、`Plugin`、`plugin_subkey`、`find_pythonw`、`reg_sz_get/set`、`plugin_entry_path`、`plugin_add`、`plugin_list`、`plugin_program`、`plugin_spawn`、`plugin_quit`（`--quit`）、`plugin_start_enabled`、`plugin_migrate_legacy`、`config_logical_height`、`pick_plugin_file`（`GetOpenFileNameW`）、`pick_plugin_folder`（`SHBrowseForFolderW`）；注册表 `HKCU\Software\FolderRemark\Plugins\<名>` 的 `Path` / `On`，状态由 `On` 决定，**不再写插件专属 Run 值**；`--startup` 拉起 `On=1` 插件 | 设置存储 + 动作 |
| 绘制基础 | 795–896 | `make_font` `text_in` `fill_rect_color` `round_box` `line` `round_box_ring` `draw_note_tile` `draw_folder_icon` | UI 组件 |
| 状态与布局 | — | `Mode` `Page` `PAGES` `page_from_code` `page_label` `BtnKind`（含 `Nav`）`Btn` `State` `State::px` `State::layout` `State::hit` | UI 状态 + 布局（layout 为唯一几何来源） |
| 视图 | — | `RowIcon` `icon_line` `icon_rect` `draw_nav_icon` `draw_row_icon` `draw_switch` `row_meta` `draw_editor_page` `draw_startup_page` `draw_mcp_page` `draw_ui` | UI 视图 + 文案 |
| 剪贴板 / MCP 配置生成 | 1170–1223 | `copy_text_clipboard` `json_escape` `mcp_config_json` | 业务辅助 |
| **MCP 服务器** | 1225–1734 | `JVal` `JParser` `MCP_TOOLS_JSON` `minify_json` `mcp_text_result` `mcp_path_arg` `mcp_note_arg` `mcp_call_tool` `run_mcp` | 接口层（stdio JSON-RPC） |
| **动作层** | 1736–1908 | `get_edit_text` `do_save` `do_delete` `toggle_menu` `toggle_path` `toggle_autostart` `toggle_arke_autostart` `on_button` | 业务/应用服务（直接改 State 并写 status） |
| 窗口过程 | 1910–2094 | `wnd_proc`（鼠标/键盘/EN_CHANGE→字数） `edit_proc`（子类化 EDIT：占位提示、Ctrl+Enter 保存） | UI 事件 |
| GUI 启动 | 2096–2228 | `current_exe` `run_gui`（DPI、注册窗口类、算窗口尺寸、建 State 与控件、消息循环） | 组装根 |
| CLI | 2230–2377 | `print_help` `cli_set` `expand_path_arg` `main`（参数分派、`--mcp`/`--startup`/`--set`/`--view`/`--delete`/`--install`/`--uninstall`） | 接口层 |

### A2. 依赖方向（实际调用）

```
main ──► run_gui ──► State / layout / draw_ui / wnd_proc / edit_proc
  │          │            └──► on_button ──► do_save / do_delete / toggle_*
  │          │                                        │
  │          └──► 设置存储（初始化读状态） ◄───────────┘
  ├──► run_mcp ──► mcp_call_tool ──► 数据层
  ├──► cli_set / --view / --delete ──► 数据层
  └──► 设置存储（--install / --uninstall / --startup）
数据层（desktop.ini） ↔ 设置存储（注册表） ：互不调用
数据层、设置存储 ──► 平台 FFI（单向）
```
无循环依赖；数据层是纯函数集合 + 文件/注册表调用，不知道 UI 存在。唯一向下的反向知识：数据层 `set_folder_note` 的 `Result<_, String>` 错误文案会被 UI 直接弹出。

### A3. 已存在的扩展点（可挂靠的缝）

- **按钮**：`BTN_*` 常量 + `Btn { id, label, kind, visible }` + `on_button` 的 `match id`。新增按钮 = 常量 + layout push + on_button 分支（但 Row 的文案/勾选态在 `draw_ui` 里另写 match）。
- **MCP 工具**：`MCP_TOOLS_JSON`（工具 schema 数组）+ `mcp_call_tool` 的 `match name`。新增工具 = 两处，参数校验有 `mcp_path_arg` / `mcp_note_arg` 可复用。
- **CLI 子命令**：`main` 的 `match args[0]`。
- **存储后端**：`set_folder_note` / `delete_folder_note` / `get_folder_note` 三个函数是全项目唯一的读写入口（MCP、CLI、GUI、ArkeNoteHint 都经由文件格式），替换/新增存储后端就在这一层换实现。
- **INI 纯逻辑**：`update_infotip(content, note) -> Option<String>` 无 IO，可独立测试。
- **伴侣检测**：`arke_note_setup(exe_dir) -> (Option<String>, bool)`，`arke_cmd.is_some()` 决定 ArkeNoteHint 行是否出现。

---

## B. 改动地图

### B1. 加 / 改功能

| 典型需求 | 涉及模块与接口 | 必须同步的位置 |
|---|---|---|
| 配置页新增一个开关项 | 常量 → `State` → `run_gui` 初始化 → `State::layout` 对应页分支 push 卡片行 → `row_meta` 文案表 → `toggle_x` → `on_button` | ①`BTN_ROW_X` 常量 ②`State` 字段 ③`run_gui` 的 `State` 初始化 ④`State::layout`（常规页列表 / 启动页 / AI 页）push `BtnKind::Row` ⑤`row_meta` 返回 `(checked,title,desc,RowIcon)` ⑥`toggle_x(st)` 函数 ⑦`on_button` 分支 ⑧按需在 `RowIcon` + `draw_row_icon` 加图标。窗口尺寸固定，不再需要改高度公式。现有样例：`BTN_ROW_EXPLORER`（常规页第 1 行）、`BTN_ROW_CLOSESAVE`（常规页第 4 行，`CloseAfterSave`，默认开）；动态行插件 `BTN_PLUGIN_BASE + 索引`（仅启动与扩展页生成，超出可显示行数自动不生成并置 `plugins_shown`） |
| 编辑器加一个按钮/快捷键 | `State::layout` Editor 分支、`draw_ui` Editor 头、`on_button`/`edit_proc`、`wnd_proc` WM_KEYDOWN | 按钮宽常量在 layout 内（983–986）；快捷键 Ctrl+Enter 在 `edit_proc`（2069–2080）与提示文案（1063）两处 |
| MCP 新增/修改工具 | `MCP_TOOLS_JSON`（1443）、`mcp_call_tool` match、参数助手 `mcp_path_arg`/`mcp_note_arg` | 工具描述是中文长串；`mcp_call_tool` 返回文本；参数名与 schema 手写保持一致（无编译期校验）；注意 `tools/list` 输出前经 `minify_json` |
| 新增 CLI 子命令 | `main` match（2291–2375）、`print_help`（2231–2244）、`expand_path_arg`、`console_out` | 帮助文本与 `--version` 各自硬编码版本号 |
| 新设置项持久化 | 设置存储段：仿 `reg_run_get/set/delete` 或 `get_user_path/set_user_path` | 新增注册表子键/值名常量；`reg_set_str` 可复用 |
| 开机自启 / 插件 | `toggle_autostart`（FolderRemark 自身 Run） / 插件段 `plugin_*` / `main` 的 `--startup`（补菜单 + 校正悬停 + 迁移 + 拉起 On=1 插件） | 插件开机自启跟随 FolderRemark 自启，不写独立 Run 值；`ArkeNoteHint` 特例代码（`arke_note_setup` / `toggle_arke_autostart` / `BTN_ROW_ARKENOTE`）已删除，仅留 `plugin_migrate_legacy` 做旧 Run 值迁移 |
| 界面明暗/尺寸主题 | `C_*` 常量、`State::px`、`scale` | 见 B3 |

**影响面隐式依赖（改功能前必查）**：
- `State::cw/ch/scale` 决定全部绝对坐标；任何宽度变化都要回看 `layout`（`m=px(28)`、Editor `m=px(32)` 两套边距）、`draw_ui` 的所有 `px(...)`、`run_gui` 的 EDIT 子窗口位置（2182–2186）。
- `st.buttons` 的索引即 `hover` / `pressed` 的存储值；`layout()` 重建 buttons 后旧索引失效——目前只在 `run_gui` 调一次，若运行中改布局需同时清空 `hover/pressed`。
- `BTN_ROW_*` 行会因 `arke_cmd` 有无而改变 `buttons` 内容（970–973），`draw_ui` Row 的 `_ =>` 兜底分支（1127）实际把 `BTN_ROW_PATH` 吃掉——新增 Row 必须写显式分支，否则会错显 PATH 文案。
- 窗口标题、页脚版本号 `v1.3`（1165）、`print_help`（2232）、`--version`（2298）三处独立，发版必须三处一起改。
- MCP 配置文本 `mcp_config_json` 依赖 `exe` 路径（带 `\` 转义，`json_escape` 1201），部署路径变化会影响已复制给 AI 客户端的配置。
- `ArkeNoteHint`（外部 Python）读取同一 `InfoTip`：改 `sanitize_note` 规则（换行→空格、多空白折叠）或上限 512 会同时影响它的显示。

### B2. 加 / 改数据

| 项 | 位置 | 说明 |
|---|---|---|
| 数据模型 | desktop.ini 的 `[.ShellClassInfo]` 下 `InfoTip=<备注>` | 单值、纯文本、上限 `MAX_NOTE_CHARS=512`；`sanitize_note` 把 `\r\n\t` 变空格并折叠空白 |
| 编解码 | `decode_ini_bytes`（331）/ `encode_ini`（358） | 写：UTF-16LE + BOM（FF FE），CRLF；读：UTF-16LE/BE BOM → UTF-8 BOM → UTF-8 → ANSI 回退 |
| 合并写入 | `update_infotip`（417）纯函数 | 保留 desktop.ini 其它键/节；删除备注后空节整节移除，文件空则返回 `None`→删文件 |
| 落盘副作用 | `set_folder_note`（507） | 处理只读属性（先 NORMAL，写后 HIDDEN\|SYSTEM，并给文件夹加 READONLY，否则资源管理器不显示）；`notify_shell` 发 `SHChangeNotify` 刷新本目录与父目录 |
| 设置存储 | 注册表：`HKCU\Software\Classes\Folder\shell\FolderRemark`（菜单）、`HKCU\...\Run` 值 `FolderRemark` / `ArkeNoteHint`、`HKCU\Environment` 的 `Path`（保留原 `ty`） | 全部 HKCU，无需管理员；`RUN_SUBKEY` 常量在 694 |
| 迁移 | 无版本/迁移机制 | 兼容性全靠 `decode_ini_bytes` 的多编码回退；新增字段需自行在 `update_infotip` 里处理旧文件 |
| MCP JSON 协议 | `JVal`（1227）/ `JParser`（1251） | 手写解析器：对象为有序 `Vec<(String,JVal)>`，`as_str/as_i64/as_bool` 等；输出 JSON 手工拼接并靠 `minify_json` 压成单行（MCP 客户端对多行有坑） |
| 上限/校验 | `MAX_NOTE_CHARS`、`dir_is_valid` | 校验在 `set_folder_note`（数据层）与 `do_save`（UI）各做一次 |

### B3. 改外观 / UI

| 要素 | 位置 | 现状 |
|---|---|---|
| 颜色 | `C_*` 常量 246–276，`cref()` 把 RGB→COLORREF(BGR) | **已集中**（这是全项目最规范的一块） |
| 字体 | `run_gui` 2156–2161 `make_font(px, weight, "Microsoft YaHei UI"/"Consolas")` | 字号/字重硬编码在 State 构造里，未成常量；新增字体需在 `State` 加字段 |
| 窗口尺寸 | `initial_window_size(scale)`（`WIN_W/WIN_H=900×600`，按 `SPI_GETWORKAREA` 与 DPI 等比缩小，下限 `WIN_MIN_W/H=760×500`） | 两个入口统一调用，固定不可拉伸；缩放常量集中在常量区 |
| 布局/坐标 | `State::layout` 是唯一几何来源（面板统一 `SIDEBAR_W/CONTENT_PAD_X/PAGE_TOP/CARD_H/CARD_GAP/...` 常量，编辑器卡片/EDIT 子窗口矩形写入 `editor_card`/`editor_edit`）；`draw_ui` 与各 `draw_*_page` 读取 State 中已算好的 `editor_card`/`plugin_top`/`mcp_top`，只按相同常量做内部排版 | 改卡片几何优先改常量与 `layout`；`draw_*_page` 内的相对偏移需同步核对 |
| 组件 | `round_box` / `round_box_ring` / `line` / `draw_note_tile` / `draw_folder_icon` / `draw_switch` / `draw_nav_icon` / `draw_row_icon`；按钮按 `BtnKind::{Primary,Secondary,Danger,Row,Nav}` 绘制 | 卡片行结构（图标块+标题+说明+状态+滑块开关）全局生效；按钮样式为参考图风格（次要=白底描边，危险=白底红描边） |
| 文案 | 标题/副标题/行标题/行描述/按钮名/状态提示/帮助文本 | **未集中**：按钮名在 `layout` 的 `Btn.label`，Row 文案在 `draw_ui` 1123–1128，status 文案在 actions（1779–1902），占位提示 2061，页脚 1165，帮助 2231–2244，MCP 工具描述在 `MCP_TOOLS_JSON` |
| 交互状态 | `hover` / `pressed` / `edit_focused` / `note_len` | `draw_ui` 依据 State 字段着色；鼠标事件在 `wnd_proc` |

---

## C. 约定地图

- **命名**：Win32 FFI 保留原 PascalCase（`CreateWindowExW`）；自写函数/局部变量 `snake_case`；常量全大写（消息类 `WM_*`、自研 `BTN_*` / `C_*` / `MAX_*` / `RUN_SUBKEY`）；类型 `PascalCase`（`State` `Btn` `BtnKind` `Mode` `JVal`）。`#![allow(non_snake_case, clippy::upper_case_acronyms)]` 仅为 FFI 开。
- **目录**：单 crate 单文件 `FolderRemark/src/main.rs`；构建 `FolderRemark/build.cmd`（`rustc --edition 2021 -O -C linker=rust-lld -C target-feature=+crt-static -C opt-level=z -C lto=fat -C panic=abort -C strip=symbols src\main.rs -o FolderRemark.exe`）；**没有 Cargo.toml，没有 `cargo build`**；产物 exe 在项目根与 `D:\Tools\FolderRemark\` 各一份（改完需重新复制部署）。
- **模块边界**：文件内用 `// ---------------- 标题 ----------------` 分段，段序固定：FFI/结构体/常量/工具 → 数据层 → 设置存储 → 绘制 → 状态布局 → 视图 → 业务辅助 → MCP → 动作 → 窗口过程 → 启动 → CLI。跨段调用只能调用下方段的函数或常量；颜色只在前半常量区定义。
- **UI 与逻辑分界**：现状是"绘制函数只读 State 不写 State"（`draw_ui`/`draw_*` 是纯渲染），但"动作函数直接改 State 并拼 status 文案"，即逻辑层知道 UI 字段。新代码保持：数据写入只走 `set_folder_note`/`delete_folder_note`/设置存储函数；UI 函数不直接碰注册表或文件。
- **新增功能标准套路（现状最低成本路径）**：
  1. 若是新设置项：常量 → State 字段 → layout push → draw_ui Row match → toggle 函数 → on_button → run_gui 初始化 →（行数变则 logical_h）。
  2. 若是新数据操作：先在数据层加函数（返回 `Result<(), String>`），再决定暴露给 CLI / MCP / GUI。
  3. 若暴露给 MCP：`MCP_TOOLS_JSON` + `mcp_call_tool`。
  4. 若暴露给 CLI：`main` match + `print_help`。
  5. 构建用 `build.cmd`；无自动化测试套件，回归靠手工清单（见下）。
- **回归检查点（每次改动后至少过一遍）**：`build.cmd` 编译通过 → 无参数启动（4 个导航项，默认常规页，自绘右上角最小化/关闭，无系统标题栏）：点关闭隐藏到托盘进程仍在、再次运行 exe 唤出已有窗口、托盘左键消息 `WM_TRAY` 唤出 → 快捷键页录制（纯字母被拒、Esc 取消录制不关窗、冲突被拒、保存写注册表、恢复默认）→ 右键小窗（逻辑 440×260，默认快捷键保存/取消/删除生效，关闭即销毁）→ 自启动 `--startup`（隐藏常驻托盘，重复触发静默退出）：四行开关点击切换、状态文字与滑块一致 → 启动与扩展页插件行点击启停、导入按钮弹窗 → AI 访问页复制配置 → 右键/命令带文件夹启动（4 个导航项、默认编辑备注页）：保存/删除/Ctrl+Enter/Esc/字数、占位提示、切到其他页再切回文本框内容与焦点仍在 → 关闭「保存备注后关闭窗口」后保存/删除停留在编辑页并提示、删空输入框 → `FolderRemark --view`、`--set`（空串删除）、`--delete` 读回一致 → `--mcp` 握手（initialize → tools/list → 任一工具调用）→ 重新打开确认开关状态从注册表实时读取。
- **当前规范偏差声明**：规范第 7 条"错误用 thiserror 枚举"与本项目零第三方依赖（`build.cmd` 明确 no crates）冲突；第 7 条"可见性 pub(crate) 优先"在单文件内无意义（全 private）。是否破例待确认（见 E）。

---

## D. 阻碍频繁迭代的结构问题（按影响排序）

1. **`State` 上帝对象 + 单文件全平面**（State 910–948，2377 行）。一个 struct 同时装 HWND/字体/画刷/尺寸（UI）、folder/exe/exe_dir（业务）、menu_on/path_on/autostart_on/arke_on（领域状态）、mcp_config、status 文案。改任何一处外观或功能都要读同一份 struct 和同一段文件；编译器无法在发生越层引用时报警。这是迭代成本的最大来源。
2. **配置页布局有三份独立副本且靠魔法数字对齐**：`run_gui` 的窗口高度公式（`rows*64 + 间距 + 234 + 28 + 36 + 8 + 18 + 6`，2131–2135）、`State::layout` 的按钮矩形（955–979）、`draw_ui` 的绘制矩形（1069–1109），外加 `run_gui` 里 EDIT 控件的第四/五份坐标（2182–2186）。新增一行或改行高 → 至少 4 处手工同步，漏一处就重叠/错位/点不到。这是"改外观最容易翻车"的点。
3. **每个设置开关是 7–8 处模板化改动**（见 B1），无表驱动（`const SETTINGS: &[SettingDef]` 之类），也没用 `macro_rules!` 收敛。每次"加个开关"都是机械复制，且 `draw_ui` Row 的 `_ =>` 兜底分支有静默错文案的坑。
4. **文案、尺寸、字号、版本号未集中**：颜色集中了，但所有中文文案散在 layout/draw_ui/actions/print_help/MCP_TOOLS_JSON；版本号 `1.3` 在 3 处；字号在 `run_gui` 构造 State 处。改文案/发版需多点 grep。
5. **错误统一为 `String`，无错误枚举**（数据层、设置存储全部 `Result<_, String>`，MCP 再二次 `Result<String, String>`）。调用方无法区分"路径无效 / 超长 / 写文件失败 / 注册表失败"做不同提示或重试，只能比较字符串；错误文案同时承担日志与用户提示。
6. **无 trait/策略抽象，易变点未隔离**：存储、设置持久化、MCP 工具分发、UI 组件都是具体函数/过程式代码，"新增只加 impl"目前做不到；MCP 工具 schema 与分发是两份手写数据，参数名无编译期校验。
7. **全局 `STATE_PTR: AtomicPtr<State>` + `&mut *sp` 取别名**（291、1912–1916、2042–2046）。`wnd_proc` 通过 `on_button → do_save → DestroyWindow` 在持有 `&mut State` 期间触发重入/销毁，`edit_proc` 也会在回调内再取一次 `&mut State`；属于潜在 UB 面，也是后续加事件回调时容易踩的坑。

---

## E. 待确认（与现有约束冲突，未做任何改动）

1. **thiserror**：项目卖点是零第三方依赖、单条 `rustc` 命令构建。`thiserror` 需要 `syn/quote/proc-macro2` 且必须走 Cargo。选项：
   - A. 保留零依赖，手写 `enum FolderRemarkError` + `impl Display/Error`（得到枚举的好处，不合 thiserror 字面要求）；
   - B. 新建 `Cargo.toml`，`cargo build` 作为兜底，引入 `thiserror`（同时满足"cargo build 兜底"和第 7 条）；
   - C. 暂维持现状 `String`，仅新代码用枚举。
2. **分层落地方式**：维持单文件按段分区（改动最小，本次基线即按此描述）还是拆 `mod storage; mod settings; mod ui; mod mcp; mod cli;` 多文件（符合"单一职责/名称即职责"，属一次专项重构）。
3. **基线维护**：以后每次结构性改动是否由我顺手更新本文件的对应表（只改相关行）。
