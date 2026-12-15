//! Polygon color palette, application icon and bundled Brandon fonts.
use eframe::egui::{self, Color32, Stroke};
pub const CYAN: Color32 = Color32::from_rgb(0, 159, 227);
pub const DARK_GREY: Color32 = Color32::from_rgb(87, 87, 86);
pub const LOGO_GREY: Color32 = Color32::from_rgb(183, 189, 178);
pub const ORANGE: Color32 = Color32::from_rgb(221, 117, 0);
pub const BLACK: Color32 = Color32::from_rgb(29, 29, 27);
pub const DARK_BLUE: Color32 = Color32::from_rgb(31, 99, 129);

/// Use the medium control face for section titles below the page heading.
pub fn section(ui: &mut egui::Ui, title: impl Into<String>) {
    ui.label(
        egui::RichText::new(title)
            .text_style(egui::TextStyle::Button)
            .size(20.0),
    );
}

/// Emphasize closed sections while preserving native expansion and keyboard behavior.
pub fn collapsing<R>(
    ui: &mut egui::Ui,
    title: impl AsRef<str>,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::CollapsingResponse<R> {
    collapsing_id(ui, title.as_ref(), title.as_ref(), contents)
}

/// Keep expansion stable when the visible title contains a changing count.
pub fn collapsing_id<R>(
    ui: &mut egui::Ui,
    key: impl std::hash::Hash,
    title: impl AsRef<str>,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::CollapsingResponse<R> {
    let title = title.as_ref();
    let id = ui.make_persistent_id(egui::Id::new(&key));
    let open =
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false)
            .is_open();
    let mut text = egui::RichText::new(title)
        .text_style(egui::TextStyle::Button)
        .size(18.0);
    if !open {
        text = text.color(if ui.visuals().dark_mode {
            CYAN
        } else {
            DARK_BLUE
        });
    }
    let response = egui::CollapsingHeader::new(text)
        .id_salt(key)
        .show(ui, contents);
    response
        .header_response
        .clone()
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response
}

/// Compact connection or slave label with consistent contrast in both themes.
pub fn badge(ui: &mut egui::Ui, label: &str, warning: bool) {
    egui::Frame::new()
        .fill(if warning { ORANGE } else { DARK_BLUE })
        .corner_radius(4)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .color(if warning { BLACK } else { Color32::WHITE })
                    .strong(),
            );
        });
}

pub fn apply(ctx: &egui::Context) {
    apply_theme(ctx, false);
}
pub fn apply_theme(ctx: &egui::Context, dark: bool) {
    let mut v = egui::Visuals::light();
    v.panel_fill = Color32::WHITE;
    v.window_fill = Color32::WHITE;
    v.override_text_color = Some(DARK_GREY);
    v.weak_text_color = Some(DARK_GREY);
    v.hyperlink_color = DARK_BLUE;
    let selection = Color32::from_rgb(208, 240, 253);
    v.warn_fg_color = Color32::from_rgb(148, 71, 0);
    v.selection.bg_fill = selection;
    v.selection.stroke = Stroke::new(1.0, BLACK);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LOGO_GREY);
    v.widgets.inactive.bg_fill = Color32::WHITE;
    v.widgets.inactive.weak_bg_fill = Color32::WHITE;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, LOGO_GREY);
    v.widgets.hovered.bg_fill = Color32::WHITE;
    v.widgets.hovered.weak_bg_fill = Color32::WHITE;
    v.widgets.hovered.bg_stroke = Stroke::new(1.5, DARK_BLUE);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, DARK_BLUE);
    v.widgets.active.bg_fill = selection;
    v.widgets.active.weak_bg_fill = selection;
    v.widgets.active.fg_stroke = Stroke::new(1.0, BLACK);
    if dark {
        v = egui::Visuals::dark();
        v.panel_fill = BLACK;
        v.window_fill = BLACK;
        v.extreme_bg_color = Color32::from_rgb(22, 22, 21);
        v.faint_bg_color = Color32::from_rgb(40, 40, 38);
        v.override_text_color = Some(Color32::from_rgb(235, 237, 232));
        v.weak_text_color = Some(LOGO_GREY);
        v.hyperlink_color = CYAN;
        v.selection.bg_fill = DARK_BLUE;
        v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, DARK_GREY);
        v.widgets.inactive.bg_fill = Color32::from_rgb(40, 40, 38);
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(40, 40, 38);
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, DARK_GREY);
        v.widgets.hovered.bg_fill = DARK_BLUE;
        v.widgets.hovered.weak_bg_fill = DARK_BLUE;
        v.widgets.hovered.bg_stroke = Stroke::new(1.5, CYAN);
        v.widgets.active.bg_fill = DARK_BLUE;
        v.widgets.active.weak_bg_fill = DARK_BLUE;
        v.widgets.active.bg_stroke = Stroke::new(1.5, CYAN);
        v.warn_fg_color = Color32::from_rgb(255, 165, 70);
    }
    ctx.set_visuals(v);
}

