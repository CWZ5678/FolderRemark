use crate::*;

/// 把 "v1.3" / "1.3.0" 之类版本号解析为 (主, 次, 修订)，失败返回 None
pub fn parse_version(s: &str) -> Option<(u32, u32, u32)> {
    let t = s.trim().trim_start_matches(|c: char| c == 'v' || c == 'V');
    let t = t.split(|c: char| !c.is_ascii_digit() && c != '.').next().unwrap_or("");
    let mut it = t.split('.').filter(|x| !x.is_empty());
    let a = it.next()?.parse::<u32>().ok()?;
    let b = it.next().unwrap_or("0").parse::<u32>().ok()?;
    let c = it.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((a, b, c))
}

/// latest 是否比 current 新
pub fn version_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// 从 VERSION 文件内容提取版本号（取首个非空行）
pub fn parse_version_file(text: &str) -> Option<String> {
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        return parse_version(t).map(|_| t.to_string());
    }
    None
}

/// 后台线程：下载 VERSION 文件并通知主线程。hwnd 用 usize 传递，版本字符串用裸指针传递。
pub fn check_update_async(hwnd_raw: usize) {
    let tmp = std::env::temp_dir().join("FolderRemark_VERSION.txt");
    let file = wide(&tmp.to_string_lossy());
    let mut latest: Option<String> = None;
    for url in [UPDATE_URL_MIRROR, UPDATE_URL_DIRECT] {
        let u = wide(url);
        let hr = unsafe {
            URLDownloadToFileW(null_mut(), u.as_ptr(), file.as_ptr(), 0, null_mut())
        };
        if hr != 0 {
            continue;
        }
        if let Ok(bytes) = std::fs::read(&tmp) {
            let text = String::from_utf8_lossy(&bytes);
            if let Some(v) = parse_version_file(&text) {
                latest = Some(v);
                break;
            }
        }
    }
    let _ = std::fs::remove_file(&tmp);
    let ptr = match latest {
        Some(v) => Box::into_raw(Box::new(v)) as *mut c_void,
        None => null_mut(),
    };
    unsafe {
        PostMessageW(hwnd_raw as HWND, WM_APP_UPDATE, 1, ptr as isize);
    }
}

pub fn start_update_check(st: &mut State) {
    if st.update_busy {
        return;
    }
    st.update_busy = true;
    st.status = "正在检查更新…".to_string();
    st.status_ok = true;
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
    let hwnd_raw = st.hwnd as usize;
    std::thread::spawn(move || check_update_async(hwnd_raw));
}

/// 更新包下载地址：优先 gh-proxy 镜像，失败回退 GitHub 直连
pub fn update_zip_urls(ver: &str) -> [String; 2] {
    let rel = format!("https://github.com/CWZ5678/FolderRemark/releases/download/v{}/{}", ver, UPDATE_PKG_NAME);
    [format!("https://hk.gh-proxy.com/{}", rel), rel]
}

/// 后台线程：下载新版 zip 并解压到临时 staging 目录，成功后通知主线程
pub fn download_update_async(hwnd_raw: usize, ver: String) {
    let tmp_zip = std::env::temp_dir().join("FolderRemark_update.zip");
    let stage = std::env::temp_dir().join("FolderRemark_update_stage");
    let _ = std::fs::remove_dir_all(&stage);
    let zip_w = wide(&tmp_zip.to_string_lossy());
    let mut ok = false;
    for url in update_zip_urls(&ver) {
        let u = wide(&url);
        let hr = unsafe { URLDownloadToFileW(null_mut(), u.as_ptr(), zip_w.as_ptr(), 0, null_mut()) };
        if hr == 0 && std::fs::metadata(&tmp_zip).map(|m| m.len() > 1000).unwrap_or(false) {
            ok = true;
            break;
        }
    }
    if ok {
        let script = format!(
            "$ErrorActionPreference='Stop'; Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
            tmp_zip.to_string_lossy().replace('\'', "''"),
            stage.to_string_lossy().replace('\'', "''")
        );
        let rc = run_ps_hidden(&script, "");
        if rc != 0 || !stage.join("FolderRemark.exe").is_file() {
            ok = false;
        }
    }
    let _ = std::fs::remove_file(&tmp_zip);
    let lp: isize = if ok {
        Box::into_raw(Box::new(ver)) as isize
    } else {
        0
    };
    unsafe {
        PostMessageW(hwnd_raw as HWND, WM_APP_UPDATE_PACKAGE, if ok { 1 } else { 0 }, lp);
    }
}

