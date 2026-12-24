use crate::*;

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// 按当前 exe 位置生成 MCP 客户端配置（JSON，可直接粘贴）
pub fn mcp_config_json(exe: &str) -> String {
    format!(
        "{{\n  \"mcpServers\": {{\n    \"folder-remark\": {{\n      \"command\": \"{}\",\n      \"args\": [\"--mcp\"]\n    }}\n  }}\n}}",
        json_escape(exe)
    )
}


#[derive(Clone, Debug)]
pub enum JVal {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<JVal>),
    Obj(Vec<(String, JVal)>),
}

impl JVal {
    pub fn get(&self, key: &str) -> Option<&JVal> {
        match self {
            JVal::Obj(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            JVal::Str(s) => Some(s),
            _ => None,
        }
    }
}

pub struct JParser<'a> {
    pub b: &'a [u8],
    pub i: usize,
}

impl<'a> JParser<'a> {
    pub fn new(s: &'a str) -> Self {
        Self { b: s.as_bytes(), i: 0 }
    }
    pub fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }
    pub fn parse(&mut self) -> Result<JVal, String> {
        self.ws();
        let v = self.value()?;
        self.ws();
        if self.i != self.b.len() {
            return Err("trailing data".to_string());
        }
        Ok(v)
    }
    pub fn lit(&mut self, l: &[u8]) -> Result<(), String> {
        if self.b[self.i..].starts_with(l) {
            self.i += l.len();
            Ok(())
        } else {
            Err("bad literal".to_string())
        }
    }
    pub fn hex4(&mut self) -> Result<u16, String> {
        if self.i + 4 > self.b.len() {
            return Err("bad unicode escape".to_string());
        }
        let s = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|_| "bad unicode escape".to_string())?;
        let v = u16::from_str_radix(s, 16).map_err(|_| "bad unicode escape".to_string())?;
        self.i += 4;
        Ok(v)
    }
    pub fn string(&mut self) -> Result<String, String> {
        if self.i >= self.b.len() || self.b[self.i] != b'"' {
            return Err("expected string".to_string());
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            if self.i >= self.b.len() {
                return Err("unterminated string".to_string());
            }
            let c = self.b[self.i];
            if c == b'"' {
                self.i += 1;
                return Ok(out);
            }
            if c == b'\\' {
                self.i += 1;
                if self.i >= self.b.len() {
                    return Err("bad escape".to_string());
                }
                let e = self.b[self.i];
                self.i += 1;
                match e {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let u = self.hex4()?;
                        if (0xD800..0xDC00).contains(&u) {
                            if self.i + 1 < self.b.len() && self.b[self.i] == b'\\' && self.b[self.i + 1] == b'u' {
                                self.i += 2;
                                let lo = self.hex4()?;
                                if (0xDC00..0xE000).contains(&lo) {
                                    let cp = 0x10000 + (((u - 0xD800) as u32) << 10) + (lo - 0xDC00) as u32;
                                    out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                                } else {
                                    out.push('\u{FFFD}');
                                }
                            } else {
                                out.push('\u{FFFD}');
                            }
                        } else {
                            out.push(char::from_u32(u as u32).unwrap_or('\u{FFFD}'));
                        }
                    }
                    _ => return Err("bad escape".to_string()),
                }
            } else if c < 0x80 {
                out.push(c as char);
                self.i += 1;
            } else {
                let rest = std::str::from_utf8(&self.b[self.i..]).map_err(|_| "bad utf8".to_string())?;
                let ch = rest.chars().next().ok_or_else(|| "bad utf8".to_string())?;
                out.push(ch);
                self.i += ch.len_utf8();
            }
        }
    }
    pub fn value(&mut self) -> Result<JVal, String> {
        self.ws();
        if self.i >= self.b.len() {
            return Err("unexpected end".to_string());
        }
        match self.b[self.i] {
            b'n' => {
                self.lit(b"null")?;
                Ok(JVal::Null)
            }
            b't' => {
                self.lit(b"true")?;
                Ok(JVal::Bool(true))
            }
            b'f' => {
                self.lit(b"false")?;
                Ok(JVal::Bool(false))
            }
            b'"' => Ok(JVal::Str(self.string()?)),
            b'[' => {
                self.i += 1;
                let mut a = Vec::new();
                self.ws();
                if self.i < self.b.len() && self.b[self.i] == b']' {
                    self.i += 1;
                    return Ok(JVal::Arr(a));
                }
                loop {
                    a.push(self.value()?);
                    self.ws();
                    if self.i >= self.b.len() {
                        return Err("unterminated array".to_string());
                    }
                    match self.b[self.i] {
                        b',' => self.i += 1,
                        b']' => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err("bad array".to_string()),
                    }
                }
                Ok(JVal::Arr(a))
            }
            b'{' => {
                self.i += 1;
                let mut m = Vec::new();
                self.ws();
                if self.i < self.b.len() && self.b[self.i] == b'}' {
                    self.i += 1;
                    return Ok(JVal::Obj(m));
                }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    if self.i >= self.b.len() || self.b[self.i] != b':' {
                        return Err("expected :".to_string());
                    }
                    self.i += 1;
                    let v = self.value()?;
                    m.push((k, v));
                    self.ws();
                    if self.i >= self.b.len() {
                        return Err("unterminated object".to_string());
                    }
                    match self.b[self.i] {
                        b',' => self.i += 1,
                        b'}' => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err("bad object".to_string()),
                    }
                }
                Ok(JVal::Obj(m))
            }
            b'-' | b'0'..=b'9' => {
                let st = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                    self.i += 1;
                }
                Ok(JVal::Num(String::from_utf8_lossy(&self.b[st..self.i]).into_owned()))
            }
            _ => Err("unexpected token".to_string()),
        }
    }
}

