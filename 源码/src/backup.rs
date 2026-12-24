use crate::*;

#[derive(Clone, Debug, PartialEq)]
pub struct NoteRecord {
    pub path: String,
    pub note: String,
}

// =========================================================================
// 1. 导出格式化（纯函数）
// =========================================================================

pub fn format_notes_json(records: &[NoteRecord]) -> String {
    if records.is_empty() {
        return "{\n  \"app\": \"FolderRemark\",\n  \"version\": 1,\n  \"notes\": []\n}\n".to_string();
    }
    let mut lines = Vec::with_capacity(records.len() + 4);
    lines.push("{\n  \"app\": \"FolderRemark\",\n  \"version\": 1,\n  \"notes\": [".to_string());
    for (i, r) in records.iter().enumerate() {
        let comma = if i + 1 < records.len() { "," } else { "" };
        lines.push(format!("    {{\"path\": \"{}\", \"note\": \"{}\"}}{}", json_escape(&r.path), json_escape(&r.note), comma));
    }
    lines.push("  ]\n}".to_string());
    lines.join("\n")
}

pub fn csv_escape_field(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

pub fn format_notes_csv(records: &[NoteRecord]) -> String {
    let mut out = String::from("\u{feff}\"path\",\"note\"\r\n");
    for r in records {
        out.push_str(&csv_escape_field(&r.path));
        out.push(',');
        out.push_str(&csv_escape_field(&r.note));
        out.push_str("\r\n");
    }
    out
}

pub fn md_escape_cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\r', " ").replace('\n', " ")
}

pub fn format_notes_md(records: &[NoteRecord]) -> String {
    let mut out = String::from("# FolderRemark 文件夹备注备份\n\n");
    out.push_str(&format!("共 {} 条备注（此 Markdown 表格可直接在 FolderRemark 中重新导入）\n\n", records.len()));
    out.push_str("| path | note |\n| --- | --- |\n");
    for r in records {
        out.push_str(&format!("| {} | {} |\n", md_escape_cell(&r.path), md_escape_cell(&r.note)));
    }
    out
}

// =========================================================================
// 2. 解析导入（纯函数；支持 JSON 根数组或 {notes:[...]}、RFC-4180 CSV、Markdown 表格）
// =========================================================================

pub fn parse_notes_json(text: &str) -> Result<Vec<NoteRecord>, String> {
    let t = text.trim_start_matches('\u{feff}').trim();
    let v = JParser::new(t).parse().map_err(|e| format!("JSON 解析失败：{}", e))?;
    let arr = match &v {
        JVal::Arr(a) => a.as_slice(),
        JVal::Obj(_) => match v.get("notes") {
            Some(JVal::Arr(a)) => a.as_slice(),
            _ => return Err("JSON 缺少 notes 数组".to_string()),
        },
        _ => return Err("JSON 顶层应为数组或包含 notes 数组的对象".to_string()),
    };
    let mut out = Vec::new();
    for item in arr {
        let path = item.get("path").or_else(|| item.get("folder")).and_then(|x| x.as_str()).unwrap_or("").trim();
        let note = item.get("note").and_then(|x| x.as_str()).unwrap_or("");
        if path.is_empty() { continue; }
        let clean = sanitize_note(note);
        if clean.is_empty() { continue; }
        if clean.chars().count() > MAX_NOTE_CHARS {
            return Err(format!("路径 {} 的备注超过 {} 字，已中止导入以保证不丢内容", path, MAX_NOTE_CHARS));
        }
        out.push(NoteRecord { path: note_norm_path(path), note: clean });
    }
    Ok(out)
}

pub fn parse_notes_csv(text: &str) -> Result<Vec<NoteRecord>, String> {
    let t = text.trim_start_matches('\u{feff}');
    let chars: Vec<char> = t.chars().collect();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if in_quotes {
            if c == '"' {
                if i + 1 < chars.len() && chars[i + 1] == '"' {
                    field.push('"');
                    i += 2;
                    continue;
                } else {
                    in_quotes = false;
                    i += 1;
                    continue;
                }
            } else {
                field.push(c);
                i += 1;
                continue;
            }
        }
        match c {
            '"' if field.is_empty() => { in_quotes = true; i += 1; }
            ',' => { row.push(std::mem::take(&mut field)); i += 1; }
            '\r' => { i += 1; }
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
                i += 1;
            }
            _ => { field.push(c); i += 1; }
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    let mut out = Vec::new();
    for r in rows {
        if r.len() < 2 { continue; }
        let p0 = r[0].trim();
        if p0.is_empty() { continue; }
        if (p0.eq_ignore_ascii_case("path") || p0 == "路径" || p0 == "文件夹路径") && r[1].trim().eq_ignore_ascii_case("note") {
            continue;
        }
        let clean = sanitize_note(&r[1]);
        if clean.is_empty() { continue; }
        if clean.chars().count() > MAX_NOTE_CHARS {
            return Err(format!("路径 {} 的备注超过 {} 字，已中止导入", p0, MAX_NOTE_CHARS));
        }
        out.push(NoteRecord { path: note_norm_path(p0), note: clean });
    }
    Ok(out)
}

