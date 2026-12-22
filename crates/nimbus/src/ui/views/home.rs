//! Home: tab bar, consoles and the cloud library.

use egui::{
    Align, Align2, Color32, Frame, Layout, Margin, Rect, RichText, Role, Sense, Stroke, Ui,
    WidgetInfo, pos2, vec2,
};

use super::{art, settings};
use crate::ui::app::{App, CloudGame, Load, StreamTarget, Tab};
use crate::ui::style::{
    AMBER, BG, GREEN, ON_GREEN, RED, SURFACE, TEXT_DIM, medium, semibold, white,
};
use crate::ui::widgets::{self as w, Glyph, Tone};

/// Side margin of the page. Also leaves room for focus rings.
const MARGIN: i8 = 36;
/// What scroll areas set aside for focus rings (see `style`).
const RING: i8 = 6;
const GAP: f32 = 20.0;

pub fn show(app: &mut App, ui: &mut Ui) {
    egui::Panel::top("top")
        .frame(Frame::new().inner_margin(Margin::symmetric(MARGIN, 18)))
        .show_separator_line(false)
        .show(ui, |ui| top_bar(app, ui));
    egui::Panel::bottom("hints")
        .frame(Frame::new().inner_margin(Margin::symmetric(MARGIN, 14)))
        .show_separator_line(false)
        .show(ui, |ui| {
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
            let pad: [w::Hint; 5] = [
                (&[Glyph::A], "Select"),
                (&[Glyph::B], "Back"),
                (&[Glyph::Y], "Refresh"),
                (&[Glyph::Key("LB"), Glyph::Key("RB")], "Switch tabs"),
                (
                    &[Glyph::Key("View"), Glyph::Key("Menu")],
                    "Menu while playing",
                ),
            ];
            let keys: [w::Hint; 3] = [
                (&[Glyph::Key("Arrows")], "Move"),
                (&[Glyph::Key("Enter")], "Select"),
                (&[Glyph::Key("Esc")], "Menu while playing"),
            ];
            let hints: &[w::Hint] = if app.gamepads.is_empty() { &keys } else { &pad };
            w::hints(ui.painter(), rect.left_center(), hints);
        });
    egui::CentralPanel::default()
        .frame(Frame::new().inner_margin(Margin {
            // Scroll areas add their own margin.
            left: MARGIN - RING,
            right: MARGIN - RING,
            top: 10,
            bottom: 0,
        }))
        .show(ui, |ui| match app.tab {
            Tab::Consoles => consoles(app, ui),
            Tab::Cloud => cloud(app, ui),
            Tab::Settings => settings::show(app, ui),
        });
}

/// Fade scrolled content out at the bottom edge instead of cutting it off.
pub fn fade_bottom(ui: &Ui, rect: Rect) {
    let edge = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 26.0), rect.max);
    let mut m = egui::Mesh::default();
    for (at, color) in [
        (edge.left_top(), Color32::TRANSPARENT),
        (edge.right_top(), Color32::TRANSPARENT),
        (edge.right_bottom(), BG),
        (edge.left_bottom(), BG),
    ] {
        m.colored_vertex(at, color);
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(m));
}

