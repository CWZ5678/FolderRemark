#!/usr/bin/env bash
set +e
export LC_ALL=C.UTF-8
LOG="$RUNNER_TEMP/bootstrap.log"

(
  set -euo pipefail
  echo "=== 1. Download source archive ==="
  curl -fL --retry 2 --connect-timeout 15 --max-time 90 -w "http_code=%{http_code} redirect_url=%{redirect_url}\n" -o "$RUNNER_TEMP/repo.zip" "$SRC_URL"
  sha256sum "$RUNNER_TEMP/repo.zip"
  echo "${SRC_SHA256}  $RUNNER_TEMP/repo.zip" | sha256sum -c -

  echo "=== 2. Download app release package ==="
  curl -fL --retry 2 --connect-timeout 15 --max-time 90 -w "http_code=%{http_code} redirect_url=%{redirect_url}\n" -o "$RUNNER_TEMP/FolderRemark.zip" "$APP_URL"
  sha256sum "$RUNNER_TEMP/FolderRemark.zip"
  echo "${APP_SHA256}  $RUNNER_TEMP/FolderRemark.zip" | sha256sum -c -

  echo "=== 3. Extract and verify archives ==="
  python3 - "$RUNNER_TEMP/repo.zip" "$RUNNER_TEMP/extract_repo" "$GITHUB_WORKSPACE" "$RUNNER_TEMP/FolderRemark.zip" <<'PYEOF'
import sys, os, zipfile, shutil
repo_zip, extract_dir, ws, app_zip = sys.argv[1:5]
with zipfile.ZipFile(repo_zip) as z:
    print("repo zip entries:", len(z.namelist()))
    z.extractall(extract_dir)
for rel in ['README.md', '说明.md', 'AGENTS.md', 'LICENSE', '源码/src/main.rs', '源码/src/pages/overview.rs', '源码/icon.ico', '.github/workflows/release.yml', 'docs/screenshots/overview-light.png']:
    p = os.path.join(extract_dir, rel)
    if not os.path.exists(p):
        raise SystemExit("MISSING in repo zip after extract: " + rel)
with zipfile.ZipFile(app_zip) as z:
    names = z.namelist()
    print("app zip entries:", names)
    if 'FolderRemark.exe' not in names:
        raise SystemExit("app zip missing root FolderRemark.exe")
shutil.copytree(extract_dir, ws, dirs_exist_ok=True)
for stale in ['BASELINE.md', os.path.join('源码', 'ctx', 'pkg', 'AppxManifest.xml')]:
    p = os.path.join(ws, stale)
    if os.path.exists(p):
        os.remove(p)
        print("removed stale:", stale)
print("COPY_OK")
PYEOF

  echo "=== 3b. Keep .github unchanged in runner commit (GITHUB_TOKEN lacks workflows scope) ==="
  cd "$GITHUB_WORKSPACE"
  git checkout HEAD -- .github
  if ! git ls-files --error-unmatch .github/workflows/release.yml >/dev/null 2>&1; then
    rm -f .github/workflows/release.yml
  fi

  echo "=== 4. Git commit and push main ==="
  git config core.autocrlf false
  git config core.quotepath false
  git config user.name "github-actions[bot]"
  git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
  git add -A
  git status --short | head -100
  if ! git diff --cached --quiet; then
    git commit -m "feat: upload modular pure-Rust source, docs, screenshots and release workflow"
  fi
  COMMIT_SHA="$(git rev-parse HEAD)"
  export COMMIT_SHA
  echo "Commit SHA: $COMMIT_SHA"
  git push origin HEAD:main

  echo "=== 5. Create GitHub Release ==="
  printf "%s  FolderRemark.zip\n" "$APP_SHA256" > "$RUNNER_TEMP/SHA256SUMS.txt"
  cat > "$RUNNER_TEMP/notes.md" <<'NOTES_EOF'
## FolderRemark v1.3 定制版（柔和界面）

给 Windows 文件夹加备注的轻量工具：**纯 Rust + Win32 / GDI+，零第三方 crate**。备注保存在文件夹自身的 `desktop.ini`（`InfoTip`）里，随文件夹移动保留，资源管理器悬停即可见。

### 本版亮点
- **柔和界面**：暖纸色 + 低饱和靛蓝 `#5E6AD2`（Linear 风格），左下角深色模式开关（暖石墨配色，220ms 平滑过渡），中英文一键切换，去除工业化边框堆砌。
- **紧凑编辑小窗**：默认 `420×272`（最小 `384×240`），原生边框拖拽缩放；主窗口同样支持四边四角原生边框缩放（最小 `760×500`）与尺寸记忆。
- **垂直备注生态**：备注总览搜索、`#标签`、`@路径` 双向关联与反链、过时提醒、撤销中心、悬停复制卡与桌面钉住卡、`Alt+Q` / 双击 Ctrl 快捷搜索浮窗、JSON/CSV/Markdown 无损备份与导入。
- **模块化与提速**：拆分为 29 个职责清晰的 Rust 源文件 + 独立页面目录，方便增量修改；核心路径缓存/快照优化，实测多项逻辑提速 19×–2780×（详见仓库 `docs/benchmarks.md` 诚实基准表）。
- **AI 友好**：内置 MCP stdio 服务器（11 个备注专用工具，`--mcp` 启动，界面一键复制配置与提示词），仓库提供 `AGENTS.md` 最小阅读路径指南与插件开发约定。
- **测试保障**：42 项单元测试全部通过。

### 下载与安装（Windows 10 / 11 x64）
1. 下载下方 **`FolderRemark.zip`**，解压到固定目录（例如 `D:\Tools\FolderRemark`）。
2. **免安装直接运行**：双击解压目录中的 `FolderRemark.exe` 即可打开设置界面。
3. **传统右键菜单（免管理员）**：运行 `FolderRemark.exe --install`（移除用 `--uninstall`），或在设置页开关。
4. **Windows 11 现代右键主菜单**：右键以管理员身份运行 `install_context_menu.cmd`（首次信任自带证书并注册稀疏包，弹一次 UAC）；卸载运行 `uninstall_context_menu.cmd`。
5. 备注数据全部保存在各文件夹 `desktop.ini` 中，卸载本软件不会清除已有备注。

### 校验与说明
- `SHA256SUMS.txt` 附带了 `FolderRemark.zip` 的 SHA-256 哈希供下载核对。
- 软件内 `APP_VERSION` 与仓库根目录 `VERSION` 均保持 `1.3`，避免内置自动更新覆盖本定制版；历史标签 `v1.3` 保持原样未动。
- 也可以点击本 Release 底部的 **Source code (zip / tar.gz)** 下载完整源码自行编译（无需 Cargo 依赖，运行 `源码/test.cmd` 与 `源码/build.cmd` 即可）。
NOTES_EOF
  gh release create "$RELEASE_TAG" "$RUNNER_TEMP/FolderRemark.zip" "$RUNNER_TEMP/SHA256SUMS.txt" --repo "$GITHUB_REPOSITORY" --title "FolderRemark v1.3 定制版（柔和界面）" --notes-file "$RUNNER_TEMP/notes.md" --latest --target "$COMMIT_SHA" || {
    gh release upload "$RELEASE_TAG" "$RUNNER_TEMP/FolderRemark.zip" "$RUNNER_TEMP/SHA256SUMS.txt" --repo "$GITHUB_REPOSITORY" --clobber
    gh release edit "$RELEASE_TAG" --repo "$GITHUB_REPOSITORY" --title "FolderRemark v1.3 定制版（柔和界面）" --notes-file "$RUNNER_TEMP/notes.md"
  }
  gh release view "$RELEASE_TAG" --repo "$GITHUB_REPOSITORY" --json tagName,url,isDraft,isPrerelease,assets

  git push origin --delete debug-report 2>/dev/null || true
  echo "ALL_DONE"
) > "$LOG" 2>&1
RC=$?

cat "$LOG"

if [ "$RC" -ne 0 ]; then
  echo "Bootstrap failed with rc=$RC; pushing debug-report branch..."
  DBG="$RUNNER_TEMP/dbg_repo"
  rm -rf "$DBG"
  mkdir -p "$DBG"
  grep -v 'x-access-token' "$LOG" > "$DBG/debug-report.txt" || true
  (
    cd "$DBG"
    git init
    git checkout --orphan debug-report
    git add debug-report.txt
    git -c user.name="github-actions[bot]" -c user.email="41898282+github-actions[bot]@users.noreply.github.com" commit -m "debug: bootstrap failure log"
    git push "https://x-access-token:${GH_TOKEN}@github.com/${GITHUB_REPOSITORY}.git" debug-report --force
  )
  exit "$RC"
fi
