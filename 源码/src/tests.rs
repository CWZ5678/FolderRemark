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
