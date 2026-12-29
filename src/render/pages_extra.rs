use crate::config::Rgba;
use crate::render::d2d::D2DRenderer;
use crate::render::icons::draw_icon;
use crate::render::layout::{CursorKind, FrameLayout, HitAction, Rect};
use crate::render::notch_ui::{
    draw_nusa_card, AMBER, CARD_BG, CARD_BORDER, DARK_INK, EMERALD, INK_MUTED, INK_PRIMARY,
    PILL_BG, PILL_BORDER, ROSE, SKY, VIOLET, WHITE,
};
use crate::services::ai_chat::{try_quick_calc, AI_MODELS};
use crate::services::clipboard::format_bytes;
use crate::services::secrets::compute_totp_now;
use crate::services::sound::AmbientSoundKind;
use crate::services::tasks::{
    build_month_grid, format_12h_badge, format_12h_hhmmss, parse_hhmmss, to_12h,
};
use crate::state::{AppState, InputFieldId};
use chrono::{Datelike, Local};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn draw_input_box(
    d2d: &mut D2DRenderer,
    state: &AppState,
    rect: Rect,
    field: InputFieldId,
    placeholder: &str,
    masked: bool,
    accent: Rgba,
    layout: &mut FrameLayout,
) {
    let focused = state.focused_input.as_ref() == Some(&field);
    d2d.fill_round_rect(rect, 11.0, if focused { WHITE.with_alpha(0.10) } else { WHITE.with_alpha(0.062) });
    d2d.stroke_round_rect(
        rect,
        11.0,
        if focused { accent.with_alpha(0.75) } else { WHITE.with_alpha(0.11) },
        if focused { 1.25 } else { 1.0 },
    );

    let val = state.input_text(&field);
    let inner = rect.inset(11.0, 2.0);
    if val.is_empty() {
        d2d.draw_text(placeholder, inner, 11.0, 400, INK_MUTED, 0, false);
        if focused && ((state.caret_blink_t * 2.0) as u32 % 2 == 0) {
            d2d.draw_line(inner.x, rect.y + 7.0, inner.x, rect.bottom() - 7.0, accent, 1.4);
        }
    } else {
        let shown: String = if masked {
            "•".repeat(val.chars().count().min(32))
        } else {
            val.to_string()
        };
        d2d.draw_text(&shown, inner, 11.5, 400, INK_PRIMARY, 0, false);
        if focused && ((state.caret_blink_t * 2.0) as u32 % 2 == 0) {
            let tw = d2d.measure_text_width(&shown, 11.5, 400).min(inner.w - 2.0);
            d2d.draw_line(inner.x + tw + 1.0, rect.y + 7.0, inner.x + tw + 1.0, rect.bottom() - 7.0, accent, 1.4);
        }
    }
    layout.push(rect, HitAction::FocusInput(field), CursorKind::IBeam, 22);
}

/// Top-left-aligned multiline notepad editor with subtle ruled notebook lines,
/// word wrapping, Enter newline support, and exact-height blinking caret.
fn draw_notes_area(
    d2d: &mut D2DRenderer,
    state: &AppState,
    rect: Rect,
    field: InputFieldId,
    placeholder: &str,
    accent: Rgba,
    layout: &mut FrameLayout,
) {
    let focused = state.focused_input.as_ref() == Some(&field);
    d2d.fill_round_rect(
        rect,
        10.0,
        if focused {
            Rgba::new(0.06, 0.08, 0.14, 0.56)
        } else {
            Rgba::new(0.04, 0.06, 0.10, 0.42)
        },
    );
    d2d.stroke_round_rect(
        rect,
        10.0,
        if focused { accent.with_alpha(0.75) } else { WHITE.with_alpha(0.11) },
        if focused { 1.25 } else { 1.0 },
    );

    let pad_x = 11.0;
    let pad_y = 8.0;
    let line_h = 17.0;
    let font_sz = 11.2;
    let inner_w = (rect.w - pad_x * 2.0).max(40.0);
    let inner_h = (rect.h - pad_y * 2.0).max(line_h);
    let max_vis = ((inner_h / line_h).floor() as usize).max(1);

    // Subtle horizontal ruled notebook lines (sleek texture!)
    d2d.push_clip(rect.inset(2.0, 2.0));
    let rule_col = if focused { accent.with_alpha(0.085) } else { WHITE.with_alpha(0.048) };
    for row in 1..=max_vis {
        let ry = rect.y + pad_y + (row as f32) * line_h;
        if ry < rect.bottom() - 4.0 {
            d2d.draw_line(rect.x + pad_x, ry, rect.right() - pad_x, ry, rule_col, 0.8);
        }
    }

    let val = state.input_text(&field);
    let blink_on = focused && ((state.caret_blink_t * 2.0) as u32 % 2 == 0);
    if val.is_empty() {
        let r0 = Rect::new(rect.x + pad_x, rect.y + pad_y, inner_w, line_h);
        d2d.draw_text(placeholder, r0, font_sz, 400, INK_MUTED, 0, false);
        if blink_on {
            d2d.draw_line(r0.x, r0.y + 2.0, r0.x, r0.y + line_h - 2.0, accent, 1.5);
        }
    } else {
        // Word-wrap respecting explicit '\n' newlines
        let mut lines: Vec<String> = Vec::new();
        for para in val.split('\n') {
            if para.is_empty() {
                lines.push(String::new());
                continue;
            }
            let mut cur = String::new();
            for ch in para.chars() {
                cur.push(ch);
                if d2d.measure_text_width(&cur, font_sz, 400) > inner_w - 4.0 && cur.chars().count() > 1 {
                    let popped = cur.pop().unwrap();
                    if let Some(sp) = cur.rfind(' ') {
                        if sp > 0 {
                            let remainder = cur[sp + 1..].to_string();
                            cur.truncate(sp);
                            lines.push(cur);
                            cur = remainder;
                            cur.push(popped);
                            continue;
                        }
                    }
                    lines.push(cur);
                    cur = popped.to_string();
                }
            }
            lines.push(cur);
        }
        let start = lines.len().saturating_sub(max_vis);
        let vis = &lines[start..];
        for (i, ln) in vis.iter().enumerate() {
            let lr = Rect::new(rect.x + pad_x, rect.y + pad_y + (i as f32) * line_h, inner_w, line_h);
            if !ln.is_empty() {
                d2d.draw_text(ln, lr, font_sz, 400, INK_PRIMARY, 0, false);
            }
            if blink_on && i + 1 == vis.len() {
                let tw = d2d.measure_text_width(ln, font_sz, 400).min(inner_w - 2.0);
                let cx = lr.x + tw + 1.0;
                d2d.draw_line(cx, lr.y + 2.0, cx, lr.y + line_h - 2.0, accent, 1.5);
            }
        }
    }
    d2d.pop_clip();
    layout.push(rect, HitAction::FocusInput(field), CursorKind::IBeam, 22);
}

/// Monochrome C# `.nusa-pill` — active uses crisp white fill with obsidian ink (`bg-white text-black`)!
pub(crate) fn draw_mono_pill(
    d2d: &mut D2DRenderer,
    rect: Rect,
    label: &str,
    active: bool,
    action: HitAction,
    layout: &mut FrameLayout,
) {
    let rad = (rect.h * 0.5).min(12.0);
    if active {
        d2d.fill_round_rect(rect, rad, WHITE);
        d2d.draw_text(label, rect, 10.5, 700, DARK_INK, 1, false);
    } else {
        d2d.fill_round_rect(rect, rad, PILL_BG);
        d2d.stroke_round_rect(rect, rad, PILL_BORDER, 1.0);
        d2d.draw_text(label, rect, 10.5, 500, INK_PRIMARY, 1, false);
    }
    layout.push(rect, action, CursorKind::Hand, 22);
}

fn draw_icon_btn(
    d2d: &D2DRenderer,
    rect: Rect,
    icon: &str,
    active: bool,
    tint: Rgba,
    action: HitAction,
    layout: &mut FrameLayout,
) {
    let rad = (rect.h * 0.5).min(10.0);
    d2d.fill_round_rect(rect, rad, if active { tint.with_alpha(0.20) } else { PILL_BG });
    d2d.stroke_round_rect(rect, rad, if active { tint.with_alpha(0.55) } else { PILL_BORDER }, 1.0);
    draw_icon(d2d, icon, rect.x + rect.w * 0.5, rect.y + rect.h * 0.5, 13.0, if active { tint } else { WHITE.with_alpha(0.78) });
    layout.push(rect, action, CursorKind::Hand, 22);
}

fn rel_time_vi(ts: u64) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let diff = now.saturating_sub(ts);
    if diff < 60 {
        "Vừa xong".into()
    } else if diff < 3600 {
        format!("{}p trước", diff / 60)
    } else if diff < 86400 {
        format!("{}g trước", diff / 3600)
    } else {
        format!("{}n trước", diff / 86400)
    }
}

fn clean_markdown_for_display(raw: &str) -> String {
    let mut lines = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim_start();
        let l = if let Some(rest) = trimmed.strip_prefix("### ") {
            rest
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            rest
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            rest
        } else {
            trimmed
        };
        let bullet = if let Some(rest) = l.strip_prefix("* ") {
            format!("• {rest}")
        } else if let Some(rest) = l.strip_prefix("- ") {
            format!("• {rest}")
        } else {
            l.to_string()
        };
        let cleaned = bullet
            .replace("**", "")
            .replace("__", "")
            .replace('`', "");
        lines.push(cleaned);
    }
    lines.join("\n").trim().to_string()
}

fn count_wrapped_lines(d2d: &mut D2DRenderer, text: &str, max_w: f32, fs: f32, wt: u16) -> usize {
    let avail = max_w.max(60.0);
    let mut total = 0usize;
    for para in text.split('\n') {
        if para.trim().is_empty() {
            total += 1;
            continue;
        }
        let pw = d2d.measure_text_width(para, fs, wt);
        let n = (pw / avail).ceil().max(1.0) as usize;
        total += n;
    }
    total.max(1)
}

