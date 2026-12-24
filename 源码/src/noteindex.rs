use crate::*;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// 主窗口句柄地址（跨线程 PostMessage 用 usize 规避裸指针非 Send 限制；窗口销毁后 PostMessage 安全失败）
pub static MAIN_HWND: AtomicUsize = AtomicUsize::new(0);

pub const SRC_MANUAL: u8 = 0;
pub const SRC_MCP: u8 = 1;
pub const SRC_IMPORT: u8 = 2;
pub const SRC_BATCH: u8 = 3;

pub fn mono_ms() -> u64 {
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    ORIGIN.get_or_init(Instant::now).elapsed().as_millis() as u64
}

pub fn epoch_secs_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs()
}

// =========================================================================
// 1. #标签 解析与配色（纯函数）
// =========================================================================

/// 提取备注中的 #标签：# 位于开头、空白、标点或非 ASCII 字符（如中文）之后，避免误抓 URL 片段 foo#bar。
/// 标签字符为字母数字/汉字/_/-，最长 20 字、最多 12 个，忽略大小写去重。
pub fn extract_tags(note: &str) -> Vec<String> {
    let mut it = note.char_indices();
    let mut prev: Option<char> = None;
    let mut pending: Option<char> = None;
    let mut out: Vec<String> = Vec::with_capacity(4);
    loop {
        let c = match pending.take() {
            Some(ch) => ch,
            None => match it.next() { Some((_, ch)) => ch, None => break },
        };
        if c == '#' {
            let prev_ok = match prev {
                None => true,
                Some(p) => p.is_whitespace() || (p.is_ascii_punctuation() && p != '/' && p != '\\') || (!p.is_ascii() && p != '，' && p != '。'),
            };
            let mut last_consumed = c;
            if prev_ok {
                let mut tag = String::new();
                let mut tlen = 0usize;
                let mut all_digits = true;
                loop {
                    match it.next() {
                        Some((_, nc)) if nc.is_alphanumeric() || nc == '_' || nc == '-' => {
                            last_consumed = nc;
                            if tlen < 20 {
                                tag.push(nc);
                                if !nc.is_ascii_digit() { all_digits = false; }
                                tlen += 1;
                            }
                        }
                        Some((_, nc)) => { pending = Some(nc); break; }
                        None => break,
                    }
                }
                if !tag.is_empty() && !all_digits && !out.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
                    out.push(tag);
                    if out.len() >= 12 { break; }
                }
            }
            prev = Some(last_consumed);
            continue;
        }
        prev = Some(c);
    }
    out
}

pub fn tag_color_idx(tag: &str) -> usize {
    // FNV-1a 32 位稳定哈希，跨重启同一标签颜色一致
    let mut h: u32 = 0x811C9DC5;
    for b in tag.to_lowercase().as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    (h % 8) as usize
}

/// 8 组浅/深双模式色板：(浅底, 浅字, 深底, 深字)，全不透明 0xRRGGBB
pub static TAG_PALETTE: [(u32, u32, u32, u32); 8] = [
    (0xE8F1FE, 0x1B5FC1, 0x1D3452, 0x8CC0FF), // 蓝
    (0xE5F6ED, 0x177A47, 0x173B2C, 0x6EE7A8), // 绿
    (0xFFF3DC, 0xA85800, 0x3E2D15, 0xFFC069), // 橙
    (0xF2ECFF, 0x6A35C8, 0x30224E, 0xC7A8FF), // 紫
    (0xFDEAF1, 0xB5255E, 0x432033, 0xFF94BD), // 粉
    (0xE3F6F8, 0x0D6E79, 0x15393F, 0x6FE0EC), // 青
    (0xFCEBEC, 0xBE3036, 0x422226, 0xFF9B9E), // 红
    (0xECEEFF, 0x3D47B8, 0x262C52, 0xAEB8FF), // 靛
];

pub fn tag_color_for(tag: &str, dark: bool) -> (u32, u32) {
    let (lbg, lfg, dbg, dfg) = TAG_PALETTE[tag_color_idx(tag)];
    if dark { (dbg, dfg) } else { (lbg, lfg) }
}

pub fn tag_color(tag: &str) -> (u32, u32) {
    tag_color_for(tag, is_dark_mode())
}

// =========================================================================
// 2. @路径 双向关联与路径规范化（纯函数 + 环境变量展开）
// =========================================================================

