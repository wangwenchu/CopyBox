pub const APP_VERSION: &str = "4.1.0";

pub mod bat_scripts;
pub mod card_meta;
pub mod database;
pub mod i18n;
pub mod lan_crypto;
pub mod lan_sync;
pub mod macros;
pub mod models;
pub mod profile_backup;
pub mod qrcode;
pub mod sensitive;
pub mod settings;
pub mod theme;

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::fs;
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::path::Path;
    use std::sync::Arc;

    use super::*;
    use crate::database::DatabaseService;
    use crate::models::{
        AppSettings, ClipboardItem, ACTION_MODULE_QUICK_APPS, ACTION_MODULE_QUICK_DIR,
    };
    use crate::settings::SettingsManager;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "copybox_core_test_{tag}_{}",
            uuid::Uuid::new_v4().simple()
        ));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn test_template_macros_and_inputs() {
        let tpl = "将 {{input:语言}} 重写为 {{input:风格=优雅}} 版本: {{clipboard}} ({{year}})";
        assert!(macros::contains_macro(tpl));
        let prompts = macros::extract_input_prompts(tpl);
        assert_eq!(prompts.len(), 2);
        assert_eq!(prompts[0].key, "语言");
        assert_eq!(prompts[1].key, "风格");
        assert_eq!(prompts[1].default_value, "优雅");

        let mut map = HashMap::new();
        map.insert("语言".to_string(), "Rust".to_string());
        let expanded = macros::expand_macros(tpl, Some("fn main() {}"), Some(&map), "zh-CN");
        assert!(expanded.starts_with("将 Rust 重写为 优雅 版本: fn main() {} (20"));

        // Self-reference guard
        let self_ref = "prefix {{clipboard}}";
        let out = macros::expand_macros(self_ref, Some(self_ref), None, "zh-CN");
        assert_eq!(out, "prefix ");
    }

    #[test]
    fn test_sensitive_data_all_6_categories() {
        let key_res = sensitive::inspect_and_mask("sk-proj1234567890abcdef");
        assert!(key_res.is_sensitive);
        assert_eq!(key_res.badge_key, "MaskTagApiKey");
        assert!(key_res.masked_text.contains("••••••••"));

        let pwd_res = sensitive::inspect_and_mask("password=MySecret1234");
        assert!(pwd_res.is_sensitive);
        assert_eq!(pwd_res.badge_key, "MaskTagPassword");

        let id_res = sensitive::inspect_and_mask("身份证 11010119900101123X");
        assert!(id_res.is_sensitive);
        assert_eq!(id_res.badge_key, "MaskTagIdCard");
        assert!(id_res.masked_text.contains("110101••••••••123X"));

        let bank_res = sensitive::inspect_and_mask("6222 0210 0112 3456 789");
        assert!(bank_res.is_sensitive);
        assert_eq!(bank_res.badge_key, "MaskTagBankCard");

        let phone_res = sensitive::inspect_and_mask("联系 13812345678 即可");
        assert!(phone_res.is_sensitive);
        assert_eq!(phone_res.badge_key, "MaskTagPhone");
        assert!(phone_res.masked_text.contains("138••••5678"));
    }

    #[test]
    fn test_card_meta_and_code_tokens() {
        assert_eq!(
            card_meta::parse_color_swatch("#3B82F6"),
            Some(theme::Rgba::new(0x3B, 0x82, 0xF6, 255))
        );
        assert_eq!(
            card_meta::parse_color_swatch("rgba(16, 185, 129, 0.5)"),
            Some(theme::Rgba::new(16, 185, 129, 128))
        );
        assert_eq!(
            card_meta::extract_single_line_url("https://github.com/1Than499/CopyBox"),
            Some("https://github.com/1Than499/CopyBox".to_string())
        );
        let raw_json = r#"{"app":"CopyBox","ver":"4.0.0"}"#;
        assert!(card_meta::is_valid_json_container(raw_json));
        assert!(card_meta::try_format_json(raw_json).unwrap().contains('\n'));
        assert_eq!(
            card_meta::normalize_plain_text("  hello  \r\n\r\n\r\n  world \t \r\n"),
            "hello\n\n  world"
        );
        let toks = card_meta::tokenize_code_preview(raw_json);
        assert!(toks.iter().any(|t| t.kind == card_meta::CodeTokenKind::Key));
    }

    #[test]
    fn test_theme_opacity_normalization_and_alphas() {
        assert!((theme::normalize_window_opacity(0.0) - 1.0).abs() < 1e-9);
        assert!((theme::normalize_window_opacity(1.0) - 1.0).abs() < 1e-9);
        assert!((theme::normalize_window_opacity(0.05) - 0.15).abs() < 1e-9);
        let a = theme::compute_alphas("Default", 1.0);
        assert_eq!(a.canvas_alpha, 255);
        let a_mica = theme::compute_alphas("Mica", 1.0);
        assert_eq!(a_mica.canvas_alpha, 230);
    }

    #[test]
    fn test_database_dedup_prune_backup_and_v39_compat() {
        let dir = temp_dir("db");
        let db = DatabaseService::open(&dir).expect("open db");

        // Custom tag + protected item + ordinary items
        assert!(db.add_custom_tag("常用", "#").unwrap());
        let mut pinned = ClipboardItem {
            item_type: "Text".to_string(),
            content: "Pinned secret snippet".to_string(),
            summary: "Pinned".to_string(),
            is_pinned: true,
            sha256: lan_crypto::sha256_hex(b"Pinned secret snippet"),
            ..Default::default()
        };
        db.insert_item(&mut pinned).unwrap();

        let mut tagged = ClipboardItem {
            item_type: "Text".to_string(),
            content: "Hi {{input:Name}}!".to_string(),
            summary: "Template".to_string(),
            custom_tag: "常用".to_string(),
            sha256: lan_crypto::sha256_hex(b"Hi {{input:Name}}!"),
            ..Default::default()
        };
        db.insert_item(&mut tagged).unwrap();

        for i in 0..5 {
            let text = format!("ordinary item {i}");
            let mut it = ClipboardItem {
                item_type: "Text".to_string(),
                content: text.clone(),
                summary: text.clone(),
                sha256: lan_crypto::sha256_hex(text.as_bytes()),
                ..Default::default()
            };
            db.insert_item(&mut it).unwrap();
        }

        // Duplicate promotion keeps CustomTag
        let promoted = db
            .promote_duplicate_by_hash(&tagged.sha256, "VS Code", "Code.exe")
            .unwrap()
            .expect("promoted");
        assert_eq!(promoted.custom_tag, "常用");
        assert_eq!(promoted.source_app, "VS Code");

        // Prune keeping only 2 non-protected items; pinned & tagged MUST survive!
        let pruned = db.prune_old_items_and_orphan_images(2).unwrap();
        assert!(pruned >= 3);
        let remaining = db.get_recent_items("", "all", 100).unwrap();
        assert!(remaining.iter().any(|x| x.is_pinned));
        assert!(remaining.iter().any(|x| x.custom_tag == "常用"));

        // Backup export & merge import into fresh dir
        let mgr = SettingsManager::load_with_root(dir.clone());
        let pkg_path = dir.join("export.copybox.json");
        let (tc, sc, _) = profile_backup::export_package(&pkg_path, &mgr, &db).unwrap();
        assert_eq!(tc, 1);
        assert!(sc >= 2);

        let dir2 = temp_dir("db_import");
        let db2 = DatabaseService::open(&dir2).unwrap();
        let mut mgr2 = SettingsManager::load_with_root(dir2.clone());
        let (itc, isc, _) = profile_backup::import_package(&pkg_path, &mut mgr2, &db2).unwrap();
        assert_eq!(itc, 1);
        assert!(isc >= 2);

        // Real v3.9.0 settings.json & clipboard.db compatibility check (if present on machine)
        let real_settings = Path::new(r"D:\bank\publish\settings.json");
        if real_settings.exists() {
            let compat_dir = temp_dir("v39_compat");
            fs::copy(real_settings, compat_dir.join("settings.json")).unwrap();
            let real_db = Path::new(r"D:\bank\publish\clipboard.db");
            if real_db.exists() {
                fs::copy(real_db, compat_dir.join("clipboard.db")).unwrap();
            }
            let compat_mgr = SettingsManager::load_with_root(compat_dir.clone());
            assert!(compat_mgr.settings.window_opacity >= 0.15);
            let compat_db = DatabaseService::open(&compat_dir).unwrap();
            let items = compat_db.get_recent_items("", "all", 50).unwrap();
            assert!(!items.is_empty());
            let _ = fs::remove_dir_all(&compat_dir);
        }

        // Clear-all must remove protected pinned/tagged items too.
        db.clear_everything().unwrap();
        assert!(db.get_recent_items("", "all", 100).unwrap().is_empty());

        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&dir2);
    }

    #[test]
    fn test_common_text_editor_roundtrip() {
        let item = models::CommonTextItem::from_editor_text("#周报模板\n第一行\n第二行");
        assert_eq!(item.title, "周报模板");
        assert_eq!(item.body, "第一行\n第二行");
        assert_eq!(item.copy_text(), "第一行\n第二行");
        assert_eq!(item.editor_text(), "#周报模板\n第一行\n第二行");
    }

    #[test]
    fn test_retention_prune_expired_items() {
        assert_eq!(models::normalize_max_save_days(0), 1);
        assert_eq!(models::normalize_max_save_days(99_999), 3650);

        let dir = temp_dir("retention");
        let db = DatabaseService::open(&dir).unwrap();
        let old = (chrono::Local::now() - chrono::Duration::days(10)).to_rfc3339();

        let mut expired = ClipboardItem {
            item_type: "Text".to_string(),
            content: "expired ordinary".to_string(),
            summary: "old".to_string(),
            created_at: old.clone(),
            ..Default::default()
        };
        db.insert_item(&mut expired).unwrap();

        let mut pinned = ClipboardItem {
            item_type: "Text".to_string(),
            content: "expired pinned".to_string(),
            summary: "old pinned".to_string(),
            created_at: old,
            is_pinned: true,
            ..Default::default()
        };
        db.insert_item(&mut pinned).unwrap();

        let mut fresh = ClipboardItem {
            item_type: "Text".to_string(),
            content: "fresh ordinary".to_string(),
            summary: "fresh".to_string(),
            ..Default::default()
        };
        db.insert_item(&mut fresh).unwrap();

        let deleted = db.prune_expired(7).unwrap();
        assert!(deleted >= 1);

        let items = db.get_recent_items("", "all", 100).unwrap();
        assert!(items.iter().any(|x| x.content == "expired pinned" && x.is_pinned));
        assert!(items.iter().any(|x| x.content == "fresh ordinary"));
        assert!(!items.iter().any(|x| x.content == "expired ordinary"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_qrcode_and_lan_crypto_and_http_server() {
        let qr = qrcode::encode_to_matrix("http://192.168.1.10:28560/?t=abcd1234");
        assert!(qr.size >= 25);
        // Top-left finder pattern center (3,3) must be dark
        assert!(qr.get(3, 3));
        assert!(qr.get(0, 0));

        // AES-256-GCM wire format roundtrip
        let pkt = lan_crypto::encrypt_peer_packet("hello LAN 同步", "1234", "nodeA");
        assert_eq!(&pkt[0..4], b"CBV3");
        let (sender, plain) = lan_crypto::try_decrypt_peer_packet(&pkt, "1234").expect("decrypt");
        assert_eq!(sender, "nodeA");
        assert_eq!(plain, "hello LAN 同步");
        assert!(lan_crypto::try_decrypt_peer_packet(&pkt, "wrong").is_none());

        // Live HTTP server loopback test
        let dir = temp_dir("lan_http");
        let db = Arc::new(DatabaseService::open(&dir).unwrap());
        let cb = Arc::new(|_ev: lan_sync::LanEvent| {});
        let mut srv = lan_sync::LanSyncServer::start(
            db.clone(),
            "127.0.0.1".to_string(),
            28565,
            true,
            cb,
        )
        .expect("start lan server");

        // 1. Unauthorized -> 403
        let mut s1 = TcpStream::connect(("127.0.0.1", srv.active_port)).unwrap();
        s1.write_all(b"GET /api/items?t=bad HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut resp1 = String::new();
        s1.read_to_string(&mut resp1).unwrap();
        assert!(resp1.contains("403 Forbidden"));

        // 2. Authorized POST /api/text -> 200 + DB inserted
        let body = "来自手机的测试文本";
        let req2 = format!(
            "POST /api/text?t={} HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
            srv.session_token,
            body.len(),
            body
        );
        let mut s2 = TcpStream::connect(("127.0.0.1", srv.active_port)).unwrap();
        s2.write_all(req2.as_bytes()).unwrap();
        let mut resp2 = String::new();
        s2.read_to_string(&mut resp2).unwrap();
        assert!(resp2.contains("200 OK"));

        let items = db.get_recent_items("来自手机", "all", 10).unwrap();
        assert_eq!(items.len(), 1);

        srv.stop();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_search_ignores_image_summary_label() {
        let dir = temp_dir("db_search_summary");
        let db = DatabaseService::open(&dir).expect("open db");

        let mut text = ClipboardItem {
            item_type: "Text".to_string(),
            content: "明信片内容".to_string(),
            summary: "明信片内容".to_string(),
            sha256: lan_crypto::sha256_hex(b"text-pian"),
            ..Default::default()
        };
        db.insert_item(&mut text).unwrap();

        let mut image = ClipboardItem {
            item_type: "Image".to_string(),
            content: "images\\ge-summary-only.png".to_string(),
            summary: "[截图/图片] 1920 × 1080 px".to_string(),
            sha256: lan_crypto::sha256_hex(b"image-summary-only"),
            ..Default::default()
        };
        db.insert_item(&mut image).unwrap();

        let mut ocr_image = ClipboardItem {
            item_type: "Image".to_string(),
            content: "images\\ocr-hit.png".to_string(),
            summary: "[截图/图片] 800 × 600 px".to_string(),
            ocr_text: "照片里有字".to_string(),
            sha256: lan_crypto::sha256_hex(b"image-ocr-hit"),
            ..Default::default()
        };
        db.insert_item(&mut ocr_image).unwrap();

        let mut edge_text = ClipboardItem {
            item_type: "Text".to_string(),
            content: "AFFiNE".to_string(),
            summary: "AFFiNE".to_string(),
            source_app: "AFFiNE 页面 - Microsoft Edge".to_string(),
            custom_tag: "general".to_string(),
            sha256: lan_crypto::sha256_hex(b"edge-text-no-content-hit"),
            ..Default::default()
        };
        db.insert_item(&mut edge_text).unwrap();

        let found = db.get_recent_items("片", "all", 100).unwrap();
        assert!(found.iter().any(|x| x.sha256 == text.sha256));
        assert!(found.iter().any(|x| x.sha256 == ocr_image.sha256));
        assert!(!found.iter().any(|x| x.sha256 == image.sha256));

        // Query present only in image path, source app, tag, or summary prefix must not match.
        let ge = db.get_recent_items("ge", "all", 100).unwrap();
        assert!(
            !ge.iter().any(|x| x.sha256 == image.sha256),
            "image storage path must not match search keywords"
        );
        assert!(
            !ge.iter().any(|x| x.sha256 == edge_text.sha256),
            "source app title and custom tag must not match search keywords"
        );
        assert!(ge.is_empty(), "no clipboard content actually contains 'ge'");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_link_category_filters_single_line_urls_only() {
        let dir = temp_dir("db_link_category");
        let db = DatabaseService::open(&dir).expect("open db");

        let mut url = ClipboardItem {
            item_type: "Text".to_string(),
            content: "https://github.com/1Than499/CopyBox".to_string(),
            summary: "https://github.com/1Than499/CopyBox".to_string(),
            sha256: lan_crypto::sha256_hex(b"link-github"),
            ..Default::default()
        };
        db.insert_item(&mut url).unwrap();

        let mut url_with_spaces = ClipboardItem {
            item_type: "Text".to_string(),
            content: "  http://example.com  \r\n".to_string(),
            summary: "http://example.com".to_string(),
            sha256: lan_crypto::sha256_hex(b"link-spaces"),
            ..Default::default()
        };
        db.insert_item(&mut url_with_spaces).unwrap();

        let mut text_with_url = ClipboardItem {
            item_type: "Text".to_string(),
            content: "see https://example.com/docs for details".to_string(),
            summary: "see https://example.com/docs for details".to_string(),
            sha256: lan_crypto::sha256_hex(b"text-with-url"),
            ..Default::default()
        };
        db.insert_item(&mut text_with_url).unwrap();

        let mut plain = ClipboardItem {
            item_type: "Text".to_string(),
            content: "hello world".to_string(),
            summary: "hello world".to_string(),
            sha256: lan_crypto::sha256_hex(b"plain-text"),
            ..Default::default()
        };
        db.insert_item(&mut plain).unwrap();

        let mut image = ClipboardItem {
            item_type: "Image".to_string(),
            content: "images\\https-example.png".to_string(),
            summary: "[截图/图片]".to_string(),
            sha256: lan_crypto::sha256_hex(b"image-with-http"),
            ..Default::default()
        };
        db.insert_item(&mut image).unwrap();

        let links = db.get_recent_items("", "link", 100).unwrap();
        assert_eq!(links.len(), 2);
        assert!(links.iter().any(|x| x.sha256 == url.sha256));
        assert!(links.iter().any(|x| x.sha256 == url_with_spaces.sha256));
        assert!(!links.iter().any(|x| x.sha256 == text_with_url.sha256));
        assert!(!links.iter().any(|x| x.sha256 == plain.sha256));
        assert!(!links.iter().any(|x| x.sha256 == image.sha256));

        let combined = db.get_recent_items("example", "link", 100).unwrap();
        assert_eq!(combined.len(), 1);
        assert_eq!(combined[0].sha256, url_with_spaces.sha256);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_edge_wake_delay_setting_defaults() {
        assert_eq!(AppSettings::default().edge_wake_delay_ms, 300);
        let old: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(old.edge_wake_delay_ms, 300, "old settings must use default dwell");
        let custom: AppSettings = serde_json::from_str(r#"{"EdgeWakeDelayMs":1000}"#).unwrap();
        assert_eq!(custom.edge_wake_delay_ms, 1000);

        assert!(AppSettings::default().trim_whitespace_on_copy);
        assert!(!AppSettings::default().show_source_app_on_card);
        let legacy: AppSettings =
            serde_json::from_str(r#"{"TrimTrailingWhitespaceOnCopy":false}"#).unwrap();
        assert!(
            !legacy.trim_whitespace_on_copy,
            "old trailing-only setting must still be honored"
        );
    }

    #[test]
    fn test_quick_apps_defaults_and_custom_action_conversion() {
        let settings = AppSettings::default();
        assert_eq!(settings.quick_apps.len(), 3);
        assert_eq!(
            settings
                .normalized_action_module_order()
                .first()
                .map(String::as_str),
            Some(ACTION_MODULE_QUICK_APPS)
        );
        let legacy: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(legacy.quick_apps.len(), 3, "old settings must get default apps");

        let custom: AppSettings = serde_json::from_str(
            r#"{"QuickApps":[{"Name":"VS Code","Path":"C:\\Code.exe","Hotkey":"Ctrl+Alt+V"}]}"#,
        )
        .unwrap();
        assert_eq!(custom.quick_apps.len(), 1);
        assert_eq!(custom.quick_apps[0].name, "VS Code");
        let act = custom.quick_apps[0].as_custom_action();
        assert_eq!(act.command_or_path, r"C:\Code.exe");
        assert_eq!(act.hotkey, "Ctrl+Alt+V");
        assert!(act.activate_existing_instance);
    }

    #[test]
    fn test_quick_directory_setting_default() {
        let settings = AppSettings::default();
        assert!(settings.quick_directory.is_empty());
        assert!(settings.quick_directories.is_empty());
        assert!(settings.quick_directory_aliases.is_empty());
        assert!(!settings.custom_window_position);
        assert!(settings.bat_script_directory.is_empty());
        assert!(settings
            .normalized_action_module_order()
            .iter()
            .any(|m| m == ACTION_MODULE_QUICK_DIR));
        assert!(settings
            .normalized_action_module_order()
            .iter()
            .any(|m| m == crate::models::ACTION_MODULE_BAT_SCRIPTS));
    }

    #[test]
    fn test_scan_bat_scripts_filters_sorts_and_names() {
        let dir = temp_dir("bat_scripts");
        fs::write(dir.join("zeta.cmd"), "@echo off\r\n").unwrap();
        fs::write(dir.join("Alpha.BAT"), "@echo off\r\n").unwrap();
        fs::write(dir.join("middle.bat"), "@echo off\r\n").unwrap();
        fs::write(dir.join("notes.txt"), "not a script").unwrap();
        fs::create_dir_all(dir.join("folder.bat")).unwrap();

        let scripts = bat_scripts::scan_bat_scripts(&dir.to_string_lossy());
        let names: Vec<String> = scripts
            .iter()
            .map(|p| bat_scripts::bat_script_display_name(p))
            .collect();
        assert_eq!(names, vec!["Alpha.BAT", "middle.bat", "zeta.cmd"]);
        assert!(scripts.iter().all(|p| Path::new(p).is_file()));
        assert!(bat_scripts::scan_bat_scripts("").is_empty());
        assert!(bat_scripts::scan_bat_scripts("   ").is_empty());
        assert!(bat_scripts::scan_bat_scripts("Z:\\copybox_missing_dir_xyz").is_empty());
        assert_eq!(
            bat_scripts::bat_script_display_name(r"D:\Work\Scripts\deploy.bat"),
            "deploy.bat"
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
