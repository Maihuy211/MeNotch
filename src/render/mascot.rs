use crate::config::{
    AppConfig, MascotAccessory, MascotEyeStyle, MascotMode, MascotSilhouette, Rgba,
};
use crate::render::d2d::D2DRenderer;
use crate::render::layout::Rect;

#[derive(Debug, Clone, Copy)]
pub enum MascotSize {
    Xs,
    Sm,
    Md,
}

/// Pure Direct2D vector renderer for mascot "Mẻ" — faithful to CatMascotEyes.tsx:
/// 5 silhouettes, 5 eye expressions, 6 accessories, 3-layer 60fps cursor tracking,
/// natural blink, music bounce, and mic-mute reactive tint.
pub fn draw_me_mascot(
    d2d: &D2DRenderer,
    cx: f32,
    cy: f32,
    size: MascotSize,
    cfg: &AppConfig,
    glow_color: Rgba,
    gaze_x: f32,
    gaze_y: f32,
    blink_amount: f32,
    is_playing: bool,
    is_mic_muted: bool,
    eq_phase: f32,
) {
    if cfg.mascot_mode == MascotMode::Off {
        return;
    }

    let (base_w, base_h, base_ew, base_eh, base_pw, base_ph, base_gap, hx, hy, sx, sy, px, py) =
        match size {
            MascotSize::Xs => (28.0, 20.0, 7.2, 8.2, 2.8, 3.4, 3.2, 1.8, 1.25, 2.1, 1.45, 2.8, 2.4),
            MascotSize::Sm => (34.0, 24.0, 8.4, 9.6, 3.3, 4.0, 4.0, 2.2, 1.5, 2.5, 1.75, 3.2, 2.8),
            MascotSize::Md => (52.0, 36.0, 12.8, 14.6, 5.2, 6.2, 6.6, 3.2, 2.2, 3.5, 2.4, 4.6, 4.0),
        };

    let sf = (cfg.mascot_scale.clamp(80, 140) as f32) / 100.0;
    let w = base_w * sf;
    let h = base_h * sf;
    let ew = base_ew * sf;
    let eh = base_eh * sf;
    let pw = base_pw * sf;
    let ph = base_ph * sf;
    let gap = base_gap * sf;

    let custom_accent = if !cfg.mascot_color.trim().is_empty() {
        Rgba::from_hex(&cfg.mascot_color).unwrap_or(glow_color)
    } else {
        glow_color
    };

    let rose = Rgba::from_hex("#fb7185").unwrap();
    // Always honor the user's chosen color (never hijack Mẻ's whole color when mic is muted!)
    let active_glow = custom_accent;
    let iris_color = if cfg.mascot_mode == MascotMode::Reactive && is_playing {
        active_glow
    } else {
        Rgba::new(1.0, 1.0, 1.0, 1.0)
    };

    let glow_pct = (cfg.mascot_glow as f32 / 100.0).clamp(0.0, 1.0);
    let bounce_y = if cfg.mascot_mode == MascotMode::Reactive && is_playing {
        -(eq_phase * 2.2).sin().abs() * (1.2 * sf)
    } else {
        0.0
    };

    // Layer 1: subtle head shift toward mouse
    let ox = cx - w * 0.5 + gaze_x * hx;
    let oy = cy - h * 0.5 + gaze_y * hy + bounce_y;
    let map = |vx: f32, vy: f32| -> (f32, f32) { (ox + (vx / 36.0) * w, oy + (vy / 26.0) * h) };

    // Soft ambient halo behind Mẻ
    if glow_pct > 0.08 {
        d2d.fill_ellipse(
            cx + gaze_x * hx,
            cy + gaze_y * hy + bounce_y + h * 0.06,
            w * 0.52,
            h * 0.48,
            active_glow.with_alpha(0.14 * glow_pct),
        );
    }

    // 1. Silhouette Layer
    match cfg.mascot_style {
        MascotSilhouette::Classic => {
            let pts = [
                map(5.5, 14.5),
                map(8.4, 4.4),
                map(11.4, 4.4),
                map(15.2, 9.2),
                map(18.0, 8.7),
                map(20.8, 9.2),
                map(24.6, 4.4),
                map(27.6, 4.4),
                map(30.5, 14.5),
                map(29.2, 20.6),
                map(24.2, 23.8),
                map(18.0, 24.2),
                map(11.8, 23.8),
                map(6.8, 20.6),
            ];
            d2d.fill_and_stroke_polygon(
                &pts,
                Some(active_glow.with_alpha(0.11)),
                Some((active_glow.with_alpha(0.65), 1.05 * sf)),
            );
        }
        MascotSilhouette::Cyber => {
            let pts = [
                map(5.0, 13.0),
                map(8.5, 3.5),
                map(14.0, 8.5),
                map(22.0, 8.5),
                map(27.5, 3.5),
                map(31.0, 13.0),
                map(28.5, 22.5),
                map(22.0, 24.5),
                map(14.0, 24.5),
                map(7.5, 22.5),
            ];
            d2d.fill_and_stroke_polygon(
                &pts,
                Some(active_glow.with_alpha(0.14)),
                Some((active_glow, 1.15 * sf)),
            );
            let (vx, vy) = map(7.5, 11.0);
            let visor = Rect::new(vx, vy, (21.0 / 36.0) * w, (9.2 / 26.0) * h);
            d2d.fill_round_rect(visor, 3.2 * sf, Rgba::new(0.02, 0.03, 0.06, 0.78));
            d2d.stroke_round_rect(visor, 3.2 * sf, active_glow.with_alpha(0.55), 0.8 * sf);
        }
        MascotSilhouette::Chibi => {
            let pts = [
                map(4.4, 15.2),
                map(6.6, 7.0),
                map(9.2, 4.4),
                map(13.8, 8.2),
                map(18.0, 7.6),
                map(22.2, 8.2),
                map(26.8, 4.4),
                map(29.4, 7.0),
                map(31.6, 15.2),
                map(29.8, 21.4),
                map(24.4, 24.0),
                map(18.0, 24.3),
                map(11.6, 24.0),
                map(6.2, 21.4),
            ];
            d2d.fill_and_stroke_polygon(
                &pts,
                Some(active_glow.with_alpha(0.13)),
                Some((active_glow.with_alpha(0.72), 1.05 * sf)),
            );
            // Chibi blush cheeks
            let (b1x, b1y) = map(9.2, 19.6);
            let (b2x, b2y) = map(26.8, 19.6);
            d2d.fill_ellipse(b1x, b1y, 2.2 / 36.0 * w, 1.1 / 26.0 * h, rose.with_alpha(0.58));
            d2d.fill_ellipse(b2x, b2y, 2.2 / 36.0 * w, 1.1 / 26.0 * h, rose.with_alpha(0.58));
            // Cute whiskers
            let wc = active_glow.with_alpha(0.55);
            let (w1a, w1b) = (map(2.5, 17.5), map(5.6, 18.0));
            let (w2a, w2b) = (map(2.8, 20.0), map(5.8, 19.6));
            let (w3a, w3b) = (map(33.5, 17.5), map(30.4, 18.0));
            let (w4a, w4b) = (map(33.2, 20.0), map(30.2, 19.6));
            d2d.draw_line(w1a.0, w1a.1, w1b.0, w1b.1, wc, 0.8 * sf);
            d2d.draw_line(w2a.0, w2a.1, w2b.0, w2b.1, wc, 0.8 * sf);
            d2d.draw_line(w3a.0, w3a.1, w3b.0, w3b.1, wc, 0.8 * sf);
            d2d.draw_line(w4a.0, w4a.1, w4b.0, w4b.1, wc, 0.8 * sf);
        }
        MascotSilhouette::Pixel => {
            let pts = [
                map(7.0, 5.0),
                map(11.0, 5.0),
                map(11.0, 7.0),
                map(13.0, 7.0),
                map(13.0, 9.0),
                map(23.0, 9.0),
                map(23.0, 7.0),
                map(25.0, 7.0),
                map(25.0, 5.0),
                map(29.0, 5.0),
                map(29.0, 11.0),
                map(31.0, 11.0),
                map(31.0, 21.0),
                map(29.0, 21.0),
                map(29.0, 23.0),
                map(27.0, 23.0),
                map(27.0, 24.0),
                map(9.0, 24.0),
                map(9.0, 23.0),
                map(7.0, 23.0),
                map(7.0, 21.0),
                map(5.0, 21.0),
                map(5.0, 11.0),
                map(7.0, 11.0),
            ];
            d2d.fill_and_stroke_polygon(
                &pts,
                Some(active_glow.with_alpha(0.14)),
                Some((active_glow, 1.05 * sf)),
            );
        }
        MascotSilhouette::Minimal => {}
    }

    // 2. Eyes Layer (with responsive 3-layer tracking + natural blink)
    let eye_mid_x = cx + gaze_x * (hx + sx * 0.68);
    let eye_mid_y = cy + h * 0.10 + gaze_y * (hy + sy * 0.68) + bounce_y;
    let left_ex = eye_mid_x - (ew * 0.5 + gap * 0.5);
    let right_ex = eye_mid_x + (ew * 0.5 + gap * 0.5);

    if cfg.mascot_mode == MascotMode::Sleepy {
        let c = Rgba::from_hex("#e2e8f0").unwrap();
        for ex in [left_ex, right_ex] {
            d2d.draw_quad_curve(
                (ex - ew * 0.45, eye_mid_y),
                (ex, eye_mid_y + eh * 0.42),
                (ex + ew * 0.45, eye_mid_y),
                c,
                1.6 * sf,
            );
        }
    } else if cfg.mascot_eye_style == MascotEyeStyle::Happy {
        for ex in [left_ex, right_ex] {
            d2d.draw_quad_curve(
                (ex - ew * 0.46, eye_mid_y + eh * 0.2),
                (ex, eye_mid_y - eh * 0.42),
                (ex + ew * 0.46, eye_mid_y + eh * 0.2),
                iris_color,
                1.7 * sf,
            );
        }
    } else if cfg.mascot_eye_style == MascotEyeStyle::Star {
        let blink_scale = (1.0 - blink_amount * 0.90).max(0.08);
        for ex in [left_ex, right_ex] {
            let rx = ew * 0.5;
            let ry = eh * 0.5 * blink_scale;
            let inner = 0.28;
            let sx_p = ex + gaze_x * px * 0.35;
            let sy_p = eye_mid_y + gaze_y * py * 0.35;
            let star = [
                (sx_p, sy_p - ry),
                (sx_p + rx * inner, sy_p - ry * inner),
                (sx_p + rx, sy_p),
                (sx_p + rx * inner, sy_p + ry * inner),
                (sx_p, sy_p + ry),
                (sx_p - rx * inner, sy_p + ry * inner),
                (sx_p - rx, sy_p),
                (sx_p - rx * inner, sy_p - ry * inner),
            ];
            d2d.fill_and_stroke_polygon(&star, Some(iris_color), None);
        }
    } else {
        let is_pixel = cfg.mascot_style == MascotSilhouette::Pixel
            || cfg.mascot_eye_style == MascotEyeStyle::Pixel;
        let is_slit = cfg.mascot_eye_style == MascotEyeStyle::CatSlit;
        let blink_scale = (1.0 - blink_amount * 0.92).max(0.08);
        let cur_eh = eh * blink_scale;

        for ex in [left_ex, right_ex] {
            if glow_pct > 0.05 {
                d2d.fill_ellipse(
                    ex,
                    eye_mid_y,
                    ew * 0.64,
                    cur_eh * 0.64,
                    active_glow.with_alpha(0.32 * glow_pct),
                );
            }
            if is_pixel {
                d2d.fill_round_rect(
                    Rect::new(ex - ew * 0.5, eye_mid_y - cur_eh * 0.5, ew, cur_eh),
                    1.2 * sf,
                    iris_color,
                );
            } else {
                d2d.fill_ellipse(ex, eye_mid_y, ew * 0.5, cur_eh * 0.5, iris_color);
            }

            if blink_scale > 0.35 {
                let p_w = if is_slit { (pw * 0.54).max(1.8) } else { pw };
                let p_h = if is_slit { cur_eh * 0.78 } else { ph * blink_scale };
                let max_dx = (ew * 0.5 - p_w * 0.5).max(0.5);
                let max_dy = (cur_eh * 0.5 - p_h * 0.5).max(0.4);
                let pcx = ex + (gaze_x * px).clamp(-max_dx, max_dx);
                let pcy = eye_mid_y + (gaze_y * py).clamp(-max_dy, max_dy);
                let dark = Rgba::from_hex("#070a12").unwrap();
                if is_pixel {
                    d2d.fill_round_rect(
                        Rect::new(pcx - p_w * 0.5, pcy - p_h * 0.5, p_w, p_h),
                        0.8,
                        dark,
                    );
                } else {
                    d2d.fill_ellipse(pcx, pcy, p_w * 0.5, p_h * 0.5, dark);
                }

                // Crisp anime specular catchlight dot
                if !is_slit {
                    let dot_r = (p_w * 0.22).max(0.8);
                    d2d.fill_circle(
                        pcx + p_w * 0.22,
                        pcy - p_h * 0.22,
                        dot_r,
                        Rgba::new(1.0, 1.0, 1.0, 0.95),
                    );
                }
            }
        }
    }

    // 3. Accessory Layer
    match cfg.mascot_accessory {
        MascotAccessory::None => {}
        MascotAccessory::Headphones => {
            let (a0, ac, a1) = (map(4.5, 13.5), map(18.0, 0.5), map(31.5, 13.5));
            d2d.draw_quad_curve(a0, ac, a1, active_glow, 1.7 * sf);
            let (l0, r0) = (map(2.0, 12.2), map(30.4, 12.2));
            d2d.fill_round_rect(Rect::new(l0.0, l0.1, 3.6 / 36.0 * w, 7.4 / 26.0 * h), 1.6 * sf, active_glow);
            d2d.fill_round_rect(Rect::new(r0.0, r0.1, 3.6 / 36.0 * w, 7.4 / 26.0 * h), 1.6 * sf, active_glow);
        }
        MascotAccessory::Crown => {
            let pts = [
                map(12.5, 7.2),
                map(13.8, 2.2),
                map(16.3, 4.8),
                map(18.0, 1.4),
                map(19.7, 4.8),
                map(22.2, 2.2),
                map(23.5, 7.2),
            ];
            d2d.fill_and_stroke_polygon(
                &pts,
                Some(Rgba::from_hex("#fbbf24").unwrap()),
                Some((Rgba::from_hex("#fef08a").unwrap(), 0.7 * sf)),
            );
        }
        MascotAccessory::Halo => {
            let (hx_c, hy_c) = map(18.0, 2.4);
            d2d.stroke_ellipse(
                hx_c,
                hy_c,
                6.6 / 36.0 * w,
                1.8 / 26.0 * h,
                Rgba::from_hex("#fde047").unwrap(),
                1.35 * sf,
            );
        }
        MascotAccessory::Bow => {
            let left_tri = [map(23.5, 6.2), map(19.8, 4.2), map(19.8, 8.2)];
            let right_tri = [map(23.5, 6.2), map(27.2, 4.2), map(27.2, 8.2)];
            d2d.fill_and_stroke_polygon(&left_tri, Some(rose), None);
            d2d.fill_and_stroke_polygon(&right_tri, Some(rose), None);
            let (bcx, bcy) = map(23.5, 6.2);
            d2d.fill_circle(bcx, bcy, 1.2 * sf, Rgba::from_hex("#ffe4e6").unwrap());
        }
        MascotAccessory::Glasses => {
            let (g1x, g1y) = map(8.2, 11.4);
            let (g2x, g2y) = map(19.6, 11.4);
            let gw = 8.2 / 36.0 * w;
            let gh = 7.6 / 26.0 * h;
            let frame = Rgba::from_hex("#f8fafc").unwrap();
            let lens = Rgba::from_hex("#38bdf8").unwrap().with_alpha(0.14);
            d2d.fill_round_rect(Rect::new(g1x, g1y, gw, gh), 2.2 * sf, lens);
            d2d.stroke_round_rect(Rect::new(g1x, g1y, gw, gh), 2.2 * sf, frame, 1.0 * sf);
            d2d.fill_round_rect(Rect::new(g2x, g2y, gw, gh), 2.2 * sf, lens);
            d2d.stroke_round_rect(Rect::new(g2x, g2y, gw, gh), 2.2 * sf, frame, 1.0 * sf);
            let (br1, br2) = (map(16.4, 14.8), map(19.6, 14.8));
            d2d.draw_line(br1.0, br1.1, br2.0, br2.1, frame, 1.0 * sf);
        }
    }

    // Subtle tiny mute indicator dot without overriding Mẻ's chosen color
    if cfg.mascot_mode == MascotMode::Reactive && is_mic_muted {
        let (dx, dy) = map(31.2, 20.5);
        d2d.fill_circle(dx, dy, 2.1 * sf, Rgba::from_hex("#fb7185").unwrap());
    }
}