/// 展开 %ENV_NAME% 形式环境变量（纯 Rust std::env，便于无 FFI 测试）
pub fn note_expand_env(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        if let Some(end) = after.find('%') {
            let name = &after[..end];
            if !name.is_empty() && name.len() <= 128 && !name.contains(' ') {
                if let Ok(val) = std::env::var(name) {
                    out.push_str(&val);
                    rest = &after[end + 1..];
                    continue;
                }
            }
            out.push('%');
            rest = &after[..1];
        } else {
            out.push('%');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

pub fn note_norm_path(raw: &str) -> String {
    let expanded = note_expand_env(raw.trim().trim_matches('"').trim());
    let mut s = expanded.trim().replace('/', "\\");
    // 连续反斜杠只在非 UNC 开头折叠
    if !s.starts_with("\\\\") {
        while s.contains("\\\\") {
            s = s.replace("\\\\", "\\");
        }
    }
    while s.ends_with('\\') && !(s.len() == 3 && s.as_bytes().get(1) == Some(&b':')) {
        s.pop();
    }
    if s.len() == 2 && s.ends_with(':') {
        s.push('\\');
    }
    s
}

pub fn note_path_key(p: &str) -> String {
    note_norm_path(p).to_lowercase()
}

pub fn note_paths_match(a: &str, b: &str) -> bool {
    if a == b { return true; }
    note_path_key(a) == note_path_key(b)
}

fn looks_like_win_path(s: &str) -> bool {
    let b = s.as_bytes();
    (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\')
        || (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'/')
        || s.starts_with("\\\\")
        || s.starts_with("\\\\?\\")
        || (s.starts_with('%') && s.contains('\\'))
}

/// 解析备注中的 @路径（支持 @"带空格路径" 或直接 @D:\xxx）以及反向引用匹配
pub fn extract_links(note: &str) -> Vec<String> {
    let chars: Vec<(usize, char)> = note.char_indices().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i].1 == '@' {
            let prev_ok = if i == 0 {
                true
            } else {
                let p = chars[i - 1].1;
                !p.is_alphanumeric()
            };
            if prev_ok {
                let mut raw = String::new();
                let mut j = i + 1;
                if j < chars.len() && chars[j].1 == '"' {
                    j += 1;
                    while j < chars.len() && chars[j].1 != '"' && raw.chars().count() < 400 {
                        raw.push(chars[j].1);
                        j += 1;
                    }
                    if j < chars.len() && chars[j].1 == '"' {
                        j += 1;
                    }
                } else {
                    while j < chars.len() && raw.chars().count() < 400 {
                        let c = chars[j].1;
                        if c.is_whitespace() || matches!(c, '"' | '<' | '>' | '|' | '（' | '(' | '）' | ')' | '【' | '】' | '[' | ']' | '「' | '」' | '，' | '、' | '：' | '！' | '？' | '；' | '。') {
                            break;
                        }
                        raw.push(c);
                        j += 1;
                    }
                    while raw.ends_with('.') || raw.ends_with(',') || raw.ends_with('，') || raw.ends_with('。') || raw.ends_with(';') || raw.ends_with('；') {
                        raw.pop();
                    }
                }
                if looks_like_win_path(&raw) {
                    let p = note_norm_path(&raw);
                    if !p.is_empty() && !out.iter().any(|x| note_paths_match(x, &p)) {
                        out.push(p);
                        if out.len() >= 16 {
                            break;
                        }
                    }
                }
                i = j.max(i + 1);
                continue;
            }
        }
        i += 1;
    }
    out
}

// =========================================================================
// 3. 实时目录统计（有界递归 + 15 秒内存缓存；不占备注 512 字）
// =========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FolderStats {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    pub truncated: bool,
}

pub fn compute_folder_stats(dir: &str, max_depth: u32, max_items: usize) -> FolderStats {
    let mut st = FolderStats { files: 0, dirs: 0, bytes: 0, truncated: false };
    let mut stack: Vec<(String, u32)> = vec![(dir.to_string(), 0)];
    let mut visited = 0usize;
    while let Some((cur, depth)) = stack.pop() {
        if visited >= max_items {
            st.truncated = true;
            break;
        }
        let rd = match std::fs::read_dir(&cur) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for ent in rd {
            let ent = match ent { Ok(e) => e, Err(_) => continue };
            visited += 1;
            if visited > max_items {
                st.truncated = true;
                break;
            }
            // desktop.ini 本身不计入业务文件数？资源管理器里隐藏不可见，这里排除它更贴近用户感知
            let name = ent.file_name();
            if name.to_string_lossy().eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let ft = match ent.file_type() { Ok(t) => t, Err(_) => continue };
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                st.dirs += 1;
                if depth < max_depth {
                    stack.push((ent.path().to_string_lossy().into_owned(), depth + 1));
                } else {
                    st.truncated = true;
                }
            } else if ft.is_file() {
                st.files += 1;
                if let Ok(md) = ent.metadata() {
                    st.bytes = st.bytes.saturating_add(md.len());
                }
            }
        }
    }
    st
}

static STATS_CACHE: OnceLock<Mutex<HashMap<String, (u64, FolderStats)>>> = OnceLock::new();

pub fn folder_stats_cached(dir: &str) -> FolderStats {
    let key = note_path_key(dir);
    let now = mono_ms();
    let cell = STATS_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut m) = cell.lock() {
        if let Some(&(t, s)) = m.get(&key) {
            if now.saturating_sub(t) < 15_000 {
                return s;
            }
        }
        let s = compute_folder_stats(dir, 3, 3000);
        if m.len() > 512 {
            m.clear();
        }
        m.insert(key, (now, s));
        return s;
    }
    compute_folder_stats(dir, 3, 3000)
}

pub fn folder_stats_clear(dir: &str) {
    let key = note_path_key(dir);
    if let Some(cell) = STATS_CACHE.get() {
        if let Ok(mut m) = cell.lock() {
            m.remove(&key);
        }
    }
    if let Some(cell) = TOP_COUNT_CACHE.get() {
        if let Ok(mut m) = cell.lock() { m.remove(&key); }
    }
}

static TOP_COUNT_CACHE: OnceLock<Mutex<HashMap<String, (u64, u32)>>> = OnceLock::new();

/// 目录顶层条目计数：带 5 秒内存缓存，避免列表/卡片每帧每行都同步 read_dir 扫盘
pub fn folder_top_count(dir: &str) -> u32 {
    let key = note_path_key(dir);
    let now = mono_ms();
    const TTL: u64 = 5000;
    let cell = TOP_COUNT_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(m) = cell.lock() {
        if let Some((ts, c)) = m.get(&key) {
            if now.saturating_sub(*ts) < TTL { return *c; }
        }
    }
    let cur = std::fs::read_dir(dir).map(|r| r.count() as u32).unwrap_or(0);
    if let Ok(mut m) = cell.lock() {
        if m.len() >= 2048 {
            m.retain(|_, (ts, _)| now.saturating_sub(*ts) < TTL);
            if m.len() >= 2048 { m.clear(); }
        }
        m.insert(key, (now, cur));
    }
    cur
}

pub fn format_bytes_compact(b: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    if b >= (GB as u64) {
        format!("{:.1} GB", b as f64 / GB)
    } else if b >= (MB as u64) {
        format!("{:.1} MB", b as f64 / MB)
    } else if b >= (KB as u64) {
        format!("{:.0} KB", (b as f64 / KB).max(1.0))
    } else {
        format!("{} B", b)
    }
}

