# FolderRemark — 文件夹备注（纯 Rust + Win32，零第三方依赖）

给 Windows 文件夹添加备注，备注写入该文件夹的 `desktop.ini`（`[.ShellClassInfo]` 的 `InfoTip`，UTF-16 LE 编码）。
资源管理器鼠标悬停可见，详细信息视图里添加「备注」列后可直接显示、排序；备注随文件夹移动/复制保留。

参考思路：GitHub `x7890/FolderComments`（原版为 C#/WinForms，18 KB）。本实现为独立重写：Rust 1.100 + Win32 API（raw-dylib 直连系统 DLL），
不需要 Windows SDK、不需要任何 crate，静态 CRT，单个 exe 约 270 KB，自绘 UI。

## 下载与安装（Windows 10/11 x64）

- **Releases 发布页**：<https://github.com/CWZ5678/FolderRemark/releases/latest>（仓库页右侧 Releases 也可进入），下载附件 `FolderRemark.zip`。
- **直连下载**：<https://github.com/CWZ5678/FolderRemark/releases/latest/download/FolderRemark.zip>；GitHub 直连慢时可用镜像：<https://hk.gh-proxy.com/https://github.com/CWZ5678/FolderRemark/releases/latest/download/FolderRemark.zip>。
- 软件本体在 Release 附件 `FolderRemark.zip`（约 439 KB）里：含 `FolderRemark.exe`、`FolderRemarkContext.dll`、`ContextMenu.msix`、`ContextMenu/`、`Assets/`（仓库根目录只放源码与文档）。解压到一个目录后直接运行 `FolderRemark.exe`；右键菜单扩展需与 `ContextMenu\`、`FolderRemarkContext.dll` 保持同目录，在设置页第 3 行开启「右键菜单显示「备注」」；悬停备注卡片与自动更新默认开启。

**v1.1（2026-12-17）**：右键菜单改名为「**备注(&X)**」；备注编辑窗口 UI 重做（圆角卡片输入区、焦点高亮描边、占位提示、实时字数统计、重量感更轻的按钮）。

**v1.2（2026-12-17）**：新增 **MCP 连接器**（`FolderRemark.exe --mcp`，stdio JSON-RPC 2.0）——AI 客户端可直接增删改查文件夹备注；设置窗口新增「MCP 连接器」卡片，按程序当前位置自动生成配置代码，点「复制配置」即可粘贴接入。

**v1.3（2026-12-17）**：**插件与开机自启**——设置窗口「开机自动启动 FolderRemark」开关写入/删除 `HKCU\...\Run`；新增「插件」区：从文件夹或单个文件导入插件（第一个插件为 ArkeNoteHint），导入后在插件列表里勾选/取消即可开启/关闭；开启的插件随 FolderRemark 的 `--startup` 一起拉起，关闭则立即退出，插件不再单独写开机自启项。

**界面重构（2026-12-17，未改版本号）**：编辑窗口与设置窗口合并为同一外壳（左侧导航 + 右侧卡片页），窗口尺寸按屏幕工作区与 DPI 自动计算并固定（主界面默认逻辑 900×600，放不下时等比缩小，下限 760×500），不可拉伸。

**精简小窗 + 快捷键 + 无边框 + 托盘（2026-12-17，未改版本号）**：
- 右键备注独立为精简小窗（逻辑 440×260）：只有标题、路径、小输入框（约 3–4 行）、字数统计与「删除备注 / 取消 / 保存」，不再包含设置页；设置全部收进主界面。主界面与小窗的绘制已改为双缓冲（整窗先画到内存位图再一次性贴出），悬停/切页重绘不再闪烁。
- 主界面侧栏为「常规 / 快捷键 / 启动与扩展 / AI 访问」；新增「快捷键」页可录制修改「保存备注 / 取消关闭 / 删除备注」三个快捷键（默认 `Ctrl+Enter` / `Esc` / `Ctrl+Delete`），支持一键恢复默认。
- 去掉系统标题栏：主界面与小窗都改为无边框圆角窗口，右上角最小化/关闭自绘融入界面，顶部拖动带可拖动窗口（Win11 圆角，Win10 自动忽略）。
- 托盘常驻：主界面带托盘图标（左键打开主界面，右键菜单「打开主界面 / 退出」）；点主界面关闭 = 隐藏到托盘继续运行；`--startup` 开机自启后不退出，直接常驻托盘等待点击；主界面单实例，再次运行 exe 只会唤出已有窗口。

**资源管理器悬停卡片（已内置）+ 悬停延迟可调 + 右键菜单 + 全自动更新（2026-12-18，v1.3）**：
- **内置悬停备注卡片**（不再依赖外部 Python 插件）：在 Windows 资源管理器（文件列表 **与左侧导航栏/侧边栏**）悬停带备注的文件夹时，光标旁弹出置顶圆角卡片，**只显示备注正文**（无前缀），鼠标移开立即消失；鼠标穿透、不抢焦点。主程序在后台线程直接调用 UIA / Shell COM 实现，无需 Python 环境。
- 识别速度：默认悬停 **100 ms** 即弹出（可在主界面「常规 → 悬停识别延迟」用 `- / +` 以 20 ms 步进在 40–1000 ms 间调整，存 `HoverDelayMs`，内置线程实时读取）；UIA 查询按光标移动节流 18 ms，路径/备注/映射均有缓存。
- 原生提示处理：内置悬停卡片开启时强制关闭系统 `ShowInfoTip`（只显示备注卡片，不再弹系统悬停提示）；常规页第一行「资源管理器悬停显示备注（备注卡片）」是开关；关闭后系统原生悬停提示恢复为接管前状态。
- 右键菜单内置：除文件夹项「备注(&X)」外，新增**文件夹空白处右键**「备注(&X)」（`Directory\Background\shell\FolderRemark`，参数 `%V` 即当前文件夹）；主界面每次启动自动补装缺失的菜单项，无需手动 `--install`。
- **全自动更新**：启动时读取仓库 `VERSION`，有新版本自动下载 Release 的 `FolderRemark.zip`，退出并以 `--apply-update` 覆盖安装目录后重启，全程无需手动操作。

**Windows 11 / 26H2 现代右键菜单（已并入设置开关，2026-12-17）**：
- 设置「常规」第 3 行「右键菜单显示「备注」」是唯一开关，**默认关闭（如实反映系统状态）**：
  - 点「开」→ 软件自动弹出一次系统 UAC（管理员确认）→ 自身以管理员身份导入签名证书到本机受信任存储并用 `Add-AppxPackage -ExternalLocation` 注册稀疏包；成功后开关变「已开启」，文件夹/文件夹空白处右键主菜单出现「备注」，`设置 → 应用 → 应用扩展` 中出现「文件夹备注」。点「否」→ 保持关闭并提示「已取消」，不反复弹窗。（若系统 UAC 设为"从不通知"/管理员账户免提示，则不弹窗直接生效，功能相同）
  - 点「关」→ 同样弹一次 UAC 卸载应用扩展并清理传统菜单项。
  - 处理中开关显示蓝色「处理中」徽标，界面不卡死；完成后自动刷新为实际状态。
- 默认直接显示在**主右键菜单（一级）**而非「应用扩展」子菜单：安装成功后写入 `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\ContextMenu\Preferences\extensions\<包族名>\Enabled=1`（等同 设置 → 个性化 → 上下文菜单 → 应用扩展 里打开本应用）；启动时若已安装且该偏好从未设置过也会补写；若用户后来在系统设置里手动改到子菜单/隐藏则尊重不覆盖；关闭/卸载时清除该偏好。
- 组件：`FolderRemarkContext.dll`（纯 Rust COM `IExplorerCommand`，CLSID `5B2E7C1A-3F4D-4E8B-9C2A-7D61E0F4A9B3`，标题「备注」，点击打开 `FolderRemark.exe "<文件夹>"`，同时声明 `Directory` 与 `Directory\Background`）+ 稀疏包 `ContextMenu.msix`（`uap10:AllowExternalContent=true`，外部位置为 exe 同目录）+ 公钥证书 `ContextMenu\FolderRemark.cer`；三者须与 exe 放在同一目录，缺文件时自动回退传统注册表菜单并提示。
- 每次启动不再自动弹 UAC、不再自动补装传统菜单；Win11 且组件齐全但未安装扩展时，若发现旧版遗留的 `HKCU\Software\Classes\Folder\shell\FolderRemark` / `Directory\Background\shell\FolderRemark`，启动时会清理掉，避免「显示更多选项」里出现重复项与开关状态混淆。
- Win10（< 22000）或无伴生组件时：开关直接写/删传统注册表菜单，无需管理员权限；安装后若菜单未立即出现，重启资源管理器或重新登录。
- `install_context_menu.cmd` / `uninstall_context_menu.cmd` 保留作离线排障备用（日常使用设置开关即可）。

![explorerhover](preview_explorer_hint.png)

![editor](preview_editor.png)

![config](preview_config.png)

![shortcuts](preview_shortcuts.png)

## 功能

| 功能 | 说明 |
|---|---|
| 右键编辑 | `FolderRemark "<文件夹>"`（由右键菜单「备注(&X)」调用）打开精简编辑小窗（逻辑 440×260，无侧栏/无设置）；输入 → 保存（默认 Ctrl+Enter），Esc 取消；已有备注时左下角出现「删除备注」；光标默认落在已有备注末尾 |
| 主界面 | 不带参数运行：无边框圆角窗口，侧栏为「常规 / 快捷键 / 启动与扩展 / AI 访问」+ 右上角自绘最小化/关闭；点侧栏即时切页，卡片行/开关/按键帽点击即时生效 |
| 常规 | 5 行卡片：①「资源管理器悬停显示备注（备注卡片）」开关（内置，默认开；点击即开关）②「悬停识别延迟」步进（`-` / `+`，40–1000 ms，步长 20，默认 100 ms）③「右键菜单显示「备注」」开关（开启/关闭弹一次管理员确认，注册/移除 Win11 应用扩展；Win10 自动回退传统菜单，默认关）④「添加到用户 PATH 环境变量」⑤「保存备注后关闭窗口（默认开）」；底部为「检查更新」按钮与当前版本号 |
| 快捷键 | 三个按键帽行：「保存备注」（默认 Ctrl+Enter）「取消 / 关闭备注」（默认 Esc）「删除备注」（默认 Ctrl+Delete），点击进入录制，按新组合即生效；「恢复默认」一键还原。存于 `HKCU\Software\FolderRemark\ShortcutSave / ShortcutCancel / ShortcutDelete`；录制中 Esc 仅取消录制；取消快捷键改掉后 Esc 不再作为取消键 |
| 启动与扩展 | 「开机自动启动 FolderRemark」开关 + 「插件」区（导入文件 / 导入文件夹 + 已导入插件列表，超出可显示行数时只显示前面的并在标题右侧提示剩余数量）；每个插件行右侧有「移除」按钮（确认后先让插件退出再移除登记，不删除源文件） |
| AI 访问 | 「MCP 连接器」卡片：按 exe 位置实时生成配置，右上角「复制配置」一键复制 |
| 保存后备注关闭窗口（可关） | 常规页第 5 行，默认开（保持原有行为：保存/删除成功后关闭编辑小窗）；关掉后保存或删除会留在小窗内并在字数行左侧提示，删除会清空输入框。存于 `HKCU\Software\FolderRemark\CloseAfterSave`（缺省=开） |
| 托盘 | 主界面带托盘图标（提示「文件夹备注 - 点击打开主界面」）：左键单击/双击唤出主界面，右键菜单「打开主界面 / 退出」；点主界面关闭按钮或取消快捷键（默认 Esc）只隐藏到托盘，不退出进程；资源管理器重启后自动重建图标；关闭按钮/取消快捷键（默认 Esc）隐藏到托盘；若改成其它键，Esc 不再隐藏 |
| 插件（引用导入，可选开启） | 设置页「插件」区：点「导入文件」选单个 `.py` / `.exe`，或点「导入文件夹」选插件目录（入口取与文件夹同名的 `.py`/`.exe`，否则取顶层唯一的 `.py`/`.exe`）。导入只**登记原路径引用、不复制文件**（ArkeNoteHint 依赖同目录 `pydeps`）；新导入默认关闭，点行勾选即开启（立即启动），取消即关闭（调 `<入口> --quit` 让插件退出）；**每次主界面启动（普通运行、`--startup` 自启、托盘实例初始化）都会自动拉起所有处于开启状态的插件**，关闭的不会启动。插件是否随系统自启只看 FolderRemark 自己的「开机自动启动」开关。旧版 `Run\ArkeNoteHint` 首次打开设置页时自动迁移为插件（已有 Run 则迁移后为开启状态），旧 Run 项随即删除 |
| 资源管理器悬停备注（内置卡片，默认开启） | 悬停资源管理器文件列表或侧边栏（此电脑/磁盘、已展开子目录、快速访问固定项、桌面/下载/文档/图片/音乐/视频）里有备注的文件夹，弹出只含备注正文的卡片；默认 100 ms 可调。内置卡片启用期间强制 `ShowInfoTip=0`（原生悬停提示关闭，全部只显示备注卡片）；写入 `ShowInfoTip` 后需重启资源管理器或重新登录才生效。无本地路径的项（网络/云盘/库/回收站）不弹；同名固定文件夹按名称匹配可能取错候选；关闭内置卡片后系统原生悬停提示恢复到接管前的状态（默认开） |
| 悬停识别延迟 | 常规页第 2 行步进：`-` / `+` 调整 40–1000 ms（步长 20，默认 100），存于 `HKCU\Software\FolderRemark\HoverDelayMs`；内置悬停线程在 0.5 秒内读取生效，无需重启 |
| 右键菜单（设置开关） | 常规页第 3 行「右键菜单显示「备注」」控制：开启（UAC 一次）后 Win11 注册应用扩展，文件夹与文件夹空白处右键主菜单出现「备注」（`"%1"` / `"%V"`）；关闭（UAC 一次）卸载扩展并清理传统键。Win10 / 缺组件回退写 `HKCU\Software\Classes\Folder\shell\FolderRemark` 与 `Directory\Background\shell\FolderRemark`（无需管理员）。状态读取：`FolderRemark.ContextMenu_*` 包注册表项或传统键；扩展安装后若未立即出现需重启资源管理器或重新登录；安装后默认写入主菜单偏好（`ContextMenu\Preferences\extensions\<PFN>\Enabled=1`）直接显示在一级右键菜单 |
| CLI | `--set` / `--view` / `--delete` / `--install` / `--uninstall` / `--help` |
| 不破坏已有配置 | 合并已有 `desktop.ini`（保留 `IconResource` 等其他键和其他节），读取兼容 UTF-16 LE/BE、UTF-8、ANSI；写回统一 UTF-16 LE + BOM |
| 自动收尾 | `desktop.ini` 先写同目录临时文件（`desktop.ini.frtmp`）再原子替换，保留原文件属性（压缩/加密等）只叠隐藏+系统，并检查属性/删除返回值；所在文件夹设为只读（资源管理器认这个属性）；`SHChangeNotify` 立即刷新 |
| 删除干净 | 删除备注时仅移除 `InfoTip` 行；若 `desktop.ini` 没有其他内容则整个文件删除，并撤掉本程序为显示备注加的文件夹只读位；有其它内容则保留文件与只读 |
| 权限 | PATH 写用户级 `HKCU\Environment`，悬停备注开关写 `HKCU\Software\FolderRemark` 与 `HKCU\...\Explorer\Advanced\ShowInfoTip`，传统右键菜单写 `HKCU\Software\Classes\...`，均不需要管理员；仅**开启/关闭 Win11 现代右键菜单（应用扩展）**时会弹一次 UAC，同意后由软件自身提权实例完成证书信任（`LocalMachine\Root`、`TrustedPeople`）与稀疏包注册/卸载，其余时间不弹 |
| MCP 连接器 | 设置窗口卡片：实时显示按 exe 位置生成的 `mcpServers` 配置（只读预览），「复制配置」一键复制到剪贴板；`FolderRemark --mcp` 作为 stdio MCP 服务器供 AI 调用 |
| 开机自启（可选） | 设置窗口「开机自动启动 FolderRemark」开关：打开=写 Run 项 `FolderRemark`（`"<exe>" --startup`），关闭=删 Run 项，下次登录生效，不会结束当前正在跑的实例。`--startup` 补回右键菜单、校正悬停设置、拉起开启的插件后**常驻托盘（隐藏窗口）**，点托盘图标打开主界面；单实例，重复启动只唤出已有主界面（`--startup` 重复触发则静默退出） |

## 使用

```text
FolderRemark                                  打开设置窗口
FolderRemark "D:\blender"                     打开该文件夹的备注编辑窗口
FolderRemark --set "D:\blender" "Blender 安装包，可删"
FolderRemark --view  "D:\blender"
FolderRemark --delete "D:\blender"
FolderRemark --install                        添加右键菜单「备注(&X)」
FolderRemark --uninstall                       移除右键菜单
FolderRemark --mcp                            以 MCP 服务器（stdio）运行，供 AI 客户端调用
```

备注最长 512 字（超出会提示）；换行/制表符会被折叠为空格（InfoTip 是单行字段）。
在编辑窗口里清空内容再保存等同于删除备注。

### 让资源管理器显示「备注」列

1. 资源管理器切到「详细信息」视图；
2. 右键任意**列标题** →「其他…」；
3. 在列表里勾选「备注」→ 确定。之后每个文件夹的备注会显示成一列。

## MCP 连接器（v1.2 新增，让 AI 增删改查备注）

在设置窗口（直接运行 `FolderRemark.exe`）的「AI 访问」页有「MCP 连接器」卡片，**按程序当前位置自动生成**下面这段配置（预览可核对），点右侧「**复制配置**」即复制到剪贴板，粘贴到支持 MCP 的 AI 客户端（WorkBuddy、Cursor、Claude Desktop 等）的 MCP 设置里即可接入：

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

- 走 **stdio**（换行分隔的 JSON-RPC 2.0），单文件、零依赖、无网络/端口；由 AI 客户端按需拉起，stdin 关闭即退出。
- 提供的工具（6 个，均只操作文件夹备注）：

| 工具 | 操作 | 参数 | 行为 |
|---|---|---|---|
| `note_query` | 查（单个） | `path` | 返回文件夹是否有备注及内容 |
| `note_list` | 查（列表） | `path` | 列出该目录下带备注的直接子文件夹（不递归） |
| `note_add` | 增 | `path`, `note` | 仅当尚无备注时新增；已有备注会报错提示改用 update/set |
| `note_update` | 改 | `path`, `note` | 仅当已有备注时修改；暂无备注会报错提示改用 add/set |
| `note_set` | 增/改（upsert） | `path`, `note` | 有则改、无则增；`note` 不能为空 |
| `note_delete` | 删 | `path` | 移除 InfoTip（若 desktop.ini 无其它内容则连同文件删除） |

- 备注规则与 GUI 一致：单行（换行/制表符折叠为空格）、最多 512 字、UTF-16 LE 写入 `desktop.ini`；不会删除或移动任何文件，只改备注。
- 出错时以 `result.isError = true` 的文本返回原因（如路径不存在、已有备注、太长、空备注、未知工具）；协议层未知方法返回 JSON-RPC `-32601`。

## 插件

- 存储：`HKCU\Software\FolderRemark\Plugins\<插件名>`（`Path` = 入口文件完整路径，`On` = 1/0）。插件名取入口文件的文件名（不含扩展名），`FolderRemark` 保留不可用。
- 导入：只登记引用、不复制文件，所以 ArkeNoteHint 的 `pydeps`（comtypes / uiautomation）继续随原目录可用。第一个插件即 ArkeNoteHint，单个文件 `ArkeNoteHint.py` 直接导入即可；也可选文件夹 `D:\Tools\ArkeNoteHint`。入口被移走/删除时该行会显示「文件不存在」且无法开启。
- 开启 / 关闭：开 = 写 `On=1` 并立即启动（`.py` 用 `pythonw.exe` 运行，`.exe` 直接运行）；关 = 写 `On=0` 并执行 `<入口> --quit` 让插件退出（插件约定支持 `--quit` 参数）。**插件本身不写开机自启项**，不关心系统自启。
- 开机自启：只由 FolderRemark 自己的「开机自动启动 FolderRemark」决定——它以 `--startup` 随登录启动后，会拉起所有 `On=1` 的插件；`On=0` 的插件始终不会被拉起。
- 旧版迁移：首次以新版打开设置窗口（或执行 `--startup`）时，若发现旧 `HKCU\...\Run\ArkeNoteHint` 或兄弟目录 `..\ArkeNoteHint\ArkeNoteHint.py`，自动登记为插件 ArkeNoteHint（旧 Run 存在则 `On=1`，否则 `On=0`），并删除旧 `Run\ArkeNoteHint` 值。

## 界面

- **主界面**（逻辑 900×600，按工作区与 DPI 自动缩放）：浅灰底 `#F5F6F8`，左侧 208px 侧栏（品牌行 + 常规 / 快捷键 / 启动与扩展 / AI 访问），右侧白色圆角卡片列表；底部统一为状态提示行与版本页脚；
- **自绘窗口框**：无系统标题栏（`WS_POPUP`），顶部为拖动带（`HTCAPTION`，避开按钮），右上角自绘「最小化 / 关闭」（关闭悬停淡红底），1px 外边框，Win11 下 DWM 圆角；尺寸固定不可拉伸；
- **卡片行**：左侧淡灰圆角图标块 + 标题 + 灰色说明；右侧开关采用参考图样式：「状态圆点徽标（绿点已开启 / 灰点未开启 / 蓝点处理中）+「开/关」文字 + 蓝色滑块」（常规/启动与扩展）、「键帽按钮」（快捷键页）或「− 数值 + 步进」（悬停识别延迟）；点击整行切换/进入录制，步进按钮独立响应；
- **快捷键页**：点击按键帽进入录制（键帽显示「按下快捷键…」高亮），规则：
  - 支持 `Ctrl / Alt / Shift` 搭配字母、数字、Enter、Space、Tab、Backspace、Delete、方向键、Home/End/PgUp/PgDn/Insert，以及 `F1–F12`、`Esc`；
  - 普通键必须搭配 `Ctrl` 或 `Alt`（避免抢走文字输入）；`Esc`、`F1–F12` 可单按；
  - 录制中按 `Esc` 仅取消录制（不会隐藏主界面）；与其它两个快捷键冲突会提示并继续等待；
  - 三个快捷键在编辑小窗与主界面都生效（主界面按「取消」快捷键 = 隐藏到托盘）；