pub const MCP_TOOLS_JSON: &str = r#"[
  {
    "name": "note_query",
    "description": "查询某个文件夹的备注（保存在 desktop.ini 的 InfoTip）。返回是否存在备注及备注内容。",
    "inputSchema": {
      "type": "object",
      "properties": { "path": { "type": "string", "description": "文件夹完整路径，例如 D:\\GAME" } },
      "required": ["path"]
    }
  },
  {
    "name": "note_list",
    "description": "列出某个文件夹下所有带备注的直接子文件夹（不递归）。",
    "inputSchema": {
      "type": "object",
      "properties": { "path": { "type": "string", "description": "要查看的文件夹完整路径" } },
      "required": ["path"]
    }
  },
  {
    "name": "note_add",
    "description": "给文件夹新增备注（写入自动记入撤销历史）。仅当该文件夹还没有备注时成功；已有备注请改用 note_update 或 note_set。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string", "description": "文件夹完整路径" },
        "note": { "type": "string", "description": "备注内容（单行，最多 512 字，可含 #标签 与 @路径 关联）" }
      },
      "required": ["path", "note"]
    }
  },
  {
    "name": "note_update",
    "description": "修改文件夹已有的备注（写入自动记入撤销历史）。仅当已有备注时成功。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string", "description": "文件夹完整路径" },
        "note": { "type": "string", "description": "新的备注内容（最多 512 字）" }
      },
      "required": ["path", "note"]
    }
  },
  {
    "name": "note_set",
    "description": "新增或覆盖文件夹备注（upsert，写入自动记入撤销历史）。note 不能为空，删除请用 note_delete。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string", "description": "文件夹完整路径" },
        "note": { "type": "string", "description": "备注内容（最多 512 字）" }
      },
      "required": ["path", "note"]
    }
  },
  {
    "name": "note_delete",
    "description": "删除文件夹备注（移除 InfoTip，写入自动记入撤销历史，可用 note_undo 恢复）。绝不删除文件夹或其它文件。",
    "inputSchema": {
      "type": "object",
      "properties": { "path": { "type": "string", "description": "文件夹完整路径" } },
      "required": ["path"]
    }
  },
  {
    "name": "folder_inspect",
    "description": "体检单个文件夹：返回路径有效性、备注与字数、文件/子目录/总体积统计、#标签、@关联路径、引用它的反向备注来源与备注是否可能过时。不修改任何东西。",
    "inputSchema": {
      "type": "object",
      "properties": { "path": { "type": "string", "description": "文件夹完整路径" } },
      "required": ["path"]
    }
  },
  {
    "name": "note_search",
    "description": "按关键词和/或 #标签 在备注索引中搜索备注（同时匹配备注正文和路径）。query 与 tag 至少填一个（也可都留空列出前若干条）。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "query": { "type": "string", "description": "搜索关键词（可选）" },
        "tag": { "type": "string", "description": "标签名（可不带 #，可选）" },
        "limit": { "type": "number", "description": "最多返回条数，默认 50，上限 200" }
      },
      "required": []
    }
  },
  {
    "name": "note_batch_set",
    "description": "批量写入备注（新增或覆盖）：先校验全部目录存在且每条备注非空 ≤512 字，任一条非法则整批不写入。全部成功写入共用一个批次号 batch，可用 note_undo 按批次整批回滚。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "items": {
          "type": "array",
          "description": "要写入的 {path, note} 列表（最多 200 条）",
          "items": {
            "type": "object",
            "properties": {
              "path": { "type": "string", "description": "文件夹完整路径" },
              "note": { "type": "string", "description": "备注内容（1~512 字）" }
            },
            "required": ["path", "note"]
          }
        }
      },
      "required": ["items"]
    }
  },
  {
    "name": "note_stats",
    "description": "统计全部已索引备注：带备注目录总数、标签总频次与去重数量、Top 标签排行、最大字数、含 @关联的备注数与可能过时提醒数量。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "refresh": { "type": "boolean", "description": "是否先刷新一次索引（默认 false，仅在索引为空时自动同步刷新）" }
      },
      "required": []
    }
  },
  {
    "name": "note_undo",
    "description": "回滚备注修改（只回滚备注内容，绝不改动用户文件）：传 batch 整批回滚该批次全部修改；或传 path 回滚该文件夹最近一次备注修改。",
    "inputSchema": {
      "type": "object",
      "properties": {
        "batch": { "type": "number", "description": "批次号（可选，与 path 二选一）" },
        "path": { "type": "string", "description": "文件夹完整路径（可选，撤销该目录最近一次修改）" }
      },
      "required": []
    }
  }
]"#;

