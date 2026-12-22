//! Everything drawn over the video: menu, console dialogs, statistics, hints.

use std::time::Duration;

use egui::emath::easing;
use egui::{Align, Align2, Color32, Layout, Rect, Sense, Ui, UiBuilder, pos2, vec2};

use super::{SHARPENING, launch, set_sharpening, sharpening};
use crate::render::glass;
use crate::shared::MainMsg;
use crate::ui::app::{ActiveStream, App, Load, StreamTarget};
use crate::ui::style::{AMBER, GREEN, RED, TEXT_DIM, medium, semibold, white};
use crate::ui::widgets::{self as w, Glyph, Tone, Trail};

/// Distance between overlays and the edge of the screen.
const INSET: f32 = 20.0;
const HINT_TIME: f32 = 5.0;

enum Action {
    Resume,
    XboxButton,
    Stats,
    Fullscreen,
    RefreshPicture,
    Sharpening(u32),
    Disconnect,
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let Some(s) = app.stream.as_ref() else { return };
    let ctx = ui.ctx().clone();
    let screen = ctx.content_rect();
    let (menu_open, has_dialog) = (s.menu_open, s.dialog.is_some());

    match s.first_frame {
        None => {
            let status = if s.ready {
                "Waiting for video…"
            } else {
                "Connecting…"
            };
            w::backdrop(ui);
            launch::show(app, ui, status, "", false);
        }
        Some(t) if !menu_open && !has_dialog => {
            let age = t.elapsed().as_secs_f32();
            if age < HINT_TIME {
                hint(app, ui, screen, age);
            }
        }
        _ => {}
    }

    if app.show_stats {
        stats(app, ui, screen);
        ctx.request_repaint_after(Duration::from_millis(500));
    }

    let action = menu(app, ui, screen, menu_open && !has_dialog);
    if has_dialog && let Some(i) = dialog(app, ui, screen) {
        app.answer_dialog(i);
    }

    match action {
        Some(Action::Resume) => app.toggle_menu(),
        Some(Action::XboxButton) => {
            app.toggle_menu();
            let _ = app.main_tx.send(MainMsg::PressNexus);
        }
        Some(Action::Stats) => app.show_stats = !app.show_stats,
        Some(Action::Fullscreen) => {
            let _ = app.main_tx.send(MainMsg::ToggleFullscreen);
        }
        Some(Action::RefreshPicture) => {
            if let Some(sess) = app.stream.as_ref().and_then(|s| s.session.as_ref()) {
                sess.handle.send(xcloud::stream::Command::RequestKeyframe);
            }
        }
        Some(Action::Sharpening(percent)) => set_sharpening(app, percent),
        Some(Action::Disconnect) => app.end_stream(Some("Disconnected".into())),
        None => {}
    }
}

/// How to open the menu, for the first few seconds.
fn hint(app: &App, ui: &Ui, screen: Rect, age: f32) {
    let pad: [w::Hint; 1] = [(&[Glyph::Key("View"), Glyph::Key("Menu")], "Open the menu")];
    let keys: [w::Hint; 3] = [
        (&[Glyph::Key("Esc")], "Menu"),
        (&[Glyph::Key("F1")], "Statistics"),
        (&[Glyph::Key("F11")], "Fullscreen"),
    ];
    let hints: &[w::Hint] = if app.gamepads.is_empty() { &keys } else { &pad };
    let shown = easing::cubic_out((age / 0.3).min(1.0));
    let mut p = ui.painter().clone();
    p.set_opacity(shown.min((HINT_TIME - age) / 0.4));
    let size = vec2(w::hints_width(&p, hints) + 36.0, 44.0);
    let at = pos2(screen.center().x, screen.bottom() - 20.0 - 16.0 * shown);
    let rect = Align2::CENTER_BOTTOM.anchor_size(at, size);
    w::plate(&p, rect, 22.0);
    w::hints(&p, rect.left_center() + vec2(18.0, 0.0), hints);
    if shown < 1.0 || age > HINT_TIME - 0.4 {
        ui.ctx().request_repaint();
    } else {
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f32(HINT_TIME - 0.4 - age));
    }
}

