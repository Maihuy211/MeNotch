use crate::config::{NotchAnchor, NotchStyle, NotchSurface, Rgba};
use crate::physics::NotchSprings;
use crate::render::d2d::D2DRenderer;
use crate::render::icons::{draw_icon, tab_icon_name};
use crate::render::layout::{CursorKind, FrameLayout, HitAction, Rect};
use crate::render::mascot::{draw_me_mascot, MascotSize};
use crate::render::pages_extra::{
    draw_mono_pill, render_agents_page, render_ai_page, render_focus_page, render_laptop_page,
    render_notifications_page, render_shelf_page, render_studio_page, render_tasks_page,
    render_utilities_page, render_vault_page,
};
use crate::state::{AppState, HudKind, ResizeEdge, SliderKind};
use chrono::Local;
use std::time::Instant;
use windows::core::Interface;
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::{
    ID2D1Brush, ID2D1Geometry, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_LAYER_OPTIONS1_NONE,
    D2D1_LAYER_PARAMETERS1,
};

pub const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
pub const DARK_INK: Rgba = Rgba::new(0.035, 0.047, 0.075, 1.0);
pub const INK_PRIMARY: Rgba = Rgba::new(0.96, 0.97, 0.985, 1.0);
pub const INK_MUTED: Rgba = Rgba::new(0.58, 0.63, 0.70, 1.0);
pub const CARD_BG: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.058);
pub const CARD_BORDER: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.095);
pub const PILL_BG: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.095);
pub const PILL_BORDER: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.14);
pub const EMERALD: Rgba = Rgba::new(0.204, 0.827, 0.600, 1.0);
pub const ROSE: Rgba = Rgba::new(0.984, 0.443, 0.522, 1.0);
pub const SKY: Rgba = Rgba::new(0.220, 0.741, 0.973, 1.0);
pub const AMBER: Rgba = Rgba::new(0.984, 0.749, 0.141, 1.0);
pub const VIOLET: Rgba = Rgba::new(0.655, 0.545, 0.980, 1.0);