- **右键编辑小窗**（逻辑 440×260）：自绘标题栏「编辑备注」+ 最小化/关闭；路径胶囊；小输入卡片（约 3–4 行，聚焦 2px 蓝色焦点环）；下方左侧状态提示（保存后不关闭时）/右侧实时字数 `已输入 / 512`；底部「删除备注」（仅已有备注时显示）与「取消 / 保存」；
- **托盘与自启**：`--startup` 常驻托盘且窗口隐藏；主界面关闭隐藏到托盘，退出只需托盘右键→退出；主界面单实例，编辑小窗可多开；
- **启动与扩展页**：插件超过可显示行数时只绘制能放下的行（标题右侧提示「还有 N 个插件未显示」），本轮不做滚动；编辑小窗内文本超出自动滚动，保存时统一校验 512 字上限；
- **资源管理器悬停卡片（内置）**：资源管理器文件列表（`ListItemControl`）与侧边栏（`TreeItemControl`）均支持；卡片为同款置顶圆角气泡，只显示备注正文；默认停留 100 ms 弹出、移开立即消失；主程序后台线程内部调用 UIA（`ElementFromPoint` + 父链遍历）与 Shell COM（当前窗口目录）实现，侧边栏路径解析支持盘符/已知文件夹/展开子目录/快速访问固定项目录名映射（读取快速访问 JumpList）；Win11 DWM 原生圆角、按资源管理器窗口 DPI 缩放。

