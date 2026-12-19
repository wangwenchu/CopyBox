use copybox_core::i18n::{tr, tr_fmt1};
use copybox_core::theme::Rgba;

use crate::gfx::{Canvas, FontRole, RectF, TextAlign};
use crate::icons::IconKind;
use crate::sidebar_view::{draw_active_overlay, draw_category_pills, draw_settings_content};
use crate::state::{ActiveOverlay, AppState, FocusedField, UiAction};
use crate::widgets::{
    draw_card, draw_external_batch_bar, draw_icon_btn, draw_multi_select_bar, draw_pill_btn,
    draw_scrollbar, draw_text_input, draw_toast, draw_window_chrome, multi_select_bar_height,
    ThemeRuntime,
};

pub fn render_centered(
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
    let lang = st.lang().to_string();
    let corner_r = 12.0;

    // Clear outside R-corners to true alpha=0 transparency, then clip ALL content (every theme + wallpaper + header + footer + overlays!) to crisp 12px R-corners!
    c.clear(Rgba::new(0, 0, 0, 0));
    let masked = c.push_rounded_clip(bounds, corner_r);
    draw_window_chrome(c, st, &th, bounds, corner_r);

    // 1. Header bar (52px)
    let header_h = 52.0;
    c.fill_rect(RectF::new(0.0, 0.0, dip_w, header_h), th.header_bg);
    c.draw_line(0.0, header_h - 0.5, dip_w, header_h - 0.5, 1.0, th.border);

    // Draggable header area (excluding right icon buttons)
    let drag_r = RectF::new(0.0, 0.0, dip_w - 210.0, header_h);
    st.push_hit(drag_r, UiAction::DragWindowHeader, false);

    // Scheme-B stacked copy cards brand mark + title
    let lx = 16.0;
    let ly = 13.0;
    let ls = 26.0;
    let logo_r = RectF::new(lx, ly, ls, ls);
    c.fill_rounded_gradient(
        logo_r,
        5.6,
        Rgba::new(0x0B, 0x12, 0x20, 255),
        Rgba::new(0x1E, 0x3A, 0x8A, 255),
    );
    if c.push_rounded_clip(logo_r, 5.6) {
        // Soft cyan top-left glow + indigo bottom-right glow
        c.fill_circle(lx + 4.5, ly + 4.0, 9.5, Rgba::new(0x22, 0xD3, 0xEE, 44));
        c.fill_circle(lx + 22.5, ly + 23.0, 10.0, Rgba::new(0x63, 0x66, 0xF1, 72));
        c.pop_rounded_clip();
    }
    c.stroke_rounded(
        RectF::new(lx + 0.5, ly + 0.5, ls - 1.0, ls - 1.0),
        5.1,
        0.8,
        Rgba::new(255, 255, 255, 38),
    );
    // Stacked frosted cards peeking out on the left
    c.fill_rounded(
        RectF::new(lx + 3.4, ly + 8.2, 9.2, 11.2),
        2.0,
        Rgba::new(255, 255, 255, 30),
    );
    c.fill_rounded(
        RectF::new(lx + 5.6, ly + 6.8, 9.4, 12.4),
        2.2,
        Rgba::new(255, 255, 255, 70),
    );
    // Front pure-white card
    c.fill_rounded(
        RectF::new(lx + 8.8, ly + 5.8, 12.4, 14.6),
        2.8,
        Rgba::new(255, 255, 255, 252),
    );
    // Accent capsule on top of the front card
    c.fill_rounded_gradient(
        RectF::new(lx + 11.6, ly + 8.0, 6.8, 2.7),
        1.35,
        Rgba::new(0x38, 0xBD, 0xF8, 255),
        Rgba::new(0x25, 0x63, 0xEB, 255),
    );
    // Two subtle text bars
    c.fill_rounded(
        RectF::new(lx + 11.6, ly + 13.2, 5.6, 1.0),
        0.5,
        Rgba::new(0xCB, 0xD5, 0xE1, 255),
    );
    c.fill_rounded(
        RectF::new(lx + 11.6, ly + 15.8, 4.2, 0.9),
        0.45,
        Rgba::new(0xE2, 0xE8, 0xF0, 255),
    );
    c.draw_text(
        tr(&lang, "CenteredBrandTitle"),
        RectF::new(50.0, 0.0, 170.0, header_h),
        FontRole::Title13Semi,
        th.text_primary,
        TextAlign::Left,
        true,
    );

    // Right controls: LAN, Quick Theme, Settings, Minimize, Close
    let by = 12.0;
    let bs = 28.0;
    let mut rx = dip_w - 16.0;
    let close_r = RectF::new(rx - bs, by, bs, bs);
    rx -= bs + 6.0;
    let min_r = RectF::new(rx - bs, by, bs, bs);
    rx -= bs + 6.0;
    let set_r = RectF::new(rx - bs, by, bs, bs);
    rx -= bs + 6.0;
    let thm_r = RectF::new(rx - bs, by, bs, bs);
    rx -= bs + 6.0;
    let lan_r = RectF::new(rx - bs, by, bs, bs);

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
        if th.spec.is_light {
            IconKind::Moon
        } else {
            IconKind::Sun
        },
        false,
        false,
        hover_pt.map(|(x, y)| thm_r.contains(x, y)).unwrap_or(false),
        UiAction::QuickToggleTheme,
    );
    draw_icon_btn(
        c,
        st,
        &th,
        set_r,
        IconKind::Settings,
        st.overlay == ActiveOverlay::CenteredSettings,
        false,
        hover_pt.map(|(x, y)| set_r.contains(x, y)).unwrap_or(false),
        UiAction::OpenSettings,
    );
    draw_icon_btn(
        c,
        st,
        &th,
        min_r,
        IconKind::Minimize,
        false,
        false,
        hover_pt.map(|(x, y)| min_r.contains(x, y)).unwrap_or(false),
        UiAction::MinimizeWindow,
    );
    draw_icon_btn(
        c,
        st,
        &th,
        close_r,
        IconKind::Close,
        false,
        true,
        hover_pt.map(|(x, y)| close_r.contains(x, y)).unwrap_or(false),
        UiAction::CloseWindow,
    );

    // 2. Center head: title, subtitle, right-aligned search and primary action.
    let pad = 18.0;
    let center_head_h = 72.0;
    let head_y = header_h;
    c.draw_text(
        tr(&lang, "SidebarClipboard"),
        RectF::new(pad, head_y + 10.0, 260.0, 24.0),
        FontRole::Title13Semi,
        th.text_primary,
        TextAlign::Left,
        true,
    );
    c.draw_text(
        tr(&lang, "CenteredSubtitle"),
        RectF::new(pad, head_y + 36.0, 520.0, 18.0),
        FontRole::Ui105,
        th.text_secondary,
        TextAlign::Left,
        true,
    );

    let add_r = RectF::new(dip_w - pad - 28.0, head_y + 12.0, 28.0, 28.0);
    let search_r = RectF::new(add_r.x - 8.0 - 210.0, head_y + 12.0, 210.0, 40.0);
    let search_state = st.search_input.clone();
    draw_text_input(
        c,
        st,
        &th,
        search_r,
        FocusedField::Search,
        &search_state,
        tr(&lang, "SearchPlaceholder"),
        Some(IconKind::Search),
        false,
    );
    if !search_state.text.is_empty() {
        let clr_r = RectF::new(search_r.x + search_r.w - 26.0, search_r.y + 9.0, 18.0, 22.0);
        let h = hover_pt.map(|(x, y)| clr_r.contains(x, y)).unwrap_or(false);
        draw_icon_btn(c, st, &th, clr_r, IconKind::Close, false, false, h, UiAction::ClearSearch);
    }
    draw_icon_btn(
        c,
        st,
        &th,
        add_r,
        IconKind::Plus,
        true,
        false,
        hover_pt.map(|(x, y)| add_r.contains(x, y)).unwrap_or(false),
        UiAction::ToggleExternalBatch,
    );
    c.draw_line(
        0.0,
        head_y + center_head_h - 0.5,
        dip_w,
        head_y + center_head_h - 0.5,
        1.0,
        th.border,
    );

    // Compact functional toolbar for clear and external batch actions.
    let mut y = head_y + center_head_h + 10.0;
    let btn_w = 28.0;
    let btn_gap = 5.0;
    let ext_r = RectF::new(dip_w - pad - btn_w, y, btn_w, 28.0);
    let clear_r = RectF::new(ext_r.x - btn_gap - btn_w, y, btn_w, 28.0);

    draw_icon_btn(
        c,
        st,
        &th,
        clear_r,
        IconKind::Trash,
        false,
        true,
        hover_pt.map(|(x, y)| clear_r.contains(x, y)).unwrap_or(false),
        UiAction::ClearHistoryConfirm,
    );
    draw_icon_btn(
        c,
        st,
        &th,
        ext_r,
        IconKind::LayersPlus,
        st.external_batch_active,
        false,
        hover_pt.map(|(x, y)| ext_r.contains(x, y)).unwrap_or(false),
        UiAction::ToggleExternalBatch,
    );

    let pills_r = RectF::new(pad, y + 2.0, (clear_r.x - 10.0 - pad).max(80.0), 24.0);
    draw_category_pills(c, st, &th, pills_r, hover_pt);
    y += 36.0;

    // External Batch Copy active status banner
    if st.external_batch_active {
        let eb_h = 32.0;
        let eb_r = RectF::new(pad, y, dip_w - pad * 2.0, eb_h);
        draw_external_batch_bar(c, st, &th, eb_r, hover_pt);
        y += eb_h + 8.0;
    }

    // In-app Multi-Select action bar
    if st.multi_select_mode || !st.selected_card_ids.is_empty() {
        let bar_w = dip_w - pad * 2.0;
        let ms_h = multi_select_bar_height(bar_w);
        let ms_r = RectF::new(pad, y, bar_w, ms_h);
        draw_multi_select_bar(c, st, &th, ms_r, hover_pt);
        y += ms_h + 8.0;
    }

    // Optional Paste Queue Bar
    if !st.paste_queue.is_empty() {
        let q_r = RectF::new(pad, y, dip_w - pad * 2.0, 30.0);
        c.fill_rounded(q_r, 7.0, th.accent_soft);
        let q_lbl = tr_fmt1(&lang, "QueueCount", st.paste_queue.len());
        c.draw_text(
            &q_lbl,
            RectF::new(q_r.x + 12.0, q_r.y, 160.0, 30.0),
            FontRole::Ui115Med,
            th.accent,
            TextAlign::Left,
            true,
        );
        let next_r = RectF::new(q_r.x + q_r.w - 116.0, q_r.y + 4.0, 64.0, 22.0);
        let clr_r = RectF::new(q_r.x + q_r.w - 48.0, q_r.y + 4.0, 40.0, 22.0);
        draw_pill_btn(
            c,
            st,
            &th,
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
            &th,
            clr_r,
            tr(&lang, "QueueClear"),
            false,
            false,
            false,
            hover_pt.map(|(x, y)| clr_r.contains(x, y)).unwrap_or(false),
            UiAction::ClearQueue,
        );
        y += 38.0;
    }

    // 3. Aurora Glass card grid: 3 columns on wide windows.
    let footer_h = 30.0;
    let grid_r = RectF::new(0.0, y, dip_w, (dip_h - footer_h - y).max(60.0));
    let cols = if dip_w >= 800.0 { 3usize } else { 2usize };
    let gap = 13.0;
    let col_w = (dip_w - pad * 2.0 - gap * (cols as f32 - 1.0)) / cols as f32;
    let card_h = 168.0;
    let rows = (st.cards.len() + cols - 1) / cols;
    let total_h = rows as f32 * (card_h + gap) + 12.0;
    st.list_max_scroll = (total_h - grid_r.h).max(0.0);
    st.list_scroll_y = st.list_scroll_y.clamp(0.0, st.list_max_scroll);

    c.push_clip(grid_r);
    st.push_hit_clip(grid_r);
    let grid_hover = hover_pt.filter(|&(hx, hy)| grid_r.contains(hx, hy));
    let count = st.cards.len();
    for idx in 0..count {
        let row = idx / cols;
        let col = idx % cols;
        let cy = grid_r.y + 2.0 + row as f32 * (card_h + gap) - st.list_scroll_y;
        if cy + card_h < grid_r.y - 20.0 || cy > grid_r.y + grid_r.h + 20.0 {
            continue;
        }
        let cx = pad + col as f32 * (col_w + gap);
        draw_card(
            c,
            st,
            &th,
            RectF::new(cx, cy, col_w, card_h),
            idx,
            grid_hover,
            true,
        );
    }
    st.pop_hit_clip();
    c.pop_clip();
    draw_scrollbar(c, &th, grid_r, st.list_scroll_y, st.list_max_scroll);

    // 4. Footer Bar (30px)
    let footer_r = RectF::new(0.0, dip_h - footer_h, dip_w, footer_h);
    c.fill_rect(footer_r, th.header_bg);
    c.draw_line(0.0, footer_r.y + 0.5, dip_w, footer_r.y + 0.5, 1.0, th.border);

    c.draw_text(
        tr(&lang, "BottomTips"),
        RectF::new(16.0, footer_r.y, dip_w - 200.0, footer_h),
        FontRole::Ui105,
        th.text_secondary,
        TextAlign::Left,
        true,
    );

    let mem_str = st.memory_text.clone();
    let mem_w = c.gfx.measure_text_width(&mem_str, FontRole::Mono10) + 12.0;
    let mem_r = RectF::new(dip_w - 16.0 - mem_w, footer_r.y + 4.0, mem_w, footer_h - 8.0);
    let mem_h = hover_pt.map(|(x, y)| mem_r.contains(x, y)).unwrap_or(false);
    if mem_h {
        c.fill_rounded(mem_r, 4.0, th.card_hover);
    }
    c.draw_text(
        &mem_str,
        mem_r,
        FontRole::Mono10,
        if mem_h { th.accent } else { th.text_secondary },
        TextAlign::Center,
        true,
    );
    st.push_hit(mem_r, UiAction::TrimMemoryNow, true);

    let count_str = format!("{} ·", tr_fmt1(&lang, "SidebarRecordCount", st.cards.len()));
    c.draw_text(
        &count_str,
        RectF::new(mem_r.x - 86.0, footer_r.y, 82.0, footer_h),
        FontRole::Ui105,
        th.text_secondary,
        TextAlign::Right,
        true,
    );

    // 5. Centered Settings Drawer Overlay (shares 100% of settings state & live preview!)
    if st.overlay == ActiveOverlay::CenteredSettings {
        c.fill_rounded(bounds, 12.0, Rgba::new(0, 0, 0, 115));
        st.push_hit(bounds, UiAction::CloseSettings, false);

        let dw = 760.0f32.min(dip_w - 40.0).max(420.0);
        let dr = RectF::new((dip_w - dw) * 0.5, 10.0, dw, dip_h - 20.0);
        c.fill_rounded(dr, 18.0, th.spec.canvas.with_alpha(250));
        c.stroke_rounded(dr.inset(0.5), 18.0, 1.0, th.border);
        st.push_hit(dr, UiAction::FocusField(FocusedField::None), false);

        // Drawer header
        let dh = 52.0;
        c.draw_text(
            tr(&lang, "SettingsTitle"),
            RectF::new(dr.x + 16.0, dr.y, 140.0, dh),
            FontRole::Title13Semi,
            th.text_primary,
            TextAlign::Left,
            true,
        );
        let done_r = RectF::new(dr.x + dw - 66.0, dr.y + 8.0, 54.0, 26.0);
        draw_pill_btn(
            c,
            st,
            &th,
            done_r,
            tr(&lang, "BtnDone"),
            false,
            true,
            false,
            hover_pt.map(|(x, y)| done_r.contains(x, y)).unwrap_or(false),
            UiAction::CloseSettings,
        );
        c.draw_line(dr.x, dr.y + dh, dr.x + dw, dr.y + dh, 1.0, th.border);

        draw_settings_content(
            c,
            st,
            &th,
            RectF::new(dr.x, dr.y + dh, dw, dr.h - dh),
            hover_pt,
        );
    }

    draw_active_overlay(c, st, &th, bounds, hover_pt);
    draw_toast(c, st, &th, bounds);

    if masked {
        c.pop_rounded_clip();
    }
    // Crisp anti-aliased 1px outer border along the true 12px R-corner perimeter (concentric radius = corner_r - 0.5)
    c.stroke_rounded(bounds.inset(0.5), corner_r - 0.5, 1.0, th.border);
}
