use copybox_core::i18n::{tr, tr_fmt1, tr_fmt2, tr_fmt3};
use copybox_core::sensitive::inspect_and_mask;
use copybox_core::models::{
    AppSettings, ClipboardItem, ACTION_MODULE_BAT_SCRIPTS, ACTION_MODULE_COMMON_TEXTS,
    ACTION_MODULE_CUSTOM_ACTIONS, ACTION_MODULE_HARDWARE, ACTION_MODULE_MEDIA,
    ACTION_MODULE_QUICK_APPS, ACTION_MODULE_QUICK_DIR, ACTION_MODULE_SCRATCHPAD,
    ACTION_MODULE_SYSTEM,
};
use copybox_core::theme::Rgba;

use crate::gfx::{Canvas, FontRole, RectF, TextAlign};
use crate::icons::{draw_icon, IconKind};
use crate::state::{ActiveOverlay, AppState, FocusedField, SidebarView, UiAction};
use crate::widgets::{
    draw_external_batch_bar, draw_icon_btn, draw_multi_select_bar, draw_pill_btn,
    draw_scrollbar, draw_segmented, draw_slider_row, draw_text_input, draw_toast, draw_toggle_row,
    draw_window_chrome, format_relative_time, multi_select_bar_height, RgbaAlphaExt, ThemeRuntime,
};

pub fn card_height_sidebar(item: &ClipboardItem) -> f32 {
    if item.is_image() {
        if item.has_ocr_text() {
            136.0
        } else {
            118.0
        }
    } else if copybox_core::card_meta::parse_color_swatch(&item.content).is_some() {
        80.0
    } else if item.is_code() {
        98.0
    } else {
        let lines = item.content.lines().count();
        if lines >= 3 || item.content.chars().count() > 86 {
            92.0
        } else if lines == 2 || item.content.chars().count() > 38 {
            76.0
        } else {
            66.0
        }
    }
}

pub fn render_sidebar(
    c: &mut Canvas<'_>,
    st: &mut AppState,
    dip_w: f32,
    dip_h: f32,
    hover_pt: Option<(f32, f32)>,
) {
    st.hit_zones.clear();
    st.hit_clip_stack.clear();
    st.hovered_card_idx = None;
    st.hovered_card_rect = None;
    let th = ThemeRuntime::from_state(st);
    let bounds = RectF::new(0.0, 0.0, dip_w, dip_h);

    draw_window_chrome(c, st, &th, bounds, 0.0);

    // Unified top navigation: clipboard / actions / settings.
    let header_h = 34.0;
    let header_r = RectF::new(0.0, 0.0, dip_w, header_h);
    c.fill_rect(header_r, th.header_bg);
    c.draw_line(0.0, header_h - 0.5, dip_w, header_h - 0.5, 1.0, th.border);
    st.push_hit(header_r, UiAction::DragWindowHeader, false);

    let lang = st.lang().to_string();

    let nav_x = 10.0;
    let nav_y = 5.0;
    let nav_h = header_h - 10.0;
    let nav_w = 60.0;
    let nav_gap = 2.0;
    let tabs = [
        (SidebarView::Clipboard, tr(&lang, "SidebarClipboard")),
        (SidebarView::Actions, tr(&lang, "SidebarActions")),
    ];
    for (i, (view, label)) in tabs.into_iter().enumerate() {
        let r = RectF::new(nav_x + i as f32 * (nav_w + nav_gap), nav_y, nav_w, nav_h);
        let active = st.sidebar_view == view;
        let hov = hover_pt.map(|(hx, hy)| r.contains(hx, hy)).unwrap_or(false);
        if active {
            c.fill_rounded_gradient(r, 7.0, th.accent_start, th.accent_end);
        } else if hov {
            c.fill_rounded(r, 7.0, th.card_hover);
        }
        c.draw_text(
            label,
            r,
            FontRole::Ui105,
            if active {
                th.on_accent
            } else if hov {
                th.text_primary
            } else {
                th.text_secondary
            },
            TextAlign::Center,
            true,
        );
        st.push_hit(r, UiAction::SwitchTab(view), true);
    }

    if st.sidebar_view == SidebarView::Settings {
        // Window utilities stay on the right of the settings nav.
        let util_s = 20.0;
        let util_y = 7.0;
        let util_gap = 6.0;
        let pin_r = RectF::new(dip_w - 14.0 - util_s, util_y, util_s, util_s);
        let thm_r = RectF::new(pin_r.x - util_gap - util_s, util_y, util_s, util_s);
        let lan_r = RectF::new(thm_r.x - util_gap - util_s, util_y, util_s, util_s);
        draw_icon_btn(
            c,
            st,
            &th,
            lan_r,
            IconKind::Phone,
            st.lan_server.is_some(),
            false,
            hover_pt.map(|(x, y)| lan_r.contains(x, y)).unwrap_or(false),
            UiAction::ToggleLanOverlay,
        );
        draw_icon_btn(
            c,
            st,
            &th,
            thm_r,
            if th.spec.is_light { IconKind::Moon } else { IconKind::Sun },
            false,
            false,
            hover_pt.map(|(x, y)| thm_r.contains(x, y)).unwrap_or(false),
            UiAction::QuickToggleTheme,
        );
        draw_icon_btn(
            c,
            st,
            &th,
            pin_r,
            IconKind::Pin,
            st.is_pinned,
            false,
            hover_pt.map(|(x, y)| pin_r.contains(x, y)).unwrap_or(false),
            UiAction::TogglePinWindow,
        );
    } else {
        let bs = 22.0;
        let btn_y = 6.0;
        let pin_r = RectF::new(dip_w - 14.0 - bs, btn_y, bs, bs);
        draw_icon_btn(
            c,
            st,
            &th,
            pin_r,
            IconKind::Pin,
            st.is_pinned,
            false,
            hover_pt.map(|(x, y)| pin_r.contains(x, y)).unwrap_or(false),
            UiAction::TogglePinWindow,
        );
    }

    // Footer (30px)
    let footer_h = 30.0;
    let footer_r = RectF::new(0.0, dip_h - footer_h, dip_w, footer_h);
    let content_r = RectF::new(0.0, header_h, dip_w, (dip_h - header_h - footer_h).max(40.0));

    match st.sidebar_view {
        SidebarView::Clipboard => draw_sidebar_clipboard(c, st, &th, content_r, hover_pt),
        SidebarView::Actions => draw_sidebar_actions(c, st, &th, content_r, hover_pt),
        SidebarView::Settings => draw_settings_content(c, st, &th, content_r, hover_pt),
    }

    // Footer: status on the left, version + settings entry on the right.
    c.fill_rect(footer_r, th.header_bg);
    c.draw_line(0.0, footer_r.y + 0.5, dip_w, footer_r.y + 0.5, 1.0, th.border);
    let status = format!("{} 条 · {}", st.cards.len(), st.memory_text);
    let status_w = c.gfx.measure_text_width(&status, FontRole::Ui105) + 12.0;
    let status_r = RectF::new(14.0, footer_r.y + 4.0, status_w, footer_h - 8.0);
    let status_h = hover_pt.map(|(x, y)| status_r.contains(x, y)).unwrap_or(false);
    if status_h {
        c.fill_rounded(status_r, 4.0, th.card_hover);
    }
    c.draw_text(
        &status,
        status_r,
        FontRole::Ui105,
        if status_h { th.accent } else { th.text_secondary },
        TextAlign::Left,
        true,
    );
    st.push_hit(status_r, UiAction::TrimMemoryNow, true);

    let settings_s = 22.0;
    let settings_r = RectF::new(
        dip_w - 14.0 - settings_s,
        footer_r.y + 4.0,
        settings_s,
        footer_h - 8.0,
    );
    let settings_hov = hover_pt
        .map(|(x, y)| settings_r.contains(x, y))
        .unwrap_or(false);
    draw_icon_btn(
        c,
        st,
        &th,
        settings_r,
        IconKind::Settings,
        st.sidebar_view == SidebarView::Settings,
        false,
        settings_hov,
        UiAction::OpenSettings,
    );

    let ver_badge = format!("v{}", copybox_core::APP_VERSION);
    let ver_w = c.gfx.measure_text_width(&ver_badge, FontRole::Mono10) + 6.0;
    let ver_r = RectF::new(settings_r.x - 6.0 - ver_w, footer_r.y, ver_w, footer_h);
    c.draw_text(
        &ver_badge,
        ver_r,
        FontRole::Mono10,
        th.text_tertiary,
        TextAlign::Right,
        true,
    );

    // Modals / Overlays
    draw_active_overlay(c, st, &th, bounds, hover_pt);

    // Floating Toast
    draw_toast(c, st, &th, bounds);
}

fn draw_sidebar_filter_pills(
    c: &mut Canvas<'_>,
    st: &mut AppState,
    th: &ThemeRuntime,
    area: RectF,
    y: f32,
    hover_pt: Option<(f32, f32)>,
) -> f32 {
    let lang = st.lang().to_string();
    let built_ins = [
        ("all", tr(&lang, "SidebarFilterAll").to_string()),
        ("text", tr(&lang, "SidebarFilterText").to_string()),
        ("image", tr(&lang, "SidebarFilterImage").to_string()),
        ("code", tr(&lang, "SidebarFilterCode").to_string()),
        ("link", tr(&lang, "SidebarFilterLink").to_string()),
        ("pinned", tr(&lang, "SidebarFilterPinned").to_string()),
    ];
    let active_cat = st.active_category.clone();
    let mut x = area.x + 14.0;
    let h = 22.0;
    let btn_w = 24.0;
    let btn_x = area.x + area.w - 14.0 - btn_w;
    for (cat_id, label) in built_ins {
        let pw = (c.gfx.measure_text_width(&label, FontRole::Ui10) + 18.0).max(40.0);
        if x + pw > btn_x - 4.0 {
            break;
        }
        let r = RectF::new(x, y, pw, h);
        let hov = hover_pt.map(|(hx, hy)| r.contains(hx, hy)).unwrap_or(false);
        draw_pill_btn(
            c,
            st,
            th,
            r,
            &label,
            active_cat == cat_id,
            false,
            false,
            hov,
            UiAction::SelectCategory(cat_id.to_string()),
        );
        x += pw + 6.0;
    }
    let multi_r = RectF::new(btn_x, y, btn_w, h);
    let multi_active = st.multi_select_mode || !st.selected_card_ids.is_empty();
    let multi_hov = hover_pt
        .map(|(hx, hy)| multi_r.contains(hx, hy))
        .unwrap_or(false);
    draw_icon_btn(
        c,
        st,
        th,
        multi_r,
        IconKind::CheckSquare,
        multi_active,
        false,
        multi_hov,
        UiAction::ToggleMultiSelectMode,
    );
    h
}