// ============================================================================
// PAGE 2: AI CHAT (Frameless Raycast/Apple Split, Breathable Dock & Model Popover)
// ============================================================================
pub fn render_ai_page(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    area: Rect,
    glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let top_h = 26.0;
    let model = state.current_model_def();
    let has_key = state.secrets.get_key(model.provider).is_some();
    let hovered = state.hovered_action.as_deref();
    let accent = if state.config.color_preset == "midnight-ink" { SKY } else { glow[0] };

    // -------------------------------------------------------------------------
    // TOP TOOLBAR: [◫ N] [● Model ▾]              [+ Chat mới] [🔑]
    // -------------------------------------------------------------------------
    let hist_r = Rect::new(area.x, area.y, 46.0, top_h);
    let hist_hov = hovered == Some("AiToggleHistory");
    let hist_bg = if state.ai_history_open {
        SKY.with_alpha(0.18)
    } else if hist_hov {
        WHITE.with_alpha(0.13)
    } else {
        PILL_BG
    };
    let hist_bdr = if state.ai_history_open {
        SKY.with_alpha(0.46)
    } else {
        PILL_BORDER
    };
    d2d.fill_round_rect(hist_r, 13.0, hist_bg);
    d2d.stroke_round_rect(hist_r, 13.0, hist_bdr, 1.0);
    draw_icon(
        d2d,
        "panel-left",
        hist_r.x + 14.5,
        hist_r.y + top_h * 0.5,
        12.0,
        if state.ai_history_open { SKY } else { WHITE.with_alpha(0.80) },
    );
    d2d.draw_text(
        &state.chat_threads.len().to_string(),
        Rect::new(hist_r.x + 24.0, hist_r.y, 17.0, top_h),
        10.5,
        700,
        if state.ai_history_open { WHITE } else { INK_MUTED },
        1,
        false,
    );
    layout.push(hist_r, HitAction::AiToggleHistory, CursorKind::Hand, 22);

    // Right actions: [🔑 API Key] + [+ Chat mới]
    let set_r = Rect::new(area.right() - 26.0, area.y, 26.0, top_h);
    let set_hov = hovered == Some("OpenSettingsSection(6)");
    let key_tint = if !has_key { AMBER } else { WHITE };
    d2d.fill_circle(
        set_r.x + 13.0,
        set_r.y + 13.0,
        13.0,
        if !has_key {
            AMBER.with_alpha(if set_hov { 0.24 } else { 0.14 })
        } else if set_hov {
            WHITE.with_alpha(0.16)
        } else {
            PILL_BG
        },
    );
    d2d.stroke_ellipse(
        set_r.x + 13.0,
        set_r.y + 13.0,
        12.5,
        12.5,
        if !has_key { AMBER.with_alpha(0.42) } else { PILL_BORDER },
        1.0,
    );
    draw_icon(
        d2d,
        "key",
        set_r.x + 13.0,
        set_r.y + 13.0,
        12.0,
        if !has_key { key_tint } else { WHITE.with_alpha(0.80) },
    );
    layout.push(set_r, HitAction::OpenSettingsSection(6), CursorKind::Hand, 22);

    let new_label = if area.w < 410.0 { "+ Mới" } else { "+ Chat mới" };
    let new_w = if area.w < 410.0 { 54.0 } else { 74.0 };
    let new_r = Rect::new(set_r.x - new_w - 6.0, area.y, new_w, top_h);
    let new_hov = hovered == Some("AiNewThread");
    d2d.fill_round_rect(new_r, 13.0, if new_hov { WHITE.with_alpha(0.15) } else { PILL_BG });
    d2d.stroke_round_rect(new_r, 13.0, if new_hov { WHITE.with_alpha(0.24) } else { PILL_BORDER }, 1.0);
    d2d.draw_text(new_label, new_r, 10.5, 600, INK_PRIMARY, 1, false);
    layout.push(new_r, HitAction::AiNewThread, CursorKind::Hand, 22);

    // Model selector pill (clamped cleanly so it NEVER collides with "+ Chat mới")
    let max_mod_w = (new_r.x - hist_r.right() - 14.0).max(110.0);
    let mod_w = (d2d.measure_text_width(model.label, 11.0, 600).ceil() + 44.0).clamp(118.0, max_mod_w.min(206.0));
    let mod_r = Rect::new(hist_r.right() + 6.0, area.y, mod_w, top_h);
    let mod_hov = hovered == Some("AiToggleModelPicker");
    d2d.fill_round_rect(
        mod_r,
        13.0,
        if state.ai_model_picker_open || mod_hov { WHITE.with_alpha(0.12) } else { PILL_BG },
    );
    d2d.stroke_round_rect(
        mod_r,
        13.0,
        if state.ai_model_picker_open { accent.with_alpha(0.55) } else { PILL_BORDER },
        1.0,
    );
    d2d.fill_circle(mod_r.x + 12.0, mod_r.y + top_h * 0.5, 3.2, if has_key { EMERALD } else { AMBER });
    d2d.draw_text(
        &format!("{} ▾", model.label),
        Rect::new(mod_r.x + 21.0, mod_r.y, (mod_w - 27.0).max(40.0), top_h),
        11.0,
        600,
        INK_PRIMARY,
        0,
        false,
    );
    layout.push(mod_r, HitAction::AiToggleModelPicker, CursorKind::Hand, 24);

    // -------------------------------------------------------------------------
    // SPLIT WORKSPACE: Frameless left History sidebar | Right Chat + Bottom Dock
    // -------------------------------------------------------------------------
    let body_y = area.y + top_h + 10.0;
    let bottom_y = area.bottom() - 6.0; // Clear 10px breathing room above bottom resize grip!
    let body_h = (bottom_y - body_y).max(96.0);

    let dock_h = 34.0;
    let cur_text = state.input_text(&InputFieldId::AiChat).to_string();
    let calc_val = try_quick_calc(&cur_text);
    let calc_extra = if calc_val.is_some() { 26.0 } else { 0.0 };

    // Optional frameless History sidebar spanning full body height + crisp 1px hairline divider
    let chat_x = if state.ai_history_open {
        let side_w = (area.w * 0.285).clamp(132.0, 158.0);
        let side = Rect::new(area.x, body_y, side_w, body_h);

        // Mini header: "Lịch sử" + subtle rose "Xóa hết"
        d2d.draw_text(
            "Lịch sử",
            Rect::new(side.x + 4.0, side.y, 64.0, 18.0),
            10.0,
            600,
            INK_MUTED,
            0,
            false,
        );
        let can_clear = state.chat_threads.len() > 1 || state.chat_threads.iter().any(|t| !t.messages.is_empty());
        if can_clear {
            let clr = Rect::new(side.right() - 46.0, side.y + 0.5, 46.0, 17.0);
            let clr_hov = hovered == Some("AiClearThreads");
            d2d.fill_round_rect(clr, 8.5, ROSE.with_alpha(if clr_hov { 0.24 } else { 0.13 }));
            d2d.stroke_round_rect(clr, 8.5, ROSE.with_alpha(0.32), 1.0);
            d2d.draw_text("Xóa hết", clr, 9.0, 600, ROSE, 1, false);
            layout.push(clr, HitAction::AiClearThreads, CursorKind::Hand, 24);
        }

        let mut sy = side.y + 24.0;
        for th in state.chat_threads.iter().take(7) {
            if sy + 27.0 > side.bottom() {
                break;
            }
            let r = Rect::new(side.x, sy, side.w, 27.0);
            let active = th.id == state.active_thread_id;
            let sel_key = format!("AiSelectThread({:?})", th.id);
            let del_key = format!("AiDeleteThread({:?})", th.id);
            let row_hov = hovered == Some(sel_key.as_str()) || hovered == Some(del_key.as_str());

            if active {
                d2d.fill_round_rect(r, 9.0, WHITE.with_alpha(0.105));
                d2d.stroke_round_rect(r, 9.0, WHITE.with_alpha(0.14), 1.0);
                // Subtle vertical accent bar on active conversation
                d2d.fill_round_rect(Rect::new(r.x + 4.0, r.y + 7.0, 2.5, 13.0), 1.25, accent);
            } else if row_hov {
                d2d.fill_round_rect(r, 9.0, WHITE.with_alpha(0.055));
            }

            // Crisp delete × button on right of each thread row (z=25 > select z=22!)
            let del = Rect::new(r.right() - 21.0, r.y + 3.5, 19.0, 20.0);
            let del_hov = hovered == Some(del_key.as_str());
            if del_hov {
                d2d.fill_circle(del.x + 9.5, del.y + 10.0, 8.5, ROSE.with_alpha(0.18));
            }
            d2d.draw_text(
                "×",
                del,
                12.5,
                600,
                if del_hov { ROSE } else { INK_MUTED.with_alpha(if active || row_hov { 0.85 } else { 0.55 }) },
                1,
                false,
            );
            layout.push(del, HitAction::AiDeleteThread(th.id.clone()), CursorKind::Hand, 25);

            d2d.draw_text(
                &th.title,
                Rect::new(r.x + 11.0, r.y, (r.w - 33.0).max(40.0), r.h),
                10.5,
                if active { 600 } else { 400 },
                if active { WHITE } else { INK_MUTED },
                0,
                false,
            );
            layout.push(Rect::new(r.x, r.y, r.w - 22.0, r.h), HitAction::AiSelectThread(th.id.clone()), CursorKind::Hand, 22);
            sy += 30.0;
        }

        // Crisp 1px vertical hairline divider (frameless Apple/Nusa aesthetic!)
        let sep_x = side.right() + 8.0;
        d2d.draw_line(sep_x, body_y + 2.0, sep_x, bottom_y - 2.0, WHITE.with_alpha(0.09), 1.0);
        sep_x + 10.0
    } else {
        area.x
    };

    let chat_w = (area.right() - chat_x).max(160.0);
    let dock_y = bottom_y - dock_h;
    let msg_h = (dock_y - body_y - 8.0 - calc_extra).max(56.0);
    let chat_rect = Rect::new(chat_x, body_y, chat_w, msg_h);
    layout.scroll_list_rect = chat_rect;

    // -------------------------------------------------------------------------
    // MESSAGE FEED OR CENTERED MINIMALIST EMPTY STATE
    // -------------------------------------------------------------------------
    let msgs = state.active_chat_thread().map(|t| t.messages.clone()).unwrap_or_default();
    if msgs.is_empty() && state.ai_error.is_none() {
        let cx = chat_rect.x + chat_rect.w * 0.5;
        let show_badge = chat_rect.h >= 84.0;
        let show_sub = chat_rect.h >= 122.0;

        let badge_d = if chat_rect.h >= 106.0 { 32.0 } else { 26.0 };
        let badge_gap = if chat_rect.h >= 106.0 { 9.0 } else { 6.0 };
        let cta_h = 26.0;
        let cta_gap = if chat_rect.h >= 106.0 { 12.0 } else { 8.0 };
        let total_h = (if show_badge { badge_d + badge_gap } else { 0.0 })
            + 18.0
            + (if show_sub { 17.0 } else { 0.0 })
            + cta_gap
            + cta_h;
        let mut cy = chat_rect.y + ((chat_rect.h - total_h) * 0.48).max(2.0);

        if show_badge {
            let bcy = cy + badge_d * 0.5;
            d2d.fill_circle(cx, bcy, badge_d * 0.5, accent.with_alpha(0.13));
            d2d.stroke_ellipse(cx, bcy, badge_d * 0.5 - 0.5, badge_d * 0.5 - 0.5, accent.with_alpha(0.32), 1.0);
            draw_icon(d2d, "sparkle", cx, bcy, badge_d * 0.48, accent);
            cy += badge_d + badge_gap;
        }

        d2d.draw_text(
            "Hỏi Mẻ AI hoặc tính nhanh",
            Rect::new(chat_rect.x + 8.0, cy, chat_rect.w - 16.0, 18.0),
            12.5,
            600,
            WHITE,
            1,
            false,
        );
        cy += 18.0;

        if show_sub {
            let sub_txt = if !has_key {
                "Kết nối API Key hoặc mở bản web miễn phí"
            } else {
                "Chọn gợi ý nhanh hoặc gõ câu hỏi bên dưới"
            };
            d2d.draw_text(
                sub_txt,
                Rect::new(chat_rect.x + 8.0, cy + 1.0, chat_rect.w - 16.0, 16.0),
                10.2,
                400,
                INK_MUTED,
                1,
                false,
            );
            cy += 17.0;
        }

        let chips_y = (cy + cta_gap).min(chat_rect.bottom() - cta_h - 2.0);
        if !has_key {
            let gap = 8.0;
            let bw = ((chat_rect.w - gap - 24.0) * 0.5).clamp(108.0, 144.0);
            let sx = cx - bw - gap * 0.5;

            let k_btn = Rect::new(sx, chips_y, bw, cta_h);
            d2d.fill_round_rect(k_btn, cta_h * 0.5, AMBER.with_alpha(0.18));
            d2d.stroke_round_rect(k_btn, cta_h * 0.5, AMBER.with_alpha(0.48), 1.0);
            if bw >= 132.0 {
                draw_icon(d2d, "key", k_btn.x + 15.0, k_btn.y + cta_h * 0.5, 10.5, AMBER);
                d2d.draw_text(
                    "Dán API Key ngay",
                    Rect::new(k_btn.x + 21.0, k_btn.y, k_btn.w - 26.0, cta_h),
                    10.5,
                    600,
                    AMBER,
                    1,
                    false,
                );
            } else {
                d2d.draw_text("Dán API Key ngay", k_btn, 10.5, 600, AMBER, 1, false);
            }
            layout.push(k_btn, HitAction::OpenSettingsSection(6), CursorKind::Hand, 22);

            let g_btn = Rect::new(k_btn.right() + gap, chips_y, bw, cta_h);
            d2d.fill_round_rect(g_btn, cta_h * 0.5, WHITE.with_alpha(0.08));
            d2d.stroke_round_rect(g_btn, cta_h * 0.5, WHITE.with_alpha(0.16), 1.0);
            d2d.draw_text("Mở Gemini Web ↗", g_btn, 10.5, 500, WHITE, 1, false);
            layout.push(
                g_btn,
                HitAction::OpenExternalUrl("https://gemini.google.com".into()),
                CursorKind::Hand,
                22,
            );
        } else {
            let starters = [
                ("Tóm tắt nhanh", "Hãy tóm tắt ngắn gọn nội dung sau:"),
                ("Dịch sang EN", "Dịch tự nhiên sang tiếng Anh:"),
                ("Giải thích code", "Giải thích đoạn code này:"),
            ];
            let gap = 6.0;
            let bw = ((chat_rect.w - gap * 2.0 - 16.0) / 3.0).clamp(84.0, 112.0);
            let total = bw * 3.0 + gap * 2.0;
            let mut sx = cx - total * 0.5;
            for (lbl, prompt) in starters {
                let r = Rect::new(sx, chips_y, bw, cta_h);
                draw_mono_pill(d2d, r, lbl, false, HitAction::AiQuickPrompt(prompt.into()), layout);
                sx += bw + gap;
            }
        }
    } else {
        d2d.push_clip(chat_rect);
        let fs = 11.2;
        let line_h = 15.8;
        let mut y = chat_rect.y + 4.0 - state.list_scroll;
        for (mi, m) in msgs.iter().enumerate() {
            let is_user = m.role == "user";
            if is_user {
                let text = m.content.trim();
                let max_bw = (chat_rect.w * 0.72).clamp(140.0, 340.0);
                let natural_w = d2d.measure_text_width(text, fs, 400).ceil() + 26.0;
                let bw = natural_w.clamp(54.0, max_bw);
                let inner_w = (bw - 24.0).max(32.0);
                let lines = count_wrapped_lines(d2d, text, inner_w, fs, 400).clamp(1, 6);
                let bh = (lines as f32) * line_h + 13.0;
                let bx = chat_rect.right() - bw - 2.0;
                let br = Rect::new(bx, y, bw, bh);
                if br.bottom() >= chat_rect.y && br.y <= chat_rect.bottom() {
                    d2d.fill_round_rect(br, 14.0, WHITE.with_alpha(0.115));
                    d2d.stroke_round_rect(br, 14.0, WHITE.with_alpha(0.16), 1.0);
                    d2d.draw_text(
                        text,
                        Rect::new(br.x + 12.0, br.y + 6.0, inner_w, bh - 10.0),
                        fs,
                        400,
                        WHITE,
                        0,
                        true,
                    );
                }
                y += bh + 10.0;
            } else {
                // Clean ChatGPT/Claude-style frameless assistant turn: [✨] + formatted prose + mini Copy button
                let clean = clean_markdown_for_display(&m.content);
                let av_sz = 22.0;
                let text_x = chat_rect.x + av_sz + 9.0;
                let text_w = (chat_rect.right() - text_x - 6.0).max(120.0);
                let lines = count_wrapped_lines(d2d, &clean, text_w, fs, 400).clamp(1, 14);
                let prose_h = (lines as f32) * line_h + 4.0;
                let foot_h = 20.0;
                let turn_h = prose_h + foot_h;

                if y + turn_h >= chat_rect.y && y <= chat_rect.bottom() {
                    // Sleek circular AI avatar
                    let acx = chat_rect.x + av_sz * 0.5 + 1.0;
                    let acy = y + av_sz * 0.5;
                    d2d.fill_circle(acx, acy, av_sz * 0.5, accent.with_alpha(0.16));
                    d2d.stroke_ellipse(acx, acy, av_sz * 0.5 - 0.5, av_sz * 0.5 - 0.5, accent.with_alpha(0.36), 1.0);
                    draw_icon(d2d, "sparkle", acx, acy, 11.0, accent);

                    // Clean frameless readable prose (no raw ** asterisks, no heavy box!)
                    d2d.draw_text(
                        &clean,
                        Rect::new(text_x, y + 1.5, text_w, prose_h),
                        fs,
                        400,
                        WHITE.with_alpha(0.92),
                        0,
                        true,
                    );

                    // Subtle inline copy action under reply
                    let copy_r = Rect::new(text_x, y + prose_h + 1.0, 52.0, 17.0);
                    let copy_hov = hovered.is_some_and(|h| h.contains(&mi.to_string()) && h.starts_with("UtilCopyText"));
                    if copy_r.y >= chat_rect.y && copy_r.bottom() <= chat_rect.bottom() {
                        d2d.fill_round_rect(copy_r, 8.5, WHITE.with_alpha(if copy_hov { 0.14 } else { 0.05 }));
                        draw_icon(d2d, "copy", copy_r.x + 11.0, copy_r.y + 8.5, 9.5, INK_MUTED);
                        d2d.draw_text(
                            "Chép",
                            Rect::new(copy_r.x + 19.0, copy_r.y, 30.0, 17.0),
                            9.2,
                            500,
                            INK_MUTED,
                            0,
                            false,
                        );
                        layout.push(copy_r, HitAction::UtilCopyText(clean), CursorKind::Hand, 24);
                    }
                }
                y += turn_h + 10.0;
            }
        }
        if state.ai_loading {
            let acx = chat_rect.x + 12.0;
            let acy = y + 11.0;
            d2d.fill_circle(acx, acy, 11.0, accent.with_alpha(0.14));
            draw_icon(d2d, "sparkle", acx, acy, 11.0, accent);
            d2d.draw_text(
                "Đang suy nghĩ...",
                Rect::new(chat_rect.x + 31.0, y + 2.0, 160.0, 18.0),
                10.8,
                500,
                INK_MUTED,
                0,
                false,
            );
        }
        if let Some(ref err) = state.ai_error {
            let err_lines = count_wrapped_lines(d2d, err, (chat_rect.w - 24.0).max(120.0), 10.2, 500).clamp(1, 5);
            let err_h = (err_lines as f32) * 15.0 + 14.0;
            let er = Rect::new(chat_rect.x + 2.0, y, chat_rect.w - 4.0, err_h);
            d2d.fill_round_rect(er, 10.0, ROSE.with_alpha(0.10));
            d2d.stroke_round_rect(er, 10.0, ROSE.with_alpha(0.28), 1.0);
            d2d.draw_text(err, er.inset(10.0, 6.0), 10.2, 500, ROSE, 0, true);
        }
        d2d.pop_clip();
    }

    // -------------------------------------------------------------------------
    // COMPOSER DOCK (Aligned inside chat column, elevated 6px above area bottom)
    // -------------------------------------------------------------------------
    let dock_inset = if state.ai_history_open { 0.0 } else { 2.0 };
    let dock = Rect::new(chat_x + dock_inset, dock_y, (chat_w - dock_inset * 2.0).max(150.0), dock_h);

    // Inline Quick-Calc emerald pill cleanly docked right above composer
    if let Some(calc) = calc_val {
        let cr = Rect::new(dock.x, dock.y - 26.0, dock.w, 22.0);
        d2d.fill_round_rect(cr, 11.0, EMERALD.with_alpha(0.15));
        d2d.stroke_round_rect(cr, 11.0, EMERALD.with_alpha(0.42), 1.0);
        d2d.draw_text(&format!("Tính nhanh  {calc}"), Rect::new(cr.x + 10.0, cr.y, cr.w - 72.0, cr.h), 11.0, 700, EMERALD, 0, false);
        let cp = Rect::new(cr.right() - 56.0, cr.y + 2.0, 50.0, 18.0);
        draw_mono_pill(d2d, cp, "Chép", false, HitAction::UtilCopyText(calc), layout);
    }

    let focused = state.focused_input.as_ref() == Some(&InputFieldId::AiChat);
    d2d.fill_round_rect(dock, 17.0, if focused { WHITE.with_alpha(0.088) } else { WHITE.with_alpha(0.062) });
    d2d.stroke_round_rect(
        dock,
        17.0,
        if focused { accent.with_alpha(0.72) } else { WHITE.with_alpha(0.125) },
        1.0,
    );

    let cam_r = Rect::new(dock.x + 5.0, dock.y + 5.0, 24.0, 24.0);
    let cam_hov = hovered == Some("UtilRunOcr");
    d2d.fill_circle(cam_r.x + 12.0, cam_r.y + 12.0, 12.0, WHITE.with_alpha(if cam_hov { 0.16 } else { 0.075 }));
    draw_icon(d2d, "camera", cam_r.x + 12.0, cam_r.y + 12.0, 12.0, WHITE.with_alpha(if cam_hov { 0.96 } else { 0.76 }));
    layout.push(cam_r, HitAction::UtilRunOcr, CursorKind::Hand, 24);

    let send_r = Rect::new(dock.right() - 29.0, dock.y + 5.0, 24.0, 24.0);
    let send_hov = hovered == Some("AiSend");
    let send_ready = !cur_text.trim().is_empty() || send_hov;
    d2d.fill_circle(
        send_r.x + 12.0,
        send_r.y + 12.0,
        12.0,
        if send_ready { WHITE } else { WHITE.with_alpha(0.88) },
    );
    draw_icon(d2d, "send", send_r.x + 12.0, send_r.y + 12.0, 11.0, DARK_INK);
    layout.push(send_r, HitAction::AiSend, CursorKind::Hand, 24);

    let in_r = Rect::new(cam_r.right() + 7.0, dock.y + 2.0, (send_r.x - cam_r.right() - 14.0).max(60.0), dock.h - 4.0);
    if cur_text.is_empty() {
        let placeholder = if in_r.w < 238.0 {
            "Nhắn cho Mẻ AI hoặc = 125*48..."
        } else {
            "Nhắn cho Mẻ AI hoặc nhập phép tính (= 125 * 48)..."
        };
        d2d.draw_text(placeholder, in_r, 11.0, 400, INK_MUTED, 0, false);
        if focused && ((state.caret_blink_t * 2.0) as u32 % 2 == 0) {
            d2d.draw_line(in_r.x, dock.y + 8.0, in_r.x, dock.bottom() - 8.0, accent, 1.4);
        }
    } else {
        d2d.draw_text(&cur_text, in_r, 11.5, 400, INK_PRIMARY, 0, false);
        if focused && ((state.caret_blink_t * 2.0) as u32 % 2 == 0) {
            let tw = d2d.measure_text_width(&cur_text, 11.5, 400).min(in_r.w - 2.0);
            d2d.draw_line(in_r.x + tw + 1.0, dock.y + 8.0, in_r.x + tw + 1.0, dock.bottom() - 8.0, accent, 1.4);
        }
    }
    layout.push(in_r, HitAction::FocusInput(InputFieldId::AiChat), CursorKind::IBeam, 23);

    // Inline floating Model Picker Popover (z=35, overlays cleanly with soft drop shadow!)
    if state.ai_model_picker_open {
        let pop_w = 220.0;
        let max_pop_h = (area.bottom() - mod_r.bottom() - 8.0).max(76.0);
        let pop_h = (AI_MODELS.len() as f32 * 26.0 + 12.0).min(max_pop_h);
        let pop = Rect::new(mod_r.x, mod_r.bottom() + 5.0, pop_w, pop_h);
        d2d.fill_round_rect(
            Rect::new(pop.x - 2.0, pop.y + 3.0, pop.w + 4.0, pop.h + 4.0),
            14.0,
            Rgba::new(0.0, 0.0, 0.0, 0.48),
        );
        d2d.fill_round_rect(pop, 12.0, Rgba::new(0.055, 0.070, 0.112, 0.985));
        d2d.stroke_round_rect(pop, 12.0, WHITE.with_alpha(0.18), 1.0);
        let mut py = pop.y + 6.0;
        for m in AI_MODELS {
            if py + 24.0 > pop.bottom() - 4.0 {
                break;
            }
            let r = Rect::new(pop.x + 6.0, py, pop_w - 12.0, 24.0);
            let sel = state.config.ai_model_id == m.id;
            let mk = state.secrets.get_key(m.provider).is_some();
            if sel {
                d2d.fill_round_rect(r, 7.5, WHITE.with_alpha(0.14));
            }
            d2d.fill_circle(r.x + 10.0, r.y + 12.0, 3.0, if mk { EMERALD } else { WHITE.with_alpha(0.28) });
            d2d.draw_text(m.label, Rect::new(r.x + 18.0, r.y, 126.0, 24.0), 11.0, if sel { 700 } else { 500 }, WHITE, 0, false);
            d2d.draw_text(m.provider.to_uppercase().as_str(), Rect::new(r.right() - 56.0, r.y, 50.0, 24.0), 9.0, 600, INK_MUTED, 2, false);
            layout.push(r, HitAction::AiSelectModel(m.id.into()), CursorKind::Hand, 35);
            py += 26.0;
        }
    }
}

