# AGENTS.md — AI 编程助手快速上手指南（省 token 最小阅读路径）

> 给接手本项目改代码的 AI / 开发者：先读这一页，再只读你要改的那 1–2 个模块文件，不必通读整个仓库。

## 1. 不可违背的硬约束

1. **纯 Rust + Win32 / GDI+，零第三方 crate**：不使用 Cargo 外部依赖，不引入 Python/C# 作为产品代码；FFI 集中在 `源码/src/win32.rs`（`raw-dylib`）。
2. **垂直做备注，不替代文件管理器**：只读写目标文件夹 `desktop.ini`（UTF-16LE BOM）的 `InfoTip`（≤512 字），无损保留同文件其他键值；绝不移动、重命名或删除用户的文件/文件夹。
3. **配置只写当前用户注册表**：`HKCU\Software\FolderRemark`（`registry.rs`）。
4. **中文路径与 UTF-8 编码**：源码文件统一 UTF-8（`.rs` LF，`.cmd` CRLF）。源码中保留中文 UI 文案，英文通过 `i18n.rs` 的 `tr()` 词条映射。

## 2. 最小阅读路径（省 token 关键）

- **模块地图**：见 [`说明.md`](说明.md) 中的「模块地图」表——按「想改的功能」直接定位到唯一对应的 `源码/src/*.rs`。
- **入口与挂载**：[`源码/src/main.rs`](源码/src/main.rs)（CLI 参数分发与模块挂载）。
- **测试与验证**：改完运行 `源码/test.cmd`（`rustc --test` 直接编译，无需 Cargo；当前 42 项单测须全部通过）。
- **新文案**：在 `源码/src/i18n.rs` 添加中英对应词条，业务代码里用 `tr(...)` 获取。
- **新设置项**：在 `consts.rs` 定义键名常量，用 `registry.rs` 的读写辅助持久化。

## 3. 构建与产物约定

- 构建脚本：`源码/build.cmd`（主程序，自动查找 SDK `rc.exe` 嵌入 `icon.ico`；缺图标时也能编译）、`源码/ctx/build_ctx.cmd`（现代右键菜单 `FolderRemarkContext.dll`）。
- `.gitignore` 已排除所有 `*.exe`、`*.dll`、`*.msix`、`*.zip` 编译产物；二进制发布包走 GitHub Releases（见 `.github/workflows/release.yml`）。
- 版本检查逻辑在 `src/update.rs`，读取仓库根目录 `VERSION`；修改版本号时同步修改 `src/consts.rs` 的 `APP_VERSION` 与根目录 `VERSION`。

## 4. 常见踩坑提醒

- **不要在已打开的 GDI+ `GpGraphics` 画布上混调原生 GDI（DIB/`AlphaBlend` 贴图）**：会出现表面缓存不同步、圆角黑边和残块。圆角统一走 `theme.rs` 的纯 GDI+ 路径池绘制。
- **深浅色交叉淡化期间内嵌 `EDIT` 背景**：搜索框（`ov_search_proc` 的 `WM_ERASEBKGND`）必须用当前插值色显式填充，并在主窗绘制中按 `THEME_PERMILLE` 变化局部刷新，否则浅→深或深→浅切换后会定格起始底色。
- **性能基准测试**：`FolderRemark.exe --bench` 结束时用 `ExitProcess(0)` 退出（跳过 CRT atexit / GDI+ 清理互斥挂起）。
- **测试写备注**：只在系统临时目录自建测试文件夹（参考 `tests.rs` 中的临时目录隔离测试），测完恢复属性并清理目录。