// ------------------------------------------------------------------- menu

/// What is playing, under the console's name.
fn subtitle(app: &App, s: &ActiveStream) -> String {
    if let Some(title) = &s.title_info {
        return title.clone();
    }
    if let (StreamTarget::Home { server_id, .. }, Load::Loaded(list)) = (&s.target, &app.consoles)
        && let Some(c) = list.iter().find(|c| &c.server_id == server_id)
    {
        return c.pretty_type().to_owned();
    }
    match s.target {
        StreamTarget::Home { .. } => "Remote play".to_owned(),
        StreamTarget::Cloud { .. } => "Cloud gaming".to_owned(),
    }
}

fn latency_color(ms: f32) -> Color32 {
    match ms {
        ms if ms < 50.0 => GREEN,
        ms if ms < 100.0 => AMBER,
        _ => RED,
    }
}

/// Side panel, sliding in from the left. The rest of the picture stays
/// untouched so the effect of the settings is visible while changing them.
fn menu(app: &App, ui: &mut Ui, screen: Rect, open: bool) -> Option<Action> {
    let s = app.stream.as_ref()?;
    // Per stream, so a menu left open by the last one doesn't animate away.
    let id = egui::Id::unique(("menu", s.id));
    let t = ui.ctx().animate_bool_with_time(id, open, 0.2);
    if t == 0.0 {
        return None;
    }
    let shown = easing::cubic_out(t);
    let panel = Rect::from_min_size(
        screen.min + vec2(INSET - 56.0 * (1.0 - shown), INSET),
        vec2(
            400.0_f32.min(screen.width() - 2.0 * INSET),
            screen.height() - 2.0 * INSET,
        ),
    );
    ui.painter().add(glass::panel(panel, 28.0, shown));

    let mut action = None;
    // A fixed id: focus must survive whatever else comes and goes on screen.
    let inner = panel.shrink(22.0);
    let builder = UiBuilder::new()
        .scope_id(id.with("panel"))
        .max_rect(inner)
        .layout(Layout::top_down(Align::Min));
    ui.scope_builder(builder, |ui| {
        if !open {
            // On its way out: no longer takes input.
            ui.disable();
        }
        ui.set_opacity(shown);
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        let focus = open && app.request_focus_reset;

        // Name, what's playing, latency.
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::hover());
        let p = ui.painter();
        let mut room = head.width();
        if s.latency_ms > 0.0 {
            let color = latency_color(s.latency_ms);
            let text = format!("{:.0} ms", s.latency_ms);
            let pill = Rect::from_min_size(
                pos2(
                    head.right() - w::text_width(p, &text, semibold(13.0)) - 36.0,
                    head.top() + 4.0,
                ),
                vec2(w::text_width(p, &text, semibold(13.0)) + 36.0, 28.0),
            );
            p.rect_filled(pill, 14.0, color.gamma_multiply(0.18));
            p.circle_filled(pill.left_center() + vec2(14.0, 0.0), 4.0, color);
            p.text(
                pill.left_center() + vec2(24.0, 0.0),
                Align2::LEFT_CENTER,
                text,
                semibold(13.0),
                color,
            );
            room -= pill.width() + 12.0;
        }
        let name = w::line(p, s.target.name(), semibold(25.0), Color32::WHITE, room);
        let r = w::put(p, head.min, Align2::LEFT_TOP, name);
        let mut sub = subtitle(app, s);
        if s.decode.height > 0 {
            sub += &format!("  ·  {}p, {:.0} fps", s.decode.height, s.fps);
        }
        let sub = w::line(p, &sub, medium(14.0), white(0.62), head.width());
        w::put(p, r.left_bottom() + vec2(0.0, 3.0), Align2::LEFT_TOP, sub);
        ui.add_space(6.0);

        // Pinned to the bottom: leaving, and what the buttons do.
        const FOOTER: f32 = 54.0 + 14.0 + 22.0;
        let mut middle = ui.available_rect_before_wrap();
        middle.max.y -= FOOTER + 4.0;
        // The scroll area keeps a margin for focus rings; line its content
        // up with the rest.
        let middle = middle.expand2(vec2(6.0, 0.0));
        let builder = UiBuilder::new().max_rect(middle);
        ui.scope_builder(builder, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    let mut row = |ui: &mut Ui, title, trail, focus, a| {
                        if w::row(ui, title, trail, false, focus).clicked() {
                            action = Some(a);
                        }
                    };
                    let pad = !app.gamepads.is_empty();
                    row(
                        ui,
                        "Resume",
                        Trail::Text(if pad { "" } else { "Esc" }),
                        focus,
                        Action::Resume,
                    );
                    row(
                        ui,
                        "Xbox button",
                        Trail::Text("Opens the guide"),
                        false,
                        Action::XboxButton,
                    );
                    row(
                        ui,
                        "Statistics",
                        Trail::Switch(app.show_stats),
                        false,
                        Action::Stats,
                    );
                    row(
                        ui,
                        "Toggle fullscreen",
                        Trail::Text(if pad { "" } else { "F11" }),
                        false,
                        Action::Fullscreen,
                    );
                    row(
                        ui,
                        "Refresh the picture",
                        Trail::Text("If it looks broken"),
                        false,
                        Action::RefreshPicture,
                    );
                    ui.add_space(8.0);
                    let mut sharp = sharpening(app);
                    if w::choice_below(ui, "Sharpening", &mut sharp, &SHARPENING) {
                        action = Some(Action::Sharpening(sharp));
                    }
                });
        });

        let foot = Rect::from_min_max(pos2(inner.left(), inner.bottom() - FOOTER), inner.max);
        ui.scope_builder(UiBuilder::new().max_rect(foot), |ui| {
            let trail = Trail::Text("Ends the stream");
            if w::row(ui, "Disconnect", trail, true, false).clicked() {
                action = Some(Action::Disconnect);
            }
        });
        let pad: [w::Hint; 2] = [(&[Glyph::A], "Select"), (&[Glyph::B], "Back to the game")];
        let keys: [w::Hint; 2] = [
            (&[Glyph::Key("Enter")], "Select"),
            (&[Glyph::Key("Esc")], "Back to the game"),
        ];
        let hints: &[w::Hint] = if app.gamepads.is_empty() { &keys } else { &pad };
        w::hints(ui.painter(), foot.left_bottom() + vec2(0.0, -11.0), hints);
    });
    action.filter(|_| open)
}