fn top_bar(app: &mut App, ui: &mut Ui) {
    let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
    let p = ui.painter();
    let logo = Rect::from_min_size(bar.left_center() - vec2(0.0, 17.0), vec2(34.0, 34.0));
    art::mark(p, logo);
    let left = p
        .text(
            logo.right_center() + vec2(12.0, 0.0),
            Align2::LEFT_CENTER,
            "Nimbus",
            semibold(20.0),
            Color32::WHITE,
        )
        .right();

    // Tabs, centred when there is room.
    let font = semibold(15.0);
    let widths = Tab::ALL.map(|t| w::text_width(p, t.label(), font.clone()) + 40.0);
    let total = widths.iter().sum::<f32>() + 4.0 * 4.0;
    let x = (bar.center().x - total / 2.0).max(left + 24.0);
    let track = Rect::from_min_size(pos2(x, bar.top() + 2.0), vec2(total, 44.0));
    p.rect_filled(track, 22.0, white(0.06));
    let mut at = track.left() + 4.0;
    for (tab, width) in Tab::ALL.into_iter().zip(widths) {
        let rect = Rect::from_min_size(pos2(at, track.top() + 4.0), vec2(width, 36.0));
        at = rect.right() + 4.0;
        let id = ui.scope_id().with(tab.label());
        let resp = ui.interact(rect, id, Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, app.tab == tab, tab.label()));
        let on = ui
            .ctx()
            .animate_bool_with_time(id.with("on"), app.tab == tab, 0.15);
        let t = w::heat(ui, &resp);
        let p = ui.painter();
        p.rect_filled(rect, 18.0, white(0.14 * on.max(0.6 * t)));
        w::focus_ring(p, &resp, rect, 18.0);
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            tab.label(),
            font.clone(),
            TEXT_DIM.lerp_to_gamma(Color32::WHITE, on.max(t)),
        );
        if resp.clicked() {
            app.tab = tab;
        }
    }

    // Who is signed in, and what they hold.
    let p = ui.painter();
    let mut right = bar.right();
    let limit = track.right() + 24.0;
    if let Some(tag) = app.gamertag.as_deref().filter(|t| !t.is_empty()) {
        let g = w::line(p, tag, semibold(15.0), Color32::WHITE, right - limit - 44.0);
        if right - g.size().x - 44.0 > limit {
            let r = w::put(p, pos2(right, bar.center().y), Align2::RIGHT_CENTER, g);
            let c = pos2(r.left() - 24.0, bar.center().y);
            p.circle_filled(c, 15.0, GREEN);
            let initial = tag.chars().find(|c| c.is_alphanumeric()).unwrap_or('?');
            p.text(
                c,
                Align2::CENTER_CENTER,
                initial.to_uppercase(),
                semibold(14.0),
                ON_GREEN,
            );
            right = c.x - 15.0 - 22.0;
        }
    }
    let pads = match app.gamepads.len() {
        0 => "No controller".to_owned(),
        1 => "Controller connected".to_owned(),
        n => format!("{n} controllers"),
    };
    let width = w::text_width(p, &pads, medium(14.0)) + 16.0;
    if right - width > limit {
        let r = p.text(
            pos2(right, bar.center().y),
            Align2::RIGHT_CENTER,
            pads,
            medium(14.0),
            TEXT_DIM,
        );
        let dot = pos2(r.left() - 11.0, bar.center().y);
        let on = !app.gamepads.is_empty();
        p.circle_filled(dot, 3.5, if on { GREEN } else { white(0.3) });
        if on {
            let names: Vec<_> = app.gamepads.iter().map(|(_, n)| n.as_str()).collect();
            ui.interact(r, ui.scope_id().with("pads"), Sense::hover())
                .on_hover_text(names.join("\n"));
        }
    }
}

/// Page title with room for controls on the right.
fn page_title(ui: &mut Ui, title: &str, note: &str, controls: impl FnOnce(&mut Ui)) {
    Frame::new()
        .inner_margin(Margin::symmetric(RING, 0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(title).font(semibold(30.0)));
                    ui.label(RichText::new(note).font(medium(14.0)).color(TEXT_DIM));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), controls);
            });
        });
    ui.add_space(6.0);
}

/// A message in the middle of an otherwise empty page.
fn empty(ui: &mut Ui, title: &str, text: &str, color: Color32) {
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.28).max(20.0));
        ui.label(RichText::new(title).font(semibold(22.0)).color(color));
        ui.set_max_width(560.0);
        ui.label(RichText::new(text).font(medium(15.0)).color(TEXT_DIM));
    });
}

/// How many columns of at least `min` points fit, and how wide they get.
fn columns(width: f32, min: f32, max: f32) -> (usize, f32) {
    let n = (((width + GAP) / (min + GAP)).floor() as usize).max(1);
    (n, ((width - GAP * (n - 1) as f32) / n as f32).min(max))
}

// --------------------------------------------------------------- consoles