// =========================================================================
// 4. 备注可能过时提醒（写入时顶层条目数快照 vs 当前条目数）
// =========================================================================

/// 纯判断：与写入基准相比，增删变化 >= 8 项且达到基准规模的约 1/3（小目录则至少变化 >= 12 项）才提醒，避免频繁打扰
pub fn is_stale_counts(base: u32, cur: u32) -> bool {
    let diff = base.abs_diff(cur);
    diff >= 8 && diff.saturating_mul(3) >= base.max(12)
}

fn encode_snapshots(map: &[(String, u32)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + map.len() * 24);
    out.extend_from_slice(b"FRS1");
    out.extend_from_slice(&(map.len() as u32).to_le_bytes());
    for (p, c) in map {
        let b = p.as_bytes();
        out.extend_from_slice(&(b.len() as u32).to_le_bytes());
        out.extend_from_slice(b);
        out.extend_from_slice(&c.to_le_bytes());
    }
    out
}

struct BinReader<'a> { b: &'a [u8], p: usize }
impl<'a> BinReader<'a> {
    fn new(b: &'a [u8]) -> Self { Self { b, p: 0 } }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.p.checked_add(n)?;
        if end > self.b.len() { return None; }
        let s = &self.b[self.p..end];
        self.p = end;
        Some(s)
    }
    fn u32(&mut self) -> Option<u32> { let s = self.take(4)?; Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]])) }
    fn u64(&mut self) -> Option<u64> { let s = self.take(8)?; let mut a = [0u8; 8]; a.copy_from_slice(s); Some(u64::from_le_bytes(a)) }
    fn str(&mut self, max: usize) -> Option<String> {
        let n = self.u32()? as usize;
        if n > max { return None; }
        String::from_utf8(self.take(n)?.to_vec()).ok()
    }
}

fn decode_snapshots(data: &[u8]) -> Vec<(String, u32)> {
    let mut r = BinReader::new(data);
    if r.take(4) != Some(&b"FRS1"[..]) { return Vec::new(); }
    let n = match r.u32() { Some(n) if n <= 10_000 => n as usize, _ => return Vec::new() };
    let mut out = Vec::new();
    for _ in 0..n {
        match (r.str(2048), r.u32()) {
            (Some(p), Some(c)) => out.push((p, c)),
            _ => break,
        }
    }
    out
}

static SNAP_CACHE: OnceLock<Mutex<Vec<(String, u32)>>> = OnceLock::new();
static SNAP_LOADED: AtomicBool = AtomicBool::new(false);

fn snap_vec() -> &'static Mutex<Vec<(String, u32)>> {
    SNAP_LOADED.store(true, Ordering::Relaxed);
    SNAP_CACHE.get_or_init(|| Mutex::new(decode_snapshots(&reg_bin_get(SETTINGS_SUBKEY, "SnapshotsBin").unwrap_or_default())))
}

pub(crate) fn snapshots_map_read() -> Vec<(String, u32)> {
    let cell = snap_vec();
    cell.lock().map(|v| v.clone()).unwrap_or_default()
}

fn snapshots_save(v: &[(String, u32)]) {
    let clean: Vec<(String, u32)> = v.iter().map(|(k, c)| (note_path_key(k), *c)).collect();
    let _ = reg_bin_set(SETTINGS_SUBKEY, "SnapshotsBin", &encode_snapshots(&clean));
}

pub fn snapshot_set_dir(dir: &str) {
    let key = note_path_key(dir);
    if key.is_empty() { return; }
    let cur = folder_top_count(dir);
    let cell = snap_vec();
    if let Ok(mut v) = cell.lock() {
        let mut list = v.clone();
        if let Some(e) = list.iter_mut().find(|(k, _)| k == &key) {
            e.1 = cur;
        } else {
            if list.len() >= 3000 { list.remove(0); }
            list.push((key, cur));
        }
        snapshots_save(&list);
        *v = list;
        SNAP_VER.fetch_add(1, Ordering::Relaxed);
    }
}

pub fn snapshot_clear_dir(dir: &str) {
    let key = note_path_key(dir);
    let cell = snap_vec();
    if let Ok(mut v) = cell.lock() {
        let mut list = v.clone();
        list.retain(|(k, _)| k != &key);
        snapshots_save(&list);
        *v = list;
        SNAP_VER.fetch_add(1, Ordering::Relaxed);
    }
}

static SNAP_VER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
static SNAP_MAP_CACHE: OnceLock<Mutex<(u64, std::sync::Arc<HashMap<String, u32>>)>> = OnceLock::new();

fn snapshot_base_for(key: &str) -> Option<u32> {
    let ver = SNAP_VER.load(Ordering::Relaxed);
    let cell = SNAP_MAP_CACHE.get_or_init(|| Mutex::new((0, std::sync::Arc::new(HashMap::new()))));
    if let Ok(g) = cell.lock() {
        if g.0 == ver { return g.1.get(key).copied(); }
    }
    let map: HashMap<String, u32> = snap_vec().lock().map(|v| v.iter().cloned().collect()).unwrap_or_default();
    let arc = std::sync::Arc::new(map);
    let out = arc.get(key).copied();
    if let Ok(mut g) = cell.lock() { *g = (ver, arc); }
    out
}

/// 返回 (写入时条目数, 当前条目数)；先用 O(1) 哈希判断有无快照基准，有才读（带缓存的）当前目录条目数，避免无快照目录白扫盘
pub fn stale_info_for(dir: &str) -> Option<(u32, u32)> {
    let key = note_path_key(dir);
    let base = snapshot_base_for(&key)?;
    let cur = folder_top_count(dir);
    if is_stale_counts(base, cur) { Some((base, cur)) } else { None }
}

