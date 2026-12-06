//! Design tokens and small shared widgets for the desktop shell.

use eframe::egui::{self, Color32, CornerRadius, Stroke};

use super::icons::{self, Icon};

pub const BG: Color32 = Color32::from_rgb(13, 13, 13);
pub const SHELL: Color32 = Color32::from_rgb(16, 16, 16);
pub const PANEL: Color32 = Color32::from_rgb(19, 19, 19);
pub const FIELD: Color32 = Color32::from_rgb(24, 24, 24);
pub const CARD: Color32 = Color32::from_rgb(32, 32, 32);
pub const HOVER: Color32 = Color32::from_rgb(26, 26, 26);
pub const BORDER: Color32 = Color32::from_rgb(42, 42, 42);
pub const TEXT: Color32 = Color32::from_rgb(231, 231, 231);
pub const MUTED: Color32 = Color32::from_rgb(160, 160, 160);
pub const FAINT: Color32 = Color32::from_rgb(118, 118, 118);
pub const BLUE: Color32 = Color32::from_rgb(59, 130, 246);
pub const GREEN: Color32 = Color32::from_rgb(74, 222, 128);
pub const AMBER: Color32 = Color32::from_rgb(251, 191, 36);
pub const RED: Color32 = Color32::from_rgb(248, 113, 113);
pub const VIOLET: Color32 = Color32::from_rgb(167, 139, 250);
pub const ORANGE: Color32 = Color32::from_rgb(251, 146, 60);

pub fn visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = PANEL;
    visuals.faint_bg_color = FIELD;
    visuals.extreme_bg_color = Color32::from_rgb(10, 10, 10);
    visuals.override_text_color = Some(TEXT);
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.hyperlink_color = BLUE;
    visuals.selection.bg_fill = Color32::from_rgb(38, 58, 92);
    visuals.selection.stroke = Stroke::new(1.0, TEXT);

    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(7);
    }
    visuals.widgets.noninteractive.bg_fill = FIELD;
    visuals.widgets.noninteractive.weak_bg_fill = FIELD;
    visuals.widgets.inactive.bg_fill = CARD;
    visuals.widgets.inactive.weak_bg_fill = CARD;
    visuals.widgets.hovered.bg_fill = HOVER;
    visuals.widgets.hovered.weak_bg_fill = HOVER;
    visuals.widgets.active.bg_fill = HOVER;
    visuals.widgets.active.weak_bg_fill = HOVER;
    visuals.widgets.open.bg_fill = FIELD;
    visuals
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "thai".to_string(),
        egui::FontData::from_static(include_bytes!("../../assets/NotoSansThai.ttf")).into(),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        if let Some(entries) = fonts.families.get_mut(&family) {
            entries.insert(0, "thai".to_string());
        }
    }
    ctx.set_fonts(fonts);
}

/// A full-width clickable row that paints its own hover and selected state.
pub fn row(
    ui: &mut egui::Ui,
    height: f32,
    selected: bool,
    label: &str,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let fill = if selected {
        CARD
    } else if response.hovered() {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    if fill != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(egui::vec2(8.0, 0.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    add(&mut child);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::accesskit::Role::Button, true, selected, label)
    });
    response
}

pub fn icon_button(
    ui: &mut egui::Ui,
    which: Icon,
    tint: Color32,
    size: f32,
    label: &str,
) -> egui::Response {
    let response = ui.add(egui::Button::image(icons::icon(which, tint, size)).frame(false));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, label));
    response.on_hover_text(label)
}

/// A tab label with the blue underline used by the header and inspector.
pub fn tab(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let response = ui.add(
        egui::Button::new(egui::RichText::new(label).size(12.0).color(if selected {
            TEXT
        } else {
            MUTED
        }))
        .frame(false),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::accesskit::Role::Tab, true, selected, label)
    });
    if selected {
        let rect = response.rect;
        ui.painter().rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left() + 1.0, rect.bottom() + 5.0),
                egui::pos2(rect.right() - 1.0, rect.bottom() + 7.0),
            ),
            CornerRadius::same(1),
            BLUE,
        );
    }
    response
}

pub fn section(ui: &mut egui::Ui, which: Icon, label: &str) {
    ui.horizontal(|ui| {
        ui.add(icons::icon(which, FAINT, 11.0));
        ui.label(egui::RichText::new(label).size(9.5).color(FAINT));
    });
}

pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(FIELD)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(9.0).color(color));
        });
}

pub fn truncate(text: &str, max: usize) -> String {
    let mut output: String = text.chars().take(max).collect();
    if text.chars().count() > max {
        output.push('…');
    }
    output
}
