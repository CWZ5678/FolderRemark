use crate::*;

pub fn decode_ini_bytes(b: &[u8]) -> String {
    if b.len() >= 2 && b[0] == 0xFF && b[1] == 0xFE {
        let u: Vec<u16> = b[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&u);
    }
    if b.len() >= 2 && b[0] == 0xFE && b[1] == 0xFF {
        let u: Vec<u16> = b[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&u);
    }
    if b.len() >= 3 && b[0] == 0xEF && b[1] == 0xBB && b[2] == 0xBF {
        return String::from_utf8_lossy(&b[3..]).into_owned();
    }
    // 无 BOM 的 UTF-16LE 兜底识别（如首行 "[.ShellClassInfo]" 呈 x\0y\0 特征）
    let m = b.len().min(200) & !1usize;
    if b.len() >= 8 && b[0] != 0 && b[1] == 0 {
        let zeros = b[1..m].iter().step_by(2).filter(|&&c| c == 0).count();
        if zeros >= (m / 4) {
            let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            return String::from_utf16_lossy(&u);
        }
    }
    if let Ok(s) = std::str::from_utf8(b) {
        return s.to_string();
    }
    // ANSI 回退
    unsafe {
        let n = MultiByteToWideChar(0, 0, b.as_ptr() as *const i8, b.len() as i32, null_mut(), 0);
        if n <= 0 {
            return String::new();
        }
        let mut buf: Vec<u16> = vec![0; n as usize];
        MultiByteToWideChar(0, 0, b.as_ptr() as *const i8, b.len() as i32, buf.as_mut_ptr(), n);
        String::from_utf16_lossy(&buf)
    }
}

pub fn encode_ini(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + text.len() * 2);
    out.push(0xFF);
    out.push(0xFE);
    for u in text.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

pub fn ini_path(dir: &str) -> String {
    format!("{}\\desktop.ini", dir.trim_end_matches('\\'))
}

pub fn read_ini(dir: &str) -> Option<String> {
    let p = ini_path(dir);
    std::fs::read(&p).ok().map(|b| decode_ini_bytes(&b))
}

pub fn key_of(line: &str) -> Option<(&str, &str)> {
    let t = line.trim();
    if t.is_empty() || t.starts_with(';') || t.starts_with('[') {
        return None;
    }
    let eq = t.find('=')?;
    Some((t[..eq].trim(), t[eq + 1..].trim()))
}

pub fn section_bounds(lines: &[String]) -> Option<(usize, usize)> {
    let mut start = None;
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t.starts_with('[') && t.ends_with(']') {
            if start.is_some() {
                return Some((start.unwrap(), i));
            }
            if t.eq_ignore_ascii_case("[.ShellClassInfo]") {
                start = Some(i);
            }
        }
    }
    start.map(|s| (s, lines.len()))
}

pub fn parse_note(ini: &str) -> String {
    let lines: Vec<String> = ini.split('\n').map(|l| l.trim_end_matches('\r').to_string()).collect();
    if let Some((s, e)) = section_bounds(&lines) {
        for l in &lines[s + 1..e] {
            if let Some((k, v)) = key_of(l) {
                if k.eq_ignore_ascii_case("InfoTip") {
                    return v.to_string();
                }
            }
        }
    }
    String::new()
}