## 构建

需要 Rust 工具链（本机 `rustc 1.100.0`，host `x86_64-pc-windows-msvc`）。双击 `build.cmd`，或手动：

```powershell
rustc --edition 2021 -O -C linker=rust-lld -C target-feature=+crt-static -C opt-level=z -C lto=fat -C panic=abort -C strip=symbols src\main.rs -o FolderRemark.exe
```

自动化测试：双击 `test.cmd`（`rustc --test` 编译 `src/tests.rs` 后运行），覆盖 `desktop.ini` 编解码/合并、备注写入删除（原子替换/属性保留/只读恢复）、快捷键解析与校验、空白折叠、JSON 转义等纯逻辑。
说明：本机没装 Windows SDK / C 编译器，所以没有走常规 MSVC 链接，而是用 rustup 自带的 `rust-lld` 链接，
并用 `#[link(name = "...", kind = "raw-dylib")]` 直接按名字绑定 `user32/gdi32/kernel32/shell32/advapi32/dwmapi` 的导出函数，
因此不需要 `.lib` 导入库，也不需要 `cargo` / 任何 crate。

## 源码结构（`src/main.rs`）

- FFI：`user32 / gdi32 / kernel32 / shell32 / comdlg32 / ole32 / advapi32 / dwmapi / urlmon` 的 raw-dylib 声明
- `desktop.ini`：`decode_ini_bytes` / `encode_ini` / `parse_note` / `update_infotip` / `set_folder_note` / `delete_folder_note`
- 注册表：`install_menu` / `uninstall_menu` / `get_user_path` / `set_user_path` / `path_add_dir` / `path_remove_dir`
- 快捷键：`ScKey` / `ScSlot` + `parse/format/label/matches` + `load_shortcut/save_shortcut` + `shortcut_valid/conflict/matches`
- 托盘与窗口：`tray_add/tray_remove/tray_popup_menu`、`hide_main_to_tray/show_main_window/close_or_hide`、`hit_test_drag`（拖动带命中）
- UI：`Page` 四页 + `State` + `layout()` 布局（侧栏导航 / 卡片行 / 键帽 / 自绘窗口按钮）、`draw_ui()` + `draw_editor_compact/draw_shortcuts_page/draw_startup_page/draw_mcp_page/draw_keycap/draw_nav_icon/draw_row_icon/draw_switch` GDI 自绘、`switch_page()` 切页、`wnd_proc` / `edit_proc` 消息处理（拖动、快捷键录制、托盘回调）
- 全自动更新：`check_update_async` 后台线程用 `URLDownloadToFileW` 拉取仓库根目录 `VERSION`（优先 gh-proxy 镜像、失败回退直连），`parse_version` / `version_newer` / `parse_version_file` 比对；发现新版自动下载对应 Release 的 `FolderRemark.zip` 并解压到临时 staging 目录，再由新程序以 `--apply-update` 模式等待旧进程退出、覆盖安装目录并重启；常规页底部「检查更新」按钮可手动触发；
- 入口：`main()` 解析命令行 → 设置窗口 / 编辑窗口 / CLI

