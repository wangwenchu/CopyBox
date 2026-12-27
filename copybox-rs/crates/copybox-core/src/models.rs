use chrono::{DateTime, Duration, Local, NaiveDateTime, TimeZone};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const MAX_SAVE_DAYS_LIMIT: i32 = 3650;

pub const ACTION_MODULE_MEDIA: &str = "media";
pub const ACTION_MODULE_SCRATCHPAD: &str = "scratchpad";
pub const ACTION_MODULE_SYSTEM: &str = "system";
pub const ACTION_MODULE_HARDWARE: &str = "hardware";
pub const ACTION_MODULE_CUSTOM_ACTIONS: &str = "actions";
pub const ACTION_MODULE_COMMON_TEXTS: &str = "common_texts";
pub const ACTION_MODULE_QUICK_DIR: &str = "quick_dir";
pub const ACTION_MODULE_BAT_SCRIPTS: &str = "bat_scripts";
pub const ACTION_MODULE_QUICK_APPS: &str = "quick_apps";
pub const DEFAULT_ACTION_MODULE_ORDER: [&str; 9] = [
    ACTION_MODULE_QUICK_APPS,
    ACTION_MODULE_MEDIA,
    ACTION_MODULE_SCRATCHPAD,
    ACTION_MODULE_QUICK_DIR,
    ACTION_MODULE_SYSTEM,
    ACTION_MODULE_HARDWARE,
    ACTION_MODULE_CUSTOM_ACTIONS,
    ACTION_MODULE_COMMON_TEXTS,
    ACTION_MODULE_BAT_SCRIPTS,
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct AppSettings {
    pub follow_app_directory: bool,
    pub storage_directory: String,

    pub hotkey_modifiers: String,
    pub hotkey_key: String,
    pub ctrl_right_toggle: bool,

    pub window_mode: String,
    pub close_action: String,
    pub double_click_action: String,
    pub hide_on_deactivate: bool,
    pub custom_window_position: bool,
    pub custom_window_x: i32,
    pub custom_window_y: i32,

    pub theme_mode: String,
    pub custom_background_image_path: String,
    pub background_overlay_opacity: f64,
    pub window_opacity: f64,

    pub language: String,

    pub ignore_password_managers: bool,
    pub custom_privacy_blacklist: String,
    pub deduplicate_on_copy: bool,
    #[serde(alias = "TrimTrailingWhitespaceOnCopy")]
    pub trim_whitespace_on_copy: bool,
    pub auto_convert_image_to_web_p: bool,
    pub max_history_count: i32,
    pub max_save_days: i32,
    pub custom_save_days: i32,
    pub start_with_windows: bool,
    pub portable_mode: bool,

    pub enable_fullscreen_dnd: bool,
    pub is_manual_dnd_mode: bool,
    pub hide_tray_icon: bool,
    pub dock_edge: String,
    pub edge_wake_delay_ms: i32,
    pub sidebar_height_percent: i32,
    pub sidebar_vertical_align: String,
    pub monitor_strategy: String,
    pub auto_mask_sensitive_data: bool,
    pub enable_hover_preview: bool,
    pub show_source_app_on_card: bool,
    pub multi_copy_separator: String,

    pub backdrop_material: String,
    pub enable_sound_effects: bool,
    pub scratchpad_content: String,
    pub quick_directory: String,
    pub quick_directories: Vec<String>,
    pub quick_directory_aliases: Vec<String>,
    pub bat_script_directory: String,

    pub custom_actions: Vec<CustomActionItem>,
    pub quick_apps: Vec<QuickAppItem>,
    pub common_texts: Vec<CommonTextItem>,
    pub hidden_action_modules: Vec<String>,
    pub action_module_order: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            follow_app_directory: true,
            storage_directory: String::new(),
            hotkey_modifiers: "Win".to_string(),
            hotkey_key: "V".to_string(),
            ctrl_right_toggle: true,
            window_mode: "Sidebar".to_string(),
            close_action: "MinimizeToTray".to_string(),
            double_click_action: "CopyOnly".to_string(),
            hide_on_deactivate: false,
            custom_window_position: false,
            custom_window_x: 0,
            custom_window_y: 0,
            theme_mode: "Dark".to_string(),
            custom_background_image_path: String::new(),
            background_overlay_opacity: 0.75,
            window_opacity: 0.92,
            language: "zh-CN".to_string(),
            ignore_password_managers: true,
            custom_privacy_blacklist: String::new(),
            deduplicate_on_copy: true,
            trim_whitespace_on_copy: true,
            auto_convert_image_to_web_p: false,
            max_history_count: 1000,
            max_save_days: 1,
            custom_save_days: 14,
            start_with_windows: false,
            portable_mode: true,
            enable_fullscreen_dnd: true,
            is_manual_dnd_mode: false,
            hide_tray_icon: false,
            dock_edge: "Right".to_string(),
            edge_wake_delay_ms: 300,
            sidebar_height_percent: 100,
            sidebar_vertical_align: "Center".to_string(),
            monitor_strategy: "FollowCursor".to_string(),
            auto_mask_sensitive_data: true,
            enable_hover_preview: true,
            show_source_app_on_card: false,
            multi_copy_separator: "\n".to_string(),
            backdrop_material: "Default".to_string(),
            enable_sound_effects: false,
            scratchpad_content: String::new(),
            quick_directory: String::new(),
            quick_directories: Vec::new(),
            quick_directory_aliases: Vec::new(),
            bat_script_directory: String::new(),
            custom_actions: vec![
                CustomActionItem {
                    id: "screenclip".to_string(),
                    name: "屏幕截图".to_string(),
                    icon: "✂️".to_string(),
                    command_or_path: "ms-screenclip:".to_string(),
                    activate_existing_instance: true,
                    hotkey: String::new(),
                },
                CustomActionItem {
                    id: "calc".to_string(),
                    name: "计算器".to_string(),
                    icon: String::new(),
                    command_or_path: "calc".to_string(),
                    activate_existing_instance: true,
                    hotkey: String::new(),
                },
                CustomActionItem {
                    id: "taskmgr".to_string(),
                    name: "任务管理".to_string(),
                    icon: String::new(),
                    command_or_path: "taskmgr".to_string(),
                    activate_existing_instance: true,
                    hotkey: String::new(),
                },
            ],
            quick_apps: vec![
                QuickAppItem {
                    name: "计算器".to_string(),
                    path: "calc".to_string(),
                    ..Default::default()
                },
                QuickAppItem {
                    name: "记事本".to_string(),
                    path: "notepad".to_string(),
                    ..Default::default()
                },
                QuickAppItem {
                    name: "资源管理器".to_string(),
                    path: "explorer".to_string(),
                    ..Default::default()
                },
            ],
            common_texts: Vec::new(),
            hidden_action_modules: Vec::new(),
            action_module_order: DEFAULT_ACTION_MODULE_ORDER
                .iter()
                .map(|module| module.to_string())
                .collect(),
        }
    }
}