// ============================================================================
// PAGE 3: NOTIFICATIONS (Exact match to user's 4th C# screenshot!)
// Header: "Thông báo (N)" + [👁 Hiện tin] + 5 circular 28×28 icon buttons!
// ============================================================================
pub fn render_notifications_page(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    area: Rect,
    _glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let hdr_h = 28.0;
    let narrow = area.w < 430.0;
    d2d.draw_text(
        &format!("{} ({})", if narrow { "T.báo" } else { "Thông báo" }, state.notifications.len()),
        Rect::new(area.x, area.y, if narrow { 82.0 } else { 140.0 }, hdr_h),
        if narrow { 12.0 } else { 13.0 },
        700,
        WHITE,
        0,
        false,
    );

    // 5 crisp 28×28 rounded icon buttons right-aligned (exact C# order: Settings, Trash, Refresh, DND, Sound)
    let mut rx = area.right();
    let specs = [
        ("sliders", false, WHITE, HitAction::OpenSettingsSection(4)),
        ("trash", false, ROSE, HitAction::NotifClearAll),
        ("refresh", false, WHITE, HitAction::NotifRefresh),
        (if state.config.do_not_disturb { "bell-off" } else { "bell" }, state.config.do_not_disturb, AMBER, HitAction::ToggleDnd),
        (if state.config.notification_sound_enabled { "volume" } else { "volume-mute" }, state.config.notification_sound_enabled, EMERALD, HitAction::NotifToggleSound),
    ];
    let btn_step = if narrow { 4.0 } else { 6.0 };
    for (ico, on, tint, act) in specs {
        rx -= 26.0;
        draw_icon_btn(d2d, Rect::new(rx, area.y + 1.0, 26.0, 26.0), ico, on, tint, act, layout);
        rx -= btn_step;
    }

    // [👁 Hiện tin / Ẩn tin] rounded-full pill
    let priv_w = if narrow { 68.0 } else { 88.0 };
    let priv_r = Rect::new(rx - priv_w, area.y + 1.0, priv_w, 26.0);
    d2d.fill_round_rect(priv_r, 13.0, PILL_BG);
    d2d.stroke_round_rect(priv_r, 13.0, PILL_BORDER, 1.0);
    draw_icon(
        d2d,
        if state.config.notification_privacy_mode { "eye-off" } else { "eye" },
        priv_r.x + 13.0,
        priv_r.y + 13.0,
        12.0,
        WHITE.with_alpha(0.86),
    );
    d2d.draw_text(
        if state.config.notification_privacy_mode { if narrow { "Ẩn" } else { "Đang ẩn" } } else { if narrow { "Hiện" } else { "Hiện tin" } },
        Rect::new(priv_r.x + 23.0, priv_r.y, priv_w - 27.0, 26.0),
        10.5,
        600,
        WHITE,
        0,
        false,
    );
    layout.push(priv_r, HitAction::NotifTogglePrivacy, CursorKind::Hand, 22);

    let list = Rect::new(area.x, area.y + hdr_h + 10.0, area.w, (area.h - hdr_h - 10.0).max(50.0));
    layout.scroll_list_rect = list;

    if state.notifications.is_empty() {
        let cx = list.x + list.w * 0.5;
        let cy = list.y + list.h * 0.32;
        draw_icon(d2d, "bell", cx, cy, 22.0, INK_MUTED);
        d2d.draw_text("Chưa có thông báo mới", Rect::new(list.x, cy + 16.0, list.w, 20.0), 12.5, 600, INK_PRIMARY, 1, false);
        d2d.draw_text("Tin nhắn Zalo, Lark, Messenger, Discord & cảnh báo Laptop sẽ hiện tại đây.", Rect::new(list.x + 24.0, cy + 36.0, list.w - 48.0, 20.0), 10.5, 400, INK_MUTED, 1, false);
        let btn = Rect::new(cx - 134.0, cy + 62.0, 268.0, 26.0);
        d2d.fill_round_rect(btn, 13.0, SKY.with_alpha(0.18));
        d2d.stroke_round_rect(btn, 13.0, SKY.with_alpha(0.45), 1.0);
        d2d.draw_text("Đăng nhập Web / Email & chọn nguồn thông báo", btn, 10.5, 600, SKY, 1, false);
        layout.push(btn, HitAction::OpenSettingsSection(4), CursorKind::Hand, 22);
        return;
    }

    let card_h = 62.0;
    let gap = 8.0;
    let total_h = (state.notifications.len() as f32) * (card_h + gap) - gap;
    state.list_scroll = state.list_scroll.clamp(0.0, (total_h - list.h).max(0.0));

    d2d.push_clip(list);
    let mut y = list.y - state.list_scroll;
    for n in &state.notifications {
        let cr = Rect::new(list.x, y, list.w, card_h);
        if cr.bottom() >= list.y && cr.y <= list.bottom() {
            d2d.fill_round_rect(cr, 14.0, if n.is_urgent { ROSE.with_alpha(0.12) } else { CARD_BG });
            d2d.stroke_round_rect(cr, 14.0, if n.is_urgent { ROSE.with_alpha(0.36) } else { CARD_BORDER }, 1.0);

            let text_x = if n.is_urgent {
                // Rounded tinted red badge like user's RAM alert screenshot!
                let bx = Rect::new(cr.x + 12.0, cr.y + 16.0, 28.0, 28.0);
                d2d.fill_round_rect(bx, 8.0, ROSE.with_alpha(0.24));
                draw_icon(d2d, "cpu", bx.x + 14.0, bx.y + 14.0, 14.0, ROSE);
                bx.right() + 12.0
            } else {
                d2d.fill_circle(cr.x + 18.0, cr.y + 17.0, 4.0, n.accent);
                cr.x + 32.0
            };

            let app_w = d2d.measure_text_width(&n.app_name, 10.5, 600).ceil() + 6.0;
            d2d.draw_text(&n.app_name, Rect::new(text_x, cr.y + 8.0, app_w, 16.0), 10.5, 600, WHITE.with_alpha(0.75), 0, false);
            if n.is_urgent {
                let badge = Rect::new(text_x + app_w + 4.0, cr.y + 8.0, 42.0, 15.0);
                d2d.fill_round_rect(badge, 4.0, ROSE.with_alpha(0.35));
                d2d.draw_text("KHẨN", badge, 8.5, 700, WHITE, 1, false);
            }

            let rt = rel_time_vi(n.timestamp_secs);
            d2d.draw_text(&rt, Rect::new(cr.right() - 88.0, cr.y + 8.0, 56.0, 16.0), 10.0, 400, INK_MUTED, 2, false);
            let xbtn = Rect::new(cr.right() - 26.0, cr.y + 6.0, 20.0, 20.0);
            d2d.draw_text("×", xbtn, 13.0, 500, INK_MUTED, 1, false);
            if xbtn.y >= list.y && xbtn.bottom() <= list.bottom() {
                layout.push(xbtn, HitAction::NotifDismiss(n.id.clone()), CursorKind::Hand, 22);
            }

            let title_line = if state.config.notification_privacy_mode {
                "Bạn vừa nhận được thông báo mới".to_string()
            } else {
                n.title.clone()
            };
            let body_line = if state.config.notification_privacy_mode {
                format!("Bấm 'Hiện tin' để xem nội dung từ {}", n.app_name)
            } else {
                n.body.clone()
            };
            d2d.draw_text(&title_line, Rect::new(text_x, cr.y + 24.0, cr.right() - text_x - 16.0, 16.0), 11.5, 700, WHITE, 0, false);
            d2d.draw_text(&body_line, Rect::new(text_x, cr.y + 41.0, cr.right() - text_x - 16.0, 16.0), 10.5, 400, INK_MUTED, 0, false);
        }
        y += card_h + gap;
    }
    d2d.pop_clip();
}

// ============================================================================
// PAGE 6: SHELF & CLIPBOARD (Horizontal 88px File Tiles + 2-Col Clipboard Grid)
// ============================================================================
pub fn render_shelf_page(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    area: Rect,
    _glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let cap = Rect::new(area.x, area.y, 228.0, 26.0);
    d2d.fill_round_rect(cap, 13.0, WHITE.with_alpha(0.06));
    draw_mono_pill(d2d, Rect::new(cap.x + 2.0, cap.y + 2.0, 110.0, 22.0), &format!("Shelf ({})", state.shelf_files.len()), state.shelf_sub_tab == 0, HitAction::ShelfSubTab(0), layout);
    draw_mono_pill(d2d, Rect::new(cap.x + 114.0, cap.y + 2.0, 112.0, 22.0), &format!("Clip ({})", state.clipboard_items.len()), state.shelf_sub_tab == 1, HitAction::ShelfSubTab(1), layout);

    if (state.shelf_sub_tab == 0 && !state.shelf_files.is_empty()) || (state.shelf_sub_tab == 1 && !state.clipboard_items.is_empty()) {
        draw_mono_pill(d2d, Rect::new(area.right() - 52.0, area.y + 1.0, 52.0, 24.0), "Xóa", false, HitAction::ShelfClearAll, layout);
    }

    let list = Rect::new(area.x, area.y + 34.0, area.w, (area.h - 34.0).max(56.0));
    layout.scroll_list_rect = list;

    if state.shelf_sub_tab == 0 {
        if state.shelf_files.is_empty() {
            d2d.fill_round_rect(list, 14.0, WHITE.with_alpha(0.035));
            d2d.stroke_round_rect(list, 14.0, WHITE.with_alpha(0.16), 1.0);
            let cx = list.x + list.w * 0.5;
            let cy = list.y + list.h * 0.34;
            draw_icon(d2d, "upload", cx, cy, 22.0, INK_MUTED);
            d2d.draw_text("Kéo tệp lên đỉnh màn hình để giữ tạm", Rect::new(list.x + 16.0, cy + 16.0, list.w - 32.0, 20.0), 12.0, 600, INK_PRIMARY, 1, false);
            d2d.draw_text("Hỗ trợ mở nhanh, mở thư mục và phát mã QR Wi-Fi gửi sang điện thoại.", Rect::new(list.x + 16.0, cy + 36.0, list.w - 32.0, 20.0), 10.5, 400, INK_MUTED, 1, false);
            return;
        }
        // Horizontal square file cards matching C# ShelfClipPage.tsx!
        let cols = (list.w / 100.0).floor().clamp(3.0, 6.0) as usize;
        let gap = 8.0;
        let tw = (list.w - gap * (cols as f32 - 1.0)) / cols as f32;
        let th = 104.0;
        d2d.push_clip(list);
        for (idx, f) in state.shelf_files.iter().enumerate() {
            let r = idx / cols;
            let c = idx % cols;
            let cr = Rect::new(list.x + (c as f32) * (tw + gap), list.y + (r as f32) * (th + gap) - state.list_scroll, tw, th);
            if cr.bottom() >= list.y && cr.y <= list.bottom() {
                draw_nusa_card(d2d, cr, 12.0);
                // Top corner actions: QR left, × right
                let qr_r = Rect::new(cr.x + 6.0, cr.y + 6.0, 22.0, 20.0);
                draw_icon_btn(d2d, qr_r, "qr", true, EMERALD, HitAction::ShelfShareFileQr(f.path.clone()), layout);
                let del_r = Rect::new(cr.right() - 24.0, cr.y + 6.0, 18.0, 18.0);
                d2d.draw_text("×", del_r, 12.0, 600, INK_MUTED, 1, false);
                layout.push(del_r, HitAction::ShelfDeleteFile(f.id.clone()), CursorKind::Hand, 24);

                draw_icon(d2d, "folder", cr.x + tw * 0.5, cr.y + 42.0, 22.0, SKY);
                d2d.draw_text(&f.name, Rect::new(cr.x + 6.0, cr.y + 62.0, tw - 12.0, 16.0), 10.5, 600, INK_PRIMARY, 1, false);
                d2d.draw_text(&format_bytes(f.size_bytes), Rect::new(cr.x + 6.0, cr.y + 80.0, tw - 12.0, 14.0), 9.5, 400, INK_MUTED, 1, false);
                layout.push(Rect::new(cr.x, cr.y + 28.0, cr.w, cr.h - 28.0), HitAction::ShelfOpenFile(f.path.clone()), CursorKind::Hand, 20);
            }
        }
        d2d.pop_clip();
    } else {
        if state.clipboard_items.is_empty() {
            draw_nusa_card(d2d, list, 12.0);
            d2d.draw_text("Sao chép (Ctrl+C) bất kỳ văn bản nào để lưu lịch sử tại đây.", list.inset(14.0, 24.0), 11.0, 400, INK_MUTED, 1, true);
            return;
        }
        // 2-column C# clipboard grid!
        let gap = 8.0;
        let cw = (list.w - gap) * 0.5;
        let ch = 66.0;
        d2d.push_clip(list);
        for (idx, c) in state.clipboard_items.iter().enumerate() {
            let row = idx / 2;
            let col = idx % 2;
            let cr = Rect::new(list.x + (col as f32) * (cw + gap), list.y + (row as f32) * (ch + gap) - state.list_scroll, cw, ch);
            if cr.bottom() >= list.y && cr.y <= list.bottom() {
                d2d.fill_round_rect(cr, 11.0, if c.pinned { SKY.with_alpha(0.12) } else { CARD_BG });
                d2d.stroke_round_rect(cr, 11.0, if c.pinned { SKY.with_alpha(0.38) } else { CARD_BORDER }, 1.0);
                let single = c.text.replace(['\r', '\n'], " ");
                d2d.draw_text(&single, Rect::new(cr.x + 10.0, cr.y + 7.0, cw - 20.0, 28.0), 10.5, 400, INK_PRIMARY, 0, true);
                let by = cr.bottom() - 24.0;
                if by >= list.y && by + 19.0 <= list.bottom() {
                    draw_mono_pill(d2d, Rect::new(cr.x + 8.0, by, 44.0, 19.0), "Chép", false, HitAction::ClipCopy(c.text.clone()), layout);
                    draw_mono_pill(d2d, Rect::new(cr.x + 56.0, by, 42.0, 19.0), "Ghim", c.pinned, HitAction::ClipTogglePin(c.id.clone()), layout);
                    let del = Rect::new(cr.right() - 24.0, by, 18.0, 19.0);
                    d2d.draw_text("×", del, 12.0, 600, INK_MUTED, 1, false);
                    layout.push(del, HitAction::ClipDelete(c.id.clone()), CursorKind::Hand, 22);
                }
            }
        }
        d2d.pop_clip();
    }
}

