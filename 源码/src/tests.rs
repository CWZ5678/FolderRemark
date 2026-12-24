use super::*;

#[test]
fn utf16_le_and_be_bom_decode() {
    // UTF-16 LE BOM + "N"
    assert_eq!(decode_ini_bytes(&[0xFF, 0xFE, b'N', 0x00]), "N");
    // UTF-16 BE BOM + "N"（P0-1 回归）
    assert_eq!(decode_ini_bytes(&[0xFE, 0xFF, 0x00, b'N']), "N");
    // BE 中文 "备注"：U+5907 U+6CE8
    assert_eq!(decode_ini_bytes(&[0xFE, 0xFF, 0x59, 0x07, 0x6C, 0xE8]), "备注");
    // UTF-8 BOM 与无 BOM 回退
    assert_eq!(decode_ini_bytes(&[0xEF, 0xBB, 0xBF, b'h', b'i']), "hi");
    assert_eq!(decode_ini_bytes("plain".as_bytes()), "plain");
}

#[test]
fn encode_ini_roundtrip_is_utf16le() {
    let bytes = encode_ini("[.ShellClassInfo]\r\nInfoTip=备注ABC\r\n");
    assert_eq!(&bytes[..2], &[0xFF, 0xFE]);
    let s = decode_ini_bytes(&bytes);
    assert!(s.contains("InfoTip=备注ABC"));
}

#[test]
fn update_infotip_merges_and_preserves_other_keys() {
    let base = "[.ShellClassInfo]\r\nIconResource=shell32.dll,0\r\nInfoTip=旧备注\r\n";
    let out = update_infotip(base, Some("新备注")).unwrap();
    assert!(out.contains("IconResource=shell32.dll,0"));
    assert!(out.contains("InfoTip=新备注"));
    assert!(!out.contains("旧备注"));
    assert_eq!(parse_note(&out), "新备注");
}

#[test]
fn update_infotip_remove_drops_key_and_empty_file() {
    let base = "[.ShellClassInfo]\r\nIconResource=a.dll,1\r\nInfoTip=x\r\n";
    let out = update_infotip(base, None).unwrap();
    assert!(out.contains("IconResource=a.dll,1"));
    assert!(!out.contains("InfoTip="));
    assert_eq!(parse_note(&out), "");
    // 只有 InfoTip 时删除后整文件应删除
    assert!(update_infotip("[.ShellClassInfo]\r\nInfoTip=x\r\n", None).is_none());
    assert!(update_infotip("", None).is_none());
}

#[test]
fn update_infotip_creates_section_when_missing() {
    let out = update_infotip("", Some("仅备注")).unwrap();
    assert!(out.contains("[.ShellClassInfo]"));
    assert_eq!(parse_note(&out), "仅备注");
}

#[test]
fn sanitize_note_collapses_whitespace() {
    assert_eq!(sanitize_note("  a\r\n b\t c   d  "), "a b c d");
    assert_eq!(sanitize_note(" \r\n\t "), "");
}

#[test]
fn shortcut_parse_format_valid() {
    let save = ScKey::parse("Ctrl+Enter").unwrap();
    assert_eq!(save, sc_save_default());
    assert_eq!(save.format(), "Ctrl+Enter");
    assert_eq!(save.label(), "Ctrl + Enter");
    let cancel = ScKey::parse("Esc").unwrap();
    assert_eq!(cancel, sc_cancel_default());
    assert!(shortcut_valid(&cancel));
    let del = ScKey::parse("ctrl+delete").unwrap();
    assert_eq!(del.format(), "Ctrl+Delete");
    assert!(shortcut_valid(&del));
    let f2 = ScKey::parse("Ctrl+Shift+F2").unwrap();
    assert_eq!(f2.format(), "Ctrl+Shift+F2");
    assert_eq!(f2.vk, 113);
    assert!(shortcut_valid(&f2));
    // 普通字母不允许单按（会抢文字输入）
    let plain_a = ScKey::parse("A").unwrap();
    assert!(!shortcut_valid(&plain_a));
    // 非法输入
    assert!(ScKey::parse("Ctrl+").is_none());
    assert!(ScKey::parse("Foo").is_none());
    assert!(ScKey::parse("Ctrl+Ctrl").is_none());
    assert_eq!(name_to_vk("F12"), Some(123));
    assert_eq!(vk_to_name(123).as_deref(), Some("F12"));
}