pub fn stale_info_from_list(list: &[(String, u32)], key: &str, cur: u32) -> Option<(u32, u32)> {
    let base = list.iter().find(|(k, _)| k == key).map(|(_, c)| *c)?;
    if is_stale_counts(base, cur) { Some((base, cur)) } else { None }
}

// =========================================================================
// 5. 持久化备注撤销日志 + 历史版本与最近常用复用（仅备注，不动任何文件）
// =========================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct UndoEntry {
    pub ts: u64,
    pub batch: u32,
    pub src: u8,
    pub dir: String,
    pub old_note: String,
    pub new_note: String,
}

pub fn undo_src_label(src: u8) -> &'static str {
    match src {
        SRC_MCP => "AI/MCP",
        SRC_IMPORT => "导入",
        SRC_BATCH => "批量",
        _ => "手动",
    }
}

const MAX_UNDO_ENTRIES: usize = 300;

pub fn encode_undo_log(entries: &[UndoEntry]) -> Vec<u8> {
    let slice = if entries.len() > MAX_UNDO_ENTRIES { &entries[..MAX_UNDO_ENTRIES] } else { entries };
    let mut out = Vec::with_capacity(16 + slice.len() * 80);
    out.extend_from_slice(b"FRU2");
    out.extend_from_slice(&(slice.len() as u32).to_le_bytes());
    for e in slice {
        out.extend_from_slice(&e.ts.to_le_bytes());
        out.extend_from_slice(&e.batch.to_le_bytes());
        out.push(e.src);
        for s in [&e.dir, &e.old_note, &e.new_note] {
            let b = s.as_bytes();
            let n = b.len().min(8192);
            out.extend_from_slice(&(n as u32).to_le_bytes());
            out.extend_from_slice(&b[..n]);
        }
    }
    out
}

pub fn decode_undo_log(data: &[u8]) -> Vec<UndoEntry> {
    let mut r = BinReader::new(data);
    if r.take(4) != Some(&b"FRU2"[..]) { return Vec::new(); }
    let n = match r.u32() { Some(n) if n <= MAX_UNDO_ENTRIES as u32 => n as usize, _ => return Vec::new() };
    let mut out = Vec::with_capacity(n.min(64));
    for _ in 0..n {
        let (ts, batch, src) = match (r.u64(), r.u32(), r.take(1)) {
            (Some(ts), Some(b), Some(s)) => (ts, b, s[0]),
            _ => break,
        };
        let dir = match r.str(8192) { Some(s) => s, None => break };
        let old_note = match r.str(8192) { Some(s) => s, None => break };
        let new_note = match r.str(8192) { Some(s) => s, None => break };
        out.push(UndoEntry { ts, batch, src, dir, old_note, new_note });
    }
    out
}

static UNDO_CACHE: OnceLock<Mutex<(u64, std::sync::Arc<Vec<UndoEntry>>)>> = OnceLock::new();

/// UI 只读共享视图：缓存命中仅 Arc 引用计数 +1，不再整表深拷贝
pub fn undo_log_shared() -> std::sync::Arc<Vec<UndoEntry>> {
    let now = mono_ms();
    let cell = UNDO_CACHE.get_or_init(|| Mutex::new((u64::MAX, std::sync::Arc::new(Vec::new()))));
    if let Ok(mut g) = cell.lock() {
        if g.0 == u64::MAX || now.saturating_sub(g.0) > 1200 {
            let data = reg_bin_get(SETTINGS_SUBKEY, "UndoBinV2").unwrap_or_default();
            g.1 = std::sync::Arc::new(decode_undo_log(&data));
            g.0 = now;
        }
        return g.1.clone();
    }
    std::sync::Arc::new(decode_undo_log(&reg_bin_get(SETTINGS_SUBKEY, "UndoBinV2").unwrap_or_default()))
}

pub fn undo_log_len() -> usize { undo_log_shared().len() }

pub fn undo_log_snapshot() -> Vec<UndoEntry> {
    (*undo_log_shared()).clone()
}

fn undo_log_store(list: &[UndoEntry]) {
    let _ = reg_bin_set(SETTINGS_SUBKEY, "UndoBinV2", &encode_undo_log(list));
    if let Some(cell) = UNDO_CACHE.get() {
        if let Ok(mut g) = cell.lock() {
            g.1 = std::sync::Arc::new(list.to_vec());
            g.0 = mono_ms();
        }
    }
}

fn push_undo_entry(e: UndoEntry) {
    let mut list = undo_log_snapshot();
    if let Some(top) = list.first() {
        if note_paths_match(&top.dir, &e.dir) && top.old_note == e.old_note && top.new_note == e.new_note {
            return;
        }
    }
    list.insert(0, e);
    list.truncate(MAX_UNDO_ENTRIES);
    undo_log_store(&list);
}

pub fn next_undo_batch() -> u32 {
    let cur = reg_dword_get(SETTINGS_SUBKEY, "LastBatchId").unwrap_or(0);
    let next = if cur >= 999_999_999 { 1 } else { cur + 1 };
    reg_dword_set(SETTINGS_SUBKEY, "LastBatchId", next);
    next
}