fn fmt_time_mmss(secs: f64) -> String {
    let total = secs.max(0.0).floor() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

fn fmt_vietnamese_date() -> (String, String) {
    let now = Local::now();
    use chrono::Datelike;
    let wd = match now.weekday() {
        chrono::Weekday::Mon => "Thứ 2",
        chrono::Weekday::Tue => "Thứ 3",
        chrono::Weekday::Wed => "Thứ 4",
        chrono::Weekday::Thu => "Thứ 5",
        chrono::Weekday::Fri => "Thứ 6",
        chrono::Weekday::Sat => "Thứ 7",
        chrono::Weekday::Sun => "CN",
    };
    let date = format!("{}, {:02}/{:02}", wd, now.day(), now.month());
    let time = now.format("%H:%M").to_string();
    (date, time)
}

/// Renders a refined C# `.nusa-card` container with subtle top specular light-catch.
pub fn draw_nusa_card(d2d: &D2DRenderer, r: Rect, rad: f32) {
    d2d.fill_round_rect(r, rad, CARD_BG);
    d2d.stroke_round_rect(r, rad, CARD_BORDER, 1.0);
    if r.w > rad * 2.0 + 16.0 {
        d2d.draw_line(
            r.x + rad,
            r.y + 0.8,
            r.right() - rad,
            r.y + 0.8,
            WHITE.with_alpha(0.09),
            0.9,
        );
    }
}

/// Renders a refined C# `.mw-slider` (thin 4px track, crisp white fill & glowing 10px white thumb).
pub fn draw_mw_slider(
    d2d: &D2DRenderer,
    track: Rect,
    frac: f32,
    fill_col: Rgba,
    peak: Option<f32>,
    kind: SliderKind,
    layout: &mut FrameLayout,
) {
    let v = frac.clamp(0.0, 1.0);
    let cy = track.y + track.h * 0.5;
    let bar = Rect::new(track.x, cy - 2.0, track.w, 4.0);
    d2d.fill_round_rect(bar, 2.0, WHITE.with_alpha(0.20));
    if let Some(pk) = peak {
        if pk > 0.02 {
            d2d.fill_round_rect(
                Rect::new(bar.x, bar.y, bar.w * pk.clamp(0.0, 1.0), 4.0),
                2.0,
                EMERALD.with_alpha(0.32),
            );
        }
    }
    if v > 0.005 {
        d2d.fill_round_rect(
            Rect::new(bar.x, bar.y, (bar.w * v).max(3.0), 4.0),
            2.0,
            fill_col,
        );
    }
    let tx = bar.x + bar.w * v;
    d2d.fill_circle(tx, cy, 5.2, WHITE);
    layout.push(
        Rect::new(track.x, cy - 10.0, track.w, 20.0),
        HitAction::Slider {
            kind,
            track_left: track.x,
            track_w: track.w,
        },
        CursorKind::Hand,
        22,
    );
}

pub fn render_notch_frame(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    springs: &NotchSprings,
    canvas_w: f32,
    layout: &mut FrameLayout,
) {
    layout.clear();
    d2d.language = state.config.language;
    if state.fullscreen_hidden {
        return;
    }

    let w = springs.width.value.max(72.0);
    let h = springs.height.value.max(8.0);
    let r = springs.radius.value.max(4.0);
    let ear = springs.ear.value.max(0.0);
    let top_gap = springs.top_gap.value.max(0.0);
    let is_floating = state.config.notch_style == NotchStyle::Floating;
    let surface = state.config.notch_surface;
    let is_light_surface = surface == NotchSurface::Light;
    let is_peek = state.is_peek_sliver();
    let glow = state.glow_palette();

    let body_x = match state.config.notch_anchor {
        NotchAnchor::Left => if is_floating { 16.0 } else { ear.max(12.0) + 12.0 },
        NotchAnchor::Center | NotchAnchor::Free => (canvas_w - w) * 0.5,
        NotchAnchor::Right => canvas_w - w - if is_floating { 16.0 } else { ear.max(12.0) + 12.0 },
    };
    let body = Rect::new(body_x.round(), top_gap.round(), w.round(), h.round());
    layout.shell_rect = body;
    // Pixel-exact hitbox: 100% click-through in Peek Sliver mode so browser tabs/buttons nearby are NEVER blocked;
    // exact visible body bounds in Pill & Expanded modes (zero outer halo!).
    layout.total_hit_rect = if is_peek {
        Rect::default()
    } else {
        body
    };

    let top_r = if is_floating {
        if state.expanded { 26.0 } else { (h * 0.5).min(24.0) }
    } else {
        0.0
    };
    let bot_r = if is_floating && !state.expanded {
        (h * 0.5).min(24.0)
    } else {
        r
    };

    // Soft outer drop shadow behind notch body (distinct floating aura for Floating Pill vs clean shadow for Classic)
    if !is_peek {
        let shadow_expand = if state.active_resize.is_some() || is_floating { 5.0 } else { 3.0 };
        let shadow_y = if is_floating { body.y + 4.0 } else { body.y + 3.0 };
        d2d.fill_round_rect(
            Rect::new(
                body.x - shadow_expand,
                shadow_y,
                body.w + shadow_expand * 2.0,
                body.h + shadow_expand + 2.0,
            ),
            bot_r + 4.0,
            if state.active_resize.is_some() {
                glow[0].with_alpha(0.34)
            } else if is_floating {
                Rgba::new(0.0, 0.0, 0.0, 0.52)
            } else {
                Rgba::new(0.0, 0.0, 0.0, 0.44)
            },
        );
    }

    // Unified single continuous Direct2D geometry:
    // - Classic: flat top glued to Y=0 + real sweeping concave MacBook ears (ZERO seam!)
    // - Floating: detached capsule/card with 4 symmetrical rounded corners & ZERO ears!
    let Ok(body_geom) = (if !is_floating {
        d2d.build_classic_notch_geometry(body, ear, bot_r)
    } else {
        d2d.build_notch_body_geometry(body, top_r, bot_r)
    }) else {
        return;
    };

    let bg_stops = match surface {
        NotchSurface::Classic => {
            if is_floating {
                [
                    (0.0, Rgba::new(0.018, 0.024, 0.042, 0.985)),
                    (1.0, Rgba::new(0.006, 0.010, 0.020, 0.996)),
                ]
            } else {
                [
                    (0.0, Rgba::new(0.0, 0.0, 0.0, 1.0)),
                    (1.0, Rgba::new(0.010, 0.014, 0.026, 1.0)),
                ]
            }
        }
        NotchSurface::Smoky => [
            (0.0, Rgba::new(0.068, 0.098, 0.152, 0.90)),
            (1.0, Rgba::new(0.030, 0.044, 0.076, 0.94)),
        ],
        NotchSurface::Frosted => [
            (0.0, Rgba::new(0.115, 0.155, 0.258, 0.82)),
            (1.0, Rgba::new(0.056, 0.080, 0.148, 0.89)),
        ],
        NotchSurface::Liquid => [
            (0.0, Rgba::new(0.058, 0.195, 0.325, 0.84)),
            (1.0, Rgba::new(0.145, 0.082, 0.305, 0.89)),
        ],
        NotchSurface::Light => [
            (0.0, Rgba::new(0.975, 0.984, 1.0, 0.97)),
            (1.0, Rgba::new(0.895, 0.925, 0.972, 0.97)),
        ],
    };

    unsafe {
        if let Ok(bg_brush) = d2d.linear_gradient_brush((body.x, body.y), (body.x, body.bottom()), &bg_stops) {
            d2d.ctx.FillGeometry(&body_geom, &bg_brush, None);
        }
        if surface == NotchSurface::Liquid {
            let liq_stops = [
                (0.0, glow[0].with_alpha(0.38)),
                (0.50, glow[1].with_alpha(0.26)),
                (1.0, glow[2].with_alpha(0.34)),
            ];
            if let Ok(lb) = d2d.linear_gradient_brush((body.x, body.y), (body.right(), body.bottom()), &liq_stops) {
                d2d.ctx.FillGeometry(&body_geom, &lb, None);
            }
        }
        if matches!(surface, NotchSurface::Frosted | NotchSurface::Liquid) {
            let sheen_stops = [
                (0.0, WHITE.with_alpha(if surface == NotchSurface::Liquid { 0.28 } else { 0.18 })),
                (0.36, WHITE.with_alpha(0.035)),
                (1.0, WHITE.with_alpha(0.0)),
            ];
            if let Ok(sb) = d2d.linear_gradient_brush((body.x, body.y), (body.x, body.y + body.h * 0.55), &sheen_stops) {
                d2d.ctx.FillGeometry(&body_geom, &sb, None);
            }
        } else if surface == NotchSurface::Light {
            // Whisper-soft porcelain accent glow at bottom so Light theme feels alive & layered
            let porcelain_glow = [
                (0.0, glow[0].with_alpha(0.0)),
                (0.65, glow[0].with_alpha(0.06)),
                (1.0, glow[1].with_alpha(0.14)),
            ];
            if let Ok(pg) = d2d.linear_gradient_brush((body.x, body.y), (body.x, body.bottom()), &porcelain_glow) {
                d2d.ctx.FillGeometry(&body_geom, &pg, None);
            }
        }
    }

    // Configured App Background (Cat Aurora wallpaper, Starfield, Aurora Waves, Cyber Grid, or Custom Image)
    if state.expanded && !is_light_surface {
        d2d.draw_app_background(
            body,
            Some(&body_geom),
            state.config.app_background,
            &state.config.custom_wallpaper_path,
            state.config.background_opacity,
            glow,
            springs.ambient_phase,
            false,
        );
    }

    // Bottom-rising flowing ambient light wave + white bottom orb (exact Nusa ambient!)
    let glow_factor = (state.config.glow_intensity as f32 / 100.0).clamp(0.0, 1.0);
    let show_ambient = !is_peek
        && !is_light_surface
        && glow_factor > 0.02
        && !state.is_eco_paused()
        && (state.expanded || state.has_active_hud() || (state.media.has_session && state.media.is_playing));
    if show_ambient {
        d2d.draw_ambient_wave(body, &body_geom, glow, glow_factor, springs.ambient_phase, state.expanded);
    }

    // Crisp rim highlight:
    // - Classic: open rim along both concave ears + sides + rounded bottom (zero artificial line along Y=0!)
    // - Floating: crisp full 360° glass/luminous rim around all 4 rounded corners!
    let rim_color = if state.active_resize.is_some() || state.active_window_drag.is_some() {
        glow[0].with_alpha(0.92)
    } else if state.config.is_free_floating() && !state.expanded && state.hovered_action.as_deref() == Some("ExpandNotch") {
        glow[0].with_alpha(0.58)
    } else if is_peek {
        if is_light_surface {
            Rgba::new(0.15, 0.22, 0.35, 0.35)
        } else {
            glow[0].with_alpha(if is_floating { 0.52 } else { 0.34 })
        }
    } else {
        match surface {
            NotchSurface::Classic => WHITE.with_alpha(if is_floating { 0.20 } else { 0.13 }),
            NotchSurface::Smoky => WHITE.with_alpha(0.22),
            NotchSurface::Frosted => WHITE.with_alpha(0.32),
            NotchSurface::Liquid => WHITE.with_alpha(0.40),
            NotchSurface::Light => Rgba::new(0.08, 0.14, 0.26, 0.22),
        }
    };
    let rim_w = if state.active_resize.is_some() {
        1.5
    } else if is_floating && !is_peek {
        1.25
    } else {
        1.0
    };
    unsafe {
        if !is_floating {
            if let Ok(rim_geom) = d2d.build_classic_notch_rim_geometry(body, ear, bot_r) {
                d2d.ctx.DrawGeometry(&rim_geom, d2d.brush(rim_color), rim_w, None);
            }
        } else {
            d2d.ctx.DrawGeometry(&body_geom, d2d.brush(rim_color), rim_w, None);
        }
    }

    // Inner clipped content
    d2d.push_clip(body);
    if !state.expanded {
        if is_peek {
            render_peek_sliver(d2d, state, body, glow);
        } else if state.active_task_alarm.is_some() {
            render_task_alarm_pill(d2d, state, body, layout);
        } else if state.is_recording {
            render_recording_pill(d2d, state, body, layout);
        } else if state.has_capture_toast() {
            render_capture_toast_pill(d2d, state, body, layout);
        } else if state.has_notif_banner() {
            render_notif_banner_pill(d2d, state, body, layout);
        } else if state.has_active_hud() {
            render_hud_pill(d2d, state, body, glow);
        } else {
            render_compact_pill(d2d, state, springs, body, glow, layout);
        }
    } else if springs.expand_t.value > 0.25 {
        render_expanded_notch(d2d, state, springs, body, glow, layout);
    }
    d2d.pop_clip();

    if state.expanded {
        render_resize_handles(d2d, state, body, glow, layout);
    }
}

/// Symmetrical 3-column Peek Sliver with centered gradient filament & crisp status beads (never clips edge!).
fn render_peek_sliver(d2d: &D2DRenderer, state: &AppState, body: Rect, glow: [Rgba; 3]) {
    let cy = body.y + body.h * 0.5;
    let bar_w = 32.0f32.min((body.w - 28.0).max(20.0));
    let bar_x = body.x + (body.w - bar_w) * 0.5;
    let bar_r = Rect::new(bar_x, cy - 1.5, bar_w, 3.0);

    unsafe {
        if let Ok(gb) = d2d.linear_gradient_brush(
            (bar_r.x, cy),
            (bar_r.right(), cy),
            &[
                (0.0, glow[0].with_alpha(0.0)),
                (0.28, glow[0].with_alpha(0.95)),
                (0.72, glow[1].with_alpha(0.95)),
                (1.0, glow[2].with_alpha(0.0)),
            ],
        ) {
            let rr = windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT {
                rect: crate::render::d2d::to_rect(bar_r),
                radiusX: 1.5,
                radiusY: 1.5,
            };
            d2d.ctx.FillRoundedRectangle(&rr, &gb);
        }
    }

    // Right status bead cleanly centered vertically with safe margin from bottom border
    let dot_r = (body.h * 0.24).clamp(2.0, 2.8);
    let right_x = (bar_r.right() + 9.0).min(body.right() - dot_r - 5.0);
    let left_x = (bar_r.x - 9.0).max(body.x + dot_r + 5.0);

    if state.audio.mic_muted {
        d2d.fill_circle(left_x, cy, dot_r, ROSE);
    } else if state.pomo_running || state.quick_timer_running {
        d2d.fill_circle(left_x, cy, dot_r, AMBER);
    }

    if state.media.has_session && state.media.is_playing {
        d2d.fill_circle(right_x, cy, dot_r, glow[0]);
    } else if state.unread_notif_count() > 0 {
        d2d.fill_circle(right_x, cy, dot_r, SKY);
    }

    // Stage-1 deliberate dwell progress glow (fills cleanly from center over 90ms when cursor rests strictly on sliver)
    if let Some(since) = state.sliver_dwell_since {
        let p = (Instant::now().duration_since(since).as_secs_f32() / 0.09).clamp(0.0, 1.0);
        if p > 0.02 {
            let pw = (body.w - 10.0).max(8.0) * p;
            let px = body.x + (body.w - pw) * 0.5;
            d2d.fill_round_rect(Rect::new(px, body.bottom() - 2.0, pw, 1.8), 0.9, glow[0]);
        }
    }
}

fn render_task_alarm_pill(d2d: &mut D2DRenderer, state: &AppState, body: Rect, layout: &mut FrameLayout) {
    let Some(ref task) = state.active_task_alarm else { return };
    let pulse = (state.eq_phase * 5.0).sin() * 0.5 + 0.5;
    let ring_col = if pulse > 0.5 { AMBER } else { ROSE };

    // Left ringing bell icon
    let ic_x = body.x + 28.0;
    let ic_y = body.y + body.h * 0.5;
    d2d.fill_circle(ic_x, ic_y, 16.0, ring_col.with_alpha(0.20 + pulse * 0.14));
    d2d.stroke_ellipse(ic_x, ic_y, 15.5, 15.5, ring_col.with_alpha(0.55), 1.2);
    draw_icon(d2d, "bell", ic_x, ic_y, 14.0, ring_col);

    // Title & time subtitle
    let tx = ic_x + 24.0;
    let tw = (body.right() - tx - 14.0).max(80.0);
    let due = task.due_time.as_deref().unwrap_or("");
    d2d.draw_text(
        &format!("Nhắc việc  ·  {due}"),
        Rect::new(tx, body.y + 10.0, tw, 16.0),
        10.5,
        700,
        ring_col,
        0,
        false,
    );
    d2d.draw_text(
        &task.title,
        Rect::new(tx, body.y + 26.0, tw, 18.0),
        12.0,
        700,
        WHITE,
        0,
        false,
    );

    // 4 persistent action buttons: [Xong] [+5p] [Tắt] [Xóa]
    let by = body.bottom() - 25.0;
    let bh = 20.0;
    let tid = task.id.clone();

    let done_r = Rect::new(tx, by, 52.0, bh);
    d2d.fill_round_rect(done_r, 10.0, EMERALD.with_alpha(0.24));
    d2d.stroke_round_rect(done_r, 10.0, EMERALD.with_alpha(0.55), 1.0);
    d2d.draw_text("Xong", done_r, 9.8, 700, EMERALD, 1, false);
    layout.push(done_r, HitAction::TaskAlarmDone(tid.clone()), CursorKind::Hand, 26);

    let snooze_r = Rect::new(done_r.right() + 6.0, by, 48.0, bh);
    d2d.fill_round_rect(snooze_r, 10.0, AMBER.with_alpha(0.20));
    d2d.stroke_round_rect(snooze_r, 10.0, AMBER.with_alpha(0.48), 1.0);
    d2d.draw_text("+5p", snooze_r, 9.8, 700, AMBER, 1, false);
    layout.push(snooze_r, HitAction::TaskAlarmSnooze(tid.clone()), CursorKind::Hand, 26);

    let dis_r = Rect::new(snooze_r.right() + 6.0, by, 44.0, bh);
    d2d.fill_round_rect(dis_r, 10.0, WHITE.with_alpha(0.10));
    d2d.stroke_round_rect(dis_r, 10.0, WHITE.with_alpha(0.20), 1.0);
    d2d.draw_text("Tắt", dis_r, 9.8, 600, WHITE, 1, false);
    layout.push(dis_r, HitAction::TaskAlarmDismiss(tid.clone()), CursorKind::Hand, 26);

    let del_r = Rect::new(dis_r.right() + 6.0, by, 44.0, bh);
    d2d.fill_round_rect(del_r, 10.0, ROSE.with_alpha(0.18));
    d2d.stroke_round_rect(del_r, 10.0, ROSE.with_alpha(0.45), 1.0);
    d2d.draw_text("Xóa", del_r, 9.8, 700, ROSE, 1, false);
    layout.push(del_r, HitAction::TaskAlarmDelete(tid), CursorKind::Hand, 26);
}

fn render_recording_pill(d2d: &mut D2DRenderer, state: &AppState, body: Rect, layout: &mut FrameLayout) {
    let cy = body.y + body.h * 0.5;
    d2d.fill_circle(body.x + 18.0, cy, 4.5, ROSE);
    let rec_txt = format!(
        "REC  {:02}:{:02}",
        state.rec_elapsed_secs / 60,
        state.rec_elapsed_secs % 60
    );
    d2d.draw_text(&rec_txt, Rect::new(body.x + 30.0, body.y, 120.0, body.h), 12.5, 700, WHITE, 0, false);

    let stop_r = Rect::new(body.right() - 78.0, cy - 12.0, 66.0, 24.0);
    d2d.fill_round_rect(stop_r, 12.0, ROSE);
    d2d.draw_text("■ Dừng", stop_r, 11.0, 700, WHITE, 1, false);
    layout.push(stop_r, HitAction::CaptureToggleRecord, CursorKind::Hand, 25);
}

fn render_capture_toast_pill(d2d: &mut D2DRenderer, state: &AppState, body: Rect, layout: &mut FrameLayout) {
    let Some((ref item, _)) = state.capture_toast else { return };
    let title = if item.is_video { "Đã lưu video MP4" } else { "Đã chụp màn hình PNG" };
    let fname = std::path::Path::new(&item.file_path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&item.file_path);

    let icon_box = Rect::new(body.x + 14.0, body.y + 15.0, 32.0, 32.0);
    d2d.fill_round_rect(icon_box, 10.0, EMERALD.with_alpha(0.20));
    draw_icon(
        d2d,
        if item.is_video { "video" } else { "camera" },
        icon_box.x + 16.0,
        icon_box.y + 16.0,
        15.0,
        EMERALD,
    );

    let is_light = state.config.notch_surface == NotchSurface::Light;
    let ink_hi = if is_light { DARK_INK } else { INK_PRIMARY };
    let ink_sub = if is_light { DARK_INK.with_alpha(0.68) } else { INK_MUTED };
    let open_r = Rect::new(body.right() - 102.0, body.y + body.h * 0.5 - 13.0, 88.0, 26.0);
    d2d.fill_round_rect(open_r, 13.0, if is_light { DARK_INK } else { WHITE });
    d2d.draw_text("Mở thư mục", open_r, 10.5, 700, if is_light { WHITE } else { DARK_INK }, 1, false);
    layout.push(open_r, HitAction::CaptureOpenFolder(item.file_path.clone()), CursorKind::Hand, 25);

    let tw = (open_r.x - icon_box.right() - 16.0).max(80.0);
    d2d.draw_text(title, Rect::new(icon_box.right() + 10.0, body.y + 12.0, tw, 18.0), 12.0, 700, ink_hi, 0, false);
    d2d.draw_text(fname, Rect::new(icon_box.right() + 10.0, body.y + 32.0, tw, 18.0), 10.5, 400, ink_sub, 0, false);
}

fn render_notif_banner_pill(d2d: &mut D2DRenderer, state: &AppState, body: Rect, layout: &mut FrameLayout) {
    let Some((ref n, _)) = state.active_notif_banner else { return };
    let is_light = state.config.notch_surface == NotchSurface::Light;
    let ink_hi = if is_light { DARK_INK } else { INK_PRIMARY };
    layout.push(body, HitAction::NotifOpenFromBanner, CursorKind::Hand, 20);
    d2d.fill_circle(body.x + 18.0, body.y + 22.0, 4.5, n.accent);
    d2d.draw_text(&n.app_name, Rect::new(body.x + 30.0, body.y + 11.0, body.w - 46.0, 18.0), 11.5, 700, n.accent, 0, false);
    let msg = if state.config.notification_privacy_mode {
        "Bạn có thông báo mới (bấm để xem)".to_string()
    } else if n.body.is_empty() {
        n.title.clone()
    } else {
        format!("{} · {}", n.title, n.body)
    };
    d2d.draw_text(&msg, Rect::new(body.x + 30.0, body.y + 31.0, body.w - 46.0, 20.0), 11.5, 500, ink_hi, 0, false);
}

fn render_hud_pill(d2d: &mut D2DRenderer, state: &AppState, body: Rect, glow: [Rgba; 3]) {
    let Some(hud) = state.hud.as_ref() else {
        return;
    };
    let is_light = state.config.notch_surface == NotchSurface::Light;
    let ink_hi = if is_light { DARK_INK } else { INK_PRIMARY };
    let track_bg = if is_light { DARK_INK.with_alpha(0.14) } else { WHITE.with_alpha(0.14) };
    let px = 16.0;
    let icon_kind = match hud.kind {
        HudKind::Volume => if hud.muted { "volume-mute" } else { "volume" },
        HudKind::Mic => if hud.muted { "mic-off" } else { "mic" },
        HudKind::Stealth => "shield",
        _ => "sparkle",
    };
    let accent = if hud.muted { ROSE } else { glow[0] };
    // Circular arc indicator around HUD icon (matching C# CompactPill HUD!)
    let ring_cx = body.x + px + 14.0;
    let ring_cy = body.y + body.h * 0.5;
    d2d.draw_arc_ring(ring_cx, ring_cy, 13.0, hud.value, accent, track_bg, 2.2);
    draw_icon(d2d, icon_kind, ring_cx, ring_cy, 13.0, accent);

    let tx = ring_cx + 22.0;
    d2d.draw_text(
        &hud.label,
        Rect::new(tx, body.y + 10.0, body.right() - tx - 56.0, 20.0),
        12.0,
        600,
        ink_hi,
        0,
        false,
    );
    let pct_str = format!("{}%", (hud.value * 100.0).round() as u32);
    d2d.draw_text(
        &pct_str,
        Rect::new(body.right() - px - 46.0, body.y + 10.0, 46.0, 20.0),
        12.0,
        700,
        ink_hi,
        2,
        false,
    );

    let bar = Rect::new(tx, body.bottom() - 16.0, body.right() - px - tx, 4.5);
    d2d.fill_round_rect(bar, 2.25, WHITE.with_alpha(0.16));
    d2d.fill_round_rect(Rect::new(bar.x, bar.y, (bar.w * hud.value).max(4.0), bar.h), 2.25, WHITE);
}

fn render_compact_pill(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    springs: &NotchSprings,
    body: Rect,
    glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let is_free = state.config.is_free_floating();
    let is_dragging = state.active_window_drag.as_ref().is_some_and(|d| d.active);
    let pill_cursor = if is_dragging {
        CursorKind::Grabbing
    } else if is_free {
        CursorKind::Grab
    } else {
        CursorKind::Hand
    };
    layout.push(body, HitAction::ExpandNotch, pill_cursor, 5);
    let cy = body.y + body.h * 0.5;
    let is_light = state.config.notch_surface == NotchSurface::Light;
    let ink = if is_light { DARK_INK } else { INK_PRIMARY };
    let ink_hi = if is_light { DARK_INK } else { WHITE };
    let ink_soft = if is_light { DARK_INK.with_alpha(0.62) } else { INK_MUTED };
    let bat_pct = if state.stats.has_battery { state.stats.battery_percent } else { 100 };
    let bat_col = if bat_pct <= 20 { ROSE } else { EMERALD };
    let drag_pad = if is_free { 14.0 } else { 0.0 };

    if state.media.has_session && state.media.is_playing {
        // Exact v2.5 CompactPill + Nusa 1.1 Dynamic Lyric Pill:
        // [Real 21x21 Album Art]   [Centered Live Synced Lyric or Song Title]   [5-bar Equalizer]
        let art = Rect::new(body.x + 12.0, cy - 10.5, 21.0, 21.0);
        let accent = state.media.accent_color.unwrap_or(glow[0]);
        if let Some(bmp) = d2d.ensure_album_bitmap(
            state.media.thumbnail_key,
            state.media.thumbnail_width,
            state.media.thumbnail_height,
            &state.media.thumbnail_bgra,
        ) {
            d2d.draw_rounded_bitmap(&bmp, art, 6.0);
        } else {
            d2d.fill_round_rect(art, 6.0, accent.with_alpha(0.30));
            draw_icon(d2d, "disc", art.x + 10.5, art.y + 10.5, 11.5, ink_hi);
        }

        let eq_w = 24.0;
        let title_x = art.right() + 10.0;
        let title_w = (body.right() - 14.0 - drag_pad - eq_w - 8.0 - title_x).max(40.0);
        // Auto-show live KARAOKE-SWEEPING synced lyrics right in the Compact Pill (60fps!)
        let adj_pos = (state.media.position_secs + state.lyric_offset_secs).max(0.0);
        let text_r = Rect::new(title_x, body.y + 2.0, title_w, body.h - 4.0);
        if state.lyrics.synced {
            if let Some(idx) = state.lyrics.active_index(adj_pos) {
                if let Some(line) = state.lyrics.active_line_text(adj_pos) {
                    let prog = state.lyrics.line_progress(adj_pos, idx);
                    d2d.draw_karaoke_text(
                        line,
                        text_r,
                        11.5,
                        700,
                        ink_hi.with_alpha(0.36),
                        ink_hi,
                        accent.with_alpha(0.40),
                        1,
                        false,
                        prog,
                    );
                } else {
                    d2d.draw_text(&state.media.title, text_r, 11.5, 600, ink_hi, 1, false);
                }
            } else {
                d2d.draw_text(&state.media.title, text_r, 11.5, 600, ink_hi, 1, false);
            }
        } else {
            d2d.draw_text(&state.media.title, text_r, 11.5, 600, ink_hi, 1, false);
        }

        // Clean 5-bar album/glow equalizer on right
        let eq_x = body.right() - 12.0 - drag_pad - eq_w;
        for i in 0..5 {
            let phase = state.eq_phase * 5.4 + (i as f32) * 1.15;
            let h_bar = 3.2 + ((phase.sin() * 0.5 + 0.5) * 9.8);
            d2d.fill_round_rect(
                Rect::new(eq_x + (i as f32) * 4.8, cy - h_bar * 0.5, 2.4, h_bar),
                1.2,
                accent,
            );
        }

        // Subtle glowing playback progress hairline along bottom of Compact Pill
        if state.media.duration_secs > 1.0 {
            let frac = (state.media.position_secs / state.media.duration_secs).clamp(0.0, 1.0) as f32;
            let pw = (body.w - 36.0).max(20.0);
            let py = body.bottom() - 2.4;
            d2d.fill_round_rect(Rect::new(body.x + 18.0, py, pw, 1.6), 0.8, ink_hi.with_alpha(0.14));
            d2d.fill_round_rect(Rect::new(body.x + 18.0, py, (pw * frac).max(4.0), 1.6), 0.8, accent.with_alpha(0.92));
        }
    } else {
        let bat_cx = body.x + 20.0;
        let bat_ring_col = if state.stats.is_charging && bat_pct <= 20 { AMBER } else { bat_col };
        d2d.draw_arc_ring(bat_cx, cy, 7.4, bat_pct as f32 / 100.0, bat_ring_col, bat_ring_col.with_alpha(0.24), 1.9);
        draw_icon(
            d2d,
            "bolt",
            bat_cx,
            cy,
            7.2,
            if state.stats.is_charging { AMBER } else { bat_col },
        );

        let mascot_x = if state.config.show_clock_in_pill {
            body.x + 50.0
        } else {
            body.x + body.w * 0.5
        };
        draw_me_mascot(
            d2d,
            mascot_x,
            cy,
            MascotSize::Xs,
            &state.config,
            glow[0],
            springs.gaze_x.value,
            springs.gaze_y.value,
            springs.blink_amount,
            false,
            state.audio.mic_muted,
            state.eq_phase,
        );

        if state.config.show_clock_in_pill {
            let (date, time) = fmt_vietnamese_date();
            let text_x = mascot_x + 22.0;
            let time_right = body.right() - 14.0 - drag_pad;
            let avail_w = (time_right - text_x).max(40.0);
            if body.w >= 230.0 {
                d2d.draw_text(&date, Rect::new(text_x, body.y + 2.0, avail_w - 44.0, body.h - 4.0), 11.0, 400, ink_soft, 0, false);
            }
            d2d.draw_text(&time, Rect::new(time_right - 42.0, body.y + 2.0, 42.0, body.h - 4.0), 12.0, 700, ink, 2, false);
        } else if state.audio.mic_muted {
            d2d.fill_circle(body.right() - 16.0 - drag_pad, cy, 3.5, ROSE);
        }
    }

    // Subtle crisp 6-dot drag grip inside Free-floating pill so users immediately see it's movable!
    if is_free {
        let hovered_pill = state.hovered_action.as_deref() == Some("ExpandNotch");
        let dot_col = if is_dragging {
            glow[0]
        } else if hovered_pill {
            glow[0].with_alpha(0.92)
        } else {
            ink_hi.with_alpha(0.38)
        };
        let gx = body.right() - 13.0;
        for row in [-4.5f32, 0.0, 4.5] {
            d2d.fill_circle(gx - 2.6, cy + row, 1.15, dot_col);
            d2d.fill_circle(gx + 1.8, cy + row, 1.15, dot_col);
        }
    }

    // Freestyle Stage-2 dwell progress hairline (hidden in Free-floating mode since click expands & hover stays draggable!)
    if !is_free {
        if let Some(since) = state.peek_hover_since {
            let p = (Instant::now().duration_since(since).as_secs_f32() / 0.24).clamp(0.0, 1.0);
            if p > 0.04 {
                let max_w = (body.w - 32.0).max(20.0);
                let pw = max_w * p;
                let px = body.x + (body.w - pw) * 0.5;
                d2d.fill_round_rect(Rect::new(px, body.bottom() - 2.2, pw, 1.6), 0.8, glow[0].with_alpha(0.92));
            }
        }
    }
}

fn render_expanded_notch(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    springs: &NotchSprings,
    body: Rect,
    glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let narrow = body.w <= 495.0;
    let ultra_narrow = body.w <= 456.0;
    let short = body.h <= 252.0;
    let nav_px = if ultra_narrow { 10.0 } else if narrow { 14.0 } else if body.w >= 635.0 { 22.0 } else { 18.0 };
    let nav_h = if short { 31.0 } else { 36.0 };
    let tab_h = if short { 23.0 } else { 28.0 };
    let tab_px = if ultra_narrow { 6.5 } else if narrow { 9.0 } else if body.w >= 635.0 { 13.0 } else { 11.0 };
    let tab_gap = if ultra_narrow { 3.0 } else if narrow { 5.0 } else if body.w >= 635.0 { 8.0 } else { 6.0 };
    let tab_fs = if ultra_narrow { 10.0 } else if narrow { 10.8 } else { 11.5 };

    // =========================================================================
    // ROW 1: Status Bar (Battery ring, Mẻ mascot, Date+Time, DND/Mic/Pin/Cài đặt)
    // =========================================================================
    let is_light = state.config.notch_surface == NotchSurface::Light;
    let hdr_ink = if is_light { DARK_INK } else { WHITE };
    let hdr_muted = if is_light { DARK_INK.with_alpha(0.62) } else { WHITE.with_alpha(0.68) };
    let hdr_btn_bg = if is_light { DARK_INK.with_alpha(0.08) } else { WHITE.with_alpha(0.10) };
    let hdr_btn_hov = if is_light { DARK_INK.with_alpha(0.15) } else { WHITE.with_alpha(0.20) };
    let hdr_btn_bdr = if is_light { DARK_INK.with_alpha(0.14) } else { WHITE.with_alpha(0.16) };

    let row1_cy = body.y + nav_h * 0.5 + 2.0;
    let bat_pct = if state.stats.has_battery { state.stats.battery_percent } else { 100 };
    let bat_col = if bat_pct <= 20 { ROSE } else { EMERALD };
    let mut left_x = body.x + nav_px;

    let bat_ring_col = if state.stats.is_charging && bat_pct <= 20 { AMBER } else { bat_col };
    d2d.draw_arc_ring(left_x + 7.5, row1_cy, 7.4, bat_pct as f32 / 100.0, bat_ring_col, bat_ring_col.with_alpha(0.24), 1.9);
    draw_icon(
        d2d,
        "bolt",
        left_x + 7.5,
        row1_cy,
        7.2,
        if state.stats.is_charging { AMBER } else { bat_col },
    );
    left_x += 23.0;

    draw_me_mascot(
        d2d,
        left_x + 12.0,
        row1_cy,
        MascotSize::Xs,
        &state.config,
        glow[0],
        springs.gaze_x.value,
        springs.gaze_y.value,
        springs.blink_amount,
        state.media.is_playing,
        state.audio.mic_muted,
        state.eq_phase,
    );
    left_x += 32.0;

    let (date, time) = fmt_vietnamese_date();
    if !narrow {
        let dw = d2d.measure_text_width(&date, 11.0, 400).ceil() + 6.0;
        d2d.draw_text(&date, Rect::new(left_x, body.y + 2.0, dw, nav_h), 11.0, 400, hdr_muted, 0, false);
        left_x += dw + 2.0;
    }
    let tw = d2d.measure_text_width(&time, 12.0, 700).ceil() + 4.0;
    d2d.draw_text(&time, Rect::new(left_x, body.y + 2.0, tw, nav_h), 12.0, 700, hdr_ink, 0, false);
    left_x += tw + 6.0;

    if state.config.stealth_shield {
        draw_icon(d2d, "shield", left_x + 6.0, row1_cy, 12.0, EMERALD);
    }

    let settings_w = 78.0;
    let settings_r = Rect::new(body.right() - nav_px - settings_w, row1_cy - 13.0, settings_w, 26.0);
    let hovered = state.hovered_action.as_deref();
    let set_bg = if hovered == Some("OpenSettingsWindow") { hdr_btn_hov } else { hdr_btn_bg };
    d2d.fill_round_rect(settings_r, 13.0, set_bg);
    d2d.stroke_round_rect(settings_r, 13.0, hdr_btn_bdr, 1.0);
    draw_icon(d2d, "settings", settings_r.x + 14.0, row1_cy, 11.5, hdr_ink);
    d2d.draw_text("Cài đặt", Rect::new(settings_r.x + 24.0, settings_r.y, settings_r.w - 28.0, settings_r.h), 11.0, 600, hdr_ink, 0, false);
    layout.push(settings_r, HitAction::OpenSettingsWindow, CursorKind::Hand, 20);

    let btn_specs = [
        ("TogglePin", if state.pinned_open { "pin" } else { "pin-off" }, state.pinned_open, SKY, HitAction::TogglePin),
        ("ToggleMicMute", if state.audio.mic_muted { "mic-off" } else { "mic" }, state.audio.mic_muted, ROSE, HitAction::ToggleMicMute),
        ("ToggleDnd", if state.config.do_not_disturb { "bell-off" } else { "bell" }, state.config.do_not_disturb, AMBER, HitAction::ToggleDnd),
    ];

    let mut rx = settings_r.x - 6.0;
    for (hkey, icon, is_on, accent, action) in btn_specs {
        rx -= 26.0;
        let br = Rect::new(rx, row1_cy - 13.0, 26.0, 26.0);
        let bg = if is_on {
            accent.with_alpha(0.24)
        } else if hovered == Some(hkey) {
            hdr_btn_hov
        } else {
            hdr_btn_bg
        };
        d2d.fill_circle(br.x + 13.0, row1_cy, 13.0, bg);
        if is_on {
            d2d.stroke_ellipse(br.x + 13.0, row1_cy, 12.5, 12.5, accent.with_alpha(0.48), 1.0);
        }
        draw_icon(d2d, icon, br.x + 13.0, row1_cy, 12.0, if is_on { accent } else { hdr_ink.with_alpha(0.76) });
        layout.push(br, action, CursorKind::Hand, 20);
        rx -= 6.0;
    }

    // Free-floating mode: let users grab & drag ANY open area of Row 1 header.
    // Dragging >= 4px automatically collapses back into the compact pill & moves freely!
    if state.config.is_free_floating() {
        let header_drag_rect = Rect::new(body.x, body.y, body.w, nav_h + 2.0);
        layout.push(
            header_drag_rect,
            HitAction::HeaderDrag,
            if state.active_window_drag.is_some() {
                CursorKind::Grabbing
            } else {
                CursorKind::Grab
            },
            15,
        );
    }

    // =========================================================================
    // ROW 2: Overflow-Safe Draggable Quick Tab Strip + Interactive Scrollbar
    //        (NO arrow buttons, all 13 Lucide icons!)
    // =========================================================================
    let tabs = state.visible_tabs();
    let unread = state.unread_notif_count();
    let mut tab_widths = Vec::with_capacity(tabs.len());
    let mut total_tabs_w = 0.0f32;
    for (i, tab) in tabs.iter().enumerate() {
        let tw_label = d2d.measure_text_width(tab.label, tab_fs, 600).ceil();
        let dot_extra = if tab.id == "notifications" && unread > 0 { 10.0 } else { 0.0 };
        let w_btn = tab_px * 2.0 + 13.0 + 5.0 + tw_label + dot_extra;
        tab_widths.push(w_btn);
        total_tabs_w += w_btn;
        if i + 1 < tabs.len() {
            total_tabs_w += tab_gap;
        }
    }

    let scroll_w = total_tabs_w + nav_px * 2.0;
    let client_w = body.w;
    let max_scroll = (scroll_w - client_w).max(0.0);
    let is_overflowing = max_scroll > 2.0;

    state.nav_client_w = client_w;
    state.nav_scroll_w = scroll_w;
    state.nav_max_scroll = max_scroll;
    state.nav_scroll_x = state.nav_scroll_x.clamp(0.0, max_scroll);

    let row2_y = body.y + nav_h + 3.0;
    let strip_rect = Rect::new(body.x, row2_y, body.w, tab_h);
    layout.nav_strip_rect = strip_rect;

    if is_overflowing {
        let drag_cursor = if state.nav_strip_drag.as_ref().is_some_and(|d| d.active) {
            CursorKind::Grabbing
        } else {
            CursorKind::Grab
        };
        layout.push(strip_rect, HitAction::NavStrip, drag_cursor, 12);
    }

    let can_left = is_overflowing && state.nav_scroll_x > 2.0;
    let can_right = is_overflowing && state.nav_scroll_x < max_scroll - 2.0;

    let mut fade_layer_pushed = false;
    let mut fade_params_store: Option<D2D1_LAYER_PARAMETERS1> = None;
    if can_left || can_right {
        let fade_frac = (16.0 / body.w.max(32.0)).clamp(0.01, 0.2);
        let stops: Vec<(f32, Rgba)> = match (can_left, can_right) {
            (true, true) => vec![
                (0.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
                (fade_frac, Rgba::new(0.0, 0.0, 0.0, 1.0)),
                (1.0 - fade_frac, Rgba::new(0.0, 0.0, 0.0, 1.0)),
                (1.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
            ],
            (true, false) => vec![
                (0.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
                (fade_frac, Rgba::new(0.0, 0.0, 0.0, 1.0)),
                (1.0, Rgba::new(0.0, 0.0, 0.0, 1.0)),
            ],
            (false, true) => vec![
                (0.0, Rgba::new(0.0, 0.0, 0.0, 1.0)),
                (1.0 - fade_frac, Rgba::new(0.0, 0.0, 0.0, 1.0)),
                (1.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
            ],
            _ => vec![],
        };
        if let Ok(mask_b) = d2d.linear_gradient_brush((strip_rect.x, strip_rect.y), (strip_rect.right(), strip_rect.y), &stops) {
            unsafe {
                let brush_ref: ID2D1Brush = mask_b.cast().unwrap();
                let params = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: crate::render::d2d::to_rect(strip_rect),
                    geometricMask: std::mem::ManuallyDrop::new(None::<ID2D1Geometry>),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: Matrix3x2::identity(),
                    opacity: 1.0,
                    opacityBrush: std::mem::ManuallyDrop::new(Some(brush_ref)),
                    layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                };
                d2d.ctx.PushLayer(&params, None);
                fade_params_store = Some(params);
                fade_layer_pushed = true;
            }
        }
    } else {
        d2d.push_clip(strip_rect);
    }

    let tx_origin = if is_overflowing {
        body.x + nav_px - state.nav_scroll_x
    } else {
        body.x + ((body.w - total_tabs_w) * 0.5).round()
    };

    // Compute active tab relative target geometry for the gliding magnetic pill!
    let mut rel_scan = 0.0f32;
    let mut active_rel_x = 0.0f32;
    let mut active_w = tab_widths.first().copied().unwrap_or(68.0);
    for (tab, &tw_btn) in tabs.iter().zip(tab_widths.iter()) {
        if state.active_tab == tab.id {
            active_rel_x = rel_scan;
            active_w = tw_btn;
            break;
        }
        rel_scan += tw_btn + tab_gap;
    }
    state.nav_pill_target_x = active_rel_x;
    state.nav_pill_target_w = active_w;
    if !state.nav_pill_init {
        state.nav_pill_x = active_rel_x;
        state.nav_pill_w = active_w;
        state.nav_pill_init = true;
    }

    // Draw ONE shared gliding active pill BEHIND all tab labels (60-120fps magnetic motion!)
    let glide_r = Rect::new(tx_origin + state.nav_pill_x, row2_y, state.nav_pill_w, tab_h);
    d2d.fill_round_rect(
        glide_r,
        10.0,
        if is_light { DARK_INK.with_alpha(0.11) } else { WHITE.with_alpha(0.14) },
    );
    d2d.stroke_round_rect(
        glide_r,
        10.0,
        if is_light { DARK_INK.with_alpha(0.22) } else { WHITE.with_alpha(0.24) },
        1.0,
    );
    // Crisp glowing accent underline micro-indicator riding smoothly with the pill
    let u_w = (glide_r.w - 22.0).max(16.0);
    let u_x = glide_r.x + (glide_r.w - u_w) * 0.5;
    d2d.fill_round_rect(
        Rect::new(u_x, glide_r.bottom() - 2.2, u_w, 1.8),
        0.9,
        glow[0].with_alpha(if is_light { 0.72 } else { 0.85 }),
    );

    let mut tx = tx_origin;
    let strip_dragging = state.nav_strip_drag.as_ref().is_some_and(|d| d.active);
    for (tab, &tw_btn) in tabs.iter().zip(tab_widths.iter()) {
        let br = Rect::new(tx, row2_y, tw_btn, tab_h);
        if br.right() >= strip_rect.x - 4.0 && br.x <= strip_rect.right() + 4.0 {
            let active = state.active_tab == tab.id;
            let tkey = format!("SelectTab({:?})", tab.id);
            let is_hov = !strip_dragging && state.nav_bar_drag.is_none() && hovered == Some(tkey.as_str());
            if !active && is_hov {
                d2d.fill_round_rect(br, 10.0, if is_light { DARK_INK.with_alpha(0.06) } else { WHITE.with_alpha(0.075) });
            }
            let fg = if active || is_hov { hdr_ink } else { hdr_ink.with_alpha(0.62) };
            draw_icon(d2d, tab_icon_name(tab.id), br.x + tab_px + 6.0, br.y + br.h * 0.5, 11.5, fg);
            d2d.draw_text(
                tab.label,
                Rect::new(br.x + tab_px + 16.0, br.y, br.w - tab_px * 2.0 - 14.0, br.h),
                tab_fs,
                if active { 600 } else { 500 },
                fg,
                0,
                false,
            );
            if tab.id == "notifications" && unread > 0 {
                d2d.fill_circle(br.right() - tab_px - 2.0, br.y + br.h * 0.5, 3.0, SKY);
            }

            let hit_x = br.x.max(strip_rect.x);
            let hit_r = br.right().min(strip_rect.right());
            if hit_r > hit_x + 2.0 {
                layout.push(
                    Rect::new(hit_x, br.y, hit_r - hit_x, br.h),
                    HitAction::SelectTab(tab.id.to_string()),
                    if strip_dragging { CursorKind::Grabbing } else { CursorKind::Hand },
                    15,
                );
            }
        }
        tx += tw_btn + tab_gap;
    }

    if fade_layer_pushed {
        unsafe {
            d2d.ctx.PopLayer();
            if let Some(mut p) = fade_params_store {
                std::mem::ManuallyDrop::drop(&mut p.geometricMask);
                std::mem::ManuallyDrop::drop(&mut p.opacityBrush);
            }
        }
    } else {
        d2d.pop_clip();
    }

    // Sleek interactive draggable horizontal scrollbar right under Row 2 (NO arrow buttons!)
    let mut header_bottom = row2_y + tab_h + 7.0;
    if is_overflowing {
        let bar_hit = Rect::new(body.x + nav_px, row2_y + tab_h + 2.0, body.w - nav_px * 2.0, 12.0);
        let is_bar_hov = hovered.is_some_and(|h| h.starts_with("NavScrollbar"));
        let bar_vis_h = if state.nav_bar_drag.is_some() || is_bar_hov { 5.0 } else { 4.0 };
        let bar_vis = Rect::new(bar_hit.x, bar_hit.y + (bar_hit.h - bar_vis_h) * 0.5, bar_hit.w, bar_vis_h);
        let thumb_w_pct = ((client_w / scroll_w) * 100.0).clamp(20.0, 82.0);
        let ratio = (state.nav_scroll_x / max_scroll).clamp(0.0, 1.0);
        let thumb_left_pct = ratio * (100.0 - thumb_w_pct);

        d2d.fill_round_rect(
            bar_vis,
            bar_vis_h * 0.5,
            if state.nav_bar_drag.is_some() || is_bar_hov { WHITE.with_alpha(0.18) } else { WHITE.with_alpha(0.11) },
        );

        let thumb_rect = Rect::new(
            bar_vis.x + bar_vis.w * (thumb_left_pct / 100.0),
            bar_vis.y,
            bar_vis.w * (thumb_w_pct / 100.0),
            bar_vis.h,
        );
        let thumb_col = if state.nav_bar_drag.is_some() || strip_dragging {
            glow[0]
        } else if is_bar_hov {
            WHITE.with_alpha(0.75)
        } else {
            WHITE.with_alpha(0.46)
        };
        d2d.fill_round_rect(thumb_rect, bar_vis_h * 0.5, thumb_col);

        layout.push(
            bar_hit,
            HitAction::NavScrollbar {
                track_left: bar_hit.x,
                track_w: bar_hit.w,
                thumb_left_pct,
                thumb_w_pct,
            },
            if state.nav_bar_drag.is_some() { CursorKind::Grabbing } else { CursorKind::Hand },
            22,
        );
        header_bottom = bar_hit.bottom() + 3.0;
    }

    d2d.draw_line(body.x, header_bottom, body.right(), header_bottom, if is_light { DARK_INK.with_alpha(0.10) } else { WHITE.with_alpha(0.08) }, 1.0);

    // =========================================================================
    // ACTIVE PAGE CONTENT AREA (All 13 Pages — crisp dark stage on Light shell for dark pages!)
    // =========================================================================
    let page_pad_x = if narrow { 12.0 } else if body.w >= 635.0 { 22.0 } else { 18.0 };
    let page_pad_y = if short { 8.0 } else { 10.0 };
    // Smooth 60-120fps cubic ease-out horizontal slide & opacity fade when switching tabs!
    let t_raw = state.page_trans_t.clamp(0.0, 1.0);
    let t_ease = 1.0 - (1.0 - t_raw).powi(3);
    let slide_dx = (1.0 - t_ease) * 14.0 * state.page_trans_dir;
    let content = Rect::new(
        body.x + page_pad_x + slide_dx,
        header_bottom + page_pad_y,
        (body.w - page_pad_x * 2.0).max(100.0),
        (body.bottom() - header_bottom - page_pad_y - 12.0).max(60.0),
    );

    let clip_rect = Rect::new(body.x, header_bottom + 1.0, body.w, (body.bottom() - header_bottom - 1.0).max(1.0));
    d2d.push_clip(clip_rect);
    let mut page_layer_pushed = false;
    let mut page_layer_params: Option<D2D1_LAYER_PARAMETERS1> = None;
    if t_raw < 0.99 {
        unsafe {
            let params = D2D1_LAYER_PARAMETERS1 {
                contentBounds: crate::render::d2d::to_rect(clip_rect),
                geometricMask: std::mem::ManuallyDrop::new(None::<ID2D1Geometry>),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: (0.18 + 0.82 * t_ease).clamp(0.0, 1.0),
                opacityBrush: std::mem::ManuallyDrop::new(None::<ID2D1Brush>),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };
            d2d.ctx.PushLayer(&params, None);
            page_layer_params = Some(params);
            page_layer_pushed = true;
        }
    }
    if is_light && state.active_tab != "music" {
        let stage = Rect::new(
            body.x + 8.0,
            header_bottom + 5.0,
            (body.w - 16.0).max(100.0),
            (body.bottom() - header_bottom - 13.0).max(60.0),
        );
        d2d.fill_round_rect(stage, 16.0, Rgba::new(0.055, 0.075, 0.125, 0.94));
        d2d.stroke_round_rect(stage, 16.0, DARK_INK.with_alpha(0.18), 1.0);
        d2d.draw_line(
            stage.x + 16.0,
            stage.y + 0.8,
            stage.right() - 16.0,
            stage.y + 0.8,
            WHITE.with_alpha(0.10),
            0.9,
        );
    }
    match state.active_tab.as_str() {
        "music" => render_music_page(d2d, state, content, glow, layout),
        "ai" => render_ai_page(d2d, state, content, glow, layout),
        "notifications" => render_notifications_page(d2d, state, content, glow, layout),
        "audio" => render_audio_page(d2d, state, content, glow, layout),
        "widgets" => render_widgets_page(d2d, state, content, glow, layout),
        "shelf" => render_shelf_page(d2d, state, content, glow, layout),
        "focus" => render_focus_page(d2d, state, content, glow, layout),
        "laptop" => render_laptop_page(d2d, state, content, glow, layout),
        "tasks" => render_tasks_page(d2d, state, content, glow, layout),
        "vault" => render_vault_page(d2d, state, content, glow, layout),
        "studio" => render_studio_page(d2d, state, content, glow, layout),
        "agents" => render_agents_page(d2d, state, content, glow, layout),
        "utilities" => render_utilities_page(d2d, state, content, glow, layout),
        _ => render_music_page(d2d, state, content, glow, layout),
    }
    if page_layer_pushed {
        unsafe {
            d2d.ctx.PopLayer();
            if let Some(mut p) = page_layer_params {
                std::mem::ManuallyDrop::drop(&mut p.geometricMask);
                std::mem::ManuallyDrop::drop(&mut p.opacityBrush);
            }
        }
    }
    d2d.pop_clip();
}

// ============================================================================
// PAGE 1: MUSIC (Exact v2.5 `showcase-notch-music.png` + Nusa Style!)
// ============================================================================
fn render_music_page(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    area: Rect,
    glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let is_light = state.config.notch_surface == NotchSurface::Light;
    let ink_hi = if is_light { DARK_INK } else { WHITE };
    let ink_sub = if is_light { DARK_INK.with_alpha(0.62) } else { INK_MUTED };
    let soft_bg = if is_light { DARK_INK.with_alpha(0.08) } else { WHITE.with_alpha(0.09) };
    let soft_bdr = if is_light { DARK_INK.with_alpha(0.14) } else { PILL_BORDER };
    let play_bg = if is_light { DARK_INK } else { WHITE };
    let play_fg = if is_light { WHITE } else { DARK_INK };
    let hovered = state.hovered_action.as_deref();

    if state.media.has_session {
        let accent = if state.config.dynamic_album_aura {
            state.media.accent_color.unwrap_or(SKY)
        } else {
            glow[0]
        };
        let dur = state.media.duration_secs.max(1.0);
        let adj_pos = (state.media.position_secs + state.lyric_offset_secs).max(0.0);
        let frac = (state.media.position_secs / dur).clamp(0.0, 1.0) as f32;
        let rem = (state.media.duration_secs - state.media.position_secs).max(0.0);

        // =====================================================================
        // FULL-STAGE KARAOKE CINEMA MODE (Big centered 60fps sweeping lyrics!)
        // =====================================================================
        if state.music_karaoke_stage {
            let album_bmp = d2d.ensure_album_bitmap(
                state.media.thumbnail_key,
                state.media.thumbnail_width,
                state.media.thumbnail_height,
                &state.media.thumbnail_bgra,
            );
            if !is_light && album_bmp.is_some() {
                let full_bg = Rect::new(area.x - 24.0, area.y - 12.0, area.w + 48.0, area.h + 28.0);
                d2d.draw_blurred_album_backdrop(full_bg, 0.24);
                if let Ok(fade) = d2d.linear_gradient_brush(
                    (full_bg.x, full_bg.y),
                    (full_bg.x, full_bg.y + 34.0),
                    &[
                        (0.0, Rgba::new(0.0, 0.0, 0.0, 0.88)),
                        (0.55, Rgba::new(0.0, 0.0, 0.0, 0.30)),
                        (1.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
                    ],
                ) {
                    unsafe {
                        d2d.ctx.FillRectangle(&crate::render::d2d::to_rect(Rect::new(full_bg.x, full_bg.y, full_bg.w, 36.0)), &fade);
                    }
                }
            }

            // Top Slim Karaoke Header Bar: [Mini Art + Song · Artist] [Prev · Play · Next] [−.5 / 0s / +.5] [Thoát]
            let top_h = 26.0;
            let top_cy = area.y + top_h * 0.5;
            let mini_art = Rect::new(area.x, area.y, 26.0, 26.0);
            if let Some(bmp) = album_bmp {
                d2d.draw_rounded_bitmap(&bmp, mini_art, 6.0);
            } else {
                d2d.fill_round_rect(mini_art, 6.0, accent.with_alpha(0.28));
                draw_icon(d2d, "music", mini_art.x + 13.0, top_cy, 12.0, ink_hi);
            }

            // Right cluster: [Thoát] [+.5] [offset] [−.5] [Next] [Play] [Prev]
            let exit_w = 54.0;
            let exit_r = Rect::new(area.right() - exit_w, area.y + 1.0, exit_w, 24.0);
            d2d.fill_round_rect(exit_r, 12.0, soft_bg);
            d2d.stroke_round_rect(exit_r, 12.0, soft_bdr, 1.0);
            d2d.draw_text("Thoát", exit_r, 10.2, 600, ink_hi, 1, false);
            layout.push(exit_r, HitAction::ToggleKaraokeStage, CursorKind::Hand, 24);

            let plus_r = Rect::new(exit_r.x - 32.0, area.y + 2.0, 26.0, 22.0);
            d2d.fill_round_rect(plus_r, 11.0, soft_bg);
            d2d.draw_text("+.5", plus_r, 9.2, 600, ink_hi.with_alpha(0.82), 1, false);
            layout.push(plus_r, HitAction::LyricOffsetDelta(0.5), CursorKind::Hand, 24);

            let off_str = if state.lyric_offset_secs.abs() < 0.05 {
                "0.0s".to_string()
            } else {
                format!("{:+.1}s", state.lyric_offset_secs)
            };
            let off_r = Rect::new(plus_r.x - 38.0, area.y + 2.0, 34.0, 22.0);
            let off_active = state.lyric_offset_secs.abs() >= 0.05;
            d2d.fill_round_rect(off_r, 11.0, if off_active { AMBER.with_alpha(0.22) } else { soft_bg });
            d2d.draw_text(&off_str, off_r, 9.2, 700, if off_active { AMBER } else { ink_sub }, 1, false);
            layout.push(off_r, HitAction::LyricOffsetReset, CursorKind::Hand, 24);

            let minus_r = Rect::new(off_r.x - 30.0, area.y + 2.0, 26.0, 22.0);
            d2d.fill_round_rect(minus_r, 11.0, soft_bg);
            d2d.draw_text("−.5", minus_r, 9.2, 600, ink_hi.with_alpha(0.82), 1, false);
            layout.push(minus_r, HitAction::LyricOffsetDelta(-0.5), CursorKind::Hand, 24);

            let next_r = Rect::new(minus_r.x - 30.0, area.y + 1.0, 24.0, 24.0);
            let play_r = Rect::new(next_r.x - 28.0, area.y, 26.0, 26.0);
            let prev_r = Rect::new(play_r.x - 26.0, area.y + 1.0, 24.0, 24.0);

            draw_icon(d2d, "prev", prev_r.x + 12.0, top_cy, 11.0, ink_hi.with_alpha(0.85));
            layout.push(prev_r, HitAction::MediaPrev, CursorKind::Hand, 24);
            d2d.fill_circle(play_r.x + 13.0, top_cy, 13.0, play_bg);
            draw_icon(d2d, if state.media.is_playing { "pause" } else { "play" }, play_r.x + 13.0, top_cy, 10.5, play_fg);
            layout.push(play_r, HitAction::MediaPlayPause, CursorKind::Hand, 24);
            draw_icon(d2d, "next", next_r.x + 12.0, top_cy, 11.0, ink_hi.with_alpha(0.85));
            layout.push(next_r, HitAction::MediaNext, CursorKind::Hand, 24);

            let lbl_x = mini_art.right() + 9.0;
            let lbl_w = (prev_r.x - 8.0 - lbl_x).max(60.0);
            let track_line = if state.media.artist.is_empty() {
                state.media.title.clone()
            } else {
                format!("{} · {}", state.media.title, state.media.artist)
            };
            d2d.draw_text(&track_line, Rect::new(lbl_x, area.y, lbl_w, top_h), 11.5, 600, ink_hi.with_alpha(0.88), 0, false);

            // CENTER KARAOKE STAGE
            let stage_top = area.y + top_h + 6.0;
            let stage_bot = area.bottom() - 22.0;
            let stage = Rect::new(area.x, stage_top, area.w, (stage_bot - stage_top).max(64.0));
            d2d.push_clip(stage);

            if state.lyrics.loading {
                draw_icon(d2d, "mic", stage.x + stage.w * 0.5, stage.y + stage.h * 0.36, 20.0, accent);
                d2d.draw_text("Đang tải lời Karaoke đồng bộ...", Rect::new(stage.x, stage.y + stage.h * 0.56, stage.w, 20.0), 12.0, 500, ink_sub, 1, false);
            } else if state.lyrics.lines.is_empty() {
                draw_icon(d2d, "mic", stage.x + stage.w * 0.5, stage.y + stage.h * 0.28, 20.0, ink_sub);
                d2d.draw_text("Chưa tìm thấy lời đồng bộ cho bài hát này (LRCLIB)", Rect::new(stage.x, stage.y + stage.h * 0.48, stage.w, 20.0), 12.0, 500, ink_sub, 1, false);
                let q = format!("{} {} lyrics", state.media.title, state.media.artist);
                let url = format!("https://www.google.com/search?q={}", q.replace(' ', "+"));
                let btn = Rect::new(stage.x + (stage.w - 116.0) * 0.5, stage.y + stage.h * 0.72, 116.0, 24.0);
                draw_mono_pill(d2d, btn, "Tìm lời ↗", true, HitAction::OpenExternalUrl(url), layout);
            } else {
                let active = state.lyrics.active_index(adj_pos).unwrap_or(0);
                let total = state.lyrics.lines.len();
                let cy = stage.y + stage.h * 0.46;

                // Karaoke intro / interlude 3 -> 2 -> 1 beat-in countdown dots!
                if let Some(dots) = state.lyrics.intro_countdown(adj_pos) {
                    let dot_y = (cy - 44.0).max(stage.y + 7.0);
                    for i in 0..3u8 {
                        let lit = i < dots;
                        let dx = stage.x + stage.w * 0.5 + (i as f32 - 1.0) * 14.0;
                        d2d.fill_circle(dx, dot_y, if lit { 3.8 } else { 2.4 }, if lit { AMBER } else { ink_hi.with_alpha(0.22) });
                    }
                } else if active > 0 {
                    // Previous line softly floating above
                    let prev_l = &state.lyrics.lines[active - 1];
                    let pr = Rect::new(stage.x + 12.0, (cy - 48.0).max(stage.y + 2.0), stage.w - 24.0, 20.0);
                    d2d.draw_text(&prev_l.text, pr, 11.2, 500, ink_hi.with_alpha(0.28), 1, false);
                    if state.lyrics.synced {
                        layout.push(pr, HitAction::MediaSeekTo(prev_l.time_secs), CursorKind::Hand, 24);
                    }
                }

                // GIANT CENTERED KARAOKE ACTIVE LINE (60fps left-to-right golden-white glow sweep!)
                let cur_line = &state.lyrics.lines[active];
                let prog = state.lyrics.line_progress(adj_pos, active);
                let cur_h = if stage.h >= 100.0 { 52.0 } else { 44.0 };
                let cur_fs = if stage.h >= 100.0 { 18.0 } else { 15.8 };
                let cur_r = Rect::new(stage.x + 10.0, cy - cur_h * 0.5, stage.w - 20.0, cur_h);
                let kara_sung = if is_light { DARK_INK } else { WHITE };
                let kara_glow = if is_light { accent.with_alpha(0.32) } else { AMBER.with_alpha(0.45) };
                d2d.draw_karaoke_text(
                    &cur_line.text,
                    cur_r,
                    cur_fs,
                    700,
                    ink_hi.with_alpha(0.30),
                    kara_sung,
                    kara_glow,
                    1,
                    true,
                    prog,
                );
                if state.lyrics.synced {
                    layout.push(cur_r, HitAction::MediaSeekTo(cur_line.time_secs), CursorKind::Hand, 24);
                }

                // Next 1-2 upcoming lines softly previewed below
                if active + 1 < total {
                    let n1 = &state.lyrics.lines[active + 1];
                    let nr1 = Rect::new(stage.x + 12.0, cur_r.bottom() + 4.0, stage.w - 24.0, 20.0);
                    if nr1.bottom() <= stage.bottom() {
                        d2d.draw_text(&n1.text, nr1, 12.2, 600, ink_hi.with_alpha(0.46), 1, false);
                        if state.lyrics.synced {
                            layout.push(nr1, HitAction::MediaSeekTo(n1.time_secs), CursorKind::Hand, 24);
                        }
                    }
                }
                if active + 2 < total {
                    let n2 = &state.lyrics.lines[active + 2];
                    let nr2 = Rect::new(stage.x + 12.0, cur_r.bottom() + 25.0, stage.w - 24.0, 18.0);
                    if nr2.bottom() <= stage.bottom() {
                        d2d.draw_text(&n2.text, nr2, 10.5, 400, ink_hi.with_alpha(0.22), 1, false);
                    }
                }
            }
            d2d.pop_clip();

            // Bottom Slim Scrubbable Karaoke Progress Bar: [2:17] ━━━━━━━ [-0:42]
            let seek_y = area.bottom() - 10.0;
            let tw = 34.0;
            let rw = 38.0;
            d2d.draw_text(&fmt_time_mmss(state.media.position_secs), Rect::new(area.x, seek_y - 7.0, tw, 15.0), 10.0, 500, ink_hi.with_alpha(0.55), 0, false);
            d2d.draw_text(&format!("-{}", fmt_time_mmss(rem)), Rect::new(area.right() - rw, seek_y - 7.0, rw, 15.0), 10.0, 500, ink_hi.with_alpha(0.55), 2, false);
            let bx = area.x + tw + 6.0;
            let bw = (area.right() - rw - 6.0 - bx).max(60.0);
            let bar_r = Rect::new(bx, seek_y - 1.5, bw, 3.5);
            d2d.fill_round_rect(bar_r, 1.75, ink_hi.with_alpha(0.18));
            if frac > 0.004 {
                d2d.fill_round_rect(Rect::new(bar_r.x, bar_r.y, (bar_r.w * frac).max(4.0), 3.5), 1.75, ink_hi);
            }
            layout.push(
                Rect::new(bx, seek_y - 9.0, bw, 18.0),
                HitAction::Slider { kind: SliderKind::MediaSeek, track_left: bx, track_w: bw },
                CursorKind::Hand,
                24,
            );
            return;
        }

        let split_lyrics = state.music_lyrics_open && area.w >= 340.0;
        let left_area = if split_lyrics {
            Rect::new(area.x, area.y, (area.w * 0.465).clamp(186.0, 276.0), area.h)
        } else {
            area
        };

        // Ensure GPU album bitmap (+ 12x12 blurred backdrop) is ready BEFORE drawing backdrop!
        let album_bmp = d2d.ensure_album_bitmap(
            state.media.thumbnail_key,
            state.media.thumbnail_width,
            state.media.thumbnail_height,
            &state.media.thumbnail_bgra,
        );

        // Full-bleed subtle blurred backdrop of REAL album artwork with smooth top-fade veil
        // (eliminates any harsh horizontal seam below the NavBar!)
        if !is_light && album_bmp.is_some() {
            let full_bg = Rect::new(area.x - 24.0, area.y - 12.0, area.w + 48.0, area.h + 28.0);
            d2d.draw_blurred_album_backdrop(full_bg, 0.20);
            if let Ok(fade) = d2d.linear_gradient_brush(
                (full_bg.x, full_bg.y),
                (full_bg.x, full_bg.y + 36.0),
                &[
                    (0.0, Rgba::new(0.0, 0.0, 0.0, 0.88)),
                    (0.55, Rgba::new(0.0, 0.0, 0.0, 0.30)),
                    (1.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
                ],
            ) {
                unsafe {
                    d2d.ctx.FillRectangle(&crate::render::d2d::to_rect(Rect::new(full_bg.x, full_bg.y, full_bg.w, 38.0)), &fade);
                }
            }
        }

        // 1. TRACK INFO ROW — guaranteed non-overlapping vertical layout at EVERY height!
        let bot_cy = left_area.bottom() - if left_area.h < 112.0 { 16.0 } else { 19.0 };
        let ctrl_r_top = bot_cy - if split_lyrics { 15.0 } else { 17.0 };
        let seek_y = ctrl_r_top - 24.0;
        let max_art = if split_lyrics { 52.0 } else { 56.0 };
        let avail_art = (seek_y - left_area.y - 8.0).max(32.0);
        let art_sz = avail_art.min(max_art);
        let tight_h = art_sz < 46.0;
        let art_rect = Rect::new(left_area.x, left_area.y + 1.0, art_sz, art_sz);

        if let Some(bmp) = album_bmp {
            d2d.draw_rounded_bitmap(&bmp, art_rect, 12.0);
        } else {
            // Exact v2.5 radial ambient tile + centered music note (NEVER generic Chrome icon!)
            if let Ok(rb) = d2d.radial_gradient_brush(
                (art_rect.x + art_sz * 0.30, art_rect.y + art_sz * 0.30),
                art_sz * 0.85,
                art_sz * 0.85,
                &[
                    (0.0, accent.with_alpha(0.38)),
                    (0.68, Rgba::from_hex("#0d1220").unwrap()),
                    (1.0, Rgba::from_hex("#05070d").unwrap()),
                ],
            ) {
                unsafe {
                    let rr = windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT {
                        rect: crate::render::d2d::to_rect(art_rect),
                        radiusX: 12.0,
                        radiusY: 12.0,
                    };
                    d2d.ctx.FillRoundedRectangle(&rr, &rb);
                }
            } else {
                d2d.fill_round_rect(art_rect, 12.0, soft_bg);
            }
            draw_icon(d2d, "music", art_rect.x + art_sz * 0.5, art_rect.y + art_sz * 0.5, 22.0, WHITE.with_alpha(0.84));
        }
        d2d.stroke_round_rect(art_rect, 12.0, ink_hi.with_alpha(0.16), 1.0);
        // Nusa 1.2 feature: clicking album cover cycles between open media players (Spotify / Chrome / Edge...)
        if state.media.source_count > 1 {
            layout.push(art_rect, HitAction::MediaCycleSource, CursorKind::Hand, 22);
        }

        // Right of art: Top micro row (SourceApp left + slim 5-bar equalizer right), Title middle, Artist bottom!
        let info_x = art_rect.right() + 14.0;
        let info_w = (left_area.right() - info_x).max(80.0);
        let src_txt = if state.media.source_count > 1 {
            format!(
                "{} · {}/{} ⇄",
                if state.media.source_app.is_empty() { "Media" } else { &state.media.source_app },
                state.media.source_index + 1,
                state.media.source_count
            )
        } else if state.media.source_app.is_empty() {
            "Media".to_string()
        } else {
            state.media.source_app.clone()
        };
        d2d.draw_text(
            &src_txt,
            Rect::new(info_x, art_rect.y + 1.0, (info_w - 34.0).max(40.0), 15.0),
            10.5,
            500,
            ink_hi.with_alpha(0.56),
            0,
            false,
        );

        // Minimalist 5-bar v2.5 AudioBars on top-right of source line (compact, crisp, never loud!)
        let eq_bars = 5usize;
        let eq_x = left_area.right() - (eq_bars as f32 * 4.4);
        let eq_cy = art_rect.y + 8.5;
        for i in 0..eq_bars {
            let phase = state.eq_phase * 5.2 + (i as f32) * 1.15;
            let bh = if state.media.is_playing {
                3.0 + ((phase.sin() * 0.5 + 0.5) * 9.0)
            } else {
                2.5
            };
            d2d.fill_round_rect(
                Rect::new(eq_x + (i as f32) * 4.4, eq_cy - bh * 0.5, 2.2, bh),
                1.1,
                if state.media.is_playing { accent } else { ink_sub.with_alpha(0.45) },
            );
        }

        let title_y = art_rect.y + (art_sz * 0.27).round();
        let artist_y = art_rect.y + (art_sz * 0.65).round();
        d2d.draw_text(
            &state.media.title,
            Rect::new(info_x, title_y, info_w, 18.0),
            if split_lyrics { 12.8 } else if tight_h { 12.5 } else { 14.0 },
            700,
            ink_hi,
            0,
            false,
        );
        let artist_txt = if !state.media.artist.is_empty() {
            state.media.artist.clone()
        } else if !state.media.album.is_empty() {
            state.media.album.clone()
        } else {
            "Đang phát".to_string()
        };
        d2d.draw_text(
            &artist_txt,
            Rect::new(info_x, artist_y, info_w, 14.0),
            if split_lyrics { 10.4 } else if tight_h { 10.2 } else { 11.2 },
            400,
            ink_sub,
            0,
            false,
        );

        // 2. FULL-WIDTH CLEAN WHITE SEEK BAR + TABULAR TIMESTAMPS UNDERNEATH
        // Always strictly anchored between art_rect.bottom() and ctrl_r_top (ZERO overlap!)
        let bar_r = Rect::new(left_area.x, seek_y, left_area.w, 4.0);
        d2d.fill_round_rect(bar_r, 2.0, ink_hi.with_alpha(0.18));
        if frac > 0.004 {
            d2d.fill_round_rect(Rect::new(bar_r.x, bar_r.y, (bar_r.w * frac).max(4.0), 4.0), 2.0, ink_hi);
        }
        let scrubbing = state.active_slider.as_ref().is_some_and(|s| matches!(s.kind, SliderKind::MediaSeek))
            || hovered.is_some_and(|h| h.contains("MediaSeek"));
        if scrubbing {
            d2d.fill_circle(bar_r.x + bar_r.w * frac, bar_r.y + 2.0, 5.2, ink_hi);
        }
        layout.push(
            Rect::new(left_area.x, seek_y - 8.0, left_area.w, 18.0),
            HitAction::Slider {
                kind: SliderKind::MediaSeek,
                track_left: left_area.x,
                track_w: left_area.w,
            },
            CursorKind::Hand,
            22,
        );
        d2d.draw_text(
            &fmt_time_mmss(state.media.position_secs),
            Rect::new(left_area.x, seek_y + 6.0, 46.0, 13.0),
            9.8,
            500,
            ink_hi.with_alpha(0.58),
            0,
            false,
        );
        d2d.draw_text(
            &if state.media.duration_secs > 0.0 { format!("-{}", fmt_time_mmss(rem)) } else { "--:--".into() },
            Rect::new(left_area.right() - 50.0, seek_y + 6.0, 50.0, 13.0),
            9.8,
            500,
            ink_hi.with_alpha(0.58),
            2,
            false,
        );

        // 3. CLEAN BALANCED BOTTOM CONTROLS ROW (Exact v2.5 `showcase-notch-music.png`!)
        let has_lyrics = !state.lyrics.lines.is_empty();

        if split_lyrics {
            let mute_r = Rect::new(left_area.x, bot_cy - 12.0, 22.0, 24.0);
            draw_icon(
                d2d,
                if state.audio.master_muted { "volume-mute" } else { "volume" },
                mute_r.x + 11.0,
                bot_cy,
                12.5,
                if state.audio.master_muted { ROSE } else { ink_hi.with_alpha(0.82) },
            );
            layout.push(mute_r, HitAction::ToggleMasterMute, CursorKind::Hand, 22);

            let lyr_r = Rect::new(left_area.right() - 26.0, bot_cy - 13.0, 26.0, 26.0);
            d2d.fill_circle(lyr_r.x + 13.0, bot_cy, 13.0, SKY.with_alpha(0.24));
            d2d.stroke_ellipse(lyr_r.x + 13.0, bot_cy, 12.6, 12.6, SKY.with_alpha(0.48), 1.0);
            draw_icon(d2d, "quote", lyr_r.x + 13.0, bot_cy, 11.8, SKY);
            layout.push(lyr_r, HitAction::ToggleMusicLyrics, CursorKind::Hand, 22);

            let show_mix = left_area.w >= 214.0;
            let right_edge = if show_mix {
                let mix_r = Rect::new(lyr_r.x - 31.0, bot_cy - 12.5, 25.0, 25.0);
                d2d.fill_circle(mix_r.x + 12.5, bot_cy, 12.5, soft_bg);
                draw_icon(d2d, "sliders", mix_r.x + 12.5, bot_cy, 11.0, ink_hi.with_alpha(0.82));
                layout.push(mix_r, HitAction::SelectTab("audio".into()), CursorKind::Hand, 22);
                mix_r.x - 4.0
            } else {
                lyr_r.x - 4.0
            };

            let cx = ((mute_r.right() + right_edge) * 0.5).round();
            let play_r = Rect::new(cx - 15.0, bot_cy - 15.0, 30.0, 30.0);
            let prev_r = Rect::new(play_r.x - 30.0, bot_cy - 12.0, 24.0, 24.0);
            let next_r = Rect::new(play_r.right() + 6.0, bot_cy - 12.0, 24.0, 24.0);

            if hovered == Some("MediaPrev") {
                d2d.fill_circle(prev_r.x + 12.0, bot_cy, 12.0, soft_bg);
            }
            draw_icon(d2d, "prev", prev_r.x + 12.0, bot_cy, 11.5, ink_hi.with_alpha(0.88));
            layout.push(prev_r, HitAction::MediaPrev, CursorKind::Hand, 22);

            d2d.fill_circle(play_r.x + 15.0, bot_cy, 15.0, play_bg);
            draw_icon(d2d, if state.media.is_playing { "pause" } else { "play" }, play_r.x + 15.0, bot_cy, 12.5, play_fg);
            layout.push(play_r, HitAction::MediaPlayPause, CursorKind::Hand, 22);

            if hovered == Some("MediaNext") {
                d2d.fill_circle(next_r.x + 12.0, bot_cy, 12.0, soft_bg);
            }
            draw_icon(d2d, "next", next_r.x + 12.0, bot_cy, 11.5, ink_hi.with_alpha(0.88));
            layout.push(next_r, HitAction::MediaNext, CursorKind::Hand, 22);

            // Clean 1px vertical divider (v2.5 `border-l border-white/[0.09]` + Nusa hairline)
            let div_x = left_area.right() + 14.0;
            d2d.draw_line(div_x, area.y + 4.0, div_x, area.bottom() - 4.0, ink_hi.with_alpha(0.11), 1.0);

            // Right Column: Pure Floating Karaoke-Sweep Synced Lyrics (ZERO extra toolbar/mode clutter!)
            let ly_stage = Rect::new(
                div_x + 12.0,
                area.y,
                (area.right() - div_x - 12.0).max(120.0),
                area.h,
            );
            d2d.push_clip(ly_stage);

            if state.lyrics.loading {
                draw_icon(d2d, "music", ly_stage.x + ly_stage.w * 0.5, ly_stage.y + ly_stage.h * 0.38, 17.0, accent);
                d2d.draw_text(
                    "Đang tải lời bài hát...",
                    Rect::new(ly_stage.x + 4.0, ly_stage.y + ly_stage.h * 0.56, ly_stage.w - 8.0, 20.0),
                    10.8,
                    500,
                    ink_sub,
                    1,
                    false,
                );
            } else if state.lyrics.lines.is_empty() {
                draw_icon(d2d, "quote", ly_stage.x + ly_stage.w * 0.5, ly_stage.y + ly_stage.h * 0.26, 17.0, ink_sub);
                d2d.draw_text(
                    "Chưa có lời đồng bộ (LRCLIB)",
                    Rect::new(ly_stage.x + 4.0, ly_stage.y + ly_stage.h * 0.44, ly_stage.w - 8.0, 20.0),
                    10.8,
                    500,
                    ink_sub,
                    1,
                    false,
                );
                let q = format!("{} {} lyrics", state.media.title, state.media.artist);
                let url = format!("https://www.google.com/search?q={}", q.replace(' ', "+"));
                let btn = Rect::new(ly_stage.x + (ly_stage.w - 104.0) * 0.5, ly_stage.y + ly_stage.h * 0.68, 104.0, 22.0);
                draw_mono_pill(d2d, btn, "Tìm lời ↗", true, HitAction::OpenExternalUrl(url), layout);
            } else {
                let active = state.lyrics.active_index(adj_pos).unwrap_or(0);
                let total = state.lyrics.lines.len();
                let center_y = ly_stage.y + ly_stage.h * 0.49;

                let slots: &[(isize, f32, f32, f32, u16, f32)] = &[
                    (-2, -56.0, 18.0, 10.2, 500, 0.20),
                    (-1, -34.0, 20.0, 11.2, 600, 0.34),
                    (0, 0.0, 44.0, 13.4, 700, 1.00),
                    (1, 35.0, 20.0, 11.2, 600, 0.36),
                    (2, 57.0, 18.0, 10.2, 500, 0.20),
                ];
                for &(delta, dy, lh, fs, wt, alpha) in slots {
                    let idx_i = active as isize + delta;
                    if idx_i < 0 || (idx_i as usize) >= total {
                        continue;
                    }
                    let line = &state.lyrics.lines[idx_i as usize];
                    let lr = Rect::new(ly_stage.x, center_y + dy - lh * 0.5, ly_stage.w, lh);
                    let txt_r = Rect::new(lr.x + 2.0, lr.y + 1.0, (lr.w - 4.0).max(40.0), lr.h - 2.0);
                    if delta == 0 {
                        let prog = state.lyrics.line_progress(adj_pos, idx_i as usize);
                        d2d.draw_karaoke_text(
                            &line.text,
                            txt_r,
                            fs,
                            wt,
                            ink_hi.with_alpha(0.28),
                            ink_hi,
                            accent.with_alpha(0.45),
                            0,
                            true,
                            prog,
                        );
                    } else {
                        d2d.draw_text(&line.text, txt_r, fs, wt, ink_hi.with_alpha(alpha), 0, false);
                    }
                    if state.lyrics.synced && lr.y >= ly_stage.y + 1.0 && lr.bottom() <= ly_stage.bottom() - 1.0 {
                        layout.push(lr, HitAction::MediaSeekTo(line.time_secs), CursorKind::Hand, 24);
                    }
                }
            }
            d2d.pop_clip();
        } else {
            // Standard v2.5 Full-Width Music Controls (exact showcase-notch-music.png balance!):
            // [Speaker + Slider + 50%]    [Prev · White Play/Pause · Next]    [Mixer · 💬 Lời]
            let vol = if state.audio.master_muted { 0.0 } else { state.audio.master_volume };
            let ultra_narrow = left_area.w < 385.0;

            let mute_r = Rect::new(left_area.x, bot_cy - 12.0, 22.0, 24.0);
            draw_icon(
                d2d,
                if state.audio.master_muted { "volume-mute" } else { "volume" },
                mute_r.x + 11.0,
                bot_cy,
                13.0,
                if state.audio.master_muted { ROSE } else { ink_hi.with_alpha(0.84) },
            );
            layout.push(mute_r, HitAction::ToggleMasterMute, CursorKind::Hand, 22);

            let v_sl_w = if ultra_narrow { 42.0 } else if left_area.w < 460.0 { 54.0 } else { 70.0 };
            let v_sl = Rect::new(mute_r.right() + 5.0, bot_cy - 6.0, v_sl_w, 12.0);
            draw_mw_slider(d2d, v_sl, vol, ink_hi.with_alpha(0.92), None, SliderKind::MasterVolume, layout);
            if !ultra_narrow {
                d2d.draw_text(
                    &format!("{}%", (state.audio.master_volume * 100.0).round() as u32),
                    Rect::new(v_sl.right() + 6.0, bot_cy - 8.0, 32.0, 16.0),
                    10.5,
                    500,
                    ink_hi.with_alpha(0.62),
                    0,
                    false,
                );
            }

            // Center pure transport cluster: Prev · 34px White Play/Pause · Next (exact v2.5!)
            let cx = left_area.x + left_area.w * 0.50;
            let play_r = Rect::new(cx - 17.0, bot_cy - 17.0, 34.0, 34.0);
            let prev_r = Rect::new(play_r.x - 36.0, bot_cy - 14.0, 28.0, 28.0);
            let next_r = Rect::new(play_r.right() + 8.0, bot_cy - 14.0, 28.0, 28.0);

            if hovered == Some("MediaPrev") {
                d2d.fill_circle(prev_r.x + 14.0, bot_cy, 14.0, soft_bg);
            }
            draw_icon(d2d, "prev", prev_r.x + 14.0, bot_cy, 13.0, ink_hi.with_alpha(0.88));
            layout.push(prev_r, HitAction::MediaPrev, CursorKind::Hand, 22);

            d2d.fill_circle(play_r.x + 17.0, bot_cy, 17.0, play_bg);
            draw_icon(d2d, if state.media.is_playing { "pause" } else { "play" }, play_r.x + 17.0, bot_cy, 13.5, play_fg);
            layout.push(play_r, HitAction::MediaPlayPause, CursorKind::Hand, 22);

            if hovered == Some("MediaNext") {
                d2d.fill_circle(next_r.x + 14.0, bot_cy, 14.0, soft_bg);
            }
            draw_icon(d2d, "next", next_r.x + 14.0, bot_cy, 13.0, ink_hi.with_alpha(0.88));
            layout.push(next_r, HitAction::MediaNext, CursorKind::Hand, 22);

            // Right cluster: 3 crisp minimalist circular icon buttons — [Mixer] [🎤 Karaoke] [💬 Lyrics]
            let lyr_r = Rect::new(left_area.right() - 27.0, bot_cy - 13.5, 27.0, 27.0);
            let lyr_bg = if state.music_lyrics_open {
                SKY.with_alpha(0.24)
            } else if hovered == Some("ToggleMusicLyrics") {
                ink_hi.with_alpha(0.16)
            } else {
                soft_bg
            };
            d2d.fill_circle(lyr_r.x + 13.5, bot_cy, 13.5, lyr_bg);
            d2d.stroke_ellipse(
                lyr_r.x + 13.5,
                bot_cy,
                13.2,
                13.2,
                if state.music_lyrics_open {
                    SKY.with_alpha(0.48)
                } else if has_lyrics {
                    accent.with_alpha(0.42)
                } else {
                    soft_bdr
                },
                1.0,
            );
            draw_icon(d2d, "quote", lyr_r.x + 13.5, bot_cy, 12.0, if state.music_lyrics_open { SKY } else if has_lyrics { accent } else { ink_hi.with_alpha(0.84) });
            layout.push(lyr_r, HitAction::ToggleMusicLyrics, CursorKind::Hand, 22);

            let mut left_of_right = lyr_r.x;
            if left_area.w >= 360.0 {
                let kara_r = Rect::new(left_of_right - 33.0, bot_cy - 13.5, 27.0, 27.0);
                let kara_hov = hovered == Some("ToggleKaraokeStage");
                d2d.fill_circle(kara_r.x + 13.5, bot_cy, 13.5, if kara_hov { AMBER.with_alpha(0.24) } else { soft_bg });
                d2d.stroke_ellipse(kara_r.x + 13.5, bot_cy, 13.2, 13.2, if has_lyrics { AMBER.with_alpha(0.45) } else { soft_bdr }, 1.0);
                draw_icon(d2d, "mic", kara_r.x + 13.5, bot_cy, 12.0, if has_lyrics { AMBER } else { ink_hi.with_alpha(0.82) });
                layout.push(kara_r, HitAction::ToggleKaraokeStage, CursorKind::Hand, 22);
                left_of_right = kara_r.x;
            }

            let mix_r = Rect::new(left_of_right - 33.0, bot_cy - 13.5, 27.0, 27.0);
            d2d.fill_circle(mix_r.x + 13.5, bot_cy, 13.5, soft_bg);
            d2d.stroke_ellipse(mix_r.x + 13.5, bot_cy, 13.2, 13.2, soft_bdr, 1.0);
            draw_icon(d2d, "sliders", mix_r.x + 13.5, bot_cy, 11.8, ink_hi.with_alpha(0.82));
            layout.push(mix_r, HitAction::SelectTab("audio".into()), CursorKind::Hand, 22);
        }
    } else {
        // Authentic Nusa Frameless Empty Music State
        let art_sz = 52.0;
        let art_rect = Rect::new(area.x, area.y + 4.0, art_sz, art_sz);
        d2d.fill_round_rect(art_rect, 13.0, soft_bg);
        d2d.stroke_round_rect(art_rect, 13.0, soft_bdr, 1.0);
        draw_icon(d2d, "disc", art_rect.x + art_sz * 0.5, art_rect.y + art_sz * 0.5, 22.0, ink_sub);

        let tx = art_rect.right() + 14.0;
        let tw = (area.right() - tx).max(120.0);
        d2d.draw_text("Chưa có nhạc hoặc âm thanh đang phát", Rect::new(tx, area.y + 6.0, tw, 20.0), 13.5, 700, ink_hi, 0, false);
        d2d.draw_text(
            "Mở Spotify, YouTube Music, Apple Music hoặc trình duyệt để tự động hiện bìa & lời đồng bộ.",
            Rect::new(tx, area.y + 28.0, tw, 34.0),
            11.0,
            400,
            ink_sub,
            0,
            true,
        );

        let bot_y = (area.bottom() - 28.0).max(art_rect.bottom() + 16.0);
        let bot_cy = bot_y + 12.0;
        d2d.draw_line(area.x, bot_y - 10.0, area.right(), bot_y - 10.0, ink_hi.with_alpha(0.08), 1.0);

        let mute_r = Rect::new(area.x, bot_y, 22.0, 24.0);
        draw_icon(
            d2d,
            if state.audio.master_muted { "volume-mute" } else { "volume" },
            mute_r.x + 11.0,
            bot_cy,
            13.5,
            if state.audio.master_muted { ROSE } else { ink_hi.with_alpha(0.85) },
        );
        layout.push(mute_r, HitAction::ToggleMasterMute, CursorKind::Hand, 22);

        let vol = if state.audio.master_muted { 0.0 } else { state.audio.master_volume };
        let compact = area.w < 430.0;
        let sp_w = if compact { 56.0 } else { 62.0 };
        let yt_w = if compact { 68.0 } else { 94.0 };
        let mx_w = if compact { 58.0 } else { 68.0 };
        let right_block = sp_w + yt_w + mx_w + 12.0;
        let sl_w = (area.w - right_block - 68.0).clamp(40.0, 76.0);
        let sl_r = Rect::new(mute_r.right() + 6.0, bot_cy - 6.0, sl_w, 12.0);
        draw_mw_slider(d2d, sl_r, vol, ink_hi.with_alpha(0.90), None, SliderKind::MasterVolume, layout);
        d2d.draw_text(
            &format!("{}%", (state.audio.master_volume * 100.0).round() as u32),
            Rect::new(sl_r.right() + 5.0, bot_y, 32.0, 24.0),
            10.5,
            600,
            ink_sub,
            0,
            false,
        );

        let sp_r = Rect::new(area.right() - sp_w, bot_y, sp_w, 24.0);
        let yt_r = Rect::new(sp_r.x - yt_w - 6.0, bot_y, yt_w, 24.0);
        let mx_r = Rect::new(yt_r.x - mx_w - 6.0, bot_y, mx_w, 24.0);

        for (r, lbl, act, with_ico) in [
            (mx_r, "Mixer", HitAction::SelectTab("audio".into()), true),
            (yt_r, if compact { "YT Music" } else { "YouTube Music" }, HitAction::OpenExternalUrl("https://music.youtube.com".into()), false),
            (sp_r, "Spotify", HitAction::OpenExternalUrl("https://open.spotify.com".into()), false),
        ] {
            d2d.fill_round_rect(r, 12.0, soft_bg);
            d2d.stroke_round_rect(r, 12.0, soft_bdr, 1.0);
            if with_ico {
                draw_icon(d2d, "sliders", r.x + 14.0, bot_cy, 11.0, ink_hi);
                d2d.draw_text(lbl, Rect::new(r.x + 22.0, r.y, r.w - 26.0, r.h), 10.5, 600, ink_hi, 0, false);
            } else {
                d2d.draw_text(lbl, r, 10.5, 500, ink_hi, 1, false);
            }
            layout.push(r, act, CursorKind::Hand, 22);
        }
    }
}

// ============================================================================
// PAGE 4: AUDIO MIXER (Exact C# AudioMixerPage.tsx!)
// ============================================================================
fn render_audio_page(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    area: Rect,
    _glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let gap = 10.0;
    let card_w = (area.w - gap) * 0.5;
    let top_h = 56.0;

    // Speaker card
    let spk = Rect::new(area.x, area.y, card_w, top_h);
    draw_nusa_card(d2d, spk, 12.0);
    draw_icon(d2d, "headphones", spk.x + 16.0, spk.y + 16.0, 13.0, SKY);
    d2d.draw_text("Loa hệ thống", Rect::new(spk.x + 28.0, spk.y + 7.0, card_w - 76.0, 18.0), 11.5, 600, INK_PRIMARY, 0, false);
    let spk_pct = if state.audio.master_muted { "Tắt".into() } else { format!("{}%", (state.audio.master_volume * 100.0).round() as u32) };
    d2d.draw_text(&spk_pct, Rect::new(spk.right() - 42.0, spk.y + 7.0, 32.0, 18.0), 11.0, 700, if state.audio.master_muted { ROSE } else { WHITE }, 2, false);

    let spk_m = Rect::new(spk.x + 8.0, spk.y + 30.0, 22.0, 20.0);
    draw_icon(d2d, if state.audio.master_muted { "volume-mute" } else { "volume" }, spk_m.x + 11.0, spk_m.y + 10.0, 12.5, if state.audio.master_muted { ROSE } else { WHITE.with_alpha(0.75) });
    layout.push(spk_m, HitAction::ToggleMasterMute, CursorKind::Hand, 22);

    let sv = if state.audio.master_muted { 0.0 } else { state.audio.master_volume };
    draw_mw_slider(d2d, Rect::new(spk_m.right() + 6.0, spk.y + 34.0, spk.right() - spk_m.right() - 18.0, 12.0), sv, WHITE.with_alpha(0.92), None, SliderKind::MasterVolume, layout);

    // Mic card
    let mic = Rect::new(spk.right() + gap, area.y, card_w, top_h);
    draw_nusa_card(d2d, mic, 12.0);
    let mic_col = if state.audio.mic_muted { ROSE } else { EMERALD };
    draw_icon(d2d, if state.audio.mic_muted { "mic-off" } else { "mic" }, mic.x + 16.0, mic.y + 16.0, 13.0, mic_col);
    d2d.draw_text("Micro", Rect::new(mic.x + 28.0, mic.y + 7.0, card_w - 78.0, 18.0), 11.5, 600, INK_PRIMARY, 0, false);
    let mic_pct = if state.audio.mic_muted { "Tắt".into() } else { format!("{}%", (state.audio.mic_volume * 100.0).round() as u32) };
    d2d.draw_text(&mic_pct, Rect::new(mic.right() - 42.0, mic.y + 7.0, 32.0, 18.0), 11.0, 700, mic_col, 2, false);

    let mic_m = Rect::new(mic.x + 8.0, mic.y + 30.0, 22.0, 20.0);
    draw_icon(d2d, if state.audio.mic_muted { "mic-off" } else { "mic" }, mic_m.x + 11.0, mic_m.y + 10.0, 12.5, mic_col);
    layout.push(mic_m, HitAction::ToggleMicMute, CursorKind::Hand, 22);

    let mv = if state.audio.mic_muted { 0.0 } else { state.audio.mic_volume };
    draw_mw_slider(d2d, Rect::new(mic_m.right() + 6.0, mic.y + 34.0, mic.right() - mic_m.right() - 18.0, 12.0), mv, if state.audio.mic_muted { ROSE } else { WHITE.with_alpha(0.92) }, None, SliderKind::MicVolume, layout);

    // Section header: Âm lượng từng ứng dụng (N)
    let hdr_y = spk.bottom() + 10.0;
    d2d.draw_text(
        &format!("Âm lượng từng ứng dụng ({})", state.audio.sessions.len()),
        Rect::new(area.x, hdr_y, area.w - 90.0, 20.0),
        11.0,
        600,
        INK_MUTED,
        0,
        false,
    );
    let det_r = Rect::new(area.right() - 68.0, hdr_y, 68.0, 20.0);
    d2d.fill_round_rect(det_r, 10.0, PILL_BG);
    d2d.stroke_round_rect(det_r, 10.0, PILL_BORDER, 1.0);
    d2d.draw_text("Chi tiết ↗", det_r, 10.0, 600, INK_PRIMARY, 1, false);
    layout.push(det_r, HitAction::OpenSettingsSection(5), CursorKind::Hand, 22);

    let list_y = hdr_y + 24.0;
    let list_rect = Rect::new(area.x, list_y, area.w, (area.bottom() - list_y).max(32.0));
    layout.scroll_list_rect = list_rect;

    if state.audio.sessions.is_empty() {
        draw_nusa_card(d2d, list_rect, 12.0);
        d2d.draw_text(
            "Chưa có ứng dụng nào đang phát âm thanh (mở Spotify, trình duyệt, game...).",
            list_rect.inset(14.0, 10.0),
            11.0,
            400,
            INK_MUTED,
            1,
            true,
        );
        return;
    }

    let row_h = 30.0;
    let row_gap = 6.0;
    let total_h = (state.audio.sessions.len() as f32) * (row_h + row_gap) - row_gap;
    state.list_scroll = state.list_scroll.clamp(0.0, (total_h - list_rect.h).max(0.0));

    d2d.push_clip(list_rect);
    let mut y = list_rect.y - state.list_scroll;
    for sess in &state.audio.sessions {
        let rr = Rect::new(list_rect.x, y, list_rect.w, row_h);
        if rr.bottom() >= list_rect.y && rr.y <= list_rect.bottom() {
            draw_nusa_card(d2d, rr, 10.0);
            let active_dot = if !sess.muted && sess.peak > 0.015 { EMERALD } else { WHITE.with_alpha(0.24) };
            d2d.fill_circle(rr.x + 12.0, rr.y + rr.h * 0.5, 3.0, active_dot);

            let name_w = (rr.w * 0.30).clamp(76.0, 132.0);
            d2d.draw_text(&sess.name, Rect::new(rr.x + 22.0, rr.y, name_w, rr.h), 11.5, 600, INK_PRIMARY, 0, false);

            let mb = Rect::new(rr.x + 24.0 + name_w, rr.y + 4.0, 22.0, 22.0);
            draw_icon(d2d, if sess.muted { "volume-mute" } else { "volume" }, mb.x + 11.0, mb.y + 11.0, 12.0, if sess.muted { ROSE } else { WHITE.with_alpha(0.78) });
            layout.push(mb, HitAction::ToggleAppMute(sess.id.clone()), CursorKind::Hand, 22);

            let pct_str = format!("{}%", (sess.volume * 100.0).round() as u32);
            d2d.draw_text(&pct_str, Rect::new(rr.right() - 40.0, rr.y, 32.0, rr.h), 10.5, 600, INK_MUTED, 2, false);

            let sb_x = mb.right() + 6.0;
            let sb_w = (rr.right() - 44.0 - sb_x).max(50.0);
            let val = if sess.muted { 0.0 } else { sess.volume };
            draw_mw_slider(
                d2d,
                Rect::new(sb_x, rr.y + rr.h * 0.5 - 6.0, sb_w, 12.0),
                val,
                WHITE.with_alpha(0.90),
                if sess.muted { None } else { Some(sess.peak) },
                SliderKind::AppSession(sess.id.clone()),
                layout,
            );
        }
        y += row_h + row_gap;
    }
    d2d.pop_clip();
}

// ============================================================================
// PAGE 5: WIDGETS — Clean Non-Duplicate 2×2 Telemetry Grid!
// 1. Thời tiết · 2. Hệ thống CPU/RAM · 3. Pin Laptop · 4. Mạng & Trạng thái nhanh
// (Uống nước & Pomodoro live exclusively in the Pomo tab — zero duplicates!)
// ============================================================================
fn render_widgets_page(
    d2d: &mut D2DRenderer,
    state: &mut AppState,
    area: Rect,
    _glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    layout.scroll_list_rect = area;
    let gap = if area.h < 160.0 { 7.0 } else { 10.0 };
    let cw = (area.w - gap) * 0.5;
    let ch = ((area.h - gap) * 0.5).clamp(62.0, 108.0);
    let compact_h = ch < 78.0;

    let cell = |idx: usize| -> Rect {
        let r = idx / 2;
        let c = idx % 2;
        Rect::new(
            area.x + (c as f32) * (cw + gap),
            area.y + (r as f32) * (ch + gap),
            cw,
            ch,
        )
    };

    // 1. WEATHER CARD
    let w_r = cell(0);
    unsafe {
        if let Ok(gb) = d2d.linear_gradient_brush(
            (w_r.x, w_r.y),
            (w_r.right(), w_r.bottom()),
            &[
                (0.0, SKY.with_alpha(0.16)),
                (0.65, Rgba::new(0.12, 0.25, 0.45, 0.14)),
                (1.0, WHITE.with_alpha(0.04)),
            ],
        ) {
            let rr = windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT {
                rect: crate::render::d2d::to_rect(w_r),
                radiusX: 14.0,
                radiusY: 14.0,
            };
            d2d.ctx.FillRoundedRectangle(&rr, &gb);
        }
    }
    d2d.stroke_round_rect(w_r, 14.0, SKY.with_alpha(0.18), 1.0);
    d2d.draw_text(&state.weather.city, Rect::new(w_r.x + 12.0, w_r.y + 8.0, w_r.w - 44.0, 18.0), 12.0, 600, INK_PRIMARY, 0, false);
    draw_icon(d2d, "cloud-sun", w_r.right() - 20.0, w_r.y + 18.0, 16.0, SKY);
    let temp_fs = if compact_h { 21.0 } else { 26.0 };
    d2d.draw_text(&format!("{}°", state.weather.temp_c), Rect::new(w_r.x + 12.0, w_r.bottom() - if compact_h { 34.0 } else { 42.0 }, 72.0, 32.0), temp_fs, 700, WHITE, 0, false);
    d2d.draw_text(&state.weather.condition_vi, Rect::new(w_r.x + 74.0, w_r.bottom() - if compact_h { 32.0 } else { 36.0 }, w_r.w - 86.0, 16.0), 10.5, 600, INK_PRIMARY, 2, false);
    d2d.draw_text(
        &format!("H {}° · L {}°", state.weather.high_c, state.weather.low_c),
        Rect::new(w_r.x + 74.0, w_r.bottom() - 18.0, w_r.w - 86.0, 14.0),
        9.8,
        400,
        INK_MUTED,
        2,
        false,
    );

    // 2. SYSTEM MONITOR CARD (Live Task-Manager PDH CPU + real CPU chip name + RAM GB)
    let s_r = cell(1);
    draw_nusa_card(d2d, s_r, 14.0);
    let sys_title = if state.stats.cpu_name.is_empty() {
        "Hệ thống".to_string()
    } else {
        state.stats.cpu_name.clone()
    };
    d2d.draw_text(&sys_title, Rect::new(s_r.x + 12.0, s_r.y + 8.0, s_r.w - 42.0, 18.0), 11.5, 600, INK_PRIMARY, 0, false);
    draw_icon(d2d, "cpu", s_r.right() - 20.0, s_r.y + 18.0, 15.0, EMERALD);

    let bar_x = s_r.x + 46.0;
    let bar_w = (s_r.w - 92.0).max(32.0);
    let cpu_y = s_r.y + if compact_h { 27.0 } else { 32.0 };
    d2d.draw_text("CPU", Rect::new(s_r.x + 12.0, cpu_y - 2.0, 32.0, 15.0), 10.0, 500, INK_MUTED, 0, false);
    d2d.fill_round_rect(Rect::new(bar_x, cpu_y + 3.0, bar_w, 5.5), 2.75, WHITE.with_alpha(0.14));
    d2d.fill_round_rect(Rect::new(bar_x, cpu_y + 3.0, (bar_w * state.stats.cpu_percent as f32 / 100.0).max(4.0), 5.5), 2.75, EMERALD);
    d2d.draw_text(&format!("{}%", state.stats.cpu_percent), Rect::new(s_r.right() - 42.0, cpu_y - 2.0, 30.0, 15.0), 10.5, 700, WHITE, 2, false);

    let ram_y = cpu_y + if compact_h { 17.0 } else { 20.0 };
    d2d.draw_text("RAM", Rect::new(s_r.x + 12.0, ram_y - 2.0, 32.0, 15.0), 10.0, 500, INK_MUTED, 0, false);
    d2d.fill_round_rect(Rect::new(bar_x, ram_y + 3.0, bar_w, 5.5), 2.75, WHITE.with_alpha(0.14));
    d2d.fill_round_rect(Rect::new(bar_x, ram_y + 3.0, (bar_w * state.stats.ram_percent as f32 / 100.0).max(4.0), 5.5), 2.75, SKY);
    d2d.draw_text(&format!("{}%", state.stats.ram_percent), Rect::new(s_r.right() - 42.0, ram_y - 2.0, 30.0, 15.0), 10.5, 700, WHITE, 2, false);

    let ram_sub_y = s_r.bottom() - 18.0;
    if ram_sub_y >= ram_y + 15.0 {
        d2d.draw_text(
            &format!("{:.1} / {:.0} GB đã dùng", state.stats.ram_used_gb, state.stats.ram_total_gb),
            Rect::new(s_r.x + 12.0, ram_sub_y, s_r.w - 24.0, 14.0),
            9.5,
            400,
            INK_MUTED,
            0,
            false,
        );
    }

    // 3. BATTERY RING CARD
    let b_r = cell(2);
    draw_nusa_card(d2d, b_r, 14.0);
    let bat_pct = state.stats.battery_percent;
    let bat_col = if bat_pct <= 20 { ROSE } else { EMERALD };
    let ring_r = if compact_h { 16.0 } else { 20.0 };
    let rcx = b_r.x + 14.0 + ring_r;
    let rcy = b_r.y + b_r.h * 0.5;
    d2d.draw_arc_ring(rcx, rcy, ring_r, bat_pct as f32 / 100.0, bat_col, WHITE.with_alpha(0.12), 3.6);
    draw_icon(d2d, "bolt", rcx, rcy, if compact_h { 12.0 } else { 14.5 }, if state.stats.is_charging { AMBER } else { bat_col });

    let tx = rcx + ring_r + 12.0;
    let tw = (b_r.right() - tx - 10.0).max(56.0);
    d2d.draw_text("Pin Laptop", Rect::new(tx, b_r.y + if compact_h { 8.0 } else { 14.0 }, tw, 15.0), 10.5, 500, INK_MUTED, 0, false);
    d2d.draw_text(&format!("{bat_pct}%"), Rect::new(tx, b_r.y + if compact_h { 24.0 } else { 32.0 }, tw, 24.0), if compact_h { 17.0 } else { 20.0 }, 700, WHITE, 0, false);
    let sub = if !state.stats.has_battery {
        "Nguồn AC"
    } else if state.stats.is_charging {
        "Đang sạc pin"
    } else if state.stats.battery_saver_on {
        "Tiết kiệm pin"
    } else {
        "Đang dùng pin"
    };
    d2d.draw_text(sub, Rect::new(tx, b_r.bottom() - 20.0, tw, 15.0), 10.0, 500, bat_col, 0, false);

    // 4. LIVE NETWORK & OVERVIEW CARD (replaces duplicate Water / Pomodoro cards!)
    let n_r = cell(3);
    draw_nusa_card(d2d, n_r, 14.0);
    d2d.draw_text("Mạng & Trạng thái", Rect::new(n_r.x + 12.0, n_r.y + 8.0, n_r.w - 40.0, 18.0), 11.5, 600, INK_PRIMARY, 0, false);
    draw_icon(d2d, "wifi", n_r.right() - 20.0, n_r.y + 18.0, 14.5, SKY);

    let fmt_net = |kbps: f32| -> String {
        if kbps >= 1024.0 {
            format!("{:.1} MB/s", kbps / 1024.0)
        } else {
            format!("{:.0} KB/s", kbps)
        }
    };
    let ny = n_r.y + if compact_h { 28.0 } else { 34.0 };
    d2d.draw_text(&format!("↓ {}", fmt_net(state.stats.net_down_kbps)), Rect::new(n_r.x + 12.0, ny, (n_r.w - 24.0) * 0.5, 18.0), 12.5, 700, EMERALD, 0, false);
    d2d.draw_text(&format!("↑ {}", fmt_net(state.stats.net_up_kbps)), Rect::new(n_r.x + n_r.w * 0.5, ny, (n_r.w - 24.0) * 0.5, 18.0), 12.5, 700, SKY, 2, false);

    let today = Local::now().format("%Y-%m-%d").to_string();
    let today_cnt = state.prod.tasks.iter().filter(|t| t.date_iso == today && !t.done).count();
    let summary = format!(
        "{} thông báo · {} việc · {} Agent",
        state.unread_notif_count(),
        today_cnt,
        state.live_agents.len()
    );
    d2d.draw_text(&summary, Rect::new(n_r.x + 12.0, n_r.bottom() - 22.0, n_r.w - 24.0, 16.0), 9.8, 500, INK_MUTED, 0, false);
}

fn render_resize_handles(
    d2d: &mut D2DRenderer,
    state: &AppState,
    body: Rect,
    glow: [Rgba; 3],
    layout: &mut FrameLayout,
) {
    let active_edge = state.active_resize.map(|r| r.edge).or(state.hovered_edge);

    // Left/Right handles start STRICTLY below 2-row NavBar + scrollbar (y + 84px)
    // and stay strictly in the thin outer margin (7px edges, 12x12 outer corners)
    // so NO interior buttons (Camera, Send, Spotify, Mixer, 15p, Notepad) are EVER stolen!
    let side_top = (body.y + 84.0).min(body.bottom() - 24.0);
    let side_h = (body.bottom() - 14.0 - side_top).max(20.0);
    let left_h = Rect::new(body.x, side_top, 7.0, side_h);
    let right_h = Rect::new(body.right() - 7.0, side_top, 7.0, side_h);
    let bot_h = Rect::new(body.x + 16.0, body.bottom() - 8.0, (body.w - 32.0).max(20.0), 8.0);
    let bl_h = Rect::new(body.x, body.bottom() - 12.0, 12.0, 12.0);
    let br_h = Rect::new(body.right() - 12.0, body.bottom() - 12.0, 12.0, 12.0);

    layout.push(left_h, HitAction::Resize(ResizeEdge::Left), CursorKind::ResizeEW, 30);
    layout.push(right_h, HitAction::Resize(ResizeEdge::Right), CursorKind::ResizeEW, 30);
    layout.push(bot_h, HitAction::Resize(ResizeEdge::Bottom), CursorKind::ResizeNS, 30);
    layout.push(bl_h, HitAction::Resize(ResizeEdge::BottomLeft), CursorKind::ResizeNESW, 31);
    layout.push(br_h, HitAction::Resize(ResizeEdge::BottomRight), CursorKind::ResizeNWSE, 31);

    if matches!(active_edge, Some(ResizeEdge::Left | ResizeEdge::BottomLeft)) {
        d2d.fill_round_rect(Rect::new(body.x + 2.0, side_top + side_h * 0.5 - 24.0, 3.0, 48.0), 1.5, glow[0]);
    }
    if matches!(active_edge, Some(ResizeEdge::Right | ResizeEdge::BottomRight)) {
        d2d.fill_round_rect(Rect::new(body.right() - 5.0, side_top + side_h * 0.5 - 24.0, 3.0, 48.0), 1.5, glow[0]);
    }
    let bot_active = matches!(active_edge, Some(ResizeEdge::Bottom | ResizeEdge::BottomLeft | ResizeEdge::BottomRight));
    let b_w = if bot_active { 60.0 } else { 32.0 };
    d2d.fill_round_rect(
        Rect::new(body.x + (body.w - b_w) * 0.5, body.bottom() - 6.0, b_w, 3.0),
        1.5,
        if bot_active { glow[0] } else { WHITE.with_alpha(0.32) },
    );

    if state.active_resize.is_some() {
        let hud_txt = format!("{} × {} px · Nháy đúp viền để đặt lại", body.w as u32, body.h as u32);
        let hw = d2d.measure_text_width(&hud_txt, 11.0, 600).ceil() + 28.0;
        let hr = Rect::new(body.x + (body.w - hw) * 0.5, body.bottom() - 34.0, hw, 24.0);
        d2d.fill_round_rect(hr, 12.0, Rgba::new(0.0, 0.0, 0.0, 0.88));
        d2d.stroke_round_rect(hr, 12.0, glow[0].with_alpha(0.75), 1.0);
        d2d.fill_circle(hr.x + 11.0, hr.y + 12.0, 3.5, glow[0]);
        d2d.draw_text(&hud_txt, Rect::new(hr.x + 18.0, hr.y, hr.w - 22.0, hr.h), 11.0, 600, WHITE, 0, false);
    }
}