/// Present actionable attention consistently, with text as well as color.
pub fn attention(ui: &mut egui::Ui, title: &str, detail: &str) {
    egui::Frame::default()
        .fill(ORANGE.gamma_multiply(0.12))
        .stroke(Stroke::new(1.0, ORANGE))
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(
                egui::Label::new(
                    egui::RichText::new(title)
                        .text_style(egui::TextStyle::Button)
                        .size(17.0),
                )
                .wrap(),
            );
            ui.add(egui::Label::new(detail).wrap());
        });
}

/// Bundled Brandon Text with egui's original fonts retained for missing glyphs.
pub fn typography(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let fallback = fonts.families[&egui::FontFamily::Proportional].clone();
    for (name, bytes) in [
        (
            "Brandon Light",
            include_bytes!("../assets/fonts/Brandon_txt_light.otf").as_slice(),
        ),
        (
            "Brandon Regular",
            include_bytes!("../assets/fonts/Brandon_txt_reg.otf").as_slice(),
        ),
        (
            "Brandon Medium",
            include_bytes!("../assets/fonts/Brandon_txt_med.otf").as_slice(),
        ),
        (
            "Brandon Bold",
            include_bytes!("../assets/fonts/Brandon_txt_bld.otf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(bytes).into());
        let mut family = vec![name.into()];
        family.extend(fallback.clone());
        fonts
            .families
            .insert(egui::FontFamily::Name(name.into()), family);
    }
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "Brandon Regular".into());
    ctx.set_fonts(fonts);
    ctx.style_mut(|style| {
        for (text_style, size, name) in [
            (egui::TextStyle::Body, 16.0, "Brandon Regular"),
            (egui::TextStyle::Small, 14.0, "Brandon Regular"),
            (egui::TextStyle::Button, 15.0, "Brandon Medium"),
            (egui::TextStyle::Heading, 26.0, "Brandon Bold"),
        ] {
            style.text_styles.insert(
                text_style,
                egui::FontId::new(size, egui::FontFamily::Name(name.into())),
            );
        }
    });
}

pub fn icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!("../assets/branding/polygon-icon.png"))
        .expect("Bundled Polygon icon")
        .into_rgba8();
    egui::IconData {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    }
}

/// Display and copy only a validated LoRa device identifier.
pub fn bridge_eui(ui: &mut egui::Ui, value: Option<&str>) {
    let normalized = value.and_then(modbus_configurator::bridge::normalize_dev_eui);
    ui.horizontal_wrapped(|ui| {
        ui.label("LoRa EUI");
        if let Some(eui) = normalized {
            ui.add(egui::Label::new(egui::RichText::new(&eui).monospace()).selectable(true));
            if ui.button("Copy EUI").clicked() {
                ui.ctx().copy_text(eui.clone());
                #[cfg(not(test))]
                if let Err(error) =
                    arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(eui))
                {
                    crate::diagnostic_log::write(&format!(
                        "Native clipboard copy failed; using window clipboard: {error}"
                    ));
                }
            }
        } else {
            ui.weak("Not available yet");
        }
    });
}
