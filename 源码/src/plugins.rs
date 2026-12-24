use crate::*;

#[derive(Clone)]
pub struct Plugin { pub name: String, pub path: String, pub on: bool, pub missing: bool }

pub fn plugin_subkey(name: &str) -> String {
    format!("{}\\{}", PLUGINS_SUBKEY_ROOT, name)
}

pub fn find_pythonw() -> Option<String> {
    if let Ok(home) = std::env::var("LOCALAPPDATA") {
        let c = std::path::Path::new(&home).join("Programs").join("Python").join("Python313").join("pythonw.exe");
        if c.is_file() {
            return Some(c.to_string_lossy().into_owned());
        }
    }
    if let Ok(path) = std::env::var("PATH") {
        for d in path.split(';') {
            let d = d.trim().trim_matches('"');
            if d.is_empty() {
                continue;
            }
            let c = std::path::Path::new(d).join("pythonw.exe");
            if c.is_file() {
                return Some(c.to_string_lossy().into_owned());
            }
        }
    }
    None
}

pub fn plugin_is_ext(p: &std::path::Path) -> bool {
    matches!(
        p.extension().and_then(|s| s.to_str()).map(|s| s.to_ascii_lowercase()).as_deref(),
        Some("py") | Some("exe")
    )
}

/// 从单文件或文件夹解析出插件入口文件路径（.py / .exe）
pub fn plugin_entry_path(src: &str) -> Result<String, String> {
    let src = src.trim().trim_matches('"');
    let path = std::path::Path::new(src);
    if !path.exists() {
        return Err(format!("路径不存在：{}", src));
    }
    if path.is_dir() {
        let dir_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        for ext in ["py", "exe"] {
            let cand = path.join(format!("{}.{}", dir_name, ext));
            if cand.is_file() {
                return Ok(cand.to_string_lossy().into_owned());
            }
        }
        let mut found: Vec<String> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(path) {
            for e in rd.flatten() {
                let ep = e.path();
                if ep.is_file() && plugin_is_ext(&ep) {
                    found.push(ep.to_string_lossy().into_owned());
                }
            }
        }
        return match found.len() {
            1 => Ok(found.remove(0)),
            0 => Err("文件夹里没找到入口插件：需要与文件夹同名的 .py/.exe，或文件夹内只有一个 .py/.exe".to_string()),
            _ => Err(format!("文件夹里有多个候选插件（{} 个），请直接选择入口文件导入", found.len())),
        };
    }
    if plugin_is_ext(path) {
        Ok(path.to_string_lossy().into_owned())
    } else {
        Err("不支持的插件类型：只支持 .py 或 .exe".to_string())
    }
}

/// 登记一个插件（引用原路径，不复制文件）；新导入的插件默认关闭
pub fn plugin_add(src: &str) -> Result<String, String> {
    let entry = plugin_entry_path(src)?;
    let stem = std::path::Path::new(&entry).file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
    if stem.is_empty() {
        return Err("无法识别插件名".to_string());
    }
    if stem.eq_ignore_ascii_case("FolderRemark") {
        return Err("插件名不能与 FolderRemark 重名".to_string());
    }
    let sub = plugin_subkey(&stem);
    if let Some(old) = reg_sz_get(&sub, "Path") {
        if old.eq_ignore_ascii_case(&entry) {
            return Err(format!("插件 {} 已经导入过了", stem));
        }
        return Err(format!("已存在同名插件 {}（{}）", stem, old));
    }
    if !reg_sz_set(&sub, "Path", &entry) || !reg_dword_set(&sub, "On", 0) {
        return Err("写入插件配置失败：无法写入注册表".to_string());
    }
    Ok(stem)
}

/// 移除一个已导入插件：若处于开启先调 --quit 让插件退出，再删注册表登记（不删源文件）
pub fn plugin_remove(name: &str) -> Result<(), String> {
    let sub = plugin_subkey(name);
    let path = reg_sz_get(&sub, "Path");
    let on = reg_dword_get(&sub, "On") == Some(1);
    if on {
        if let Some(p) = path {
            plugin_quit(&p);
        }
    }
    unsafe {
        let wsub = wide(&sub);
        let rc = RegDeleteTreeW(HKEY_CURRENT_USER, wsub.as_ptr());
        if rc != 0 {
            return Err(format!("移除插件失败（注册表错误 {}）", rc));
        }
    }
    Ok(())
}

