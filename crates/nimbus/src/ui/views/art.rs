//! Pictures drawn in code: the app mark, console silhouettes, game artwork
//! and the placeholder used while (or instead of) loading it.

use egui::{
    Align2, Color32, CornerRadius, Mesh, Painter, Rect, Shape, Stroke, StrokeKind, Ui, pos2, vec2,
};

use crate::ui::app::{App, Load, StreamTarget};
use crate::ui::style::{GREEN, semibold, white};

/// The "N" from the app icon.
pub fn mark(p: &Painter, rect: Rect) {
    let s = rect.width() / 1024.0;
    p.rect(
        rect,
        rect.width() * 0.22,
        Color32::from_rgb(18, 28, 22),
        Stroke::new(1.0, white(0.1)),
        StrokeKind::Inside,
    );
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * s;
    let pts = [
        at(330.0, 710.0),
        at(330.0, 314.0),
        at(694.0, 710.0),
        at(694.0, 314.0),
    ];
    let w = 120.0 * s;
    for p2 in pts {
        p.circle_filled(p2, w / 2.0, GREEN);
    }
    for seg in pts.windows(2) {
        p.line_segment([seg[0], seg[1]], Stroke::new(w, GREEN));
    }
}

/// A recognisable silhouette of the console, standing on `rect`'s bottom
/// edge. Drawn on a 120-point tall canvas and scaled to fit.
pub fn console(p: &Painter, rect: Rect, console_type: &str) {
    let s = rect.height() / 120.0;
    let floor = rect.center_bottom();
    let body =
        |w: f32, h: f32| Rect::from_min_size(floor - vec2(w * s / 2.0, h * s), vec2(w * s, h * s));
    let dark = Color32::from_rgb(42, 48, 45);
    let light = Color32::from_rgb(226, 231, 228);
    let edge = Stroke::new(1.0, white(0.16));
    let shape = |r: Rect, radius: f32, fill: Color32| {
        // Contact shadow, then the box, then light falling on its left side.
        p.add(
            egui::Shadow {
                offset: [0, 6],
                blur: 22,
                spread: 0,
                color: Color32::from_black_alpha(120),
            }
            .as_shape(r, radius * s),
        );
        p.rect(r, radius * s, fill, edge, StrokeKind::Inside);
    };
    match console_type {
        "XboxSeriesX" => {
            let r = body(66.0, 118.0);
            shape(r, 5.0, dark);
            // Disc slot and power button.
            p.line_segment(
                [
                    r.left_bottom() + vec2(12.0, -46.0) * s,
                    r.left_bottom() + vec2(12.0, -14.0) * s,
                ],
                Stroke::new(2.0 * s, Color32::from_black_alpha(170)),
            );
            p.circle_filled(r.left_top() + vec2(13.0, 13.0) * s, 4.0 * s, white(0.85));
            // Vent.
            for i in 0..4 {
                let x = 26.0 + i as f32 * 9.0;
                p.circle_filled(
                    r.left_top() + vec2(x, 7.0) * s,
                    2.0 * s,
                    GREEN.gamma_multiply(0.55),
                );
            }
        }
        "XboxSeriesS" => {
            let r = body(62.0, 108.0);
            shape(r, 5.0, light);
            p.circle_filled(
                r.center() + vec2(4.0, 10.0) * s,
                22.0 * s,
                Color32::from_rgb(24, 27, 26),
            );
            for ring in [15.0, 8.0] {
                p.circle_stroke(
                    r.center() + vec2(4.0, 10.0) * s,
                    ring * s,
                    Stroke::new(1.0, white(0.1)),
                );
            }
            p.circle_filled(
                r.left_top() + vec2(12.0, 12.0) * s,
                3.5 * s,
                Color32::from_rgb(120, 130, 125),
            );
        }
        _ => {
            // Xbox One family: a wide box.
            let white_model = console_type == "XboxOneS";
            let r = body(150.0, 52.0);
            shape(r, 4.0, if white_model { light } else { dark });
            let mid = r.center().y;
            p.rect_filled(
                Rect::from_x_y_ranges(r.left() + 1.0..=r.right() - 1.0, mid..=r.bottom() - 1.0),
                CornerRadius {
                    sw: (4.0 * s) as u8,
                    se: (4.0 * s) as u8,
                    ..CornerRadius::ZERO
                },
                Color32::from_black_alpha(if white_model { 26 } else { 80 }),
            );
            p.line_segment(
                [
                    pos2(r.left() + 14.0 * s, mid - 10.0 * s),
                    pos2(r.left() + 74.0 * s, mid - 10.0 * s),
                ],
                Stroke::new(2.0 * s, Color32::from_black_alpha(170)),
            );
            p.circle_filled(
                pos2(r.right() - 16.0 * s, mid + 13.0 * s),
                4.0 * s,
                if white_model {
                    Color32::from_rgb(90, 98, 94)
                } else {
                    white(0.85)
                },
            );
        }
    }
}