/// 该文件夹的历史版本（新到旧，去重，含记录起点之前的最初版本），纯函数
pub fn note_history_versions(entries: &[UndoEntry], dir: &str, limit: usize) -> Vec<String> {
    let key = note_path_key(dir);
    let mut out: Vec<String> = Vec::new();
    for e in entries.iter().rev().filter(|e| note_path_key(&e.dir) == key) {
        let t = e.old_note.trim();
        if !t.is_empty() && !out.iter().any(|x| x == t) {
            out.push(t.to_string());
            if out.len() >= limit { break; }
        }
    }
    out
}
/// 最近常用备注：统计非空写入内容的复用频次，按频次降序、首次出现位置升序排列，纯函数
pub fn recent_frequent_notes(entries: &[UndoEntry], limit: usize) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize, usize)> = Vec::new(); // (文本, 次数, 首次序号)
    for (i, e) in entries.iter().enumerate() {
        let t = e.new_note.trim();
        if t.is_empty() { continue; }
        if let Some(c) = counts.iter_mut().find(|c| c.0 == t) {
            c.1 += 1;
        } else {
            counts.push((t.to_string(), 1, i));
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    counts.into_iter().map(|(s, n, _)| (s, n)).take(limit).collect()
}

/// 统一备注写入入口：自动记录撤销历史、更新过时基准、登记已知路径并刷新内存索引。所有 GUI/CLI/MCP 写入都走这里。
pub fn note_apply(dir: &str, note: &str, src: u8, batch: u32) -> Result<String, String> {
    let norm_dir = note_norm_path(dir);
    let clean = sanitize_note(note);
    if clean.chars().count() > MAX_NOTE_CHARS {
        return Err(format!("备注太长：{} 字（上限 {} 字）", clean.chars().count(), MAX_NOTE_CHARS));
    }
    if !dir_is_valid(&norm_dir) {
        return Err(format!("文件夹不存在或不是目录：{}", norm_dir));
    }
    let old = get_folder_note(&norm_dir);
    set_folder_note(&norm_dir, &clean)?;
    if old != clean {
        push_undo_entry(UndoEntry {
            ts: epoch_secs_now(),
            batch,
            src,
            dir: norm_dir.clone(),
            old_note: old,
            new_note: clean.clone(),
        });
    }
    snapshot_set_dir(&norm_dir);
    folder_stats_clear(&norm_dir);
    add_known_paths_batch(&[norm_dir.clone()]);
    index_upsert_note(&norm_dir, &clean);
    Ok(clean)
}

/// 按撤销日志下标回滚指定记录（内部强制按“新→旧”顺序回滚，保证同一文件夹多次修改能正确退回旧值）
pub fn note_undo_selected(indices: &[usize]) -> (usize, String) {
    let list = undo_log_snapshot();
    let mut ord: Vec<usize> = indices.iter().copied().filter(|&i| i < list.len()).collect();
    ord.sort_unstable();
    ord.dedup();
    if ord.is_empty() {
        return (0, "没有可撤销的记录".to_string());
    }
    let mut done: Vec<usize> = Vec::new();
    let mut first_err = String::new();
    for i in ord {
        let e = list[i].clone();
        match set_folder_note(&e.dir, &e.old_note) {
            Ok(()) => {
                done.push(i);
                snapshot_set_dir(&e.dir);
                folder_stats_clear(&e.dir);
                index_upsert_note(&e.dir, &e.old_note);
            }
            Err(err) => {
                if first_err.is_empty() { first_err = err; }
            }
        }
    }
    let remain: Vec<UndoEntry> = list.into_iter().enumerate().filter(|(i, _)| !done.contains(i)).map(|(_, e)| e).collect();
    undo_log_store(&remain);
    let n = done.len();
    (n, if n == 0 { format!("撤销失败：{}", first_err) } else { first_err })
}

pub fn note_undo_dir_last(dir: &str) -> Result<String, String> {
    let list = undo_log_snapshot();
    let key = note_path_key(dir);
    match list.iter().position(|e| note_path_key(&e.dir) == key) {
        Some(idx) => {
            let target = list[idx].old_note.clone();
            let (n, err) = note_undo_selected(&[idx]);
            if n == 1 { Ok(target) } else { Err(if err.is_empty() { "回滚失败".to_string() } else { err }) }
        }
        None => Err("该文件夹没有可回滚的历史修改记录".to_string()),
    }
}

pub fn note_undo_batch(batch: u32) -> (usize, String) {
    let list = undo_log_snapshot();
    let idx: Vec<usize> = list.iter().enumerate().filter(|(_, e)| e.batch == batch).map(|(i, _)| i).collect();
    note_undo_selected(&idx)
}

// =========================================================================
// 6. 已知备注目录登记 + 全局内存索引（后台线程扫描，UI 只读内存快照）
// =========================================================================

fn encode_paths(paths: &[String]) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + paths.len() * 32);
    out.extend_from_slice(b"FRK1");
    out.extend_from_slice(&(paths.len() as u32).to_le_bytes());
    for p in paths {
        let b = p.as_bytes();
        let n = b.len().min(2048);
        out.extend_from_slice(&(n as u32).to_le_bytes());
        out.extend_from_slice(&b[..n]);
    }
    out
}

fn decode_paths(data: &[u8]) -> Vec<String> {
    let mut r = BinReader::new(data);
    if r.take(4) != Some(&b"FRK1"[..]) { return Vec::new(); }
    let n = match r.u32() { Some(n) if n <= 20_000 => n as usize, _ => return Vec::new() };
    let mut out = Vec::new();
    for _ in 0..n {
        match r.str(2048) {
            Some(s) if !s.trim().is_empty() => out.push(s),
            _ => break,
        }
    }
    out
}

static KNOWN_CACHE: OnceLock<Mutex<Option<Vec<String>>>> = OnceLock::new();

pub fn known_paths_snapshot() -> Vec<String> {
    let cell = KNOWN_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(mut g) = cell.lock() {
        if g.is_none() {
            *g = Some(decode_paths(&reg_bin_get(SETTINGS_SUBKEY, "KnownPathsBin").unwrap_or_default()));
        }
        return g.clone().unwrap_or_default();
    }
    Vec::new()
}

