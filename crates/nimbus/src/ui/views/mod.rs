//! All screens. Designed to be fully usable with a controller (big targets,
//! visible focus, no combo boxes / sliders).

mod art;
mod home;
mod launch;
mod login;
mod settings;
mod stream;

use std::time::Duration;

use egui::{Align2, Color32, Rect, Stroke, StrokeKind, Ui, pos2, vec2};

use super::app::{App, Screen};
use super::style::{SURFACE_HOT, medium, white};
use super::widgets as w;

/// Sharpening steps offered in the settings and in the in-stream menu.
const SHARPENING: [(u32, &str); 5] = [
    (0, "Off"),
    (20, "Low"),
    (35, "Medium"),
    (60, "High"),
    (90, "Max"),
];

/// How long a message stays up.
pub const TOAST_TIME: Duration = Duration::from_secs(6);

pub fn draw(app: &mut App, ui: &mut Ui) {
    let resetting = app.request_focus_reset;
    if resetting && app.focus_reset_frames == 0 {
        // Drop focus from the previous screen (once); this screen's first
        // widget claims it below.
        ui.ctx().memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
    }
    for dir in app.pending_focus_moves.drain(..) {
        ui.ctx().memory_mut(|m| {
            if m.focused().is_none() {
                m.move_focus(egui::FocusDirection::Next);
            } else {
                m.move_focus(dir);
            }
        });
    }
    w::track_focus(ui.ctx());
    if !matches!(app.screen, Screen::Streaming) {
        w::backdrop(ui);
    }
    match &app.screen {
        Screen::Startup => {
            ui.centered_and_justified(|ui| w::spinner(ui, 36.0));
        }
        Screen::Login(_) => login::show(app, ui),
        Screen::Home => home::show(app, ui),
        Screen::Connecting(_) => launch::connecting(app, ui),
        Screen::Streaming => stream::show(app, ui),
    }
    toast(app, ui);
    // Keep offering focus until a widget actually took it (lists may still
    // be loading on the first frames after a screen change), for a while.
    // A reset asked for during this frame (Disconnect) starts with the next:
    // what has focus now is still the old screen's button.
    if resetting {
        app.focus_reset_frames += 1;
        if ui.ctx().memory(|m| m.focused().is_some()) || app.focus_reset_frames > 600 {
            app.request_focus_reset = false;
        }
    }
    if !app.request_focus_reset {
        app.focus_reset_frames = 0;
    }
}

/// Set the sharpening strength from a percentage and remember it.
fn set_sharpening(app: &mut App, percent: u32) {
    app.settings.sharpness = percent as f32 / 100.0;
    app.save_settings();
}

fn sharpening(app: &App) -> u32 {
    (app.settings.sharpness * 100.0).round() as u32
}

fn toast(app: &App, ui: &mut Ui) {
    let Some((msg, since)) = &app.toast else {
        return;
    };
    let age = since.elapsed();
    let left = TOAST_TIME.saturating_sub(age).as_secs_f32();
    let shown = egui::emath::easing::cubic_out((age.as_secs_f32() / 0.2).min(1.0));
    let opacity = shown.min((left / 0.3).min(1.0));

    let screen = ui.ctx().content_rect();
    let mut p = ui.ctx().layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("toast"),
    ));
    p.set_opacity(opacity);
    let text = p.layout(
        msg.clone(),
        medium(15.0),
        Color32::WHITE,
        (screen.width() - 120.0).min(560.0),
    );
    let top = pos2(screen.center().x, screen.top() + 60.0 + 16.0 * shown);
    let rect: Rect = Align2::CENTER_TOP.anchor_size(top, text.size() + vec2(44.0, 26.0));
    p.add(
        egui::Shadow {
            offset: [0, 8],
            blur: 28,
            spread: 0,
            color: Color32::from_black_alpha(130),
        }
        .as_shape(rect, 22.0),
    );
    p.rect(
        rect,
        22.0,
        SURFACE_HOT,
        Stroke::new(1.0, white(0.12)),
        StrokeKind::Inside,
    );
    w::put(&p, rect.center(), Align2::CENTER_CENTER, text);

    // Animate the ends, sleep in between.
    let ctx = ui.ctx();
    if shown < 1.0 || left < 0.3 {
        ctx.request_repaint();
    } else {
        ctx.request_repaint_after(Duration::from_secs_f32(left - 0.3));
    }
}
