//! Controls shared by every screen. All of them are big, show focus with the
//! same white ring, and scroll into view when the controller reaches them.

use std::sync::Arc;

use egui::{
    Align, Align2, Color32, FontId, Galley, Id, Painter, Pos2, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use super::style::{
    BG, GREEN, GREEN_DEEP, ON_GREEN, RED, RED_DEEP, SURFACE, SURFACE_HOT, TEXT_DIM, medium,
    semibold, white,
};

/// Seconds for a control to light up when it gets focus.
const HOT_TIME: f32 = 0.12;

// ------------------------------------------------------------- foundations

/// How "lit" a control is, 0..=1: focused, or under the pointer.
pub fn heat(ui: &Ui, resp: &Response) -> f32 {
    ui.ctx()
        .animate_bool_with_time(resp.id, resp.has_focus() || resp.hovered(), HOT_TIME)
}

/// Take focus if asked to, and scroll controls into view when they get it.
///
/// `Response::gained_focus` can't be used for this: it misses focus moved
/// with the D-pad or arrow keys, which egui does between two frames.
pub fn focus(resp: &Response, take: bool, align: Option<Align>) {
    if take {
        resp.request_focus();
    }
    if resp.has_focus() {
        let last = resp.ctx.data_mut(|d| {
            let last = d.get_temp_mut_or(last_focus(), Id::NULL);
            std::mem::replace(last, resp.id)
        });
        if last != resp.id {
            // With some context, and clear of the fade at the bottom.
            let mut area = resp.clone();
            area.rect = area.rect.expand2(vec2(0.0, 40.0));
            area.scroll_to_me(align);
        }
    }
}

/// Where [`focus`] remembers which control had it.
fn last_focus() -> Id {
    Id::unique("last-focus")
}

/// Call once per frame: coming back to a control after focus was gone
/// altogether counts as getting it.
pub fn track_focus(ctx: &egui::Context) {
    if ctx.memory(|m| m.focused().is_none()) {
        ctx.data_mut(|d| d.insert_temp(last_focus(), Id::NULL));
    }
}

pub fn focus_ring(p: &Painter, resp: &Response, rect: Rect, radius: f32) {
    if resp.has_focus() {
        p.rect_stroke(
            rect.expand(3.0),
            radius + 3.0,
            Stroke::new(2.5, white(0.95)),
            StrokeKind::Middle,
        );
    }
}

/// One line of text, shortened with "…" when it doesn't fit.
pub fn line(p: &Painter, text: &str, font: FontId, color: Color32, max_width: f32) -> Arc<Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_width.max(0.0));
    p.layout_job(job)
}

/// Paint `galley` with `anchor` at `pos`; returns where it went.
pub fn put(p: &Painter, pos: Pos2, anchor: Align2, galley: Arc<Galley>) -> Rect {
    let rect = anchor.anchor_size(pos, galley.size());
    p.galley(rect.min, galley, Color32::WHITE);
    rect
}

pub fn text_width(p: &Painter, text: &str, font: FontId) -> f32 {
    p.layout_no_wrap(text.to_owned(), font, Color32::WHITE)
        .size()
        .x
}

/// The dark screen background with a hint of green light at the top.
pub fn backdrop(ui: &Ui) {
    let rect = ui.max_rect();
    let p = ui.painter();
    p.rect_filled(rect, 0.0, BG);
    let w = rect.width();
    glow(
        p,
        pos2(rect.left() + w * 0.16, rect.top() - 60.0),
        vec2(w * 0.7, 540.0),
        Color32::from_rgba_unmultiplied(40, 190, 100, 44),
    );
    glow(
        p,
        pos2(rect.right() - w * 0.08, rect.top() - 120.0),
        vec2(w * 0.6, 500.0),
        Color32::from_rgba_unmultiplied(30, 130, 150, 34),
    );
}

