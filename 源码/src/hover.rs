use crate::*;

pub static HOVER_NOTE_ON: AtomicBool = AtomicBool::new(false);

pub fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn url_to_path(url: &str) -> Option<String> {
    let low = url.to_ascii_lowercase();
    if !low.starts_with("file:") {
        return None;
    }
    let mut rest = &url[5..];
    let unc = rest.starts_with("//") && !rest.starts_with("///");
    if rest.starts_with("///") {
        rest = &rest[2..];
    } else if rest.starts_with("//") {
        rest = &rest[1..];
    }
    let dec = pct_decode(rest);
    let mut path = if unc {
        format!("\\\\{}", dec.trim_start_matches('/').replace('/', "\\"))
    } else {
        let d = if dec.starts_with('/') && dec.len() >= 3 && dec.as_bytes()[2] == b':' { &dec[1..] } else { dec.as_str() };
        d.replace('/', "\\")
    };
    while path.len() > 3 && path.ends_with('\\') {
        path.pop();
    }
    if path.ends_with(':') {
        path.push('\\');
    }
    Some(path)
}

pub fn strip_pin_label(label: &str) -> String {
    let t = label.trim();
    if t.ends_with(')') {
        if let Some(pos) = t.rfind('(') {
            let inside = t[pos + 1..t.len() - 1].trim().to_lowercase();
            if inside.starts_with("已固定") || inside.starts_with("pinned") {
                return t[..pos].trim().to_string();
            }
        }
    }
    t.to_string()
}

pub fn drive_root_of(label: &str) -> Option<String> {
    let b = label.as_bytes();
    for i in 0..b.len() {
        if b[i] == b'(' && i + 3 < b.len() && b[i + 1].is_ascii_alphabetic() && b[i + 2] == b':' && b[i + 3] == b')' {
            return Some(format!("{}:\\", (b[i + 1] as char).to_ascii_uppercase()));
        }
    }
    if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        return Some(format!("{}:\\", (b[0] as char).to_ascii_uppercase()));
    }
    None
}

pub struct HoverCache {
    pub known: HashMap<String, String>,
    pub known_t: Option<Instant>,
    pub quick: HashMap<String, String>,
    pub quick_t: Option<Instant>,
    pub win_cache: HashMap<usize, (Instant, Option<String>)>,
    pub note_cache: HashMap<String, (u64, Instant, String)>,
    pub shell: *mut c_void,
}

pub fn refresh_known(cache: &mut HoverCache) {
    if let Some(t) = cache.known_t {
        if t.elapsed() < Duration::from_secs(30) {
            return;
        }
    }
    let mut mp: HashMap<String, String> = HashMap::new();
    let sub = r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";
    let pairs: [(&str, &[&str]); 5] = [
        ("Desktop", &["Desktop", "桌面"]),
        ("Personal", &["Documents", "文档"]),
        ("My Pictures", &["Pictures", "图片"]),
        ("My Music", &["Music", "音乐"]),
        ("My Video", &["Videos", "视频"]),
    ];
    for (val, names) in pairs {
        if let Some(p) = reg_str_any(sub, val) {
            let p = expand_env_wide(&p);
            if std::path::Path::new(&p).is_dir() {
                for n in names {
                    mp.insert(n.to_lowercase(), p.clone());
                }
            }
        }
    }
    if let Some(p) = reg_str_any(sub, "{374DE290-123F-4565-9164-39C4925E467B}") {
        let p = expand_env_wide(&p);
        if std::path::Path::new(&p).is_dir() {
            mp.insert("downloads".to_string(), p.clone());
            mp.insert("下载".to_string(), p);
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        let fallback: [(&[&str], &str); 6] = [
            (&["Desktop", "桌面"], "Desktop"),
            (&["Downloads", "下载"], "Downloads"),
            (&["Documents", "文档"], "Documents"),
            (&["Pictures", "图片"], "Pictures"),
            (&["Music", "音乐"], "Music"),
            (&["Videos", "视频"], "Videos"),
        ];
        for (names, rel) in fallback {
            let p = std::path::Path::new(&home).join(rel);
            if p.is_dir() {
                let s = p.to_string_lossy().into_owned();
                for n in names {
                    mp.entry(n.to_lowercase()).or_insert_with(|| s.clone());
                }
            }
        }
    }
    cache.known = mp;
    cache.known_t = Some(Instant::now());
}

pub fn refresh_quick(cache: &mut HoverCache) {
    if let Some(t) = cache.quick_t {
        if t.elapsed() < Duration::from_secs(10) {
            return;
        }
    }
    let mut mp: HashMap<String, String> = HashMap::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        let f = std::path::Path::new(&appdata).join(r"Microsoft\Windows\Recent\AutomaticDestinations\f01b4d95cf55d32a.automaticDestinations-ms");
        if let Ok(data) = std::fs::read(&f) {
            let s = utf16le_lossy(&data);
            let chars: Vec<char> = s.chars().collect();
            let mut i = 0usize;
            while i + 3 < chars.len() {
                let c0 = chars[i];
                if c0.is_ascii_alphabetic() && chars[i + 1] == ':' && chars[i + 2] == '\\' {
                    let mut j = i + 3;
                    let mut p = String::new();
                    p.push(c0);
                    p.push(':');
                    p.push('\\');
                    while j < chars.len() && p.chars().count() < 221 {
                        let c = chars[j];
                        if c == '\0' || c == '\r' || c == '\n' || c == '"' || c == '<' || c == '>' || c == '|' || c == '*' || c == '?' {
                            break;
                        }
                        p.push(c);
                        j += 1;
                    }
                    let trimmed = p.trim_end_matches('\\').to_string();
                    i = j.max(i + 1);
                    if trimmed.chars().count() < 4 {
                        continue;
                    }
                    let path = std::path::Path::new(&trimmed);
                    if !path.is_dir() {
                        continue;
                    }
                    if let Some(base) = path.file_name().and_then(|x| x.to_str()) {
                        let k = base.to_lowercase();
                        if !k.is_empty() {
                            mp.entry(k).or_insert_with(|| trimmed.clone());
                        }
                    }
                } else {
                    i += 1;
                }
            }
        }
    }
    cache.quick = mp;
    cache.quick_t = Some(Instant::now());
}

