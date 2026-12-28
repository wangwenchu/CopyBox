pub mod centered_view;
pub mod context_menu;
pub mod gfx;
pub mod icons;
pub mod pin_window;
pub mod preview_window;
pub mod sidebar_view;
pub mod state;
pub mod template_dialog;
pub mod text_input;
pub mod widgets;
pub mod window_host;

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use copybox_core::database::DatabaseService;
    use copybox_core::models::ClipboardItem;
    use copybox_core::settings::SettingsManager;
    use copybox_win::clipboard::ClipboardGuard;
    use copybox_win::media::MediaInfo;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};

    use crate::centered_view::render_centered;
    use crate::gfx::GfxContext;
    use crate::sidebar_view::render_sidebar;
    use crate::state::{ActiveOverlay, AppState, FocusedField, SidebarView, UiAction};
    use crate::text_input::TextFieldState;

    #[test]
    fn test_text_field_selection_undo_and_word_motion() {
        let mut f = TextFieldState::new("hello world");
        f.select_all();
        assert_eq!(f.selected_text().as_deref(), Some("hello world"));
        f.insert_str("hi");
        assert_eq!(f.text, "hi");
        f.undo();
        assert_eq!(f.text, "hello world");
        f.redo();
        assert_eq!(f.text, "hi");

        f.set_text("one two three");
        f.set_cursor(0);
        f.move_word_right(false);
        assert_eq!(f.cursor, 3);
        f.move_word_right(true);
        assert_eq!(f.selected_text().as_deref(), Some(" two"));
        f.cut_selection();
        assert_eq!(f.text, "one three");
    }

    #[test]
    fn render_all_views_offscreen_png() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        {
            let tmp_dir = std::env::temp_dir().join("copybox_v4_ui_test");
        let _ = std::fs::remove_dir_all(&tmp_dir);
        std::fs::create_dir_all(&tmp_dir).unwrap();

        let mut settings_mgr = SettingsManager::load_with_root(tmp_dir.clone());
        settings_mgr.settings.window_opacity = 1.0;
        let db = Arc::new(DatabaseService::open(&tmp_dir).unwrap());
        let _ = db.add_custom_tag("常用短语", "📌");
        let _ = db.add_custom_tag("开发", "💻");

        let mut i1 = ClipboardItem::default();
        i1.item_type = "Code".to_string();
        i1.content = "{\n  \"app\": \"CopyBox\",\n  \"version\": \"4.1.0\",\n  \"engine\": \"Rust + Direct2D\",\n  \"memory_mb\": 4.2\n}".to_string();
        i1.source_app = "VS Code".to_string();
        i1.is_pinned = true;
        i1.custom_tag = "开发".to_string();
        i1.sha256 = "code1".to_string();
        let _ = db.insert_item(&mut i1);

        let mut i2 = ClipboardItem::default();
        i2.item_type = "Text".to_string();
        i2.content = "#3B82F6".to_string();
        i2.source_app = "Figma".to_string();
        i2.sha256 = "color1".to_string();
        let _ = db.insert_item(&mut i2);

        let mut i3 = ClipboardItem::default();
        i3.item_type = "Text".to_string();
        i3.content = "OPENAI_API_KEY=sk-proj-1234567890abcdef1234567890abcdef".to_string();
        i3.source_app = "WindowsTerminal".to_string();
        i3.sha256 = "secret1".to_string();
        let _ = db.insert_item(&mut i3);

        let mut i4 = ClipboardItem::default();
        i4.item_type = "Text".to_string();
        i4.content = "https://github.com/1Than499/CopyBox".to_string();
        i4.source_app = "Edge".to_string();
        i4.sha256 = "url1".to_string();
        let _ = db.insert_item(&mut i4);

        let mut i5 = ClipboardItem::default();
        i5.item_type = "Text".to_string();
        i5.content = "CopyBox v4.1.0 原生 Rust + Direct2D 版，支持软件内外多选复制、侧边栏长度自定义、跟随鼠标左右双向唤出与悬停卡片完整预览。".to_string();
        i5.source_app = "Notepad".to_string();
        i5.custom_tag = "常用短语".to_string();
        i5.sha256 = "text1".to_string();
        let _ = db.insert_item(&mut i5);

        let guard = Arc::new(ClipboardGuard::new());
        let mut st = AppState::new(settings_mgr, db, guard);
        st.memory_text = "4.8 MB".to_string();
        st.media = MediaInfo {
            has_media: true,
            title: "Lofi Coding Beats".to_string(),
            artist: "CopyBox Radio".to_string(),
            is_playing: true,
            source_app_id: "Spotify".to_string(),
        };

        let gfx = GfxContext::new().expect("GfxContext::new");
        let out_dir = std::env::temp_dir().join("copybox_v4_previews");
        std::fs::create_dir_all(&out_dir).unwrap();

        // 1. Sidebar Dark (with card 1 hovered to verify hover action bar!)
        st.settings_mgr.settings.theme_mode = "Dark".to_string();
        st.sidebar_view = SidebarView::Clipboard;
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_dark.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, Some((180.0, 123.0)));
        })
        .unwrap();
        let hit_pin = st.hit_test(330.0, 26.0).map(|(_, z)| z.action.clone());
        assert_eq!(
            st.hovered_card_idx,
            Some(0),
            "hovering a compact sidebar card must register the hover preview target"
        );
        assert!(st.hovered_card_rect.is_some());
        assert_eq!(
            hit_pin,
            Some(crate::state::UiAction::TogglePinWindow),
            "global titlebar pin button must be available on the clipboard page"
        );
        let hit_drag = st.hit_test(212.0, 22.0).map(|(_, z)| z.action.clone());
        assert_eq!(
            hit_drag,
            Some(crate::state::UiAction::DragWindowHeader),
            "blank header area must be draggable"
        );
        assert!(
            !st.hit_zones.iter().any(|z| matches!(
                z.action,
                crate::state::UiAction::FocusFieldAt(FocusedField::Search)
            )),
            "clipboard search box must stay hidden until Ctrl+F"
        );
        assert!(
            st.hit_zones
                .iter()
                .any(|z| z.action == UiAction::SelectCategory("link".to_string())),
            "sidebar category row must expose the link filter"
        );
        let card_pin_zones: Vec<_> = st
            .hit_zones
            .iter()
            .filter(|z| matches!(z.action, UiAction::CardTogglePin(_)))
            .collect();
        assert_eq!(
            card_pin_zones.len(),
            st.cards.len(),
            "every sidebar card must expose exactly one pin button"
        );
        assert!(
            !st.hit_zones.iter().any(|z| matches!(
                z.action,
                UiAction::CardCopy(_) | UiAction::CardAssignTagMenu(_)
            )),
            "sidebar cards must not render the old bottom action row"
        );
        let card_pin = card_pin_zones[0].rect;
        let hit_card_pin = st
            .hit_test(card_pin.x + card_pin.w * 0.5, card_pin.y + card_pin.h * 0.5)
            .map(|(_, z)| z.action.clone());
        assert_eq!(
            hit_card_pin,
            Some(UiAction::CardTogglePin(st.cards[0].id)),
            "bottom-right pin button must be clickable"
        );
        let hit_multi = st.hit_test(334.0, 65.0).map(|(_, z)| z.action.clone());
        assert_eq!(
            hit_multi,
            Some(crate::state::UiAction::ToggleMultiSelectMode),
            "batch-select button must sit at the far right of the favorites row"
        );
        st.search_visible = true;
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_search.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, None);
        })
        .unwrap();
        let hit_search = st.hit_test(180.0, 71.0).map(|(_, z)| z.action.clone());
        assert_eq!(
            hit_search,
            Some(crate::state::UiAction::FocusFieldAt(FocusedField::Search)),
            "Ctrl+F must reveal the search box at the top of the sidebar"
        );
        st.search_visible = false;
        st.sidebar_view = SidebarView::Settings;
        st.overlay = ActiveOverlay::CenteredSettings;
        st.list_scroll_y = 88.0;
        st.selected_index = 4;
        st.reset_to_clipboard_view();
        assert_eq!(st.sidebar_view, SidebarView::Clipboard);
        assert_eq!(st.overlay, ActiveOverlay::None);
        assert_eq!(st.list_scroll_y, 0.0);
        assert_eq!(st.selected_index, 0);
        st.search_input.set_text("github");
        st.refresh_cards();
        assert_eq!(st.cards.len(), 1, "search text must filter cards");
        st.search_input.clear();
        st.refresh_cards();

        // Scrolled state must expose the manual "Back to top" action.
        st.list_scroll_y = 120.0;
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_scrolled.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, None);
        })
        .unwrap();
        let hit_top = st.hit_test(320.0, 90.0).map(|(_, z)| z.action.clone());
        assert_eq!(
            hit_top,
            Some(crate::state::UiAction::ScrollListToTop),
            "scrolled clipboard must expose a clickable back-to-top action"
        );
        st.list_scroll_y = 0.0;

        // 2. Sidebar Light
        st.settings_mgr.settings.theme_mode = "Light".to_string();
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_light.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, None);
        })
        .unwrap();

        // 3. Sidebar Actions Dark — Quick folder stays read-only until explicit Edit mode
        st.settings_mgr.settings.theme_mode = "Dark".to_string();
        st.sidebar_view = SidebarView::Actions;
        st.quick_dir_editing = false;
        st.media.has_media = false;
        if let Some(f) = st.quick_dir_inputs.get_mut(0) {
            f.set_text("D:\\Work");
        }
        if let Some(f) = st.quick_dir_alias_inputs.get_mut(0) {
            f.set_text("");
        }
        assert_eq!(
            crate::sidebar_view::quick_dir_display_label("", "D:\\Work"),
            "D:\\Work",
            "quick folder without alias must display its path"
        );
        assert_eq!(
            crate::sidebar_view::quick_dir_display_label("工作", "D:\\Work"),
            "工作",
            "quick folder alias must override the displayed path"
        );
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_actions.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, None);
        })
        .unwrap();
        let action_tabs: Vec<_> = st
            .hit_zones
            .iter()
            .filter(|z| matches!(z.action, UiAction::SelectActionModule(_)))
            .collect();
        assert_eq!(
            action_tabs.len(),
            9,
            "all 9 module tabs must be rendered without horizontal truncation"
        );
        assert!(
            action_tabs
                .iter()
                .any(|z| z.action == UiAction::SelectActionModule("bat_scripts".to_string())),
            "last module tab must be visible"
        );
        assert!(
            st.hit_zones
                .iter()
                .any(|z| z.action == UiAction::QuickAppPickFiles),
            "actions page must expose the one-click add quick app button"
        );
        assert!(
            st.hit_zones
                .iter()
                .any(|z| z.action == UiAction::RunQuickApp(0)),
            "quick app row must be clickable to launch"
        );
        assert!(
            !st.hit_zones.iter().any(|z| matches!(
                &z.action,
                UiAction::SelectActionModule(cat) if cat == "all"
            )),
            "actions page must not expose an All module tab"
        );
        assert_eq!(
            st.active_action_module, "quick_apps",
            "first visible module must be selected by default"
        );
        let first_app_rect = st
            .hit_zones
            .iter()
            .find(|z| z.action == UiAction::RunQuickApp(0))
            .map(|z| z.rect)
            .expect("quick app row must exist");
        gfx.render_offscreen_png(
            360,
            720,
            1.5,
            &out_dir.join("sidebar_actions_hover.png"),
            |c| {
                render_sidebar(
                    c,
                    &mut st,
                    360.0,
                    720.0,
                    Some((first_app_rect.x + 40.0, first_app_rect.y + 20.0)),
                );
            },
        )
        .unwrap();
        assert!(
            st.hit_zones
                .iter()
                .any(|z| z.action == UiAction::EditQuickApp(0)),
            "hovering a quick app must expose the edit button"
        );
        st.active_action_module = "scratchpad".to_string();
        st.actions_scroll_y = 0.0;
        gfx.render_offscreen_png(
            360,
            720,
            1.5,
            &out_dir.join("sidebar_actions_filtered.png"),
            |c| {
                render_sidebar(c, &mut st, 360.0, 720.0, None);
            },
        )
        .unwrap();
        assert!(
            st.hit_zones
                .iter()
                .any(|z| z.action == UiAction::CopyScratchpad)
                && !st
                    .hit_zones
                    .iter()
                    .any(|z| z.action == UiAction::RunQuickApp(0)),
            "selecting a module tab must show only that module"
        );
        st.active_action_module = "quick_dir".to_string();
        st.actions_scroll_y = 0.0;
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_actions.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, None);
        })
        .unwrap();
        assert!(
            st.hit_zones.iter().all(|z| !matches!(
                z.action,
                UiAction::FocusFieldAt(FocusedField::QuickDir(_))
                    | UiAction::FocusFieldAt(FocusedField::QuickDirAlias(_))
            )),
            "quick folder rows must be read-only until edit mode is entered"
        );
        assert!(
            st.hit_zones.iter().all(|z| !matches!(
                z.action,
                UiAction::DeleteQuickDir(_) | UiAction::AddQuickDir
            )),
            "quick folder mutation controls must be hidden outside edit mode"
        );
        let hit_edit_dir = st
            .hit_zones
            .iter()
            .rev()
            .find(|z| z.action == UiAction::BeginEditQuickDir)
            .map(|z| z.rect)
            .expect("quick folder edit button must be visible");
        let hit_edit = st
            .hit_test(hit_edit_dir.x + hit_edit_dir.w * 0.5, hit_edit_dir.y + hit_edit_dir.h * 0.5)
            .map(|(_, z)| z.action.clone());
        assert_eq!(
            hit_edit,
            Some(UiAction::BeginEditQuickDir),
            "quick folder edit button must be clickable"
        );
        let check_zone = |st: &AppState, action: UiAction, msg: &str| {
            let rect = st
                .hit_zones
                .iter()
                .rev()
                .find(|z| z.action == action)
                .map(|z| z.rect);
            assert!(rect.is_some(), "{msg}");
            let rect = rect.unwrap();
            let got = st
                .hit_test(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5)
                .map(|(_, z)| z.action.clone());
            assert_eq!(got, Some(action), "{msg}");
        };
        check_zone(
            &st,
            UiAction::OpenQuickDir(0),
            "quick folder open button must stay clickable in view mode",
        );
        check_zone(
            &st,
            UiAction::BeginEditQuickDirAt(0),
            "clicking a read-only quick folder path must focus its text field",
        );

        st.quick_dir_editing = true;
        if let Some(f) = st.quick_dir_alias_inputs.get_mut(0) {
            f.set_text("工作");
        }
        st.quick_dir_inputs.push(TextFieldState::new("D:\\Temp"));
        st.quick_dir_alias_inputs.push(TextFieldState::new(""));
        gfx.render_offscreen_png(
            360,
            720,
            1.5,
            &out_dir.join("sidebar_actions_edit.png"),
            |c| {
                render_sidebar(c, &mut st, 360.0, 720.0, None);
            },
        )
        .unwrap();
        check_zone(&st, UiAction::AddQuickDir, "add quick folder button must be clickable");
        check_zone(
            &st,
            UiAction::FocusFieldAt(FocusedField::QuickDir(0)),
            "quick folder path must be editable in edit mode",
        );
        check_zone(
            &st,
            UiAction::FocusFieldAt(FocusedField::QuickDirAlias(0)),
            "quick folder alias must be editable in edit mode",
        );
        check_zone(
            &st,
            UiAction::FocusFieldAt(FocusedField::QuickDir(1)),
            "second quick folder path must be editable in edit mode",
        );
        check_zone(
            &st,
            UiAction::FocusFieldAt(FocusedField::QuickDirAlias(1)),
            "second quick folder alias must be editable in edit mode",
        );
        check_zone(
            &st,
            UiAction::OpenQuickDir(0),
            "quick folder open button must be clickable in edit mode",
        );
        check_zone(
            &st,
            UiAction::DeleteQuickDir(0),
            "quick folder delete button must be clickable in edit mode",
        );
        check_zone(
            &st,
            UiAction::FinishEditQuickDir,
            "quick folder done button must leave edit mode",
        );
        st.quick_dir_inputs.truncate(1);
        st.quick_dir_alias_inputs.truncate(1);
        st.quick_dir_editing = false;

        // 3a. Quick launch app add dialog
        st.overlay = ActiveOverlay::AddQuickApp;
        st.focused = FocusedField::QuickAppName;
        gfx.render_offscreen_png(
            360,
            720,
            1.5,
            &out_dir.join("sidebar_add_quick_app.png"),
            |c| {
                render_sidebar(c, &mut st, 360.0, 720.0, None);
            },
        )
        .unwrap();
        assert!(
            st.hit_zones
                .iter()
                .any(|z| z.action == UiAction::BrowseQuickAppPath),
            "add quick app dialog must expose a file picker"
        );
        st.overlay = ActiveOverlay::None;
        st.focused = FocusedField::None;

        // 3b. BAT script module: lists only .bat/.cmd file names and exposes double-click targets
        let bat_dir = tmp_dir.join("bat_scripts_ui");
        std::fs::create_dir_all(&bat_dir).unwrap();
        std::fs::write(bat_dir.join("zeta.cmd"), "@echo off\r\n").unwrap();
        std::fs::write(bat_dir.join("alpha.bat"), "@echo off\r\n").unwrap();
        std::fs::write(bat_dir.join("readme.txt"), "ignored").unwrap();
        std::fs::create_dir_all(bat_dir.join("nested.bat")).unwrap();
        st.settings_mgr.settings.bat_script_directory = bat_dir.to_string_lossy().into_owned();
        st.refresh_bat_scripts();
        assert_eq!(
            st.bat_scripts.len(),
            2,
            "bat module must list only .bat/.cmd files, excluding txt files and directories"
        );
        let hidden_before = st.settings_mgr.settings.hidden_action_modules.clone();
        st.settings_mgr.settings.hidden_action_modules =
            copybox_core::models::DEFAULT_ACTION_MODULE_ORDER
                .iter()
                .filter(|m| **m != copybox_core::models::ACTION_MODULE_BAT_SCRIPTS)
                .map(|m| m.to_string())
                .collect();
        st.actions_scroll_y = 0.0;
        st.sidebar_view = SidebarView::Actions;
        gfx.render_offscreen_png(
            360,
            720,
            1.5,
            &out_dir.join("sidebar_actions_bat.png"),
            |c| {
                render_sidebar(c, &mut st, 360.0, 720.0, None);
            },
        )
        .unwrap();
        let bat_zones: Vec<_> = st
            .hit_zones
            .iter()
            .filter(|z| matches!(z.action, UiAction::RunBatScript(_)))
            .collect();
        assert_eq!(
            bat_zones.len(),
            2,
            "each .bat/.cmd script must expose a run hit zone"
        );
        let bat_names: Vec<String> = bat_zones
            .iter()
            .map(|z| match &z.action {
                UiAction::RunBatScript(p) => {
                    copybox_core::bat_scripts::bat_script_display_name(p)
                }
                _ => String::new(),
            })
            .collect();
        assert_eq!(
            bat_names,
            vec!["alpha.bat", "zeta.cmd"],
            "bat script rows must be sorted and display only the script file name"
        );
        check_zone(
            &st,
            bat_zones[0].action.clone(),
            "bat script row must be clickable",
        );
        check_zone(
            &st,
            UiAction::BrowseBatScriptDir,
            "bat script folder button must be clickable",
        );
        check_zone(
            &st,
            UiAction::RefreshBatScripts,
            "bat script refresh button must be clickable",
        );
        st.settings_mgr.settings.hidden_action_modules = hidden_before;
        st.settings_mgr.settings.bat_script_directory.clear();
        st.refresh_bat_scripts();

        // 4. Sidebar Settings Dark (top nav stays clickable after scrolling settings)
        st.sidebar_view = SidebarView::Settings;
        st.settings_scroll_y = 180.0;
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_settings.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, None);
        })
        .unwrap();
        let hit_tab = st.hit_test(36.0, 22.0).map(|(_, z)| z.action.clone());
        assert_eq!(
            hit_tab,
            Some(crate::state::UiAction::SwitchTab(SidebarView::Clipboard)),
            "Top clipboard tab must stay clickable even after scrolling settings!"
        );
        let hit_footer_settings = st.hit_test(335.0, 705.0).map(|(_, z)| z.action.clone());
        assert_eq!(
            hit_footer_settings,
            Some(crate::state::UiAction::OpenSettings),
            "Settings entry must be available in the bottom footer"
        );
        st.settings_scroll_y = 0.0;
        st.settings_category = 0;
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_settings.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, None);
        })
        .unwrap();
        assert!(
            st.hit_zones.iter().any(|z| matches!(
                z.action,
                crate::state::UiAction::ToggleManualDnd
            )),
            "edge auto-wake toggle must be visible in General settings"
        );
        let delay_options: Vec<_> = st
            .hit_zones
            .iter()
            .filter_map(|z| match &z.action {
                crate::state::UiAction::SetEdgeWakeDelay(ms) => Some(*ms),
                _ => None,
            })
            .collect();
        assert_eq!(
            delay_options,
            vec![100, 300, 600, 1000],
            "edge hover delay presets must be visible in General settings"
        );
        st.settings_category = 1;
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_settings.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, None);
        })
        .unwrap();
        assert!(
            st.hit_zones.iter().any(|z| matches!(
                z.action,
                crate::state::UiAction::ToggleTrimWhitespace
            )),
            "trailing whitespace toggle must be visible in Clipboard settings"
        );
        assert!(
            st.hit_zones.iter().any(|z| matches!(
                z.action,
                crate::state::UiAction::ToggleShowSourceApp
            )),
            "source app toggle must be visible in Clipboard settings"
        );
        st.settings_category = 0;

        // 4b. Quick-layout "Manage modules" overlay: all rows fit and Done stays clear
        st.sidebar_view = SidebarView::Actions;
        st.overlay = ActiveOverlay::ActionsModules;
        gfx.render_offscreen_png(
            360,
            720,
            1.5,
            &out_dir.join("sidebar_actions_modules.png"),
            |c| {
                render_sidebar(c, &mut st, 360.0, 720.0, None);
            },
        )
        .unwrap();
        let panel_rect = st
            .hit_zones
            .iter()
            .rev()
            .find(|z| z.action == UiAction::FocusField(FocusedField::None) && z.rect.w > 200.0)
            .map(|z| z.rect)
            .expect("modules overlay panel must be pushed");
        let done_rect = st
            .hit_zones
            .iter()
            .rev()
            .find(|z| z.action == UiAction::OverlayCancel && z.rect.w < 200.0)
            .map(|z| z.rect)
            .expect("modules overlay done button must be pushed");
        let overlaps = |a: crate::gfx::RectF, b: crate::gfx::RectF| {
            a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
        };
        assert!(
            done_rect.x >= panel_rect.x
                && done_rect.x + done_rect.w <= panel_rect.x + panel_rect.w
                && done_rect.y >= panel_rect.y
                && done_rect.y + done_rect.h <= panel_rect.y + panel_rect.h,
            "done button must stay inside the modules panel: done={done_rect:?} panel={panel_rect:?}"
        );
        let toggle_zones: Vec<_> = st
            .hit_zones
            .iter()
            .filter(|z| matches!(z.action, UiAction::ToggleActionsModule(_)))
            .collect();
        let move_zones: Vec<_> = st
            .hit_zones
            .iter()
            .filter(|z| matches!(z.action, UiAction::MoveActionsModule(_, _)))
            .collect();
        assert_eq!(toggle_zones.len(), 9, "all 9 module rows must be rendered");
        assert_eq!(move_zones.len(), 18, "every module row must expose up/down buttons");
        for z in toggle_zones.iter().chain(move_zones.iter()) {
            assert!(
                z.rect.y >= panel_rect.y
                    && z.rect.y + z.rect.h <= panel_rect.y + panel_rect.h,
                "module row control must stay inside the panel: row={:?} panel={panel_rect:?}",
                z.rect
            );
            assert!(
                !overlaps(z.rect, done_rect),
                "module row control {:?} must not overlap done button {done_rect:?}",
                z.rect
            );
            assert!(
                z.rect.y + z.rect.h <= done_rect.y,
                "module row controls must stay above the done button footer: row={:?} done={done_rect:?}",
                z.rect
            );
        }
        let hit_done = st
            .hit_test(
                done_rect.x + done_rect.w * 0.5,
                done_rect.y + done_rect.h * 0.5,
            )
            .map(|(_, z)| z.action.clone());
        assert_eq!(
            hit_done,
            Some(UiAction::OverlayCancel),
            "done button in modules overlay must be clickable"
        );
        st.overlay = ActiveOverlay::None;

        // 5. Centered Dark
        st.sidebar_view = SidebarView::Clipboard;
        gfx.render_offscreen_png(860, 580, 1.5, &out_dir.join("centered_dark.png"), |c| {
            render_centered(c, &mut st, 860.0, 580.0, Some((220.0, 165.0)));
        })
        .unwrap();

        // 6. Centered Light
        st.settings_mgr.settings.theme_mode = "Light".to_string();
        gfx.render_offscreen_png(860, 580, 1.5, &out_dir.join("centered_light.png"), |c| {
            render_centered(c, &mut st, 860.0, 580.0, None);
        })
        .unwrap();

        // 6b. New v4.1 features: Sidebar Multi-Select + External Batch Banner
        st.settings_mgr.settings.theme_mode = "Dark".to_string();
        st.sidebar_view = SidebarView::Clipboard;
        st.multi_select_mode = true;
        if st.cards.len() >= 3 {
            st.selected_card_ids = vec![st.cards[0].id, st.cards[2].id];
            st.external_batch_active = true;
            st.external_batch_items = vec![st.cards[0].clone(), st.cards[1].clone()];
        }
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_multiselect.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, None);
        })
        .unwrap();

        // 6c. Centered Multi-Select + External Batch Banner
        gfx.render_offscreen_png(860, 580, 1.5, &out_dir.join("centered_multiselect.png"), |c| {
            render_centered(c, &mut st, 860.0, 580.0, None);
        })
        .unwrap();

        st.clear_multi_select();
        st.external_batch_active = false;
        st.external_batch_items.clear();

        // 6d. Settings with Auto dock edge, 75% custom sidebar height & hover preview enabled
        st.settings_mgr.settings.dock_edge = "Auto".to_string();
        st.settings_mgr.settings.sidebar_height_percent = 75;
        st.settings_mgr.settings.enable_hover_preview = true;
        st.sidebar_view = SidebarView::Settings;
        st.settings_scroll_y = 0.0;
        gfx.render_offscreen_png(360, 720, 1.5, &out_dir.join("sidebar_settings_v41.png"), |c| {
            render_sidebar(c, &mut st, 360.0, 720.0, None);
        })
        .unwrap();

        // 6e. Hover Preview Popups (Code + Text + Color + R-corner alpha==0 verification!)
        let th_dark = crate::widgets::ThemeRuntime::from_state(&st);
        for (fname, item) in [
            ("preview_code.png", &i1),
            ("preview_text.png", &i5),
            ("preview_color.png", &i2),
        ] {
            let (pw, ph) = crate::preview_window::compute_preview_dip_size(&gfx, item, false);
            gfx.render_offscreen_png(
                pw as u32,
                ph as u32,
                1.5,
                &out_dir.join(fname),
                |c| {
                    crate::preview_window::render_preview_card(
                        c, &th_dark, "zh-CN", item, false, pw, ph,
                    );
                },
            )
            .unwrap();
            let alphas = gfx
                .sample_offscreen_corner_alphas(pw as u32, ph as u32, |c| {
                    crate::preview_window::render_preview_card(
                        c, &th_dark, "zh-CN", item, false, pw, ph,
                    );
                })
                .unwrap();
            assert_eq!(
                &alphas[0..4],
                &[0, 0, 0, 0],
                "Preview popup '{fname}' must have alpha=0 on all 4 outer corners, got {alphas:?}"
            );
            assert!(
                alphas[4] >= 220,
                "Preview popup '{fname}' center must be opaque, got {}",
                alphas[4]
            );
        }
        st.sidebar_view = SidebarView::Clipboard;

        // 6f. Enlarged image hover preview (compact sidebar card -> large preview popup)
        let img_path = out_dir.join("preview_source_image.png");
        gfx.render_offscreen_png(640, 400, 1.0, &img_path, |c| {
            c.fill_rect(
                crate::gfx::RectF::new(0.0, 0.0, 640.0, 400.0),
                copybox_core::theme::Rgba::new(59, 130, 246, 255),
            );
            c.fill_rect(
                crate::gfx::RectF::new(80.0, 80.0, 480.0, 240.0),
                copybox_core::theme::Rgba::new(255, 255, 255, 255),
            );
        })
        .unwrap();
        let mut img_item = ClipboardItem::default();
        img_item.item_type = "Image".to_string();
        img_item.summary = "截图 640×400".to_string();
        img_item.full_image_path = img_path.to_string_lossy().into_owned();
        img_item.source_app = "Snipping Tool".to_string();
        img_item.sha256 = "image1".to_string();
        let (ipw, iph) = crate::preview_window::compute_preview_dip_size(&gfx, &img_item, false);
        assert!(
            ipw >= 560.0 && iph >= 380.0,
            "image hover preview must be enlarged relative to compact cards, got {ipw}x{iph}"
        );
        gfx.render_offscreen_png(
            ipw as u32,
            iph as u32,
            1.5,
            &out_dir.join("preview_image.png"),
            |c| {
                crate::preview_window::render_preview_card(
                    c, &th_dark, "zh-CN", &img_item, false, ipw, iph,
                );
            },
        )
        .unwrap();
        let img_alphas = gfx
            .sample_offscreen_corner_alphas(ipw as u32, iph as u32, |c| {
                crate::preview_window::render_preview_card(
                    c, &th_dark, "zh-CN", &img_item, false, ipw, iph,
                );
            })
            .unwrap();
        assert_eq!(
            &img_alphas[0..4],
            &[0, 0, 0, 0],
            "Image preview popup must have alpha=0 on all 4 outer corners"
        );
        let (bw, bh) = crate::preview_window::compute_preview_dip_size_bounded(
            &gfx, &img_item, false, 320.0, 260.0,
        );
        assert!(
            bw <= 320.0 && bh <= 260.0,
            "preview popup must stay inside small monitor bounds, got {bw}x{bh}"
        );

        // 7. Verify ALL 6 themes in Centered mode have TRUE transparent 4-corner R-corners (alpha == 0 on all 4 corners!)
        let wallpaper = PathBuf::from(r"D:\bank\publish\Wallpapers\default_wallpaper.jpg");
        if wallpaper.exists() {
            st.settings_mgr.settings.custom_background_image_path =
                wallpaper.to_string_lossy().into_owned();
        }
        for theme in ["Dark", "Light", "Aurora", "Sunset", "Ocean", "Custom"] {
            st.settings_mgr.settings.theme_mode = theme.to_string();
            let alphas = gfx
                .sample_offscreen_corner_alphas(860, 580, |c| {
                    render_centered(c, &mut st, 860.0, 580.0, None);
                })
                .unwrap();
            assert_eq!(
                &alphas[0..4],
                &[0, 0, 0, 0],
                "Centered theme '{theme}' must have alpha=0 on all 4 outer R-corners, got {alphas:?}"
            );
            assert!(
                alphas[4] >= 200,
                "Centered theme '{theme}' interior must be visible, got center alpha={}",
                alphas[4]
            );
        }

        for name in [
            "sidebar_dark.png",
            "sidebar_light.png",
            "sidebar_actions.png",
            "sidebar_actions_hover.png",
            "sidebar_actions_filtered.png",
            "sidebar_add_quick_app.png",
            "sidebar_actions_edit.png",
            "sidebar_actions_modules.png",
            "sidebar_actions_bat.png",
            "sidebar_settings.png",
            "sidebar_settings_v41.png",
            "sidebar_multiselect.png",
            "centered_dark.png",
            "centered_light.png",
            "centered_multiselect.png",
            "preview_code.png",
            "preview_text.png",
            "preview_color.png",
            "preview_image.png",
        ] {
            let p = out_dir.join(name);
            assert!(p.exists() && std::fs::metadata(&p).unwrap().len() > 2000);
        }

        let _ = std::fs::remove_dir_all(&tmp_dir);
        }
        unsafe {
            CoUninitialize();
        }
    }
}