fn compact_line(text: &str) -> String {
    text.replace(['\r', '\n', '\t'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn ellipsize(c: &Canvas<'_>, text: &str, max_w: f32, role: FontRole) -> String {
    let flat = compact_line(text);
    if c.gfx.measure_text_width(&flat, role) <= max_w {
        return flat;
    }
    let mut out = String::new();
    for ch in flat.chars() {
        let next = format!("{out}{ch}…");
        if c.gfx.measure_text_width(&next, role) > max_w {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

pub(crate) fn quick_dir_display_label(alias: &str, path: &str) -> String {
    let alias = alias.trim();
    if !alias.is_empty() {
        alias.to_string()
    } else {
        path.trim().to_string()
    }
}

fn sidebar_clip_card_height(item: &ClipboardItem) -> f32 {
    if item.is_image() {
        74.0
    } else if copybox_core::card_meta::parse_color_swatch(&item.content).is_some() {
        60.0
    } else if item.is_code() {
        54.0
    } else {
        52.0
    }
}

fn draw_sidebar_clip_card(
    c: &mut Canvas<'_>,
    st: &mut AppState,
    th: &ThemeRuntime,
    rect: RectF,
    idx: usize,
    hover_pt: Option<(f32, f32)>,
) {
    let item = match st.cards.get(idx) {
        Some(it) => it.clone(),
        None => return,
    };
    let lang = st.lang().to_string();
    let is_hovered = hover_pt.map(|(x, y)| rect.contains(x, y)).unwrap_or(false);
    if is_hovered {
        st.hovered_card_idx = Some(idx);
        st.hovered_card_rect = Some(rect);
    }
    let multi_pos = st.multi_select_position(item.id);
    let selected = st.selected_index == idx || multi_pos.is_some();
    let border = if selected || is_hovered {
        th.accent.with_alpha_override(190)
    } else if item.is_pinned {
        th.accent
    } else {
        th.border
    };
    c.fill_rounded(rect, 10.0, if is_hovered { th.card_hover } else { th.card_bg });
    c.stroke_rounded(rect.inset(0.5), 10.0, 1.0, border);
    st.push_card_hit(rect, idx);

    let pad = 12.0;
    let top_y = rect.y + 7.0;
    let rel = format_relative_time(&lang, &item);
    let meta = if st.settings_mgr.settings.show_source_app_on_card && !item.source_app.is_empty() {
        format!("{rel} · 来自 {}", item.source_app)
    } else {
        rel
    };
    let meta_x = rect.x + pad;
    c.draw_text(
        &meta,
        RectF::new(meta_x, top_y, rect.w * 0.60 - (meta_x - rect.x - pad), 14.0),
        FontRole::Ui10,
        th.text_tertiary,
        TextAlign::Left,
        true,
    );

    let (tag, tag_col) = if item.is_code() {
        ("代码".to_string(), th.accent_start)
    } else if item.is_image() {
        ("图片".to_string(), th.accent_end)
    } else if copybox_core::card_meta::parse_color_swatch(&item.content).is_some() {
        ("颜色".to_string(), th.amber)
    } else if copybox_core::card_meta::extract_single_line_url(&item.content).is_some() {
        ("链接".to_string(), th.accent_end)
    } else if !item.custom_tag.is_empty() {
        (item.custom_tag.clone(), th.accent)
    } else {
        ("文本".to_string(), th.accent_end)
    };
    let tag_w = (c.gfx.measure_text_width(&tag, FontRole::Ui10) + 12.0).min(76.0);
    let tag_r = RectF::new(rect.x + rect.w - pad - tag_w, top_y - 1.0, tag_w, 16.0);
    c.fill_rounded(tag_r, 9.0, tag_col.with_alpha_override(34));
    c.draw_text(
        &tag,
        tag_r,
        FontRole::Ui10,
        tag_col,
        TextAlign::Center,
        true,
    );

    let display = if st.settings_mgr.settings.auto_mask_sensitive_data
        && !st.revealed_masks.contains(&item.id)
    {
        let ins = inspect_and_mask(&item.content);
        if ins.is_sensitive {
            ins.masked_text
        } else {
            item.content.clone()
        }
    } else {
        item.content.clone()
    };

    let body_y = rect.y + 26.0;
    let body_h = (rect.y + rect.h - 8.0 - body_y).max(18.0);
    let body = RectF::new(rect.x + pad, body_y, rect.w - pad * 2.0 - 28.0, body_h);

    if item.is_image() {
        let thumb_w = 40.0;
        let thumb = RectF::new(body.x, body.y, thumb_w, body.h.min(40.0));
        c.fill_rounded(thumb, 8.0, th.input_bg);
        let _ = c.draw_image_fit(&item.full_image_path, thumb.inset(2.0), 420);
        let note = if item.has_ocr_text() {
            item.ocr_text.clone()
        } else {
            item.summary.clone()
        };
        let note_w = body.w - thumb_w - 10.0;
        let note = ellipsize(c, &note, note_w, FontRole::Ui105);
        c.draw_text(
            &note,
            RectF::new(thumb.x + thumb_w + 10.0, body.y + 2.0, note_w, 18.0),
            FontRole::Ui105,
            th.text_secondary,
            TextAlign::Left,
            true,
        );
    } else if let Some(color) = copybox_core::card_meta::parse_color_swatch(&item.content) {
        let sw = 26.0;
        let swatch = RectF::new(body.x, body.y + (body.h - sw) * 0.5, sw, sw);
        c.fill_rounded(swatch, 9.0, color);
        c.stroke_rounded(swatch.inset(0.5), 9.0, 1.0, th.border);
        let txt = ellipsize(c, &display, body.w - sw - 10.0, FontRole::Ui12);
        c.draw_text(
            &txt,
            RectF::new(swatch.x + sw + 10.0, body.y + 1.0, body.w - sw - 10.0, 20.0),
            FontRole::Ui12,
            th.text_primary,
            TextAlign::Left,
            true,
        );
    } else if item.is_code() {
        c.fill_rounded(body, 8.0, th.code_bg);
        let txt = ellipsize(c, &display, body.w - 12.0, FontRole::Mono11);
        c.draw_text(
            &txt,
            RectF::new(body.x + 6.0, body.y + 1.0, body.w - 12.0, 18.0),
            FontRole::Mono11,
            th.text_primary,
            TextAlign::Left,
            true,
        );
    } else {
        let txt = ellipsize(c, &display, body.w, FontRole::Ui12);
        c.draw_text(
            &txt,
            RectF::new(body.x, body.y + 1.0, body.w, 20.0),
            FontRole::Ui12,
            th.text_primary,
            TextAlign::Left,
            true,
        );
    }

    // Single fixed pin button at bottom-right; copy on double-click, delete via right-click.
    let pin_r = RectF::new(rect.x + rect.w - pad - 24.0, rect.y + rect.h - 26.0, 24.0, 20.0);
    draw_icon_btn(
        c,
        st,
        th,
        pin_r,
        IconKind::Pin,
        item.is_pinned,
        false,
        hover_pt.map(|(x, y)| pin_r.contains(x, y)).unwrap_or(false),
        UiAction::CardTogglePin(item.id),
    );
}

fn draw_sidebar_clipboard(
    c: &mut Canvas<'_>,
    st: &mut AppState,
    th: &ThemeRuntime,
    area: RectF,
    hover_pt: Option<(f32, f32)>,
) {
    let lang = st.lang().to_string();
    let pad = 14.0;
    let mut y = area.y + 10.0;

    // Search capsule is hidden until Ctrl+F (or Ctrl+K); keeps the default view compact.
    if st.search_visible || !st.search_input.text.is_empty() {
        let search_h = 34.0;
        let search_r = RectF::new(area.x + pad, y, (area.w - pad * 2.0).max(110.0), search_h);
        let search_state = st.search_input.clone();
        draw_text_input(
            c,
            st,
            th,
            search_r,
            FocusedField::Search,
            &search_state,
            tr(&lang, "SidebarSearchPlaceholderFull"),
            Some(IconKind::Search),
            false,
        );
        if search_state.text.is_empty() {
            c.draw_text(
                "Ctrl+F",
                RectF::new(search_r.x + search_r.w - 52.0, search_r.y, 42.0, search_h),
                FontRole::Ui10,
                th.text_tertiary,
                TextAlign::Right,
                true,
            );
        } else {
            let clr_r = RectF::new(search_r.x + search_r.w - 26.0, search_r.y + 6.0, 16.0, 20.0);
            let h = hover_pt.map(|(x, y)| clr_r.contains(x, y)).unwrap_or(false);
            draw_icon_btn(c, st, th, clr_r, IconKind::Close, false, false, h, UiAction::ClearSearch);
        }
        y += search_h + 8.0;
    }

    // Fixed prototype filters: 全部 / 文本 / 图片 / 代码 / 收藏.
    y += draw_sidebar_filter_pills(c, st, th, area, y, hover_pt) + 8.0;

    // Recent count + sort hint line.
    let recent = tr_fmt1(&lang, "ClipboardRecent", st.cards.len());
    c.draw_text(
        &recent,
        RectF::new(area.x + pad, y, area.w * 0.55, 14.0),
        FontRole::Ui10,
        th.text_tertiary,
        TextAlign::Left,
        true,
    );
    let top_r = RectF::new(
        area.x + area.w * 0.55,
        y - 2.0,
        area.w * 0.45 - pad,
        18.0,
    );
    let scrolled = st.list_scroll_y > 0.5;
    let top_hov = hover_pt
        .map(|(hx, hy)| top_r.contains(hx, hy))
        .unwrap_or(false);
    let top_label = if scrolled {
        tr(&lang, "BackToTop")
    } else {
        tr(&lang, "ClipboardSortTime")
    };
    c.draw_text(
        top_label,
        top_r,
        FontRole::Ui10,
        if scrolled && top_hov {
            th.accent
        } else if scrolled {
            th.text_secondary
        } else {
            th.text_tertiary
        },
        TextAlign::Right,
        true,
    );
    if scrolled {
        st.push_hit(top_r, UiAction::ScrollListToTop, true);
    }
    y += 20.0;

    // External Batch Copy active status banner
    if st.external_batch_active {
        let eb_h = 32.0;
        let eb_r = RectF::new(area.x + pad, y, area.w - pad * 2.0, eb_h);
        draw_external_batch_bar(c, st, th, eb_r, hover_pt);
        y += eb_h + 8.0;
    }

    // In-app Multi-Select action bar
    if st.multi_select_mode || !st.selected_card_ids.is_empty() {
        let bar_w = area.w - pad * 2.0;
        let ms_h = multi_select_bar_height(bar_w);
        let ms_r = RectF::new(area.x + pad, y, bar_w, ms_h);
        draw_multi_select_bar(c, st, th, ms_r, hover_pt);
        y += ms_h + 8.0;
    }

    // Paste Queue bar
    if !st.paste_queue.is_empty() {
        let q_h = 30.0;
        let q_r = RectF::new(area.x + pad, y, area.w - pad * 2.0, q_h);
        c.fill_rounded(q_r, 7.0, th.accent_soft);
        c.stroke_rounded(q_r.inset(0.5), 7.0, 1.0, th.accent.with_alpha_override(90));
        let q_lbl = tr_fmt1(&lang, "QueueCount", st.paste_queue.len());
        c.draw_text(
            &q_lbl,
            RectF::new(q_r.x + 10.0, q_r.y, 110.0, q_h),
            FontRole::Ui115Med,
            th.accent,
            TextAlign::Left,
            true,
        );
        let next_r = RectF::new(q_r.x + q_r.w - 108.0, q_r.y + 4.0, 58.0, 22.0);
        let clr_r = RectF::new(q_r.x + q_r.w - 46.0, q_r.y + 4.0, 40.0, 22.0);
        draw_pill_btn(
            c,
            st,
            th,
            next_r,
            tr(&lang, "QueuePasteNext"),
            false,
            true,
            false,
            hover_pt.map(|(x, y)| next_r.contains(x, y)).unwrap_or(false),
            UiAction::PasteNextQueue,
        );
        draw_pill_btn(
            c,
            st,
            th,
            clr_r,
            tr(&lang, "QueueClear"),
            false,
            false,
            false,
            hover_pt.map(|(x, y)| clr_r.contains(x, y)).unwrap_or(false),
            UiAction::ClearQueue,
        );
        y += q_h + 8.0;
    }

    // Virtualized card list with prototype-style cards.
    let list_r = RectF::new(area.x, y, area.w, (area.y + area.h - y).max(40.0));
    let gap = 8.0;
    let total_h: f32 = st
        .cards
        .iter()
        .map(|it| sidebar_clip_card_height(it) + gap)
        .sum::<f32>()
        + 10.0;
    st.list_max_scroll = (total_h - list_r.h).max(0.0);
    st.list_scroll_y = st.list_scroll_y.clamp(0.0, st.list_max_scroll);

    c.push_clip(list_r);
    st.push_hit_clip(list_r);
    let mut cur_y = list_r.y + 2.0 - st.list_scroll_y;
    let card_w = list_r.w - pad * 2.0;
    for idx in 0..st.cards.len() {
        let ch = sidebar_clip_card_height(&st.cards[idx]);
        let next_y = cur_y + ch + gap;
        if cur_y + ch >= list_r.y - 20.0 && cur_y <= list_r.y + list_r.h + 20.0 {
            draw_sidebar_clip_card(
                c,
                st,
                th,
                RectF::new(list_r.x + pad, cur_y, card_w, ch),
                idx,
                hover_pt,
            );
        }
        cur_y = next_y;
    }
    st.pop_hit_clip();
    c.pop_clip();
    draw_scrollbar(c, th, list_r, st.list_scroll_y, st.list_max_scroll);
}

pub fn draw_category_pills(
    c: &Canvas<'_>,
    st: &mut AppState,
    th: &ThemeRuntime,
    area: RectF,
    hover_pt: Option<(f32, f32)>,
) {
    let lang = st.lang().to_string();
    let built_ins = [
        ("all", tr(&lang, "SidebarFilterAll").to_string()),
        ("text", tr(&lang, "SidebarFilterText").to_string()),
        ("image", tr(&lang, "SidebarFilterImage").to_string()),
        ("code", tr(&lang, "SidebarFilterCode").to_string()),
        ("link", tr(&lang, "SidebarFilterLink").to_string()),
        ("pinned", tr(&lang, "SidebarFilterPinned").to_string()),
    ];
    let tags: Vec<String> = st.custom_tags.iter().map(|t| t.tag_name.clone()).collect();
    let active_cat = st.active_category.clone();

    let btn_w = 24.0;
    let btn_gap = 4.0;
    let right_w = btn_w * 2.0 + btn_gap;
    let clip_area = RectF::new(area.x, area.y, (area.w - right_w - 4.0).max(40.0), area.h);
    c.push_clip(clip_area);
    st.push_hit_clip(clip_area);
    let mut x = clip_area.x - st.pills_scroll_x;
    for (cat_id, label) in built_ins {
        let pw = (c.gfx.measure_text_width(&label, FontRole::Ui115) + 18.0).max(40.0);
        let r = RectF::new(x, clip_area.y, pw, clip_area.h);
        if r.x + r.w >= clip_area.x && r.x <= clip_area.x + clip_area.w {
            let hov = hover_pt
                .filter(|&(hx, hy)| clip_area.contains(hx, hy))
                .map(|(hx, hy)| r.contains(hx, hy))
                .unwrap_or(false);
            draw_pill_btn(
                c,
                st,
                th,
                r,
                &label,
                active_cat == cat_id,
                false,
                false,
                hov,
                UiAction::SelectCategory(cat_id.to_string()),
            );
        }
        x += pw + 5.0;
    }

    for tag_name in tags {
        let cat_key = format!("tag:{tag_name}");
        let pw = (c.gfx.measure_text_width(&tag_name, FontRole::Ui115) + 18.0).clamp(42.0, 110.0);
        let r = RectF::new(x, clip_area.y, pw, clip_area.h);
        if r.x + r.w >= clip_area.x && r.x <= clip_area.x + clip_area.w {
            let hov = hover_pt
                .filter(|&(hx, hy)| clip_area.contains(hx, hy))
                .map(|(hx, hy)| r.contains(hx, hy))
                .unwrap_or(false);
            draw_pill_btn(
                c,
                st,
                th,
                r,
                &tag_name,
                active_cat == cat_key,
                false,
                false,
                hov,
                UiAction::SelectCategory(cat_key),
            );
        }
        x += pw + 5.0;
    }
    // Real scrollable range: only allow horizontal scroll when pills actually overflow.
    // Prevents the leftmost "All" pill from being scrolled out of view when there are
    // too few categories to fill the row (previously clamped to a hard-coded 320px).
    let content_w = x - clip_area.x + st.pills_scroll_x;
    st.pills_max_scroll = (content_w - clip_area.w).max(0.0);
    if st.pills_scroll_x > st.pills_max_scroll {
        st.pills_scroll_x = st.pills_max_scroll;
    }
    st.pop_hit_clip();
    c.pop_clip();

    // Add-group and batch-select buttons on the right edge (always accessible)
    let multi_r = RectF::new(area.x + area.w - btn_w, area.y, btn_w, area.h);
    let plus_r = RectF::new(multi_r.x - btn_gap - btn_w, area.y, btn_w, area.h);
    let plus_hov = hover_pt
        .map(|(hx, hy)| plus_r.contains(hx, hy))
        .unwrap_or(false);
    draw_icon_btn(
        c,
        st,
        th,
        plus_r,
        IconKind::Plus,
        false,
        false,
        plus_hov,
        UiAction::OpenAddTagOverlay,
    );
    let multi_active = st.multi_select_mode || !st.selected_card_ids.is_empty();
    let multi_hov = hover_pt
        .map(|(hx, hy)| multi_r.contains(hx, hy))
        .unwrap_or(false);
    draw_icon_btn(
        c,
        st,
        th,
        multi_r,
        IconKind::CheckSquare,
        multi_active,
        false,
        multi_hov,
        UiAction::ToggleMultiSelectMode,
    );
}

fn action_module_labels(
    settings: &AppSettings,
    lang: &str,
    include_hidden: bool,
    short: bool,
) -> Vec<(String, &'static str)> {
    settings
        .normalized_action_module_order()
        .iter()
        .filter(|id| include_hidden || settings.action_module_visible(id))
        .map(|id| {
            let (label, module_id) = match id.as_str() {
                ACTION_MODULE_MEDIA => (
                    if short { "ActionTabMedia" } else { "ActionModuleMedia" },
                    ACTION_MODULE_MEDIA,
                ),
                ACTION_MODULE_SCRATCHPAD => (
                    if short { "ActionTabScratchpad" } else { "ScratchpadTitle" },
                    ACTION_MODULE_SCRATCHPAD,
                ),
                ACTION_MODULE_QUICK_APPS => (
                    if short { "ActionTabQuickApps" } else { "ActionModuleQuickApps" },
                    ACTION_MODULE_QUICK_APPS,
                ),
                ACTION_MODULE_QUICK_DIR => (
                    if short { "ActionTabQuickDir" } else { "ActionModuleQuickDir" },
                    ACTION_MODULE_QUICK_DIR,
                ),
                ACTION_MODULE_SYSTEM => (
                    if short { "ActionTabSystem" } else { "ActionModuleSystem" },
                    ACTION_MODULE_SYSTEM,
                ),
                ACTION_MODULE_HARDWARE => (
                    if short { "ActionTabHardware" } else { "ActionModuleHardware" },
                    ACTION_MODULE_HARDWARE,
                ),
                ACTION_MODULE_CUSTOM_ACTIONS => (
                    if short { "ActionTabCustomActions" } else { "ActionModuleCustomActions" },
                    ACTION_MODULE_CUSTOM_ACTIONS,
                ),
                ACTION_MODULE_BAT_SCRIPTS => (
                    if short { "ActionTabBatScripts" } else { "ActionModuleBatScripts" },
                    ACTION_MODULE_BAT_SCRIPTS,
                ),
                _ => (
                    if short { "ActionTabCommonTexts" } else { "ActionModuleCommonTexts" },
                    ACTION_MODULE_COMMON_TEXTS,
                ),
            };
            (tr(lang, label).to_string(), module_id)
        })
        .collect()
}

fn draw_module_tab(
    c: &Canvas<'_>,
    st: &mut AppState,
    th: &ThemeRuntime,
    rect: RectF,
    label: &str,
    active: bool,
    hovered: bool,
    action: UiAction,
) {
    let (bg, border, fg) = if active {
        (th.accent_soft, th.accent.with_alpha_override(115), th.accent)
    } else if hovered {
        (th.card_hover, th.border, th.text_primary)
    } else {
        (th.card_bg, th.border, th.text_secondary)
    };
    c.fill_rounded(rect, 6.0, bg);
    c.stroke_rounded(rect.inset(0.5), 6.0, 1.0, border);
    let text_rect = RectF::new(rect.x + 4.0, rect.y, (rect.w - 8.0).max(4.0), rect.h);
    c.draw_text(
        label,
        text_rect,
        FontRole::Ui105,
        fg,
        TextAlign::Center,
        true,
    );
    st.push_hit(rect, action, true);
}

fn draw_sidebar_actions(
    c: &Canvas<'_>,
    st: &mut AppState,
    th: &ThemeRuntime,
    area: RectF,
    hover_pt: Option<(f32, f32)>,
) {
    let lang = st.lang().to_string();
    let pad = 14.0;
    let w = area.w - pad * 2.0;

    // Sticky module tabs: short labels in 1-2 evenly sized rows so every module is visible.
    let tabs_y = area.y + 6.0;
    let tab_h = 22.0;
    let gap = 4.0;
    let manage_w = 44.0;
    let manage_r = RectF::new(area.x + area.w - pad - manage_w, tabs_y, manage_w, tab_h);
    let tabs_x = area.x + pad;
    let tabs_w = (manage_r.x - 6.0 - tabs_x).max(60.0);

    let tabs = action_module_labels(&st.settings_mgr.settings, &lang, false, true);
    let selected_module = if tabs
        .iter()
        .any(|(_, module_id)| *module_id == st.active_action_module)
    {
        st.active_action_module.clone()
    } else {
        tabs.first().map(|(_, id)| id.to_string()).unwrap_or_default()
    };
    st.active_action_module = selected_module.clone();

    let rows = if tabs.len() <= 5 { 1 } else { 2 };
    let cols = ((tabs.len() + rows - 1) / rows).max(1);
    let cell_w = ((tabs_w - gap * (cols - 1) as f32) / cols as f32)
        .max(32.0)
        .min(96.0);
    for (i, (label, module_id)) in tabs.iter().enumerate() {
        let row = i / cols;
        let col = i % cols;
        let r = RectF::new(
            tabs_x + col as f32 * (cell_w + gap),
            tabs_y + row as f32 * (tab_h + gap),
            cell_w,
            tab_h,
        );
        let hov = hover_pt.map(|(x, y)| r.contains(x, y)).unwrap_or(false);
        draw_module_tab(
            c,
            st,
            th,
            r,
            label,
            selected_module == *module_id,
            hov,
            UiAction::SelectActionModule(module_id.to_string()),
        );
    }
    let tabs_total_h = rows as f32 * tab_h + (rows - 1) as f32 * gap;

    draw_pill_btn(
        c,
        st,
        th,
        manage_r,
        tr(&lang, "ActionsManageModulesShort"),
        false,
        false,
        false,
        hover_pt.map(|(x, y)| manage_r.contains(x, y)).unwrap_or(false),
        UiAction::OpenActionsModulesOverlay,
    );

    let content_top = tabs_y + tabs_total_h + 8.0;
    let content_h = (area.y + area.h - content_top).max(40.0);
    let content_clip = RectF::new(area.x, content_top, area.w, content_h);
    c.push_clip(content_clip);
    st.push_hit_clip(content_clip);
    let start_y = content_top - st.actions_scroll_y;
    let mut y = start_y;

    let module_order = st.settings_mgr.settings.normalized_action_module_order();
    for module_id in module_order {
        if st.active_action_module != module_id {
            continue;
        }
        // Module: Quick launch apps
        if module_id == ACTION_MODULE_QUICK_APPS
            && st.settings_mgr.settings.action_module_visible(ACTION_MODULE_QUICK_APPS)
        {
            c.draw_text(
                tr(&lang, "QuickAppsTitle"),
                RectF::new(area.x + pad + 2.0, y, w - 88.0, 24.0),
                FontRole::Ui105,
                th.text_secondary,
                TextAlign::Left,
                true,
            );
            let add_r = RectF::new(area.x + pad + w - 84.0, y, 84.0, 24.0);
            draw_pill_btn(
                c,
                st,
                th,
                add_r,
                tr(&lang, "QuickAppsAdd"),
                false,
                false,
                false,
                hover_pt.map(|(x, y)| add_r.contains(x, y)).unwrap_or(false),
                UiAction::QuickAppPickFiles,
            );
            y += 30.0;

            let apps = st.settings_mgr.settings.quick_apps.clone();
            if apps.is_empty() {
                c.draw_text(
                    tr(&lang, "QuickAppsEmpty"),
                    RectF::new(area.x + pad + 2.0, y + 2.0, w - 4.0, 22.0),
                    FontRole::Ui10,
                    th.text_tertiary,
                    TextAlign::Left,
                    true,
                );
                y += 30.0;
            } else {
                let avail_h = (area.y + area.h - y - 8.0).max(20.0);
                let avail_r = RectF::new(area.x, y, area.w, avail_h);
                c.push_clip(avail_r);
                st.push_hit_clip(avail_r);
                for (i, app) in apps.iter().enumerate() {
                    let row_r = RectF::new(area.x + pad, y, w, 40.0);
                    if row_r.y + row_r.h > area.y + area.h {
                        break;
                    }
                    let hov = hover_pt.map(|(x, y)| row_r.contains(x, y)).unwrap_or(false);
                    c.fill_rounded(row_r, 10.0, if hov { th.card_hover } else { th.card_bg });
                    c.stroke_rounded(row_r.inset(0.5), 10.0, 1.0, th.border);
                    c.draw_text(
                        &app.name,
                        RectF::new(row_r.x + 12.0, row_r.y + 3.0, row_r.w - 84.0, 18.0),
                        FontRole::Ui115Med,
                        th.text_primary,
                        TextAlign::Left,
                        true,
                    );
                    c.draw_text(
                        &app.path,
                        RectF::new(row_r.x + 12.0, row_r.y + 21.0, row_r.w - 84.0, 15.0),
                        FontRole::Ui10,
                        th.text_tertiary,
                        TextAlign::Left,
                        true,
                    );
                    if !app.hotkey.is_empty() {
                        c.draw_text(
                            &app.hotkey,
                            RectF::new(row_r.x + row_r.w - 132.0, row_r.y + 3.0, 74.0, 17.0),
                            FontRole::Mono10,
                            th.text_secondary,
                            TextAlign::Right,
                            true,
                        );
                    }
                    st.push_hit(row_r, UiAction::RunQuickApp(i), true);

                    if hov {
                        let edit_r = RectF::new(row_r.x + row_r.w - 54.0, row_r.y + 9.0, 22.0, 22.0);
                        let eh = hover_pt.map(|(x, y)| edit_r.contains(x, y)).unwrap_or(false);
                        draw_icon_btn(
                            c,
                            st,
                            th,
                            edit_r,
                            IconKind::Settings,
                            false,
                            false,
                            eh,
                            UiAction::EditQuickApp(i),
                        );
                        let del_r = RectF::new(row_r.x + row_r.w - 28.0, row_r.y + 9.0, 22.0, 22.0);
                        let dh = hover_pt.map(|(x, y)| del_r.contains(x, y)).unwrap_or(false);
                        draw_icon_btn(
                            c,
                            st,
                            th,
                            del_r,
                            IconKind::Trash,
                            false,
                            true,
                            dh,
                            UiAction::DeleteQuickApp(i),
                        );
                    }
                    y += 45.0;
                }
                st.pop_hit_clip();
                c.pop_clip();
                y += 6.0;
            }
        }

        // Now Playing Media Bar
        if module_id == ACTION_MODULE_MEDIA
            && st.media.has_media
            && st.settings_mgr.settings.action_module_visible(ACTION_MODULE_MEDIA)
        {
        let mr = RectF::new(area.x + pad, y, w, 52.0);
        c.fill_rounded(mr, 14.0, th.card_bg);
        c.stroke_rounded(mr.inset(0.5), 14.0, 1.0, th.border);
        let title = if st.media.title.is_empty() {
            "Media".to_string()
        } else {
            st.media.title.clone()
        };
        let artist = st.media.artist.clone();
        c.draw_text(
            &title,
            RectF::new(mr.x + 10.0, mr.y + 7.0, mr.w - 102.0, 18.0),
            FontRole::Ui115Med,
            th.text_primary,
            TextAlign::Left,
            true,
        );
        c.draw_text(
            &artist,
            RectF::new(mr.x + 10.0, mr.y + 27.0, mr.w - 102.0, 16.0),
            FontRole::Ui10,
            th.text_secondary,
            TextAlign::Left,
            true,
        );
        let b1 = RectF::new(mr.x + mr.w - 86.0, mr.y + 13.0, 24.0, 26.0);
        let b2 = RectF::new(mr.x + mr.w - 58.0, mr.y + 13.0, 24.0, 26.0);
        let b3 = RectF::new(mr.x + mr.w - 30.0, mr.y + 13.0, 24.0, 26.0);
        let play_ic = if st.media.is_playing {
            IconKind::Pause
        } else {
            IconKind::Play
        };
        draw_icon_btn(
            c,
            st,
            th,
            b1,
            IconKind::Prev,
            false,
            false,
            hover_pt.map(|(x, y)| b1.contains(x, y)).unwrap_or(false),
            UiAction::MediaPrev,
        );
        draw_icon_btn(
            c,
            st,
            th,
            b2,
            play_ic,
            st.media.is_playing,
            false,
            hover_pt.map(|(x, y)| b2.contains(x, y)).unwrap_or(false),
            UiAction::MediaPlayPause,
        );
        draw_icon_btn(
            c,
            st,
            th,
            b3,
            IconKind::Next,
            false,
            false,
            hover_pt.map(|(x, y)| b3.contains(x, y)).unwrap_or(false),
            UiAction::MediaNext,
        );
        y += 62.0;
    }

    // Module: Scratchpad
    if module_id == ACTION_MODULE_SCRATCHPAD
        && st.settings_mgr.settings.action_module_visible(ACTION_MODULE_SCRATCHPAD)
    {
        let sp_h = 84.0;
        let sp_r = RectF::new(area.x + pad, y, w, sp_h);
        c.fill_rounded(sp_r, 14.0, th.card_bg);
        c.stroke_rounded(sp_r.inset(0.5), 14.0, 1.0, th.border);
        c.draw_text(
            tr(&lang, "ScratchpadTitle"),
            RectF::new(sp_r.x + 10.0, sp_r.y + 4.0, 80.0, 20.0),
            FontRole::Ui105,
            th.text_secondary,
            TextAlign::Left,
            true,
        );
        let copy_r = RectF::new(sp_r.x + sp_r.w - 92.0, sp_r.y + 4.0, 42.0, 19.0);
        let clr_r = RectF::new(sp_r.x + sp_r.w - 46.0, sp_r.y + 4.0, 40.0, 19.0);
        draw_pill_btn(
            c,
            st,
            th,
            copy_r,
            tr(&lang, "ScratchpadCopy"),
            false,
            false,
            false,
            hover_pt.map(|(x, y)| copy_r.contains(x, y)).unwrap_or(false),
            UiAction::CopyScratchpad,
        );
        draw_pill_btn(
            c,
            st,
            th,
            clr_r,
            tr(&lang, "ScratchpadClear"),
            false,
            false,
            false,
            hover_pt.map(|(x, y)| clr_r.contains(x, y)).unwrap_or(false),
            UiAction::ClearScratchpad,
        );
        let input_r = RectF::new(sp_r.x + 6.0, sp_r.y + 26.0, sp_r.w - 12.0, sp_h - 32.0);
        let sp_state = st.scratchpad_input.clone();
        draw_text_input(
            c,
            st,
            th,
            input_r,
            FocusedField::Scratchpad,
            &sp_state,
            tr(&lang, "ScratchpadPlaceholder"),
            None,
            true,
        );
        y += sp_h + 8.0;
    }

    // Module: Quick folders (read-only by default; explicit Edit mode prevents accidental changes)
    if module_id == ACTION_MODULE_QUICK_DIR
        && st.settings_mgr.settings.action_module_visible(ACTION_MODULE_QUICK_DIR)
    {
        let qd_editing = st.quick_dir_editing;
        let rows = st.quick_dir_inputs.len().max(1);
        let row_h = if qd_editing { 70.0 } else { 40.0 };
        let row_step = if qd_editing { 76.0 } else { 46.0 };
        let qd_h = 36.0 + rows as f32 * row_step + 4.0;
        let qd_r = RectF::new(area.x + pad, y, w, qd_h);
        c.fill_rounded(qd_r, 12.0, th.card_bg);
        c.stroke_rounded(qd_r.inset(0.5), 12.0, 1.0, th.border);

        c.draw_text(
            tr(&lang, "QuickDirTitle"),
            RectF::new(qd_r.x + 10.0, qd_r.y + 4.0, 100.0, 22.0),
            FontRole::Ui105,
            th.text_secondary,
            TextAlign::Left,
            true,
        );
        if qd_editing {
            let done_r = RectF::new(qd_r.x + qd_r.w - 58.0, qd_r.y + 3.0, 50.0, 22.0);
            let add_r = RectF::new(done_r.x - 80.0, qd_r.y + 3.0, 76.0, 22.0);
            draw_pill_btn(
                c,
                st,
                th,
                add_r,
                tr(&lang, "QuickDirAdd"),
                false,
                false,
                false,
                hover_pt.map(|(x, y)| add_r.contains(x, y)).unwrap_or(false),
                UiAction::AddQuickDir,
            );
            draw_pill_btn(
                c,
                st,
                th,
                done_r,
                tr(&lang, "QuickDirDone"),
                false,
                true,
                false,
                hover_pt.map(|(x, y)| done_r.contains(x, y)).unwrap_or(false),
                UiAction::FinishEditQuickDir,
            );
        } else {
            let edit_r = RectF::new(qd_r.x + qd_r.w - 58.0, qd_r.y + 3.0, 50.0, 22.0);
            draw_pill_btn(
                c,
                st,
                th,
                edit_r,
                tr(&lang, "QuickDirEdit"),
                false,
                false,
                false,
                hover_pt.map(|(x, y)| edit_r.contains(x, y)).unwrap_or(false),
                UiAction::BeginEditQuickDir,
            );
        }

        for i in 0..rows {
            let row_y = qd_r.y + 34.0 + i as f32 * row_step;
            let row_r = RectF::new(qd_r.x + 8.0, row_y, qd_r.w - 16.0, row_h);
            c.fill_rounded(row_r, 8.0, th.input_bg);
            c.stroke_rounded(row_r.inset(0.5), 8.0, 1.0, th.border);

            if qd_editing {
                let alias_r = RectF::new(row_r.x + 6.0, row_r.y + 4.0, row_r.w - 12.0, 28.0);
                let alias_state = st
                    .quick_dir_alias_inputs
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| crate::text_input::TextFieldState::new(""));
                draw_text_input(
                    c,
                    st,
                    th,
                    alias_r,
                    FocusedField::QuickDirAlias(i),
                    &alias_state,
                    tr(&lang, "QuickDirAliasPlaceholder"),
                    None,
                    false,
                );

                let input_r = RectF::new(row_r.x + 6.0, row_r.y + 36.0, row_r.w - 100.0, 30.0);
                let qd_state = st
                    .quick_dir_inputs
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| crate::text_input::TextFieldState::new(""));
                draw_text_input(
                    c,
                    st,
                    th,
                    input_r,
                    FocusedField::QuickDir(i),
                    &qd_state,
                    tr(&lang, "QuickDirPlaceholder"),
                    None,
                    false,
                );

                let open_r = RectF::new(row_r.x + row_r.w - 88.0, row_r.y + 38.0, 42.0, 26.0);
                draw_pill_btn(
                    c,
                    st,
                    th,
                    open_r,
                    tr(&lang, "QuickDirOpen"),
                    false,
                    true,
                    false,
                    hover_pt.map(|(x, y)| open_r.contains(x, y)).unwrap_or(false),
                    UiAction::OpenQuickDir(i),
                );

                let del_r = RectF::new(row_r.x + row_r.w - 40.0, row_r.y + 39.0, 26.0, 24.0);
                draw_icon_btn(
                    c,
                    st,
                    th,
                    del_r,
                    IconKind::Trash,
                    false,
                    true,
                    hover_pt.map(|(x, y)| del_r.contains(x, y)).unwrap_or(false),
                    UiAction::DeleteQuickDir(i),
                );
            } else {
                let alias_text = st
                    .quick_dir_alias_inputs
                    .get(i)
                    .map(|f| f.text.trim().to_string())
                    .unwrap_or_default();
                let path_text = st
                    .quick_dir_inputs
                    .get(i)
                    .map(|f| f.text.trim().to_string())
                    .unwrap_or_default();
                let display = quick_dir_display_label(&alias_text, &path_text);
                let input_r = RectF::new(row_r.x + 8.0, row_r.y + 3.0, row_r.w - 64.0, 34.0);
                let label = if display.is_empty() {
                    tr(&lang, "QuickDirPlaceholder").to_string()
                } else {
                    ellipsize(c, &display, input_r.w, FontRole::Ui115)
                };
                c.draw_text(
                    &label,
                    input_r,
                    FontRole::Ui115,
                    if display.is_empty() {
                        th.text_tertiary
                    } else {
                        th.text_primary
                    },
                    TextAlign::Left,
                    true,
                );

                // Clicking the displayed path/alias enters edit mode and focuses that row,
                // so the user gets a text cursor and Ctrl+A can select the whole path.
                st.push_hit(input_r, UiAction::BeginEditQuickDirAt(i), true);

                let open_r = RectF::new(row_r.x + row_r.w - 52.0, row_r.y + 7.0, 44.0, 26.0);
                draw_pill_btn(
                    c,
                    st,
                    th,
                    open_r,
                    tr(&lang, "QuickDirOpen"),
                    false,
                    true,
                    false,
                    hover_pt.map(|(x, y)| open_r.contains(x, y)).unwrap_or(false),
                    UiAction::OpenQuickDir(i),
                );
            }
        }
        y += qd_h + 8.0;
    }

    // Section: System Core Controls
    if module_id == ACTION_MODULE_SYSTEM
        && st.settings_mgr.settings.action_module_visible(ACTION_MODULE_SYSTEM)
    {
    c.draw_text(
        tr(&lang, "SidebarCoreActions"),
        RectF::new(area.x + pad + 2.0, y, w, 18.0),
        FontRole::Ui105,
        th.text_secondary,
        TextAlign::Left,
        true,
    );
    y += 22.0;

    let tiles = [
        (IconKind::Wifi, "Wi-Fi", UiAction::SysOpenWifi),
        (
            IconKind::Bluetooth,
            if lang == "en-US" { "Bluetooth" } else { "蓝牙" },
            UiAction::SysOpenBluetooth,
        ),
        (
            IconKind::Settings,
            tr(&lang, "ToolTipSettings"),
            UiAction::SysOpenSettings,
        ),
        (
            IconKind::Scissors,
            if lang == "en-US" { "Snip" } else { "截图" },
            UiAction::SysOpenSnip,
        ),
        (
            IconKind::Moon,
            tr(&lang, "TileWinTheme"),
            UiAction::SysToggleWinTheme,
        ),
        (
            IconKind::Mic,
            tr(&lang, "TileMicMute"),
            UiAction::SysToggleMicMute,
        ),
    ];

    let cols = 3;
    let gap = 7.0;
    let tile_w = (w - gap * (cols as f32 - 1.0)) / cols as f32;
    let tile_h = 54.0;
    for (i, (ic, lbl, act)) in tiles.into_iter().enumerate() {
        let col = i % cols;
        let row = i / cols;
        let tr_rect = RectF::new(
            area.x + pad + col as f32 * (tile_w + gap),
            y + row as f32 * (tile_h + gap),
            tile_w,
            tile_h,
        );
        let hov = hover_pt.map(|(x, y)| tr_rect.contains(x, y)).unwrap_or(false);
        c.fill_rounded(tr_rect, 10.0, if hov { th.card_hover } else { th.card_bg });
        c.stroke_rounded(tr_rect.inset(0.5), 10.0, 1.0, th.border);
        draw_icon(
            c,
            ic,
            RectF::new(tr_rect.x + (tr_rect.w - 16.0) * 0.5, tr_rect.y + 10.0, 16.0, 16.0),
            if hov { th.accent } else { th.text_primary },
        );
        c.draw_text(
            lbl,
            RectF::new(tr_rect.x + 4.0, tr_rect.y + 30.0, tr_rect.w - 8.0, 16.0),
            FontRole::Ui105,
            if hov { th.text_primary } else { th.text_secondary },
            TextAlign::Center,
            true,
        );
        st.push_hit(tr_rect, act, true);
    }
    y += 2.0 * (tile_h + gap) + 2.0;
    y += 6.0;
    }

    // Hardware Sliders Card (Brightness + Volume)
    if module_id == ACTION_MODULE_HARDWARE
        && st.settings_mgr.settings.action_module_visible(ACTION_MODULE_HARDWARE)
    {
    let sl_card = RectF::new(area.x + pad, y, w, 92.0);
    c.fill_rounded(sl_card, 14.0, th.card_bg);
    c.stroke_rounded(sl_card.inset(0.5), 14.0, 1.0, th.border);
    let br_val = st.brightness;
    let vol_val = st.volume;
    let vol_muted = st.vol_muted;
    let _ = draw_slider_row(
        c,
        st,
        th,
        RectF::new(sl_card.x + 8.0, sl_card.y + 6.0, sl_card.w - 16.0, 38.0),
        Some(IconKind::Sun),
        tr(&lang, "SidebarBrightness"),
        &format!("{br_val}%"),
        br_val as f32 / 100.0,
        UiAction::SliderBrightness,
    );
    let vol_lbl = if vol_muted {
        format!("{} (M)", tr(&lang, "SidebarVolume"))
    } else {
        tr(&lang, "SidebarVolume").to_string()
    };
    let _ = draw_slider_row(
        c,
        st,
        th,
        RectF::new(sl_card.x + 8.0, sl_card.y + 46.0, sl_card.w - 16.0, 38.0),
        Some(IconKind::Volume),
        &vol_lbl,
        &format!("{vol_val}%"),
        vol_val as f32 / 100.0,
        UiAction::SliderVolume,
    );
    // Click volume icon to toggle mute
    st.push_hit(
        RectF::new(sl_card.x + 8.0, sl_card.y + 46.0, 26.0, 22.0),
        UiAction::ToggleVolumeMute,
        true,
    );
    y += 102.0;
    }

    // Section: Custom Actions
    if module_id == ACTION_MODULE_CUSTOM_ACTIONS
        && st.settings_mgr.settings.action_module_visible(ACTION_MODULE_CUSTOM_ACTIONS)
    {
    c.draw_text(
        tr(&lang, "SidebarCustomActions"),
        RectF::new(area.x + pad + 2.0, y, w - 70.0, 24.0),
        FontRole::Ui105,
        th.text_secondary,
        TextAlign::Left,
        true,
    );
    let add_r = RectF::new(area.x + pad + w - 58.0, y, 58.0, 24.0);
    draw_pill_btn(
        c,
        st,
        th,
        add_r,
        &format!("+ {}", tr(&lang, "SidebarAddAction")),
        false,
        false,
        false,
        hover_pt.map(|(x, y)| add_r.contains(x, y)).unwrap_or(false),
        UiAction::OpenAddActionOverlay,
    );
    y += 30.0;

    let actions = st.settings_mgr.settings.custom_actions.clone();
    let avail_h = (area.y + area.h - y - 8.0).max(20.0);
    let avail_r = RectF::new(area.x, y, area.w, avail_h);
    c.push_clip(avail_r);
    st.push_hit_clip(avail_r);
    for (i, act) in actions.iter().enumerate() {
        let row_r = RectF::new(area.x + pad, y, w, 36.0);
        if row_r.y + row_r.h > area.y + area.h {
            break;
        }
        let hov = hover_pt.map(|(x, y)| row_r.contains(x, y)).unwrap_or(false);
        c.fill_rounded(row_r, 10.0, if hov { th.card_hover } else { th.card_bg });
        c.stroke_rounded(row_r.inset(0.5), 10.0, 1.0, th.border);
        c.draw_text(
            &act.name,
            RectF::new(row_r.x + 12.0, row_r.y, row_r.w - 96.0, row_r.h),
            FontRole::Ui115Med,
            th.text_primary,
            TextAlign::Left,
            true,
        );
        if !act.hotkey.is_empty() {
            c.draw_text(
                &act.hotkey,
                RectF::new(row_r.x + row_r.w - 92.0, row_r.y, 60.0, row_r.h),
                FontRole::Mono10,
                th.text_secondary,
                TextAlign::Right,
                true,
            );
        }
        st.push_hit(row_r, UiAction::RunCustomAction(i), true);

        if hov {
            let del_r = RectF::new(row_r.x + row_r.w - 28.0, row_r.y + 7.0, 22.0, 22.0);
            let dh = hover_pt.map(|(x, y)| del_r.contains(x, y)).unwrap_or(false);
            draw_icon_btn(
                c,
                st,
                th,
                del_r,
                IconKind::Trash,
                false,
                true,
                dh,
                UiAction::DeleteCustomAction(i),
            );
        }
        y += 42.0;
    }
    st.pop_hit_clip();
    c.pop_clip();
    }

    // Section: Common Texts
    if module_id == ACTION_MODULE_COMMON_TEXTS
        && st.settings_mgr.settings.action_module_visible(ACTION_MODULE_COMMON_TEXTS)
    {
    y += 8.0;
    c.draw_text(
        tr(&lang, "CommonTextSectionTitle"),
        RectF::new(area.x + pad + 2.0, y, w - 70.0, 24.0),
        FontRole::Ui105,
        th.text_secondary,
        TextAlign::Left,
        true,
    );
    let ct_add_r = RectF::new(area.x + pad + w - 58.0, y, 58.0, 24.0);
    draw_pill_btn(
        c,
        st,
        th,
        ct_add_r,
        &format!("+ {}", tr(&lang, "CommonTextAdd")),
        false,
        false,
        false,
        hover_pt.map(|(x, y)| ct_add_r.contains(x, y)).unwrap_or(false),
        UiAction::OpenAddCommonTextOverlay,
    );
    y += 30.0;

    let common_texts = st.settings_mgr.settings.common_texts.clone();
    if common_texts.is_empty() {
        c.draw_text(
            tr(&lang, "CommonTextPlaceholder"),
            RectF::new(area.x + pad + 2.0, y, w - 4.0, 32.0),
            FontRole::Ui10,
            th.text_secondary,
            TextAlign::Left,
            false,
        );
        y += 40.0;
    } else {
        for (i, item) in common_texts.iter().enumerate() {
            let row_r = RectF::new(area.x + pad, y, w, 40.0);
            if row_r.y > area.y + area.h {
                break;
            }
            let hov = hover_pt.map(|(x, y)| row_r.contains(x, y)).unwrap_or(false);
            c.fill_rounded(row_r, 10.0, if hov { th.card_hover } else { th.card_bg });
            c.stroke_rounded(row_r.inset(0.5), 10.0, 1.0, th.border);

            let title = if item.title.trim().is_empty() {
                tr(&lang, "CommonTextUntitled").to_string()
            } else {
                item.title.clone()
            };
            c.draw_text(
                &title,
                RectF::new(row_r.x + 12.0, row_r.y + 11.0, row_r.w - 76.0, 18.0),
                FontRole::Ui115Med,
                th.text_primary,
                TextAlign::Left,
                true,
            );
            st.push_hit(row_r, UiAction::CopyCommonText(i), true);

            if hov {
                let edit_r = RectF::new(row_r.x + row_r.w - 58.0, row_r.y + 9.0, 22.0, 22.0);
                let del_r = RectF::new(row_r.x + row_r.w - 30.0, row_r.y + 9.0, 22.0, 22.0);
                draw_icon_btn(
                    c,
                    st,
                    th,
                    edit_r,
                    IconKind::Note,
                    false,
                    false,
                    hover_pt.map(|(x, y)| edit_r.contains(x, y)).unwrap_or(false),
                    UiAction::EditCommonText(i),
                );
                draw_icon_btn(
                    c,
                    st,
                    th,
                    del_r,
                    IconKind::Trash,
                    false,
                    true,
                    hover_pt.map(|(x, y)| del_r.contains(x, y)).unwrap_or(false),
                    UiAction::DeleteCommonText(i),
                );
            }
            y += 46.0;
        }
    }
    }

    // Module: BAT scripts (shows only script names; double-click executes)
    if module_id == ACTION_MODULE_BAT_SCRIPTS
        && st.settings_mgr.settings.action_module_visible(ACTION_MODULE_BAT_SCRIPTS)
    {
        y += 8.0;
        c.draw_text(
            tr(&lang, "BatScriptsTitle"),
            RectF::new(area.x + pad + 2.0, y, w - 138.0, 24.0),
            FontRole::Ui105,
            th.text_secondary,
            TextAlign::Left,
            true,
        );
        let refresh_r = RectF::new(area.x + pad + w - 122.0, y, 56.0, 24.0);
        draw_pill_btn(
            c,
            st,
            th,
            refresh_r,
            tr(&lang, "BatScriptsRefresh"),
            false,
            false,
            false,
            hover_pt.map(|(x, y)| refresh_r.contains(x, y)).unwrap_or(false),
            UiAction::RefreshBatScripts,
        );
        let folder_r = RectF::new(area.x + pad + w - 62.0, y, 62.0, 24.0);
        draw_pill_btn(
            c,
            st,
            th,
            folder_r,
            tr(&lang, "BatScriptsFolder"),
            false,
            false,
            false,
            hover_pt.map(|(x, y)| folder_r.contains(x, y)).unwrap_or(false),
            UiAction::BrowseBatScriptDir,
        );
        y += 30.0;

        let dir_set = !st.settings_mgr.settings.bat_script_directory.trim().is_empty();
        if !dir_set {
            c.draw_text(
                tr(&lang, "BatScriptsNoDir"),
                RectF::new(area.x + pad + 2.0, y, w - 4.0, 32.0),
                FontRole::Ui10,
                th.text_secondary,
                TextAlign::Left,
                false,
            );
            y += 36.0;
        } else if st.bat_scripts.is_empty() {
            c.draw_text(
                tr(&lang, "BatScriptsEmpty"),
                RectF::new(area.x + pad + 2.0, y, w - 4.0, 32.0),
                FontRole::Ui10,
                th.text_secondary,
                TextAlign::Left,
                false,
            );
            y += 36.0;
        } else {
            let scripts = st.bat_scripts.clone();
            for path in &scripts {
                let row_r = RectF::new(area.x + pad, y, w, 34.0);
                if row_r.y > area.y + area.h {
                    break;
                }
                let hov = hover_pt.map(|(x, y)| row_r.contains(x, y)).unwrap_or(false);
                c.fill_rounded(row_r, 10.0, if hov { th.card_hover } else { th.card_bg });
                c.stroke_rounded(row_r.inset(0.5), 10.0, 1.0, th.border);
                let name = copybox_core::bat_scripts::bat_script_display_name(path);
                let label = ellipsize(c, &name, row_r.w - 24.0, FontRole::Ui115);
                c.draw_text(
                    &label,
                    RectF::new(row_r.x + 12.0, row_r.y, row_r.w - 24.0, row_r.h),
                    FontRole::Ui115,
                    th.text_primary,
                    TextAlign::Left,
                    true,
                );
                st.push_hit(row_r, UiAction::RunBatScript(path.clone()), true);
                y += 38.0;
            }
        }
        y += 8.0;
    }
    }

    st.pop_hit_clip();
    c.pop_clip();
    let total_content_h = y - start_y;
    st.actions_max_scroll = (total_content_h - content_h).max(0.0);
    st.actions_scroll_y = st.actions_scroll_y.clamp(0.0, st.actions_max_scroll);
    draw_scrollbar(c, th, content_clip, st.actions_scroll_y, st.actions_max_scroll);
}

/// Shared Settings scroll view used by both SidebarWindow and CenteredWindow overlay.
pub fn draw_settings_content(
    c: &Canvas<'_>,
    st: &mut AppState,
    th: &ThemeRuntime,
    area: RectF,
    hover_pt: Option<(f32, f32)>,
) {
    let lang = st.lang().to_string();
    let s = st.settings_mgr.settings.clone();

    // Aurora Glass settings navigation: fixed left rail with seven categories.
    let nav_w = if area.w >= 560.0 {
        158.0
    } else if area.w >= 400.0 {
        126.0
    } else {
        104.0
    };
    let nav_r = RectF::new(area.x, area.y, nav_w, area.h);
    c.fill_rect(nav_r, th.card_bg.with_alpha_override(10));

    let nav_items: [(&str, &str, usize); 7] = [
        (tr(&lang, "WindowModeTitle"), "常", 0),
        (tr(&lang, "SidebarClipboard"), "剪", 1),
        (tr(&lang, "SettingsTabPrivacy"), "隐", 2),
        (tr(&lang, "StoragePathTitle"), "存", 3),
        (tr(&lang, "AppearanceTitle"), "外", 4),
        (tr(&lang, "SettingsTabHotkeys"), "热", 5),
        (tr(&lang, "SettingsTabTools"), "工", 6),
    ];
    for (i, (label, mark, category)) in nav_items.into_iter().enumerate() {
        let item_r = RectF::new(
            nav_r.x + 10.0,
            nav_r.y + 14.0 + i as f32 * 38.0,
            nav_r.w - 20.0,
            34.0,
        );
        let active = st.settings_category == category;
        let hov = hover_pt
            .map(|(hx, hy)| item_r.contains(hx, hy))
            .unwrap_or(false);
        if active {
            c.fill_rounded(item_r, 10.0, th.accent_soft);
            c.stroke_rounded(
                item_r.inset(0.5),
                10.0,
                1.0,
                th.accent.with_alpha_override(120),
            );
            c.fill_rect(
                RectF::new(item_r.x, item_r.y + 7.0, 2.0, item_r.h - 14.0),
                th.accent,
            );
        } else if hov {
            c.fill_rounded(item_r, 10.0, th.card_hover);
        }
        let dot_r = RectF::new(item_r.x + 8.0, item_r.y + 7.0, 20.0, 20.0);
        if active {
            c.fill_rounded_gradient(dot_r, 6.0, th.accent_start, th.accent_end);
        } else {
            c.fill_rounded(dot_r, 6.0, th.card_bg);
            c.stroke_rounded(dot_r.inset(0.5), 6.0, 1.0, th.border);
        }
        c.draw_text(
            mark,
            dot_r,
            FontRole::Ui105,
            if active { th.on_accent } else { th.text_secondary },
            TextAlign::Center,
            true,
        );
        c.draw_text(
            label,
            RectF::new(item_r.x + 37.0, item_r.y, item_r.w - 42.0, item_r.h),
            FontRole::Ui105,
            if active { th.text_primary } else { th.text_secondary },
            TextAlign::Left,
            true,
        );
        st.push_hit(item_r, UiAction::SelectSettingsCategory(category), true);
    }
    c.draw_line(
        nav_r.x + nav_w - 0.5,
        nav_r.y,
        nav_r.x + nav_w - 0.5,
        nav_r.y + nav_r.h,
        1.0,
        th.border,
    );

    let area = RectF::new(
        area.x + nav_w,
        area.y,
        (area.w - nav_w).max(180.0),
        area.h,
    );
    let pad = 14.0;
    let w = area.w - pad * 2.0;
    let header_h = 50.0;

    c.push_clip(area);
    st.push_hit_clip(area);
    let hover_in = hover_pt.filter(|&(hx, hy)| area.contains(hx, hy));

    let panel_r = RectF::new(
        area.x + pad,
        area.y + header_h + 4.0,
        w,
        (area.h - header_h - 12.0).max(20.0),
    );
    c.fill_rounded(panel_r, 13.0, th.card_bg);
    c.stroke_rounded(panel_r.inset(0.5), 13.0, 1.0, th.border);

    let content_clip = RectF::new(
        area.x,
        area.y + header_h,
        area.w,
        (area.h - header_h).max(20.0),
    );
    c.push_clip(content_clip);
    st.push_hit_clip(content_clip);

    let start_y = area.y + header_h + 14.0 - st.settings_scroll_y;
    let mut y = start_y;

    let section_title = |c: &Canvas<'_>, y: &mut f32, title: &str| {
        c.draw_text(
            title,
            RectF::new(area.x + pad + 10.0, *y, w - 20.0, 18.0),
            FontRole::Ui115Med,
            th.text_primary,
            TextAlign::Left,
            true,
        );
        *y += 26.0;
    };

    if st.settings_category == 0 {
        section_title(c, &mut y, tr(&lang, "WindowModeTitle"));
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        &[
            (
                tr(&lang, "WindowModeSidebar"),
                s.window_mode.eq_ignore_ascii_case("Sidebar"),
                UiAction::SetWindowMode("Sidebar"),
            ),
            (
                tr(&lang, "WindowModeCentered"),
                s.window_mode.eq_ignore_ascii_case("Centered"),
                UiAction::SetWindowMode("Centered"),
            ),
        ],
        hover_in,
    );
    y += 34.0;

    // Language
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        &[
            (tr(&lang, "LangZh"), s.language != "en-US", UiAction::SetLanguage("zh-CN")),
            (tr(&lang, "LangEn"), s.language == "en-US", UiAction::SetLanguage("en-US")),
        ],
        hover_in,
    );
    y += 34.0;

    // Dock Edge (Left / Right / Auto cursor-follow)
    c.draw_text(
        tr(&lang, "DockEdgeLabel"),
        RectF::new(area.x + pad + 2.0, y, w, 16.0),
        FontRole::Ui10,
        th.text_secondary,
        TextAlign::Left,
        true,
    );
    y += 18.0;
    let is_left = s.dock_edge.eq_ignore_ascii_case("Left");
    let is_auto = s.dock_edge.eq_ignore_ascii_case("Auto");
    let is_right = !is_left && !is_auto;
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 26.0),
        &[
            (tr(&lang, "DockEdgeLeft"), is_left, UiAction::SetDockEdge("Left")),
            (tr(&lang, "DockEdgeRight"), is_right, UiAction::SetDockEdge("Right")),
            (tr(&lang, "DockEdgeAuto"), is_auto, UiAction::SetDockEdge("Auto")),
        ],
        hover_in,
    );
    y += 32.0;

    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "ChkEdgeAutoWake"),
        !s.is_manual_dnd_mode,
        hover_in,
        UiAction::ToggleManualDnd,
    );
    y += 30.0;

    // Edge hover dwell time before the hidden sidebar wakes up.
    c.draw_text(
        tr(&lang, "EdgeWakeDelayLabel"),
        RectF::new(area.x + pad + 2.0, y, w, 16.0),
        FontRole::Ui10,
        th.text_secondary,
        TextAlign::Left,
        true,
    );
    y += 18.0;
    let edge_delay = s.edge_wake_delay_ms.clamp(100, 1000);
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 26.0),
        &[
            ("100ms", edge_delay <= 100, UiAction::SetEdgeWakeDelay(100)),
            ("300ms", edge_delay > 100 && edge_delay <= 300, UiAction::SetEdgeWakeDelay(300)),
            ("600ms", edge_delay > 300 && edge_delay <= 600, UiAction::SetEdgeWakeDelay(600)),
            ("1s", edge_delay > 600, UiAction::SetEdgeWakeDelay(1000)),
        ],
        hover_in,
    );
    y += 32.0;

    // Monitor Strategy
    c.draw_text(
        tr(&lang, "MonitorStrategyLabel"),
        RectF::new(area.x + pad + 2.0, y, w, 16.0),
        FontRole::Ui10,
        th.text_secondary,
        TextAlign::Left,
        true,
    );
    y += 18.0;
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 26.0),
        &[
            (
                tr(&lang, "MonitorFollowCursor"),
                !s.monitor_strategy.eq_ignore_ascii_case("PrimaryOnly"),
                UiAction::SetMonitorStrategy("FollowCursor"),
            ),
            (
                tr(&lang, "MonitorPrimaryOnly"),
                s.monitor_strategy.eq_ignore_ascii_case("PrimaryOnly"),
                UiAction::SetMonitorStrategy("PrimaryOnly"),
            ),
        ],
        hover_in,
    );
    y += 32.0;

    // Sidebar custom height slider (45%..100%) + quick presets
    let sb_h_pct = s.sidebar_height_percent.clamp(45, 100);
    let _ = draw_slider_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 38.0),
        None,
        tr(&lang, "SidebarHeightLabel"),
        &format!("{sb_h_pct}%"),
        ((sb_h_pct - 45) as f32 / 55.0).clamp(0.0, 1.0),
        UiAction::SliderSidebarHeight,
    );
    y += 40.0;
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 24.0),
        &[
            ("60%", sb_h_pct == 60, UiAction::SetSidebarHeight(60)),
            ("75%", sb_h_pct == 75, UiAction::SetSidebarHeight(75)),
            ("90%", sb_h_pct == 90, UiAction::SetSidebarHeight(90)),
            ("100%", sb_h_pct == 100, UiAction::SetSidebarHeight(100)),
        ],
        hover_in,
    );
    y += 30.0;

    // Sidebar vertical alignment (Top down / Center / Bottom up)
    let is_align_top = s.sidebar_vertical_align.eq_ignore_ascii_case("Top");
    let is_align_bottom = s.sidebar_vertical_align.eq_ignore_ascii_case("Bottom");
    let is_align_center = !is_align_top && !is_align_bottom;
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 26.0),
        &[
            (
                tr(&lang, "SidebarAlignTop"),
                is_align_top,
                UiAction::SetSidebarVerticalAlign("Top"),
            ),
            (
                tr(&lang, "SidebarAlignCenter"),
                is_align_center,
                UiAction::SetSidebarVerticalAlign("Center"),
            ),
            (
                tr(&lang, "SidebarAlignBottom"),
                is_align_bottom,
                UiAction::SetSidebarVerticalAlign("Bottom"),
            ),
        ],
        hover_in,
    );
    y += 32.0;

    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "ChkHoverPreview"),
        s.enable_hover_preview,
        hover_in,
        UiAction::ToggleHoverPreview,
    );
    y += 30.0;

    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "StartWithWindows"),
        s.start_with_windows,
        hover_in,
        UiAction::ToggleStartWithWindows,
    );
    y += 30.0;

    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "ChkHideTrayIcon"),
        s.hide_tray_icon,
        hover_in,
        UiAction::ToggleHideTrayIcon,
    );
    y += 36.0;
    }

    if st.settings_category == 4 {
    section_title(c, &mut y, tr(&lang, "AppearanceTitle"));
    let themes: [(&'static str, &str); 6] = [
        ("Dark", tr(&lang, "ThemeDarkShort")),
        ("Light", tr(&lang, "ThemeLightShort")),
        ("Aurora", tr(&lang, "ThemeAuroraShort")),
        ("Sunset", tr(&lang, "ThemeSunsetShort")),
        ("Ocean", tr(&lang, "ThemeOceanShort")),
        ("Custom", tr(&lang, "ThemeCustomShort")),
    ];
    let t_gap = 6.0;
    let t_w = (w - t_gap * 2.0) / 3.0;
    for (i, (id, lbl)) in themes.into_iter().enumerate() {
        let r = RectF::new(
            area.x + pad + (i % 3) as f32 * (t_w + t_gap),
            y + (i / 3) as f32 * 32.0,
            t_w,
            26.0,
        );
        let active = s.theme_mode.eq_ignore_ascii_case(id);
        let hov = hover_in.map(|(x, y)| r.contains(x, y)).unwrap_or(false);
        let act = if id == "Custom" {
            UiAction::BrowseWallpaper
        } else {
            UiAction::SetTheme(id)
        };
        draw_pill_btn(c, st, th, r, lbl, active, false, false, hov, act);
    }
    y += 68.0;

    // Transparency slider (0% = opaque 1.0, 85% = 0.15)
    let op_norm = copybox_core::theme::normalize_window_opacity(s.window_opacity);
    let transp_pct = ((1.0 - op_norm) * 100.0).round().clamp(0.0, 85.0) as i32;
    let _ = draw_slider_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 38.0),
        None,
        tr(&lang, "OpacityLabel"),
        &format!("{transp_pct}%"),
        (transp_pct as f32 / 85.0).clamp(0.0, 1.0),
        UiAction::SliderOpacity,
    );
    y += 44.0;

    // Backdrop material
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 26.0),
        &[
            (
                tr(&lang, "BackdropDefault"),
                !s.backdrop_material.eq_ignore_ascii_case("Mica")
                    && !s.backdrop_material.eq_ignore_ascii_case("Acrylic"),
                UiAction::SetBackdrop("Default"),
            ),
            (
                tr(&lang, "BackdropMica"),
                s.backdrop_material.eq_ignore_ascii_case("Mica"),
                UiAction::SetBackdrop("Mica"),
            ),
            (
                tr(&lang, "BackdropAcrylic"),
                s.backdrop_material.eq_ignore_ascii_case("Acrylic"),
                UiAction::SetBackdrop("Acrylic"),
            ),
        ],
        hover_in,
    );
    y += 32.0;

    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "ChkSoundEffects"),
        s.enable_sound_effects,
        hover_in,
        UiAction::ToggleSoundEffects,
    );
    y += 36.0;
    }

    if st.settings_category == 2 {
    section_title(c, &mut y, tr(&lang, "SmartGuardTitle"));
    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "ChkFullscreenDnd"),
        s.enable_fullscreen_dnd,
        hover_in,
        UiAction::ToggleFullscreenDnd,
    );
    y += 30.0;
    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "ChkAutoMaskSensitive"),
        s.auto_mask_sensitive_data,
        hover_in,
        UiAction::ToggleAutoMask,
    );
    y += 30.0;
    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "ChkIgnorePasswordManagers"),
        s.ignore_password_managers,
        hover_in,
        UiAction::ToggleIgnorePwdManagers,
    );
    y += 32.0;
    let bl_state = st.blacklist_input.clone();
    draw_text_input(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        FocusedField::Blacklist,
        &bl_state,
        &format!("{} (e.g. keepass, 1password)", tr(&lang, "PrivacyBlacklistLabel")),
        None,
        false,
    );
    y += 38.0;
    }

    if st.settings_category == 1 {
    section_title(c, &mut y, tr(&lang, "SidebarClipboard"));
    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "ChkDeduplicateOnCopy"),
        s.deduplicate_on_copy,
        hover_in,
        UiAction::ToggleDeduplicate,
    );
    y += 32.0;

    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "ChkTrimWhitespace"),
        s.trim_whitespace_on_copy,
        hover_in,
        UiAction::ToggleTrimWhitespace,
    );
    y += 32.0;

    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "ChkShowSourceApp"),
        s.show_source_app_on_card,
        hover_in,
        UiAction::ToggleShowSourceApp,
    );
    y += 32.0;

    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 26.0),
        &[
            ("200", s.max_history_count == 200, UiAction::SetMaxHistory(200)),
            ("500", s.max_history_count == 500, UiAction::SetMaxHistory(500)),
            ("1000", s.max_history_count == 1000, UiAction::SetMaxHistory(1000)),
            (
                tr(&lang, "MaxHistoryUnlimited"),
                s.max_history_count <= 0,
                UiAction::SetMaxHistory(0),
            ),
        ],
        hover_in,
    );
    y += 34.0;

    let retention_days = s.max_save_days.max(1);
    let custom_retention = !matches!(retention_days, 1 | 3 | 7);
    let custom_days = if matches!(s.custom_save_days, 1 | 3 | 7) {
        14
    } else {
        s.custom_save_days
    };
    c.draw_text(
        tr(&lang, "MaxSaveDaysLabel"),
        RectF::new(area.x + pad + 2.0, y, w, 18.0),
        FontRole::Ui105,
        th.text_secondary,
        TextAlign::Left,
        true,
    );
    y += 22.0;
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 26.0),
        &[
            (
                tr(&lang, "MaxSaveDays1"),
                retention_days == 1,
                UiAction::SetMaxSaveDays(1),
            ),
            (
                tr(&lang, "MaxSaveDays3"),
                retention_days == 3,
                UiAction::SetMaxSaveDays(3),
            ),
            (
                tr(&lang, "MaxSaveDays7"),
                retention_days == 7,
                UiAction::SetMaxSaveDays(7),
            ),
            (
                tr(&lang, "MaxSaveDaysCustom"),
                custom_retention,
                UiAction::SetMaxSaveDays(custom_days),
            ),
        ],
        hover_in,
    );
    y += 32.0;

    if custom_retention {
        let input_w = (w - 72.0).max(80.0);
        let days_state = st.max_save_days_input.clone();
        draw_text_input(
            c,
            st,
            th,
            RectF::new(area.x + pad, y, input_w, 28.0),
            FocusedField::MaxSaveDays,
            &days_state,
            tr(&lang, "MaxSaveDaysPlaceholder"),
            None,
            false,
        );
        let apply_r = RectF::new(
            area.x + pad + input_w + 8.0,
            y,
            (w - input_w - 8.0).max(48.0),
            28.0,
        );
        draw_pill_btn(
            c,
            st,
            th,
            apply_r,
            tr(&lang, "ApplyRetention"),
            false,
            true,
            false,
            hover_in.map(|(x, y)| apply_r.contains(x, y)).unwrap_or(false),
            UiAction::ApplyMaxSaveDays,
        );
        y += 38.0;
    }

    c.draw_text(
        tr(&lang, "RetentionHint"),
        RectF::new(area.x + pad + 2.0, y, w, 16.0),
        FontRole::Ui105,
        th.text_secondary,
        TextAlign::Left,
        true,
    );
    y += 20.0;

    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 26.0),
        &[
            (
                tr(&lang, "DoubleClickCopy"),
                !s.double_click_action.eq_ignore_ascii_case("PasteAndHide"),
                UiAction::SetDoubleClickAction("CopyOnly"),
            ),
            (
                tr(&lang, "DoubleClickPaste"),
                s.double_click_action.eq_ignore_ascii_case("PasteAndHide"),
                UiAction::SetDoubleClickAction("PasteAndHide"),
            ),
        ],
        hover_in,
    );
    y += 32.0;

    let is_exit_close = s.close_action.eq_ignore_ascii_case("Exit")
        || s.close_action.eq_ignore_ascii_case("ExitApp");
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 26.0),
        &[
            (
                tr(&lang, "CloseActionTray"),
                !is_exit_close,
                UiAction::SetCloseAction("MinimizeToTray"),
            ),
            (
                tr(&lang, "CloseActionExit"),
                is_exit_close,
                UiAction::SetCloseAction("ExitApp"),
            ),
        ],
        hover_in,
    );
    y += 32.0;

    }

    if st.settings_category == 3 {
    section_title(c, &mut y, tr(&lang, "StoragePathTitle"));
    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "DeactivateTitle"),
        s.hide_on_deactivate,
        hover_in,
        UiAction::ToggleHideOnDeactivate,
    );
    y += 30.0;

    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "FollowAppDirCheck"),
        s.follow_app_directory,
        hover_in,
        UiAction::ToggleFollowAppDir,
    );
    y += 30.0;

    // Storage path display + Change button
    let path_r = RectF::new(area.x + pad, y, w - 66.0, 26.0);
    c.fill_rounded(path_r, 6.0, th.input_bg);
    c.draw_text(
        &s.storage_directory,
        RectF::new(path_r.x + 8.0, path_r.y, path_r.w - 16.0, path_r.h),
        FontRole::Mono10,
        th.text_secondary,
        TextAlign::Left,
        true,
    );
    let br_r = RectF::new(area.x + pad + w - 60.0, y, 60.0, 26.0);
    draw_pill_btn(
        c,
        st,
        th,
        br_r,
        tr(&lang, "BrowseButton"),
        false,
        false,
        false,
        hover_in.map(|(x, y)| br_r.contains(x, y)).unwrap_or(false),
        UiAction::BrowseStorageDir,
    );
    y += 36.0;
    }

    if st.settings_category == 5 {
    section_title(c, &mut y, tr(&lang, "SettingsTabHotkeys"));
    let cur_hk = format!("{}+{}", s.hotkey_modifiers, s.hotkey_key);
    draw_segmented(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 26.0),
        &[
            (
                "Win+V",
                cur_hk.eq_ignore_ascii_case("Win+V"),
                UiAction::SetMainHotkey("Win", "V"),
            ),
            (
                "Alt+V",
                cur_hk.eq_ignore_ascii_case("Alt+V"),
                UiAction::SetMainHotkey("Alt", "V"),
            ),
            (
                "Ctrl+Shift+V",
                cur_hk.eq_ignore_ascii_case("Ctrl+Shift+V")
                    || cur_hk.eq_ignore_ascii_case("Control+Shift+V"),
                UiAction::SetMainHotkey("Ctrl+Shift", "V"),
            ),
            (
                "Alt+Q",
                cur_hk.eq_ignore_ascii_case("Alt+Q"),
                UiAction::SetMainHotkey("Alt", "Q"),
            ),
        ],
        hover_in,
    );
    y += 32.0;
    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "SettingCtrlRightToggle"),
        s.ctrl_right_toggle,
        hover_in,
        UiAction::ToggleCtrlRightToggle,
    );
    y += 30.0;
    }

    if st.settings_category == 6 {
    section_title(c, &mut y, tr(&lang, "SettingsTabTools"));
    draw_toggle_row(
        c,
        st,
        th,
        RectF::new(area.x + pad, y, w, 28.0),
        tr(&lang, "TipExternalBatch"),
        st.external_batch_active,
        hover_in,
        UiAction::ToggleExternalBatch,
    );
    y += 34.0;

    let half = (w - 8.0) * 0.5;
    let ocr_lbl = if let Some((done, total)) = st.ocr_backfill_progress {
        tr_fmt2(&lang, "BtnBackfillOcrWorking", done, total)
    } else {
        tr(&lang, "BtnBackfillOcr").to_string()
    };
    let ocr_r = RectF::new(area.x + pad, y, w, 28.0);
    draw_pill_btn(
        c,
        st,
        th,
        ocr_r,
        &ocr_lbl,
        st.ocr_backfill_progress.is_some(),
        false,
        false,
        hover_in.map(|(x, y)| ocr_r.contains(x, y)).unwrap_or(false),
        UiAction::StartBackfillOcr,
    );
    y += 34.0;

    let exp_r = RectF::new(area.x + pad, y, half, 28.0);
    let imp_r = RectF::new(area.x + pad + half + 8.0, y, half, 28.0);
    draw_pill_btn(
        c,
        st,
        th,
        exp_r,
        tr(&lang, "BtnExportBackup"),
        false,
        false,
        false,
        hover_in.map(|(x, y)| exp_r.contains(x, y)).unwrap_or(false),
        UiAction::ExportBackup,
    );
    draw_pill_btn(
        c,
        st,
        th,
        imp_r,
        tr(&lang, "BtnImportBackup"),
        false,
        false,
        false,
        hover_in.map(|(x, y)| imp_r.contains(x, y)).unwrap_or(false),
        UiAction::ImportBackup,
    );
    y += 36.0;

    let stats_str = tr_fmt3(
        &lang,
        "StatusInfoFormat",
        st.stats.total_count,
        st.stats.pinned_count,
        st.stats.image_count,
    );
    c.draw_text(
        &stats_str,
        RectF::new(area.x + pad, y, w, 18.0),
        FontRole::Ui105,
        th.text_secondary,
        TextAlign::Center,
        true,
    );
    y += 24.0;

    let clr_r = RectF::new(area.x + pad, y, half, 28.0);
    let exit_r = RectF::new(area.x + pad + half + 8.0, y, half, 28.0);
    draw_pill_btn(
        c,
        st,
        th,
        clr_r,
        tr(&lang, "TrayClear"),
        false,
        false,
        true,
        hover_in.map(|(x, y)| clr_r.contains(x, y)).unwrap_or(false),
        UiAction::ClearHistoryConfirm,
    );
    draw_pill_btn(
        c,
        st,
        th,
        exit_r,
        tr(&lang, "BtnExitApp"),
        false,
        false,
        true,
        hover_in.map(|(x, y)| exit_r.contains(x, y)).unwrap_or(false),
        UiAction::ExitApp,
    );
    y += 40.0;
    }

    let total_content_h = y - start_y;
    let view_h = (area.h - header_h - 12.0).max(40.0);
    st.settings_max_scroll = (total_content_h - view_h).max(0.0);
    st.settings_scroll_y = st.settings_scroll_y.clamp(0.0, st.settings_max_scroll);

    st.pop_hit_clip();
    c.pop_clip();
    st.pop_hit_clip();
    c.pop_clip();
    draw_scrollbar(
        c,
        th,
        content_clip,
        st.settings_scroll_y,
        st.settings_max_scroll,
    );
}