pub fn resolve_tree(names: &[String], cache: &mut HoverCache) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    refresh_known(cache);
    let mut path: Option<String> = None;
    for raw in names {
        let mut label = raw.trim().to_string();
        if label.is_empty() {
            continue;
        }
        if path.is_none() && matches!(label.as_str(), "此电脑" | "This PC" | "桌面" | "Desktop" | "主文件夹" | "Home" | "图库" | "Gallery" | "网络" | "Network" | "OneDrive") {
            continue;
        }
        label = strip_pin_label(&label);
        if label.is_empty() {
            continue;
        }
        if path.is_none() {
            if let Some(d) = drive_root_of(&label) {
                path = Some(d);
                continue;
            }
            let key = label.to_lowercase();
            if let Some(kp) = cache.known.get(&key).cloned() {
                if std::path::Path::new(&kp).is_dir() {
                    path = Some(kp);
                    continue;
                }
            }
            refresh_quick(cache);
            if let Some(qp) = cache.quick.get(&key).cloned() {
                if std::path::Path::new(&qp).is_dir() {
                    path = Some(qp);
                    continue;
                }
            }
            return None;
        } else {
            let base = path.clone().unwrap_or_default();
            let nxt = std::path::Path::new(&base).join(&label);
            if nxt.is_dir() {
                path = Some(nxt.to_string_lossy().into_owned());
            } else {
                return None;
            }
        }
    }
    match path {
        Some(p) if std::path::Path::new(&p).is_dir() => Some(p),
        _ => None,
    }
}

pub fn window_folder_path(hwnd: usize, cache: &mut HoverCache) -> Option<String> {
    if let Some((t, p)) = cache.win_cache.get(&hwnd) {
        if t.elapsed() < Duration::from_secs(5) {
            return p.clone();
        }
    }
    let mut path: Option<String> = None;
    unsafe {
        if cache.shell.is_null() {
            let mut p: *mut c_void = null_mut();
            let hr = CoCreateInstance(&CLSID_SHELL_APP, null_mut(), 0x17, &IID_IDISPATCH, &mut p);
            if hr >= 0 {
                cache.shell = p;
            }
        }
        if !cache.shell.is_null() {
            if let Some(mut wv) = disp_invoke(cache.shell, "Windows", &[], 3) {
                let wptr = if wv.vt == 9 { wv.data[0] as *mut c_void } else { null_mut() };
                if !wptr.is_null() {
                    let mut cnt = 0i64;
                    if let Some(mut cv) = disp_invoke(wptr, "Count", &[], 3) {
                        cnt = variant_int(&cv).unwrap_or(0);
                        VariantClear(&mut cv);
                    }
                    for i in 0..cnt {
                        let arg = variant_i4(i as i32);
                        if let Some(mut item) = disp_invoke(wptr, "Item", &[arg], 3) {
                            let iptr = if item.vt == 9 { item.data[0] as *mut c_void } else { null_mut() };
                            if !iptr.is_null() {
                                let mut wh: i64 = 0;
                                if let Some(mut hv) = disp_invoke(iptr, "HWND", &[], 3) {
                                    wh = variant_int(&hv).unwrap_or(0);
                                    VariantClear(&mut hv);
                                }
                                if wh != 0 && (wh as u64 & 0xFFFF_FFFF) == (hwnd as u64 & 0xFFFF_FFFF) {
                                    if let Some(mut uv) = disp_invoke(iptr, "LocationURL", &[], 3) {
                                        if let Some(u) = variant_bstr_value(&uv) {
                                            path = url_to_path(&u);
                                        }
                                        VariantClear(&mut uv);
                                    }
                                }
                            }
                            VariantClear(&mut item);
                        }
                        if path.is_some() {
                            break;
                        }
                    }
                }
                VariantClear(&mut wv);
            }
        }
    }
    if let Some(ref p) = path {
        if !std::path::Path::new(p).is_dir() {
            path = None;
        }
    }
    cache.win_cache.insert(hwnd, (Instant::now(), path.clone()));
    if cache.win_cache.len() > 64 {
        cache.win_cache.clear();
    }
    path
}