// ============================================================================
// PAGE 7: FOCUS & WELLNESS (Exact C# FocusWellnessPage.tsx!)
// Top 2 equal cards (Circular Ring Pomodoro + Water 250/500/-) + Bottom Hẹn giờ nhanh!
// ============================================================================
pub fn render_focus_page(
    d2d: &mut D2DRenderer,
    state: &AppState,
    area: Rect,
    glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let gap = if area.h < 150.0 { 7.0 } else { 10.0 };
    let strip_h = if area.h < 150.0 { 32.0 } else { 38.0 };
    let top_h = (area.h - strip_h - gap).max(84.0);
    let cw = (area.w - gap) * 0.5;
    let narrow_c = cw < 196.0;

    // Left Card: Pomodoro with circular SVG-style ring (scales cleanly to ANY px!)
    let pc = Rect::new(area.x, area.y, cw, top_h);
    draw_nusa_card(d2d, pc, 14.0);
    draw_icon(d2d, "flame", pc.x + 14.0, pc.y + 16.0, 12.5, AMBER);
    d2d.draw_text(if narrow_c { "Pomo" } else { "Pomodoro" }, Rect::new(pc.x + 24.0, pc.y + 8.0, 74.0, 16.0), 11.0, 700, WHITE, 0, false);

    // Mini 25p / 5p / 15p pills top-right
    let mpw = if narrow_c { 25.0 } else { 30.0 };
    let mut mx = pc.right() - 8.0;
    for (i, lbl) in [(2u8, "15p"), (1u8, "5p"), (0u8, "25p")] {
        mx -= mpw;
        draw_mono_pill(d2d, Rect::new(mx, pc.y + 7.0, mpw, 19.0), lbl, state.pomo_mode == i, HitAction::PomoSetMode(i), layout);
        mx -= 3.0;
    }

    let total_sec = match state.pomo_mode { 1 => 5 * 60, 2 => 15 * 60, _ => 25 * 60 } as f32;
    let frac = 1.0 - (state.pomo_remaining_secs as f32 / total_sec).clamp(0.0, 1.0);
    let ring_r = ((top_h - 36.0) * 0.42).clamp(20.0, 29.0);
    let rcx = pc.x + 14.0 + ring_r;
    let rcy = pc.y + 28.0 + (top_h - 32.0) * 0.5;
    d2d.draw_arc_ring(rcx, rcy, ring_r, if state.pomo_running { frac.max(0.04) } else { 1.0 }, glow[0], WHITE.with_alpha(0.12), 3.6);
    let mm = state.pomo_remaining_secs / 60;
    let ss = state.pomo_remaining_secs % 60;
    d2d.draw_text(&format!("{mm:02}:{ss:02}"), Rect::new(rcx - ring_r, rcy - 9.0, ring_r * 2.0, 18.0), if ring_r < 24.0 { 11.0 } else { 13.0 }, 700, WHITE, 1, false);

    let bx = rcx + ring_r + 10.0;
    let bw = (pc.right() - bx - 10.0).max(58.0);
    let btn_h = if top_h < 104.0 { 20.0 } else { 23.0 };
    let btn_gap = if top_h < 104.0 { 4.0 } else { 6.0 };
    let by1 = (rcy - btn_h - btn_gap * 0.5).max(pc.y + 30.0);
    let by2 = (by1 + btn_h + btn_gap).min(pc.bottom() - btn_h - 5.0);
    draw_mono_pill(d2d, Rect::new(bx, by1, bw, btn_h), if state.pomo_running { "Dừng" } else { "Chạy" }, true, HitAction::PomoToggle, layout);
    draw_mono_pill(d2d, Rect::new(bx, by2, bw, btn_h), "Đặt lại", false, HitAction::PomoReset, layout);

    // Right Card: Water Wellness (+250ml, +500ml, -) — strictly non-overlapping at ANY height!
    let wc = Rect::new(pc.right() + gap, area.y, cw, top_h);
    draw_nusa_card(d2d, wc, 14.0);
    draw_icon(d2d, "droplet", wc.x + 14.0, wc.y + 16.0, 12.5, SKY);
    d2d.draw_text("Uống nước", Rect::new(wc.x + 24.0, wc.y + 8.0, 96.0, 16.0), 11.0, 700, WHITE, 0, false);

    let ml = state.prod.water_cups as u32 * 250;
    let goal = state.config.water_goal_ml.max(500);
    let pct = ((ml as f32 / goal as f32) * 100.0).min(100.0).round() as u32;
    d2d.draw_text(&format!("{pct}%"), Rect::new(wc.right() - 44.0, wc.y + 8.0, 34.0, 16.0), 11.0, 700, SKY, 2, false);

    let wbh = if top_h < 104.0 { 20.0 } else { 22.0 };
    let wby = wc.bottom() - wbh - 7.0;
    let bar_y = wby - 12.0;
    let val_h = (bar_y - (wc.y + 24.0)).max(18.0);
    let val_y = wc.y + 24.0 + (val_h - 20.0).max(0.0) * 0.45;
    d2d.draw_text(
        &format!("{:.2}L / {:.1}L", ml as f32 / 1000.0, goal as f32 / 1000.0),
        Rect::new(wc.x + 12.0, val_y, wc.w - 24.0, 20.0),
        if top_h < 104.0 { 14.0 } else { 16.5 },
        700,
        WHITE,
        0,
        false,
    );
    let bar = Rect::new(wc.x + 12.0, bar_y, wc.w - 24.0, 5.0);
    d2d.fill_round_rect(bar, 2.5, WHITE.with_alpha(0.14));
    d2d.fill_round_rect(Rect::new(bar.x, bar.y, (bar.w * (ml as f32 / goal as f32).clamp(0.0, 1.0)).max(3.0), 5.0), 2.5, SKY);

    let minus_w = 22.0;
    let b_avail = (wc.w - 24.0 - minus_w - 10.0).max(60.0);
    let b1_w = b_avail * 0.5;
    let b1 = Rect::new(wc.x + 12.0, wby, b1_w, wbh);
    let b2 = Rect::new(b1.right() + 5.0, wby, b1_w, wbh);
    let b3 = Rect::new(b2.right() + 5.0, wby, minus_w, wbh);
    draw_mono_pill(d2d, b1, if narrow_c { "+250" } else { "+250ml" }, true, HitAction::WaterDelta(1), layout);
    draw_mono_pill(d2d, b2, if narrow_c { "+500" } else { "+500ml" }, false, HitAction::WaterDelta(2), layout);
    draw_mono_pill(d2d, b3, "−", false, HitAction::WaterDelta(-1), layout);

    // Bottom Strip: Hẹn giờ nhanh (1p | 3p | 5p | 10p | 15p) — responsive at ANY width!
    let st = Rect::new(area.x, pc.bottom() + gap, area.w, strip_h);
    draw_nusa_card(d2d, st, 12.0);
    draw_icon(d2d, "hourglass", st.x + 16.0, st.y + strip_h * 0.5, 13.0, VIOLET);
    let lbl_w = if area.w < 410.0 { 86.0 } else { 108.0 };
    d2d.draw_text(if area.w < 410.0 { "Hẹn nhanh" } else { "Hẹn giờ nhanh" }, Rect::new(st.x + 28.0, st.y, lbl_w, strip_h), 11.0, 600, INK_PRIMARY, 0, false);

    if state.quick_timer_running {
        let qm = state.quick_timer_remaining_secs / 60;
        let qs = state.quick_timer_remaining_secs % 60;
        d2d.draw_text(&format!("Đang đếm  {qm:02}:{qs:02}"), Rect::new(st.x + 30.0 + lbl_w, st.y, 130.0, strip_h), 12.5, 700, VIOLET, 0, false);
        draw_mono_pill(d2d, Rect::new(st.right() - 64.0, st.y + (strip_h - 22.0) * 0.5, 56.0, 22.0), "Hủy", true, HitAction::QuickTimerCancel, layout);
    } else {
        let qw = ((st.w - lbl_w - 58.0) / 5.0).clamp(28.0, 38.0);
        let qgap = 4.0;
        let mut qx = st.right() - 8.0;
        let qy = st.y + (strip_h - 22.0) * 0.5;
        for (mins, lbl) in [(15u32, "15p"), (10, "10p"), (5, "5p"), (3, "3p"), (1, "1p")] {
            qx -= qw;
            draw_mono_pill(d2d, Rect::new(qx, qy, qw, 22.0), lbl, false, HitAction::QuickTimerStart(mins * 60), layout);
            qx -= qgap;
        }
    }
}

// ============================================================================
// PAGE 8: LAPTOP TOOLS (Responsive proportional 4-row layout for ANY px!)
// ============================================================================
pub fn render_laptop_page(
    d2d: &mut D2DRenderer,
    state: &AppState,
    area: Rect,
    _glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let gap = if area.h < 180.0 { 5.0 } else { 8.0 };
    let avail = (area.h - gap * 3.0).max(116.0);
    let r1_h = (avail * 0.30).clamp(38.0, 54.0);
    let r2_h = (avail * 0.23).clamp(28.0, 38.0);
    let r3_h = (avail * 0.23).clamp(28.0, 38.0);
    let r4_h = (avail - r1_h - r2_h - r3_h).clamp(26.0, 36.0);

    // Row 1: 3 Equal Toggle Cards (Mic, Keep Awake, Stealth Shield)
    let c3w = (area.w - gap * 2.0) / 3.0;
    let cards = [
        (
            if state.audio.mic_muted { "mic-off" } else { "mic" },
            if state.audio.mic_muted { "Mic Tắt" } else { "Mic Bật" },
            "Ctrl+Alt+M",
            state.audio.mic_muted,
            ROSE,
            HitAction::ToggleMicMute,
        ),
        (
            "coffee",
            "Giữ sáng",
            if state.config.keep_awake { "Đang bật" } else { "Chưa bật" },
            state.config.keep_awake,
            AMBER,
            HitAction::ToggleKeepAwake,
        ),
        (
            "shield",
            "Khiên ẩn",
            if state.config.stealth_shield { "Đang ẩn" } else { "Ctrl+Alt+S" },
            state.config.stealth_shield,
            EMERALD,
            HitAction::ToggleStealthShield,
        ),
    ];
    for (i, (ico, title, sub, active, col, act)) in cards.into_iter().enumerate() {
        let cr = Rect::new(area.x + (i as f32) * (c3w + gap), area.y, c3w, r1_h);
        d2d.fill_round_rect(cr, 12.0, if active { col.with_alpha(0.16) } else { CARD_BG });
        d2d.stroke_round_rect(cr, 12.0, if active { col.with_alpha(0.45) } else { CARD_BORDER }, 1.0);
        draw_icon(d2d, ico, cr.x + 18.0, cr.y + r1_h * 0.5, 15.0, if active { col } else { WHITE.with_alpha(0.82) });
        let ty = cr.y + (r1_h - 30.0).max(4.0) * 0.45;
        d2d.draw_text(title, Rect::new(cr.x + 32.0, ty, c3w - 36.0, 16.0), 10.8, 700, WHITE, 0, false);
        d2d.draw_text(sub, Rect::new(cr.x + 32.0, ty + 16.0, c3w - 36.0, 14.0), 9.2, 500, if active { col } else { INK_MUTED }, 0, false);
        layout.push(cr, act, CursorKind::Hand, 22);
    }

    // Row 2: Ambient Focus Sounds bar (Tắt | Mưa | Gió | Tập trung | Lửa ấm)
    let r2 = Rect::new(area.x, area.y + r1_h + gap, area.w, r2_h);
    draw_nusa_card(d2d, r2, 11.0);
    draw_icon(d2d, "volume", r2.x + 15.0, r2.y + r2_h * 0.5, 13.0, SKY);
    let snd_lbl_w = if area.w < 410.0 { 50.0 } else { 64.0 };
    d2d.draw_text("Âm nền", Rect::new(r2.x + 26.0, r2.y, snd_lbl_w, r2_h), 11.0, 600, WHITE, 0, false);
    let sounds = [
        (0u8, "Tắt", AmbientSoundKind::Off),
        (1, "Lo-fi", AmbientSoundKind::LofiChords),
        (2, "Mưa", AmbientSoundKind::Rain),
        (3, "Biển", AmbientSoundKind::Ocean),
        (6, "Brown", AmbientSoundKind::BrownNoise),
    ];
    let sbw = ((r2.w - snd_lbl_w - 54.0) / 5.0).clamp(38.0, 74.0);
    let mut sx = r2.right() - 8.0 - (sbw * 5.0 + 4.0 * 4.0);
    let sbh = (r2_h - 10.0).clamp(20.0, 22.0);
    let sby = r2.y + (r2_h - sbh) * 0.5;
    for (idx, lbl, kind) in sounds {
        draw_mono_pill(d2d, Rect::new(sx, sby, sbw, sbh), lbl, state.ambient_sound == kind, HitAction::SetAmbientSound(idx), layout);
        sx += sbw + 4.0;
    }

    // Row 3: 4 Windows Quick Shortcuts (Wi-Fi | Bluetooth | Tiết kiệm pin | Máy bay)
    let r3_y = r2.bottom() + gap;
    let c4w = (area.w - gap * 3.0) / 4.0;
    let shortcuts = [
        ("wifi", "Wi-Fi", "ms-settings:network-wifi"),
        ("bluetooth", "Bluetooth", "ms-settings:bluetooth"),
        ("bolt", if c4w < 96.0 { "Pin" } else { "Tiết kiệm pin" }, "ms-settings:powersleep"),
        ("plane", "Máy bay", "ms-settings:network-airplanemode"),
    ];
    for (i, (ico, lbl, uri)) in shortcuts.into_iter().enumerate() {
        let sr = Rect::new(area.x + (i as f32) * (c4w + gap), r3_y, c4w, r3_h);
        draw_nusa_card(d2d, sr, 10.0);
        draw_icon(d2d, ico, sr.x + 14.0, sr.y + r3_h * 0.5, 12.5, WHITE.with_alpha(0.82));
        d2d.draw_text(lbl, Rect::new(sr.x + 25.0, sr.y, c4w - 29.0, r3_h), 10.2, 600, INK_PRIMARY, 0, false);
        layout.push(sr, HitAction::OpenMsSettings(uri.into()), CursorKind::Hand, 22);
    }

    // Row 4: Audio Output, Night Light & Eco Laptop strip
    let r4 = Rect::new(area.x, r3_y + r3_h + gap, area.w, r4_h);
    draw_nusa_card(d2d, r4, 11.0);
    draw_icon(d2d, "headphones", r4.x + 15.0, r4.y + r4_h * 0.5, 13.0, EMERALD);
    let pw = if area.w < 410.0 { 58.0 } else { 70.0 };
    let p_total = pw * 3.0 + 18.0;
    d2d.draw_text(
        &format!("Loa {}% · Pin {}%", (state.audio.master_volume * 100.0).round() as u32, state.stats.battery_percent),
        Rect::new(r4.x + 28.0, r4.y, (r4.w - p_total - 32.0).max(70.0), r4_h),
        10.5,
        500,
        INK_PRIMARY,
        0,
        false,
    );
    let r4bh = (r4_h - 8.0).clamp(19.0, 22.0);
    let r4by = r4.y + (r4_h - r4bh) * 0.5;
    let p3 = Rect::new(r4.right() - 8.0 - pw, r4by, pw, r4bh);
    let p2 = Rect::new(p3.x - 5.0 - pw, r4by, pw, r4bh);
    let p1 = Rect::new(p2.x - 5.0 - pw, r4by, pw, r4bh);
    draw_mono_pill(d2d, p1, "Ánh ấm", state.config.night_light_warm, HitAction::ToggleNightLight, layout);
    draw_mono_pill(d2d, p2, "Eco Pin", state.config.eco_laptop_mode, HitAction::ToggleEcoMode, layout);
    draw_mono_pill(d2d, p3, "Mixer ↗", false, HitAction::SelectTab("audio".into()), layout);
}