/// 按 Markdown 表格单元分隔规则切分：仅 \| 视为字面竖线，普通反斜杠原样保留（与 md_escape_cell 严格互逆）
pub fn split_md_cells(line: &str) -> Vec<String> {
    let t = line.trim();
    if !t.starts_with('|') { return Vec::new(); }
    let bytes = t.as_bytes();
    let inner = &t[1..if bytes.len() >= 2 && bytes[bytes.len() - 1] == b'|' { t.len() - 1 } else { t.len() }];
    let chars: Vec<char> = inner.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() && chars[i + 1] == '|' {
            cur.push('|');
            i += 2;
        } else if chars[i] == '|' {
            out.push(cur.trim().to_string());
            cur.clear();
            i += 1;
        } else {
            cur.push(chars[i]);
            i += 1;
        }
    }
    out.push(cur.trim().to_string());
    out
}

pub fn parse_notes_md(text: &str) -> Result<Vec<NoteRecord>, String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if !t.starts_with('|') { continue; }
        if t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')) { continue; }
        let cells = split_md_cells(t);
        if cells.len() < 2 { continue; }
        if cells[0].eq_ignore_ascii_case("path") || cells[0] == "路径" { continue; }
        if cells[0].is_empty() || cells[1].is_empty() { continue; }
        let clean = sanitize_note(&cells[1]);
        if clean.chars().count() > MAX_NOTE_CHARS {
            return Err(format!("路径 {} 的备注超过 {} 字，已中止导入", cells[0], MAX_NOTE_CHARS));
        }
        out.push(NoteRecord { path: note_norm_path(&cells[0]), note: clean });
    }
    Ok(out)
}

pub fn decode_backup_bytes(b: &[u8]) -> String {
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
    decode_ini_bytes(b)
}

/// 自动识别格式：返回 (记录列表, 格式名)
pub fn parse_backup_any(bytes: &[u8]) -> Result<(Vec<NoteRecord>, &'static str), String> {
    let s = decode_backup_bytes(bytes);
    let t = s.trim_start_matches('\u{feff}').trim_start();
    if t.starts_with('{') || t.starts_with('[') {
        return parse_notes_json(&s).map(|r| (r, "JSON"));
    }
    if t.starts_with('#') || t.lines().any(|l| l.trim().starts_with("| path |")) {
        return parse_notes_md(&s).map(|r| (r, "Markdown"));
    }
    parse_notes_csv(&s).map(|r| (r, "CSV"))
}

// =========================================================================
// 3. 文件对话框与导入导出动作（仅写用户指定位置的备份文件与用户主动确认的目标 desktop.ini）
// =========================================================================

