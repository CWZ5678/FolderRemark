use crate::*;

pub fn normalize_entry(s: &str) -> String {
    s.trim().trim_matches('"').trim_end_matches('\\').to_ascii_lowercase()
}

pub fn expand_env_wide(s: &str) -> String {
    let w = wide(s);
    let mut buf = vec![0u16; 1024];
    let n = unsafe { ExpandEnvironmentStringsW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) };
    if n > 0 && (n as usize) <= buf.len() {
        String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)])
    } else {
        s.to_string()
    }
}

pub fn folder_title_name(folder: &str) -> String {
    let t = folder.trim_end_matches('\\');
    std::path::Path::new(t).file_name().and_then(|s| s.to_str()).filter(|s| !s.is_empty()).unwrap_or(t).to_string()
}

pub fn fmt_file_mtime(path: &str) -> String {
    if let Ok(meta) = std::fs::metadata(path) {
        if let Ok(t) = meta.modified() {
            if let Ok(dur) = t.duration_since(std::time::UNIX_EPOCH) {
                return fmt_epoch_utc8(dur.as_secs() as i64);
            }
        }
    }
    String::new()
}

/// 把 Unix 秒转为 UTC+8 可读时间字符串（Howard Hinnant 公历算法，纯 Rust 零依赖）
pub fn fmt_epoch_utc8(secs: i64) -> String {
    let s = secs + 8 * 3600;
    let days = s.div_euclid(86400);
    let sod = s.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02} {:02}:{:02}", year, m, d, sod / 3600, (sod % 3600) / 60)
}