fn consoles(app: &mut App, ui: &mut Ui) {
    let nothing = !matches!(&app.consoles, Load::Loaded(l) if !l.is_empty());
    let focus = app.request_focus_reset && nothing && !app.consoles.is_loading();
    page_title(ui, "Remote play", "Play your own Xbox from here.", |ui| {
        if w::button(ui, "Refresh", Tone::Normal, 0.0, focus).clicked() {
            app.refresh_consoles();
        }
    });
    let list = match &app.consoles {
        Load::NotLoaded | Load::Loading => {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() * 0.28).max(20.0));
                w::progress(ui, 220.0);
                ui.add_space(8.0);
                ui.label(RichText::new("Looking for your consoles…").color(TEXT_DIM));
            });
            return;
        }
        Load::Failed(e) => return empty(ui, "Couldn't list your consoles", e, RED),
        Load::Loaded(list) if list.is_empty() => {
            return empty(
                ui,
                "No console found for this account",
                "On your Xbox, open Settings › Devices & connections › Remote features and turn on remote features.",
                Color32::WHITE,
            );
        }
        Load::Loaded(list) => list,
    };
    let mut start = None;
    let mut first = app.request_focus_reset;
    let area = egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let (cols, _) = columns(ui.available_width(), 330.0, 460.0);
            // Few consoles: bigger cards rather than empty columns.
            let cols = cols.min(list.len());
            let width = ((ui.available_width() + GAP) / cols as f32 - GAP).min(460.0);
            // Always show a whole card, even in a small window.
            let height = (ui.available_height() - 2.0 * GAP).clamp(180.0, 262.0);
            let size = vec2(width, height);
            egui::Grid::new("consoles")
                .spacing(vec2(GAP, GAP))
                .show(ui, |ui| {
                    for (i, c) in list.iter().enumerate() {
                        if console_card(ui, c, size, std::mem::take(&mut first)) {
                            start = Some(StreamTarget::Home {
                                server_id: c.server_id.clone(),
                                name: c.device_name.clone(),
                            });
                        }
                        if i % cols == cols - 1 {
                            ui.end_row();
                        }
                    }
                });
            ui.add_space(24.0);
        });
    fade_bottom(ui, area.inner_rect);
    if let Some(t) = start {
        app.start_stream(t);
    }
}

fn console_card(ui: &mut Ui, c: &xcloud::api::Console, size: egui::Vec2, focus: bool) -> bool {
    let (rect, resp, t) = w::tile(ui, size, 22.0, &c.device_name, focus);
    let p = ui.painter();
    let (dot, state) = if c.is_on() {
        (GREEN, "On")
    } else if c.power_state.eq_ignore_ascii_case("ConnectedStandby") {
        (AMBER, "Sleeping")
    } else {
        (white(0.4), c.power_state.as_str())
    };

    // A pool of light behind the console, in the colour of its state.
    let stage = Rect::from_min_max(
        rect.min + vec2(24.0, 24.0),
        pos2(rect.right() - 24.0, rect.bottom() - 98.0),
    );
    w::glow(
        &p.with_clip_rect(rect.shrink(1.0).intersect(p.clip_rect())),
        stage.center_bottom() - vec2(0.0, 40.0),
        vec2(190.0, 124.0),
        dot.gamma_multiply(0.12 + 0.12 * t),
    );
    art::console(p, stage.shrink2(vec2(0.0, 4.0)), &c.console_type);

    // Play button; the whole card is clickable, this shows what it does.
    let play = pos2(rect.right() - 46.0, rect.bottom() - 48.0);
    p.circle_filled(play, 24.0, white(0.1).lerp_to_gamma(GREEN, t));
    p.add(egui::Shape::convex_polygon(
        vec![
            play + vec2(-6.0, -9.5),
            play + vec2(10.5, 0.0),
            play + vec2(-6.0, 9.5),
        ],
        Color32::WHITE.lerp_to_gamma(ON_GREEN, t),
        Stroke::NONE,
    ));

    let x = rect.left() + 24.0;
    let room = play.x - 24.0 - 14.0 - x;
    let name = w::line(p, &c.device_name, semibold(22.0), Color32::WHITE, room);
    w::put(p, pos2(x, rect.bottom() - 78.0), Align2::LEFT_TOP, name);
    let y = rect.bottom() - 34.0;
    p.circle_filled(pos2(x + 4.0, y), 4.0, dot);
    let detail = format!("{} · {state}", c.pretty_type());
    let detail = w::line(p, &detail, medium(13.0), TEXT_DIM, room - 16.0);
    w::put(p, pos2(x + 16.0, y), Align2::LEFT_CENTER, detail);
    resp.clicked()
}