/// An ellipse of light that fades out smoothly.
pub fn glow(p: &Painter, center: Pos2, radius: egui::Vec2, color: Color32) {
    const SIDES: u32 = 48;
    const RINGS: u32 = 10;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color);
    for ring in 1..=RINGS {
        let at = ring as f32 / RINGS as f32;
        let strength = (1.0 - at * at).powi(2);
        for i in 0..SIDES {
            let a = std::f32::consts::TAU * i as f32 / SIDES as f32;
            mesh.colored_vertex(
                center + vec2(a.cos() * radius.x, a.sin() * radius.y) * at,
                color.gamma_multiply(strength),
            );
        }
    }
    for i in 0..SIDES {
        let j = (i + 1) % SIDES;
        mesh.add_triangle(0, 1 + i, 1 + j);
        for ring in 0..RINGS - 1 {
            let (a, b) = (1 + ring * SIDES, 1 + (ring + 1) * SIDES);
            mesh.add_triangle(a + i, b + i, b + j);
            mesh.add_triangle(a + i, b + j, a + j);
        }
    }
    p.add(Shape::mesh(mesh));
}

pub fn spinner(ui: &mut Ui, size: f32) {
    ui.add(egui::Spinner::new().size(size).color(GREEN));
}

/// A slim bar with a light running along it: "working on it".
pub fn progress(ui: &mut Ui, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 4.0), Sense::hover());
    let t = (ui.input(|i| i.time) * 0.75).fract() as f32;
    let head = 0.4;
    let from = (t * (1.0 + head) - head).clamp(0.0, 1.0);
    let to = (t * (1.0 + head)).clamp(0.0, 1.0);
    let p = ui.painter();
    p.rect_filled(rect, 2.0, white(0.1));
    p.rect_filled(
        Rect::from_x_y_ranges(
            rect.left() + rect.width() * from..=rect.left() + rect.width() * to,
            rect.y_range(),
        ),
        2.0,
        GREEN,
    );
    ui.ctx().request_repaint();
}

// ----------------------------------------------------------------- buttons

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The one obvious thing to do on a screen.
    Primary,
    Normal,
    Danger,
}

pub fn button(ui: &mut Ui, text: &str, tone: Tone, min_width: f32, take_focus: bool) -> Response {
    let font = semibold(16.0);
    let w = (text_width(ui.painter(), text, font.clone()) + 44.0).max(min_width);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 46.0), Sense::click());
    focus(&resp, take_focus, None);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), text));
    let t = heat(ui, &resp);
    let (cold, hot) = match tone {
        Tone::Primary => (GREEN, GREEN.lerp_to_gamma(Color32::WHITE, 0.25)),
        Tone::Normal => (white(0.09), white(0.2)),
        Tone::Danger => (white(0.09), RED_DEEP),
    };
    let ink = match tone {
        Tone::Primary => ON_GREEN,
        Tone::Normal => Color32::WHITE,
        Tone::Danger => RED.lerp_to_gamma(Color32::WHITE, t),
    };
    let p = ui.painter();
    p.rect_filled(rect, 23.0, cold.lerp_to_gamma(hot, t));
    focus_ring(p, &resp, rect, 23.0);
    p.text(rect.center(), Align2::CENTER_CENTER, text, font, ink);
    resp
}

/// What a [`row`] shows on its right.
pub enum Trail<'a> {
    Text(&'a str),
    Switch(bool),
}

