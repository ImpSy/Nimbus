//! Between "Play" and the first picture. The same layout is used while the
//! session is being created and while waiting for video, so it doesn't jump.

use std::time::Duration;

use egui::{RichText, Sense, Ui, vec2};

use super::art;
use crate::ui::app::{App, Screen};
use crate::ui::style::{TEXT_DIM, medium, semibold};
use crate::ui::widgets::{self as w, Tone};

pub fn connecting(app: &mut App, ui: &mut Ui) {
    let Screen::Connecting(c) = &app.screen else {
        return;
    };
    let status = c.status.clone();
    let elapsed = c.started.elapsed().as_secs();
    let note = match c.wait_seconds.filter(|w| *w > 0) {
        Some(w) => format!("About {} min to wait, {elapsed} s so far", (w + 59) / 60),
        None => format!("{elapsed} s"),
    };
    if show(app, ui, &status, &note, true) {
        app.end_stream(Some("Cancelled".into()));
    }
}

/// Returns true when the user cancels. Once the session is up the controller
/// belongs to the console, so there is no button to press any more (the
/// in-stream menu has "Disconnect").
pub fn show(app: &mut App, ui: &mut Ui, status: &str, note: &str, can_cancel: bool) -> bool {
    let Some(s) = app.stream.as_ref() else {
        return false;
    };
    let target = s.target.clone();
    let focus = app.request_focus_reset;
    let mut cancel = false;
    ui.vertical_centered(|ui| {
        ui.add_space(((ui.available_height() - 400.0) / 2.0).max(8.0));
        let (rect, _) = ui.allocate_exact_size(vec2(240.0, 140.0), Sense::hover());
        art::target(app, ui, rect, &target);
        ui.add_space(24.0);
        ui.label(RichText::new(target.name()).font(semibold(34.0)));
        ui.add_space(2.0);
        ui.label(RichText::new(status).font(medium(17.0)));
        ui.label(RichText::new(note).font(medium(14.0)).color(TEXT_DIM));
        ui.add_space(12.0);
        w::progress(ui, 240.0);
        ui.add_space(22.0);
        if can_cancel {
            cancel = w::button(ui, "Cancel", Tone::Normal, 180.0, focus).clicked();
        }
    });
    ui.ctx().request_repaint_after(Duration::from_millis(250));
    cancel
}