// ----------------------------------------------------------------- dialog

/// A message box sent by the console. Returns the chosen button.
fn dialog(app: &App, ui: &mut Ui, screen: Rect) -> Option<usize> {
    let d = app.stream.as_ref()?.dialog.as_ref()?;
    let width = 520.0_f32.min(screen.width() - 2.0 * INSET);
    let inner = width - 60.0;
    let p = ui.painter();
    let title = p.layout(d.title.clone(), semibold(24.0), Color32::WHITE, inner);
    let text = p.layout(d.text.clone(), medium(16.0), white(0.82), inner);
    let height = 30.0 + title.size().y + 10.0 + text.size().y + 26.0 + 46.0 + 30.0;
    let rect = Rect::from_center_size(screen.center(), vec2(width, height));
    p.rect_filled(screen, 0.0, Color32::from_black_alpha(110));
    p.add(glass::panel(rect, 28.0, 1.0));
    let at = rect.min + vec2(30.0, 30.0);
    let r = w::put(p, at, Align2::LEFT_TOP, title);
    w::put(p, r.left_bottom() + vec2(0.0, 10.0), Align2::LEFT_TOP, text);

    let mut answer = None;
    let buttons = Rect::from_min_max(
        pos2(at.x, rect.bottom() - 30.0 - 46.0),
        pos2(rect.right() - 30.0, rect.bottom() - 30.0),
    );
    ui.scope_builder(
        UiBuilder::new()
            .scope_id(egui::Id::unique(("dialog", &d.transaction_id)))
            .max_rect(buttons)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            for (i, b) in d.buttons.iter().enumerate() {
                let tone = if i == 0 { Tone::Primary } else { Tone::Normal };
                let focus = i == 0 && app.request_focus_reset;
                if w::button(ui, b, tone, 120.0, focus).clicked() {
                    answer = Some(i);
                }
            }
        },
    );
    answer
}