/// 返回新的 desktop.ini 内容；None 表示文件应删除（没有其他内容了）
pub fn update_infotip(content: &str, note: Option<&str>) -> Option<String> {
    let mut lines: Vec<String> = content.split('\n').map(|l| l.trim_end_matches('\r').to_string()).collect();
    while lines.last().map(|l| l.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    match section_bounds(&lines) {
        Some((s, e)) => {
            // 移除节内所有重复 InfoTip 行（兼容系统残留多个键），并把新值插回原来的首个位置
            let mut first_pos: Option<usize> = None;
            let mut end = e;
            let mut i = s + 1;
            while i < end {
                if let Some((k, _)) = key_of(&lines[i]) {
                    if k.eq_ignore_ascii_case("InfoTip") {
                        if first_pos.is_none() { first_pos = Some(i); }
                        lines.remove(i);
                        end -= 1;
                        continue;
                    }
                }
                i += 1;
            }
            match note {
                Some(n) => {
                    let (_, e2) = section_bounds(&lines).unwrap();
                    let entry = format!("InfoTip={}", n);
                    let pos = first_pos.unwrap_or(e2).min(lines.len());
                    lines.insert(pos, entry);
                }
                None => {
                    if let Some((s2, e2)) = section_bounds(&lines) {
                        let has_body = lines[s2 + 1..e2].iter().any(|l| !l.trim().is_empty());
                        if !has_body {
                            lines.drain(s2..e2);
                        }
                    }
                    while lines.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
                        lines.pop();
                    }
                    if lines.iter().all(|l| l.trim().is_empty()) {
                        return None;
                    }
                }
            }
        }
        None => {
            if let Some(n) = note {
                if !lines.is_empty() {
                    lines.push(String::new());
                }
                lines.push("[.ShellClassInfo]".to_string());
                lines.push(format!("InfoTip={}", n));
            } else {
                if lines.iter().all(|l| l.trim().is_empty()) {
                    return None;
                }
            }
        }
    }
    let mut out = lines.join("\r\n");
    out.push_str("\r\n");
    Some(out)
}

pub fn notify_shell(dir: &str) {
    unsafe {
        let w = wide(dir);
        // SHCNE_UPDATEITEM = 0x2000, SHCNF_PATHW = 0x0005, SHCNF_FLUSH = 0x1000
        SHChangeNotify(0x2000, 0x0005 | 0x1000, w.as_ptr() as *const c_void, null());
        // 顺便通知父目录刷新
        let trimmed = dir.trim_end_matches('\\');
        if let Some(pos) = trimmed.rfind('\\') {
            let parent = if pos <= 2 { &trimmed[..pos + 1] } else { &trimmed[..pos] };
            let pw = wide(parent);
            SHChangeNotify(0x1000, 0x0005 | 0x1000, pw.as_ptr() as *const c_void, null()); // SHCNE_UPDATEDIR
        }
    }
}

pub fn sanitize_note(note: &str) -> String {
    let single: String = note.chars().map(|c| if c == '\r' || c == '\n' || c == '\t' { ' ' } else { c }).collect();
    let collapsed = single.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.trim().to_string()
}

pub fn dir_is_valid(dir: &str) -> bool {
    let w = wide(dir);
    unsafe {
        let a = GetFileAttributesW(w.as_ptr());
        a != INVALID_FILE_ATTRS && (a & FILE_ATTR_DIRECTORY) != 0
    }
}