pub fn add_known_paths_batch(paths: &[String]) {
    let existing = known_paths_snapshot();
    let mut seen: HashSet<String> = existing.iter().map(|p| note_path_key(p)).collect();
    let mut merged = existing;
    for p in paths {
        let np = note_norm_path(p);
        if np.is_empty() { continue; }
        let k = note_path_key(&np);
        if seen.insert(k) {
            merged.push(np);
        }
    }
    if merged.len() > 4000 {
        merged = merged.split_off(merged.len() - 4000);
    }
    let _ = reg_bin_set(SETTINGS_SUBKEY, "KnownPathsBin", &encode_paths(&merged));
    if let Some(cell) = KNOWN_CACHE.get() {
        if let Ok(mut g) = cell.lock() { *g = Some(merged); }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NoteItem {
    pub path: String,
    pub note: String,
}

static NOTE_INDEX: OnceLock<Mutex<std::sync::Arc<Vec<NoteItem>>>> = OnceLock::new();
static INDEX_SCANNING: AtomicBool = AtomicBool::new(false);
pub static INDEX_GEN: AtomicU64 = AtomicU64::new(0);
pub fn index_generation() -> u64 { INDEX_GEN.load(Ordering::Relaxed) }
static INDEX_LAST_MS: AtomicU64 = AtomicU64::new(0);
static INDEX_LAST_COUNT: AtomicUsize = AtomicUsize::new(0);

fn index_cell() -> &'static Mutex<std::sync::Arc<Vec<NoteItem>>> {
    NOTE_INDEX.get_or_init(|| Mutex::new(std::sync::Arc::new(Vec::new())))
}

/// 返回只读索引快照 Arc：未修改索引期间重复获取成本接近 0，不再每次深拷贝上万条 String
pub fn index_notes_snapshot() -> std::sync::Arc<Vec<NoteItem>> {
    index_cell().lock().map(|v| v.clone()).unwrap_or_else(|_| std::sync::Arc::new(Vec::new()))
}

pub(crate) fn legacy_index_notes_snapshot() -> Vec<NoteItem> {
    index_cell().lock().map(|v| (**v).clone()).unwrap_or_default()
}

/// 仅用于 --bench 基准测试与单元测试：直接替换内存索引并递增代次（不读写注册表/磁盘）
pub fn bench_set_index_memory(items: Vec<NoteItem>) {
    if let Ok(mut v) = index_cell().lock() {
        *v = std::sync::Arc::new(items);
        INDEX_GEN.fetch_add(1, Ordering::Relaxed);
    }
}

pub fn index_is_scanning() -> bool { INDEX_SCANNING.load(Ordering::Relaxed) }
pub fn index_total_dirs_seen() -> usize { INDEX_LAST_COUNT.load(Ordering::Relaxed) }

pub fn index_upsert_note(path: &str, note: &str) {
    let p = note_norm_path(path);
    let k = note_path_key(&p);
    if let Ok(mut v) = index_cell().lock() {
        INDEX_GEN.fetch_add(1, Ordering::Relaxed);
        let list = std::sync::Arc::make_mut(&mut *v);
        if note.trim().is_empty() {
            list.retain(|it| note_path_key(&it.path) != k);
        } else if let Some(it) = list.iter_mut().find(|it| note_path_key(&it.path) == k) {
            it.note = note.to_string();
        } else {
            list.push(NoteItem { path: p, note: note.to_string() });
            list.sort_by_key(|it| note_path_key(&it.path));
        }
    }
}

fn should_skip_scan_dir(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    matches!(low.as_str(),
        "windows" | "program files" | "program files (x86)" | "programdata" | "$recycle.bin"
        | "system volume information" | "recovery" | "boot" | "appdata" | "node_modules"
        | ".git" | "target" | "documents and settings" | "perflogs")
        || name.starts_with('.')
        || name.starts_with('$')
}

fn collect_subdirs_bounded(root: &str, max_depth: u32, budget: &mut usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack: Vec<(String, u32)> = vec![(root.to_string(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        if *budget == 0 { break; }
        *budget -= 1;
        let rd = match std::fs::read_dir(&dir) { Ok(r) => r, Err(_) => continue };
        for ent in rd {
            let ent = match ent { Ok(e) => e, Err(_) => continue };
            let ft = match ent.file_type() { Ok(t) => t, Err(_) => continue };
            if !ft.is_dir() || ft.is_symlink() { continue; }
            let name = ent.file_name().to_string_lossy().into_owned();
            if should_skip_scan_dir(&name) { continue; }
            let sub = ent.path().to_string_lossy().into_owned();
            out.push(sub.clone());
            if depth + 1 < max_depth {
                stack.push((sub, depth + 1));
            }
            if *budget == 0 { break; }
        }
    }
    out
}

fn build_scan_candidates(include_common_roots: bool) -> Vec<String> {
    let mut map: HashMap<String, String> = HashMap::new();
    let mut push = |p: &str| {
        let np = note_norm_path(p);
        if !np.is_empty() { map.entry(note_path_key(&np)).or_insert(np); }
    };
    for p in known_paths_snapshot() { push(&p); }
    for e in undo_log_snapshot() { push(&e.dir); }
    if include_common_roots {
        let mut roots: Vec<String> = Vec::new();
        if let Ok(up) = std::env::var("USERPROFILE") {
            roots.push(format!("{}\\Desktop", up));
            roots.push(format!("{}\\OneDrive\\Desktop", up));
            roots.push(format!("{}\\Documents", up));
        }
        let mask = unsafe { GetLogicalDrives() };
        for i in 2..26u32 { // 跳过 A:/B: 软盘位
            if (mask & (1 << i)) != 0 {
                let drive = format!("{}:\\", (b'A' + i as u8) as char);
                let w = wide(&drive);
                let dt = unsafe { GetDriveTypeW(w.as_ptr()) };
                if dt == 3 { // DRIVE_FIXED 本地固定盘
                    roots.push(drive);
                }
            }
        }
        let mut budget = 6000usize;
        for r in roots {
            if budget == 0 { break; }
            if dir_is_valid(&r) {
                let depth = if r.ends_with(":\\") { 2 } else { 2 };
                for d in collect_subdirs_bounded(&r, depth, &mut budget) {
                    push(&d);
                }
            }
        }
    }
    let mut v: Vec<String> = map.into_values().collect();
    v.sort();
    v
}

fn run_index_scan(include_common_roots: bool) -> usize {
    let candidates = build_scan_candidates(include_common_roots);
    let total = candidates.len();
    INDEX_LAST_COUNT.store(total, Ordering::Relaxed);
    if total == 0 {
        if let Ok(mut v) = index_cell().lock() {
        INDEX_GEN.fetch_add(1, Ordering::Relaxed); std::sync::Arc::make_mut(&mut *v).clear(); }
        return 0;
    }
    let paths = Arc::new(candidates);
    let next = Arc::new(AtomicUsize::new(0));
    let found = Arc::new(Mutex::new(Vec::<NoteItem>::new()));
    std::thread::scope(|s| {
        for _ in 0..8 {
            let paths = Arc::clone(&paths);
            let next = Arc::clone(&next);
            let found = Arc::clone(&found);
            s.spawn(move || loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= paths.len() { break; }
                let d = &paths[i];
                let n = get_folder_note(d);
                if !n.trim().is_empty() {
                    if let Ok(mut f) = found.lock() {
                        f.push(NoteItem { path: d.clone(), note: n });
                    }
                }
            });
        }
    });
    let mut items = found.lock().map(|v| v.clone()).unwrap_or_default();
    items.sort_by_key(|it| note_path_key(&it.path));
    let n = items.len();
    // 把新发现带备注的路径也记入 KnownPaths，下次启动索引更快更全
    let all_found_paths: Vec<String> = items.iter().map(|it| it.path.clone()).collect();
    add_known_paths_batch(&all_found_paths);
    if let Ok(mut v) = index_cell().lock() {
        INDEX_GEN.fetch_add(1, Ordering::Relaxed);
        *v = std::sync::Arc::new(items);
    }
    INDEX_LAST_MS.store(epoch_secs_now(), Ordering::Relaxed);
    n
}

/// 后台异步刷新索引；main_hwnd_addr 为 0 表示不发送完成通知（如 CLI/MCP 子进程同步等待）
pub fn refresh_note_index_async(main_hwnd_addr: usize, include_common_roots: bool) -> bool {
    if INDEX_SCANNING.swap(true, Ordering::SeqCst) {
        return false;
    }
    std::thread::spawn(move || {
        let _ = run_index_scan(include_common_roots);
        INDEX_SCANNING.store(false, Ordering::SeqCst);
        if main_hwnd_addr != 0 {
            unsafe { PostMessageW(main_hwnd_addr as HWND, WM_APP_INDEX_DONE, 0, 0); }
        }
    });
    true
}

/// 同步刷新索引（供 MCP 无 UI 子进程调用），返回耗时与条数
pub fn refresh_note_index_sync(include_common_roots: bool) -> usize {
    if INDEX_SCANNING.swap(true, Ordering::SeqCst) {
        // 已有后台扫描在跑：简单等待最多 5 秒结束
        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(100));
            if !INDEX_SCANNING.load(Ordering::SeqCst) { break; }
        }
        return index_notes_snapshot().len();
    }
    let n = run_index_scan(include_common_roots);
    INDEX_SCANNING.store(false, Ordering::SeqCst);
    n
}