/// 收到后台版本检查结果：有新版则自动进入下载更新
pub fn on_update_result(st: &mut State, latest_ptr: isize) {
    st.update_busy = false;
    if latest_ptr == 0 {
        st.status = "检查更新失败：网络不可用或暂时无法访问 GitHub".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    let latest = unsafe { Box::from_raw(latest_ptr as *mut String) };
    let latest_s = (*latest).clone();
    st.update_latest = latest_s.clone();
    if version_newer(&latest_s, APP_VERSION) {
        st.update_busy = true;
        st.status = format!("发现新版本 v{}，正在下载更新…", latest_s);
        st.status_ok = true;
        let hwnd_raw = st.hwnd as usize;
        std::thread::spawn(move || download_update_async(hwnd_raw, latest_s));
    } else {
        st.status = format!("已是最新版本 v{}", APP_VERSION);
        st.status_ok = true;
    }
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
}

/// 收到更新包结果：启动 staging 目录里的新程序执行替换，然后退出当前进程
pub fn on_update_package(st: &mut State, wp: usize, lp: isize) {
    if wp == 0 || lp == 0 {
        st.update_busy = false;
        st.status = "自动更新失败：下载或解压更新包出错，可稍后重试".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    let ver = unsafe { Box::from_raw(lp as *mut String) };
    let stage = std::env::temp_dir().join("FolderRemark_update_stage");
    let stage_exe = stage.join("FolderRemark.exe");
    if !stage_exe.is_file() {
        st.update_busy = false;
        st.status = "自动更新失败：更新包中缺少主程序".to_string();
        st.status_ok = false;
        unsafe { InvalidateRect(st.hwnd, null(), 0); }
        return;
    }
    st.status = format!("新版本 v{} 已下载，正在重启并应用更新…", ver);
    st.status_ok = true;
    unsafe { InvalidateRect(st.hwnd, null(), 0); }
    let stage_s = stage.to_string_lossy().into_owned();
    let target_s = st.exe_dir.clone();
    let exe_s = st.exe.clone();
    let pid = std::process::id();
    let hwnd_raw = st.hwnd as usize;
    std::thread::spawn(move || {
        let mut cmd = std::process::Command::new(&stage_exe);
        cmd.args(["--apply-update", &stage_s, &target_s, &pid.to_string(), &exe_s]);
        let _ = cmd.spawn();
        std::thread::sleep(std::time::Duration::from_millis(150));
        unsafe { PostMessageW(hwnd_raw as HWND, WM_APP_DESTROY, 0, 0); }
    });
}

/// 递归复制目录内容（覆盖目标同名文件）；文件被短暂占用时重试
pub fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &to)?;
        } else {
            let mut last: Option<std::io::Error> = None;
            for _ in 0..30 {
                match std::fs::copy(entry.path(), &to) {
                    Ok(_) => {
                        last = None;
                        break;
                    }
                    Err(e) => {
                        last = Some(e);
                        std::thread::sleep(std::time::Duration::from_millis(200));
                    }
                }
            }
            if let Some(e) = last {
                return Err(e);
            }
        }
    }
    Ok(())
}

/// 更新辅助进程（新版本 exe 以 --apply-update 启动）：等旧进程退出 → 覆盖安装目录 → 重启新程序
pub fn run_apply_update(args: &[String]) {
    if args.len() < 4 {
        return;
    }
    let stage = std::path::PathBuf::from(&args[1]);
    let target = std::path::PathBuf::from(&args[2]);
    let parent_pid: u32 = args[3].parse().unwrap_or(0);
    let target_exe = if args.len() >= 5 && !args[4].is_empty() {
        args[4].clone()
    } else {
        target.join("FolderRemark.exe").to_string_lossy().into_owned()
    };
    unsafe {
        if parent_pid != 0 {
            let h = OpenProcess(0x0010_0000 /*SYNCHRONIZE*/, 0, parent_pid);
            if !h.is_null() {
                WaitForSingleObject(h, 15000);
                CloseHandle(h);
            }
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(250));
    let _ = copy_dir_all(&stage, &target);
    let _ = std::process::Command::new(&target_exe).spawn();
    let _ = std::fs::remove_dir_all(&stage);
}

