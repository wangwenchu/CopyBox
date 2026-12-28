use std::path::PathBuf;

use copybox_core::card_meta::analyze_card_meta;
use copybox_core::i18n::{tr, tr_fmt1};
use copybox_core::models::{ClipboardItem, CustomTagItem};
use copybox_core::sensitive::inspect_and_mask;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, FileSaveDialog, IFileOpenDialog, IFileSaveDialog, IShellItemArray,
    FOS_ALLOWMULTISELECT, FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST,
    FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, MessageBoxW, SetForegroundWindow,
    TrackPopupMenuEx, IDYES, MB_ICONQUESTION, MB_YESNO, MF_POPUP, MF_SEPARATOR, MF_STRING,
    TPM_LEFTALIGN, TPM_RETURNCMD, TPM_TOPALIGN,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardMenuChoice {
    Copy,
    PastePlain,
    OpenUrl,
    FormatJson,
    PinScreen,
    ExtractOcr,
    ToggleMask,
    ToggleQueue,
    TogglePin,
    AssignTag(String),
    ClearTag,
    CreateNewTag,
    Delete,
    ClearAll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardContextChoice {
    ClearAll,
    OpenSettings,
    ToggleMultiSelect,
    ToggleExternalBatch,
    ScrollToTop,
    Exit,
}

const CMD_MORE_CLEAR_ALL: u32 = 3001;
const CMD_MORE_SETTINGS: u32 = 3002;
const CMD_MORE_MULTI_SELECT: u32 = 3003;
const CMD_MORE_EXTERNAL_BATCH: u32 = 3004;
const CMD_MORE_SCROLL_TOP: u32 = 3005;
const CMD_MORE_EXIT: u32 = 3006;

const CMD_COPY: u32 = 1001;
const CMD_PASTE_PLAIN: u32 = 1002;
const CMD_OPEN_URL: u32 = 1003;
const CMD_FORMAT_JSON: u32 = 1004;
const CMD_PIN_SCREEN: u32 = 1005;
const CMD_OCR: u32 = 1006;
const CMD_TOGGLE_MASK: u32 = 1007;
const CMD_TOGGLE_QUEUE: u32 = 1008;
const CMD_TOGGLE_PIN: u32 = 1009;
const CMD_CLEAR_TAG: u32 = 1010;
const CMD_NEW_TAG: u32 = 1011;
const CMD_DELETE: u32 = 1012;
const CMD_CLEAR_ALL: u32 = 1013;
const CMD_TAG_BASE: u32 = 2000;

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub fn show_clipboard_context_menu(
    hwnd: HWND,
    lang: &str,
    multi_active: bool,
    batch_active: bool,
    can_scroll_top: bool,
) -> Option<ClipboardContextChoice> {
    unsafe {
        let hmenu = CreatePopupMenu().ok()?;
        let add = |id: u32, text: String| {
            let w = to_wide(&text);
            let _ = AppendMenuW(hmenu, MF_STRING, id as usize, PCWSTR(w.as_ptr()));
        };
        add(CMD_MORE_CLEAR_ALL, tr(lang, "MenuClearAll").to_string());
        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
        add(
            CMD_MORE_MULTI_SELECT,
            format!(
                "{} {}",
                if multi_active { "✓" } else { " " },
                tr(lang, "TipMultiSelect")
            ),
        );
        add(
            CMD_MORE_EXTERNAL_BATCH,
            format!(
                "{} {}",
                if batch_active { "✓" } else { " " },
                tr(lang, "TipExternalBatch")
            ),
        );
        if can_scroll_top {
            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
            add(CMD_MORE_SCROLL_TOP, tr(lang, "BackToTop").to_string());
        }
        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
        add(CMD_MORE_SETTINGS, tr(lang, "SettingsTitle").to_string());
        add(CMD_MORE_EXIT, tr(lang, "MenuExit").to_string());

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenuEx(
            hmenu,
            (TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD).0,
            pt.x,
            pt.y,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = DestroyMenu(hmenu);

        match cmd {
            CMD_MORE_CLEAR_ALL => Some(ClipboardContextChoice::ClearAll),
            CMD_MORE_SETTINGS => Some(ClipboardContextChoice::OpenSettings),
            CMD_MORE_MULTI_SELECT => Some(ClipboardContextChoice::ToggleMultiSelect),
            CMD_MORE_EXTERNAL_BATCH => Some(ClipboardContextChoice::ToggleExternalBatch),
            CMD_MORE_SCROLL_TOP => Some(ClipboardContextChoice::ScrollToTop),
            CMD_MORE_EXIT => Some(ClipboardContextChoice::Exit),
            _ => None,
        }
    }
}

pub fn show_card_context_menu(
    hwnd: HWND,
    lang: &str,
    item: &ClipboardItem,
    tags: &[CustomTagItem],
    in_queue: bool,
    auto_mask: bool,
    is_revealed: bool,
) -> Option<CardMenuChoice> {
    unsafe {
        let hmenu = CreatePopupMenu().ok()?;
        let add = |id: u32, text: &str| {
            let w = to_wide(text);
            let _ = AppendMenuW(hmenu, MF_STRING, id as usize, PCWSTR(w.as_ptr()));
        };
        let sep = || {
            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
        };

        let meta = analyze_card_meta(&item.content, item.is_image(), item.is_file());
        let is_sens = !item.is_image()
            && !item.is_file()
            && auto_mask
            && inspect_and_mask(&item.content).is_sensitive;

        add(CMD_COPY, tr(lang, "MenuCopy"));
        if !item.is_image() && !item.is_file() {
            add(CMD_PASTE_PLAIN, tr(lang, "MenuPastePlainText"));
        }
        if meta.extracted_url.is_some() {
            add(CMD_OPEN_URL, tr(lang, "MenuOpenUrl"));
        }
        if meta.is_json {
            add(CMD_FORMAT_JSON, tr(lang, "MenuFormatJson"));
        }
        if item.is_image() {
            add(CMD_PIN_SCREEN, tr(lang, "MenuPinScreen"));
            add(CMD_OCR, tr(lang, "OcrExtractBtn"));
        }
        if is_sens {
            add(
                CMD_TOGGLE_MASK,
                if is_revealed {
                    tr(lang, "MenuToggleMaskHide")
                } else {
                    tr(lang, "MenuToggleMaskShow")
                },
            );
        }

        sep();
        add(
            CMD_TOGGLE_QUEUE,
            if in_queue {
                tr(lang, "MenuDequeue")
            } else {
                tr(lang, "MenuEnqueue")
            },
        );
        add(
            CMD_TOGGLE_PIN,
            if item.is_pinned {
                tr(lang, "MenuUnpin")
            } else {
                tr(lang, "MenuPin")
            },
        );

        // Tag submenu
        if let Ok(sub) = CreatePopupMenu() {
            for (idx, t) in tags.iter().enumerate() {
                let mark = if item.custom_tag == t.tag_name { "✓ " } else { "" };
                let label = to_wide(&format!("{mark}{}", t.tag_name));
                let _ = AppendMenuW(
                    sub,
                    MF_STRING,
                    (CMD_TAG_BASE + idx as u32) as usize,
                    PCWSTR(label.as_ptr()),
                );
            }
            if item.has_custom_tag() {
                let _ = AppendMenuW(sub, MF_SEPARATOR, 0, PCWSTR::null());
                let rm = to_wide(&tr_fmt1(lang, "TagRemoveItem", &item.custom_tag));
                let _ = AppendMenuW(sub, MF_STRING, CMD_CLEAR_TAG as usize, PCWSTR(rm.as_ptr()));
            }
            let _ = AppendMenuW(sub, MF_SEPARATOR, 0, PCWSTR::null());
            let nw = to_wide(tr(lang, "TagCreateNewMenu"));
            let _ = AppendMenuW(sub, MF_STRING, CMD_NEW_TAG as usize, PCWSTR(nw.as_ptr()));

            let sub_title = to_wide(tr(lang, "TagAssignBtnTip"));
            let _ = AppendMenuW(
                hmenu,
                MF_POPUP,
                sub.0 as usize,
                PCWSTR(sub_title.as_ptr()),
            );
        }

        sep();
        add(CMD_DELETE, tr(lang, "MenuDelete"));
        sep();
        add(CMD_CLEAR_ALL, tr(lang, "MenuClearAll"));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenuEx(
            hmenu,
            (TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD).0,
            pt.x,
            pt.y,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = DestroyMenu(hmenu);

        match cmd {
            0 => None,
            CMD_COPY => Some(CardMenuChoice::Copy),
            CMD_PASTE_PLAIN => Some(CardMenuChoice::PastePlain),
            CMD_OPEN_URL => Some(CardMenuChoice::OpenUrl),
            CMD_FORMAT_JSON => Some(CardMenuChoice::FormatJson),
            CMD_PIN_SCREEN => Some(CardMenuChoice::PinScreen),
            CMD_OCR => Some(CardMenuChoice::ExtractOcr),
            CMD_TOGGLE_MASK => Some(CardMenuChoice::ToggleMask),
            CMD_TOGGLE_QUEUE => Some(CardMenuChoice::ToggleQueue),
            CMD_TOGGLE_PIN => Some(CardMenuChoice::TogglePin),
            CMD_CLEAR_TAG => Some(CardMenuChoice::ClearTag),
            CMD_NEW_TAG => Some(CardMenuChoice::CreateNewTag),
            CMD_DELETE => Some(CardMenuChoice::Delete),
            CMD_CLEAR_ALL => Some(CardMenuChoice::ClearAll),
            n if n >= CMD_TAG_BASE => {
                let idx = (n - CMD_TAG_BASE) as usize;
                tags.get(idx).map(|t| CardMenuChoice::AssignTag(t.tag_name.clone()))
            }
            _ => None,
        }
    }
}

/// Compact right-click menu for a clipboard card: open in default browser (for URLs) and delete.
pub fn show_card_quick_menu(
    hwnd: HWND,
    lang: &str,
    item: &ClipboardItem,
) -> Option<CardMenuChoice> {
    unsafe {
        let Ok(hmenu) = CreatePopupMenu() else {
            return None;
        };
        let has_url =
            analyze_card_meta(&item.content, item.is_image(), item.is_file())
                .extracted_url
                .is_some();
        if has_url {
            let label = to_wide(tr(lang, "MenuOpenInBrowser"));
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                CMD_OPEN_URL as usize,
                PCWSTR(label.as_ptr()),
            );
        }
        let label = to_wide(tr(lang, "MenuDelete"));
        let _ = AppendMenuW(hmenu, MF_STRING, CMD_DELETE as usize, PCWSTR(label.as_ptr()));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenuEx(
            hmenu,
            (TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD).0,
            pt.x,
            pt.y,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = DestroyMenu(hmenu);
        match cmd {
            CMD_OPEN_URL if has_url => Some(CardMenuChoice::OpenUrl),
            CMD_DELETE => Some(CardMenuChoice::Delete),
            _ => None,
        }
    }
}

pub fn show_tag_assign_menu(
    hwnd: HWND,
    lang: &str,
    item: &ClipboardItem,
    tags: &[CustomTagItem],
) -> Option<CardMenuChoice> {
    unsafe {
        let hmenu = CreatePopupMenu().ok()?;
        for (idx, t) in tags.iter().enumerate() {
            let mark = if item.custom_tag == t.tag_name { "✓ " } else { "" };
            let label = to_wide(&format!("{mark}{}", t.tag_name));
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                (CMD_TAG_BASE + idx as u32) as usize,
                PCWSTR(label.as_ptr()),
            );
        }
        if item.has_custom_tag() {
            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
            let rm = to_wide(&tr_fmt1(lang, "TagRemoveItem", &item.custom_tag));
            let _ = AppendMenuW(hmenu, MF_STRING, CMD_CLEAR_TAG as usize, PCWSTR(rm.as_ptr()));
        }
        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
        let nw = to_wide(tr(lang, "TagCreateNewMenu"));
        let _ = AppendMenuW(hmenu, MF_STRING, CMD_NEW_TAG as usize, PCWSTR(nw.as_ptr()));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenuEx(
            hmenu,
            (TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD).0,
            pt.x,
            pt.y,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = DestroyMenu(hmenu);

        match cmd {
            0 => None,
            CMD_CLEAR_TAG => Some(CardMenuChoice::ClearTag),
            CMD_NEW_TAG => Some(CardMenuChoice::CreateNewTag),
            n if n >= CMD_TAG_BASE => {
                let idx = (n - CMD_TAG_BASE) as usize;
                tags.get(idx).map(|t| CardMenuChoice::AssignTag(t.tag_name.clone()))
            }
            _ => None,
        }
    }
}

pub fn show_tag_delete_menu(hwnd: HWND, lang: &str, tag_name: &str) -> bool {
    unsafe {
        let Ok(hmenu) = CreatePopupMenu() else {
            return false;
        };
        let label = to_wide(&tr_fmt1(lang, "TagDeleteMenu", tag_name));
        let _ = AppendMenuW(hmenu, MF_STRING, 1, PCWSTR(label.as_ptr()));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenuEx(
            hmenu,
            (TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD).0,
            pt.x,
            pt.y,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = DestroyMenu(hmenu);
        cmd == 1
    }
}

pub fn confirm_dialog(hwnd: HWND, title: &str, msg: &str) -> bool {
    unsafe {
        let t = to_wide(title);
        let m = to_wide(msg);
        MessageBoxW(
            hwnd,
            PCWSTR(m.as_ptr()),
            PCWSTR(t.as_ptr()),
            MB_YESNO | MB_ICONQUESTION,
        ) == IDYES
    }
}

unsafe fn pwstr_to_pathbuf(ps: PWSTR) -> Option<PathBuf> {
    if ps.is_null() {
        return None;
    }
    let mut len = 0usize;
    while *ps.0.add(len) != 0 {
        len += 1;
    }
    let s = String::from_utf16_lossy(std::slice::from_raw_parts(ps.0, len));
    CoTaskMemFree(Some(ps.0 as *const _));
    Some(PathBuf::from(s))
}

pub fn pick_folder(hwnd: HWND) -> Option<PathBuf> {
    unsafe {
        let dlg: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).ok()?;
        let opts = dlg.GetOptions().ok()?;
        dlg.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
            .ok()?;
        dlg.Show(hwnd).ok()?;
        let item = dlg.GetResult().ok()?;
        let ps = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        pwstr_to_pathbuf(ps)
    }
}

pub fn pick_open_file(hwnd: HWND, filter_name: &str, filter_spec: &str) -> Option<PathBuf> {
    unsafe {
        let dlg: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).ok()?;
        let opts = dlg.GetOptions().ok()?;
        dlg.SetOptions(opts | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
            .ok()?;
        let n = to_wide(filter_name);
        let s = to_wide(filter_spec);
        let filters = [COMDLG_FILTERSPEC {
            pszName: PCWSTR(n.as_ptr()),
            pszSpec: PCWSTR(s.as_ptr()),
        }];
        let _ = dlg.SetFileTypes(&filters);
        dlg.Show(hwnd).ok()?;
        let item = dlg.GetResult().ok()?;
        let ps = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        pwstr_to_pathbuf(ps)
    }
}

pub fn pick_open_files(hwnd: HWND, filter_name: &str, filter_spec: &str) -> Vec<PathBuf> {
    unsafe {
        let Ok(dlg): Result<IFileOpenDialog, _> =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)
        else {
            return Vec::new();
        };
        let Ok(opts) = dlg.GetOptions() else {
            return Vec::new();
        };
        if dlg
            .SetOptions(opts | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_ALLOWMULTISELECT)
            .is_err()
        {
            return Vec::new();
        }
        let n = to_wide(filter_name);
        let s = to_wide(filter_spec);
        let filters = [COMDLG_FILTERSPEC {
            pszName: PCWSTR(n.as_ptr()),
            pszSpec: PCWSTR(s.as_ptr()),
        }];
        let _ = dlg.SetFileTypes(&filters);
        if dlg.Show(hwnd).is_err() {
            return Vec::new();
        }
        let Ok(items): Result<IShellItemArray, _> = dlg.GetResults() else {
            return Vec::new();
        };
        let Ok(count) = items.GetCount() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for i in 0..count {
            if let Ok(item) = items.GetItemAt(i) {
                if let Ok(ps) = item.GetDisplayName(SIGDN_FILESYSPATH) {
                    if let Some(p) = pwstr_to_pathbuf(ps) {
                        out.push(p);
                    }
                }
            }
        }
        out
    }
}

pub fn pick_save_file(
    hwnd: HWND,
    default_name: &str,
    filter_name: &str,
    filter_spec: &str,
) -> Option<PathBuf> {
    unsafe {
        let dlg: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_ALL).ok()?;
        let opts = dlg.GetOptions().ok()?;
        dlg.SetOptions(opts | FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT)
            .ok()?;
        let n = to_wide(filter_name);
        let s = to_wide(filter_spec);
        let filters = [COMDLG_FILTERSPEC {
            pszName: PCWSTR(n.as_ptr()),
            pszSpec: PCWSTR(s.as_ptr()),
        }];
        let _ = dlg.SetFileTypes(&filters);
        let def = to_wide(default_name);
        let _ = dlg.SetFileName(PCWSTR(def.as_ptr()));
        dlg.Show(hwnd).ok()?;
        let item = dlg.GetResult().ok()?;
        let ps = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        pwstr_to_pathbuf(ps)
    }
}