pub fn draw_active_overlay(
    c: &Canvas<'_>,
    st: &mut AppState,
    th: &ThemeRuntime,
    bounds: RectF,
    hover_pt: Option<(f32, f32)>,
) {
    let ov = st.overlay;
    if ov == ActiveOverlay::None || ov == ActiveOverlay::CenteredSettings {
        return;
    }

    // Dim backdrop (catches clicks outside modal)
    c.fill_rect(bounds, Rgba::new(0, 0, 0, 140));
    st.push_hit(bounds, UiAction::OverlayCancel, false);

    let lang = st.lang().to_string();
    match ov {
        ActiveOverlay::LanSync => {
            let mw = (bounds.w - 36.0).clamp(240.0, 312.0);
            let mh = 344.0;
            let mr = RectF::new(
                bounds.x + (bounds.w - mw) * 0.5,
                bounds.y + (bounds.h - mh) * 0.5,
                mw,
                mh,
            );
            c.fill_rounded(mr, 12.0, th.spec.surface.with_alpha(252));
            c.stroke_rounded(mr.inset(0.5), 12.0, 1.0, th.border);
            st.push_hit(mr, UiAction::FocusField(FocusedField::None), false);

            c.draw_text(
                tr(&lang, "LanSyncTitle"),
                RectF::new(mr.x + 16.0, mr.y + 14.0, mw - 32.0, 22.0),
                FontRole::Title13Semi,
                th.text_primary,
                TextAlign::Center,
                true,
            );
            c.draw_text(
                tr(&lang, "LanSyncSubTitle"),
                RectF::new(mr.x + 16.0, mr.y + 38.0, mw - 32.0, 18.0),
                FontRole::Ui105,
                th.text_secondary,
                TextAlign::Center,
                true,
            );

            // Render crisp QR vector matrix inside white frame
            let qr_box_s = 164.0;
            let qr_box = RectF::new(mr.x + (mw - qr_box_s) * 0.5, mr.y + 64.0, qr_box_s, qr_box_s);
            c.fill_rounded(qr_box, 10.0, Rgba::new(255, 255, 255, 255));
            if let Some(ref qr) = st.lan_qr {
                let quiet = 2;
                let total = (qr.size + quiet * 2) as f32;
                let cell = (qr_box_s - 12.0) / total;
                let ox = qr_box.x + 6.0;
                let oy = qr_box.y + 6.0;
                let dark = Rgba::new(0x11, 0x11, 0x14, 255);
                for row in 0..qr.size {
                    for col in 0..qr.size {
                        if qr.get(col, row) {
                            c.fill_rect(
                                RectF::new(
                                    ox + (col + quiet) as f32 * cell,
                                    oy + (row + quiet) as f32 * cell,
                                    cell + 0.35,
                                    cell + 0.35,
                                ),
                                dark,
                            );
                        }
                    }
                }
            }

            let url_str = st
                .lan_server
                .as_ref()
                .map(|s| s.pairing_url())
                .unwrap_or_else(|| st.lan_status.clone());
            c.draw_text(
                &url_str,
                RectF::new(mr.x + 14.0, mr.y + 238.0, mw - 28.0, 20.0),
                FontRole::Mono10,
                th.accent,
                TextAlign::Center,
                true,
            );

            let btn_y1 = mr.y + 266.0;
            let copy_r = RectF::new(mr.x + 16.0, btn_y1, mw - 32.0, 28.0);
            draw_pill_btn(
                c,
                st,
                th,
                copy_r,
                tr(&lang, "LanSyncCopyUrl"),
                false,
                true,
                false,
                hover_pt.map(|(x, y)| copy_r.contains(x, y)).unwrap_or(false),
                UiAction::LanCopyUrl,
            );
            let btn_y2 = mr.y + 302.0;
            let hw = (mw - 40.0) * 0.5;
            let hide_r = RectF::new(mr.x + 16.0, btn_y2, hw, 28.0);
            let stop_r = RectF::new(mr.x + 24.0 + hw, btn_y2, hw, 28.0);
            draw_pill_btn(
                c,
                st,
                th,
                hide_r,
                tr(&lang, "BtnDone"),
                false,
                false,
                false,
                hover_pt.map(|(x, y)| hide_r.contains(x, y)).unwrap_or(false),
                UiAction::LanHideOverlay,
            );
            draw_pill_btn(
                c,
                st,
                th,
                stop_r,
                tr(&lang, "LanSyncStopBtn"),
                false,
                false,
                true,
                hover_pt.map(|(x, y)| stop_r.contains(x, y)).unwrap_or(false),
                UiAction::LanStopService,
            );
        }
        ActiveOverlay::AddTag => {
            let mw = (bounds.w - 36.0).clamp(260.0, 324.0);
            let mh = 250.0;
            let mr = RectF::new(
                bounds.x + (bounds.w - mw) * 0.5,
                bounds.y + (bounds.h - mh) * 0.5,
                mw,
                mh,
            );
            c.fill_rounded(mr, 12.0, th.spec.surface.with_alpha(252));
            c.stroke_rounded(mr.inset(0.5), 12.0, 1.0, th.border);
            st.push_hit(mr, UiAction::FocusField(FocusedField::None), false);

            c.draw_text(
                tr(&lang, "AddTagDialogTitle"),
                RectF::new(mr.x + 16.0, mr.y + 14.0, mw - 32.0, 22.0),
                FontRole::Title13Semi,
                th.text_primary,
                TextAlign::Left,
                true,
            );
            let name_s = st.add_tag_name.clone();
            let icon_s = st.add_tag_icon.clone();
            let tpl_s = st.add_tag_template.clone();

            draw_text_input(
                c,
                st,
                th,
                RectF::new(mr.x + 16.0, mr.y + 46.0, mw - 92.0, 30.0),
                FocusedField::AddTagName,
                &name_s,
                if lang == "en-US" { "Group name" } else { "分组名称" },
                None,
                false,
            );
            draw_text_input(
                c,
                st,
                th,
                RectF::new(mr.x + mw - 68.0, mr.y + 46.0, 52.0, 30.0),
                FocusedField::AddTagIcon,
                &icon_s,
                "#",
                None,
                false,
            );
            draw_text_input(
                c,
                st,
                th,
                RectF::new(mr.x + 16.0, mr.y + 86.0, mw - 32.0, 104.0),
                FocusedField::AddTagTemplate,
                &tpl_s,
                if lang == "en-US" {
                    "Optional snippet template ({{date}}, {{input:Name=Default}})"
                } else {
                    "可选短语模板（支持 {{date}}、{{input:字段=默认}}）"
                },
                None,
                true,
            );

            let cancel_r = RectF::new(mr.x + mw - 148.0, mr.y + mh - 42.0, 62.0, 28.0);
            let save_r = RectF::new(mr.x + mw - 78.0, mr.y + mh - 42.0, 62.0, 28.0);
            draw_pill_btn(
                c,
                st,
                th,
                cancel_r,
                tr(&lang, "BtnCancel"),
                false,
                false,
                false,
                hover_pt.map(|(x, y)| cancel_r.contains(x, y)).unwrap_or(false),
                UiAction::OverlayCancel,
            );
            draw_pill_btn(
                c,
                st,
                th,
                save_r,
                tr(&lang, "BtnSaveTag"),
                false,
                true,
                false,
                hover_pt.map(|(x, y)| save_r.contains(x, y)).unwrap_or(false),
                UiAction::AddTagSave,
            );
        }
        ActiveOverlay::AddAction => {
            let mw = (bounds.w - 36.0).clamp(260.0, 324.0);
            let mh = 244.0;
            let mr = RectF::new(
                bounds.x + (bounds.w - mw) * 0.5,
                bounds.y + (bounds.h - mh) * 0.5,
                mw,
                mh,
            );
            c.fill_rounded(mr, 12.0, th.spec.surface.with_alpha(252));
            c.stroke_rounded(mr.inset(0.5), 12.0, 1.0, th.border);
            st.push_hit(mr, UiAction::FocusField(FocusedField::None), false);

            c.draw_text(
                tr(&lang, "SidebarAddAction"),
                RectF::new(mr.x + 16.0, mr.y + 14.0, mw - 32.0, 22.0),
                FontRole::Title13Semi,
                th.text_primary,
                TextAlign::Left,
                true,
            );
            let name_s = st.add_action_name.clone();
            let cmd_s = st.add_action_cmd.clone();
            let hk_s = st.add_action_hotkey.clone();
            draw_text_input(
                c,
                st,
                th,
                RectF::new(mr.x + 16.0, mr.y + 46.0, mw - 32.0, 30.0),
                FocusedField::AddActionName,
                &name_s,
                if lang == "en-US" { "Action name" } else { "动作名称" },
                None,
                false,
            );
            draw_text_input(
                c,
                st,
                th,
                RectF::new(mr.x + 16.0, mr.y + 84.0, mw - 32.0, 30.0),
                FocusedField::AddActionCmd,
                &cmd_s,
                if lang == "en-US" {
                    "Command / EXE path / URL"
                } else {
                    "命令 / 程序路径 / 网址"
                },
                None,
                false,
            );
            draw_text_input(
                c,
                st,
                th,
                RectF::new(mr.x + 16.0, mr.y + 122.0, mw - 32.0, 30.0),
                FocusedField::AddActionHotkey,
                &hk_s,
                if lang == "en-US" {
                    "Optional global hotkey (e.g. Ctrl+Alt+T)"
                } else {
                    "可选全局快捷键（如 Ctrl+Alt+T）"
                },
                None,
                false,
            );
            draw_toggle_row(
                c,
                st,
                th,
                RectF::new(mr.x + 16.0, mr.y + 160.0, mw - 32.0, 28.0),
                if lang == "en-US" {
                    "Activate running window"
                } else {
                    "优先唤醒已运行窗口"
                },
                st.add_action_activate,
                hover_pt,
                UiAction::AddActionToggleActivate,
            );

            let cancel_r = RectF::new(mr.x + mw - 148.0, mr.y + mh - 42.0, 62.0, 28.0);
            let save_r = RectF::new(mr.x + mw - 78.0, mr.y + mh - 42.0, 62.0, 28.0);
            draw_pill_btn(
                c,
                st,
                th,
                cancel_r,
                tr(&lang, "BtnCancel"),
                false,
                false,
                false,
                hover_pt.map(|(x, y)| cancel_r.contains(x, y)).unwrap_or(false),
                UiAction::OverlayCancel,
            );
            draw_pill_btn(
                c,
                st,
                th,
                save_r,
                tr(&lang, "BtnSaveTag"),
                false,
                true,
                false,
                hover_pt.map(|(x, y)| save_r.contains(x, y)).unwrap_or(false),
                UiAction::AddActionSave,
            );
        }
        ActiveOverlay::AddQuickApp => {
            let mw = (bounds.w - 36.0).clamp(260.0, 324.0);
            let mh = 236.0;
            let mr = RectF::new(
                bounds.x + (bounds.w - mw) * 0.5,
                bounds.y + (bounds.h - mh) * 0.5,
                mw,
                mh,
            );
            c.fill_rounded(mr, 12.0, th.spec.surface.with_alpha(252));
            c.stroke_rounded(mr.inset(0.5), 12.0, 1.0, th.border);
            st.push_hit(mr, UiAction::FocusField(FocusedField::None), false);

            c.draw_text(
                tr(
                    &lang,
                    if st.editing_quick_app_index.is_some() {
                        "QuickAppsEditTitle"
                    } else {
                        "QuickAppsAdd"
                    },
                ),
                RectF::new(mr.x + 16.0, mr.y + 12.0, mw - 32.0, 22.0),
                FontRole::Title13Semi,
                th.text_primary,
                TextAlign::Left,
                true,
            );
            draw_text_input(
                c,
                st,
                th,
                RectF::new(mr.x + 16.0, mr.y + 42.0, mw - 32.0, 30.0),
                FocusedField::QuickAppName,
                &st.add_quick_app_name.clone(),
                tr(&lang, "QuickAppsNamePlaceholder"),
                None,
                false,
            );
            draw_text_input(
                c,
                st,
                th,
                RectF::new(mr.x + 16.0, mr.y + 80.0, mw - 32.0, 30.0),
                FocusedField::QuickAppPath,
                &st.add_quick_app_path.clone(),
                tr(&lang, "QuickAppsPathPlaceholder"),
                None,
                false,
            );
            let browse_r = RectF::new(mr.x + 16.0, mr.y + 116.0, 76.0, 24.0);
            draw_pill_btn(
                c,
                st,
                th,
                browse_r,
                tr(&lang, "QuickAppsBrowse"),
                false,
                false,
                false,
                hover_pt.map(|(x, y)| browse_r.contains(x, y)).unwrap_or(false),
                UiAction::BrowseQuickAppPath,
            );
            draw_text_input(
                c,
                st,
                th,
                RectF::new(mr.x + 16.0, mr.y + 146.0, mw - 32.0, 30.0),
                FocusedField::QuickAppHotkey,
                &st.add_quick_app_hotkey.clone(),
                tr(&lang, "QuickAppsHotkeyPlaceholder"),
                None,
                false,
            );

            let cancel_r = RectF::new(mr.x + mw - 148.0, mr.y + mh - 40.0, 62.0, 28.0);
            let save_r = RectF::new(mr.x + mw - 78.0, mr.y + mh - 40.0, 62.0, 28.0);
            draw_pill_btn(
                c,
                st,
                th,
                cancel_r,
                tr(&lang, "BtnCancel"),
                false,
                false,
                false,
                hover_pt.map(|(x, y)| cancel_r.contains(x, y)).unwrap_or(false),
                UiAction::OverlayCancel,
            );
            draw_pill_btn(
                c,
                st,
                th,
                save_r,
                tr(&lang, "BtnSaveTag"),
                false,
                true,
                false,
                hover_pt.map(|(x, y)| save_r.contains(x, y)).unwrap_or(false),
                UiAction::AddQuickAppSave,
            );
        }
        ActiveOverlay::ActionsModules => {
            let modules = action_module_labels(&st.settings_mgr.settings, &lang, true, false);

            let mw = (bounds.w - 36.0).clamp(280.0, 360.0);
            let rows_top = 64.0;
            let row_h = 32.0;
            let row_step = 36.0;
            let rows_h = if modules.is_empty() {
                0.0
            } else {
                (modules.len() as f32 - 1.0) * row_step + row_h
            };
            let footer_gap = 12.0;
            let done_h = 28.0;
            let bottom_pad = 14.0;
            let done_y = rows_top + rows_h + footer_gap;
            let natural_mh = done_y + done_h + bottom_pad;
            let mh = natural_mh.min((bounds.h - 16.0).max(240.0));
            let mr = RectF::new(
                bounds.x + (bounds.w - mw) * 0.5,
                bounds.y + (bounds.h - mh) * 0.5,
                mw,
                mh,
            );
            c.fill_rounded(mr, 12.0, th.spec.surface.with_alpha(252));
            c.stroke_rounded(mr.inset(0.5), 12.0, 1.0, th.border);
            st.push_hit(mr, UiAction::FocusField(FocusedField::None), false);

            c.draw_text(
                tr(&lang, "ActionsModulesTitle"),
                RectF::new(mr.x + 16.0, mr.y + 14.0, mw - 32.0, 22.0),
                FontRole::Title13Semi,
                th.text_primary,
                TextAlign::Left,
                true,
            );
            c.draw_text(
                tr(&lang, "ActionsModulesHint"),
                RectF::new(mr.x + 16.0, mr.y + 40.0, mw - 32.0, 16.0),
                FontRole::Ui10,
                th.text_secondary,
                TextAlign::Left,
                false,
            );

            for (i, (label, module_id)) in modules.iter().enumerate() {
                let row_r = RectF::new(
                    mr.x + 16.0,
                    mr.y + rows_top + i as f32 * row_step,
                    mw - 32.0,
                    row_h,
                );
                let toggle_r = RectF::new(row_r.x, row_r.y, row_r.w - 60.0, row_r.h);
                let checked = st.settings_mgr.settings.action_module_visible(module_id);
                draw_toggle_row(
                    c,
                    st,
                    th,
                    toggle_r,
                    label,
                    checked,
                    hover_pt,
                    UiAction::ToggleActionsModule(*module_id),
                );

                let up_r = RectF::new(row_r.x + row_r.w - 56.0, row_r.y + 5.0, 22.0, 22.0);
                let down_r = RectF::new(row_r.x + row_r.w - 28.0, row_r.y + 5.0, 22.0, 22.0);
                draw_icon_btn(
                    c,
                    st,
                    th,
                    up_r,
                    IconKind::ChevronUp,
                    false,
                    false,
                    hover_pt.map(|(x, y)| up_r.contains(x, y)).unwrap_or(false),
                    UiAction::MoveActionsModule(*module_id, true),
                );
                draw_icon_btn(
                    c,
                    st,
                    th,
                    down_r,
                    IconKind::ChevronDown,
                    false,
                    false,
                    hover_pt.map(|(x, y)| down_r.contains(x, y)).unwrap_or(false),
                    UiAction::MoveActionsModule(*module_id, false),
                );
            }

            let done_w = 72.0;
            let done_r = RectF::new(
                mr.x + mw - 16.0 - done_w,
                mr.y + done_y,
                done_w,
                done_h,
            );
            draw_pill_btn(
                c,
                st,
                th,
                done_r,
                tr(&lang, "BtnDone"),
                false,
                true,
                false,
                hover_pt.map(|(x, y)| done_r.contains(x, y)).unwrap_or(false),
                UiAction::OverlayCancel,
            );
        }
        ActiveOverlay::CommonTextEditor => {
            let mw = (bounds.w - 36.0).clamp(280.0, 420.0);
            let mh = (bounds.h - 48.0).clamp(240.0, 340.0);
            let mr = RectF::new(
                bounds.x + (bounds.w - mw) * 0.5,
                bounds.y + (bounds.h - mh) * 0.5,
                mw,
                mh,
            );
            c.fill_rounded(mr, 12.0, th.spec.surface.with_alpha(252));
            c.stroke_rounded(mr.inset(0.5), 12.0, 1.0, th.border);
            st.push_hit(mr, UiAction::FocusField(FocusedField::None), false);

            let title = if st.editing_common_text_index.is_some() {
                tr(&lang, "CommonTextEditorEdit")
            } else {
                tr(&lang, "CommonTextEditorNew")
            };
            c.draw_text(
                title,
                RectF::new(mr.x + 16.0, mr.y + 14.0, mw - 32.0, 22.0),
                FontRole::Title13Semi,
                th.text_primary,
                TextAlign::Left,
                true,
            );
            c.draw_text(
                tr(&lang, "CommonTextPlaceholder"),
                RectF::new(mr.x + 16.0, mr.y + 40.0, mw - 32.0, 16.0),
                FontRole::Ui10,
                th.text_secondary,
                TextAlign::Left,
                false,
            );

            let editor_s = st.common_text_editor_input.clone();
            draw_text_input(
                c,
                st,
                th,
                RectF::new(mr.x + 16.0, mr.y + 62.0, mw - 32.0, mh - 112.0),
                FocusedField::CommonTextEditor,
                &editor_s,
                tr(&lang, "CommonTextPlaceholder"),
                None,
                true,
            );

            let cancel_r = RectF::new(mr.x + mw - 148.0, mr.y + mh - 42.0, 62.0, 28.0);
            let save_r = RectF::new(mr.x + mw - 78.0, mr.y + mh - 42.0, 62.0, 28.0);
            draw_pill_btn(
                c,
                st,
                th,
                cancel_r,
                tr(&lang, "BtnCancel"),
                false,
                false,
                false,
                hover_pt.map(|(x, y)| cancel_r.contains(x, y)).unwrap_or(false),
                UiAction::OverlayCancel,
            );
            draw_pill_btn(
                c,
                st,
                th,
                save_r,
                tr(&lang, "BtnSaveTag"),
                false,
                true,
                false,
                hover_pt.map(|(x, y)| save_r.contains(x, y)).unwrap_or(false),
                UiAction::SaveCommonText,
            );
        }
        ActiveOverlay::None | ActiveOverlay::CenteredSettings => {}
    }
}
