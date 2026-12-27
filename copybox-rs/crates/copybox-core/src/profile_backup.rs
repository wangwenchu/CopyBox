use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::database::DatabaseService;
use crate::models::{
    normalize_max_save_days, now_iso_string, ClipboardItem, CommonTextItem, CustomActionItem,
    CustomTagItem, QuickAppItem, DEFAULT_ACTION_MODULE_ORDER,
};
use crate::settings::SettingsManager;
use crate::APP_VERSION;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ProfileBackupPackage {
    pub version: String,
    pub exported_at: String,
    pub custom_tags: Vec<CustomTagItem>,
    pub pinned_and_tagged_snippets: Vec<ClipboardItem>,
    pub custom_actions: Vec<CustomActionItem>,
    pub quick_apps: Vec<QuickAppItem>,
    pub common_texts: Vec<CommonTextItem>,
    pub hidden_action_modules: Vec<String>,
    pub action_module_order: Vec<String>,
    pub bat_script_directory: String,
    pub deduplicate_on_copy: bool,
    #[serde(alias = "TrimTrailingWhitespaceOnCopy")]
    pub trim_whitespace_on_copy: bool,
    pub max_history_count: i32,
    pub max_save_days: i32,
    pub custom_save_days: i32,
    pub custom_privacy_blacklist: String,
    pub theme_mode: String,
    pub backdrop_material: String,
    pub enable_sound_effects: bool,
    pub auto_mask_sensitive_data: bool,
    pub show_source_app_on_card: bool,
}

impl Default for ProfileBackupPackage {
    fn default() -> Self {
        Self {
            version: APP_VERSION.to_string(),
            exported_at: now_iso_string(),
            custom_tags: Vec::new(),
            pinned_and_tagged_snippets: Vec::new(),
            custom_actions: Vec::new(),
            quick_apps: Vec::new(),
            common_texts: Vec::new(),
            hidden_action_modules: Vec::new(),
            action_module_order: DEFAULT_ACTION_MODULE_ORDER
                .iter()
                .map(|module| module.to_string())
                .collect(),
            bat_script_directory: String::new(),
            deduplicate_on_copy: true,
            trim_whitespace_on_copy: true,
            max_history_count: 1000,
            max_save_days: 1,
            custom_save_days: 14,
            custom_privacy_blacklist: String::new(),
            theme_mode: "Dark".to_string(),
            backdrop_material: "Default".to_string(),
            enable_sound_effects: false,
            auto_mask_sensitive_data: true,
            show_source_app_on_card: false,
        }
    }
}

pub fn export_package(
    file_path: &Path,
    settings_mgr: &SettingsManager,
    db: &DatabaseService,
) -> Result<(usize, usize, usize), Box<dyn std::error::Error>> {
    let s = &settings_mgr.settings;
    let tags = db.get_custom_tags()?;
    let snippets = db.get_pinned_and_tagged_text_items()?;

    let pkg = ProfileBackupPackage {
        version: APP_VERSION.to_string(),
        exported_at: now_iso_string(),
        custom_tags: tags,
        pinned_and_tagged_snippets: snippets,
        custom_actions: s.custom_actions.clone(),
        quick_apps: s.quick_apps.clone(),
        common_texts: s.common_texts.clone(),
        hidden_action_modules: s.hidden_action_modules.clone(),
        action_module_order: s.action_module_order.clone(),
        bat_script_directory: s.bat_script_directory.clone(),
        deduplicate_on_copy: s.deduplicate_on_copy,
        trim_whitespace_on_copy: s.trim_whitespace_on_copy,
        max_history_count: s.max_history_count,
        max_save_days: s.max_save_days,
        custom_save_days: s.custom_save_days,
        custom_privacy_blacklist: s.custom_privacy_blacklist.clone(),
        theme_mode: s.theme_mode.clone(),
        backdrop_material: s.backdrop_material.clone(),
        enable_sound_effects: s.enable_sound_effects,
        auto_mask_sensitive_data: s.auto_mask_sensitive_data,
        show_source_app_on_card: s.show_source_app_on_card,
    };

    let counts = (
        pkg.custom_tags.len(),
        pkg.pinned_and_tagged_snippets.len(),
        pkg.custom_actions.len(),
    );
    let json = serde_json::to_string_pretty(&pkg)?;
    fs::write(file_path, json)?;
    Ok(counts)
}