#[test]
fn normalize_entry_and_json_escape() {
    assert_eq!(normalize_entry("\"D:\\Tools\\FolderRemark\\\""), "d:\\tools\\folderremark");
    assert_eq!(json_escape("a\"b\\c\n\t\u{1}"), "a\\\"b\\\\c\\n\\t\\u0001");
}

fn temp_test_dir(tag: &str) -> String {
    let mut p = std::env::temp_dir();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    p.push(format!("fr_unit_{}_{}_{}", tag, std::process::id(), nanos));
    std::fs::create_dir_all(&p).unwrap();
    p.to_string_lossy().into_owned()
}

#[test]
fn set_note_sets_attrs_and_delete_clears_readonly() {
    let dir = temp_test_dir("note");
    let wdir = wide(&dir);
    let ini = ini_path(&dir);

    set_folder_note(&dir, "新的备注").unwrap();
    assert_eq!(get_folder_note(&dir), "新的备注");
    unsafe {
        let ia = GetFileAttributesW(wide(&ini).as_ptr());
        assert_ne!(ia, INVALID_FILE_ATTRS);
        assert_eq!(ia & (FILE_ATTR_HIDDEN | FILE_ATTR_SYSTEM), FILE_ATTR_HIDDEN | FILE_ATTR_SYSTEM);
        let da = GetFileAttributesW(wdir.as_ptr());
        assert_ne!(da & FILE_ATTR_READONLY, 0);
    }
    // 再写一次（覆盖已隐藏/系统文件，走原子替换路径）
    set_folder_note(&dir, "第二次覆盖").unwrap();
    assert_eq!(get_folder_note(&dir), "第二次覆盖");

    // 删除备注：desktop.ini 无其他内容 -> 文件删除、文件夹只读撤销
    delete_folder_note(&dir).unwrap();
    assert!(!std::path::Path::new(&ini).exists());
    assert_eq!(get_folder_note(&dir), "");
    unsafe {
        let da = GetFileAttributesW(wdir.as_ptr());
        assert_eq!(da & FILE_ATTR_READONLY, 0);
        SetFileAttributesW(wdir.as_ptr(), FILE_ATTR_NORMAL);
    }
    std::fs::remove_dir(&dir).unwrap();
}

#[test]
fn set_note_keeps_ini_when_other_keys_remain() {
    let dir = temp_test_dir("note2");
    let ini = ini_path(&dir);
    std::fs::write(&ini, encode_ini("[.ShellClassInfo]\r\nIconResource=shell32.dll,0\r\nInfoTip=旧\r\n")).unwrap();
    set_folder_note(&dir, "新").unwrap();
    let text = read_ini(&dir).unwrap();
    assert!(text.contains("IconResource=shell32.dll,0"));
    assert_eq!(get_folder_note(&dir), "新");
    delete_folder_note(&dir).unwrap();
    let text = read_ini(&dir).unwrap();
    assert!(text.contains("IconResource=shell32.dll,0"));
    assert_eq!(parse_note(&text), "");
    // 清理（desktop.ini 仍在，含隐藏/系统属性）
    unsafe {
        SetFileAttributesW(wide(&ini).as_ptr(), FILE_ATTR_NORMAL);
        SetFileAttributesW(wide(&dir).as_ptr(), FILE_ATTR_NORMAL);
    }
    std::fs::remove_file(&ini).unwrap();
    std::fs::remove_dir(&dir).unwrap();
}

#[test]
fn set_note_invalid_dir_errors() {
    let e = set_folder_note("Z:\\__fr_no_such_dir_987654__", "x").unwrap_err();
    assert!(e.contains("文件夹不存在") || e.contains("不是目录"));
}