fn pick_save_file(owner: HWND, ext: &str, filter_spec: &str, title: &str, default_name: &str) -> Option<String> {
    let mut buf: Vec<u16> = vec![0u16; 1024];
    let init = wide(default_name);
    for (i, u) in init.iter().take(buf.len() - 1).enumerate() {
        buf[i] = *u;
    }
    let filter = wide(filter_spec);
    let wext = wide(ext);
    let wtitle = wide(title);
    unsafe {
        let mut ofn: OPENFILENAMEW = std::mem::zeroed();
        ofn.l_struct_size = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwnd_owner = owner;
        ofn.lpstr_filter = filter.as_ptr();
        ofn.n_filter_index = 1;
        ofn.lpstr_file = buf.as_mut_ptr();
        ofn.n_max_file = buf.len() as u32;
        ofn.lpstr_title = wtitle.as_ptr();
        ofn.lpstr_def_ext = wext.as_ptr();
        ofn.flags = 0x0002 | 0x0800 | 0x0008 | 0x0004; // OVERWRITEPROMPT | PATHMUSTEXIST | NOCHANGEDIR | HIDEREADONLY
        if GetSaveFileNameW(&mut ofn) == 0 {
            return None;
        }
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    if end == 0 { None } else { Some(String::from_utf16_lossy(&buf[..end])) }
}

fn pick_open_backup(owner: HWND) -> Option<String> {
    let mut buf: Vec<u16> = vec![0u16; 1024];
    let filter = wide("备注备份 (*.json;*.csv;*.md)\0*.json;*.csv;*.md\0所有文件 (*.*)\0*.*\0");
    let title = wide("选择要导入的备注备份文件");
    unsafe {
        let mut ofn: OPENFILENAMEW = std::mem::zeroed();
        ofn.l_struct_size = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwnd_owner = owner;
        ofn.lpstr_filter = filter.as_ptr();
        ofn.n_filter_index = 1;
        ofn.lpstr_file = buf.as_mut_ptr();
        ofn.n_max_file = buf.len() as u32;
        ofn.lpstr_title = title.as_ptr();
        ofn.flags = 0x1000 | 0x0800 | 0x0008 | 0x0004; // FILEMUSTEXIST | PATHMUSTEXIST | NOCHANGEDIR | HIDEREADONLY
        if GetOpenFileNameW(&mut ofn) == 0 {
            return None;
        }
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    if end == 0 { None } else { Some(String::from_utf16_lossy(&buf[..end])) }
}

pub fn collect_export_records() -> Vec<NoteRecord> {
    let mut items = (*index_notes_snapshot()).clone();
    if items.is_empty() {
        // 索引尚未建立时直接从已知路径补读一次（不弹窗、不扫盘大范围）
        let paths = known_paths_snapshot();
        for p in paths {
            let n = get_folder_note(&p);
            if !n.trim().is_empty() {
                items.push(NoteItem { path: p, note: n });
            }
        }
    }
    items.sort_by_key(|it| note_path_key(&it.path));
    items.into_iter().map(|it| NoteRecord { path: it.path, note: it.note }).collect()
}

/// kind: 0=JSON, 1=CSV, 2=Markdown；返回导出的记录条数
pub fn export_notes_file(owner: HWND, kind: u8) -> Result<usize, String> {
    let records = collect_export_records();
    if records.is_empty() {
        return Err("当前还没有备注记录可导出，请先点「刷新 / 扫描」或先给文件夹添加备注。".to_string());
    }
    let stamp = {
        let (y, m, d, h, mi) = local_ymdhm_now();
        format!("{:04}{:02}{:02}_{:02}{:02}", y, m, d, h, mi)
    };
    let (ext, filter, name) = match kind {
        1 => ("csv", "CSV 表格 (*.csv)\0*.csv\0\0", format!("FolderRemark备份_{}.csv", stamp)),
        2 => ("md", "Markdown 文档 (*.md)\0*.md\0\0", format!("FolderRemark备份_{}.md", stamp)),
        _ => ("json", "JSON 备份 (*.json)\0*.json\0\0", format!("FolderRemark备份_{}.json", stamp)),
    };
    let path = match pick_save_file(owner, ext, filter, "导出备注备份到…", &name) {
        Some(p) => p,
        None => return Ok(0), // 用户取消另存为
    };
    let content = match kind {
        1 => format_notes_csv(&records),
        2 => format_notes_md(&records),
        _ => format_notes_json(&records),
    };
    // CSV / Markdown 带 UTF-8 BOM 以便 Excel / 记事本直接识别中文；JSON 保持标准无 BOM UTF-8
    std::fs::write(&path, content.as_bytes()).map_err(|e| format!("导出写入失败：{}", e))?;
    Ok(records.len())
}

fn local_ymdhm_now() -> (u32, u32, u32, u32, u32) {
    // 使用已有的本地格式化函数或系统时间近似（只用于文件名）
    let s = fmt_epoch_utc8(epoch_secs_now() as i64);
    // fmt_epoch_utc8 输出形如 2026-12-23 20:30:05 或类似格式，直接提取数字
    let digits: Vec<u32> = s.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).filter_map(|p| p.parse::<u32>().ok()).collect();
    if digits.len() >= 5 {
        (digits[0], digits[1], digits[2], digits[3], digits[4])
    } else {
        (2026, 12, 23, 12, 0)
    }
}

/// 返回 (成功导入条数, 跳过条数, 批次号)
pub fn import_notes_file(owner: HWND) -> Result<(usize, usize, u32), String> {
    let path = match pick_open_backup(owner) {
        Some(p) => p,
        None => return Ok((0, 0, 0)),
    };
    let bytes = std::fs::read(&path).map_err(|e| format!("读取备份文件失败：{}", e))?;
    let (records, fmt) = parse_backup_any(&bytes)?;
    if records.is_empty() {
        return Err("备份文件里没有可导入的非空备注记录。".to_string());
    }
    let mut valid_cnt = 0usize;
    let mut skip_cnt = 0usize;
    let mut overwrite_cnt = 0usize;
    for r in &records {
        if dir_is_valid(&r.path) {
            valid_cnt += 1;
            let cur = get_folder_note(&r.path);
            if !cur.trim().is_empty() && cur != r.note { overwrite_cnt += 1; }
        } else {
            skip_cnt += 1;
        }
    }
    let prompt = format!(
        "检测到 {} 格式备份：共 {} 条备注。\n可导入 {} 条（其中 {} 个文件夹已有备注会被覆盖），{} 条因目标文件夹不存在将跳过。\n\n导入后会作为一个批次写入历史，可在「备注总览 → 撤销中心」按批次一键回滚。\n\n确定现在导入吗？",
        fmt, records.len(), valid_cnt, overwrite_cnt, skip_cnt
    );
    if !confirm_yes(owner, &prompt, "导入备注备份确认") {
        return Ok((0, 0, 0));
    }
    let batch = next_undo_batch();
    let mut ok = 0usize;
    for r in &records {
        if !dir_is_valid(&r.path) { continue; }
        if note_apply(&r.path, &r.note, SRC_IMPORT, batch).is_ok() {
            ok += 1;
        } else {
            skip_cnt += 1;
        }
    }
    refresh_note_index_async(0, false);
    Ok((ok, skip_cnt, batch))
}