// ============================================================================
// PAGE 9: CALENDAR (LEFT SQUARE GRID) + SELECTED DAY TASKS (RIGHT)
// ============================================================================
pub fn render_tasks_page(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    area: Rect,
    glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let gap = if area.w < 420.0 { 8.0 } else { 12.0 };
    let cal_w = (area.w * 0.44).clamp(158.0, 236.0);
    let cal_box = Rect::new(area.x, area.y, cal_w, area.h);
    draw_nusa_card(d2d, cal_box, 14.0);

    let now = Local::now();
    let is_cur_month = state.cal_year == now.year() && state.cal_month == now.month();
    d2d.draw_text(&format!("Thg {}, {}", state.cal_month, state.cal_year), Rect::new(cal_box.x + 10.0, cal_box.y + 7.0, 88.0, 20.0), 11.5, 700, WHITE, 0, false);

    let next_m = Rect::new(cal_box.right() - 26.0, cal_box.y + 6.0, 20.0, 20.0);
    let prev_m = Rect::new(next_m.x - 24.0, cal_box.y + 6.0, 20.0, 20.0);
    draw_mono_pill(d2d, prev_m, "‹", false, HitAction::CalPrevMonth, layout);
    draw_mono_pill(d2d, next_m, "›", false, HitAction::CalNextMonth, layout);
    if !is_cur_month {
        draw_mono_pill(d2d, Rect::new(prev_m.x - 52.0, cal_box.y + 6.0, 48.0, 20.0), "Hôm nay", false, HitAction::CalJumpToday, layout);
    }

    let cell_w = (cal_w - 16.0) / 7.0;
    let dow_y = cal_box.y + 31.0;
    for (i, dname) in ["T2", "T3", "T4", "T5", "T6", "T7", "CN"].iter().enumerate() {
        d2d.draw_text(
            dname,
            Rect::new(cal_box.x + 8.0 + (i as f32) * cell_w, dow_y, cell_w, 14.0),
            9.5,
            600,
            if i == 6 { ROSE.with_alpha(0.85) } else { INK_MUTED },
            1,
            false,
        );
    }

    let cells = build_month_grid(state.cal_year, state.cal_month);
    let rows = (cells.len() / 7).max(5) as f32;
    let grid_y = dow_y + 16.0;
    let cell_h = ((cal_box.bottom() - grid_y - 6.0) / rows).min(24.0);
    let today_iso = now.format("%Y-%m-%d").to_string();

    for (idx, cell) in cells.iter().enumerate() {
        let r = (idx / 7) as f32;
        let c = (idx % 7) as f32;
        let cr = Rect::new(cal_box.x + 8.0 + c * cell_w + 1.0, grid_y + r * cell_h + 1.0, cell_w - 2.0, cell_h - 2.0);
        let iso = cell.iso();
        let is_sel = iso == state.selected_date_iso;
        let is_today = iso == today_iso;
        let has_task = state.prod.tasks.iter().any(|t| t.date_iso == iso);

        if is_sel {
            d2d.fill_round_rect(cr, 7.0, WHITE);
        } else if is_today {
            d2d.fill_round_rect(cr, 7.0, glow[0].with_alpha(0.28));
        }
        let col = if is_sel { DARK_INK } else if !cell.in_month { WHITE.with_alpha(0.24) } else { INK_PRIMARY };
        d2d.draw_text(&cell.day.to_string(), cr, 10.5, if is_sel || is_today { 700 } else { 500 }, col, 1, false);
        if has_task {
            d2d.fill_circle(cr.x + cr.w * 0.5, cr.bottom() - 2.5, 1.6, if is_sel { DARK_INK } else { glow[0] });
        }
        layout.push(cr, HitAction::CalSelectDate(iso), CursorKind::Hand, 22);
    }

    // Right: Day Header + Progress bar + Unified Add Input + Task List
    let rx = cal_box.right() + gap;
    let rw = (area.right() - rx).max(140.0);
    let day_tasks: Vec<_> = state.prod.tasks.iter().filter(|t| t.date_iso == state.selected_date_iso).cloned().collect();
    let done_cnt = day_tasks.iter().filter(|t| t.done).count();
    let hdr = if state.selected_date_iso == today_iso {
        format!("Hôm nay ({done_cnt}/{})", day_tasks.len())
    } else {
        format!("Ngày {} ({done_cnt}/{})", state.selected_date_iso, day_tasks.len())
    };
    d2d.draw_text(&hdr, Rect::new(rx, area.y + 1.0, rw, 20.0), 12.0, 700, WHITE, 0, false);

    let mut cur_y = area.y + 23.0;
    if !day_tasks.is_empty() {
        let p_bar = Rect::new(rx, cur_y, rw, 3.5);
        d2d.fill_round_rect(p_bar, 1.75, WHITE.with_alpha(0.12));
        let frac = (done_cnt as f32 / day_tasks.len() as f32).clamp(0.0, 1.0);
        if frac > 0.01 {
            d2d.fill_round_rect(Rect::new(p_bar.x, p_bar.y, (p_bar.w * frac).max(4.0), 3.5), 1.75, EMERALD);
        }
        cur_y += 9.0;
    }

    let add_w = 28.0;
    let draft_raw = state.input_text(&InputFieldId::TaskTime).trim().to_string();
    let draft_valid = parse_hhmmss(&draft_raw);
    let has_draft_time = draft_valid.is_some();
    let time_lbl = match draft_valid {
        Some((h, m, s)) => format_12h_hhmmss(h, m, s),
        None => "--:--:--".into(),
    };
    let time_w = if has_draft_time { 92.0 } else { 70.0 };
    let in_r = Rect::new(rx, cur_y, (rw - add_w - time_w - 10.0).max(80.0), 28.0);
    draw_input_box(d2d, state, in_r, InputFieldId::TaskNew, "Thêm công việc mới...", false, glow[0], layout);

    let time_r = Rect::new(in_r.right() + 5.0, cur_y, time_w, 28.0);
    let time_on = state.task_time_picker_open || has_draft_time;
    let time_col = AMBER;
    d2d.fill_round_rect(time_r, 9.0, if time_on { time_col.with_alpha(0.18) } else { PILL_BG });
    d2d.stroke_round_rect(
        time_r,
        9.0,
        if time_on { time_col.with_alpha(0.55) } else { PILL_BORDER },
        1.0,
    );
    draw_icon(
        d2d,
        "bell",
        time_r.x + 11.0,
        time_r.y + 14.0,
        10.0,
        if time_on { time_col } else { WHITE.with_alpha(0.76) },
    );
    d2d.draw_text(
        &time_lbl,
        Rect::new(time_r.x + 17.0, time_r.y, time_w - 20.0, 28.0),
        9.2,
        if has_draft_time { 700 } else { 600 },
        if time_on { time_col } else { INK_MUTED },
        1,
        false,
    );
    layout.push(time_r, HitAction::TaskTimeTogglePicker, CursorKind::Hand, 24);

    let add_r = Rect::new(time_r.right() + 5.0, cur_y, add_w, 28.0);
    d2d.fill_round_rect(add_r, 9.0, WHITE);
    draw_icon(d2d, "plus", add_r.x + 14.0, add_r.y + 14.0, 12.0, DARK_INK);
    layout.push(add_r, HitAction::TaskAdd, CursorKind::Hand, 22);

    // Tactile international 12h visual spinner: [▲ 06 ▼] : [▲ 14 ▼] : [▲ 19 ▼] [AM|PM] [Bỏ]
    let mut list_top = in_r.bottom() + 8.0;
    if state.task_time_picker_open {
        let tp_h = 46.0;
        let tp = Rect::new(rx, list_top, rw, tp_h);
        let hovered = state.hovered_action.as_deref();
        let (h12_opt, m_opt, s_opt, is_pm) = match draft_valid {
            Some((h24, m, s)) => {
                let (h12, pm) = to_12h(h24);
                (Some(h12), Some(m), Some(s), pm)
            }
            None => (None, None, None, chrono::Timelike::hour(&chrono::Local::now()) >= 12),
        };

        let seg_w = if rw >= 300.0 { 42.0 } else { 36.0 };
        let col_w = 8.0;
        let ampm_w = 38.0;
        let clr_w = 34.0;
        let show_lbl = rw >= 292.0;
        let lbl_w = if show_lbl { 44.0 } else { 0.0 };
        if show_lbl {
            d2d.draw_text(
                "Hẹn giờ",
                Rect::new(tp.x + 1.0, tp.y, lbl_w, tp_h),
                9.8,
                600,
                if has_draft_time { AMBER } else { INK_MUTED },
                0,
                false,
            );
        }

        let mut sx = tp.x + lbl_w;
        let parts: [(u8, String); 3] = [
            (0, h12_opt.map(|v| format!("{v:02}")).unwrap_or_else(|| "--".into())),
            (1, m_opt.map(|v| format!("{v:02}")).unwrap_or_else(|| "--".into())),
            (2, s_opt.map(|v| format!("{v:02}")).unwrap_or_else(|| "--".into())),
        ];
        for (idx, (part, num_str)) in parts.into_iter().enumerate() {
            let box_r = Rect::new(sx, tp.y + 1.0, seg_w, tp_h - 2.0);
            let up_r = Rect::new(box_r.x, box_r.y, box_r.w, 12.0);
            let mid_r = Rect::new(box_r.x, box_r.y + 12.0, box_r.w, box_r.h - 24.0);
            let dn_r = Rect::new(box_r.x, box_r.bottom() - 12.0, box_r.w, 12.0);
            let up_key = format!("TaskTimeStep({part}, 1)");
            let dn_key = format!("TaskTimeStep({part}, -1)");
            let foc_key = format!("TaskTimeFocusPart({part})");
            let up_hov = hovered == Some(up_key.as_str());
            let dn_hov = hovered == Some(dn_key.as_str());
            let mid_hov = hovered == Some(foc_key.as_str());
            let is_typing = state.task_time_active_part == Some(part);
            let any_hov = up_hov || dn_hov || mid_hov || is_typing;

            d2d.fill_round_rect(
                box_r,
                9.0,
                if is_typing {
                    AMBER.with_alpha(0.18)
                } else if any_hov {
                    WHITE.with_alpha(0.095)
                } else {
                    WHITE.with_alpha(0.055)
                },
            );
            d2d.stroke_round_rect(
                box_r,
                9.0,
                if is_typing {
                    AMBER
                } else if any_hov {
                    AMBER.with_alpha(0.70)
                } else {
                    AMBER.with_alpha(0.28)
                },
                if is_typing { 1.5 } else { 1.0 },
            );
            d2d.draw_text("▲", up_r, 7.6, 700, if up_hov { AMBER } else { INK_MUTED }, 1, false);
            let disp_num = if is_typing && !state.task_time_digit_buf.is_empty() {
                format!("{}_", state.task_time_digit_buf)
            } else {
                num_str
            };
            d2d.draw_text(
                &disp_num,
                Rect::new(box_r.x, box_r.y + 12.0, box_r.w, 20.0),
                13.0,
                700,
                if is_typing { AMBER } else if has_draft_time { WHITE } else { INK_MUTED },
                1,
                false,
            );
            d2d.draw_text("▼", dn_r, 7.6, 700, if dn_hov { AMBER } else { INK_MUTED }, 1, false);

            // Top strip = +1, Middle number = click & type directly, Bottom strip = -1
            layout.push(up_r, HitAction::TaskTimeStep(part, 1), CursorKind::Hand, 25);
            layout.push(mid_r, HitAction::TaskTimeFocusPart(part), CursorKind::IBeam, 26);
            layout.push(dn_r, HitAction::TaskTimeStep(part, -1), CursorKind::Hand, 25);

            sx += seg_w;
            if idx < 2 {
                d2d.draw_text(":", Rect::new(sx, tp.y + 1.0, col_w, tp_h - 2.0), 12.5, 700, AMBER.with_alpha(0.85), 1, false);
                sx += col_w;
            }
        }

        // Stacked AM | PM toggle
        let ap_r = Rect::new(sx + 6.0, tp.y + 1.0, ampm_w, tp_h - 2.0);
        d2d.fill_round_rect(ap_r, 9.0, WHITE.with_alpha(0.055));
        d2d.stroke_round_rect(ap_r, 9.0, WHITE.with_alpha(0.14), 1.0);
        let am_r = Rect::new(ap_r.x + 2.0, ap_r.y + 2.0, ap_r.w - 4.0, (ap_r.h - 4.0) * 0.5);
        let pm_r = Rect::new(ap_r.x + 2.0, am_r.bottom(), ap_r.w - 4.0, (ap_r.h - 4.0) * 0.5);
        if !is_pm {
            d2d.fill_round_rect(am_r, 7.0, AMBER);
        } else {
            d2d.fill_round_rect(pm_r, 7.0, AMBER);
        }
        d2d.draw_text("AM", am_r, 9.0, 700, if !is_pm { DARK_INK } else { INK_MUTED }, 1, false);
        d2d.draw_text("PM", pm_r, 9.0, 700, if is_pm { DARK_INK } else { INK_MUTED }, 1, false);
        layout.push(am_r, HitAction::TaskTimeSetAmPm(false), CursorKind::Hand, 25);
        layout.push(pm_r, HitAction::TaskTimeSetAmPm(true), CursorKind::Hand, 25);

        // Clear ("Bỏ") pill
        let clr_r = Rect::new((ap_r.right() + 6.0).min(tp.right() - clr_w), tp.y + (tp_h - 24.0) * 0.5, clr_w, 24.0);
        d2d.fill_round_rect(clr_r, 12.0, ROSE.with_alpha(0.16));
        d2d.stroke_round_rect(clr_r, 12.0, ROSE.with_alpha(0.32), 0.9);
        d2d.draw_text("Bỏ", clr_r, 9.8, 600, ROSE, 1, false);
        layout.push(clr_r, HitAction::TaskTimeClear, CursorKind::Hand, 24);

        // Alarm Ringtone Selector row right underneath: [♪ Chuông: Dịu nhẹ] [+ Chọn file]
        let ring_y = tp.bottom() + 5.0;
        let ring_lbl = crate::services::sound::alarm_kind_label(state.config.alarm_sound_kind);
        let ring_txt = if state.config.alarm_sound_kind == 4 && !state.config.custom_alarm_path.is_empty() {
            let fn_s = std::path::Path::new(&state.config.custom_alarm_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Tùy chọn");
            let short: String = fn_s.chars().take(12).collect();
            format!("♪ {short}")
        } else {
            format!("♪ {ring_lbl}")
        };
        let cyc_w = (rw - 84.0).clamp(112.0, 178.0);
        let cyc_r = Rect::new(rx, ring_y, cyc_w, 22.0);
        d2d.fill_round_rect(cyc_r, 11.0, AMBER.with_alpha(0.14));
        d2d.stroke_round_rect(cyc_r, 11.0, AMBER.with_alpha(0.38), 1.0);
        d2d.draw_text(&ring_txt, cyc_r, 9.5, 600, AMBER, 1, false);
        layout.push(cyc_r, HitAction::TaskAlarmCycleSound, CursorKind::Hand, 24);

        let pick_r = Rect::new(cyc_r.right() + 6.0, ring_y, 78.0, 22.0);
        d2d.fill_round_rect(pick_r, 11.0, PILL_BG);
        d2d.stroke_round_rect(pick_r, 11.0, PILL_BORDER, 1.0);
        d2d.draw_text("+ Chuông...", pick_r, 9.5, 600, INK_PRIMARY, 1, false);
        layout.push(pick_r, HitAction::TaskAlarmPickCustomSound, CursorKind::Hand, 24);

        list_top = ring_y + 28.0;
    }

    let list_r = Rect::new(rx, list_top, rw, (area.bottom() - list_top).max(40.0));
    layout.scroll_list_rect = list_r;
    if day_tasks.is_empty() {
        draw_icon(d2d, "calendar", list_r.x + list_r.w * 0.5, list_r.y + 24.0, 18.0, INK_MUTED);
        d2d.draw_text("Chưa có việc nào trong ngày này.", Rect::new(list_r.x, list_r.y + 40.0, list_r.w, 20.0), 10.5, 400, INK_MUTED, 1, false);
        return;
    }

    d2d.push_clip(list_r);
    let mut ty = list_r.y - state.list_scroll;
    for t in &day_tasks {
        let tr = Rect::new(list_r.x, ty, list_r.w, 29.0);
        if tr.bottom() >= list_r.y && tr.y <= list_r.bottom() {
            draw_nusa_card(d2d, tr, 9.0);
            let chk = Rect::new(tr.x + 7.0, tr.y + 6.5, 16.0, 16.0);
            if t.done {
                d2d.fill_circle(chk.x + 8.0, chk.y + 8.0, 7.5, EMERALD);
                d2d.draw_text("✓", chk, 10.0, 700, DARK_INK, 1, false);
            } else {
                d2d.stroke_ellipse(chk.x + 8.0, chk.y + 8.0, 7.0, 7.0, WHITE.with_alpha(0.42), 1.3);
            }
            let del = Rect::new(tr.right() - 24.0, tr.y + 4.5, 20.0, 20.0);
            d2d.draw_text("×", del, 13.0, 500, INK_MUTED, 1, false);

            let mut text_right = del.x - 4.0;
            if let Some(ref due) = t.due_time {
                let disp = match parse_hhmmss(due) {
                    Some((h, m, s)) => format_12h_badge(h, m, s),
                    None => due.clone(),
                };
                let bw = if disp.len() > 8 { 84.0 } else { 70.0 };
                let br = Rect::new(del.x - bw - 4.0, tr.y + 6.0, bw, 17.0);
                let col = if t.done {
                    INK_MUTED
                } else if t.reminded {
                    WHITE.with_alpha(0.55)
                } else {
                    AMBER
                };
                d2d.fill_round_rect(br, 8.5, if t.done { WHITE.with_alpha(0.05) } else { AMBER.with_alpha(0.14) });
                draw_icon(d2d, "bell", br.x + 9.0, br.y + 8.5, 8.5, col);
                d2d.draw_text(&disp, Rect::new(br.x + 14.0, br.y, br.w - 16.0, 17.0), 8.8, 700, col, 1, false);
                text_right = br.x - 6.0;
            }

            d2d.draw_text(&t.title, Rect::new(chk.right() + 8.0, tr.y, (text_right - chk.right() - 8.0).max(40.0), tr.h), 11.0, 500, if t.done { INK_MUTED } else { INK_PRIMARY }, 0, false);
            if tr.y >= list_r.y && tr.bottom() <= list_r.bottom() {
                layout.push(del, HitAction::TaskDelete(t.id.clone()), CursorKind::Hand, 24);
                layout.push(Rect::new(tr.x, tr.y, del.x - tr.x - 2.0, tr.h), HitAction::TaskToggle(t.id.clone()), CursorKind::Hand, 22);
            }
        }
        ty += 34.0;
    }
    d2d.pop_clip();
}

// ============================================================================
// PAGE 10: VAULT (Exact C# VaultPage.tsx — Segmented Capsule + Spaced OTP)
// ============================================================================
pub fn render_vault_page(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    area: Rect,
    _glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    // Segmented white-active capsule left + Khiên tàng hình emerald pill right (scales cleanly to 380px!)
    let sh_w = if area.w < 420.0 { 76.0 } else { 90.0 };
    let cap_w = (area.w - sh_w - 8.0).clamp(210.0, 286.0);
    let cap = Rect::new(area.x, area.y, cap_w, 26.0);
    d2d.fill_round_rect(cap, 13.0, WHITE.with_alpha(0.06));
    let ttl_lbl = format!("Tự hủy ({})", state.prod.ttl_items.len());
    let tw = (cap_w - 8.0) / 3.0;
    let tabs = [(0u8, "OTP 2FA"), (1u8, "Kiểm dịch"), (2u8, ttl_lbl.as_str())];
    for (i, (idx, lbl)) in tabs.into_iter().enumerate() {
        draw_mono_pill(d2d, Rect::new(cap.x + 2.0 + (i as f32) * (tw + 2.0), cap.y + 2.0, tw, 22.0), lbl, state.vault_sub_tab == idx, HitAction::VaultSubTab(idx), layout);
    }

    let sh_r = Rect::new(area.right() - sh_w, area.y + 1.0, sh_w, 24.0);
    d2d.fill_round_rect(sh_r, 12.0, if state.config.stealth_shield { EMERALD.with_alpha(0.20) } else { PILL_BG });
    d2d.stroke_round_rect(sh_r, 12.0, if state.config.stealth_shield { EMERALD.with_alpha(0.50) } else { PILL_BORDER }, 1.0);
    draw_icon(d2d, "shield", sh_r.x + 12.0, sh_r.y + 12.0, 11.5, if state.config.stealth_shield { EMERALD } else { INK_MUTED });
    d2d.draw_text(if area.w < 420.0 { "Khiên" } else { "Khiên ẩn" }, Rect::new(sh_r.x + 21.0, sh_r.y, sh_w - 24.0, 24.0), 10.0, 600, if state.config.stealth_shield { EMERALD } else { INK_MUTED }, 0, false);
    layout.push(sh_r, HitAction::ToggleStealthShield, CursorKind::Hand, 22);

    let body = Rect::new(area.x, area.y + 34.0, area.w, (area.h - 34.0).max(60.0));
    if state.vault_sub_tab == 0 {
        // Sub-header + collapsible "+ Thêm 2FA" white pill
        d2d.draw_text("Chép 1 chạm · Tự xóa khỏi Clipboard sau 30s (Zero-Cloud DPAPI)", Rect::new(body.x, body.y, body.w - 94.0, 22.0), 10.5, 400, INK_MUTED, 0, false);
        draw_mono_pill(d2d, Rect::new(body.right() - 88.0, body.y, 88.0, 22.0), if state.otp_add_open { "Đóng form" } else { "+ Thêm 2FA" }, !state.otp_add_open, HitAction::OtpToggleAddForm, layout);

        let mut list_y = body.y + 28.0;
        if state.otp_add_open {
            let iw = 114.0;
            let sw_in = (body.w - iw - 68.0).max(80.0);
            draw_input_box(d2d, state, Rect::new(body.x, list_y, iw, 26.0), InputFieldId::OtpIssuer, "Tên (GitHub..)", false, EMERALD, layout);
            draw_input_box(d2d, state, Rect::new(body.x + iw + 6.0, list_y, sw_in, 26.0), InputFieldId::OtpSecret, "Mã Base32 Secret...", true, EMERALD, layout);
            draw_mono_pill(d2d, Rect::new(body.right() - 56.0, list_y, 56.0, 26.0), "Lưu", true, HitAction::OtpAdd, layout);
            list_y += 34.0;
        }

        let list = Rect::new(body.x, list_y, body.w, (body.bottom() - list_y).max(40.0));
        if state.secrets.otp_entries.is_empty() {
            draw_nusa_card(d2d, list, 12.0);
            d2d.draw_text("Chưa có tài khoản 2FA. Bấm '+ Thêm 2FA' để tạo mã TOTP ngoại tuyến an toàn.", list.inset(14.0, 16.0), 11.0, 400, INK_MUTED, 1, true);
        } else {
            let mut y = list.y;
            for entry in state.secrets.otp_entries.iter().take(3) {
                let rr = Rect::new(list.x, y, list.w, 40.0);
                draw_nusa_card(d2d, rr, 11.0);
                let (code, rem) = compute_totp_now(entry).unwrap_or(("------".into(), 30));
                let spaced = if code.len() == 6 { format!("{} {}", &code[..3], &code[3..]) } else { code.clone() };
                let del = Rect::new(rr.right() - 24.0, rr.y + 9.0, 20.0, 22.0);
                let copy_r = Rect::new(del.x - 64.0, rr.y + 9.0, 60.0, 22.0);
                let ring_x = copy_r.x - 36.0;
                let code_w = 88.0;
                let code_x = (ring_x - 14.0 - code_w).max(rr.x + 86.0);
                let iss_w = (code_x - rr.x - 16.0).max(66.0);
                d2d.draw_text(&entry.issuer, Rect::new(rr.x + 10.0, rr.y + 4.0, iss_w, 16.0), 11.0, 700, WHITE, 0, false);
                d2d.draw_text("TOTP 30s", Rect::new(rr.x + 10.0, rr.y + 21.0, iss_w, 14.0), 9.2, 400, INK_MUTED, 0, false);
                d2d.draw_text(&spaced, Rect::new(code_x, rr.y, code_w, rr.h), 15.5, 700, SKY, 0, false);
                d2d.draw_arc_ring(ring_x, rr.y + 20.0, 8.5, rem as f32 / entry.period.max(1) as f32, EMERALD, WHITE.with_alpha(0.14), 2.0);
                d2d.draw_text(&format!("{rem}s"), Rect::new(ring_x + 11.0, rr.y, 24.0, rr.h), 9.5, 600, INK_MUTED, 0, false);

                d2d.draw_text("×", del, 13.0, 600, INK_MUTED, 1, false);
                if rr.bottom() <= list.bottom() {
                    layout.push(del, HitAction::OtpDelete(entry.id.clone()), CursorKind::Hand, 22);
                    draw_mono_pill(d2d, copy_r, "Chép 30s", true, HitAction::OtpCopy(code), layout);
                }
                y += 45.0;
            }
        }
    } else if state.vault_sub_tab == 1 {
        let btn_w = 84.0;
        draw_input_box(d2d, state, Rect::new(body.x, body.y, body.w - btn_w - 6.0, 28.0), InputFieldId::LinkInspect, "Dán link rút gọn (bit.ly, tinyurl...) để soi đích thật...", false, SKY, layout);
        draw_mono_pill(d2d, Rect::new(body.right() - btn_w, body.y, btn_w, 28.0), "Soi link", true, HitAction::LinkInspectRun, layout);

        let res_r = Rect::new(body.x, body.y + 36.0, body.w, (body.h - 36.0).max(52.0));
        draw_nusa_card(d2d, res_r, 12.0);
        match &state.link_triage_result {
            None => d2d.draw_text("Gửi HEAD request (tắt JavaScript & không tải tệp) để giải nén chuỗi redirect và kiểm tra tên miền đích thật.", res_r.inset(14.0, 14.0), 11.0, 400, INK_MUTED, 0, true),
            Some(Ok(chain)) => {
                let final_url = chain.last().cloned().unwrap_or_default();
                let is_https = final_url.starts_with("https://");
                let badge_col = if is_https { EMERALD } else { AMBER };
                let badge = Rect::new(res_r.x + 12.0, res_r.y + 10.0, 80.0, 18.0);
                d2d.fill_round_rect(badge, 6.0, badge_col.with_alpha(0.22));
                d2d.draw_text(if is_https { "AN TOÀN" } else { "THẬN TRỌNG" }, badge, 9.5, 700, badge_col, 1, false);
                d2d.draw_text(&format!("{} bước chuyển hướng", chain.len()), Rect::new(badge.right() + 8.0, res_r.y + 10.0, 160.0, 18.0), 10.5, 500, INK_MUTED, 0, false);
                d2d.draw_text(&final_url, Rect::new(res_r.x + 12.0, res_r.y + 34.0, res_r.w - 24.0, 28.0), 11.0, 600, WHITE, 0, true);
                draw_mono_pill(d2d, Rect::new(res_r.right() - 102.0, res_r.bottom() - 28.0, 92.0, 22.0), "Mở an toàn ↗", true, HitAction::OpenExternalUrl(final_url), layout);
            }
            Some(Err(e)) => d2d.draw_text(e, res_r.inset(12.0, 12.0), 10.5, 500, ROSE, 0, true),
        }
    } else {
        draw_input_box(d2d, state, Rect::new(body.x, body.y, body.w - 118.0, 28.0), InputFieldId::TtlNote, "Dán tab URL / ghi chú tạm tự hủy...", false, AMBER, layout);
        draw_mono_pill(d2d, Rect::new(body.right() - 112.0, body.y, 52.0, 28.0), "+ 2g", true, HitAction::TtlAdd(2 * 3600), layout);
        draw_mono_pill(d2d, Rect::new(body.right() - 56.0, body.y, 56.0, 28.0), "+ 24g", false, HitAction::TtlAdd(24 * 3600), layout);

        let now_s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let mut y = body.y + 36.0;
        if state.prod.ttl_items.is_empty() {
            let em = Rect::new(body.x, y, body.w, (body.bottom() - y).max(40.0));
            draw_nusa_card(d2d, em, 12.0);
            d2d.draw_text("Bãi đỗ Tab & ghi chú tạm tự hủy — hết giờ tự động dọn sạch.", em.inset(12.0, 16.0), 11.0, 400, INK_MUTED, 1, true);
        } else {
            for item in state.prod.ttl_items.iter().take(3) {
                let rr = Rect::new(body.x, y, body.w, 30.0);
                draw_nusa_card(d2d, rr, 9.0);
                let rem_m = item.expires_unix.saturating_sub(now_s) / 60;
                let del = Rect::new(rr.right() - 24.0, rr.y + 4.0, 20.0, 22.0);
                d2d.draw_text("×", del, 13.0, 600, INK_MUTED, 1, false);
                layout.push(del, HitAction::TtlDelete(item.id.clone()), CursorKind::Hand, 22);
                d2d.draw_text(&format!("Còn {}p", rem_m), Rect::new(del.x - 56.0, rr.y, 52.0, rr.h), 10.0, 600, AMBER, 2, false);
                d2d.draw_text(&item.text, Rect::new(rr.x + 10.0, rr.y, del.x - rr.x - 68.0, rr.h), 11.0, 400, INK_PRIMARY, 0, false);
                y += 35.0;
            }
        }
    }
}

// ============================================================================
// PAGE 11: STUDIO (Exact C# StudioPage.tsx — 4 Sub-Tabs + 4-Col Capture Cards)
// ============================================================================
pub fn render_studio_page(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    area: Rect,
    glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    // Segmented capsule with 4 responsive sub-tabs + right Folder & Settings icons (zero collision at 380px!)
    let cap_w = (area.w - 64.0).clamp(240.0, 358.0);
    let cap = Rect::new(area.x, area.y, cap_w, 26.0);
    d2d.fill_round_rect(cap, 13.0, WHITE.with_alpha(0.06));
    let compact_s = cap_w < 310.0;
    let sw = (cap_w - 10.0) / 4.0;
    let sub_tabs = [
        (0u8, if compact_s { "Quay/Chụp" } else { "Quay / Chụp" }),
        (1, "Nhắc chữ"),
        (2, if compact_s { "QR ĐT" } else { "Gửi ĐT (QR)" }),
        (3, "Tua 60s"),
    ];
    for (i, (idx, lbl)) in sub_tabs.into_iter().enumerate() {
        draw_mono_pill(d2d, Rect::new(cap.x + 2.0 + (i as f32) * (sw + 2.0), cap.y + 2.0, sw, 22.0), lbl, state.studio_sub_tab == idx, HitAction::StudioSubTab(idx), layout);
    }
    draw_icon_btn(d2d, Rect::new(area.right() - 26.0, area.y, 26.0, 26.0), "settings", false, WHITE, HitAction::OpenSettingsSection(7), layout);
    draw_icon_btn(d2d, Rect::new(area.right() - 56.0, area.y, 26.0, 26.0), "folder", false, EMERALD, HitAction::CaptureOpenVideosDir, layout);

    let body = Rect::new(area.x, area.y + 34.0, area.w, (area.h - 34.0).max(60.0));
    if state.studio_sub_tab == 0 {
        // 4-column C# icon-top capture cards with guaranteed bottom breathing cushion at ANY px height!
        let gap = 7.0;
        let cw = (body.w - gap * 3.0) / 4.0;
        let ch = (body.h * 0.48).clamp(58.0, 72.0);
        let compact_card = ch < 64.0;
        let rec_lbl = if state.is_recording {
            format!("Dừng {:02}:{:02}", state.rec_elapsed_secs / 60, state.rec_elapsed_secs % 60)
        } else {
            "Quay MP4".into()
        };
        let cards = [
            ("scan", "Cắt & Sửa", "Chụp vùng · Vẽ", SKY, state.snip_active, HitAction::StudioSnipEdit),
            ("camera", "Chụp toàn màn", "Lưu PNG", EMERALD, false, HitAction::CaptureScreenshot),
            ("video", &rec_lbl, "H.264 MP4", ROSE, state.is_recording, HitAction::CaptureToggleRecord),
            ("folder", "Thư mục Ảnh", "Pictures", VIOLET, false, HitAction::CaptureOpenPicturesDir),
        ];
        for (i, (ico, title, sub, col, active, act)) in cards.into_iter().enumerate() {
            let cr = Rect::new(body.x + (i as f32) * (cw + gap), body.y, cw, ch);
            d2d.fill_round_rect(cr, 12.0, if active { col.with_alpha(0.24) } else { CARD_BG });
            d2d.stroke_round_rect(cr, 12.0, if active { col.with_alpha(0.65) } else { CARD_BORDER }, 1.0);
            let ico_y = cr.y + ch * 0.27;
            let title_y = cr.y + ch * 0.48;
            let sub_y = (cr.y + ch * 0.72).min(cr.bottom() - 18.0);
            draw_icon(d2d, ico, cr.x + cw * 0.5, ico_y, if compact_card { 15.5 } else { 17.0 }, col);
            d2d.draw_text(title, Rect::new(cr.x + 4.0, title_y, cw - 8.0, 15.0), if compact_card { 10.0 } else { 10.5 }, 700, WHITE, 1, false);
            d2d.draw_text(sub, Rect::new(cr.x + 4.0, sub_y, cw - 8.0, 13.0), 9.0, 400, INK_MUTED, 1, false);
            layout.push(cr, act, CursorKind::Hand, 22);
        }

        // Options row + recent captures with balanced rhythm
        let oy = body.y + ch + 10.0;
        draw_mono_pill(d2d, Rect::new(body.x, oy, 118.0, 23.0), "Quay con trỏ", state.config.capture_cursor, HitAction::CaptureToggleCursor, layout);
        draw_mono_pill(d2d, Rect::new(body.x + 124.0, oy, 132.0, 23.0), "Ẩn Notch khi quay", state.config.capture_hide_notch, HitAction::CaptureToggleHideNotch, layout);

        let ly = oy + 29.0;
        if state.recent_captures.is_empty() {
            d2d.draw_text("Gần đây: Ảnh chụp lưu Pictures\\MeNotch · Video H.264 lưu Videos\\MeNotch.", Rect::new(body.x, ly + 4.0, body.w, 26.0), 10.5, 400, INK_MUTED, 0, true);
        } else {
            let mut ry = ly;
            for item in state.recent_captures.iter().take(2) {
                let r = Rect::new(body.x, ry, body.w, 26.0);
                draw_nusa_card(d2d, r, 8.0);
                let name = std::path::Path::new(&item.file_path).file_name().and_then(|s| s.to_str()).unwrap_or(&item.file_path);
                d2d.draw_text(&format!("{name} · {}", format_bytes(item.size_bytes)), Rect::new(r.x + 10.0, r.y, r.w - 96.0, r.h), 10.5, 600, INK_PRIMARY, 0, false);
                draw_mono_pill(d2d, Rect::new(r.right() - 84.0, r.y + 2.0, 80.0, 22.0), "Thư mục ↗", true, HitAction::CaptureOpenFolder(item.file_path.clone()), layout);
                ry += 30.0;
            }
        }
    } else if state.studio_sub_tab == 1 {
        let pbox = Rect::new(body.x, body.y, body.w, (body.h - 34.0).max(56.0));
        draw_nusa_card(d2d, pbox, 12.0);
        d2d.push_clip(pbox.inset(10.0, 8.0));
        d2d.draw_text(&state.prod.teleprompter_script, Rect::new(pbox.x + 14.0, pbox.y + 10.0 - state.prompter_scroll, pbox.w - 28.0, 600.0), 15.0, 600, WHITE, 1, true);
        d2d.pop_clip();

        let cy = pbox.bottom() + 8.0;
        draw_mono_pill(d2d, Rect::new(body.x, cy, 86.0, 24.0), if state.prompter_playing { "Tạm dừng" } else { "Chạy chữ" }, true, HitAction::PrompterToggle, layout);
        draw_mono_pill(d2d, Rect::new(body.x + 92.0, cy, 62.0, 24.0), "Về đầu", false, HitAction::PrompterReset, layout);
        draw_mono_pill(d2d, Rect::new(body.x + 160.0, cy, 46.0, 24.0), "Chậm", false, HitAction::PrompterSpeedDelta(-8.0), layout);
        draw_mono_pill(d2d, Rect::new(body.x + 212.0, cy, 48.0, 24.0), "Nhanh", false, HitAction::PrompterSpeedDelta(8.0), layout);
        d2d.draw_text(&format!("Tốc độ: {:.0} px/s", state.prompter_speed), Rect::new(body.right() - 120.0, cy, 120.0, 24.0), 10.5, 500, INK_MUTED, 2, false);
    } else if state.studio_sub_tab == 2 {
        if let Some(ref info) = state.lan_share.info {
            let qr_sz = (body.h - 4.0).clamp(96.0, 148.0);
            let qr_y = body.y + ((body.h - qr_sz) * 0.5).max(0.0);
            let qr_box = Rect::new(body.x, qr_y, qr_sz, qr_sz);
            d2d.fill_round_rect(qr_box, 12.0, WHITE);
            let pad = 8.0;
            let cell = (qr_box.w - pad * 2.0) / (info.qr_size as f32);
            for y in 0..info.qr_size {
                for x in 0..info.qr_size {
                    if info.qr_modules[y * info.qr_size + x] {
                        d2d.fill_round_rect(Rect::new(qr_box.x + pad + (x as f32) * cell, qr_box.y + pad + (y as f32) * cell, cell + 0.3, cell + 0.3), 0.0, DARK_INK);
                    }
                }
            }
            let rx = qr_box.right() + 14.0;
            let rw = (body.right() - rx).max(120.0);
            let ty = qr_y;
            d2d.fill_circle(rx + 4.0, ty + 10.0, 3.5, EMERALD);
            d2d.draw_text("Đang phát cùng Wi-Fi", Rect::new(rx + 14.0, ty + 1.0, rw - 14.0, 18.0), 11.5, 700, EMERALD, 0, false);
            d2d.draw_text(&info.file_name, Rect::new(rx, ty + 22.0, rw, 18.0), 12.0, 700, WHITE, 0, false);
            let url_r = Rect::new(rx, ty + 42.0, rw, 18.0);
            d2d.draw_text(&info.url, url_r, 10.5, 500, SKY, 0, false);
            layout.push(url_r, HitAction::UtilCopyText(info.url.clone()), CursorKind::Hand, 22);
            let btn_y = (qr_box.bottom() - 25.0).max(ty + 66.0);
            if btn_y - (ty + 62.0) >= 22.0 {
                d2d.draw_text("Quét mã QR bằng điện thoại cùng Wi-Fi để tải trực tiếp không cần cài app.", Rect::new(rx, ty + 62.0, rw, (btn_y - (ty + 64.0)).min(30.0)), 10.0, 400, INK_MUTED, 0, true);
            }
            let b_gap = 6.0;
            draw_mono_pill(d2d, Rect::new(rx, btn_y, 82.0, 24.0), "Đổi tệp...", true, HitAction::LanPickAndShareFile, layout);
            draw_mono_pill(d2d, Rect::new(rx + 82.0 + b_gap, btn_y, 74.0, 24.0), "Chép link", false, HitAction::UtilCopyText(info.url.clone()), layout);
            if rx + 82.0 + b_gap + 74.0 + b_gap + 78.0 <= body.right() + 2.0 {
                draw_mono_pill(d2d, Rect::new(rx + 82.0 + b_gap + 74.0 + b_gap, btn_y, 78.0, 24.0), "Dừng phát", false, HitAction::LanStopShare, layout);
            } else {
                draw_mono_pill(d2d, Rect::new(body.right() - 78.0, ty, 78.0, 22.0), "Dừng phát", false, HitAction::LanStopShare, layout);
            }
        } else {
            draw_nusa_card(d2d, body, 12.0);
            let cx = body.x + body.w * 0.5;
            let sy = body.y + ((body.h - 90.0) * 0.48).max(8.0);
            draw_icon(d2d, "qr", cx, sy + 14.0, 22.0, SKY);
            d2d.draw_text("Chọn tệp từ máy hoặc kéo vào Shelf để tạo mã QR tải về điện thoại qua Wi-Fi!", Rect::new(body.x + 22.0, sy + 30.0, body.w - 44.0, 30.0), 10.5, 500, INK_MUTED, 1, true);
            draw_mono_pill(d2d, Rect::new(cx - 82.0, sy + 64.0, 164.0, 26.0), "+ Chọn tệp từ máy...", true, HitAction::LanPickAndShareFile, layout);
        }
    } else {
        // Sub-tab 3: Tua 60s (Per-App Live Audio Lens)
        draw_nusa_card(d2d, body, 12.0);
        draw_icon(d2d, "headphones", body.x + 22.0, body.y + 22.0, 16.0, glow[0]);
        d2d.draw_text("Bộ đệm âm thanh WASAPI (Tua lại 60s)", Rect::new(body.x + 38.0, body.y + 12.0, body.w - 50.0, 20.0), 12.5, 700, WHITE, 0, false);
        d2d.draw_text("Tách luồng âm thanh theo ứng dụng bằng WASAPI Loopback cục bộ. Bấm 'Âm thanh' để chỉnh từng ứng dụng hoặc quay video kèm âm thanh hệ thống.", Rect::new(body.x + 14.0, body.y + 40.0, body.w - 28.0, 40.0), 10.5, 400, INK_MUTED, 0, true);
        draw_mono_pill(d2d, Rect::new(body.x + 14.0, body.bottom() - 34.0, 124.0, 24.0), "Mở Mixer ứng dụng", true, HitAction::SelectTab("audio".into()), layout);
    }
}

// ============================================================================
// PAGE 12: REAL AI CODING AGENTS (Zero fakes — real processes + Focus Window!)
// ============================================================================
pub fn render_agents_page(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    area: Rect,
    _glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let hdr_h = 26.0;
    draw_icon(d2d, "bot", area.x + 10.0, area.y + hdr_h * 0.5, 14.0, SKY);
    d2d.draw_text("AI Coding Agents", Rect::new(area.x + 22.0, area.y, 120.0, hdr_h), 12.5, 700, WHITE, 0, false);

    let cnt_r = Rect::new(area.x + 146.0, area.y + 3.0, 88.0, 20.0);
    d2d.fill_round_rect(cnt_r, 10.0, EMERALD.with_alpha(0.18));
    d2d.stroke_round_rect(cnt_r, 10.0, EMERALD.with_alpha(0.45), 1.0);
    d2d.draw_text(&format!("Đang chạy: {}", state.live_agents.len()), cnt_r, 10.0, 700, EMERALD, 1, false);

    draw_mono_pill(d2d, Rect::new(area.right() - 72.0, area.y + 1.0, 72.0, 24.0), "Quét lại", false, HitAction::AgentsRefresh, layout);

    let list = Rect::new(area.x, area.y + hdr_h + 10.0, area.w, (area.h - hdr_h - 10.0).max(50.0));
    layout.scroll_list_rect = list;

    if state.live_agents.is_empty() {
        draw_nusa_card(d2d, list, 12.0);
        draw_icon(d2d, "bot", list.x + list.w * 0.5, list.y + 28.0, 22.0, INK_MUTED);
        d2d.draw_text("Chưa phát hiện AI Coding Agent nào đang chạy.", Rect::new(list.x + 16.0, list.y + 46.0, list.w - 32.0, 20.0), 11.5, 600, INK_PRIMARY, 1, false);
        d2d.draw_text("Hỗ trợ phát hiện thật: Antigravity, Codex CLI, Claude Code, Cursor, Windsurf, Aider.", Rect::new(list.x + 16.0, list.y + 66.0, list.w - 32.0, 20.0), 10.0, 400, INK_MUTED, 1, false);
        return;
    }

    d2d.push_clip(list);
    let mut y = list.y - state.list_scroll;
    for ag in &state.live_agents {
        let cr = Rect::new(list.x, y, list.w, 48.0);
        if cr.bottom() >= list.y && cr.y <= list.bottom() {
            draw_nusa_card(d2d, cr, 12.0);
            d2d.fill_circle(cr.x + 14.0, cr.y + 16.0, 4.0, ag.accent);
            let nw = d2d.measure_text_width(&ag.agent_name, 12.0, 700).ceil() + 6.0;
            d2d.draw_text(&ag.agent_name, Rect::new(cr.x + 26.0, cr.y + 7.0, nw, 18.0), 12.0, 700, WHITE, 0, false);

            let run_pill = Rect::new(cr.x + 28.0 + nw, cr.y + 8.0, 62.0, 16.0);
            d2d.fill_round_rect(run_pill, 8.0, EMERALD.with_alpha(0.18));
            d2d.draw_text("Đang chạy", run_pill, 9.0, 700, EMERALD, 1, false);

            let mins = ag.uptime_secs / 60;
            let meta = format!("PID {} · {:.0} MB RAM · {}p · {}", ag.pid, ag.ram_mb, mins, ag.exe_name);
            d2d.draw_text(&meta, Rect::new(cr.x + 26.0, cr.y + 27.0, cr.w - 96.0, 15.0), 10.0, 400, INK_MUTED, 0, false);

            if cr.y >= list.y && cr.bottom() <= list.bottom() {
                draw_mono_pill(d2d, Rect::new(cr.right() - 58.0, cr.y + 12.0, 48.0, 24.0), "Mở", false, HitAction::AgentFocusWindow(ag.pid), layout);
            }
        }
        y += 54.0;
    }
    d2d.pop_clip();
}

// ============================================================================
// PAGE 13: UTILITIES (Exact C# UtilitiesPage.tsx — 4-Col Triggers + 7/5 Notes/Mở nhanh!)
// ============================================================================
pub fn render_utilities_page(
    d2d: &mut D2DRenderer,
    state: &AppState,
    area: Rect,
    glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let gap = 7.0;
    let c5w = (area.w - gap * 4.0) / 5.0;
    let has_bar = state.picked_color.is_some()
        || !state.prod.saved_colors.is_empty()
        || state.ocr_result.is_some();
    let compact_u = has_bar && area.h < 194.0;
    let top_h = if compact_u { 52.0 } else { 58.0 };

    let ocr_sub = if state.ocr_busy || state.snip_active { "Đang chọn..." } else { "Cắt · Sửa" };
    let eye_sub = if state.eyedropper_active {
        "Đang chọn..."
    } else {
        state.picked_color.as_ref().map(|c| c.hex.as_str()).unwrap_or("Chấm màu")
    };
    let qr_active = state.lan_share.info.is_some();
    let qr_sub = if qr_active { "Đang phát ●" } else { "Chia sẻ LAN" };

    let triggers = [
        ("scan", "Smart OCR", ocr_sub, SKY, state.ocr_busy || state.snip_active, HitAction::UtilRunOcr),
        ("camera", "Chụp / Quay", "Ảnh & MP4", EMERALD, state.is_recording, HitAction::OpenStudioSubTab(0)),
        ("qr", "Gửi ĐT (QR)", qr_sub, AMBER, qr_active, HitAction::OpenStudioSubTab(2)),
        ("pipette", "Hút màu", eye_sub, VIOLET, state.eyedropper_active, HitAction::UtilToggleEyedropper),
        ("lock", "Khóa máy", "Lock PC", ROSE, false, HitAction::LockWorkstation),
    ];
    for (i, (ico, title, sub, col, active, act)) in triggers.into_iter().enumerate() {
        let cr = Rect::new(area.x + (i as f32) * (c5w + gap), area.y, c5w, top_h);
        d2d.fill_round_rect(cr, 11.0, if active { col.with_alpha(0.22) } else { CARD_BG });
        d2d.stroke_round_rect(cr, 11.0, if active { col.with_alpha(0.60) } else { CARD_BORDER }, 1.0);
        if compact_u {
            draw_icon(d2d, ico, cr.x + c5w * 0.5, cr.y + 14.5, 14.0, col);
            d2d.draw_text(title, Rect::new(cr.x + 3.0, cr.y + 25.0, c5w - 6.0, 13.0), 9.6, 700, WHITE, 1, false);
            d2d.draw_text(sub, Rect::new(cr.x + 3.0, cr.y + 38.0, c5w - 6.0, 11.0), 8.4, 500, if active { col } else { INK_MUTED }, 1, false);
        } else {
            draw_icon(d2d, ico, cr.x + c5w * 0.5, cr.y + 17.5, 15.0, col);
            d2d.draw_text(title, Rect::new(cr.x + 3.0, cr.y + 29.0, c5w - 6.0, 14.0), 10.0, 700, WHITE, 1, false);
            d2d.draw_text(sub, Rect::new(cr.x + 3.0, cr.y + 42.5, c5w - 6.0, 12.0), 8.8, 500, if active { col } else { INK_MUTED }, 1, false);
        }
        layout.push(cr, act, CursorKind::Hand, 22);
    }

    // Optional live OCR / Eyedropper + Saved Color Swatches bar
    let mut split_y = area.y + top_h + gap;
    let active_picked = state.picked_color.as_ref().map(|c| (c.hex.clone(), c.r, c.g, c.b)).or_else(|| {
        state
            .prod
            .saved_colors
            .first()
            .map(|c| (c.hex.clone(), c.r, c.g, c.b))
    });
    let bar_h = if compact_u { 26.0 } else { 30.0 };
    let show_ocr_bar = state.ocr_result.is_some() && (state.util_show_ocr_bar || active_picked.is_none());

    if show_ocr_bar {
        if let Some(ref ocr) = state.ocr_result {
            let cr = Rect::new(area.x, split_y, area.w, bar_h);
            draw_nusa_card(d2d, cr, 9.0);
            draw_icon(d2d, "scan", cr.x + 15.0, cr.y + bar_h * 0.5, 12.0, SKY);
            let mut right_edge = cr.right() - 6.0;
            if let Some((_, pr, pg, pb)) = active_picked {
                let sw_r = Rect::new(right_edge - 46.0, cr.y + (bar_h - 19.0) * 0.5, 46.0, 19.0);
                let scol = Rgba::new(pr as f32 / 255.0, pg as f32 / 255.0, pb as f32 / 255.0, 1.0);
                d2d.fill_round_rect(sw_r, 9.5, PILL_BG);
                d2d.stroke_round_rect(sw_r, 9.5, PILL_BORDER, 1.0);
                d2d.fill_circle(sw_r.x + 10.0, sw_r.y + 9.5, 4.5, scol);
                d2d.draw_text("Màu", Rect::new(sw_r.x + 17.0, sw_r.y, 26.0, 19.0), 9.2, 600, INK_PRIMARY, 0, false);
                layout.push(sw_r, HitAction::UtilShowOcrBar(false), CursorKind::Hand, 24);
                right_edge = sw_r.x - 5.0;
            }
            match ocr {
                Ok(txt) => {
                    let cp_r = Rect::new(right_edge - 50.0, cr.y + (bar_h - 19.0) * 0.5, 50.0, 19.0);
                    draw_mono_pill(d2d, cp_r, "Chép", true, HitAction::UtilCopyText(txt.clone()), layout);
                    let one_line = txt.replace(['\r', '\n'], " ");
                    d2d.draw_text(
                        &one_line,
                        Rect::new(cr.x + 26.0, cr.y, (cp_r.x - cr.x - 32.0).max(40.0), cr.h),
                        10.2,
                        600,
                        EMERALD,
                        0,
                        false,
                    );
                }
                Err(e) => {
                    d2d.draw_text(
                        e,
                        Rect::new(cr.x + 26.0, cr.y, (right_edge - cr.x - 30.0).max(40.0), cr.h),
                        10.0,
                        500,
                        ROSE,
                        0,
                        false,
                    );
                }
            }
            split_y += bar_h + gap;
        }
    } else if let Some((hex, pr, pg, pb)) = active_picked {
        let cr = Rect::new(area.x, split_y, area.w, bar_h);
        draw_nusa_card(d2d, cr, 9.0);
        let col = Rgba::new(pr as f32 / 255.0, pg as f32 / 255.0, pb as f32 / 255.0, 1.0);
        let sw_main = Rect::new(cr.x + 8.0, cr.y + (bar_h - 15.0) * 0.5, 15.0, 15.0);
        d2d.fill_round_rect(sw_main, 4.5, col);
        d2d.stroke_round_rect(sw_main, 4.5, WHITE.with_alpha(0.35), 1.0);

        let is_saved = state
            .prod
            .saved_colors
            .iter()
            .any(|s| s.hex.eq_ignore_ascii_case(&hex));
        let copy_r = Rect::new(cr.right() - 64.0, cr.y + (bar_h - 19.0) * 0.5, 58.0, 19.0);
        draw_mono_pill(d2d, copy_r, "Chép HEX", true, HitAction::UtilCopyText(hex.clone()), layout);
        let mut right_edge = if is_saved {
            let del_r = Rect::new(copy_r.x - 23.0, cr.y + (bar_h - 19.0) * 0.5, 19.0, 19.0);
            d2d.fill_round_rect(del_r, 6.0, ROSE.with_alpha(0.14));
            d2d.stroke_round_rect(del_r, 6.0, ROSE.with_alpha(0.32), 0.9);
            draw_icon(d2d, "trash", del_r.x + 9.5, del_r.y + 9.5, 9.5, ROSE);
            layout.push(del_r, HitAction::UtilDeleteSavedColor(hex.clone()), CursorKind::Hand, 24);
            del_r.x - 5.0
        } else {
            copy_r.x - 5.0
        };

        if state.ocr_result.is_some() {
            let ocr_chip = Rect::new(right_edge - 40.0, cr.y + (bar_h - 19.0) * 0.5, 40.0, 19.0);
            d2d.fill_round_rect(ocr_chip, 9.5, SKY.with_alpha(0.16));
            d2d.stroke_round_rect(ocr_chip, 9.5, SKY.with_alpha(0.42), 1.0);
            d2d.draw_text("OCR", ocr_chip, 9.2, 700, SKY, 1, false);
            layout.push(ocr_chip, HitAction::UtilShowOcrBar(true), CursorKind::Hand, 24);
            right_edge = ocr_chip.x - 5.0;
        }

        let show_rgb = (state.prod.saved_colors.len() <= 1 && state.ocr_result.is_none()) || cr.w >= 540.0;
        let label = if show_rgb {
            format!("{hex} · RGB({pr},{pg},{pb})")
        } else {
            hex.clone()
        };
        let label_w = if show_rgb { 156.0 } else { 62.0 };
        d2d.draw_text(&label, Rect::new(cr.x + 28.0, cr.y, label_w, cr.h), 10.0, 700, WHITE, 0, false);

        // Inline Saved Color Palette swatches (click any swatch to select & copy HEX!)
        let mut sx = cr.x + 31.0 + label_w;
        if !state.prod.saved_colors.is_empty() && right_edge - sx >= 22.0 {
            d2d.draw_line(sx - 4.0, cr.y + 6.0, sx - 4.0, cr.bottom() - 6.0, WHITE.with_alpha(0.14), 1.0);
            sx += 3.0;
            for sc in state.prod.saved_colors.iter() {
                if sx + 16.0 > right_edge {
                    break;
                }
                let chip = Rect::new(sx, cr.y + (bar_h - 15.0) * 0.5, 15.0, 15.0);
                let scol = Rgba::new(sc.r as f32 / 255.0, sc.g as f32 / 255.0, sc.b as f32 / 255.0, 1.0);
                let sel = sc.hex.eq_ignore_ascii_case(&hex);
                d2d.fill_round_rect(chip, 5.0, scol);
                d2d.stroke_round_rect(
                    chip,
                    5.0,
                    if sel { WHITE } else { WHITE.with_alpha(0.28) },
                    if sel { 1.5 } else { 0.9 },
                );
                layout.push(chip, HitAction::UtilSelectSavedColor(sc.hex.clone()), CursorKind::Hand, 24);
                sx += 19.0;
            }
        }
        split_y += bar_h + gap;
    }

    // Bottom Split: Left Quick Notes (56%) + Right Mở nhanh launcher (44%)
    // Both cards share exact same inner top/bottom padding so they align flush with ZERO overflow!
    let split_h = (area.bottom() - split_y).max(66.0);
    let left_w = area.w * 0.56 - gap * 0.5;
    let right_w = area.w - left_w - gap;
    let inner_top = 25.0;
    let inner_bot = 8.0;
    let inner_h = (split_h - inner_top - inner_bot).max(32.0);

    let note_card = Rect::new(area.x, split_y, left_w, split_h);
    draw_nusa_card(d2d, note_card, 12.0);
    d2d.draw_text("Ghi chú nhanh", Rect::new(note_card.x + 10.0, note_card.y + 6.0, left_w - 86.0, 16.0), 10.5, 700, INK_MUTED, 0, false);
    let note_len = state.input_text(&InputFieldId::QuickNotes).chars().count();
    let badge_txt = if note_len > 0 {
        format!("{note_len}")
    } else {
        "Tự lưu".to_string()
    };
    d2d.fill_circle(note_card.right() - 52.0, note_card.y + 14.0, 2.5, EMERALD.with_alpha(0.85));
    d2d.draw_text(&badge_txt, Rect::new(note_card.right() - 46.0, note_card.y + 6.0, 38.0, 16.0), 9.2, 600, EMERALD.with_alpha(0.85), 0, false);
    draw_notes_area(
        d2d,
        state,
        Rect::new(note_card.x + 8.0, note_card.y + inner_top, left_w - 16.0, inner_h),
        InputFieldId::QuickNotes,
        "Gõ ghi chú tự động lưu xuống máy...",
        glow[0],
        layout,
    );

    let lnch = Rect::new(note_card.right() + gap, split_y, right_w, split_h);
    draw_nusa_card(d2d, lnch, 12.0);
    d2d.draw_text("Mở nhanh", Rect::new(lnch.x + 10.0, lnch.y + 6.0, right_w - 20.0, 16.0), 10.5, 700, INK_MUTED, 0, false);
    let mut quick_items: Vec<(String, &'static str, HitAction)> = state
        .config
        .custom_web_sources
        .iter()
        .take(2)
        .map(|w| (format!("{} ↗", w.name), "link", HitAction::OpenExternalUrl(w.url.clone())))
        .collect();
    for (lbl, ico, cmd) in [
        ("Terminal", "bot", "wt.exe"),
        ("Explorer", "folder", "explorer.exe"),
        ("Máy tính", "grid", "calc.exe"),
        ("Notepad", "file", "notepad.exe"),
    ] {
        if quick_items.len() >= 4 {
            break;
        }
        quick_items.push((lbl.into(), ico, HitAction::LaunchCommand(cmd.into())));
    }
    let b_gap = if inner_h < 56.0 { 5.0 } else { 7.0 };
    let bw = (right_w - 16.0 - b_gap) * 0.5;
    let bh = ((inner_h - b_gap) * 0.5).clamp(14.0, 46.0);
    let grid_h = bh * 2.0 + b_gap;
    let grid_y = lnch.y + inner_top + ((inner_h - grid_h) * 0.5).max(0.0);
    let hovered = state.hovered_action.as_deref();
    for (i, (lbl, ico, act)) in quick_items.into_iter().enumerate() {
        let r = i / 2;
        let c = i % 2;
        let br = Rect::new(
            lnch.x + 8.0 + (c as f32) * (bw + b_gap),
            grid_y + (r as f32) * (bh + b_gap),
            bw,
            bh,
        );
        let hkey = act.hover_key();
        let is_hov = hovered == Some(hkey.as_str());
        let rad = (bh * 0.36).clamp(7.0, 12.0);
        d2d.fill_round_rect(br, rad, if is_hov { glow[0].with_alpha(0.20) } else { PILL_BG });
        d2d.stroke_round_rect(
            br,
            rad,
            if is_hov { glow[0].with_alpha(0.55) } else { PILL_BORDER },
            1.0,
        );
        let ico_col = if is_hov { glow[0] } else { INK_PRIMARY };
        if bh >= 38.0 {
            draw_icon(d2d, ico, br.x + br.w * 0.5, br.y + bh * 0.35, 13.0, ico_col);
            d2d.draw_text(&lbl, Rect::new(br.x + 4.0, br.y + bh * 0.56, br.w - 8.0, 15.0), 10.2, 600, INK_PRIMARY, 1, false);
        } else if bh >= 22.0 && bw >= 82.0 {
            draw_icon(d2d, ico, br.x + 15.0, br.y + bh * 0.5, 11.5, ico_col);
            d2d.draw_text(&lbl, Rect::new(br.x + 25.0, br.y, br.w - 29.0, bh), 10.2, 600, INK_PRIMARY, 0, false);
        } else {
            d2d.draw_text(&lbl, br, 10.0, 600, INK_PRIMARY, 1, false);
        }
        layout.push(br, act, CursorKind::Hand, 22);
    }
}