/// 零堆分配的大小写无关子串匹配：与 hay.to_lowercase().contains(needle_lower) 语义等价
pub fn contains_ci(hay: &str, needle_lower: &str, needle_chars: &[char]) -> bool {
    if needle_chars.is_empty() { return true; }
    if needle_lower.len() > hay.len() { return false; }
    if hay.is_ascii() {
        if !needle_lower.is_ascii() { return false; }
        let nb = needle_lower.as_bytes();
        return hay.as_bytes().windows(nb.len()).any(|w| w.eq_ignore_ascii_case(nb));
    }
    // 含中文/非 ASCII：逐起始字符位置做流式 lowercase 字符比对（char::to_lowercase 逐字符无上下文，与整串小写化等价），零分配
    for (idx, _) in hay.char_indices() {
        let mut stream = hay[idx..].chars().flat_map(|ch| ch.to_lowercase());
        let mut ok = true;
        for &nc in needle_chars {
            if stream.next() != Some(nc) { ok = false; break; }
        }
        if ok { return true; }
    }
    false
}

/// 纯过滤：同时匹配备注内容（含 #标签 字面）和路径；tag 非空时再按精确标签过滤
pub fn filter_note_items(items: &[NoteItem], query: &str, tag: &str, limit: usize) -> Vec<NoteItem> {
    let q = query.trim().to_lowercase();
    let t = tag.trim().trim_start_matches('#').to_lowercase();
    let mut out = Vec::new();
    for it in items {
        if !t.is_empty() {
            let has = extract_tags(&it.note).iter().any(|x| x.to_lowercase() == t);
            if !has { continue; }
        }
        if !q.is_empty() {
            let in_note = it.note.to_lowercase().contains(&q);
            let in_path = if in_note { true } else { it.path.to_lowercase().contains(&q) };
            if !in_note && !in_path { continue; }
        }
        out.push(it.clone());
        if out.len() >= limit { break; }
    }
    out
}

struct IndexSearchMeta {
    ptr: usize,
    gen: u64,
    notes_blob: String,
    paths_blob: String,
    notes_off: Vec<u32>,
    paths_off: Vec<u32>,
    tags_lc: Vec<Vec<String>>,
}
static INDEX_LC_META: OnceLock<Mutex<Option<std::sync::Arc<IndexSearchMeta>>>> = OnceLock::new();