## 全自动更新（GitHub）

- 软件启动（可见窗口）时在后台静默检查，**发现新版本自动下载、替换并重启**，无需手动操作；隐藏自启（`--startup`）不检查。
- 常规页最下方「检查更新」按钮可手动触发同一流程；已是最新时仅在底部状态行提示。
- 仓库地址：<https://github.com/CWZ5678/FolderRemark> ；发布页（下载 `FolderRemark.zip`）：<https://github.com/CWZ5678/FolderRemark/releases> 。
- 版本号唯一来源：`main.rs` 的 `APP_VERSION`，发布时同步更新仓库根目录 `VERSION` 文件；只有 `VERSION` 比本地新才更新。
- Release 资产：每个版本在 GitHub Releases（tag `v<版本>`）上传 `FolderRemark.zip`（含 `FolderRemark.exe`、`FolderRemarkContext.dll`、`ContextMenu.msix`、`ContextMenu/`、`Assets/`）；更新程序优先走 gh-proxy 镜像，失败回退 GitHub 直连。

## 现代右键菜单扩展（Windows 11 / 26H2 应用扩展）

- 源码：`ctx/src/lib.rs`（IExplorerCommand + IClassFactory + DllGetClassObject，零依赖），构建：`ctx\build_ctx.cmd` → `FolderRemarkContext.dll`；部署时与 `FolderRemark.exe` 同目录。
- 清单：`ContextMenu\AppxManifest.xml`（Identity `FolderRemark.ContextMenu`，Publisher `CN=FolderRemark`，x64，DisplayName `文件夹备注`，Logo 在 `Assets\Logo.png`）；打包与签名使用 `D://Tools//msix-tools//bin//{makeappx,signtool}.exe`（NuGet `Microsoft.Windows.SDK.BuildTools` 提取）与自签名代码签名证书 `CN=FolderRemark`（`ContextMenu\FolderRemark.cer`，私钥在当前用户证书存储）。
- 集成方式：设置开关点击后，主界面后台线程 `run_elevated_self` 以 `ShellExecuteExW(runas)` 启动 `FolderRemark.exe --ctx-install`（或 `--ctx-uninstall`）；提权实例用隐藏 PowerShell 执行：把 `ContextMenu\FolderRemark.cer` 加入 `LocalMachine\Root` 与 `TrustedPeople`（已存在则跳过），再 `Add-AppxPackage -Path ContextMenu.msix -ExternalLocation <exe目录> -ForceUpdateFromAnyVersion`；卸载用 `Get-AppxPackage -Name FolderRemark.ContextMenu | Remove-AppxPackage`。父进程等待退出码后发 `WM_APP_MENU_DONE` 更新开关/状态。；安装脚本末尾用 `Get-AppxPackage` 校验包已注册；卸载时先移除稀疏包，再按 `ContextMenu\FolderRemark.cer` 的指纹从 `LocalMachine\Root` 与 `TrustedPeople` 删除本程序签发的证书（不动其它证书）；PFN 优先使用安装时记录的 `CtxMenuPfn`，注册表枚举仅作兜底
- 首次点击会弹一次 UAC（系统强制，无法免除）；取消返回 1223 时提示已取消并保持原状。
- 主菜单偏好：安装成功后由父进程 `ctx_promote_main_menu()` 把包族名（`ctx_pkg_pfn()` 从 AppModel 包目录名推出）写入 `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\ContextMenu\Preferences\extensions\<PFN>\Enabled=1`（并记到设置键 `CtxMenuPfn`）；启动时 `ctx_pref_ensure_main()` 仅在偏好完全缺失时补写 1；关闭卸载后 `ctx_pref_clear()` 删除该偏好键。对应 26H2 的 设置 → 个性化 → 上下文菜单 → 应用扩展 开关，立即生效无需重启资源管理器。
- 离线备用脚本：`install_context_menu.cmd` / `uninstall_context_menu.cmd`（与设置开关等效）。

