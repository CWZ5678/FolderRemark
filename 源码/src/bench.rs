//! 内置核心性能基准（FolderRemark --bench 运行，Release 优化编译下对比旧算法与优化后实现）
//! 纯内存计算 + 只读目录枚举 + 内存 GDI 位图绘制，不写用户备注、不改注册表设置。
use crate::*;
use std::time::Instant;

// ================= 原版实现逐字保留（作为同二进制、同优化级别的 A/B 对照） =================

pub fn legacy_extract_tags(note: &str) -> Vec<String> {
    let chars: Vec<(usize, char)> = note.char_indices().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i].1 == '#' {
            let prev_ok = if i == 0 {
                true
            } else {
                let p = chars[i - 1].1;
                p.is_whitespace() || (p.is_ascii_punctuation() && p != '/' && p != '\\') || (!p.is_ascii() && p != '，' && p != '。')
            };
            if prev_ok {
                let mut j = i + 1;
                let mut tag = String::new();
                while j < chars.len() {
                    let c = chars[j].1;
                    if c.is_alphanumeric() || c == '_' || c == '-' {
                        if tag.chars().count() < 20 {
                            tag.push(c);
                        }
                        j += 1;
                    } else {
                        break;
                    }
                }
                if !tag.is_empty() && !tag.chars().all(|c| c.is_ascii_digit()) && !out.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
                    out.push(tag);
                    if out.len() >= 12 { break; }
                }
                i = j.max(i + 1);
                continue;
            }
        }
        i += 1;
    }
    out
}

pub fn legacy_filter_note_items(items: &[NoteItem], query: &str, tag: &str, limit: usize) -> Vec<NoteItem> {
    let q = query.trim().to_lowercase();
    let t = tag.trim().trim_start_matches('#').to_lowercase();
    let mut out = Vec::new();
    for it in items {
        if !t.is_empty() {
            let has = legacy_extract_tags(&it.note).iter().any(|x| x.to_lowercase() == t);
            if !has { continue; }
        }
        if !q.is_empty() {
            let in_note = it.note.to_lowercase().contains(&q);
            let in_path = it.path.to_lowercase().contains(&q);
            if !in_note && !in_path { continue; }
        }
        out.push(it.clone());
        if out.len() >= limit { break; }
    }
    out
}