pub fn resolve_list(name: &str, hwnd: usize, cache: &mut HoverCache) -> Option<String> {
    let nm = name.trim();
    if nm.is_empty() {
        return None;
    }
    let base = window_folder_path(hwnd, cache)?;
    let mut cands: Vec<String> = vec![nm.to_string()];
    if let Some(pos) = nm.find(',') {
        cands.push(nm[..pos].trim().to_string());
    }
    for c in cands {
        if c.is_empty() {
            continue;
        }
        let p = std::path::Path::new(&base).join(&c);
        if p.is_dir() {
            return Some(p.to_string_lossy().into_owned());
        }
    }
    None
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileAttrData {
    pub attrs: u32,
    pub ctime: [u32; 2],
    pub atime: [u32; 2],
    pub wtime: [u32; 2],
    pub size_hi: u32,
    pub size_lo: u32,
}

/// desktop.ini 变更戳：0 表示文件不存在，非 0 为修改时间/大小组合哈希。
pub fn folder_note_stamp(folder: &str) -> u64 {
    let p = wide(&ini_path(folder));
    let mut d = FileAttrData { attrs: 0, ctime: [0; 2], atime: [0; 2], wtime: [0; 2], size_hi: 0, size_lo: 0 };
    unsafe {
        if GetFileAttributesExW(p.as_ptr(), 0, &mut d as *mut FileAttrData as *mut c_void) == 0 {
            return 0;
        }
    }
    let mt = ((d.wtime[1] as u64) << 32) | (d.wtime[0] as u64);
    (mt ^ (d.size_lo as u64).rotate_left(23)) | 1
}

pub fn folder_note_cached(folder: &str, cache: &mut HoverCache) -> Option<String> {
    // 1 秒内的纯内存命中：零 syscall、零文件读取
    if let Some((_, checked, n)) = cache.note_cache.get(folder) {
        if checked.elapsed() < Duration::from_secs(1) {
            return if n.is_empty() { None } else { Some(n.clone()) };
        }
    }
    let stamp = folder_note_stamp(folder);
    if let Some((old_stamp, checked, n)) = cache.note_cache.get_mut(folder) {
        if *old_stamp == stamp {
            *checked = Instant::now();
            return if n.is_empty() { None } else { Some(n.clone()) };
        }
    }
    let note = if stamp == 0 { String::new() } else { get_folder_note(folder) };
    cache.note_cache.insert(folder.to_string(), (stamp, Instant::now(), note.clone()));
    if cache.note_cache.len() > 512 {
        cache.note_cache.clear();
    }
    if note.is_empty() { None } else { Some(note) }
}

pub struct HoverCardState {
    pub font_px: u32,
    pub text: String,
    pub folder: String,
    pub note_raw: String,
    pub tags: Vec<String>,
    pub stats_text: String,
    pub stale_text: String,
    pub card_sig: String,
    pub dismissed_folder: Option<String>,
    pub visible: bool,
    pub pad_x: i32,
    pub pad_y: i32,
    pub scale: f32,
    pub font: HFONT,
    pub font_small: HFONT,
    pub dark: bool,
    pub body_top: i32,
    pub body_h: i32,
    pub tags_top: i32,
    pub tags_h: i32,
    pub stats_top: i32,
    pub stats_h: i32,
    pub stale_top: i32,
    pub stale_h: i32,
    pub actions_top: i32,
    pub actions_h: i32,
    pub btn_hover: u8,
    pub copied_until: u64,
    pub track: bool,
}

/// 卡片底部 3 个交互按钮矩形：0 复制备注 / 1 钉住卡片 / 2 关闭
fn hover_action_rects(w: i32, st: &HoverCardState) -> [RECT; 3] {
    let pad = st.pad_x;
    let gap = ((6.0 * st.scale).round() as i32).max(3);
    let inner = (w - pad * 2).max(60);
    let bw = ((inner - gap * 2) / 3).max(24);
    let bh = st.actions_h.max(20);
    let top = st.actions_top;
    let l0 = pad;
    let l1 = l0 + bw + gap;
    let l2 = l1 + bw + gap;
    [
        RECT { left: l0, top, right: l0 + bw, bottom: top + bh },
        RECT { left: l1, top, right: l1 + bw, bottom: top + bh },
        RECT { left: l2, top, right: l2 + bw, bottom: top + bh },
    ]
}

fn hover_measure_line(hdc: HDC, s: &str, font: HFONT, max_w: i32) -> i32 {
    unsafe {
        let old = SelectObject(hdc, font);
        let mut rc = RECT { left: 0, top: 0, right: max_w, bottom: 0 };
        let w = wide(s);
        DrawTextW(hdc, w.as_ptr(), -1, &mut rc, 0x0400 | 0x0800 | 0x20); // CALCRECT | NOPREFIX | SINGLELINE
        SelectObject(hdc, old);
        (rc.right - rc.left).max(1)
    }
}

pub unsafe fn hover_hide_card(card: HWND, sp: *mut HoverCardState) {
    if !card.is_null() && !sp.is_null() && (*sp).visible {
        ShowWindow(card, 0);
        (*sp).visible = false;
        (*sp).btn_hover = 0;
    }
}

pub unsafe fn hover_show_card(card: HWND, sp: *mut HoverCardState, folder: &str, note: &str, stats_text: &str, stale_text: &str, cx: i32, cy: i32, scale: f32) {
    let cfg = card_cfg_cached();
    let dark = card_theme_is_dark(&cfg);
    let st = &mut *sp;
    let tags_vis = !mod_is_hidden("hc_tags");
    let stats_vis = !mod_is_hidden("hc_stats");
    let stale_vis = !mod_is_hidden("hc_stale");
    let act_vis = !mod_is_hidden("hc_actions");

    let sc = if scale > 0.2 { scale } else { 1.0 };
    st.scale = sc;
    st.dark = dark;
    st.folder = folder.to_string();
    st.note_raw = note.to_string();
    st.text = if note.chars().count() > 800 { format!("{}…", note.chars().take(800).collect::<String>()) } else { note.to_string() };
    st.tags = if tags_vis { extract_tags(&st.text) } else { Vec::new() };
    st.stats_text = if stats_vis { stats_text.to_string() } else { String::new() };
    st.stale_text = if stale_vis { stale_text.to_string() } else { String::new() };
    st.pad_x = (12.0 * sc).round() as i32;
    st.pad_y = (10.0 * sc).round() as i32;

    let body_sz = (cfg.font_px as f32 * sc).round().max(11.0) as i32;
    let small_sz = ((cfg.font_px as f32 * 0.84).max(11.0) * sc).round() as i32;
    if st.font.is_null() || st.font_px != cfg.font_px {
        if !st.font.is_null() { DeleteObject(st.font); }
        st.font = make_font(body_sz, 400, "Microsoft YaHei UI");
        if !st.font_small.is_null() { DeleteObject(st.font_small); }
        st.font_small = make_font(small_sz, 600, "Microsoft YaHei UI");
        st.font_px = cfg.font_px;
    } else if st.font_small.is_null() {
        st.font_small = make_font(small_sz, 600, "Microsoft YaHei UI");
    }

    let max_w = (cfg.max_w as f32 * sc).round().max(200.0) as i32;
    let min_w = (238.0 * sc).round() as i32;
    let screen = GetDC(null_mut());
    let mem = CreateCompatibleDC(screen);
    let max_inner = (max_w - st.pad_x * 2).max(80);
    let mut rc = RECT { left: 0, top: 0, right: max_inner, bottom: 0 };
    let old_f = SelectObject(mem, st.font);
    let wt = wide(&st.text);
    DrawTextW(mem, wt.as_ptr(), -1, &mut rc, 0x0400 | 0x0010 | 0x0800);
    SelectObject(mem, old_f);
    let tw = (rc.right - rc.left).max(1);
    let mut th = (rc.bottom - rc.top).max(16);
    let lh = ((cfg.font_px as f32) * sc * 1.42).ceil() as i32;
    let max_lines_h = lh * cfg.max_lines as i32;
    if th > max_lines_h { th = max_lines_h; }
    DeleteDC(mem);
    ReleaseDC(null_mut(), screen);

    let was_visible = st.visible;
    let mut w = (tw + st.pad_x * 2).clamp(min_w.min(max_w), max_w);
    let cur_btn_h = ((26.0 * sc).round() as i32).max(22);
    st.body_top = st.pad_y;
    st.body_h = th;
    let mut y = st.pad_y + th;
    let vgap = (6.0 * sc).round() as i32;

    if st.tags.is_empty() {
        st.tags_h = 0;
        st.tags_top = y;
    } else {
        st.tags_top = y + vgap;
        st.tags_h = cur_btn_h - (4 * sc as i32).max(0);
        y = st.tags_top + st.tags_h + vgap;
    }
    if st.stats_text.is_empty() {
        st.stats_h = 0;
        st.stats_top = y;
    } else {
        st.stats_top = y + (2.0 * sc).round() as i32;
        st.stats_h = (20.0 * sc).round() as i32;
        y = st.stats_top + st.stats_h;
    }
    if st.stale_text.is_empty() {
        st.stale_h = 0;
        st.stale_top = y;
    } else {
        st.stale_top = y + vgap / 2;
        st.stale_h = (24.0 * sc).round() as i32;
        y = st.stale_top + st.stale_h;
    }
    if act_vis {
        st.actions_top = y + vgap;
        st.actions_h = cur_btn_h;
        y = st.actions_top + st.actions_h;
    } else {
        st.actions_top = y;
        st.actions_h = 0;
    }
    let mut h = y + st.pad_y - if act_vis { (4.0 * sc).round() as i32 } else { 0 };
    h = h.max((56.0 * sc) as i32);

    let sw = GetSystemMetrics(0);
    let sh = GetSystemMetrics(1);
    let mut left = cx + (16.0 * sc).round() as i32;
    let mut top = cy + (24.0 * sc).round() as i32;
    if was_visible {
        // 已显示时只在原位刷新内容，卡片不会跟着鼠标跑
        let mut old_rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(card, &mut old_rc);
        left = old_rc.left;
        top = old_rc.top;
        if left + w > sw - 8 { left = (sw - 8 - w).max(8); }
        if top + h > sh - 8 { top = (sh - 8 - h).max(8); }
    } else {
        if left + w > sw - 8 { left = cx - w - (12.0 * sc).round() as i32; }
        if top + h > sh - 8 { top = cy - h - (12.0 * sc).round() as i32; }
        left = left.clamp(8, (sw - 8 - w).max(8));
        top = top.clamp(8, (sh - 8 - h).max(8));
    }

    st.visible = true;
    SetWindowPos(card, (-1isize) as HWND, left, top, w, h, 0x0040 /*SWP_SHOWWINDOW*/);
    if !was_visible { ShowWindow(card, 4); }
    InvalidateRect(card, null(), 0);
    let _ = &mut w;
}

pub extern "system" fn hover_card_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        match msg {
            0x000F => {
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HoverCardState;
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                if !sp.is_null() {
                    let st = &*sp;
                    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    GetClientRect(hwnd, &mut rc);
                    let w = rc.right - rc.left;
                    let h = rc.bottom - rc.top;
                    if w > 0 && h > 0 {
                        let mem = CreateCompatibleDC(hdc);
                        let bmp = CreateCompatibleBitmap(hdc, w, h);
                        let old_bmp = SelectObject(mem, bmp);
                        let sc = st.scale;
                        let c = note_card_colors_for(st.dark);
                        with_gp(mem, || {
                            round_box_ring(mem, &rc, (9.0 * sc).round() as i32, c.bg, c.border, (1.0 * sc).round().max(1.0) as i32);
                            // 正文
                            let mut br2 = RECT { left: st.pad_x, top: st.body_top, right: rc.right - st.pad_x, bottom: st.body_top + st.body_h };
                            text_in(mem, &st.text, &mut br2, 0x0010 | 0x0800 | 0x8000, st.font, c.text);

                            // 标签胶囊
                            if st.tags_h > 0 {
                                let mut tx = st.pad_x;
                                let max_right = rc.right - st.pad_x;
                                let pill_h = (st.tags_h).max(18);
                                for tag in st.tags.iter().take(6) {
                                    let label = format!("#{}", tag);
                                    let tw = hover_measure_line(mem, &label, st.font_small, 2000) + ((16.0 * sc).round() as i32);
                                    if tx + tw > max_right { break; }
                                    let pr = RECT { left: tx, top: st.tags_top, right: tx + tw, bottom: st.tags_top + pill_h };
                                    let (tbg, tfg) = tag_color_for(tag, st.dark);
                                    round_box(mem, &pr, pill_h / 2, tbg, None);
                                    let mut rtxt = pr;
                                    text_in(mem, &label, &mut rtxt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, tfg);
                                    tx += tw + ((6.0 * sc).round() as i32);
                                }
                            }

                            // 实时统计行
                            if st.stats_h > 0 {
                                let mut sr = RECT { left: st.pad_x, top: st.stats_top, right: rc.right - st.pad_x, bottom: st.stats_top + st.stats_h };
                                text_in(mem, &st.stats_text, &mut sr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, c.muted);
                            }

                            // 可能过时提醒横幅
                            if st.stale_h > 0 {
                                let sr = RECT { left: st.pad_x, top: st.stale_top, right: rc.right - st.pad_x, bottom: st.stale_top + st.stale_h };
                                let (bg, fg) = if st.dark { (0x3B2E18, 0xF7C35F) } else { (0xFFF3D6, 0x8A5300) };
                                round_box(mem, &sr, (6.0 * sc).round() as i32, bg, None);
                                let mut rtxt = sr;
                                rtxt.left += (8.0 * sc).round() as i32;
                                text_in(mem, &st.stale_text, &mut rtxt, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX, st.font_small, fg);
                            }

                            // 底部按钮行
                            if st.actions_h > 0 {
                                let rects = hover_action_rects(w, st);
                                let labels = [
                                    if mono_ms() < st.copied_until { "✓ 已复制" } else { "复制备注" },
                                    "钉住卡片",
                                    "关闭",
                                ];
                                for (i, r) in rects.iter().enumerate() {
                                    let is_copied = i == 0 && mono_ms() < st.copied_until;
                                    let hov = st.btn_hover as usize == i + 1;
                                    let bg = if is_copied { c.green_bg } else if hov { if i == 0 { c.accent_bg } else { c.hover } } else { c.hover };
                                    round_box(mem, r, (7.0 * sc).round() as i32, bg, if hov && !is_copied { Some(c.accent) } else { None });
                                    let mut rtxt = *r;
                                    let fg = if is_copied { c.green_fg } else if i == 0 { c.accent } else { c.text };
                                    text_in(mem, labels[i], &mut rtxt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX, st.font_small, fg);
                                }
                            }
                        });
                        BitBlt(hdc, 0, 0, w, h, mem, 0, 0, 0x00CC0020);
                        SelectObject(mem, old_bmp);
                        DeleteObject(bmp);
                        DeleteDC(mem);
                    }
                }
                EndPaint(hwnd, &ps);
                0
            }
            0x0084 => 1, // WM_NCHITTEST -> HTCLIENT（可交互点击）
            0x0021 => 3, // WM_MOUSEACTIVATE -> MA_NOACTIVATE（不抢键盘焦点）
            0x0014 => 1, // WM_ERASEBKGND
            0x0200 => { // WM_MOUSEMOVE
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HoverCardState;
                if !sp.is_null() {
                    let st = &mut *sp;
                    let x = (lp & 0xFFFF) as i16 as i32;
                    let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                    let mut wrect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    GetClientRect(hwnd, &mut wrect);
                    let mut bid: u8 = 0;
                    if st.actions_h > 0 {
                        let rects = hover_action_rects(wrect.right, st);
                        for (i, r) in rects.iter().enumerate() {
                            if x >= r.left && x < r.right && y >= r.top && y < r.bottom { bid = (i + 1) as u8; break; }
                        }
                    }
                    if bid != st.btn_hover {
                        st.btn_hover = bid;
                        InvalidateRect(hwnd, null(), 0);
                    }
                    let hc = LoadCursorW(null_mut(), if bid > 0 { IDC_HAND } else { IDC_ARROW } as *const u16);
                    SetCursor(hc);
                    if !st.track {
                        let mut tme = TRACKMOUSEEVENT { cb_size: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, flags: 0x2, hwnd, hover_time: 0 };
                        TrackMouseEvent(&mut tme);
                        st.track = true;
                    }
                }
                0
            }
            0x02A3 => { // WM_MOUSELEAVE
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HoverCardState;
                if !sp.is_null() {
                    (*sp).track = false;
                    if (*sp).btn_hover != 0 { (*sp).btn_hover = 0; InvalidateRect(hwnd, null(), 0); }
                }
                0
            }
            0x0202 => { // WM_LBUTTONUP
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HoverCardState;
                if !sp.is_null() {
                    let st = &mut *sp;
                    let x = (lp & 0xFFFF) as i16 as i32;
                    let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                    if st.actions_h > 0 {
                        let mut wrect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                        GetClientRect(hwnd, &mut wrect);
                        let rects = hover_action_rects(wrect.right, st);
                        for (i, r) in rects.iter().enumerate() {
                            if x >= r.left && x < r.right && y >= r.top && y < r.bottom {
                                match i {
                                    0 => {
                                        if copy_text_clipboard(hwnd, &st.note_raw) {
                                            st.copied_until = mono_ms() + 1600;
                                        }
                                        InvalidateRect(hwnd, null(), 0);
                                    }
                                    1 => { pin_folder_note_enqueue(&st.folder); }
                                    _ => {
                                        st.dismissed_folder = Some(st.folder.clone());
                                        hover_hide_card(hwnd, sp);
                                    }
                                }
                                break;
                            }
                        }
                    }
                }
                0
            }
            0x0010 => {
                DestroyWindow(hwnd);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

pub unsafe fn hover_pump() {
    let mut msg: MSG = std::mem::zeroed();
    while PeekMessageW(&mut msg, null_mut(), 0, 0, 1) != 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

pub unsafe fn explorer_root_at(x: i32, y: i32) -> Option<HWND> {
    let h = WindowFromPoint(POINT { x, y });
    if h.is_null() {
        return None;
    }
    let root = GetAncestor(h, 2);
    if root.is_null() {
        return None;
    }
    let mut buf = [0u16; 64];
    let n = GetClassNameW(root, buf.as_mut_ptr(), 64);
    if n <= 0 {
        return None;
    }
    let cls = String::from_utf16_lossy(&buf[..n as usize]);
    if (cls == "CabinetWClass" || cls == "ExploreWClass") && IsIconic(root) == 0 {
        Some(root)
    } else {
        None
    }
}

pub unsafe fn uia_read_type_hwnd(el: *mut c_void) -> (i32, usize) {
    let f_ct: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 = com_fn(el, 21);
    let mut ctype: i32 = 0;
    f_ct(el, &mut ctype);
    let f_hw: unsafe extern "system" fn(*mut c_void, *mut usize) -> i32 = com_fn(el, 36);
    let mut hwnd: usize = 0;
    f_hw(el, &mut hwnd);
    (ctype, hwnd)
}

pub unsafe fn uia_read_name(el: *mut c_void) -> String {
    let f_nm: unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> i32 = com_fn(el, 23);
    let mut bstr: *mut u16 = null_mut();
    if f_nm(el, &mut bstr) >= 0 && !bstr.is_null() {
        let mut len = 0usize;
        while len < 8192 && *bstr.add(len) != 0 {
            len += 1;
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(bstr, len));
        SysFreeString(bstr);
        s
    } else {
        String::new()
    }
}

pub unsafe fn uia_rect(el: *mut c_void) -> RECT {
    let f_rc: unsafe extern "system" fn(*mut c_void, *mut RECT) -> i32 = com_fn(el, 43);
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    f_rc(el, &mut rect);
    rect
}

pub fn rect_contains(r: &RECT, x: i32, y: i32) -> bool {
    r.right > r.left && r.left <= x && x < r.right && r.top <= y && y < r.bottom
}

#[derive(Clone, PartialEq)]
pub enum HoverKind {
    Side,
    List,
}

#[derive(Clone, PartialEq)]
pub struct HoverItem {
    pub kind: HoverKind,
    pub hwnd: usize,
    pub names: Vec<String>,
    pub rect: RECT,
}

pub struct ElChain(Vec<(*mut c_void, i32, usize)>);

impl Drop for ElChain {
    fn drop(&mut self) {
        for (p, _, _) in self.0.drain(..) {
            unsafe { com_release(p); }
        }
    }
}

/// Win32 快速预筛：光标在文件列表/侧边栏树容器上才返回 true；未识别出明确容器时兜底交给 UIA。
pub unsafe fn cursor_may_hit_item(root: HWND, cx: i32, cy: i32) -> bool {
    let mut h = WindowFromPoint(POINT { x: cx, y: cy });
    for _ in 0..8 {
        if h.is_null() || h == root {
            return true;
        }
        let mut buf = [0u16; 64];
        let n = GetClassNameW(h, buf.as_mut_ptr(), 64);
        if n > 0 {
            let cls = String::from_utf16_lossy(&buf[..n as usize]);
            if cls == "DirectUIHWND" || cls == "SysTreeView32" || cls == "SHELLDLL_DefView" {
                return true;
            }
        }
        h = GetParent(h);
    }
    true
}

pub unsafe fn hover_item_at(uia: *mut c_void, walker: *mut c_void, root: HWND, cx: i32, cy: i32) -> Option<HoverItem> {
    if uia.is_null() || walker.is_null() {
        return None;
    }
    if !cursor_may_hit_item(root, cx, cy) {
        return None;
    }
    let f_point: unsafe extern "system" fn(*mut c_void, POINT, *mut *mut c_void) -> i32 = com_fn(uia, 7);
    let mut el: *mut c_void = null_mut();
    if f_point(uia, POINT { x: cx, y: cy }, &mut el) < 0 || el.is_null() {
        return None;
    }
    let f_parent: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32 = com_fn(walker, 3);
    let root_h = root as usize;
    let mut chain = ElChain(vec![(el, 0, 0)]);
    let mut found_root = false;
    // 轻量爬链：只读 ControlType + NativeWindowHandle，到达 Explorer 根窗口即停（不爬出到桌面）
    for level in 0..12 {
        let (ctype, hwnd) = uia_read_type_hwnd(chain.0[level].0);
        chain.0[level].1 = ctype;
        chain.0[level].2 = hwnd;
        if hwnd == root_h {
            found_root = true;
            break;
        }
        let mut parent: *mut c_void = null_mut();
        let hr = f_parent(walker, chain.0[level].0, &mut parent);
        if hr < 0 || parent.is_null() {
            break;
        }
        chain.0.push((parent, 0, 0));
    }
    if !found_root {
        return None;
    }
    let tree_idx: Vec<usize> = chain.0.iter().enumerate().filter(|(_, e)| e.1 == 50024).map(|(i, _)| i).collect();
    if let Some(&first_idx) = tree_idx.first() {
        let r = uia_rect(chain.0[first_idx].0);
        if rect_contains(&r, cx, cy) {
            let names: Vec<String> = tree_idx.iter().rev().map(|&i| uia_read_name(chain.0[i].0)).collect();
            return Some(HoverItem { kind: HoverKind::Side, hwnd: root_h, names, rect: r });
        }
    }
    for e in chain.0.iter().take(4) {
        if e.1 == 50007 {
            let r = uia_rect(e.0);
            if rect_contains(&r, cx, cy) {
                let name = uia_read_name(e.0);
                return Some(HoverItem { kind: HoverKind::List, hwnd: root_h, names: vec![name], rect: r });
            }
            break;
        }
    }
    None
}

static HOVER_PREVIEW_REQ: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// 请求弹出一次真实悬停卡片预览（15 秒后自动消失，移入卡片不会消失，可点击卡片底部按钮）
pub fn request_hover_card_preview(folder: String) {
    if let Ok(mut g) = HOVER_PREVIEW_REQ.lock() {
        *g = Some(folder);
    }
}

pub unsafe fn hover_worker() {
    let _ = CoInitializeEx(null_mut(), 2); // COINIT_APARTMENTTHREADED
    let sp: *mut HoverCardState = Box::leak(Box::new(HoverCardState {
        text: String::new(), folder: String::new(), note_raw: String::new(), tags: Vec::new(),
        stats_text: String::new(), stale_text: String::new(), card_sig: String::new(),
        dismissed_folder: None, visible: false, pad_x: 12, pad_y: 10, scale: 1.0,
        font: null_mut(), font_small: null_mut(), dark: false,
        body_top: 0, body_h: 0, tags_top: 0, tags_h: 0, stats_top: 0, stats_h: 0, stale_top: 0, stale_h: 0,
        actions_top: 0, actions_h: 0, btn_hover: 0, copied_until: 0, track: false, font_px: 0,
    }));
    let hinst = GetModuleHandleW(null_mut());
    let cls = wide("FolderRemarkHoverCard");
    let wc = WNDCLASSEXW {
        cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0x00020000, // CS_DROPSHADOW
        wnd_proc: hover_card_proc as usize,
        cls_extra: 0,
        wnd_extra: 0,
        inst: hinst,
        icon: null_mut(),
        cursor: null_mut(),
        background: null_mut(),
        menu_name: null(),
        class_name: cls.as_ptr(),
        icon_sm: null_mut(),
    };
    RegisterClassExW(&wc);
    let title = wide("FolderRemarkHoverCard");
    // 去掉 WS_EX_TRANSPARENT(0x20)，保留 TOOLWINDOW/NOACTIVATE/TOPMOST 使卡片可点击移入
    let exstyle = 0x0000_0080 | 0x0000_0008 | 0x0800_0000;
    let card = CreateWindowExW(exstyle, cls.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, 10, 10, null_mut(), null_mut(), hinst, null_mut());
    if card.is_null() {
        return;
    }
    SetWindowLongPtrW(card, GWLP_USERDATA, sp as isize);
    let corner: u32 = 2;
    let _ = DwmSetWindowAttribute(card, DWMWA_WINDOW_CORNER_PREFERENCE, &corner as *const u32 as *const c_void, 4);

    let mut uia: *mut c_void = null_mut();
    if CoCreateInstance(&CLSID_CUIAUTOMATION, null_mut(), 1, &IID_IUIAUTOMATION, &mut uia) < 0 {
        uia = null_mut();
    }
    let mut walker: *mut c_void = null_mut();
    if !uia.is_null() {
        let f: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 = com_fn(uia, 14);
        if f(uia, &mut walker) < 0 {
            walker = null_mut();
        }
    }
    let mut cache = HoverCache {
        known: HashMap::new(),
        known_t: None,
        quick: HashMap::new(),
        quick_t: None,
        win_cache: HashMap::new(),
        note_cache: HashMap::new(),
        shell: null_mut(),
    };
    let mut cur: Option<HoverItem> = None;
    let mut enter_t = Instant::now();
    let mut shown: Option<HoverItem> = None;
    let mut last_q = Instant::now() - Duration::from_secs(1);
    let mut last_pos = (i32::MIN, i32::MIN);
    let mut cur_note: Option<String> = None;
    let mut cur_folder: Option<String> = None;
    let mut last_resolve = Instant::now() - Duration::from_secs(10);
    let mut delay = hover_delay_ms();
    let mut delay_t = Instant::now();
    let mut leave_since: Option<Instant> = None;
    let mut last_live = Instant::now() - Duration::from_secs(5);
    let mut live_stats = String::new();
    let mut live_stale = String::new();

    let mut preview_until: Option<Instant> = None;
    loop {
        hover_pump();
        let preview_req = HOVER_PREVIEW_REQ.lock().ok().and_then(|mut g| g.take());
        if let Some(pf) = preview_req {
            if dir_is_valid(&pf) {
                let mut pnote = get_folder_note(&pf);
                if pnote.is_empty() {
                    pnote = "示例备注：调整外观页的字号、宽度与主题即可实时预览悬停效果 #示例".to_string();
                }
                let pfs = folder_stats_cached(&pf);
                let pstats = format!("{} 文件 · {} 文件夹 · {}{}", pfs.files, pfs.dirs, format_bytes_compact(pfs.bytes), if pfs.truncated { "+" } else { "" });
                let pstale = stale_info_for(&pf).map(|(b, c)| format!("可能过时：写入时 {} 项 → 现在 {} 项", b, c)).unwrap_or_default();
                // 用上次位置或屏幕偏右位置展示，避免盖住主界面
                let sw0 = GetSystemMetrics(SM_CXSCREEN);
                let mut prc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                GetWindowRect(card, &mut prc);
                let pcx = if prc.right > prc.left { prc.left - 16 } else { (sw0 - 620).max(20) };
                let pcy = if prc.bottom > prc.top { (prc.top - 20).max(40) } else { 120 };
                (*sp).dismissed_folder = None;
                // 强制按新位置绘制：先把 was_visible 清掉确保跟随 pcx,pcy 落位
                if !(*sp).visible { (*sp).text.clear(); }
                let pscale = { let d = GetDpiForWindow(card); if d > 0 { d as f32 / 96.0 } else { 1.0 } };
                hover_show_card(card, sp, &pf, &pnote, &pstats, &pstale, pcx, pcy, pscale);
                (*sp).card_sig = format!("preview|{}|{}|{}|{}", pf, pnote, pstats, pstale);
                preview_until = Some(Instant::now() + Duration::from_secs(15));
            }
        }
        if let Some(until) = preview_until {
            if Instant::now() >= until || !(*sp).visible {
                if (*sp).visible { hover_hide_card(card, sp); }
                preview_until = None;
            } else {
                std::thread::sleep(Duration::from_millis(30));
                continue;
            }
        }        if delay_t.elapsed() >= Duration::from_millis(500) {
            delay = hover_delay_ms();
            delay_t = Instant::now();
        }
        if !HOVER_NOTE_ON.load(Ordering::Relaxed) {
            hover_hide_card(card, sp);
            cur = None;
            shown = None;
            cur_note = None;
            cur_folder = None;
            leave_since = None;
            std::thread::sleep(Duration::from_millis(80));
            continue;
        }
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let (cx, cy) = (pt.x, pt.y);

        // 鼠标已进入卡片矩形：保持卡片显示并暂停切换判断，允许点击按钮、选中阅读
        if (*sp).visible {
            let mut crc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetWindowRect(card, &mut crc);
            if rect_contains(&crc, cx, cy) {
                leave_since = None;
                std::thread::sleep(Duration::from_millis(25));
                continue;
            }
        }

        let root_opt = explorer_root_at(cx, cy);
        if root_opt.is_none() {
            // 离开资源管理器但卡片可见：给 650ms 走廊宽限让用户把鼠标移进卡片；超时或从未显示则隐藏
            if (*sp).visible && shown.is_some() {
                let within_grace = match leave_since {
                    Some(t) => t.elapsed() < Duration::from_millis(650),
                    None => { leave_since = Some(Instant::now()); true }
                };
                if within_grace {
                    std::thread::sleep(Duration::from_millis(20));
                    continue;
                }
            }
            cur = None;
            shown = None;
            cur_note = None;
            cur_folder = None;
            leave_since = None;
            (*sp).dismissed_folder = None;
            hover_hide_card(card, sp);
            std::thread::sleep(Duration::from_millis(25));
            continue;
        }
        leave_since = None;
        let root = root_opt.unwrap();
        if walker.is_null() {
            std::thread::sleep(Duration::from_millis(60));
            continue;
        }
        let dpi = GetDpiForWindow(root);
        let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
        let moved = cx != last_pos.0 || cy != last_pos.1;
        let q_interval = if moved { 12 } else if cur.is_some() { 1500 } else { 600 };
        if last_q.elapsed() >= Duration::from_millis(q_interval) {
            last_q = Instant::now();
            last_pos = (cx, cy);
            let item = hover_item_at(uia, walker, root, cx, cy);
            if item != cur {
                cur = item;
                enter_t = Instant::now();
                cur_note = None;
                cur_folder = None;
                last_resolve = Instant::now() - Duration::from_secs(10);
                last_live = Instant::now() - Duration::from_secs(5);
                if shown.is_some() {
                    shown = None;
                    hover_hide_card(card, sp);
                }
            }
        }
        if cur.is_none() {
            (*sp).dismissed_folder = None;
            hover_hide_card(card, sp);
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        if cur_folder.is_none() || last_resolve.elapsed() >= Duration::from_secs(3) {
            last_resolve = Instant::now();
            let item_ref = cur.as_ref().unwrap();
            let folder = match item_ref.kind {
                HoverKind::Side => resolve_tree(&item_ref.names, &mut cache),
                HoverKind::List => resolve_list(item_ref.names.first().map(|s| s.as_str()).unwrap_or(""), item_ref.hwnd, &mut cache),
            };
            if folder != cur_folder {
                cur_folder = folder;
                cur_note = None;
                last_live = Instant::now() - Duration::from_secs(5);
            }
        }
        // 用户刚点了「关闭」：本次停留该目录不再弹出，直到鼠标离开该项
        if let Some(df) = &(*sp).dismissed_folder {
            if cur_folder.as_deref() == Some(df.as_str()) {
                std::thread::sleep(Duration::from_millis(40));
                continue;
            } else {
                (*sp).dismissed_folder = None;
            }
        }
        if let Some(ref f) = cur_folder {
            let n = folder_note_cached(f, &mut cache);
            if n != cur_note {
                cur_note = n;
            }
        }
        let note = match cur_note.as_ref() {
            Some(n) => n.clone(),
            None => {
                if shown.is_some() { shown = None; }
                hover_hide_card(card, sp);
                std::thread::sleep(Duration::from_millis(25));
                continue;
            }
        };

        // 每 2 秒刷新一次实时统计与过时提醒（统计有 15s 缓存，开销极低；仅备注状态展示）
        if last_live.elapsed() >= Duration::from_secs(2) {
            last_live = Instant::now();
            let mut next_stats = String::new();
            let mut next_stale = String::new();
            if !mod_is_hidden("hc_stats") {
                if let Some(ref f) = cur_folder {
                    let fs = folder_stats_cached(f);
                    next_stats = format!("{} 文件 · {} 文件夹 · {}{}", fs.files, fs.dirs, format_bytes_compact(fs.bytes), if fs.truncated { "+" } else { "" });
                }
            }
            if !mod_is_hidden("hc_stale") {
                if let Some(ref f) = cur_folder {
                    if let Some((b, c)) = stale_info_for(f) {
                        next_stale = format!("可能过时：写入时 {} 项 → 现在 {} 项", b, c);
                    }
                }
            }
            let next_sig = format!("{}|{}|{}|{}", cur_folder.clone().unwrap_or_default(), note, next_stats, next_stale);
            if next_sig != (*sp).card_sig {
                live_stats = next_stats;
                live_stale = next_stale;
                (*sp).card_sig.clear(); // 触发下面重画
            } else {
                live_stats = next_stats;
                live_stale = next_stale;
            }
        }

        if shown.as_ref() == cur.as_ref() && (*sp).visible {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        if enter_t.elapsed().as_millis() < delay as u128 {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        let fpath = cur_folder.clone().unwrap_or_default();
        hover_show_card(card, sp, &fpath, &note, &live_stats, &live_stale, cx, cy, scale);
        (*sp).card_sig = format!("{}|{}|{}|{}", fpath, note, live_stats, live_stale);
        shown = cur.clone();
        std::thread::sleep(Duration::from_millis(8));
    }
}
pub fn start_hover_card_worker() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(250));
        unsafe { hover_worker(); }
    });
}


