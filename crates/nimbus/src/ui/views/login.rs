use egui::{Align, Color32, FontId, Layout, RichText, Sense, Ui, vec2};

use super::art;
use crate::ui::app::{App, LoginState, Screen};
use crate::ui::style::{GREEN, RED, TEXT_DIM, medium, semibold, white};
use crate::ui::widgets::{self as w, Tone};

pub fn show(app: &mut App, ui: &mut Ui) {
    let mut action_login = false;
    let mut action_cancel = false;
    let mut open_url = None;
    let focus = app.request_focus_reset;
    let Screen::Login(state) = &app.screen else {
        return;
    };
    let room = ui.available_height();
    match state {
        LoginState::Code { code, qr } => {
            ui.add_space(((room - 400.0) / 2.0).max(12.0));
            w::column(ui, 780.0, |ui| {
                w::card(ui, |ui| {
                    ui.add_space(14.0);
                    ui.horizontal_top(|ui| {
                        ui.add_space(14.0);
                        let side = 236.0;
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width() - side - 24.0);
                            ui.spacing_mut().item_spacing.y = 6.0;
                            ui.label(RichText::new("Sign in").font(semibold(30.0)));
                            ui.add_space(14.0);
                            ui.label(step("On your phone or computer, go to"));
                            ui.label(
                                RichText::new("microsoft.com/link")
                                    .font(semibold(24.0))
                                    .color(GREEN),
                            );
                            ui.add_space(12.0);
                            ui.label(step("Then enter this code"));
                            ui.label(
                                RichText::new(&code.user_code)
                                    .font(FontId::monospace(40.0))
                                    .color(Color32::WHITE),
                            );
                            ui.add_space(20.0);
                            ui.horizontal_wrapped(|ui| {
                                if w::button(ui, "Open in browser", Tone::Primary, 0.0, focus)
                                    .clicked()
                                {
                                    open_url = Some(code.verification_uri_complete());
                                }
                                if w::button(ui, "Cancel", Tone::Normal, 0.0, false).clicked() {
                                    action_cancel = true;
                                }
                            });
                            ui.add_space(14.0);
                            ui.horizontal(|ui| {
                                w::spinner(ui, 16.0);
                                ui.label(
                                    RichText::new("Waiting for you to sign in…")
                                        .font(medium(14.0))
                                        .color(TEXT_DIM),
                                );
                            });
                        });
                        if let Some(qr) = qr {
                            ui.vertical(|ui| {
                                ui.add(
                                    egui::Image::new((qr.id(), vec2(side, side)))
                                        .corner_radius(14.0),
                                );
                                ui.allocate_ui_with_layout(
                                    vec2(side, 20.0),
                                    Layout::top_down(Align::Center),
                                    |ui| {
                                        ui.label(
                                            RichText::new("…or scan this with your phone")
                                                .font(medium(13.0))
                                                .color(TEXT_DIM),
                                        )
                                    },
                                );
                            });
                        }
                    });
                    ui.add_space(8.0);
                });
            });
        }
        _ => {
            ui.vertical_centered(|ui| {
                ui.add_space(((room - 340.0) / 2.0).max(12.0));
                let (rect, _) = ui.allocate_exact_size(vec2(92.0, 92.0), Sense::hover());
                art::mark(ui.painter(), rect);
                ui.add_space(12.0);
                ui.label(RichText::new("Nimbus").font(semibold(46.0)));
                ui.label(
                    RichText::new("Xbox remote play and cloud gaming")
                        .font(medium(17.0))
                        .color(TEXT_DIM),
                );
                ui.add_space(30.0);
                match state {
                    LoginState::Requesting => {
                        w::progress(ui, 220.0);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Contacting Microsoft…")
                                .font(medium(15.0))
                                .color(TEXT_DIM),
                        );
                    }
                    LoginState::Error(e) => {
                        ui.scope(|ui| {
                            ui.set_max_width(560.0);
                            ui.label(RichText::new(e).font(medium(15.0)).color(RED));
                        });
                        ui.add_space(14.0);
                        if w::button(ui, "Try again", Tone::Primary, 240.0, focus).clicked() {
                            action_login = true;
                        }
                    }
                    _ => {
                        if w::button(ui, "Sign in with Microsoft", Tone::Primary, 280.0, focus)
                            .clicked()
                        {
                            action_login = true;
                        }
                    }
                }
            });
        }
    }
    if let Some(url) = open_url {
        let _ = webbrowser::open(&url);
    }
    if action_login {
        app.begin_login();
        app.request_focus_reset = true;
    }
    if action_cancel {
        app.screen = Screen::Login(LoginState::Idle);
        app.request_focus_reset = true;
    }
}

fn step(text: &str) -> RichText {
    RichText::new(text).font(medium(15.0)).color(white(0.72))
}