/// 去掉 JSON 文本里字符串外的空白/换行，保证每条消息是单行（stdio 传输要求）
pub fn minify_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_str = false;
    let mut esc = false;
    for c in s.chars() {
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
        } else {
            match c {
                '"' => {
                    in_str = true;
                    out.push(c);
                }
                ' ' | '\n' | '\r' | '\t' => {}
                _ => out.push(c),
            }
        }
    }
    out
}

pub fn mcp_text_result(id: &str, text: &str, is_err: bool) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{},"result":{{"content":[{{"type":"text","text":"{}"}}],"isError":{}}}}}"#,
        id,
        json_escape(text),
        if is_err { "true" } else { "false" }
    )
}

pub fn mcp_path_arg(args: &JVal) -> Result<String, String> {
    let raw = args.get("path").and_then(|v| v.as_str()).ok_or_else(|| "缺少参数 path（文件夹完整路径）".to_string())?;
    let p = raw.trim().trim_matches('"').trim_end_matches('\\').to_string();
    if p.is_empty() {
        return Err("参数 path 不能为空".to_string());
    }
    let p = if p.len() == 2 && p.ends_with(':') { format!("{}\\", p) } else { p };
    Ok(p)
}

pub fn mcp_note_arg(args: &JVal) -> Result<String, String> {
    let raw = args.get("note").and_then(|v| v.as_str()).ok_or_else(|| "缺少参数 note（备注内容）".to_string())?;
    let n = sanitize_note(raw);
    if n.is_empty() {
        return Err("备注内容不能为空；如需删除备注请使用 note_delete".to_string());
    }
    if n.chars().count() > MAX_NOTE_CHARS {
        return Err(format!("备注太长：{} 字（上限 {} 字）", n.chars().count(), MAX_NOTE_CHARS));
    }
    Ok(n)
}