/// 列出已导入插件（读注册表，检查入口文件是否还在）
pub fn plugin_list() -> Vec<Plugin> {
    let mut names: Vec<String> = Vec::new();
    let wsub = wide(PLUGINS_SUBKEY_ROOT);
    unsafe {
        let mut hk: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, 0x20019, &mut hk) != 0 {
            return Vec::new();
        }
        let mut idx = 0u32;
        loop {
            let mut buf = [0u16; 256];
            let mut len = buf.len() as u32;
            let rc = RegEnumKeyExW(hk, idx, buf.as_mut_ptr(), &mut len, null_mut(), null_mut(), null_mut(), null_mut());
            if rc != 0 {
                break;
            }
            names.push(String::from_utf16_lossy(&buf[..len as usize]));
            idx += 1;
        }
        RegCloseKey(hk);
    }
    names.sort();
    let mut out = Vec::new();
    for name in names {
        let sub = plugin_subkey(&name);
        if let Some(path) = reg_sz_get(&sub, "Path") {
            let on = reg_dword_get(&sub, "On") == Some(1);
            let missing = !std::path::Path::new(&path).is_file();
            out.push(Plugin { name, path, on, missing });
        }
    }
    out
}

/// 返回 (启动程序, 是否 Python 脚本)
pub fn plugin_program(path: &str) -> Result<(String, bool), String> {
    let ext = std::path::Path::new(path)
        .extension().and_then(|s| s.to_str()).map(|s| s.to_ascii_lowercase()).unwrap_or_default();
    if ext == "py" {
        find_pythonw().map(|p| (p, true)).ok_or_else(|| "找不到 pythonw.exe，无法运行 Python 插件".to_string())
    } else if ext == "exe" {
        Ok((path.to_string(), false))
    } else {
        Err("不支持的插件类型：只支持 .py 或 .exe".to_string())
    }
}

pub fn plugin_spawn(path: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let (prog, is_py) = plugin_program(path)?;
    let mut cmd = std::process::Command::new(&prog);
    if is_py {
        cmd.arg(path);
    }
    cmd.creation_flags(0x0800_0000 /*CREATE_NO_WINDOW*/);
    cmd.spawn().map(|_| ()).map_err(|e| format!("启动插件失败：{}", e))
}

/// 让插件自行退出（插件约定支持 --quit 参数，如 ArkeNoteHint）
pub fn plugin_quit(path: &str) {
    use std::os::windows::process::CommandExt;
    if let Ok((prog, is_py)) = plugin_program(path) {
        let mut cmd = std::process::Command::new(&prog);
        if is_py {
            cmd.arg(path);
        }
        cmd.arg("--quit");
        cmd.creation_flags(0x0800_0000);
        let _ = cmd.spawn();
    }
}

/// 开机自启时拉起所有处于开启状态的插件
pub fn plugin_start_enabled() {
    for p in plugin_list() {
        if p.on && !p.missing {
            let _ = plugin_spawn(&p.path);
        }
    }
}

/// 一次性迁移旧版：把旧的 Run\ArkeNoteHint 或兄弟目录里的 ArkeNoteHint.py 登记为插件；
/// 旧的独立 Run 项不再使用（插件开机自启统一由 FolderRemark --startup 负责）。
pub fn plugin_migrate_legacy(exe_dir: &str) {
    let sub = plugin_subkey("ArkeNoteHint");
    let legacy_run = reg_run_get("ArkeNoteHint");
    if reg_sz_get(&sub, "Path").is_none() {
        let mut cand: Option<String> = None;
        if let Some(cmd) = &legacy_run {
            // 命令形如 "<pythonw>" "<script.py>"：取最后一个存在的 .py/.exe（跳过解释器）
            for seg in cmd.split('"') {
                let seg = seg.trim();
                let low = seg.to_ascii_lowercase();
                if (low.ends_with(".py") || low.ends_with(".exe")) && std::path::Path::new(seg).is_file() {
                    cand = Some(seg.to_string());
                }
            }
        }
        if cand.is_none() {
            if let Some(p) = std::path::Path::new(exe_dir).parent() {
                let s = p.join("ArkeNoteHint").join("ArkeNoteHint.py");
                if s.is_file() {
                    cand = Some(s.to_string_lossy().into_owned());
                }
            }
        }
        if let Some(entry) = cand {
            if reg_sz_set(&sub, "Path", &entry) {
                reg_dword_set(&sub, "On", if legacy_run.is_some() { 1 } else { 0 });
            }
        }
    }
    if legacy_run.is_some() {
        reg_run_delete("ArkeNoteHint");
    }
}

/// 旧版 ExplorerNoteHint 外部插件已内置：停止其进程并清掉插件登记
pub fn remove_legacy_hint_plugin() {
    let sub = plugin_subkey(HINT_PLUGIN_NAME);
    if let Some(p) = reg_sz_get(&sub, "Path") {
        if std::path::Path::new(&p).is_file() {
            plugin_quit(&p);
        }
    }
    let w = wide(&sub);
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, w.as_ptr()); }
}