/// Full-width action row (in-stream menu).
pub fn row(ui: &mut Ui, title: &str, trail: Trail, danger: bool, take_focus: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
    focus(&resp, take_focus, None);
    resp.widget_info(|| match trail {
        Trail::Switch(on) => WidgetInfo::selected(Role::Switch, ui.is_enabled(), on, title),
        Trail::Text(_) => WidgetInfo::labeled(Role::Button, ui.is_enabled(), title),
    });
    let t = heat(ui, &resp);
    let p = ui.painter();
    let hot = if danger { RED_DEEP } else { GREEN_DEEP };
    p.rect_filled(rect, 14.0, white(0.055).lerp_to_gamma(hot, t));
    focus_ring(p, &resp, rect, 14.0);
    let ink = if danger {
        RED.lerp_to_gamma(Color32::WHITE, t)
    } else {
        Color32::WHITE
    };
    let used = p
        .text(
            rect.left_center() + vec2(18.0, 0.0),
            Align2::LEFT_CENTER,
            title,
            semibold(17.0),
            ink,
        )
        .right();
    let right = rect.right_center() - vec2(18.0, 0.0);
    match trail {
        Trail::Text(s) => {
            let g = line(
                p,
                s,
                medium(13.0),
                white(0.55).lerp_to_gamma(white(0.85), t),
                right.x - used - 14.0,
            );
            put(p, right, Align2::RIGHT_CENTER, g);
        }
        Trail::Switch(on) => {
            let r = Align2::RIGHT_CENTER.anchor_size(right, vec2(42.0, 24.0));
            switch(ui, resp.id.with("switch"), r, on);
        }
    }
    resp
}

fn switch(ui: &Ui, id: Id, rect: Rect, on: bool) {
    let t = ui.ctx().animate_bool_with_time(id, on, HOT_TIME);
    let p = ui.painter();
    p.rect_filled(rect, 12.0, white(0.18).lerp_to_gamma(GREEN, t));
    let x = egui::lerp(rect.left() + 12.0..=rect.right() - 12.0, t);
    p.circle_filled(pos2(x, rect.center().y), 9.0, Color32::WHITE);
}

// ----------------------------------------------------------------- choices

const SEGMENT_PAD: f32 = 16.0;

fn segment(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    text: &str,
    selected: bool,
    take_focus: bool,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    focus(&resp, take_focus, None);
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), selected, text));
    let t = heat(ui, &resp);
    let on = ui
        .ctx()
        .animate_bool_with_time(id.with("on"), selected, HOT_TIME);
    let p = ui.painter();
    p.rect_filled(rect, 10.0, white(0.12 * t).lerp_to_gamma(GREEN, on));
    focus_ring(p, &resp, rect, 10.0);
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        semibold(14.0),
        white(0.82).lerp_to_gamma(ON_GREEN, on),
    );
    resp
}

/// Width of a [`segments`] control that hugs its labels.
fn natural_width<T>(p: &Painter, options: &[(T, &str)]) -> f32 {
    options
        .iter()
        .map(|(_, s)| text_width(p, s, semibold(14.0)) + 2.0 * SEGMENT_PAD)
        .sum::<f32>()
        + 4.0 * (options.len() + 1) as f32
}

/// Mutually exclusive options side by side in `rect`. Returns true when the
/// value changed.
fn segments<T: PartialEq + Copy>(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    value: &mut T,
    options: &[(T, &str)],
    focus_selected: bool,
) -> bool {
    ui.painter()
        .rect_filled(rect, 13.0, Color32::from_black_alpha(84));
    let inner = rect.shrink(4.0);
    let widths: Vec<f32> = options
        .iter()
        .map(|(_, s)| text_width(ui.painter(), s, semibold(14.0)) + 2.0 * SEGMENT_PAD)
        .collect();
    // Share out whatever room the labels leave (or lack).
    let gaps = 4.0 * (options.len() - 1) as f32;
    let spare = (inner.width() - gaps - widths.iter().sum::<f32>()) / options.len() as f32;
    let mut x = inner.left();
    let mut changed = false;
    for (i, ((v, text), w)) in options.iter().zip(widths).enumerate() {
        let r = Rect::from_min_size(pos2(x, inner.top()), vec2(w + spare, inner.height()));
        x = r.right() + 4.0;
        let selected = *value == *v;
        if segment(
            ui,
            r,
            id.with(i),
            text,
            selected,
            focus_selected && selected,
        )
        .clicked()
            && !selected
        {
            *value = *v;
            changed = true;
        }
    }
    changed
}