pub fn mcp_call_tool(name: &str, args: &JVal) -> Result<String, String> {
    match name {
        "note_query" => {
            let p = mcp_path_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let note = get_folder_note(&p);
            if note.trim().is_empty() {
                Ok(format!("没有备注\n文件夹：{}", p))
            } else {
                Ok(format!("文件夹：{}\n备注：{}", p, note))
            }
        }
        "note_list" => {
            let p = mcp_path_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let rd = std::fs::read_dir(&p).map_err(|e| format!("读取目录失败：{}", e))?;
            let mut dirs: Vec<String> = Vec::new();
            for ent in rd.flatten() {
                let is_dir = ent.file_type().map(|t| t.is_dir()).unwrap_or(false);
                if !is_dir {
                    continue;
                }
                dirs.push(ent.path().to_string_lossy().into_owned());
            }
            let mut rows: Vec<String> = Vec::new();
            if dirs.len() <= 8 {
                for ds in &dirs {
                    let note = get_folder_note(ds);
                    if !note.trim().is_empty() {
                        rows.push(format!("{}  ——  {}", ds, note));
                        if rows.len() >= 200 {
                            break;
                        }
                    }
                }
            } else {
                // 多线程并发读子目录备注，再按原目录顺序汇总（输出格式与 200 条上限不变）
                let workers = 8usize.min(dirs.len());
                let chunk = (dirs.len() + workers - 1) / workers;
                let parts: Vec<Vec<(usize, String)>> = std::thread::scope(|s| {
                    let handles: Vec<_> = dirs.chunks(chunk).enumerate().map(|(ci, slice)| {
                        s.spawn(move || {
                            let base = ci * chunk;
                            let mut out = Vec::new();
                            for (off, ds) in slice.iter().enumerate() {
                                let note = get_folder_note(ds);
                                if !note.trim().is_empty() {
                                    out.push((base + off, format!("{}  ——  {}", ds, note)));
                                }
                            }
                            out
                        })
                    }).collect();
                    handles.into_iter().map(|h| h.join().unwrap_or_default()).collect()
                });
                let mut all: Vec<(usize, String)> = parts.into_iter().flatten().collect();
                all.sort_by_key(|(i, _)| *i);
                rows = all.into_iter().take(200).map(|(_, s)| s).collect();
            }
            if rows.is_empty() {
                Ok(format!("{} 下的子文件夹都没有备注。", p))
            } else {
                Ok(format!("{} 下有备注的子文件夹（{} 个）：\n{}", p, rows.len(), rows.join("\n")))
            }
        }
        "note_add" => {
            let p = mcp_path_arg(args)?;
            let n = mcp_note_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let cur = get_folder_note(&p);
            if !cur.trim().is_empty() {
                return Err(format!("该文件夹已有备注，未做修改。可改用 note_update 修改，或先 note_delete 再 note_add。\n当前备注：{}", cur));
            }
            let batch = next_undo_batch();
            note_apply(&p, &n, SRC_MCP, batch)?;
            Ok(format!("已新增备注（批次 #{}，可撤销）\n文件夹：{}\n备注：{}", batch, p, n))
        }
        "note_update" => {
            let p = mcp_path_arg(args)?;
            let n = mcp_note_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let cur = get_folder_note(&p);
            if cur.trim().is_empty() {
                return Err("该文件夹暂无备注，无法修改。请改用 note_add 或 note_set 新增。".to_string());
            }
            let batch = next_undo_batch();
            note_apply(&p, &n, SRC_MCP, batch)?;
            Ok(format!("已更新备注（批次 #{}，可撤销）\n文件夹：{}\n原备注：{}\n新备注：{}", batch, p, cur, n))
        }
        "note_set" => {
            let p = mcp_path_arg(args)?;
            let n = mcp_note_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let existed = !get_folder_note(&p).trim().is_empty();
            let batch = next_undo_batch();
            note_apply(&p, &n, SRC_MCP, batch)?;
            Ok(format!("{}备注（批次 #{}，可撤销）\n文件夹：{}\n备注：{}", if existed { "已更新" } else { "已新增" }, batch, p, n))
        }
        "note_delete" => {
            let p = mcp_path_arg(args)?;
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let existed = !get_folder_note(&p).trim().is_empty();
            let batch = next_undo_batch();
            note_apply(&p, "", SRC_MCP, batch)?;
            if existed {
                Ok(format!("已删除备注（批次 #{}，可用 note_undo 恢复）\n文件夹：{}", batch, p))
            } else {
                Ok(format!("该文件夹本来就没有备注：{}", p))
            }
        }
        "folder_inspect" => {
            let p = note_norm_path(&mcp_path_arg(args)?);
            if !dir_is_valid(&p) {
                return Err(format!("文件夹不存在或不是目录：{}", p));
            }
            let note = get_folder_note(&p);
            let fs = folder_stats_cached(&p);
            let tags = extract_tags(&note);
            let links: Vec<String> = extract_links(&note).into_iter().map(|l| note_expand_env(&l)).collect();
            if index_notes_snapshot().is_empty() { let _ = refresh_note_index_sync(false); }
            let bls = note_backlinks_for(&p, &index_notes_snapshot());
            let stale_txt = match stale_info_for(&p) {
                Some((b, c)) => format!("可能过时（写入时顶层 {} 项，现在 {} 项）", b, c),
                None => "未触发过时提醒".to_string(),
            };
            let trunc_note = if fs.truncated { "（统计达到抽样上限，为下限值）" } else { "" };
            Ok(format!(
                "文件夹：{}\n备注存在：{}\n备注字数：{}/512\n备注：{}\n统计：文件 {} 个、子目录 {} 个、体积约 {}{}\n标签（{}）：{}\n@关联路径（{}）：{}\n反向引用来源（{} 个）：{}\n备注时效：{}",
                p, if note.is_empty() { "否" } else { "是" }, note.chars().count(), if note.is_empty() { "（无）" } else { &note },
                fs.files, fs.dirs, format_bytes_compact(fs.bytes), trunc_note,
                tags.len(), if tags.is_empty() { "无".into() } else { tags.join(", ") },
                links.len(), if links.is_empty() { "无".into() } else { links.join("\n  - ") },
                bls.len(), if bls.is_empty() { "无".into() } else { bls.iter().take(20).cloned().collect::<Vec<_>>().join("\n  - ") },
                stale_txt
            ))
        }
        "note_search" => {
            let q = args.get("query").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
            let tag = args.get("tag").and_then(|v| v.as_str()).unwrap_or("").trim().trim_start_matches('#').to_string();
            let limit = match args.get("limit") {
                Some(JVal::Num(n)) => n.parse::<usize>().unwrap_or(50),
                _ => 50,
            }.clamp(1, 200);
            if index_notes_snapshot().is_empty() { let _ = refresh_note_index_sync(false); }
            let all = index_notes_snapshot();
            let hits = filter_index_arc(&all, &q, &tag, limit);
            if hits.is_empty() {
                Ok(format!("未找到匹配备注（索引共 {} 个带备注目录，query={:?}, tag={:?}）。", all.len(), q, tag))
            } else {
                let lines: Vec<String> = hits.iter().map(|it| format!("{}  ——  {}", it.path, it.note)).collect();
                Ok(format!("匹配到 {} 条备注（显示前 {} 条，索引共 {} 条）：\n{}", lines.len(), hits.len(), all.len(), lines.join("\n")))
            }
        }
        "note_batch_set" => {
            let arr = match args.get("items") {
                Some(JVal::Arr(a)) => a,
                _ => return Err("缺少参数 items（[{path, note}] 数组）".to_string()),
            };
            if arr.is_empty() { return Err("items 不能为空数组".to_string()); }
            if arr.len() > 200 { return Err(format!("单批最多 200 条，当前 {} 条；请拆成多批调用", arr.len())); }
            let mut validated: Vec<(String, String)> = Vec::with_capacity(arr.len());
            for (idx, it) in arr.iter().enumerate() {
                let raw_p = mcp_path_arg(it).map_err(|e| format!("第 {} 项参数错误：{}（整批未写入）", idx + 1, e))?;
                let p = note_norm_path(&raw_p);
                let n = mcp_note_arg(it).map_err(|e| format!("第 {} 项（{}）备注非法：{}（整批未写入）", idx + 1, p, e))?;
                if !dir_is_valid(&p) {
                    return Err(format!("第 {} 项目录不存在：{}（整批未写入，未修改任何备注）", idx + 1, p));
                }
                if let Some(pos) = validated.iter().position(|(x, _)| note_paths_match(x, &p)) {
                    validated[pos].1 = n;
                } else {
                    validated.push((p, n));
                }
            }
            let batch = next_undo_batch();
            let mut ok_c = 0usize;
            let mut errs: Vec<String> = Vec::new();
            for (p, n) in &validated {
                match note_apply(p, n, SRC_MCP, batch) {
                    Ok(_) => ok_c += 1,
                    Err(e) => errs.push(format!("{}: {}", p, e)),
                }
            }
            Ok(format!("批量写入完成：成功 {}/{} 条，批次号 #{}。{}如需回滚本批，调用 note_undo(batch={}) 即可整批恢复。",
                ok_c, validated.len(), batch,
                if errs.is_empty() { String::new() } else { format!("部分写入失败（{}），", errs.join("；")) },
                batch))
        }
        "note_stats" => {
            let refresh = match args.get("refresh") { Some(JVal::Bool(b)) => *b, _ => false };
            if refresh || index_notes_snapshot().is_empty() {
                if refresh { let _ = refresh_note_index_sync(true); } else { let _ = refresh_note_index_sync(false); }
            }
            let all = index_notes_snapshot();
            let (total, tag_freq, tag_distinct, tops, max_len) = index_stats_summary(&all);
            let total_chars: usize = all.iter().map(|it| it.note.chars().count()).sum();
            let avg_chars = if total > 0 { total_chars / total } else { 0 };
            let tagged_cnt = all.iter().filter(|it| !extract_tags(&it.note).is_empty()).count();
            let linked_cnt = all.iter().filter(|it| !extract_links(&it.note).is_empty()).count();
            let stale_cnt = all.iter().take(200).filter(|it| stale_info_for(&it.path).is_some()).count();
            let top_str = if tops.is_empty() { "（暂无标签，建议在备注中加入 #标签）".to_string() } else {
                tops.iter().map(|(t, c)| format!("#{}({})", t, c)).collect::<Vec<_>>().join("、")
            };
            Ok(format!("备注索引统计（仅统计备注，与文件整理无关）：\n带备注目录数：{}\n标签：总使用 {} 次，去重 {} 个，含标签备注 {} 个\nTop 标签：{}\n字数：平均 {} 字，最大 {} / 512 字\n含 @关联 的备注：{} 个\n可能过时提醒：{} 个（抽样前 200 条）",
                total, tag_freq, tag_distinct, tagged_cnt, top_str, avg_chars, max_len, linked_cnt, stale_cnt))
        }
        "note_undo" => {
            let b_opt = match args.get("batch") {
                Some(JVal::Num(n)) => n.parse::<u32>().ok(),
                Some(JVal::Str(s)) => s.trim().parse::<u32>().ok(),
                _ => None,
            };
            if let Some(b) = b_opt {
                let (n, err) = note_undo_batch(b);
                if n == 0 { return Err(format!("批次 #{} 无可回滚记录或回滚失败：{}", b, err)); }
                return Ok(format!("已整批回滚批次 #{} 的 {} 条备注到修改前内容（仅回滚备注，未触碰文件）。{}", b, n, if err.is_empty() { String::new() } else { format!(" 提示：{}", err) }));
            }
            if let Some(raw_p) = args.get("path").and_then(|v| v.as_str()) {
                let p = note_norm_path(raw_p);
                match note_undo_dir_last(&p) {
                    Ok(restored) => return Ok(format!("已回滚文件夹最近一次备注修改（仅回滚备注）：\n文件夹：{}\n已恢复为：{}", p, if restored.is_empty() { "（无备注）".into() } else { restored })),
                    Err(e) => return Err(format!("回滚失败：{}", e)),
                }
            }
            Err("请提供 batch（整批回滚）或 path（回滚该目录最近一次修改）之一".to_string())
        }
        other => Err(format!("未知工具：{}", other)),
    }
}

