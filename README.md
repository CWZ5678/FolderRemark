# FolderRemark

给 Windows 文件夹写备注的轻量工具 —— 备注保存在文件夹自带的 `desktop.ini`（`InfoTip`）里，随文件夹移动/复制保留，资源管理器鼠标悬停即可看到。

**纯 Rust + Win32 / GDI+，零第三方 crate**，只做备注这一件小事，不替代文件管理器，绝不移动、重命名或删除你的文件/文件夹。

![Release](https://img.shields.io/github/v/release/CWZ5678/FolderRemark?label=release)
![License](https://img.shields.io/badge/license-MIT-blue)
![Rust](https://img.shields.io/badge/Rust-zero%20crates-orange)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-lightgrey)

| 浅色总览 | 深色总览 |
| --- | --- |
| ![浅色总览](docs/screenshots/overview-light.png) | ![深色总览](docs/screenshots/overview-dark.png) |

| 紧凑编辑小窗（浅色 420×272） | 紧凑编辑小窗（深色） |
| --- | --- |
| ![浅色编辑小窗](docs/screenshots/editor-light.png) | ![深色编辑小窗](docs/screenshots/editor-dark.png) |

更多实拍见 [`docs/screenshots/`](docs/screenshots/)。

## 功能特性

- **原生备注写入**：只读写 `desktop.ini` 的 `InfoTip`（UTF-16，无损保留同文件其他键值），资源管理器「备注 / Comments」列与悬停提示原生可读；单条最长 512 字，自动清理换行与非法控制字符。
- **备注总览与索引**：全盘/常用目录备注总览、实时搜索、`#标签` 筛选、`@路径` 双向关联与反链（Backlinks）、文件/备注过时提醒、备注统计。
- **撤销中心**：保存、删除、批量修改均记录批次，支持按批次或按路径回滚（含 MCP 写入的变更）。
- **快捷入口**：
  - 资源管理器悬停备注卡片：一键复制备注、钉住为置顶小卡、鼠标移入卡片不消失。
  - 全局快捷备注搜索浮窗：默认 `Alt+Q` 或双击 `Ctrl`（双击 Ctrl 默认开启，可关闭；热键可自定义）。
  - 紧凑备注编辑小窗：默认 420×272（最小 384×240），原生边框自由拖拽缩放，删除二次确认与撤销恢复。
- **柔和现代界面**：参考 Fluent 2 中性填充与 Linear 低饱和靛蓝（`#5E6AD2`）的暖纸色 / 暖石墨配色，圆角纯 GDI+ 抗锯齿绘制；左下角深色模式开关（220ms 平滑过渡）；中文 / English 一键切换；主窗口（最小 760×500）与模块显隐、排序均可自定义。
- **右键菜单**：支持 Windows 传统右键菜单（HKCU 注册表，免管理员）与 Windows 11 现代右键主菜单（稀疏包 `ContextMenu.msix` 扩展，可在设置中开关）。
- **备份与恢复**：支持备注备份导出 / 导入（带原子写入与导入前自动保护），支持备注编码自动兼容。
- **AI 与扩展**：
  - 内置 **MCP stdio 服务器**（`FolderRemark.exe --mcp`），提供 11 个备注专用工具，界面内一键复制 AI 客户端配置与提示词。
  - 插件机制（导入外部 `.py` / `.exe` 插件，由用户在设置中显式开启），附带纯 Rust 示例插件 `ArkeNoteHint` 与[插件开发约定](插件/插件开发约定.md)。

## 下载与安装

预编译包统一发布在 **GitHub Releases**（源码仓库内不直接存放 `.exe` / `.zip` 编译产物）：

1. 打开 [Releases 页面](https://github.com/CWZ5678/FolderRemark/releases)（当前柔和界面定制版标签：`v1.3-soft-ui`）。
2. 下载并解压 **`FolderRemark.zip`**（也可使用页面上的 Source code 源码包自行编译）。
3. 直接使用：
   - **免安装运行**：双击解压目录中的 `FolderRemark.exe` 即可打开设置主界面，所有功能立即可用。
   - **传统右键菜单（推荐，免管理员）**：在解压目录运行
     - 添加：`FolderRemark.exe --install`
     - 移除：`FolderRemark.exe --uninstall`
     - 也可在软件「常规 / 启动与扩展」页面用开关控制。
   - **Windows 11 现代右键主菜单**：右键管理员身份运行解压目录中的 `install_context_menu.cmd`（首次需信任自带证书并注册稀疏包，会弹一次 UAC）；卸载运行 `uninstall_context_menu.cmd`。也可以在软件设置里开关。
   - **开机自启**：在软件「启动与扩展」页开启，程序以 `--startup` 常驻系统托盘。

> 关于自动更新：软件启动后会读取本仓库 `main` 分支根目录的 `VERSION` 文件与本地版本比较。当前本地与仓库 `VERSION` 均为 `1.3`（`APP_VERSION = "1.3"`），不会触发自动覆盖；预编译定制版通过上方 `v1.3-soft-ui` Release 提供手动下载。

## 常用快捷键与操作

| 场景 | 默认快捷键 / 操作 |
| --- | --- |
| 编辑小窗保存备注 | `Ctrl + Enter` |
| 编辑小窗取消 / 关闭 | `Esc` |
| 编辑小窗删除备注 | `Ctrl + Delete`（需二次确认，可撤销） |
| 全局快捷备注搜索浮窗 | `Alt + Q`（可在「快捷键」页修改） |
| 双击 Ctrl 打开快捷搜索 | 默认开启（「快捷键」页可关） |
| 资源管理器查看备注 | 鼠标悬停文件夹；或在详细信息视图添加「备注」列 |
| 主窗口深色模式 | 左侧栏左下角深色开关（浅米白 ↔ 暖石墨平滑过渡） |
| 主窗口边框缩放 | 鼠标拖拽四边或四角（最小 760×500，尺寸记忆） |

所有快捷键均支持在软件「快捷键」页点击录制自定义（普通按键需配合 Ctrl/Alt，`Esc`、`F1–F12` 可单按；撞键有颜色提示）。

## 命令行用法

在 `FolderRemark.exe` 所在目录执行（也可加入 PATH）：

```powershell
FolderRemark.exe "<文件夹路径>"                  # 打开该文件夹的备注编辑小窗
FolderRemark.exe --set "<文件夹>" "<备注>"      # 写入/更新备注（传 "" 则删除）
FolderRemark.exe --view "<文件夹>"             # 读取并输出备注
FolderRemark.exe --delete "<文件夹>"           # 删除备注
FolderRemark.exe --install                     # 添加传统右键菜单（HKCU，免管理员）
FolderRemark.exe --uninstall                   # 移除传统右键菜单
FolderRemark.exe --startup                     # 自启模式（常驻托盘）
FolderRemark.exe --mcp                         # 以 MCP stdio 服务器运行
FolderRemark.exe --bench                       # 运行内置性能基准（结果写入本地报告）
FolderRemark.exe --version                     # 查看版本
FolderRemark.exe --help                        # 查看帮助
```

## 接入 AI 客户端（MCP）

在支持 MCP 的客户端配置中加入（路径改成你的实际 `FolderRemark.exe` 位置）：

```json
{
  "mcpServers": {
    "folder-remark": {
      "command": "D:\\Tools\\FolderRemark\\FolderRemark.exe",
      "args": ["--mcp"]
    }
  }
}
```

软件内「AI 访问」页有「一键复制配置」与「一键复制提示词」按钮，可直接粘贴使用。

内置 11 个只针对备注的工具：`note_query`、`note_list`、`note_add`、`note_update`、`note_set`、`note_delete`、`folder_inspect`（目录备注体检）、`note_search`（关键词 / `#标签` 搜索）、`note_batch_set`（整批校验后批量写入）、`note_stats`、`note_undo`（撤销回滚）。MCP 只会读写备注，绝不改动用户的文件结构。

## 数据与隐私

- **备注数据**：保存在各文件夹的 `desktop.ini`（`[.ShellClassInfo]` → `InfoTip`）中，完全离线，随文件夹走。
- **应用设置**：保存在当前用户注册表 `HKCU\Software\FolderRemark`（窗口尺寸、深浅色、语言、快捷键、模块显隐、悬停/自启开关等）。
- **不上传备注内容**：除「检查更新」主动读取本仓库 `VERSION` 与 Release 压缩包外，软件不发起任何遥测或数据上传。
- **备注安全**：支持界面内导出 / 导入备份，建议批量清理或换机前先导出备份。

## 从源码编译与测试

- 系统要求：Windows 10 / 11（x64）。
- 工具链：Rust **stable-msvc**（含 `rustc`、`rust-lld`）。**零第三方 crate**，无需 Cargo 下载依赖；图标资源编译器 `rc.exe` 使用 Windows SDK 自带的即可（`build.cmd` 会自动查找，找不到则跳过自定义图标继续编译）。
- 运行单元测试（42 项）：

  ```cmd
  源码\test.cmd
  ```

- 编译主程序（输出 `源码\FolderRemark.exe`）：

  ```cmd
  源码\build.cmd
  ```

- 编译 Win11 现代右键菜单 DLL（输出 `源码\ctx\FolderRemarkContext.dll`）：

  ```cmd
  源码\ctx\build_ctx.cmd
  ```

- 编译示例插件 `ArkeNoteHint.exe`：进入 `插件\ArkeNoteHint\` 运行 `build.cmd`。

## 仓库结构

```text
FolderRemark/
├─ README.md                  # 项目门面：简介、截图、安装、CLI/MCP、编译指南
├─ 说明.md                    # 详细中文使用手册与模块化开发说明
├─ LICENSE                    # MIT 许可证
├─ VERSION                    # 更新检查版本号文件（与软件 APP_VERSION 对应）
├─ .gitignore / .gitattributes
├─ .github/workflows/         # GitHub Actions 自动测试、打包与 Release 工作流
├─ docs/
│  ├─ screenshots/            # 实机干净截图（README 引用）
│  └─ benchmarks.md           # 核心路径性能基准实测与诚实说明
├─ 源码/                      # 主程序纯 Rust 源码（无 Cargo 依赖，rustc 直编）
│  ├─ src/                    # 29 个功能模块 + main.rs + tests.rs
│  │  └─ pages/               # 设置各分页（总览/常规/快捷键/启动与扩展/AI 访问/外观）
│  ├─ ctx/                    # Win11 现代右键菜单 IExplorerCommand DLL（Rust cdylib）
│  ├─ icon.ico / icon.rc      # 应用图标资源
│  ├─ build.cmd / test.cmd    # 构建脚本与测试脚本
└─ 插件/                      # 示例插件 ArkeNoteHint（纯 Rust）与插件开发约定
```

## 模块化开发约定

为控制每次改代码的阅读上下文、方便增改功能，代码已按职责拆成独立模块（`noteindex.rs` 索引、`backup.rs` 备份、`mcp.rs` AI 接口、`theme.rs` 绘制、`hover.rs` 悬停卡、`quickpick.rs` 快捷浮窗、`pinboard.rs` 钉住卡等）。改某个功能通常只需要读对应的 1–2 个 `.rs` 文件。完整模块地图与数据流说明见 [`说明.md`](说明.md)；给 AI 编程助手的精简上手指南见 [`AGENTS.md`](AGENTS.md)。

## 性能基准

核心热路径针对重复扫描、字符串深拷贝和整窗重绘做了缓存与增量优化（快照 `Arc` 共享、索引代次失效、O(1) 目录基准查询、模块位掩码、撤销日志共享指针、WM_PAINT 脏矩形 BitBlt 等）。10,000 条索引规模下多项逻辑从毫秒/十几毫秒降到亚毫秒级，部分项目受 GDI+ 原生光栅化限制提升倍数较小，详见 [`docs/benchmarks.md`](docs/benchmarks.md) 的实测表格与说明。运行 `FolderRemark.exe --bench` 可在本机复测。

## 开源许可

[MIT](LICENSE)。欢迎按需修改、提交 Issue 或 PR。