impl AppSettings {
    pub fn action_module_visible(&self, module: &str) -> bool {
        !self
            .hidden_action_modules
            .iter()
            .any(|hidden| hidden == module)
    }

    pub fn toggle_action_module(&mut self, module: &str) {
        if let Some(pos) = self
            .hidden_action_modules
            .iter()
            .position(|hidden| hidden == module)
        {
            self.hidden_action_modules.remove(pos);
        } else {
            self.hidden_action_modules.push(module.to_string());
        }
    }

    pub fn normalized_action_module_order(&self) -> Vec<String> {
        let mut order: Vec<String> = self
            .action_module_order
            .iter()
            .filter(|module| DEFAULT_ACTION_MODULE_ORDER.iter().any(|m| m == module))
            .cloned()
            .collect();
        for (idx, module) in DEFAULT_ACTION_MODULE_ORDER.iter().enumerate() {
            if order.iter().any(|existing| existing.as_str() == *module) {
                continue;
            }
            let insert_at = order
                .iter()
                .position(|existing| {
                    DEFAULT_ACTION_MODULE_ORDER
                        .iter()
                        .skip(idx + 1)
                        .any(|later| *later == existing.as_str())
                })
                .unwrap_or(order.len());
            order.insert(insert_at, module.to_string());
        }
        order
    }