/// Options that don't fit on one line: free-flowing chips.
fn chips<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: Id,
    value: &mut T,
    options: &[(T, &str)],
    focus_selected: bool,
) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        for (i, (v, text)) in options.iter().enumerate() {
            let w = text_width(ui.painter(), text, semibold(14.0)) + 2.0 * SEGMENT_PAD;
            let (rect, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
            ui.painter()
                .rect_filled(rect, 10.0, Color32::from_black_alpha(84));
            let selected = *value == *v;
            if segment(
                ui,
                rect,
                id.with(i),
                text,
                selected,
                focus_selected && selected,
            )
            .clicked()
                && !selected
            {
                *value = *v;
                changed = true;
            }
        }
    });
    changed
}

/// Caption above a full-width segmented control (in-stream menu).
pub fn choice_below<T: PartialEq + Copy>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    options: &[(T, &str)],
) -> bool {
    ui.spacing_mut().item_spacing.y = 8.0;
    ui.label(
        egui::RichText::new(label)
            .font(semibold(13.0))
            .color(white(0.6)),
    );
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
    let id = ui.scope_id().with(label);
    segments(ui, rect, id, value, options, false)
}

/// Settings line: label and explanation on the left, options on the right
/// (or underneath when the window is narrow).
pub fn choice_line<T: PartialEq + Copy>(
    ui: &mut Ui,
    label: &str,
    note: &str,
    value: &mut T,
    options: &[(T, &str)],
    focus_selected: bool,
) -> bool {
    let id = ui.scope_id().with(label);
    let control = natural_width(ui.painter(), options);
    let text_w = 240.0;
    let avail = ui.available_width();
    let labels = |ui: &mut Ui, width: f32| {
        let p = ui.painter();
        let title = line(p, label, semibold(16.0), Color32::WHITE, width);
        let note =
            (!note.is_empty()).then(|| p.layout(note.to_owned(), medium(13.0), TEXT_DIM, width));
        (title, note)
    };
    let height = |title: &Arc<Galley>, note: &Option<Arc<Galley>>| {
        title.size().y + note.as_ref().map_or(0.0, |n| n.size().y + 3.0)
    };
    let paint = |ui: &Ui, at: Pos2, title: Arc<Galley>, note: Option<Arc<Galley>>| {
        let r = put(ui.painter(), at, Align2::LEFT_TOP, title);
        if let Some(n) = note {
            put(
                ui.painter(),
                r.left_bottom() + vec2(0.0, 3.0),
                Align2::LEFT_TOP,
                n,
            );
        }
    };
    if control + text_w + 24.0 <= avail {
        let (title, note) = labels(ui, avail - control - 24.0);
        let h = height(&title, &note);
        let (rect, _) = ui.allocate_exact_size(vec2(avail, h.max(44.0)), Sense::hover());
        paint(
            ui,
            pos2(rect.left(), rect.center().y - h / 2.0),
            title,
            note,
        );
        let track = Align2::RIGHT_CENTER.anchor_size(rect.right_center(), vec2(control, 44.0));
        segments(ui, track, id, value, options, focus_selected)
    } else {
        let (title, note) = labels(ui, avail);
        let h = height(&title, &note);
        let (rect, _) = ui.allocate_exact_size(vec2(avail, h), Sense::hover());
        paint(ui, rect.min, title, note);
        if control <= avail {
            let (track, _) = ui.allocate_exact_size(vec2(control, 44.0), Sense::hover());
            segments(ui, track, id, value, options, focus_selected)
        } else {
            chips(ui, id, value, options, focus_selected)
        }
    }
}

// ------------------------------------------------------------------ glyphs