// ------------------------------------------------------------------ cloud

/// Artwork plus a line for the title.
fn tile_size(side: f32) -> egui::Vec2 {
    vec2(side, side + 34.0)
}

fn game_tile(app: &mut App, ui: &mut Ui, game: &CloudGame, side: f32, focus: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(tile_size(side), Sense::click());
    w::focus(&resp, focus, Some(Align::Center));
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &game.name));
    if !ui.is_rect_visible(rect) {
        return resp.clicked();
    }
    let t = w::heat(ui, &resp);
    let art_rect = Rect::from_min_size(rect.min, vec2(side, side));
    let texture = game.image.as_deref().and_then(|u| app.images.get(u));
    art::game(ui, art_rect.expand(2.0 * t), 16.0, &game.name, texture);
    let p = ui.painter();
    w::focus_ring(p, &resp, art_rect.expand(2.0), 18.0);
    if !game.playable {
        let g = w::line(p, "Not owned", semibold(12.0), Color32::WHITE, side);
        let badge = Rect::from_min_size(
            art_rect.left_top() + vec2(8.0, 8.0),
            g.size() + vec2(18.0, 8.0),
        );
        p.rect_filled(badge, 11.0, Color32::from_black_alpha(190));
        w::put(p, badge.center(), Align2::CENTER_CENTER, g);
    }
    let title = w::line(
        p,
        &game.name,
        semibold(14.0),
        white(0.75).lerp_to_gamma(Color32::WHITE, t),
        side,
    );
    w::put(
        p,
        rect.left_bottom() - vec2(0.0, 4.0),
        Align2::LEFT_BOTTOM,
        title,
    );
    let clicked = resp.clicked();
    if !game.publisher.is_empty() {
        resp.on_hover_text(&game.publisher);
    }
    clicked
}

fn section(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(semibold(18.0)));
    ui.add_space(4.0);
}

fn search_field(ui: &mut Ui, text: &mut String, width: f32) {
    let resp = ui.add(
        egui::TextEdit::singleline(text)
            .hint_text(RichText::new("Search games").color(TEXT_DIM))
            .font(medium(15.0))
            .align(Align2::LEFT_CENTER)
            .min_size(vec2(0.0, 44.0))
            .desired_width(width)
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0, white(0.08)))
                    .corner_radius(22.0)
                    .inner_margin(Margin::symmetric(18, 4)),
            ),
    );
    w::focus_ring(ui.painter(), &resp, resp.rect, 22.0);
}

/// On/off pill with a check mark.
fn filter_pill(ui: &mut Ui, text: &str, on: &mut bool) {
    let font = semibold(14.0);
    let width = w::text_width(ui.painter(), text, font.clone()) + 62.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 44.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *on, text));
    if resp.clicked() {
        *on = !*on;
    }
    let t = w::heat(ui, &resp);
    let p = ui.painter();
    p.rect_filled(rect, 22.0, SURFACE.lerp_to_gamma(white(0.2), t));
    w::focus_ring(p, &resp, rect, 22.0);
    let c = rect.left_center() + vec2(25.0, 0.0);
    let tick = Rect::from_center_size(c, vec2(20.0, 20.0));
    if *on {
        p.rect_filled(tick, 6.0, GREEN);
        p.add(egui::Shape::line(
            vec![
                c + vec2(-4.5, 0.5),
                c + vec2(-1.0, 4.0),
                c + vec2(5.0, -3.5),
            ],
            Stroke::new(2.0, ON_GREEN),
        ));
    } else {
        p.rect_stroke(
            tick,
            6.0,
            Stroke::new(1.5, white(0.45)),
            egui::StrokeKind::Inside,
        );
    }
    p.text(
        c + vec2(20.0, 0.0),
        Align2::LEFT_CENTER,
        text,
        font,
        white(0.85),
    );
}

