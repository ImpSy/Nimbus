//! Colours, fonts and egui defaults. The palette comes from the app icon.

use std::sync::Arc;

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke};

pub const GREEN: Color32 = Color32::from_rgb(59, 224, 122);
pub const ON_GREEN: Color32 = Color32::from_rgb(4, 24, 12);
pub const GREEN_DEEP: Color32 = Color32::from_rgb(14, 122, 58);
pub const AMBER: Color32 = Color32::from_rgb(245, 190, 80);
pub const RED: Color32 = Color32::from_rgb(255, 118, 114);
pub const RED_DEEP: Color32 = Color32::from_rgb(176, 48, 48);
pub const BG: Color32 = Color32::from_rgb(9, 12, 11);
pub const SURFACE: Color32 = Color32::from_rgb(20, 26, 23);
pub const SURFACE_HOT: Color32 = Color32::from_rgb(31, 41, 36);
pub const TEXT_DIM: Color32 = Color32::from_rgb(154, 168, 161);

/// White at `a` (0..=1) opacity: fills, hairlines and secondary text that
/// have to work on any background, including the blurred video.
pub fn white(a: f32) -> Color32 {
    Color32::from_white_alpha((a * 255.0) as u8)
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    // egui's own fonts stay as fallbacks (symbols, emoji).
    let fallbacks = fonts.families[&FontFamily::Proportional].clone();
    let mut add = |name: &str, family: FontFamily, data: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(data)));
        let mut list = vec![name.to_owned()];
        list.extend(fallbacks.iter().cloned());
        fonts.families.insert(family, list);
    };
    add(
        "inter-medium",
        FontFamily::Proportional,
        include_bytes!("../../assets/fonts/Inter-Medium.ttf"),
    );
    add(
        "inter-semibold",
        FontFamily::Name("semibold".into()),
        include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    );
    fonts
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.all_styles_mut(|style| {
        use egui::TextStyle;
        style.text_styles = [
            (TextStyle::Heading, semibold(28.0)),
            (TextStyle::Body, medium(16.0)),
            (TextStyle::Button, medium(16.0)),
            (TextStyle::Small, medium(13.0)),
            (
                TextStyle::Monospace,
                FontId::new(14.0, FontFamily::Monospace),
            ),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(16.0, 8.0);
        style.spacing.interact_size.y = 34.0;
        // Focus rings are drawn outside the widgets: leave room for them at
        // the edges of scroll areas.
        style.spacing.scroll = egui::style::ScrollStyle {
            content_margin: egui::Margin::same(6),
            ..egui::style::ScrollStyle::floating()
        };

        let v = &mut style.visuals;
        *v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = SURFACE;
        v.extreme_bg_color = SURFACE;
        v.override_text_color = Some(Color32::from_rgb(240, 245, 242));
        v.weak_text_color = Some(TEXT_DIM);
        v.selection.bg_fill = GREEN_DEEP;
        v.selection.stroke = Stroke::new(1.5, Color32::WHITE);
        v.hyperlink_color = GREEN;
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
        ] {
            w.corner_radius = CornerRadius::same(12);
        }
    });
}