pub fn run_mcp() {
    use std::io::{BufRead, Write};
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let req = match JParser::new(line).parse() {
            Ok(v) => v,
            Err(_) => {
                let _ = writeln!(out, r#"{{"jsonrpc":"2.0","id":null,"error":{{"code":-32700,"message":"Parse error"}}}}"#);
                let _ = out.flush();
                continue;
            }
        };
        let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
        let id_opt = match req.get("id") {
            None => None,
            Some(JVal::Num(n)) => Some(n.clone()),
            Some(JVal::Str(s)) => Some(format!("\"{}\"", json_escape(s))),
            Some(JVal::Null) => Some("null".to_string()),
            Some(_) => Some("null".to_string()),
        };
        // 通知（无 id）或 notifications/* 不需要回复
        if id_opt.is_none() || method.starts_with("notifications/") {
            continue;
        }
        let id = id_opt.unwrap();
        let params = req.get("params");
        let reply = match method {
            "initialize" => {
                let pv = params.and_then(|p| p.get("protocolVersion")).and_then(|v| v.as_str()).unwrap_or("2024-11-05");
                format!(
                    r#"{{"jsonrpc":"2.0","id":{},"result":{{"protocolVersion":"{}","capabilities":{{"tools":{{}}}},"serverInfo":{{"name":"folder-remark","version":"{}"}},"instructions":"你是 Windows 文件夹备注助手（只负责备注，绝不移动、重命名或删除用户的文件/文件夹）。备注存于 desktop.ini InfoTip，最多 512 字。工具共 11 个：note_query 查询、note_list 列出子目录备注、note_add 新增、note_update 修改、note_set 覆盖、note_delete 删除、folder_inspect 目录体检（统计/标签/@关联/反链/过时）、note_search 关键词与 #标签 搜索、note_batch_set 整批校验后批量写入、note_stats 备注统计、note_undo 回滚。约定：善用 #标签 与 @目录路径 建立关联；所有写操作返回批次号 batch 并记入撤销历史，批量写入后请告知用户批次号；若用户要求撤回或你发现改错，主动用 note_undo(batch) 或 note_undo(path) 回滚。path 用文件夹完整路径。"}}}}"#,
                    id,
                    json_escape(pv),
                    APP_VERSION
                )
            }
            "ping" => format!(r#"{{"jsonrpc":"2.0","id":{},"result":{{}}}}"#, id),
            "tools/list" => format!(r#"{{"jsonrpc":"2.0","id":{},"result":{{"tools":{}}}}}"#, id, minify_json(MCP_TOOLS_JSON)),
            "tools/call" => {
                let name = params.and_then(|p| p.get("name")).and_then(|v| v.as_str()).unwrap_or("");
                let empty = JVal::Obj(Vec::new());
                let args = params.and_then(|p| p.get("arguments")).unwrap_or(&empty);
                match mcp_call_tool(name, args) {
                    Ok(text) => mcp_text_result(&id, &text, false),
                    Err(text) => mcp_text_result(&id, &text, true),
                }
            }
            other => format!(
                r#"{{"jsonrpc":"2.0","id":{},"error":{{"code":-32601,"message":"Method not found: {}"}}}}"#,
                id,
                json_escape(other)
            ),
        };
        let _ = writeln!(out, "{}", reply);
        let _ = out.flush();
    }
}



pub fn ai_note_prompt_text() -> String {
    [
        "【角色】你是我的 Windows 文件夹备注助手，通过 folder-remark MCP 工具帮我维护和检索文件夹备注。",
        "【硬边界】你只负责“备注”这一件事：严禁移动、重命名、删除或整理我的任何文件/文件夹；备注只写入各文件夹 desktop.ini 的 InfoTip（每条不超过 512 字）。",
        "【备注规范】1) 保持一句话说清重点，别把字数进度或文件统计手抄进备注；2) 主动使用 #标签 分类（例如 #项目 #素材 #待办），方便以后用 note_search 检索；3) 目录之间有包含或关联关系时，用 @目录路径（含空格写 @\"路径\"）互相引用，支持双向关联；4) 改过多次的内容注意「可能过时」提示，用 folder_inspect 核实后再改写。",
        "【标准流程】1) 动手前先用 note_query / note_search / folder_inspect 查看现状，路径拿不准先问我，不要猜。2) 单目录修改用 note_add / note_update / note_set，删除备注用 note_delete（删除文件本体绝对禁止）。3) 多目录修改一律用 note_batch_set（工具会先整批校验目录存在与字数，任一条不合法整批不写）。4) 每次写操作返回的批次号 batch 请简短告诉我（例如“已写入 12 条，批次 #42”）。5) 如果我反悔、说改错了，或你自查发现写错，立刻调用 note_undo(batch=批次号) 或 note_undo(path=目录) 回滚备注，并告诉我恢复结果。",
        "【自检】开始任务时先确认已加载 folder-remark 的 11 个工具；如果没有连上 MCP，提醒我复制 MCP 配置而不是编造结果。",
    ].join("\n")
}