// ------------------------------------------------------------- statistics

fn stats(app: &App, ui: &mut Ui, screen: Rect) {
    let Some(s) = app.stream.as_ref() else { return };
    let (d, n) = (&s.decode, &s.net);
    let ms = |v: f32| format!("{v:.1} ms");
    let headline = [
        (
            format!("{:.0} ms", s.latency_ms),
            "Latency",
            latency_color(s.latency_ms),
        ),
        (format!("{:.0} fps", s.fps), "Frame rate", Color32::WHITE),
        (
            format!("{:.1} Mb/s", n.video_kbps / 1000.0),
            "Bitrate",
            Color32::WHITE,
        ),
    ];
    let mut video = format!("{}×{}", d.width, d.height);
    if let Some((w, h)) = s.server_video_size
        && (w, h) != (d.width, d.height)
    {
        video += &format!(" (console sends {w}×{h})");
    }
    let decoder = if d.backend.is_empty() {
        "…"
    } else {
        d.backend
    };
    let rows = [
        ("Network + queue", ms(s.queue_ms)),
        ("Decode", ms(d.decode_ms_avg)),
        ("Render", ms(s.render_ms)),
        ("Round trip", n.rtt_ms.map(ms).unwrap_or_else(|| "–".into())),
        ("Jitter", ms(n.jitter_ms)),
        (
            "Packet loss",
            format!(
                "{:.2}%  ({} NACK, {} PLI)",
                n.loss_percent, n.nacks_total, n.plis_total
            ),
        ),
        (
            "Frames",
            format!(
                "{} decoded, {} skipped, {} hidden",
                d.decoded_frames, d.skipped_frames, d.dropped_for_keyframe
            ),
        ),
        ("Audio", format!("{:.0} kb/s", n.audio_kbps)),
        ("Video", video),
        ("Decoder", decoder.to_string()),
        ("GPU", app.renderer_info.clone()),
    ];

    const LINE: f32 = 20.0;
    let size = vec2(340.0, 78.0 + rows.len() as f32 * LINE + 14.0);
    let rect = Rect::from_min_size(
        pos2(screen.right() - INSET - size.x, screen.top() + INSET),
        size,
    );
    let p = ui.painter();
    w::plate(p, rect, 20.0);
    let column = (rect.width() - 36.0) / 3.0;
    for (i, (value, label, color)) in headline.into_iter().enumerate() {
        let x = rect.left() + 18.0 + i as f32 * column;
        p.text(
            pos2(x, rect.top() + 14.0),
            Align2::LEFT_TOP,
            value,
            semibold(18.0),
            color,
        );
        p.text(
            pos2(x, rect.top() + 39.0),
            Align2::LEFT_TOP,
            label,
            medium(12.0),
            TEXT_DIM,
        );
    }
    p.hline(
        rect.left() + 18.0..=rect.right() - 18.0,
        rect.top() + 65.0,
        egui::Stroke::new(1.0, white(0.1)),
    );
    for (i, (label, value)) in rows.into_iter().enumerate() {
        let y = rect.top() + 78.0 + (i as f32 + 0.5) * LINE;
        let used = p
            .text(
                pos2(rect.left() + 18.0, y),
                Align2::LEFT_CENTER,
                label,
                medium(12.5),
                TEXT_DIM,
            )
            .right();
        let right = rect.right() - 18.0;
        let value = w::line(p, &value, medium(12.5), white(0.92), right - used - 12.0);
        w::put(p, pos2(right, y), Align2::RIGHT_CENTER, value);
    }
}