/// A physical button, drawn the way it looks on the controller / keyboard.
#[derive(Clone, Copy)]
pub enum Glyph {
    A,
    B,
    Y,
    Key(&'static str),
}

/// Draws a glyph with its left edge at `at`; returns its right edge.
fn glyph(p: &Painter, at: Pos2, g: Glyph) -> f32 {
    let (letter, color) = match g {
        Glyph::A => ("A", Color32::from_rgb(111, 211, 111)),
        Glyph::B => ("B", Color32::from_rgb(240, 113, 108)),
        Glyph::Y => ("Y", Color32::from_rgb(243, 200, 80)),
        Glyph::Key(name) => {
            let w = (text_width(p, name, semibold(12.0)) + 14.0).max(24.0);
            let r = Align2::LEFT_CENTER.anchor_size(at, vec2(w, 22.0));
            p.rect_filled(r, 7.0, white(0.14));
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                name,
                semibold(12.0),
                white(0.92),
            );
            return r.right();
        }
    };
    let c = at + vec2(11.0, 0.0);
    p.circle_filled(c, 11.0, color);
    p.text(c, Align2::CENTER_CENTER, letter, semibold(12.0), BG);
    c.x + 11.0
}

fn glyph_width(p: &Painter, g: Glyph) -> f32 {
    match g {
        Glyph::Key(name) => (text_width(p, name, semibold(12.0)) + 14.0).max(24.0),
        _ => 22.0,
    }
}

/// "What the buttons do", e.g. `[(&[Glyph::A], "Select")]`.
pub type Hint<'a> = (&'a [Glyph], &'a str);

const HINT_GAP: f32 = 22.0;

pub fn hints_width(p: &Painter, hints: &[Hint]) -> f32 {
    hints
        .iter()
        .map(|(glyphs, label)| {
            glyphs.iter().map(|g| glyph_width(p, *g) + 4.0).sum::<f32>()
                + 4.0
                + text_width(p, label, medium(13.0))
        })
        .sum::<f32>()
        + HINT_GAP * hints.len().saturating_sub(1) as f32
}

/// Paint hints in a line starting at `at` (left centre).
pub fn hints(p: &Painter, mut at: Pos2, hints: &[Hint]) {
    for (glyphs, label) in hints {
        for g in *glyphs {
            at.x = glyph(p, at, *g) + 4.0;
        }
        at.x += 4.0;
        at.x = p
            .text(at, Align2::LEFT_CENTER, label, medium(13.0), white(0.68))
            .right()
            + HINT_GAP;
    }
}

// ------------------------------------------------------------------ panels

/// Dark translucent plate for overlays that stay up while playing. It has no
/// blur, so it adds nothing to the cost of a frame.
pub fn plate(p: &Painter, rect: Rect, radius: f32) {
    p.rect(
        rect,
        radius,
        Color32::from_rgba_unmultiplied(9, 14, 11, 214),
        Stroke::new(1.0, white(0.09)),
        StrokeKind::Inside,
    );
}

/// Opaque card on the app's own screens.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, white(0.06)))
        .corner_radius(20.0)
        .inner_margin(egui::Margin::symmetric(22, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Clickable surface that lights up and gets the focus ring; the caller
/// paints its content.
pub fn tile(
    ui: &mut Ui,
    size: egui::Vec2,
    radius: f32,
    label: &str,
    take_focus: bool,
) -> (Rect, Response, f32) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    focus(&resp, take_focus, Some(Align::Center));
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    let t = heat(ui, &resp);
    let p = ui.painter();
    p.rect(
        rect,
        radius,
        SURFACE.lerp_to_gamma(SURFACE_HOT, t),
        Stroke::new(1.0, white(0.06)),
        StrokeKind::Inside,
    );
    focus_ring(p, &resp, rect, radius);
    (rect, resp, t)
}

/// Lay `add` out in a horizontally centred column.
pub fn column<R>(ui: &mut Ui, max_width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let avail = ui.available_rect_before_wrap();
    let w = avail.width().min(max_width);
    let rect = Rect::from_min_size(
        pos2(avail.center().x - w / 2.0, avail.top()),
        vec2(w, avail.height()),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(Align::Min)),
        add,
    )
    .inner
}