pub fn import_package(
    file_path: &Path,
    settings_mgr: &mut SettingsManager,
    db: &DatabaseService,
) -> Result<(usize, usize, usize), Box<dyn std::error::Error>> {
    let raw = fs::read_to_string(file_path)?;
    let pkg: ProfileBackupPackage = serde_json::from_str(raw.trim_start_matches('\u{feff}'))?;

    let added_snippets =
        db.merge_backup_tags_and_items(&pkg.custom_tags, &pkg.pinned_and_tagged_snippets)?;

    let mut existing_keys: HashSet<String> = settings_mgr
        .settings
        .custom_actions
        .iter()
        .map(|a| format!("{}|{}", a.name.to_lowercase(), a.command_or_path.to_lowercase()))
        .collect();

    let mut merged_actions = 0usize;
    for act in pkg.custom_actions {
        if act.name.trim().is_empty() || act.command_or_path.trim().is_empty() {
            continue;
        }
        let key = format!("{}|{}", act.name.to_lowercase(), act.command_or_path.to_lowercase());
        if existing_keys.insert(key) {
            settings_mgr.settings.custom_actions.push(act);
            merged_actions += 1;
        }
    }

    let mut existing_quick_app_keys: HashSet<String> = settings_mgr
        .settings
        .quick_apps
        .iter()
        .map(|a| format!("{}|{}", a.name.to_lowercase(), a.path.to_lowercase()))
        .collect();
    for app in pkg.quick_apps {
        if app.name.trim().is_empty() || app.path.trim().is_empty() {
            continue;
        }
        let key = format!("{}|{}", app.name.to_lowercase(), app.path.to_lowercase());
        if existing_quick_app_keys.insert(key) {
            settings_mgr.settings.quick_apps.push(app);
        }
    }

    let mut existing_common_text_keys: HashSet<String> = settings_mgr
        .settings
        .common_texts
        .iter()
        .map(|x| format!("{}|{}", x.title.trim().to_lowercase(), x.body.as_str()))
        .collect();
    for mut ct in pkg.common_texts {
        if ct.title.trim().is_empty() && ct.body.trim().is_empty() {
            continue;
        }
        if ct.title.trim().is_empty() {
            ct.title = "Untitled".to_string();
        }
        let key = format!("{}|{}", ct.title.trim().to_lowercase(), ct.body.as_str());
        if existing_common_text_keys.insert(key) {
            settings_mgr.settings.common_texts.push(ct);
        }
    }

    settings_mgr.settings.hidden_action_modules = pkg.hidden_action_modules;
    settings_mgr.settings.action_module_order = pkg.action_module_order;
    if !pkg.bat_script_directory.trim().is_empty() {
        settings_mgr.settings.bat_script_directory = pkg.bat_script_directory;
    }
    settings_mgr.settings.deduplicate_on_copy = pkg.deduplicate_on_copy;
    settings_mgr.settings.trim_whitespace_on_copy = pkg.trim_whitespace_on_copy;
    settings_mgr.settings.max_history_count = pkg.max_history_count;
    settings_mgr.settings.max_save_days = normalize_max_save_days(pkg.max_save_days);
    settings_mgr.settings.custom_save_days = normalize_max_save_days(pkg.custom_save_days);
    if !pkg.custom_privacy_blacklist.trim().is_empty() {
        settings_mgr.settings.custom_privacy_blacklist = pkg.custom_privacy_blacklist;
    }
    if !pkg.theme_mode.trim().is_empty() {
        settings_mgr.settings.theme_mode = pkg.theme_mode;
    }
    if !pkg.backdrop_material.trim().is_empty() {
        settings_mgr.settings.backdrop_material = pkg.backdrop_material;
    }
    settings_mgr.settings.enable_sound_effects = pkg.enable_sound_effects;
    settings_mgr.settings.auto_mask_sensitive_data = pkg.auto_mask_sensitive_data;
    settings_mgr.settings.show_source_app_on_card = pkg.show_source_app_on_card;
    let _ = settings_mgr.save();

    Ok((pkg.custom_tags.len(), added_snippets, merged_actions))
}