## 已知边界

- 资源管理器悬停提示由系统开关 `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowInfoTip` 控制；本程序默认保证它为 1，关掉设置页第一行则会写成 0（所有文件夹/桌面项提示都会隐藏）；
- 备注是单行文本，太长在悬停提示里会被系统截断，建议 200 字以内；
- 中文编码用 UTF-16 LE + BOM，这是资源管理器正确识别中文 InfoTip 的前提；
- 目录的只读属性（`+r`）是资源管理器启用文件夹自定义信息的条件之一（图标/备注类工具通用做法），不影响目录内文件读写；
- 主界面单实例；右键编辑小窗可多开（连续右键不同文件夹各开一个）；
- 现代右键菜单为 MSIX 稀疏包应用扩展：开关默认关闭；开启/关闭需同意一次 UAC（系统 UAC 关闭时静默提权）；安装后默认显示在主右键菜单一级（若系统不支持该偏好则位于「应用扩展」子菜单，可在 设置 → 个性化 → 上下文菜单 → 应用扩展 手动调整）；安装后若未立即出现需重启资源管理器或重新登录；组件文件（msix / cer / dll）缺失时自动回退传统注册表菜单；自签证书只适合本机/个人使用，公开分发应改用正式代码签名证书；关闭开关/卸载会清理该证书
- 悬停备注卡片已内置进主程序，无需 Python；旧外部插件 ExplorerNoteHint 若已登记会在主界面启动时自动停止并清理登记；系统原生提示关闭后，无备注文件夹也不再显示系统悬停提示（大小/日期等）；
- Windows 11 会把传统右键菜单项收进「显示更多选项」；资源管理器侧边栏的快速访问固定项按目录名匹配 JumpList 路径，同名目录可能取错候选；网络/云盘/此电脑聚合页/回收站等无本地路径项不弹卡片；
- 只提供中文界面（文案为简体中文）；
- 窗口尺寸固定且无滚动条：启动与扩展页约可显示 5 个插件，更多时只显示前面的（标题右侧提示未显示数量）；会撑高窗口的旧逻辑已移除；
- 关闭插件依赖插件自身支持 `--quit` 参数（ArkeNoteHint 已支持）；不支持该参数的插件关闭后进程不会被结束；
- 主界面关闭按钮/取消快捷键（默认 Esc）只隐藏到托盘，退出请用托盘右键菜单「退出」；`--startup` 启动后隐藏于托盘，进程常驻；
- 托盘图标被 Windows 收纳到溢出区（^）属于系统默认行为，可在系统设置里设为常显；
- 快捷键仅在编辑小窗获得焦点或主界面聚焦时生效，不是系统级全局热键。
