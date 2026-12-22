use egui::{RichText, Ui};
use xcloud::device_info::Resolution;
use xcloud::stream::CodecPreference;

use super::{SHARPENING, set_sharpening, sharpening};
use crate::settings::PresentPref;
use crate::ui::app::{App, Load};
use crate::ui::style::{TEXT_DIM, medium, semibold};
use crate::ui::widgets::{self as w, Tone};

const ON_OFF: [(bool, &str); 2] = [(true, "On"), (false, "Off")];

fn group(ui: &mut Ui, title: &str, note: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).font(semibold(20.0)));
        ui.label(RichText::new(note).font(medium(13.0)).color(TEXT_DIM));
    });
    w::card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 14.0;
        add(ui);
    });
    ui.add_space(16.0);
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let mut changed = false;
    let mut region_changed = false;
    let mut sign_out = false;
    let mut sharp = sharpening(app);
    let mut sharp_changed = false;
    let focus = app.request_focus_reset;
    let regions: Vec<String> = match &app.cloud {
        Load::Loaded(lib) if lib.regions.len() > 1 => lib.regions.clone(),
        _ => Vec::new(),
    };
    let page = |ui: &mut Ui| {
        let s = &mut app.settings;
        group(ui, "Quality", "Applies to the next stream", |ui| {
            let resolutions = Resolution::ALL.map(|r| (r, r.label()));
            changed |= w::choice_line(ui, "Resolution", "", &mut s.resolution, &resolutions, focus);
            let codecs = CodecPreference::ALL.map(|c| (c, c.label()));
            changed |= w::choice_line(ui, "H.264 profile", "", &mut s.codec, &codecs, false);
            changed |= w::choice_line(
                ui,
                "Max bitrate, in Mb/s",
                "Lower it if a slow connection breaks up the picture.",
                &mut s.max_bitrate_mbps,
                &[
                    (0, "Unlimited"),
                    (40, "40"),
                    (25, "25"),
                    (15, "15"),
                    (8, "8"),
                ],
                false,
            );
            if !regions.is_empty() {
                let mut options: Vec<(Option<&str>, &str)> = vec![(None, "Automatic")];
                options.extend(regions.iter().map(|r| (Some(r.as_str()), r.as_str())));
                let mut current = s.xcloud_region.as_deref();
                if w::choice_line(ui, "Cloud region", "", &mut current, &options, false) {
                    s.xcloud_region = current.map(str::to_owned);
                    changed = true;
                    region_changed = true;
                }
            }
        });
        group(ui, "Picture", "Applies right away", |ui| {
            sharp_changed = w::choice_line(
                ui,
                "Sharpening",
                "Also in the menu while you play.",
                &mut sharp,
                &SHARPENING,
                false,
            );
            let presents = PresentPref::ALL.map(|p| (p, p.label()));
            changed |= w::choice_line(
                ui,
                "Presentation",
                s.present.note(),
                &mut s.present,
                &presents,
                false,
            );
            changed |= w::choice_line(
                ui,
                "Fullscreen while playing",
                "",
                &mut s.fullscreen_on_stream,
                &ON_OFF,
                false,
            );
            changed |= w::choice_line(
                ui,
                "Statistics overlay",
                "",
                &mut s.show_stats,
                &ON_OFF,
                false,
            );
        });
        group(ui, "Controls and sound", "", |ui| {
            let mut deadzone = (s.deadzone * 100.0).round() as u32;
            if w::choice_line(
                ui,
                "Stick deadzone",
                "Raise it if the camera drifts on its own.",
                &mut deadzone,
                &[(0, "0%"), (5, "5%"), (8, "8%"), (12, "12%"), (18, "18%")],
                false,
            ) {
                s.deadzone = deadzone as f32 / 100.0;
                changed = true;
            }
            changed |= w::choice_line(
                ui,
                "Audio buffer",
                "Raise it if the sound crackles. Applies to the next stream.",
                &mut s.audio_buffer_ms,
                &[(20, "20 ms"), (40, "40 ms"), (60, "60 ms"), (100, "100 ms")],
                false,
            );
        });
        group(ui, "Account", "", |ui| {
            ui.horizontal(|ui| {
                let who = match (&app.mock, &app.gamertag) {
                    (Some(_), _) => "Mock mode, no account".to_owned(),
                    (None, Some(tag)) if !tag.is_empty() => format!("Signed in as {tag}"),
                    _ => "Signed in".to_owned(),
                };
                ui.label(RichText::new(who).font(semibold(16.0)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.mock.is_none() {
                        sign_out = w::button(ui, "Sign out", Tone::Danger, 0.0, false).clicked();
                    }
                });
            });
        });
        ui.label(
            RichText::new(format!(
                "Nimbus {} · {}",
                env!("CARGO_PKG_VERSION"),
                app.renderer_info
            ))
            .font(medium(13.0))
            .color(TEXT_DIM),
        );
        ui.add_space(24.0);
    };
    let area = egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| w::column(ui, 900.0, page));
    super::home::fade_bottom(ui, area.inner_rect);
    if sharp_changed {
        set_sharpening(app, sharp);
    }
    if changed {
        app.show_stats = app.settings.show_stats;
        app.save_settings();
    }
    if region_changed {
        app.cloud = Load::NotLoaded;
        app.refresh_cloud();
    }
    if sign_out {
        app.sign_out();
    }
}