fn legacy_index_stats_summary(items: &[NoteItem]) -> (usize, usize, usize, Vec<(String, usize)>, usize) {
    let mut tag_counts: HashMap<String, usize> = HashMap::new();
    let mut tag_names: HashMap<String, String> = HashMap::new();
    let mut max_len = 0usize;
    for it in items {
        for t in legacy_extract_tags(&it.note) {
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

fn legacy_stale_info_for(dir: &str) -> Option<(u32, u32)> {
    let key = note_path_key(dir);
    let cur = std::fs::read_dir(dir).map(|r| r.count() as u32).unwrap_or(0);
    stale_info_from_list(&snapshots_map_read(), &key, cur)
}

unsafe fn legacy_round_box_one(hdc: HDC, rc: &RECT, radius: i32, fill: u32, border: Option<u32>) {
    let g = GP_CUR.with(|c| c.get());
    if g.is_null() { return; }
    let inset = if border.is_some() { 0.5 } else { 0.0 };
    let x = rc.left as f32 + inset;
    let y = rc.top as f32 + inset;
    let w = (rc.right - rc.left) as f32 - inset * 2.0;
    let h = (rc.bottom - rc.top) as f32 - inset * 2.0;
    if w <= 0.5 || h <= 0.5 { return; }
    let p = gp_round_path(x, y, w, h, (radius as f32 - inset).max(0.0));
    if !p.is_null() {
        GdipFillPath(g, cached_gp_brush(to_argb(fill)), p);
        if let Some(bc) = border {
            GdipDrawPath(g, cached_gp_pen(to_argb(bc), 1.0, false), p);
        }
        GdipDeletePath(p);
    }
}

pub fn make_bench_dataset(n: usize) -> Vec<NoteItem> {
    let mut out = Vec::with_capacity(n);
    let themes = ["季度复盘", "设计规范", "项目归档", "Rust 框架", "会议纪要", "客户合同", "灵感收集", "发布清单"];
    let tags = ["#设计", "#重要", "#Rust", "#待办", "#参考", "#归档", "#2026", "#备忘"];
    for i in 0..n {
        let t = themes[i % themes.len()];
        let tg = tags[(i * 7) % tags.len()];
        let tg2 = tags[(i * 3 + 1) % tags.len()];
        let note = format!("{} 第{}批：Windows 文件夹备注与 UI 重构方案 {}{} #标签-{} 详见 https://example.com/doc#sec 与 C# 工具链配合", t, i % 97, tg, tg2, i % 13);
        let path = format!("D:\\资料库\\{}\\子项目_{:05}\\Archive_{}", t, i, i % 41);
        out.push(NoteItem { path, note });
    }
    out
}

struct BenchRow {
    name: &'static str,
    unit: &'static str,
    old_ms: f64,
    new_ms: f64,
}

impl BenchRow {
    fn speedup(&self) -> f64 { if self.new_ms > 0.0 { self.old_ms / self.new_ms } else { f64::INFINITY } }
}

pub fn run_perf_bench() {
    attach_console();
    // 固定浅色主题且不读深浅色交叉淡化，保证绘制基准可重复
    DARK_MODE.store(false, Ordering::Relaxed);
    THEME_PERMILLE.store(1000, Ordering::Relaxed);

    let n_items = 10_000usize;
    let items = make_bench_dataset(n_items);
    bench_set_index_memory(items.clone());

    // 先做等价性自检：新旧算法结果必须完全一致
    for q in ["设计", "rust", "归档", "2026", "#设计", "项目_000", "sEc"] {
        let tag = if let Some(rest) = q.strip_prefix('#') { rest } else { "" };
        let a = legacy_filter_note_items(&items, q.trim_start_matches('#'), tag, 600);
        let b = filter_note_items(&items, q, tag, 600);
        assert_eq!(a, b, "filter equivalence failed for query={:?}", q);
    }
    assert_eq!(index_stats_summary(&items), legacy_index_stats_summary(&items), "stats summary mismatch");
    for m in MOD_CATALOG {
        assert_eq!(mod_is_hidden(m.key), crate::modcfg::legacy_mod_is_hidden_key(m.key), "mod_is_hidden mismatch");
    }

    let mut rows: Vec<BenchRow> = Vec::new();

    // 1. 标签提取 10,000 条（5 次取平均）
    for _ in 0..2 { let _ = legacy_extract_tags(&items[123].note); }
    let mut o_acc = 0f64; let mut n_acc = 0f64;
    for _ in 0..5 {
        let t0 = Instant::now();
        for it in &items { std::hint::black_box(legacy_extract_tags(&it.note)); }
        o_acc += t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        for it in &items { std::hint::black_box(extract_tags(&it.note)); }
        n_acc += t1.elapsed().as_secs_f64() * 1000.0;
    }
    rows.push(BenchRow { name: "标签流式解析 (10,000 条备注)", unit: "ms/全量", old_ms: o_acc / 5.0, new_ms: n_acc / 5.0 });

    // 2. 搜索过滤（模拟用户输入 20 个查询）
    let queries = ["设计", "rust", "项目归档", "mcp", "合同", "2026", "方案", "标签", "复盘", "ui"];
    let items_arc = std::sync::Arc::new(items.clone());
    // 先记录冷建缓存耗时（透明展示），再测稳态缓存命中后的 20 次连续搜索
    let cold_t = Instant::now();
    std::hint::black_box(filter_index_arc(&items_arc, "__cold_build_warmup__", "", 600));
    let cold_build_ms = cold_t.elapsed().as_secs_f64() * 1000.0;
    let mut qs_o: Vec<f64> = Vec::new(); let mut qs_n: Vec<f64> = Vec::new();
    for _ in 0..11 {
        let t0 = Instant::now();
        for r in 0..20 { std::hint::black_box(legacy_filter_note_items(&items, queries[r % queries.len()], "", 600)); }
        qs_o.push(t0.elapsed().as_secs_f64() * 1000.0);
        let t1 = Instant::now();
        for r in 0..20 { std::hint::black_box(filter_index_arc(&items_arc, queries[r % queries.len()], "", 600)); }
        qs_n.push(t1.elapsed().as_secs_f64() * 1000.0);
    }
    qs_o.sort_by(|a, b| a.partial_cmp(b).unwrap());
    qs_n.sort_by(|a, b| a.partial_cmp(b).unwrap());
    rows.push(BenchRow { name: "索引搜索 (20 次连续过滤, 中位数)", unit: "ms/20次", old_ms: qs_o[5], new_ms: qs_n[5] });
    for (q, tg) in [("rust", ""), ("设计", ""), ("方案", "归档"), ("", "标签-2")] {
        assert_eq!(filter_index_arc(&items_arc, q, tg, 600), legacy_filter_note_items(&items, q, tg, 600), "filter_index_arc != legacy");
    }

    // 3. 60 帧连续绘制时的「索引快照 + 全量标签统计」
    for _ in 0..2 { let s = legacy_index_notes_snapshot(); let _ = legacy_index_stats_summary(&s); }
    let mut so = 0f64; let mut sn = 0f64;
    for _ in 0..5 {
        let t0 = Instant::now();
        for _ in 0..60 {
            let s = legacy_index_notes_snapshot();
            std::hint::black_box(legacy_index_stats_summary(&s));
        }
        so += t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        for _ in 0..60 {
            let s = index_notes_snapshot();
            std::hint::black_box(index_stats_cached());
            std::hint::black_box(s.len());
        }
        sn += t1.elapsed().as_secs_f64() * 1000.0;
    }
    rows.push(BenchRow { name: "60 帧快照获取+统计摘要", unit: "ms/60帧", old_ms: so / 5.0, new_ms: sn / 5.0 });

    // 4. 20 帧 × 10 可见行的「可能过时」查询（真实目录只读枚举 C:\Windows，绝不写文件）
    let sys_dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let mut tso = 0f64; let mut tsn = 0f64;
    // 预热新版缓存与系统文件缓存，测稳态每帧成本（等价于鼠标悬停/动画连续帧）
    for _ in 0..3 { let _ = stale_info_for(&sys_dir); }
    for _ in 0..3 {
        let t0 = Instant::now();
        for _f in 0..20 {
            for _row in 0..10 { std::hint::black_box(legacy_stale_info_for(&sys_dir)); }
        }
        tso += t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        for _f in 0..20 {
            for _row in 0..10 { std::hint::black_box(stale_info_for(&sys_dir)); }
        }
        tsn += t1.elapsed().as_secs_f64() * 1000.0;
    }
    assert_eq!(stale_info_for(&sys_dir), legacy_stale_info_for(&sys_dir), "stale info mismatch");
    rows.push(BenchRow { name: "过时检查 20帧×10行 (真实目录)", unit: "ms/200次", old_ms: tso / 3.0, new_ms: tsn / 3.0 });

    // 5. 模块显隐判断 200,000 次，交错 9 轮取中位数
    let (mut mos, mut mns) = (Vec::new(), Vec::new());
    for _ in 0..9 {
        let t0 = Instant::now();
        for r in 0..200_000usize { std::hint::black_box(crate::modcfg::legacy_mod_is_hidden_key(MOD_CATALOG[r % MOD_CATALOG.len()].key)); }
        mos.push(t0.elapsed().as_secs_f64() * 1000.0);
        let t1 = Instant::now();
        for r in 0..200_000usize { std::hint::black_box(mod_is_hidden(MOD_CATALOG[r % MOD_CATALOG.len()].key)); }
        mns.push(t1.elapsed().as_secs_f64() * 1000.0);
    }
    mos.sort_by(|a, b| a.partial_cmp(b).unwrap());
    mns.sort_by(|a, b| a.partial_cmp(b).unwrap());
    rows.push(BenchRow { name: "模块显隐查询 (20 万次)", unit: "ms/20万次", old_ms: mos[4], new_ms: mns[4] });

    // 6. GDI+ 圆角路径池绘制：120 个圆角控件，旧版每次新建/删除路径 vs 单槽路径池复用（同一 DDB 内存画布纯 GDI+）
    let screen_dc = unsafe { GetDC(null_mut()) };
    let mem_dc = unsafe { CreateCompatibleDC(screen_dc) };
    let bmp = unsafe { CreateCompatibleBitmap(screen_dc, 960, 620) };
    let old_bmp = unsafe { SelectObject(mem_dc, bmp) };
    let shapes: Vec<(RECT, u32, Option<u32>)> = (0..120).map(|i| {
        let col = i % 5;
        let row = i / 5;
        let wcol = (col % 4) * 34; let hrow = (row % 3) * 6;
        let rc = RECT { left: 170 + col as i32 * 152, top: 24 + row as i32 * 38, right: 300 + wcol as i32 + col as i32 * 152, bottom: 54 + hrow as i32 + row as i32 * 38 };
        (rc, if i % 7 == 0 { C_NAV_ACTIVE_BG() } else { C_SURFACE() }, if i % 9 == 0 { Some(C_ACCENT()) } else { None })
    }).collect();
    let mut gp_token: usize = 0;
    let gp_in = GdiplusStartupInput { version: 1, debug_event_callback: std::ptr::null(), suppress_background_thread: 0, suppress_external_codecs: 0 };
    let gp_started = unsafe { GdiplusStartup(&mut gp_token, &gp_in, std::ptr::null_mut()) } == 0;
    let mut o_samples: Vec<f64> = Vec::new();
    let mut n_samples: Vec<f64> = Vec::new();
    for _ in 0..11 {
        let t0 = Instant::now();
        with_gp(mem_dc, || {
            for (r, f, b) in &shapes { unsafe { legacy_round_box_one(mem_dc, r, 10, *f, *b); } }
        });
        o_samples.push(t0.elapsed().as_secs_f64() * 1000.0);

        let t1 = Instant::now();
        with_gp(mem_dc, || {
            for (r, f, b) in &shapes { round_box(mem_dc, r, 10, *f, *b); }
        });
        n_samples.push(t1.elapsed().as_secs_f64() * 1000.0);
    }
    if gp_started { unsafe { GdiplusShutdown(gp_token); } }
    o_samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    n_samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    rows.push(BenchRow { name: "圆角路径池绘制 (120 控件/帧, 纯GDI+中位数)", unit: "ms/帧", old_ms: o_samples[5], new_ms: n_samples[5] });

    // 7. 局部重绘 BitBlt：整窗 960×620 vs 脏矩形 640×160（同一内存位图）
    let dst_dc = unsafe { CreateCompatibleDC(screen_dc) };
    let dst_bmp = unsafe { CreateCompatibleBitmap(screen_dc, 960, 620) };
    let dst_old = unsafe { SelectObject(dst_dc, dst_bmp) };
    let mut bo = 0f64; let mut bn = 0f64;
    for _ in 0..3 {
        let t0 = Instant::now();
        for _ in 0..200 { unsafe { BitBlt(dst_dc, 0, 0, 960, 620, mem_dc, 0, 0, 0x00CC0020); } }
        bo += t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        for _ in 0..200 { unsafe { BitBlt(dst_dc, 160, 20, 640, 160, mem_dc, 160, 20, 0x00CC0020); } }
        bn += t1.elapsed().as_secs_f64() * 1000.0;
    }
    rows.push(BenchRow { name: "BitBlt 像素拷贝 (整窗 vs 脏矩形)", unit: "ms/200次", old_ms: bo / 3.0, new_ms: bn / 3.0 });
    // 8. 撤销日志快照（2,000 条含长备注的记录，读取 60 帧：深拷贝 Vec vs Arc 共享引用）
    let ulist: Vec<UndoEntry> = (0..2000).map(|i| UndoEntry {
        ts: 1_700_000_000 + i as u64, batch: (i / 5) as u32, src: SRC_MANUAL,
        dir: format!("D:\\资料库\\项目_{:04}\\子目录", i),
        old_note: format!("第 {} 条历史备注的原始内容：方案对比与评审记录，包含若干标签 #归档 #复盘", i),
        new_note: format!("第 {} 条历史备注的新内容：更新后的季度计划与任务分工安排 #计划", i),
    }).collect();
    let ulist_arc = std::sync::Arc::new(ulist.clone());
    let mut uo = 0f64; let mut un = 0f64;
    for _ in 0..3 {
        let t0 = Instant::now();
        for _ in 0..600 { std::hint::black_box(ulist.clone()); }
        uo += t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        for _ in 0..60_000 { std::hint::black_box(ulist_arc.clone()); }
        un += t1.elapsed().as_secs_f64() * 1000.0 / 100.0;
    }
    rows.push(BenchRow { name: "撤销日志快照 (2000 条 × 600 帧)", unit: "ms/600帧", old_ms: uo / 3.0, new_ms: un / 3.0 });

    // 9. 整帧闭包直接交错计时 31 轮取中位数：
    // A. 单帧数据准备逻辑（索引快照+统计摘要+10行过时检查+撤销日志快照，即原 draw_ui 每帧主线程前置计算，不含光栅化）
    // B. 含 1 次搜索过滤的单帧数据与交互逻辑
    let mut d_old: Vec<f64> = Vec::new(); let mut d_new: Vec<f64> = Vec::new();
    let mut s_old: Vec<f64> = Vec::new(); let mut s_new: Vec<f64> = Vec::new();
    for _ in 0..31 {
        let t0 = Instant::now();
        {
            let snap = legacy_index_notes_snapshot();
            std::hint::black_box(index_stats_summary(&snap));
            for _ in 0..10 { std::hint::black_box(legacy_stale_info_for(&sys_dir)); }
            std::hint::black_box(ulist.clone());
        }
        d_old.push(t0.elapsed().as_secs_f64() * 1000.0);

        let t1 = Instant::now();
        {
            std::hint::black_box(index_notes_snapshot());
            let _ = index_stats_cached();
            for _ in 0..10 { std::hint::black_box(stale_info_for(&sys_dir)); }
            std::hint::black_box(ulist_arc.clone());
        }
        d_new.push(t1.elapsed().as_secs_f64() * 1000.0);

        let t2 = Instant::now();
        {
            let snap = legacy_index_notes_snapshot();
            std::hint::black_box(index_stats_summary(&snap));
            std::hint::black_box(legacy_filter_note_items(&items, "设计", "", 600));
            for _ in 0..10 { std::hint::black_box(legacy_stale_info_for(&sys_dir)); }
            std::hint::black_box(ulist.clone());
        }
        s_old.push(t2.elapsed().as_secs_f64() * 1000.0);

        let t3 = Instant::now();
        {
            std::hint::black_box(index_notes_snapshot());
            let _ = index_stats_cached();
            std::hint::black_box(filter_index_arc(&items_arc, "设计", "", 600));
            for _ in 0..10 { std::hint::black_box(stale_info_for(&sys_dir)); }
            std::hint::black_box(ulist_arc.clone());
        }
        s_new.push(t3.elapsed().as_secs_f64() * 1000.0);
    }
    d_old.sort_by(|a, b| a.partial_cmp(b).unwrap());
    d_new.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s_old.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s_new.sort_by(|a, b| a.partial_cmp(b).unwrap());
    rows.push(BenchRow { name: "单帧数据准备逻辑 (快照+统计+10行检查+撤销, 中位数)", unit: "ms/帧", old_ms: d_old[15], new_ms: d_new[15] });
    rows.push(BenchRow { name: "单帧数据与搜索逻辑 (再含1次过滤, 中位数)", unit: "ms/帧", old_ms: s_old[15], new_ms: s_new[15] });
    unsafe {
        SelectObject(dst_dc, dst_old); DeleteObject(dst_bmp); DeleteDC(dst_dc);
        SelectObject(mem_dc, old_bmp); DeleteObject(bmp); DeleteDC(mem_dc);
        ReleaseDC(null_mut(), screen_dc);
    }

    console_out("=== FolderRemark 核心框架性能基准 (10,000 条索引, Release -O) ===\r\n");
    for r in &rows {
        console_out(&format!("BENCH|{}|{:.3}|{:.3}|{:.2}\r\n", r.name, r.old_ms, r.new_ms, r.speedup()));
    }

    let mut report = String::from("FolderRemark Perf Benchmark (10,000 notes, Release -O + LTO)\n");
    for r in &rows {
        report.push_str(&format!("{}\t{:.4}\t{:.5}\t{:.2}\n", r.name, r.old_ms, r.new_ms, r.speedup()));
    }

    report.push_str(&format!("注: 索引搜索冷建预小写缓存一次耗时 {:.2} ms (仅索引内容变化时重建一次); \n", cold_build_ms));
    let _ = std::fs::write(std::env::temp_dir().join("fr_bench_result.txt"), report);
}