/// 写入备注（note 为空等同于删除）
/// 写文件走同目录临时文件 + 原子替换，保留 desktop.ini 原有属性（只叠隐藏/系统）；
/// 删除后在 desktop.ini 已无其他内容时撤掉本程序为显示备注加的文件夹只读位；检查所有属性/删除返回值。
pub fn set_folder_note(dir: &str, note: &str) -> Result<(), String> {
    let dir = dir.trim_matches('"').trim().trim_end_matches('\\').to_string();
    let dir = if dir.len() == 2 && dir.ends_with(':') { format!("{}\\", dir) } else { dir };
    if !dir_is_valid(&dir) {
        return Err(format!("文件夹不存在或不是目录：\n{}", dir));
    }
    let note = sanitize_note(note);
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(format!("备注太长：{} 字（上限 {} 字）", note.chars().count(), MAX_NOTE_CHARS));
    }
    let existing = read_ini(&dir).unwrap_or_default();
    let new_content = update_infotip(&existing, if note.is_empty() { None } else { Some(&note) });
    let ini = ini_path(&dir);
    let wini = wide(&ini);
    let wdir = wide(&dir);
    unsafe {
        match new_content {
            Some(content) => {
                let old_attrs = GetFileAttributesW(wini.as_ptr());
                let had_old = old_attrs != INVALID_FILE_ATTRS;
                // 保留原文件属性（压缩/加密/稀疏等），只去掉 NORMAL/DIRECTORY 并叠加隐藏+系统
                let base_attrs = if had_old { old_attrs & !FILE_ATTR_DIRECTORY } else { 0 };
                let target_attrs = (base_attrs & !FILE_ATTR_NORMAL) | FILE_ATTR_HIDDEN | FILE_ATTR_SYSTEM;
                let tmp = format!("{}.frtmp", ini);
                let wtmp = wide(&tmp);
                // 清理上次异常残留的临时文件（忽略失败）
                let _ = DeleteFileW(wtmp.as_ptr());
                let bytes = encode_ini(&content);
                if let Err(e) = std::fs::write(&tmp, &bytes) {
                    let _ = DeleteFileW(wtmp.as_ptr());
                    return Err(format!("写入 desktop.ini 失败：{}", e));
                }
                if SetFileAttributesW(wtmp.as_ptr(), target_attrs) == 0 {
                    let err = std::io::Error::last_os_error();
                    let _ = DeleteFileW(wtmp.as_ptr());
                    return Err(format!("设置 desktop.ini 属性失败：{}", err));
                }
                // 旧文件若是只读，先临时去掉只读位，否则无法替换
                if had_old && (old_attrs & FILE_ATTR_READONLY) != 0 {
                    let _ = SetFileAttributesW(wini.as_ptr(), base_attrs & !FILE_ATTR_READONLY);
                }
                if let Err(e) = std::fs::rename(&tmp, &ini) {
                    let _ = DeleteFileW(wtmp.as_ptr());
                    if had_old && (old_attrs & FILE_ATTR_READONLY) != 0 {
                        let _ = SetFileAttributesW(wini.as_ptr(), base_attrs);
                    }
                    return Err(format!("替换 desktop.ini 失败：{}", e));
                }
                if SetFileAttributesW(wini.as_ptr(), target_attrs) == 0 {
                    return Err(format!("设置 desktop.ini 属性失败：{}", std::io::Error::last_os_error()));
                }
                // 文件夹需要只读属性，Explorer 才认这个自定义信息
                let da = GetFileAttributesW(wdir.as_ptr());
                if da != INVALID_FILE_ATTRS && (da & FILE_ATTR_READONLY) == 0 {
                    if SetFileAttributesW(wdir.as_ptr(), da | FILE_ATTR_READONLY) == 0 {
                        return Err(format!("设置文件夹属性失败：{}", std::io::Error::last_os_error()));
                    }
                }
            }
            None => {
                let a = GetFileAttributesW(wini.as_ptr());
                if a != INVALID_FILE_ATTRS {
                    let cleared = (a & !(FILE_ATTR_HIDDEN | FILE_ATTR_SYSTEM | FILE_ATTR_READONLY | FILE_ATTR_DIRECTORY)) | FILE_ATTR_NORMAL;
                    let _ = SetFileAttributesW(wini.as_ptr(), cleared);
                    if DeleteFileW(wini.as_ptr()) == 0 {
                        let err = std::io::Error::last_os_error();
                        if err.raw_os_error() != Some(2 /*ERROR_FILE_NOT_FOUND*/) {
                            let _ = SetFileAttributesW(wini.as_ptr(), a & !FILE_ATTR_DIRECTORY);
                            return Err(format!("删除 desktop.ini 失败：{}", err));
                        }
                    } else {
                        // desktop.ini 已整个删除（无其他内容）：撤掉文件夹只读位
                        let da = GetFileAttributesW(wdir.as_ptr());
                        if da != INVALID_FILE_ATTRS && (da & FILE_ATTR_READONLY) != 0 {
                            if SetFileAttributesW(wdir.as_ptr(), da & !FILE_ATTR_READONLY) == 0 {
                                return Err(format!("备注已删除，但恢复文件夹属性失败：{}", std::io::Error::last_os_error()));
                            }
                        }
                    }
                }
            }
        }
        notify_shell(&dir);
    }
    Ok(())
}

pub fn delete_folder_note(dir: &str) -> Result<(), String> {
    set_folder_note(dir, "")
}

/// 判断是否为 Windows 系统自带的 InfoTip 资源引用（如 @%SystemRoot%\system32\shell32.dll,-21798）
pub fn is_system_infotip_ref(s: &str) -> bool {
    let t = s.trim();
    t.starts_with('@') && t.to_ascii_lowercase().contains(".dll")
}

pub fn get_folder_note(dir: &str) -> String {
    read_ini(dir).map(|s| {
        let n = parse_note(&s);
        if is_system_infotip_ref(&n) { String::new() } else { n }
    }).unwrap_or_default()
}


