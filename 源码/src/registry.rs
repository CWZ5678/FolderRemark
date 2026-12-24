use crate::*;

pub fn reg_key_exists(sub: &str) -> bool {
    let wsub = wide(sub);
    let mut hk: HKEY = null_mut();
    unsafe {
        let rc = RegOpenKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, 0x20019, &mut hk);
        if rc == 0 {
            RegCloseKey(hk);
            true
        } else {
            false
        }
    }
}

pub fn reg_set_str(hk: HKEY, name: Option<&str>, value: &str) -> i32 {
    let wv = wide(value);
    let (ptr, len): (*const u8, u32) = (wv.as_ptr() as *const u8, ((wv.len() - 1) * 2) as u32);
    unsafe {
        match name {
            Some(n) => {
                let wn = wide(n);
                RegSetValueExW(hk, wn.as_ptr(), 0, 1, ptr, len)
            }
            None => RegSetValueExW(hk, null(), 0, 1, ptr, len),
        }
    }
}

/// 读 HKCU 下的 DWORD 值；不存在或读取失败返回 None
pub fn reg_dword_get(sub: &str, name: &str) -> Option<u32> {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut ty: u32 = 0;
        let mut val: u32 = 0;
        let mut size: u32 = std::mem::size_of::<u32>() as u32;
        let rc = RegGetValueW(
            HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), 0x10 /*RRF_RT_REG_DWORD*/,
            &mut ty, &mut val as *mut u32 as *mut c_void, &mut size,
        );
        if rc == 0 && size == 4 { Some(val) } else { None }
    }
}

/// 写 HKCU 下的 DWORD 值（覆盖）
pub fn reg_dword_set(sub: &str, name: &str, value: u32) -> bool {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut hk: HKEY = null_mut();
        let rc = RegCreateKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, null(), 0, 0x0002, null(), &mut hk, null_mut());
        if rc != 0 {
            return false;
        }
        let rc = RegSetValueExW(hk, wn.as_ptr(), 0, 4 /*REG_DWORD*/, &value as *const u32 as *const u8, 4);
        RegCloseKey(hk);
        rc == 0
    }
}

pub fn reg_dword_delete(sub: &str, name: &str) -> bool {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut hk: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, 0x0002, &mut hk) != 0 {
            return false;
        }
        let rc = RegDeleteValueW(hk, wn.as_ptr());
        RegCloseKey(hk);
        rc == 0
    }
}

/// 内置「资源管理器悬停备注卡片」开关（自身设置缺省为开）
pub fn note_card_on() -> bool {
    reg_dword_get(SETTINGS_SUBKEY, REG_VALUE_NOTE_CARD) != Some(0)
}

/// 读 HKCU 下 REG_SZ 值
pub fn reg_sz_get(sub: &str, name: &str) -> Option<String> {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut ty: u32 = 0;
        let mut size: u32 = 0;
        let flags = 0x2 | 0x4; // RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ
        let rc = RegGetValueW(HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), flags, &mut ty, null_mut(), &mut size);
        if rc != 0 || size == 0 {
            return None;
        }
        let mut buf: Vec<u16> = vec![0; size as usize / 2 + 2];
        let mut size2 = (buf.len() * 2) as u32;
        let rc = RegGetValueW(HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), flags, &mut ty, buf.as_mut_ptr() as *mut c_void, &mut size2);
        if rc != 0 {
            return None;
        }
        let len = (size2 as usize / 2).saturating_sub(1);
        let s = String::from_utf16_lossy(&buf[..len.min(buf.len())]);
        if s.trim().is_empty() { None } else { Some(s) }
    }
}

/// 写 HKCU 下 REG_SZ 值（新建/覆盖）
pub fn reg_sz_set(sub: &str, name: &str, value: &str) -> bool {
    let wsub = wide(sub);
    unsafe {
        let mut hk: HKEY = null_mut();
        let rc = RegCreateKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, null(), 0, 0x0002, null(), &mut hk, null_mut());
        if rc != 0 {
            return false;
        }
        let rc = reg_set_str(hk, Some(name), value);
        RegCloseKey(hk);
        rc == 0
    }
}

/// 保存/删除备注后是否关闭窗口（自身设置缺省为开，保持原有行为）
pub fn close_after_save_on() -> bool {
    reg_dword_get(SETTINGS_SUBKEY, REG_VALUE_CLOSE_AFTER_SAVE) != Some(0)
}

pub fn hover_delay_ms() -> u32 {
    match reg_dword_get(SETTINGS_SUBKEY, REG_VALUE_HOVER_DELAY) {
        Some(v) if (HOVER_DELAY_MIN..=HOVER_DELAY_MAX).contains(&v) => v,
        _ => HOVER_DELAY_DEFAULT,
    }
}

pub fn reg_str_any(sub: &str, name: &str) -> Option<String> {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut ty: u32 = 0;
        let mut size: u32 = 0;
        let mut rc = RegGetValueW(HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), 0x2 | 0x4, &mut ty, null_mut(), &mut size);
        if rc != 0 || size == 0 {
            return None;
        }
        let mut buf: Vec<u16> = vec![0; size as usize / 2 + 2];
        let mut sz2 = (buf.len() * 2) as u32;
        rc = RegGetValueW(HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), 0x2 | 0x4, &mut ty, buf.as_mut_ptr() as *mut c_void, &mut sz2);
        if rc != 0 {
            return None;
        }
        let n = (sz2 as usize / 2).min(buf.len());
        Some(String::from_utf16_lossy(&buf[..n]).trim_end_matches('\0').to_string())
    }
}


/// 读 HKCU 下的 REG_BINARY 值
pub fn reg_bin_get(sub: &str, name: &str) -> Option<Vec<u8>> {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut ty: u32 = 0;
        let mut size: u32 = 0;
        let rc = RegGetValueW(HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), 0x8 /*RRF_RT_REG_BINARY*/, &mut ty, null_mut(), &mut size);
        if rc != 0 || size == 0 || size > 32 * 1024 * 1024 {
            return None;
        }
        let mut buf: Vec<u8> = vec![0u8; size as usize];
        let mut size2 = size;
        let rc2 = RegGetValueW(HKEY_CURRENT_USER, wsub.as_ptr(), wn.as_ptr(), 0x8, &mut ty, buf.as_mut_ptr() as *mut c_void, &mut size2);
        if rc2 != 0 {
            return None;
        }
        buf.truncate(size2 as usize);
        Some(buf)
    }
}

/// 写 HKCU 下的 REG_BINARY 值（紧凑二进制存储撤销日志、快照、钉住列表，不产生任何额外文件）
pub fn reg_bin_set(sub: &str, name: &str, data: &[u8]) -> bool {
    let wsub = wide(sub);
    let wn = wide(name);
    unsafe {
        let mut hk: HKEY = null_mut();
        if RegCreateKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, null(), 0, 0x0002, null(), &mut hk, null_mut()) != 0 {
            return false;
        }
        let rc = RegSetValueExW(hk, wn.as_ptr(), 0, 3 /*REG_BINARY*/, if data.is_empty() { null() } else { data.as_ptr() }, data.len() as u32);
        RegCloseKey(hk);
        rc == 0
    }
}