#[test]
fn version_parse_and_compare() {
    assert_eq!(parse_version("1.3"), Some((1, 3, 0)));
    assert_eq!(parse_version("v1.4.2"), Some((1, 4, 2)));
    assert_eq!(parse_version(" 2.0 "), Some((2, 0, 0)));
    assert_eq!(parse_version("abc"), None);
    assert!(version_newer("1.4", "1.3"));
    assert!(version_newer("v1.3.1", "1.3"));
    assert!(!version_newer("1.3", "1.3"));
    assert!(!version_newer("1.2", "1.3"));
    assert_eq!(parse_version_file("# comment\r\n\r\nv1.5\r\nanything"), Some("v1.5".to_string()));
    assert_eq!(parse_version_file("# nothing\n"), None);
}

#[test]
fn hover_path_helpers() {
    assert_eq!(url_to_path("file:///C:/Users/a%20b/x").as_deref(), Some(r"C:\Users\a b\x"));
    assert_eq!(url_to_path("file:///D:/").as_deref(), Some(r"D:\"));
    assert_eq!(url_to_path("http://x"), None);
    assert_eq!(strip_pin_label("下载 (已固定)"), "下载");
    assert_eq!(strip_pin_label("GAME (pinned)"), "GAME");
    assert_eq!(strip_pin_label("本地磁盘 (D:)"), "本地磁盘 (D:)");
    assert_eq!(drive_root_of("本地磁盘 (D:)").as_deref(), Some(r"D:\"));
    assert_eq!(drive_root_of("C:").as_deref(), Some(r"C:\"));
    assert_eq!(drive_root_of("文档"), None);
    let mut cache = HoverCache {
        known: HashMap::new(), known_t: None, quick: HashMap::new(), quick_t: None,
        win_cache: HashMap::new(), note_cache: HashMap::new(), shell: null_mut(),
    };
    let p = resolve_tree(&["此电脑".to_string(), "本地磁盘 (C:)".to_string(), "Windows".to_string()], &mut cache);
    assert_eq!(p.as_deref(), Some(r"C:\Windows"));
    assert_eq!(resolve_tree(&["此电脑".to_string(), "不存在的项XYZ".to_string()], &mut cache), None);
}

#[test]
fn folder_title_name_uses_last_segment() {
    assert_eq!(folder_title_name("D:\\a\\源码\\"), "源码");
    assert_eq!(folder_title_name("D:\\a\\源码"), "源码");
    assert_eq!(folder_title_name("备注测试"), "备注测试");
}

#[test]
fn shortcut_parts_ordered_keycaps() {
    let k = ScKey { ctrl: true, alt: false, shift: true, vk: 75 };
    assert_eq!(shortcut_parts(&k), vec!["Ctrl".to_string(), "Shift".to_string(), "K".to_string()]);
    // 录制中只按下修饰键时（vk=0），只返回修饰键帽供实时高亮
    let mods = ScKey { ctrl: true, alt: true, shift: false, vk: 0 };
    assert_eq!(shortcut_parts(&mods), vec!["Ctrl".to_string(), "Alt".to_string()]);
}

#[test]
fn shortcut_rules_recording_guard() {
    assert!(shortcut_valid(&ScKey { ctrl: false, alt: false, shift: false, vk: 27 }));
    assert!(!shortcut_valid(&ScKey { ctrl: false, alt: false, shift: false, vk: 0x4B })); // 裸 K 拒绝
    assert!(shortcut_valid(&ScKey { ctrl: true, alt: false, shift: false, vk: 0x4B })); // Ctrl+K 允许
    assert!(!shortcut_valid(&ScKey { ctrl: true, alt: false, shift: false, vk: 0x11 })); // 仅修饰键无效
}

#[test]
fn fmt_epoch_utc8_and_lerp_color() {
    assert_eq!(fmt_epoch_utc8(1704067200), "2024-01-01 08:00");
    assert_eq!(fmt_epoch_utc8(0), "1970-01-01 08:00");
    assert_eq!(lerp_color(0x00112233, 0x00AABBCC, 0.0), 0x00112233);
    assert_eq!(lerp_color(0x00112233, 0x00AABBCC, 1.0), 0x00AABBCC);
}

#[test]
fn palette_light_and_dark_values() {
    let prev_dark = is_dark_mode();
    let prev_perm = THEME_PERMILLE.load(std::sync::atomic::Ordering::Relaxed);
    THEME_PERMILLE.store(1000, std::sync::atomic::Ordering::Relaxed);
    DARK_MODE.store(false, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(C_BG(), cref(0xF7F7F4));
    assert_eq!(C_SURFACE(), cref(0xFFFFFF));
    assert_eq!(C_ACCENT(), cref(0x5E6AD2));
    DARK_MODE.store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(C_BG(), cref(0x17171A));
    assert_eq!(C_SURFACE(), cref(0x202024));
    assert_eq!(C_TEXT(), cref(0xE6E6E2));
    DARK_MODE.store(prev_dark, std::sync::atomic::Ordering::Relaxed);
    THEME_PERMILLE.store(prev_perm, std::sync::atomic::Ordering::Relaxed);
}

#[test]
fn spring_real_dt_substeps_frame_rate_independent() {
    let integrate = |deltas: &[f32]| -> f32 {
        let (mut p, mut v) = (0.0f32, 0.0f32);
        for &dt_ms in deltas {
            let dt = dt_ms / 1000.0;
            let n = ((dt_ms / 5.0).ceil() as usize).max(1);
            let h = dt / n as f32;
            for _ in 0..n {
                v += ((1.0 - p) * 484.0 - v * 24.2) * h;
                p += v * h;
            }
        }
        p
    };
    let uniform = integrate(&[16.0; 25]); // 400ms 均匀 60fps
    let mut irregular: Vec<f32> = Vec::new();
    let pat = [7.0f32, 29.0, 11.0, 24.0, 5.0, 19.0, 33.0];
    while irregular.iter().sum::<f32>() < 400.0 - 33.0 {
        for &x in &pat { irregular.push(x); }
    }
    irregular.push(400.0 - irregular.iter().sum::<f32>());
    let jittered = integrate(&irregular);
    assert!((uniform - 1.0).abs() < 0.03, "uniform settled={}", uniform);
    assert!((uniform - jittered).abs() < 0.01, "frame-rate independent: uniform={} jittered={}", uniform, jittered);
}

#[test]
fn tags_rules_and_limits() {
    let t = extract_tags("方案 #设计 #重要 #设计 #123 # https://example.com/#anchor C#语言 #标签-1");
    assert_eq!(t, vec!["设计".to_string(), "重要".to_string(), "标签-1".to_string()]);
    // 中文紧贴 # 视为标签，纯数字编号不算标签
    assert_eq!(extract_tags("备注#收藏 #001"), vec!["收藏".to_string()]);
    // 最多 12 个、单标签最长 20 字
    let many = (1..=20).map(|i| format!("#tag{}", i)).collect::<Vec<_>>().join(" ");
    assert_eq!(extract_tags(&many).len(), 12);
    let long = format!("#{}", "字".repeat(30));
    assert_eq!(extract_tags(&long)[0].chars().count(), 20);
}

#[test]
fn tag_color_stable_and_in_palette() {
    for name in ["项目", "素材", "work", "Urgent", "会议"] {
        let idx = tag_color_idx(name);
        assert!(idx < 8);
        assert_eq!(idx, tag_color_idx(&name.to_uppercase()));
        let (lbg, lfg) = tag_color_for(name, false);
        let (dbg, dfg) = tag_color_for(name, true);
        assert_ne!(lbg, 0); assert_ne!(dbg, 0);
        assert_ne!(lfg, lbg); assert_ne!(dfg, dbg);
        assert!(TAG_PALETTE.contains(&(lbg, lfg, dbg, dfg)));
    }
}

#[test]
fn links_extract_quotes_and_punctuation() {
    let ls = extract_links("关联 @D:\\Games\\MyFolder，还有 @\"C:\\Program Files\\Test App\\sub\" 以及 user@mail.com 和 @D:\\Dir\\");
    assert!(ls.iter().any(|p| p == "D:\\Games\\MyFolder"), "links: {:?}", ls);
    assert!(ls.iter().any(|p| p.starts_with("C:\\Program Files\\Test App\\sub")), "links: {:?}", ls);
    assert_eq!(ls.len(), 3, "email 与非盘符不应误识别：{:?}", ls);
}

#[test]
fn note_paths_and_env_norm() {
    assert!(note_paths_match("D:/Games/Test/", "d:\\games\\test"));
    assert!(note_norm_path("\"D:\\A\\B\"").starts_with("D:\\A\\B"));
    let sys = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let ex = note_expand_env("%SystemRoot%\\Fonts");
    assert!(ex.eq_ignore_ascii_case(&format!("{}\\Fonts", sys)), "expand env failed: {}", ex);
}

#[test]
fn stale_threshold_boundaries() {
    assert!(!is_stale_counts(20, 27)); // 差 7 不提醒
    assert!(is_stale_counts(20, 28));  // 差 8 且 >= 3 成变化
    assert!(!is_stale_counts(4, 11));  // 基数很小且差 7
    assert!(is_stale_counts(4, 12));   // 小基数按 max(12) 门槛
    assert!(!is_stale_counts(50, 56)); // 差 6
    assert!(is_stale_counts(50, 68));  // 差 18，18*3=54 >= 50
}

#[test]
fn bytes_compact_format() {
    assert_eq!(format_bytes_compact(512), "512 B");
    assert!(format_bytes_compact(2 * 1024).ends_with("KB"));
    assert!(format_bytes_compact(3 * 1024 * 1024).contains("MB"));
    assert!(format_bytes_compact(2 * 1024 * 1024 * 1024).contains("GB"));
}

#[test]
fn undo_log_binary_roundtrip_and_garbage() {
    let list = vec![
        UndoEntry { ts: 1700000001, batch: 7, src: SRC_MANUAL, dir: "D:\\中文目录".into(), old_note: "旧备注".into(), new_note: "新 #标签 备注".into() },
        UndoEntry { ts: 1700000002, batch: 8, src: SRC_MCP, dir: "E:\\Other".into(), old_note: "".into(), new_note: "被清空前的备注".into() },
    ];
    let bin = encode_undo_log(&list);
    let dec = decode_undo_log(&bin);
    assert_eq!(dec, list);
    assert!(decode_undo_log(b"BADMAGIC__GARBAGE_BYTES").is_empty());
    assert!(decode_undo_log(&[]).is_empty());
}

#[test]
fn history_versions_and_recent_frequent() {
    let entries = vec![
        UndoEntry { ts: 100, batch: 1, src: SRC_MANUAL, dir: "D:\\A".into(), old_note: "v1".into(), new_note: "v2".into() },
        UndoEntry { ts: 200, batch: 2, src: SRC_MANUAL, dir: "D:\\A".into(), old_note: "v2".into(), new_note: "v3".into() },
        UndoEntry { ts: 300, batch: 3, src: SRC_MCP, dir: "D:\\B".into(), old_note: "keep".into(), new_note: "keep2".into() },
        UndoEntry { ts: 400, batch: 4, src: SRC_MCP, dir: "D:\\C".into(), old_note: "v1".into(), new_note: "v4".into() },
    ];
    let hv = note_history_versions(&entries, "D:\\A", 5);
    assert!(hv.iter().any(|s| s == "v1"), "history should contain prior version v1: {:?}", hv);
    let freq = recent_frequent_notes(&entries, 10);
    assert!(freq.iter().any(|(s, c)| s == "keep2" && *c >= 1));
}

#[test]
fn filter_and_backlinks_pure() {
    let items = vec![
        NoteItem { path: "D:\\A".into(), note: "项目进度 #项目 @D:\\B".into() },
        NoteItem { path: "D:\\B".into(), note: "设计稿 #设计".into() },
        NoteItem { path: "D:\\C".into(), note: "项目复盘 #项目".into() },
    ];
    assert_eq!(filter_note_items(&items, "项目", "", 10).len(), 2);
    assert_eq!(filter_note_items(&items, "项目", "设计", 10).len(), 0);
    assert_eq!(filter_note_items(&items, "", "#设计", 10).len(), 1);
    assert_eq!(filter_note_items(&items, "a", "", 1).len(), 1); // limit 生效
    let bl = note_backlinks_for("D:\\B", &items);
    assert_eq!(bl, vec!["D:\\A".to_string()]);
}

#[test]
fn index_stats_summary_pure() {
    let items = vec![
        NoteItem { path: "D:\\1".into(), note: "#A #B".into() },
        NoteItem { path: "D:\\2".into(), note: "#a".into() },
    ];
    let (total, tag_freq, tag_distinct, tops, _max) = index_stats_summary(&items);
    assert_eq!(total, 2);
    assert_eq!(tag_freq, 3);
    assert_eq!(tag_distinct, 2);
    assert_eq!(tops[0].1, 2); // 合并大小写后 #a 出现 2 次排第一
}

#[test]
fn modcfg_order_move_hidden_pure() {
    let defs = ["a", "b", "c"];
    let o = ordered_keys_from(&defs, "c,a,unknown,a");
    assert_eq!(o, vec!["c".to_string(), "a".to_string(), "b".to_string()]); // 未知丢弃、重复去重、缺失补后
    let m = move_key_in_group(&o, "c", 1);
    assert_eq!(m, vec!["a".to_string(), "c".to_string(), "b".to_string()]);
    let edge = move_key_in_group(&o, "c", -99);
    assert_eq!(edge[0], "c");
    let h = hidden_list_with("x,y", "x", true);
    assert_eq!(h.len(), 2); // 幂等
    let h2 = hidden_list_with(&format_csv_keys(&h), "x", false);
    assert_eq!(h2, vec!["y".to_string()]);
}

#[test]
fn card_cfg_clamp_ranges() {
    let c = card_cfg_clamped(5, 9999, 1, 99);
    assert_eq!(c.font_px, 11);
    assert_eq!(c.max_w, 680);
    assert_eq!(c.max_lines, 3);
    assert_eq!(c.theme, 0);
    let c2 = card_cfg_clamped(16, 420, 8, 2);
    assert_eq!((c2.font_px, c2.max_w, c2.max_lines, c2.theme), (16, 420, 8, 2));
}

#[test]
fn pins_bin_roundtrip_and_corrupt() {
    let v = vec![("D:\\中文路径\\A".to_string(), 120, -40, 380, 260), ("E:\\B".to_string(), 50, 60, 300, 200)];
    let bin = encode_pins_bin(&v);
    assert_eq!(decode_pins_bin(&bin), v);
    assert!(decode_pins_bin(b"NOPE0123456789").is_empty());
    assert!(decode_pins_bin(&bin[..3]).is_empty());
}

#[test]
fn json_backup_roundtrip_unicode_quotes() {
    let recs = vec![
        NoteRecord { path: "D:\\目录A".into(), note: "带\"引号\"与\\反斜杠 #标签".into() },
        NoteRecord { path: "D:\\B".into(), note: "".into() },
    ];
    let s = format_notes_json(&recs);
    let p = parse_notes_json(&s).expect("json parse ok");
    assert_eq!(p.len(), 1); // 空备注导入时跳过或保留？按解析器规则验证非空保留
    assert_eq!(p[0].path, recs[0].path);
    assert_eq!(p[0].note, recs[0].note);
    let (any_p, kind) = parse_backup_any(s.as_bytes()).expect("auto detect json");
    assert_eq!(kind, "JSON");
    assert_eq!(any_p[0].note, recs[0].note);
}

#[test]
fn csv_backup_roundtrip_commas_quotes_bom() {
    let recs = vec![
        NoteRecord { path: "D:\\A,1".into(), note: "备注含,逗号和\"引号\"".into() },
    ];
    let s = format_notes_csv(&recs);
    let bytes = [b"\xEF\xBB\xBF".as_slice(), s.as_bytes()].concat();
    let (p, kind) = parse_backup_any(&bytes).expect("csv parse");
    assert_eq!(kind, "CSV");
    assert_eq!(p, recs);
}

#[test]
fn md_backup_roundtrip_pipes_backslashes() {
    let recs = vec![NoteRecord { path: "D:\\A\\B".into(), note: "含|竖线与\\路径 #tag".into() }];
    let s = format_notes_md(&recs);
    let p = parse_notes_md(&s).expect("md parse");
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].note, recs[0].note);
}

#[test]
fn ini_nobom_utf16le_and_duplicate_infotip_dedup() {
    // 无 BOM UTF-16LE
    let raw: Vec<u16> = "[.ShellClassInfo]\r\nInfoTip=无BOM备注\r\n".encode_utf16().collect();
    let mut bytes: Vec<u8> = Vec::new();
    for u in &raw { bytes.extend_from_slice(&u.to_le_bytes()); }
    let dec = decode_ini_bytes(&bytes);
    assert_eq!(parse_note(&dec), "无BOM备注");

    // 同节多个 InfoTip 合并为一个并插回首次出现位置
    let multi = "[.ShellClassInfo]\r\nConfirmFileOp=0\r\nInfoTip=旧一\r\nIconResource=foo.dll,0\r\nInfoTip=旧二\r\n[ExtShellFolderViews]\r\nDefault={A}\r\n";
    let out = update_infotip(multi, Some("新备注")).unwrap();
    let ls: Vec<&str> = out.lines().collect();
    assert_eq!(ls.iter().filter(|l| l.starts_with("InfoTip=")).count(), 1);
    assert_eq!(ls[2], "InfoTip=新备注");
    assert!(ls.iter().any(|l| *l == "IconResource=foo.dll,0"));
    assert!(ls.iter().any(|l| *l == "[ExtShellFolderViews]"));
}

#[test]
fn temp_folder_note_roundtrip_isolated() {
    let base = std::env::temp_dir().join(format!("FR_UnitTest_{}_{}", std::process::id(), epoch_secs_now()));
    std::fs::create_dir_all(&base).unwrap();
    let dir_s = base.to_string_lossy().to_string();
    // 模拟外部遗留无 BOM UTF-16LE desktop.ini 与其它节键
    let raw: Vec<u16> = "[.ShellClassInfo]\r\nInfoTip=旧备注\r\nInfoTip=重复键\r\nIconResource=imageres.dll,3\r\n".encode_utf16().collect();
    let mut bytes: Vec<u8> = Vec::new();
    for u in &raw { bytes.extend_from_slice(&u.to_le_bytes()); }
    std::fs::write(ini_path(&dir_s), &bytes).unwrap();

    assert_eq!(get_folder_note(&dir_s), "旧备注");
    set_folder_note(&dir_s, "新备注 #测试").expect("write note");
    assert_eq!(get_folder_note(&dir_s), "新备注 #测试");
    let rb = std::fs::read(ini_path(&dir_s)).unwrap();
    assert_eq!(&rb[..2], &[0xFF, 0xFE]);
    let content = decode_ini_bytes(&rb);
    assert!(content.contains("IconResource=imageres.dll,3"));
    assert_eq!(content.matches("InfoTip=").count(), 1);

    set_folder_note(&dir_s, "").expect("clear note");
    assert_eq!(get_folder_note(&dir_s), "");
    // 清理临时目录前恢复属性避免只读占用
    unsafe {
        let w = wide(&dir_s);
        SetFileAttributesW(w.as_ptr(), 0x80);
        let wini = wide(&ini_path(&dir_s));
        SetFileAttributesW(wini.as_ptr(), 0x80);
    }
    let _ = std::fs::remove_dir_all(&base);
    assert!(!base.exists());
}

#[test]
fn resize_border_hit_all_zones() {
    let (w, h, b, c) = (420, 272, 9, 13);
    assert_eq!(resize_border_hit(0, 0, w, h, b, c), HTTOPLEFT);
    assert_eq!(resize_border_hit(8, 8, w, h, b, c), HTTOPLEFT);
    assert_eq!(resize_border_hit(w - 5, 4, w, h, b, c), HTTOPRIGHT);
    assert_eq!(resize_border_hit(3, h - 3, w, h, b, c), HTBOTTOMLEFT);
    assert_eq!(resize_border_hit(w - 1, h - 1, w, h, b, c), HTBOTTOMRIGHT);
    assert_eq!(resize_border_hit(2, h / 2, w, h, b, c), HTLEFT);
    assert_eq!(resize_border_hit(w - 2, h / 2, w, h, b, c), HTRIGHT);
    assert_eq!(resize_border_hit(w / 2, 2, w, h, b, c), HTTOP);
    assert_eq!(resize_border_hit(w / 2, h - 2, w, h, b, c), HTBOTTOM);
    assert_eq!(resize_border_hit(w / 2, h / 2, w, h, b, c), HTCLIENT);
    assert_eq!(resize_border_hit(-1, 10, w, h, b, c), -1);
    assert_eq!(resize_border_hit(10, h, w, h, b, c), -1);
}

#[test]
fn compact_editor_sizes_and_caption_band() {
    // 默认紧凑尺寸小于旧版 460×360，最小尺寸保证辅助行与输入框底条不重叠
    assert!(WIN_EDITOR_W < 460.0 && WIN_EDITOR_H < 360.0);
    assert!(ED_MIN_W >= 360.0 && ED_MIN_H >= 230.0 && ED_MIN_W <= WIN_EDITOR_W && ED_MIN_H <= WIN_EDITOR_H);
    // 编辑窗标题拖动带高度不超过路径复制按钮顶部（y=32），避免点「复制」变成拖窗口
    assert!(DRAG_H_EDITOR <= 32.0);
}

#[test]
fn streaming_tags_and_contains_ci_match_legacy_exactly() {
    let fixed = [
        "方案 #设计 #重要 #设计 #123 # https://example.com/#anchor C#语言 #标签-1",
        "备注#收藏 #001",
        "##双井 ## 井号 #a#b #中文标签 #   #123456 #壹2345",
        "#这是一个非常非常非常非常非常非常非常非常非常非常非常长的标签名字超过二十字限制",
        "foo#bar #ok \\#esc /#path ，#逗号后 。#句号后 @#at (#括号 #) 后",
        "#UPPER #upper #Upper #Rust #rust",
        "",
    ];
    for s in fixed {
        assert_eq!(extract_tags(s), bench::legacy_extract_tags(s), "fixed case failed: {}", s);
    }
    // 3,000 组确定性伪随机组合（LCG，不引第三方 crate）
    let alphabet = ['#', 'a', 'A', '中', '文', '1', '2', '_', '-', ' ', '，', '。', '/', '\\', '(', ')', '!', 'é', 'İ'];
    let mut seed: u64 = 0x9E3779B97F4A7C15;
    for _ in 0..3000 {
        let mut s = String::new();
        let len = (seed % 48) as usize;
        for _ in 0..len {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            s.push(alphabet[(seed >> 32) as usize % alphabet.len()]);
        }
        assert_eq!(extract_tags(&s), bench::legacy_extract_tags(&s), "random case failed: {:?}", s);
        // 大小写无关子串搜索等价性
        let q = s.chars().take(4).collect::<String>().to_lowercase();
        let qc: Vec<char> = q.chars().collect();
        assert_eq!(contains_ci(&s, &q, &qc), s.to_lowercase().contains(&q), "contains_ci failed: s={:?} q={:?}", s, q);
    }
    let items = bench::make_bench_dataset(600);
    for q in ["rust", "RUST", "设计", "项目_0012", "example.com", "sec", "sEc", "2026", "", "不在备注里的词xyz"] {
        assert_eq!(filter_note_items(&items, q, "", 100), bench::legacy_filter_note_items(&items, q, "", 100), "filter mismatch q={}", q);
        assert_eq!(filter_note_items(&items, q, "设计", 100), bench::legacy_filter_note_items(&items, q, "设计", 100));
        assert_eq!(filter_note_items(&items, q, "#标签-1", 100), bench::legacy_filter_note_items(&items, q, "#标签-1", 100));
    }
}

#[test]
fn hidden_mask_from_csv_matches_catalog_lookup() {
    let csv = format!("{}, {}, st_plugins", MOD_CATALOG[0].key, MOD_CATALOG[5].key);
    let mask = hidden_mask_from_csv(&csv);
    for (i, m) in MOD_CATALOG.iter().enumerate() {
        let expected = parse_csv_keys(&csv).iter().any(|k| k == m.key);
        assert_eq!((mask & (1u32 << i)) != 0, expected);
    }
}

#[test]
fn filter_index_arc_matches_pure_filter() {
    let items = std::sync::Arc::new(bench::make_bench_dataset(5000));
    for (q, tg) in [("rust", ""), ("设计", "设计"), ("2026", ""), ("方案", "归档"), ("", "标签-2"), ("XYZ不在", "")] {
        assert_eq!(filter_index_arc(&items, q, tg, 600), filter_note_items(&items, q, tg, 600), "arc filter mismatch {} {}", q, tg);
    }
}