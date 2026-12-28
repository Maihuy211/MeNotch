use crate::config::Rgba;
use crate::render::d2d::D2DRenderer;
use crate::render::layout::Rect;

/// Maps each Notch tab ID to its crisp Lucide-style vector icon name.
pub fn tab_icon_name(tab_id: &str) -> &'static str {
    match tab_id {
        "music" => "music",
        "ai" => "sparkle",
        "notifications" => "bell",
        "audio" => "sliders",
        "widgets" => "grid",
        "shelf" => "folder",
        "focus" => "timer",
        "laptop" => "laptop",
        "tasks" => "calendar",
        "vault" => "shield",
        "studio" => "radio",
        "agents" => "bot",
        "utilities" => "wrench",
        _ => "grid",
    }
}

/// Crisp Lucide-style Direct2D vector icon renderer (zero bitmap/font dependencies).
pub fn draw_icon(d2d: &D2DRenderer, kind: &str, cx: f32, cy: f32, s: f32, c: Rgba) {
    let r = s * 0.5;
    let sw = (s * 0.105).clamp(1.15, 1.8);
    let rose = Rgba::new(0.984, 0.443, 0.522, 1.0);

    match kind {
        "bell" | "bell-off" => {
            d2d.draw_quad_curve((cx - r * 0.62, cy + r * 0.34), (cx - r * 0.54, cy - r * 0.80), (cx, cy - r * 0.74), c, sw);
            d2d.draw_quad_curve((cx, cy - r * 0.74), (cx + r * 0.54, cy - r * 0.80), (cx + r * 0.62, cy + r * 0.34), c, sw);
            d2d.draw_line(cx - r * 0.80, cy + r * 0.34, cx + r * 0.80, cy + r * 0.34, c, sw);
            d2d.draw_line(cx - r * 0.22, cy + r * 0.68, cx + r * 0.22, cy + r * 0.68, c, sw);
            if kind == "bell-off" {
                d2d.draw_line(cx - r * 0.78, cy - r * 0.74, cx + r * 0.78, cy + r * 0.74, c, sw + 0.15);
            }
        }
        "mic" | "mic-off" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.30, cy - r * 0.78, r * 0.60, r * 0.98), r * 0.30, c, sw);
            d2d.draw_quad_curve((cx - r * 0.60, cy + r * 0.04), (cx, cy + r * 0.82), (cx + r * 0.60, cy + r * 0.04), c, sw);
            d2d.draw_line(cx, cy + r * 0.44, cx, cy + r * 0.80, c, sw);
            d2d.draw_line(cx - r * 0.30, cy + r * 0.80, cx + r * 0.30, cy + r * 0.80, c, sw);
            if kind == "mic-off" {
                d2d.draw_line(cx - r * 0.78, cy - r * 0.74, cx + r * 0.78, cy + r * 0.74, c, sw + 0.15);
            }
        }
        "pin" | "pin-off" => {
            d2d.draw_line(cx - r * 0.42, cy - r * 0.66, cx + r * 0.42, cy - r * 0.66, c, sw);
            d2d.draw_line(cx - r * 0.30, cy - r * 0.66, cx - r * 0.54, cy + r * 0.14, c, sw);
            d2d.draw_line(cx + r * 0.30, cy - r * 0.66, cx + r * 0.54, cy + r * 0.14, c, sw);
            d2d.draw_line(cx - r * 0.62, cy + r * 0.14, cx + r * 0.62, cy + r * 0.14, c, sw);
            d2d.draw_line(cx, cy + r * 0.14, cx, cy + r * 0.80, c, sw);
            if kind == "pin-off" {
                d2d.draw_line(cx - r * 0.74, cy - r * 0.74, cx + r * 0.74, cy + r * 0.74, c, sw + 0.1);
            }
        }
        "settings" => {
            d2d.stroke_ellipse(cx, cy, r * 0.38, r * 0.38, c, sw);
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::TAU / 8.0;
                d2d.draw_line(
                    cx + ang.cos() * r * 0.56,
                    cy + ang.sin() * r * 0.56,
                    cx + ang.cos() * r * 0.84,
                    cy + ang.sin() * r * 0.84,
                    c,
                    sw,
                );
            }
        }
        "music" => {
            d2d.draw_line(cx - r * 0.08, cy + r * 0.44, cx - r * 0.08, cy - r * 0.68, c, sw);
            d2d.draw_line(cx - r * 0.08, cy - r * 0.68, cx + r * 0.56, cy - r * 0.42, c, sw);
            d2d.stroke_ellipse(cx - r * 0.34, cy + r * 0.46, r * 0.28, r * 0.24, c, sw);
        }
        "quote" => {
            // Lucide MessageSquareQuote icon (matches v2.5 Lời button!)
            let box_r = Rect::new(cx - r * 0.78, cy - r * 0.70, r * 1.56, r * 1.18);
            d2d.stroke_round_rect(box_r, r * 0.28, c, sw);
            // Tiny bottom-left speech tail
            d2d.draw_line(cx - r * 0.42, box_r.bottom(), cx - r * 0.68, cy + r * 0.78, c, sw);
            // Two crisp quote lines inside bubble
            d2d.draw_line(cx - r * 0.34, cy - r * 0.22, cx + r * 0.34, cy - r * 0.22, c, sw);
            d2d.draw_line(cx - r * 0.34, cy + r * 0.14, cx + r * 0.10, cy + r * 0.14, c, sw);
        }
        "disc" => {
            d2d.stroke_ellipse(cx, cy, r * 0.78, r * 0.78, c, sw);
            d2d.stroke_ellipse(cx, cy, r * 0.24, r * 0.24, c, sw);
        }
        "sparkle" => {
            let pts = [
                (cx - r * 0.08, cy - r * 0.82),
                (cx + r * 0.10, cy - r * 0.20),
                (cx + r * 0.68, cy - r * 0.02),
                (cx + r * 0.10, cy + r * 0.16),
                (cx - r * 0.08, cy + r * 0.78),
                (cx - r * 0.26, cy + r * 0.16),
                (cx - r * 0.84, cy - r * 0.02),
                (cx - r * 0.26, cy - r * 0.20),
            ];
            d2d.fill_and_stroke_polygon(&pts, Some(c.with_alpha(0.16)), Some((c, sw)));
            // Small secondary star top-right
            d2d.draw_line(cx + r * 0.56, cy - r * 0.78, cx + r * 0.56, cy - r * 0.36, c, sw * 0.9);
            d2d.draw_line(cx + r * 0.35, cy - r * 0.57, cx + r * 0.77, cy - r * 0.57, c, sw * 0.9);
        }
        "sliders" | "audio" => {
            // 3 vertical faders with horizontal crossbar ticks (Lucide Sliders)
            for (dx, ty) in [(-r * 0.56, -r * 0.12), (0.0, r * 0.22), (r * 0.56, -r * 0.26)] {
                d2d.draw_line(cx + dx, cy - r * 0.72, cx + dx, cy + r * 0.72, c, sw);
                d2d.draw_line(cx + dx - r * 0.20, cy + ty, cx + dx + r * 0.20, cy + ty, c, sw + 0.35);
            }
        }
        "grid" | "widgets" => {
            let b = r * 0.66;
            let g = r * 0.12;
            d2d.stroke_round_rect(Rect::new(cx - b - g, cy - b - g, b, b), 1.6, c, sw);
            d2d.stroke_round_rect(Rect::new(cx + g, cy - b - g, b, b), 1.6, c, sw);
            d2d.stroke_round_rect(Rect::new(cx - b - g, cy + g, b, b), 1.6, c, sw);
            d2d.stroke_round_rect(Rect::new(cx + g, cy + g, b, b), 1.6, c, sw);
        }
        "folder" => {
            let pts = [
                (cx - r * 0.78, cy - r * 0.58),
                (cx - r * 0.18, cy - r * 0.58),
                (cx, cy - r * 0.34),
                (cx + r * 0.78, cy - r * 0.34),
                (cx + r * 0.78, cy + r * 0.64),
                (cx - r * 0.78, cy + r * 0.64),
            ];
            d2d.fill_and_stroke_polygon(&pts, Some(c.with_alpha(0.10)), Some((c, sw)));
        }
        "calendar" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.74, cy - r * 0.56, r * 1.48, r * 1.28), 2.2, c, sw);
            d2d.draw_line(cx - r * 0.74, cy - r * 0.14, cx + r * 0.74, cy - r * 0.14, c, sw);
            d2d.draw_line(cx - r * 0.34, cy - r * 0.82, cx - r * 0.34, cy - r * 0.44, c, sw);
            d2d.draw_line(cx + r * 0.34, cy - r * 0.82, cx + r * 0.34, cy - r * 0.44, c, sw);
            // Tiny check inside
            d2d.draw_line(cx - r * 0.24, cy + r * 0.26, cx - r * 0.04, cy + r * 0.44, c, sw);
            d2d.draw_line(cx - r * 0.04, cy + r * 0.44, cx + r * 0.32, cy + r * 0.10, c, sw);
        }
        "timer" => {
            d2d.stroke_ellipse(cx, cy + r * 0.10, r * 0.66, r * 0.66, c, sw);
            d2d.draw_line(cx - r * 0.26, cy - r * 0.78, cx + r * 0.26, cy - r * 0.78, c, sw);
            d2d.draw_line(cx, cy + r * 0.10, cx + r * 0.26, cy - r * 0.16, c, sw);
        }
        "laptop" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.68, cy - r * 0.58, r * 1.36, r * 0.92), 1.8, c, sw);
            d2d.draw_line(cx - r * 0.88, cy + r * 0.56, cx + r * 0.88, cy + r * 0.56, c, sw + 0.2);
        }
        "radio" => {
            d2d.fill_circle(cx, cy, r * 0.20, c);
            d2d.draw_quad_curve((cx - r * 0.42, cy - r * 0.36), (cx - r * 0.62, cy), (cx - r * 0.42, cy + r * 0.36), c, sw);
            d2d.draw_quad_curve((cx + r * 0.42, cy - r * 0.36), (cx + r * 0.62, cy), (cx + r * 0.42, cy + r * 0.36), c, sw);
            d2d.draw_quad_curve((cx - r * 0.68, cy - r * 0.58), (cx - r * 0.96, cy), (cx - r * 0.68, cy + r * 0.58), c, sw);
            d2d.draw_quad_curve((cx + r * 0.68, cy - r * 0.58), (cx + r * 0.96, cy), (cx + r * 0.68, cy + r * 0.58), c, sw);
        }
        "bot" => {
            d2d.draw_line(cx, cy - r * 0.78, cx, cy - r * 0.42, c, sw);
            d2d.fill_circle(cx, cy - r * 0.80, r * 0.12, c);
            d2d.stroke_round_rect(Rect::new(cx - r * 0.68, cy - r * 0.42, r * 1.36, r * 1.04), 2.5, c, sw);
            d2d.fill_circle(cx - r * 0.26, cy + r * 0.06, r * 0.13, c);
            d2d.fill_circle(cx + r * 0.26, cy + r * 0.06, r * 0.13, c);
            d2d.draw_line(cx - r * 0.88, cy + r * 0.08, cx - r * 0.68, cy + r * 0.08, c, sw);
            d2d.draw_line(cx + r * 0.68, cy + r * 0.08, cx + r * 0.88, cy + r * 0.08, c, sw);
        }
        "shield" => {
            let pts = [
                (cx, cy - r * 0.84),
                (cx + r * 0.70, cy - r * 0.46),
                (cx + r * 0.60, cy + r * 0.30),
                (cx, cy + r * 0.86),
                (cx - r * 0.60, cy + r * 0.30),
                (cx - r * 0.70, cy - r * 0.46),
            ];
            d2d.fill_and_stroke_polygon(&pts, Some(c.with_alpha(0.14)), Some((c, sw)));
            d2d.draw_line(cx - r * 0.24, cy + r * 0.02, cx - r * 0.04, cy + r * 0.22, c, sw);
            d2d.draw_line(cx - r * 0.04, cy + r * 0.22, cx + r * 0.30, cy - r * 0.16, c, sw);
        }
        "wrench" => {
            d2d.draw_line(cx - r * 0.56, cy + r * 0.56, cx + r * 0.26, cy - r * 0.26, c, sw + 0.3);
            d2d.stroke_ellipse(cx + r * 0.42, cy - r * 0.42, r * 0.34, r * 0.34, c, sw);
            d2d.fill_circle(cx - r * 0.56, cy + r * 0.56, r * 0.16, c);
        }
        "prev" => {
            d2d.draw_line(cx - r * 0.54, cy - r * 0.54, cx - r * 0.54, cy + r * 0.54, c, sw + 0.35);
            d2d.fill_and_stroke_polygon(
                &[(cx - r * 0.36, cy), (cx + r * 0.54, cy - r * 0.56), (cx + r * 0.54, cy + r * 0.56)],
                Some(c),
                None,
            );
        }
        "next" => {
            d2d.draw_line(cx + r * 0.54, cy - r * 0.54, cx + r * 0.54, cy + r * 0.54, c, sw + 0.35);
            d2d.fill_and_stroke_polygon(
                &[(cx + r * 0.36, cy), (cx - r * 0.54, cy - r * 0.56), (cx - r * 0.54, cy + r * 0.56)],
                Some(c),
                None,
            );
        }
        "play" => {
            d2d.fill_and_stroke_polygon(
                &[(cx - r * 0.36, cy - r * 0.56), (cx + r * 0.60, cy), (cx - r * 0.36, cy + r * 0.56)],
                Some(c),
                None,
            );
        }
        "pause" => {
            d2d.fill_round_rect(Rect::new(cx - r * 0.46, cy - r * 0.54, r * 0.32, r * 1.08), 1.4, c);
            d2d.fill_round_rect(Rect::new(cx + r * 0.14, cy - r * 0.54, r * 0.32, r * 1.08), 1.4, c);
        }
        "volume" | "volume-mute" => {
            d2d.fill_and_stroke_polygon(
                &[
                    (cx - r * 0.66, cy - r * 0.26),
                    (cx - r * 0.24, cy - r * 0.26),
                    (cx + r * 0.16, cy - r * 0.64),
                    (cx + r * 0.16, cy + r * 0.64),
                    (cx - r * 0.24, cy + r * 0.26),
                    (cx - r * 0.66, cy + r * 0.26),
                ],
                Some(c),
                None,
            );
            if kind == "volume-mute" {
                d2d.draw_line(cx + r * 0.38, cy - r * 0.32, cx + r * 0.84, cy + r * 0.32, rose, sw + 0.2);
                d2d.draw_line(cx + r * 0.84, cy - r * 0.32, cx + r * 0.38, cy + r * 0.32, rose, sw + 0.2);
            } else {
                d2d.draw_quad_curve((cx + r * 0.40, cy - r * 0.36), (cx + r * 0.70, cy), (cx + r * 0.40, cy + r * 0.36), c, sw);
                d2d.draw_quad_curve((cx + r * 0.62, cy - r * 0.56), (cx + r * 0.96, cy), (cx + r * 0.62, cy + r * 0.56), c, sw);
            }
        }
        "headphones" => {
            d2d.draw_quad_curve((cx - r * 0.72, cy + r * 0.16), (cx, cy - r * 1.08), (cx + r * 0.72, cy + r * 0.16), c, sw);
            d2d.stroke_round_rect(Rect::new(cx - r * 0.82, cy + r * 0.04, r * 0.34, r * 0.62), 2.0, c, sw);
            d2d.stroke_round_rect(Rect::new(cx + r * 0.48, cy + r * 0.04, r * 0.34, r * 0.62), 2.0, c, sw);
        }
        "eye" | "eye-off" => {
            d2d.draw_quad_curve((cx - r * 0.82, cy), (cx, cy - r * 0.78), (cx + r * 0.82, cy), c, sw);
            d2d.draw_quad_curve((cx - r * 0.82, cy), (cx, cy + r * 0.78), (cx + r * 0.82, cy), c, sw);
            d2d.stroke_ellipse(cx, cy, r * 0.24, r * 0.24, c, sw);
            if kind == "eye-off" {
                d2d.draw_line(cx - r * 0.74, cy - r * 0.66, cx + r * 0.74, cy + r * 0.66, c, sw + 0.15);
            }
        }
        "refresh" => {
            d2d.draw_arc_ring(cx, cy, r * 0.66, 0.78, c, Rgba::new(0.0, 0.0, 0.0, 0.0), sw);
            d2d.draw_line(cx + r * 0.24, cy - r * 0.70, cx + r * 0.64, cy - r * 0.62, c, sw);
            d2d.draw_line(cx + r * 0.58, cy - r * 0.22, cx + r * 0.64, cy - r * 0.62, c, sw);
        }
        "trash" => {
            d2d.draw_line(cx - r * 0.66, cy - r * 0.46, cx + r * 0.66, cy - r * 0.46, c, sw);
            d2d.draw_line(cx - r * 0.24, cy - r * 0.72, cx + r * 0.24, cy - r * 0.72, c, sw);
            d2d.stroke_round_rect(Rect::new(cx - r * 0.50, cy - r * 0.46, r * 1.00, r * 1.18), 1.6, c, sw);
            d2d.draw_line(cx - r * 0.18, cy - r * 0.14, cx - r * 0.18, cy + r * 0.44, c, sw * 0.9);
            d2d.draw_line(cx + r * 0.18, cy - r * 0.14, cx + r * 0.18, cy + r * 0.44, c, sw * 0.9);
        }
        "cloud-sun" => {
            // Sun peeking top-right
            d2d.stroke_ellipse(cx + r * 0.30, cy - r * 0.26, r * 0.32, r * 0.32, c, sw);
            for ang in [-0.7f32, 0.0, -1.5] {
                d2d.draw_line(
                    cx + r * 0.30 + ang.cos() * r * 0.46,
                    cy - r * 0.26 + ang.sin() * r * 0.46,
                    cx + r * 0.30 + ang.cos() * r * 0.68,
                    cy - r * 0.26 + ang.sin() * r * 0.68,
                    c,
                    sw * 0.9,
                );
            }
            // Cloud bottom-left
            d2d.stroke_round_rect(Rect::new(cx - r * 0.76, cy + r * 0.02, r * 1.16, r * 0.58), r * 0.29, c, sw);
            d2d.draw_quad_curve((cx - r * 0.48, cy + r * 0.02), (cx - r * 0.18, cy - r * 0.48), (cx + r * 0.14, cy + r * 0.02), c, sw);
        }
        "cpu" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.50, cy - r * 0.50, r * 1.00, r * 1.00), 2.0, c, sw);
            d2d.stroke_round_rect(Rect::new(cx - r * 0.22, cy - r * 0.22, r * 0.44, r * 0.44), 1.0, c, sw * 0.9);
            for d in [-r * 0.22, r * 0.22] {
                d2d.draw_line(cx + d, cy - r * 0.80, cx + d, cy - r * 0.52, c, sw);
                d2d.draw_line(cx + d, cy + r * 0.52, cx + d, cy + r * 0.80, c, sw);
                d2d.draw_line(cx - r * 0.80, cy + d, cx - r * 0.52, cy + d, c, sw);
                d2d.draw_line(cx + r * 0.52, cy + d, cx + r * 0.80, cy + d, c, sw);
            }
        }
        "bolt" => {
            let pts = [
                (cx + r * 0.10, cy - r * 0.82),
                (cx - r * 0.46, cy + r * 0.08),
                (cx + r * 0.02, cy + r * 0.08),
                (cx - r * 0.14, cy + r * 0.82),
                (cx + r * 0.48, cy - r * 0.08),
                (cx + r * 0.00, cy - r * 0.08),
            ];
            d2d.fill_and_stroke_polygon(&pts, Some(c), None);
        }
        "droplet" => {
            let pts = [
                (cx, cy - r * 0.78),
                (cx + r * 0.52, cy + r * 0.12),
                (cx + r * 0.36, cy + r * 0.62),
                (cx, cy + r * 0.76),
                (cx - r * 0.36, cy + r * 0.62),
                (cx - r * 0.52, cy + r * 0.12),
            ];
            d2d.fill_and_stroke_polygon(&pts, Some(c.with_alpha(0.18)), Some((c, sw)));
        }
        "flame" => {
            let pts = [
                (cx + r * 0.06, cy - r * 0.80),
                (cx + r * 0.54, cy - r * 0.10),
                (cx + r * 0.42, cy + r * 0.56),
                (cx, cy + r * 0.76),
                (cx - r * 0.46, cy + r * 0.52),
                (cx - r * 0.52, cy + r * 0.02),
                (cx - r * 0.18, cy - r * 0.30),
            ];
            d2d.fill_and_stroke_polygon(&pts, Some(c.with_alpha(0.18)), Some((c, sw)));
        }
        "hourglass" => {
            d2d.draw_line(cx - r * 0.54, cy - r * 0.74, cx + r * 0.54, cy - r * 0.74, c, sw);
            d2d.draw_line(cx - r * 0.54, cy + r * 0.74, cx + r * 0.54, cy + r * 0.74, c, sw);
            d2d.draw_line(cx - r * 0.46, cy - r * 0.74, cx + r * 0.46, cy + r * 0.74, c, sw);
            d2d.draw_line(cx + r * 0.46, cy - r * 0.74, cx - r * 0.46, cy + r * 0.74, c, sw);
        }
        "camera" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.78, cy - r * 0.42, r * 1.56, r * 1.06), 2.4, c, sw);
            d2d.draw_line(cx - r * 0.34, cy - r * 0.42, cx - r * 0.18, cy - r * 0.68, c, sw);
            d2d.draw_line(cx - r * 0.18, cy - r * 0.68, cx + r * 0.18, cy - r * 0.68, c, sw);
            d2d.draw_line(cx + r * 0.18, cy - r * 0.68, cx + r * 0.34, cy - r * 0.42, c, sw);
            d2d.stroke_ellipse(cx, cy + r * 0.10, r * 0.30, r * 0.30, c, sw);
        }
        "video" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.80, cy - r * 0.48, r * 1.08, r * 0.96), 2.2, c, sw);
            let tri = [
                (cx + r * 0.30, cy - r * 0.14),
                (cx + r * 0.82, cy - r * 0.44),
                (cx + r * 0.82, cy + r * 0.44),
                (cx + r * 0.30, cy + r * 0.14),
            ];
            d2d.fill_and_stroke_polygon(&tri, None, Some((c, sw)));
        }
        "qr" => {
            let b = r * 0.62;
            d2d.stroke_round_rect(Rect::new(cx - r * 0.74, cy - r * 0.74, b, b), 1.2, c, sw);
            d2d.stroke_round_rect(Rect::new(cx + r * 0.12, cy - r * 0.74, b, b), 1.2, c, sw);
            d2d.stroke_round_rect(Rect::new(cx - r * 0.74, cy + r * 0.12, b, b), 1.2, c, sw);
            d2d.fill_round_rect(Rect::new(cx + r * 0.16, cy + r * 0.16, r * 0.24, r * 0.24), 0.5, c);
            d2d.fill_round_rect(Rect::new(cx + r * 0.50, cy + r * 0.50, r * 0.24, r * 0.24), 0.5, c);
        }
        "key" => {
            d2d.stroke_ellipse(cx - r * 0.38, cy, r * 0.36, r * 0.36, c, sw);
            d2d.draw_line(cx - r * 0.02, cy, cx + r * 0.78, cy, c, sw);
            d2d.draw_line(cx + r * 0.46, cy, cx + r * 0.46, cy + r * 0.34, c, sw);
            d2d.draw_line(cx + r * 0.74, cy, cx + r * 0.74, cy + r * 0.28, c, sw);
        }
        "lock" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.60, cy - r * 0.10, r * 1.20, r * 0.84), 2.2, c, sw);
            d2d.draw_quad_curve((cx - r * 0.36, cy - r * 0.10), (cx, cy - r * 1.02), (cx + r * 0.36, cy - r * 0.10), c, sw);
        }
        "pipette" => {
            d2d.draw_line(cx - r * 0.62, cy + r * 0.62, cx + r * 0.36, cy - r * 0.36, c, sw + 0.3);
            d2d.draw_line(cx + r * 0.14, cy - r * 0.58, cx + r * 0.58, cy - r * 0.14, c, sw);
            d2d.fill_circle(cx + r * 0.52, cy - r * 0.52, r * 0.22, c);
        }
        "scan" => {
            let l = cx - r * 0.72;
            let ri = cx + r * 0.72;
            let t = cy - r * 0.72;
            let b = cy + r * 0.72;
            let k = r * 0.36;
            d2d.draw_line(l, t, l + k, t, c, sw);
            d2d.draw_line(l, t, l, t + k, c, sw);
            d2d.draw_line(ri, t, ri - k, t, c, sw);
            d2d.draw_line(ri, t, ri, t + k, c, sw);
            d2d.draw_line(l, b, l + k, b, c, sw);
            d2d.draw_line(l, b, l, b - k, c, sw);
            d2d.draw_line(ri, b, ri - k, b, c, sw);
            d2d.draw_line(ri, b, ri, b - k, c, sw);
            d2d.draw_line(l + r * 0.20, cy, ri - r * 0.20, cy, c, sw);
        }
        "coffee" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.64, cy - r * 0.28, r * 1.02, r * 0.94), 2.2, c, sw);
            d2d.draw_quad_curve((cx + r * 0.38, cy - r * 0.14), (cx + r * 0.88, cy + r * 0.14), (cx + r * 0.38, cy + r * 0.42), c, sw);
            d2d.draw_line(cx - r * 0.28, cy - r * 0.74, cx - r * 0.28, cy - r * 0.48, c, sw);
            d2d.draw_line(cx + r * 0.08, cy - r * 0.74, cx + r * 0.08, cy - r * 0.48, c, sw);
        }
        "wifi" => {
            d2d.fill_circle(cx, cy + r * 0.52, r * 0.14, c);
            d2d.draw_quad_curve((cx - r * 0.40, cy + r * 0.18), (cx, cy - r * 0.16), (cx + r * 0.40, cy + r * 0.18), c, sw);
            d2d.draw_quad_curve((cx - r * 0.74, cy - r * 0.14), (cx, cy - r * 0.72), (cx + r * 0.74, cy - r * 0.14), c, sw);
        }
        "bluetooth" => {
            d2d.draw_line(cx, cy - r * 0.76, cx, cy + r * 0.76, c, sw);
            d2d.draw_line(cx, cy - r * 0.76, cx + r * 0.48, cy - r * 0.34, c, sw);
            d2d.draw_line(cx + r * 0.48, cy - r * 0.34, cx - r * 0.44, cy + r * 0.36, c, sw);
            d2d.draw_line(cx - r * 0.44, cy - r * 0.36, cx + r * 0.48, cy + r * 0.34, c, sw);
            d2d.draw_line(cx + r * 0.48, cy + r * 0.34, cx, cy + r * 0.76, c, sw);
        }
        "plane" => {
            d2d.draw_line(cx - r * 0.72, cy + r * 0.42, cx + r * 0.72, cy - r * 0.42, c, sw + 0.2);
            d2d.draw_line(cx - r * 0.12, cy + r * 0.08, cx - r * 0.48, cy - r * 0.56, c, sw);
            d2d.draw_line(cx + r * 0.06, cy - r * 0.02, cx + r * 0.42, cy + r * 0.60, c, sw);
        }
        "palette" => {
            d2d.stroke_ellipse(cx, cy, r * 0.74, r * 0.68, c, sw);
            d2d.fill_circle(cx - r * 0.28, cy - r * 0.20, r * 0.13, c);
            d2d.fill_circle(cx + r * 0.08, cy - r * 0.30, r * 0.13, c);
            d2d.fill_circle(cx + r * 0.32, cy - r * 0.02, r * 0.13, c);
            d2d.fill_circle(cx - r * 0.20, cy + r * 0.24, r * 0.13, c);
        }
        "moon" => {
            d2d.draw_quad_curve((cx + r * 0.16, cy - r * 0.72), (cx - r * 0.84, cy - r * 0.10), (cx + r * 0.28, cy + r * 0.68), c, sw);
            d2d.draw_quad_curve((cx + r * 0.16, cy - r * 0.72), (cx - r * 0.16, cy + r * 0.08), (cx + r * 0.28, cy + r * 0.68), c, sw);
        }
        "sun" => {
            d2d.stroke_ellipse(cx, cy, r * 0.34, r * 0.34, c, sw);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::TAU / 8.0;
                d2d.draw_line(
                    cx + a.cos() * r * 0.54,
                    cy + a.sin() * r * 0.54,
                    cx + a.cos() * r * 0.80,
                    cy + a.sin() * r * 0.80,
                    c,
                    sw,
                );
            }
        }
        "upload" => {
            d2d.draw_line(cx, cy + r * 0.42, cx, cy - r * 0.62, c, sw);
            d2d.draw_line(cx - r * 0.38, cy - r * 0.24, cx, cy - r * 0.62, c, sw);
            d2d.draw_line(cx + r * 0.38, cy - r * 0.24, cx, cy - r * 0.62, c, sw);
            d2d.draw_line(cx - r * 0.68, cy + r * 0.64, cx + r * 0.68, cy + r * 0.64, c, sw);
        }
        "send" => {
            let pts = [
                (cx - r * 0.64, cy + r * 0.56),
                (cx + r * 0.72, cy),
                (cx - r * 0.64, cy - r * 0.56),
                (cx - r * 0.34, cy),
            ];
            d2d.fill_and_stroke_polygon(&pts, Some(c), None);
        }
        "panel-left" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.74, cy - r * 0.64, r * 1.48, r * 1.28), 2.0, c, sw);
            d2d.draw_line(cx - r * 0.22, cy - r * 0.64, cx - r * 0.22, cy + r * 0.64, c, sw);
        }
        "info" => {
            d2d.stroke_ellipse(cx, cy, r * 0.74, r * 0.74, c, sw);
            d2d.fill_circle(cx, cy - r * 0.30, r * 0.11, c);
            d2d.draw_line(cx, cy - r * 0.04, cx, cy + r * 0.40, c, sw);
        }
        "exit" => {
            d2d.draw_line(cx - r * 0.62, cy - r * 0.62, cx - r * 0.16, cy - r * 0.62, c, sw);
            d2d.draw_line(cx - r * 0.62, cy - r * 0.62, cx - r * 0.62, cy + r * 0.62, c, sw);
            d2d.draw_line(cx - r * 0.62, cy + r * 0.62, cx - r * 0.16, cy + r * 0.62, c, sw);
            d2d.draw_line(cx - r * 0.16, cy, cx + r * 0.68, cy, c, sw);
            d2d.draw_line(cx + r * 0.34, cy - r * 0.32, cx + r * 0.68, cy, c, sw);
            d2d.draw_line(cx + r * 0.34, cy + r * 0.32, cx + r * 0.68, cy, c, sw);
        }
        "cat" => {
            let pts = [
                (cx - r * 0.64, cy + r * 0.16),
                (cx - r * 0.56, cy - r * 0.72),
                (cx - r * 0.16, cy - r * 0.32),
                (cx + r * 0.16, cy - r * 0.32),
                (cx + r * 0.56, cy - r * 0.72),
                (cx + r * 0.64, cy + r * 0.16),
                (cx + r * 0.42, cy + r * 0.66),
                (cx - r * 0.42, cy + r * 0.66),
            ];
            d2d.fill_and_stroke_polygon(&pts, Some(c.with_alpha(0.14)), Some((c, sw)));
            d2d.fill_circle(cx - r * 0.22, cy + r * 0.14, r * 0.11, c);
            d2d.fill_circle(cx + r * 0.22, cy + r * 0.14, r * 0.11, c);
        }
        "layout" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.76, cy - r * 0.58, r * 1.52, r * 1.16), 2.4, c, sw);
            d2d.fill_round_rect(Rect::new(cx - r * 0.34, cy - r * 0.58, r * 0.68, r * 0.34), 1.4, c);
        }
        "copy" => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.26, cy - r * 0.26, r * 0.94, r * 0.98), 1.6, c, sw);
            d2d.draw_line(cx - r * 0.58, cy + r * 0.34, cx - r * 0.58, cy - r * 0.62, c, sw);
            d2d.draw_line(cx - r * 0.58, cy - r * 0.62, cx + r * 0.34, cy - r * 0.62, c, sw);
        }
        "plus" => {
            d2d.draw_line(cx - r * 0.58, cy, cx + r * 0.58, cy, c, sw + 0.2);
            d2d.draw_line(cx, cy - r * 0.58, cx, cy + r * 0.58, c, sw + 0.2);
        }
        _ => {
            d2d.stroke_round_rect(Rect::new(cx - r * 0.58, cy - r * 0.58, r * 1.16, r * 1.16), 2.2, c, sw);
        }
    }
}