fn cloud(app: &mut App, ui: &mut Ui) {
    let lib = match &app.cloud {
        Load::NotLoaded | Load::Loading => {
            page_title(ui, "Cloud gaming", "Loading the library…", |_| {});
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() * 0.28).max(20.0));
                w::progress(ui, 220.0);
            });
            return;
        }
        Load::Failed(e) => {
            let focus = app.request_focus_reset;
            let mut retry = false;
            page_title(ui, "Cloud gaming", "", |ui| {
                retry = w::button(ui, "Retry", Tone::Normal, 0.0, focus).clicked();
            });
            empty(ui, "Couldn't load the library", e, RED);
            if retry {
                app.refresh_cloud();
            }
            return;
        }
        Load::Loaded(lib) => lib,
    };
    let offering = match lib.offering {
        xcloud::auth::Offering::XCloudF2p => "Free-to-play",
        _ => "Game Pass Ultimate",
    };
    let query = app.search.to_lowercase();
    let show_all = app.show_all_games;
    let games: Vec<_> = lib
        .games
        .iter()
        .filter(|g| show_all || g.playable)
        .filter(|g| query.is_empty() || g.name.to_lowercase().contains(&query))
        .cloned()
        .collect();
    let recent: Vec<_> = if query.is_empty() {
        lib.recent
            .iter()
            .filter_map(|id| lib.games.iter().find(|g| &g.title_id == id))
            .take(10)
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    let note = format!("{offering} · {} · {} games", lib.region, lib.games.len());

    page_title(ui, "Cloud gaming", &note, |ui| {
        // `ui` is what the title left free.
        let (label, width) = if ui.available_width() > 560.0 {
            ("Show games I don't own", 230.0)
        } else {
            ("Not owned", 150.0)
        };
        search_field(ui, &mut app.search, width);
        filter_pill(ui, label, &mut app.show_all_games);
    });

    let mut start = None;
    let mut first = app.request_focus_reset;
    let area = egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let (cols, side) = columns(ui.available_width(), 168.0, 230.0);
            if !recent.is_empty() {
                section(ui, "Jump back in");
                // Its own scroll area, reaching into the page margin so that
                // the tiles line up with the grid below.
                let ring = RING as f32;
                let height = tile_size(side).y + 2.0 * ring;
                let (row, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
                let row = row.expand2(vec2(ring, 0.0));
                let mut row = ui.new_child(egui::UiBuilder::new().max_rect(row));
                egui::ScrollArea::horizontal()
                    .id_salt("recent")
                    .auto_shrink(false)
                    .show(&mut row, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = GAP;
                            for g in &recent {
                                let take = std::mem::take(&mut first);
                                if game_tile(app, ui, g, side, take) {
                                    start = Some(g.clone());
                                }
                            }
                        });
                    });
                ui.add_space(4.0);
                section(ui, "Library");
            }
            ui.spacing_mut().item_spacing = vec2(GAP, 14.0);
            for line in games.chunks(cols) {
                ui.horizontal(|ui| {
                    for g in line {
                        if game_tile(app, ui, g, side, std::mem::take(&mut first)) {
                            start = Some(g.clone());
                        }
                    }
                });
            }
            if games.is_empty() {
                empty(
                    ui,
                    "No game matches",
                    "Try another search, or show games you don't own.",
                    Color32::WHITE,
                );
            }
            ui.add_space(24.0);
        });
    fade_bottom(ui, area.inner_rect);
    if let Some(g) = start {
        if g.playable {
            app.start_stream(StreamTarget::Cloud {
                title_id: g.title_id,
                name: g.name,
            });
        } else {
            app.toast(format!("{} isn't included in your subscription.", g.name));
        }
    }
}
