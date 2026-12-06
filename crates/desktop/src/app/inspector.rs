//! Right dock: agent editor, last route, birthplace, and the tool catalog.

use eframe::egui::{self, RichText};

use super::icons::{self, Icon};
use super::theme::{self, *};
use super::{InspectorTab, NowApp};

impl NowApp {
    pub(crate) fn inspector(&mut self, root: &mut egui::Ui) {
        let mut close = false;
        let mut save_agent = false;
        let mut delete_agent = false;
        let mut resolve_place = false;
        let mut copy_route = false;

        egui::Panel::right("inspector")
            .exact_size(376.0)
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(14, 10)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.add(icons::icon(Icon::File, MUTED, 12.0));
                    ui.label(RichText::new("Inspector").size(12.5).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::icon_button(ui, Icon::X, MUTED, 13.0, "Close inspector")
                            .on_hover_text("Close inspector")
                            .clicked()
                        {
                            close = true;
                        }
                    });
                });
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    for (which, label, tab) in [
                        (Icon::Sparkles, "Agent", InspectorTab::Agent),
                        (Icon::Route, "Route", InspectorTab::Route),
                        (Icon::MapPin, "Place", InspectorTab::Place),
                        (Icon::Wrench, "Tools", InspectorTab::Tools),
                    ] {
                        if dock_tab(ui, which, label, self.inspector_tab == tab).clicked() {
                            self.inspector_tab = tab;
                        }
                    }
                });
                ui.add_space(3.0);
                ui.separator();
                ui.add_space(6.0);

                egui::ScrollArea::vertical()
                    .id_salt("inspector-body")
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.inspector_tab {
                        InspectorTab::Agent => {
                            self.agent_tab(ui, &mut save_agent, &mut delete_agent);
                        }
                        InspectorTab::Route => {
                            copy_route = self.route_tab(ui);
                        }
                        InspectorTab::Place => {
                            resolve_place = self.place_tab(ui);
                        }
                        InspectorTab::Tools => self.tools_tab(ui),
                    });
            });

        if close {
            self.inspector_open = false;
        }
        if resolve_place {
            let query = self.state.place_input.trim().to_string();
            if !query.is_empty() {
                self.state.set_place(&query);
            }
        }
        if save_agent {
            self.state.save_agent();
        }
        if delete_agent {
            self.pending_delete = Some(super::DeleteTarget::Agent);
        }
        if copy_route && let Some(route) = &self.state.last_route {
            let text = serde_json::to_string_pretty(route).unwrap_or_default();
            root.ctx().copy_text(text);
        }
    }

    fn agent_tab(&mut self, ui: &mut egui::Ui, save: &mut bool, delete: &mut bool) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.state.project_name.clone())
                    .size(10.0)
                    .color(FAINT),
            );
            ui.label(RichText::new("/").size(10.0).color(FAINT));
            ui.label(
                RichText::new(self.state.agent_name.clone())
                    .size(10.0)
                    .color(MUTED),
            );
        });
        ui.add_space(8.0);
        theme::section(ui, Icon::Sparkles, "AGENT");
        ui.add_space(3.0);
        ui.add(
            egui::TextEdit::singleline(&mut self.state.agent_name)
                .hint_text("Agent name")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(3.0);
        ui.add(
            egui::TextEdit::singleline(&mut self.state.agent_model)
                .hint_text("Model label")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(6.0);
        theme::section(ui, Icon::File, "INSTRUCTIONS");
        ui.add_space(3.0);
        ui.add(
            egui::TextEdit::multiline(&mut self.state.agent_instructions)
                .hint_text("System instructions stored with this agent")
                .desired_rows(6)
                .desired_width(f32::INFINITY),
        );
        ui.add_space(8.0);
        egui::CollapsingHeader::new(RichText::new("Allowed tools").size(10.5).color(MUTED))
            .id_salt("allowed-tools")
            .default_open(false)
            .show(ui, |ui| {
                let all_tools: Vec<String> = self
                    .state
                    .router
                    .registry()
                    .list()
                    .into_iter()
                    .map(|(name, _)| name.to_string())
                    .collect();
                let mut wildcard = self.state.agent_tools.iter().any(|tool| tool == "*");
                for name in &all_tools {
                    let mut enabled =
                        wildcard || self.state.agent_tools.iter().any(|tool| tool == name);
                    if ui.checkbox(&mut enabled, name).changed() {
                        if wildcard {
                            self.state.agent_tools = all_tools.clone();
                            wildcard = false;
                        }
                        if enabled {
                            if !self.state.agent_tools.iter().any(|tool| tool == name) {
                                self.state.agent_tools.push(name.clone());
                            }
                        } else {
                            self.state.agent_tools.retain(|tool| tool != name);
                        }
                    }
                }
                if wildcard {
                    ui.label(
                        RichText::new("wildcard: every registered tool")
                            .size(9.5)
                            .color(FAINT),
                    );
                }
            });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    [ui.available_width() - 32.0, 26.0],
                    egui::Button::image_and_text(
                        icons::icon(Icon::Check, GREEN, 12.0),
                        "Save agent",
                    ),
                )
                .clicked()
            {
                *save = true;
            }
            if ui
                .add_sized(
                    [28.0, 26.0],
                    egui::Button::image(icons::icon(Icon::Trash, RED, 12.0)).frame(false),
                )
                .on_hover_text("Delete agent")
                .clicked()
            {
                *delete = true;
            }
        });
        if let Some(notice) = &self.state.notice {
            ui.add_space(6.0);
            ui.label(RichText::new(notice).size(10.0).color(AMBER));
        }
    }

    fn route_tab(&mut self, ui: &mut egui::Ui) -> bool {
        let mut copy = false;
        let route_text = self
            .state
            .last_route
            .as_ref()
            .map(|route| serde_json::to_string_pretty(route).unwrap_or_else(|_| "{}".to_string()))
            .unwrap_or_else(|| "No turn yet. Send an expression or a slash command.".to_string());
        let tool = self
            .state
            .last_route
            .as_ref()
            .and_then(|route| route.pointer("/tool"))
            .and_then(|value| value.as_str())
            .unwrap_or("—")
            .to_string();
        ui.horizontal(|ui| {
            ui.label(RichText::new("route").size(9.5).color(FAINT));
            ui.label(RichText::new("/").size(9.5).color(FAINT));
            ui.label(RichText::new(tool).size(9.5).color(MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::icon_button(ui, Icon::Copy, MUTED, 12.0, "Copy route JSON")
                    .on_hover_text("Copy route JSON")
                    .clicked()
                {
                    copy = true;
                }
            });
        });
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(FIELD)
            .stroke(egui::Stroke::new(1.0, BORDER))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&route_text)
                            .monospace()
                            .size(9.5)
                            .color(MUTED),
                    )
                    .selectable(true),
                );
            });
        copy
    }

    fn place_tab(&mut self, ui: &mut egui::Ui) -> bool {
        let mut resolve = false;
        egui::Frame::new()
            .fill(FIELD)
            .stroke(egui::Stroke::new(1.0, BORDER))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                theme::section(ui, Icon::MapPin, "BIRTHPLACE");
                ui.add_space(5.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.state.place_input)
                        .hint_text("Bangkok, Thailand")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(5.0);
                if ui
                    .add_sized(
                        [ui.available_width(), 26.0],
                        egui::Button::image_and_text(
                            icons::icon(Icon::Check, GREEN, 12.0),
                            "Resolve offline",
                        ),
                    )
                    .clicked()
                {
                    resolve = true;
                }
                ui.add_space(6.0);
                match &self.state.place {
                    Some(place) => {
                        ui.label(RichText::new(&place.place).size(11.5).color(TEXT));
                        ui.label(
                            RichText::new(format!(
                                "{:.4}, {:.4} · {}",
                                place.latitude, place.longitude, place.timezone
                            ))
                            .monospace()
                            .size(9.5)
                            .color(MUTED),
                        );
                        ui.label(RichText::new("saved to this chat").size(9.0).color(FAINT));
                    }
                    None => {
                        ui.label(
                            RichText::new("No birthplace saved for this chat.")
                                .size(10.0)
                                .color(FAINT),
                        );
                    }
                }
            });
        ui.add_space(6.0);
        ui.label(
            RichText::new("GeoNames cities15000 is compiled in. Lookups never touch the network.")
                .size(9.5)
                .color(FAINT),
        );
        resolve
    }

    fn tools_tab(&mut self, ui: &mut egui::Ui) {
        theme::section(ui, Icon::Wrench, "TOOL CATALOG");
        ui.add_space(4.0);
        for (name, summary) in self.state.router.registry().list() {
            let which = if name.starts_with("astro.") {
                Icon::Orbit
            } else if name.starts_with("place.") {
                Icon::MapPin
            } else {
                Icon::SquareFunction
            };
            ui.horizontal(|ui| {
                ui.add(icons::icon(
                    which,
                    if name.starts_with("astro.") {
                        VIOLET
                    } else {
                        MUTED
                    },
                    11.0,
                ));
                ui.vertical(|ui| {
                    ui.label(RichText::new(name).monospace().size(10.0).color(TEXT));
                    ui.label(RichText::new(summary).size(9.0).color(FAINT));
                });
            });
            ui.add_space(3.0);
        }
    }
}

fn dock_tab(ui: &mut egui::Ui, which: Icon, label: &str, selected: bool) -> egui::Response {
    let response = ui.add(
        egui::Button::image_and_text(
            icons::icon(which, if selected { TEXT } else { FAINT }, 11.0),
            RichText::new(label)
                .size(10.5)
                .color(if selected { TEXT } else { MUTED }),
        )
        .frame(false),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::accesskit::Role::Tab, true, selected, label)
    });
    if selected {
        let rect = response.rect;
        ui.painter().rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left() + 1.0, rect.bottom() + 4.0),
                egui::pos2(rect.right() - 1.0, rect.bottom() + 6.0),
            ),
            egui::CornerRadius::same(1),
            BLUE,
        );
    }
    response
}