/// Stand-in for missing artwork: a colour derived from the name + initials.
fn placeholder(p: &Painter, rect: Rect, radius: f32, name: &str) {
    let hash = name
        .bytes()
        .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    let hue = (hash % 360) as f32 / 360.0;
    let shade = |t: f32| {
        let v = egui::lerp(0.05..=0.17, t);
        Color32::from(egui::ecolor::Hsva::new(hue, 0.55, v, 1.0))
    };
    // A diagonal gradient inside a rounded outline.
    let mut m = Mesh::default();
    let mut vertex = |p: egui::Pos2| {
        let q = (p - rect.min) / rect.size();
        m.colored_vertex(p, shade(1.0 - (q.x + q.y) / 2.0));
    };
    vertex(rect.center());
    let core = rect.shrink(radius);
    const STEPS: u32 = 8;
    for (corner, from) in [
        (core.right_bottom(), 0.0),
        (core.left_bottom(), 0.25),
        (core.left_top(), 0.5),
        (core.right_top(), 0.75),
    ] {
        for i in 0..=STEPS {
            let a = std::f32::consts::TAU * (from + 0.25 * i as f32 / STEPS as f32);
            vertex(corner + vec2(a.cos(), a.sin()) * radius);
        }
    }
    let n = 4 * (STEPS + 1);
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(Shape::mesh(m));
    p.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, white(0.08)),
        StrokeKind::Middle,
    );
    let initials: String = name
        .split(|c: char| !c.is_alphanumeric())
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect();
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        initials,
        semibold(rect.width() * 0.26),
        white(0.7),
    );
}

pub fn game(ui: &Ui, rect: Rect, radius: f32, name: &str, texture: Option<egui::TextureId>) {
    match texture {
        Some(id) => egui::Image::new((id, rect.size()))
            .corner_radius(radius)
            .paint_at(ui, rect),
        None => placeholder(ui.painter(), rect, radius, name),
    }
}

/// Picture of whatever is being streamed, centred in `rect`.
pub fn target(app: &mut App, ui: &Ui, rect: Rect, target: &StreamTarget) {
    match target {
        StreamTarget::Home { server_id, .. } => {
            let kind = console_type(app, server_id).unwrap_or_default().to_owned();
            console(ui.painter(), rect, &kind);
        }
        StreamTarget::Cloud { title_id, name } => {
            let url = match &app.cloud {
                Load::Loaded(lib) => lib
                    .games
                    .iter()
                    .find(|g| &g.title_id == title_id)
                    .and_then(|g| g.image.clone()),
                _ => None,
            };
            let texture = url.and_then(|u| app.images.get(&u));
            let side = rect.height();
            game(
                ui,
                Rect::from_center_size(rect.center(), vec2(side, side)),
                20.0,
                name,
                texture,
            );
        }
    }
}

fn console_type<'a>(app: &'a App, server_id: &str) -> Option<&'a str> {
    match &app.consoles {
        Load::Loaded(list) => list
            .iter()
            .find(|c| c.server_id == server_id)
            .map(|c| c.console_type.as_str()),
        _ => None,
    }
}