    pub fn move_action_module(&mut self, module: &str, up: bool) {
        let mut order = self.normalized_action_module_order();
        if let Some(pos) = order.iter().position(|existing| existing == module) {
            let new_pos = if up {
                pos.saturating_sub(1)
            } else {
                (pos + 1).min(order.len() - 1)
            };
            if new_pos != pos {
                let moved = order.remove(pos);
                order.insert(new_pos, moved);
                self.action_module_order = order;
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct CustomActionItem {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub command_or_path: String,
    pub activate_existing_instance: bool,
    pub hotkey: String,
}

impl Default for CustomActionItem {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4().simple().to_string(),
            name: String::new(),
            icon: String::new(),
            command_or_path: String::new(),
            activate_existing_instance: true,
            hotkey: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct QuickAppItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub hotkey: String,
}

impl Default for QuickAppItem {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4().simple().to_string(),
            name: String::new(),
            path: String::new(),
            hotkey: String::new(),
        }
    }
}

impl QuickAppItem {
    pub fn as_custom_action(&self) -> CustomActionItem {
        CustomActionItem {
            id: self.id.clone(),
            name: self.name.clone(),
            icon: String::new(),
            command_or_path: self.path.clone(),
            activate_existing_instance: true,
            hotkey: self.hotkey.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct CommonTextItem {
    pub id: String,
    pub title: String,
    pub body: String,
}

impl Default for CommonTextItem {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4().simple().to_string(),
            title: String::new(),
            body: String::new(),
        }
    }
}

impl CommonTextItem {
    pub fn from_editor_text(raw: &str) -> Self {
        let normalized = raw.trim_start_matches('\u{feff}').replace("\r\n", "\n");
        let mut parts = normalized.splitn(2, '\n');
        let first = parts.next().unwrap_or("").trim();
        let rest = parts.next().unwrap_or("").trim_start_matches('\n');
        let (title, body) = match first.strip_prefix('#') {
            Some(t) => (t.trim().to_string(), rest.to_string()),
            None => (first.to_string(), rest.to_string()),
        };
        Self {
            id: Uuid::new_v4().simple().to_string(),
            title,
            body,
        }
    }

    pub fn editor_text(&self) -> String {
        format!("#{}\n{}", self.title, self.body)
    }

    pub fn copy_text(&self) -> String {
        self.body.clone()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ClipboardItem {
    pub id: i64,
    pub item_type: String,
    pub content: String,
    pub summary: String,
    pub source_app: String,
    pub source_process: String,
    pub created_at: String,
    pub is_pinned: bool,
    pub char_count: i64,
    pub sha256: String,
    pub custom_tag: String,
    pub ocr_text: String,
    #[serde(skip)]
    pub full_image_path: String,
    #[serde(skip)]
    pub is_ocr_keyword_matched: bool,
}

impl Default for ClipboardItem {
    fn default() -> Self {
        Self {
            id: 0,
            item_type: "Text".to_string(),
            content: String::new(),
            summary: String::new(),
            source_app: String::new(),
            source_process: String::new(),
            created_at: now_iso_string(),
            is_pinned: false,
            char_count: 0,
            sha256: String::new(),
            custom_tag: String::new(),
            ocr_text: String::new(),
            full_image_path: String::new(),
            is_ocr_keyword_matched: false,
        }
    }
}

impl ClipboardItem {
    pub fn is_image(&self) -> bool {
        self.item_type.eq_ignore_ascii_case("Image")
    }

    pub fn is_code(&self) -> bool {
        self.item_type.eq_ignore_ascii_case("Code")
    }

    pub fn is_file(&self) -> bool {
        self.item_type.eq_ignore_ascii_case("File")
    }

    pub fn has_custom_tag(&self) -> bool {
        !self.custom_tag.trim().is_empty()
    }

    pub fn has_ocr_text(&self) -> bool {
        self.is_image() && !self.ocr_text.trim().is_empty()
    }

    pub fn parsed_created_at(&self) -> DateTime<Local> {
        parse_iso_datetime(&self.created_at).unwrap_or_else(Local::now)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct CustomTagItem {
    pub id: i64,
    pub tag_name: String,
    pub tag_icon: String,
    pub sort_order: i32,
    pub created_at: String,
}

impl Default for CustomTagItem {
    fn default() -> Self {
        Self {
            id: 0,
            tag_name: String::new(),
            tag_icon: "🏷️".to_string(),
            sort_order: 0,
            created_at: now_iso_string(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DbStats {
    pub db_size_bytes: u64,
    pub total_count: i64,
    pub pinned_count: i64,
    pub image_count: i64,
    pub images_size_bytes: u64,
}

pub fn normalize_max_save_days(days: i32) -> i32 {
    days.clamp(1, MAX_SAVE_DAYS_LIMIT)
}

pub fn max_save_days_cutoff(days: i32) -> String {
    let cutoff = Local::now() - Duration::days(normalize_max_save_days(days) as i64);
    cutoff.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, false)
}

pub fn now_iso_string() -> String {
    Local::now().to_rfc3339_opts(chrono::SecondsFormat::AutoSi, false)
}

pub fn parse_iso_datetime(raw: &str) -> Option<DateTime<Local>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Some(dt.with_timezone(&Local));
    }
    for fmt in &[
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S",
    ] {
        if let Ok(naive) = NaiveDateTime::parse_from_str(trimmed, fmt) {
            if let Some(dt) = Local.from_local_datetime(&naive).single() {
                return Some(dt);
            }
        }
    }
    None
}