fn index_lc_meta(items: &std::sync::Arc<Vec<NoteItem>>) -> std::sync::Arc<IndexSearchMeta> {
    let ptr = std::sync::Arc::as_ptr(items) as usize;
    let gen = index_generation();
    let cell = INDEX_LC_META.get_or_init(|| Mutex::new(None));
    if let Ok(g) = cell.lock() {
        if let Some(m) = g.as_ref() {
            if m.ptr == ptr && m.gen == gen && m.notes_off.len() == items.len() + 1 { return m.clone(); }
        }
    }
    // 小写备注与路径平铺进两块连续 String，消除 2 万次堆小字符串指针跳跃（顺序扫描吃满 L2/预取器带宽）
    let n = items.len();
    let mut notes_blob = String::with_capacity(n * 64);
    let mut paths_blob = String::with_capacity(n * 96);
    let mut notes_off = Vec::with_capacity(n + 1);
    let mut paths_off = Vec::with_capacity(n + 1);
    let mut tags_lc = Vec::with_capacity(n);
    for it in items.iter() {
        notes_off.push(notes_blob.len() as u32);
        paths_off.push(paths_blob.len() as u32);
        notes_blob.push_str(&it.note.to_lowercase());
        paths_blob.push_str(&it.path.to_lowercase());
        tags_lc.push(extract_tags(&it.note).into_iter().map(|t| t.to_lowercase()).collect::<Vec<_>>());
    }
    notes_off.push(notes_blob.len() as u32);
    paths_off.push(paths_blob.len() as u32);
    let meta = std::sync::Arc::new(IndexSearchMeta { ptr, gen, notes_blob, paths_blob, notes_off, paths_off, tags_lc });
    if let Ok(mut g) = cell.lock() { *g = Some(meta.clone()); }
    meta
}

/// 面向索引快照的高速搜索：小写备注/路径与标签索引按代缓存，搜索时直接复用标准库 TwoWay 子串匹配，零 per-item 小写分配。
pub fn filter_index_arc(items: &std::sync::Arc<Vec<NoteItem>>, query: &str, tag: &str, limit: usize) -> Vec<NoteItem> {
    let q = query.trim().to_lowercase();
    let t = tag.trim().trim_start_matches('#').to_lowercase();
    let has_q = !q.is_empty();
    let has_t = !t.is_empty();
    let meta_opt = if has_q || has_t { Some(index_lc_meta(items)) } else { None };
    let mut out = Vec::with_capacity(limit.min(64));
    let mref = meta_opt.as_deref();
    for (i, it) in items.iter().enumerate() {
        if has_t { if let Some(m) = mref { if !m.tags_lc[i].iter().any(|x| x == &t) { continue; } } else { continue; } }
        if has_q {
            let m = mref.unwrap();
            let (a0, a1) = (m.notes_off[i] as usize, m.notes_off[i + 1] as usize);
            let hit_note = m.notes_blob[a0..a1].contains(&q);
            let hit_path = if hit_note { true } else {
                let (b0, b1) = (m.paths_off[i] as usize, m.paths_off[i + 1] as usize);
                m.paths_blob[b0..b1].contains(&q)
            };
            if !hit_note && !hit_path { continue; }
        }
        out.push(it.clone());
        if out.len() >= limit { break; }
    }
    out
}

/// 反向引用：哪些文件夹的备注里通过 @路径 引用了 target_dir（纯函数）
pub fn note_backlinks_for(target_dir: &str, items: &[NoteItem]) -> Vec<String> {
    let tk = note_path_key(target_dir);
    if tk.is_empty() { return Vec::new(); }
    let mut out = Vec::new();
    for it in items {
        if note_path_key(&it.path) == tk { continue; }
        let ls = extract_links(&it.note);
        if ls.iter().any(|l| note_path_key(&note_expand_env(l)) == tk) {
            out.push(it.path.clone());
        }
    }
    out
}

pub fn index_stats_summary(items: &[NoteItem]) -> (usize, usize, usize, Vec<(String, usize)>, usize) {
    // (带备注目录数, 标签总频次, 去重标签数, Top标签(前12), 平均字数近似由调用方算? 这里返回 max_chars 在调用处或扩展)
    let mut tag_counts: HashMap<String, usize> = HashMap::new();
    let mut tag_names: HashMap<String, String> = HashMap::new();
    let mut max_len = 0usize;
    for it in items {
        for t in extract_tags(&it.note) {
            let key = t.to_lowercase();
            *tag_counts.entry(key.clone()).or_insert(0) += 1;
            tag_names.entry(key).or_insert(t);
        }
        let l = it.note.chars().count();
        if l > max_len { max_len = l; }
    }
    let tag_freq = tag_counts.len();
    let tag_total: usize = tag_counts.values().sum();
    let mut tops: Vec<(String, usize)> = tag_counts.into_iter().map(|(k, c)| (tag_names.get(&k).cloned().unwrap_or(k), c)).collect();
    tops.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    tops.truncate(12);
    (items.len(), tag_total, tag_freq, tops, max_len)
}

static INDEX_STATS_CACHE: OnceLock<Mutex<(u64, usize, std::sync::Arc<(usize, usize, usize, Vec<(String, usize)>, usize)>)>> = OnceLock::new();

/// 按索引代次（INDEX_GEN）缓存的统计摘要：总览页每帧直接取缓存，索引不变时不再重扫全部标签
pub fn index_stats_cached() -> std::sync::Arc<(usize, usize, usize, Vec<(String, usize)>, usize)> {
    let gen = index_generation();
    let cell = INDEX_STATS_CACHE.get_or_init(|| Mutex::new((u64::MAX, 0, std::sync::Arc::new(index_stats_summary(&[])))));
    if let Ok(g) = cell.lock() {
        if g.0 == gen { return g.2.clone(); }
    }
    let snap = index_notes_snapshot();
    let summary = index_stats_summary(&snap);
    let arc = std::sync::Arc::new(summary);
    if let Ok(mut g) = cell.lock() { *g = (gen, snap.len(), arc.clone()); }
    arc
}
