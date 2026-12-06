#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use now_desktop::AppState;

mod icons;

use icons::Icon;

const BG: egui::Color32 = egui::Color32::from_rgb(13, 14, 18);
const PANEL: egui::Color32 = egui::Color32::from_rgb(22, 24, 30);
const CARD: egui::Color32 = egui::Color32::from_rgb(30, 33, 41);
const BUBBLE: egui::Color32 = egui::Color32::from_rgb(38, 42, 53);
const BORDER: egui::Color32 = egui::Color32::from_rgb(48, 52, 64);
const TEXT: egui::Color32 = egui::Color32::from_rgb(231, 233, 239);
const MUTED: egui::Color32 = egui::Color32::from_rgb(142, 150, 167);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(110, 231, 183);
const WARN: egui::Color32 = egui::Color32::from_rgb(251, 191, 36);
const ERROR: egui::Color32 = egui::Color32::from_rgb(248, 113, 113);

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "now",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(NowApp::new()))
        }),
    )
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "thai".to_string(),
        egui::FontData::from_static(include_bytes!("../assets/NotoSansThai.ttf")).into(),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        if let Some(entries) = fonts.families.get_mut(&family) {
            entries.insert(0, "thai".to_string());
        }
    }
    ctx.set_fonts(fonts);
}

struct NowApp {
    state: AppState,
}

impl NowApp {
    fn new() -> Self {
        Self {
            state: AppState::new(),
        }
    }

    fn visuals(&self) -> egui::Visuals {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG;
        visuals.window_fill = PANEL;
        visuals.faint_bg_color = CARD;
        visuals.extreme_bg_color = egui::Color32::from_rgb(10, 11, 14);
        visuals.widgets.noninteractive.bg_fill = PANEL;
        visuals.widgets.inactive.bg_fill = CARD;
        visuals.widgets.inactive.weak_bg_fill = CARD;
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(43, 47, 58);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(52, 57, 70);
        visuals.selection.bg_fill = egui::Color32::from_rgb(44, 51, 64);
        visuals.selection.stroke.color = TEXT;
        visuals.hyperlink_color = ACCENT;
        visuals.override_text_color = Some(TEXT);
        visuals.window_stroke.color = BORDER;
        visuals
    }

    fn sidebar(&mut self, root: &mut egui::Ui) {
        let mut switch_to = None;
        let mut switch_project = None;
        let mut switch_agent = None;
        let mut new_project = false;
        let mut new_agent = false;

        egui::Panel::left("sidebar")
            .exact_size(260.0)
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(root, |ui| {
                ui.label(egui::RichText::new("now").size(26.0).strong().color(ACCENT));
                ui.label(
                    egui::RichText::new("personal OS  ·  zero-token")
                        .size(11.0)
                        .color(MUTED),
                );
                ui.add_space(16.0);

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("PROJECT").size(9.0).color(MUTED));
                    egui::ComboBox::from_id_salt("project-picker")
                        .selected_text(
                            self.state
                                .current_project()
                                .map(|project| project.name.clone())
                                .unwrap_or_else(|| "No project".to_string()),
                        )
                        .show_ui(ui, |ui| {
                            for project in &self.state.projects {
                                if ui
                                    .selectable_label(
                                        project.id == self.state.project_id,
                                        &project.name,
                                    )
                                    .clicked()
                                {
                                    switch_project = Some(project.id.clone());
                                }
                            }
                        });
                    if ui
                        .add(egui::Button::image(icons::icon(Icon::Plus, MUTED, 12.0)).frame(false))
                        .on_hover_text("New project")
                        .clicked()
                    {
                        new_project = true;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("AGENT").size(9.0).color(MUTED));
                    egui::ComboBox::from_id_salt("agent-picker")
                        .selected_text(
                            self.state
                                .current_agent()
                                .map(|agent| agent.name.clone())
                                .unwrap_or_else(|| "No agent".to_string()),
                        )
                        .show_ui(ui, |ui| {
                            for agent in &self.state.agents {
                                if ui
                                    .selectable_label(agent.id == self.state.agent_id, &agent.name)
                                    .clicked()
                                {
                                    switch_agent = Some(agent.id.clone());
                                }
                            }
                        });
                    if ui
                        .add(egui::Button::image(icons::icon(Icon::Plus, MUTED, 12.0)).frame(false))
                        .on_hover_text("New agent")
                        .clicked()
                    {
                        new_agent = true;
                    }
                });

                ui.add_space(12.0);
                if ui
                    .add_sized(
                        [ui.available_width(), 34.0],
                        egui::Button::image_and_text(
                            icons::icon(Icon::FolderPlus, ACCENT, 14.0),
                            egui::RichText::new("New chat").size(13.0),
                        ),
                    )
                    .clicked()
                {
                    self.state.new_session();
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.add(icons::icon(Icon::MessageSquare, MUTED, 12.0));
                    ui.label(egui::RichText::new("CHATS").size(10.0).color(MUTED));
                });
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .id_salt("sessions")
                    .show(ui, |ui| {
                        let sessions: Vec<_> = self
                            .state
                            .sessions_for_project()
                            .into_iter()
                            .cloned()
                            .collect();
                        if sessions.is_empty() {
                            ui.label(
                                egui::RichText::new("No chats in this project.")
                                    .size(12.0)
                                    .color(MUTED),
                            );
                        }
                        for session in sessions {
                            let selected = session.id == self.state.session;
                            let title = if session.title.is_empty() || session.title == "Chat" {
                                session.id.clone()
                            } else {
                                session.title.clone()
                            };
                            let label = format!("{title}  ·  {}", session.turns);
                            let button = egui::Button::image_and_text(
                                icons::folder(16.0),
                                egui::RichText::new(label).size(12.0),
                            )
                            .selected(selected);
                            if ui
                                .add_sized([ui.available_width(), 28.0], button)
                                .on_hover_text(&session.id)
                                .clicked()
                            {
                                switch_to = Some(session.id);
                            }
                        }
                    });
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        ui.add(icons::icon(Icon::Terminal, MUTED, 11.0));
                        ui.label(
                            egui::RichText::new("deterministic routes · journaled kernel")
                                .size(10.0)
                                .color(MUTED),
                        );
                    });
                });
            });

        if new_project {
            self.state.create_project();
            return;
        }
        if new_agent {
            self.state.create_agent();
            return;
        }
        if let Some(project) = switch_project {
            self.state.switch_project(project);
            return;
        }
        if let Some(agent) = switch_agent {
            self.state.switch_agent(agent);
            return;
        }
        if let Some(session) = switch_to {
            self.state.switch_session(session);
        }
    }

    fn inspector(&mut self, root: &mut egui::Ui) {
        let mut resolve_place = false;
        let mut save_agent = false;
        egui::Panel::right("inspector")
            .exact_size(322.0)
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.add(icons::icon(Icon::Route, ACCENT, 16.0));
                    ui.label(egui::RichText::new("Inspector").size(16.0).strong());
                });
                ui.add_space(12.0);
                egui::ScrollArea::vertical()
                    .id_salt("inspector")
                    .show(ui, |ui| {
                        let agent_name = self
                            .state
                            .current_agent()
                            .map(|agent| agent.name.clone())
                            .unwrap_or_else(|| "No agent".to_string());
                        let agent_model = self
                            .state
                            .current_agent()
                            .map(|agent| agent.model.clone())
                            .unwrap_or_default();
                        ui.horizontal(|ui| {
                            ui.add(icons::icon(Icon::Sparkles, MUTED, 11.0));
                            ui.label(egui::RichText::new("AGENT").size(10.0).color(MUTED));
                        });
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(agent_name).size(12.0).strong());
                        ui.label(
                            egui::RichText::new(format!("{agent_model}  ·  direct routing"))
                                .size(9.5)
                                .color(MUTED),
                        );
                        ui.add_space(6.0);
                        ui.add(
                            egui::TextEdit::multiline(&mut self.state.agent_instructions)
                                .hint_text("Agent instructions")
                                .desired_rows(4)
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(4.0);
                        if ui
                            .add_sized(
                                [ui.available_width(), 26.0],
                                egui::Button::image_and_text(
                                    icons::icon(Icon::Check, ACCENT, 12.0),
                                    "Save agent",
                                ),
                            )
                            .clicked()
                        {
                            save_agent = true;
                        }
                        ui.add_space(4.0);
                        egui::CollapsingHeader::new("Allowed tools")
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
                                let mut wildcard =
                                    self.state.agent_tools.iter().any(|tool| tool == "*");
                                for name in &all_tools {
                                    let mut enabled = wildcard
                                        || self.state.agent_tools.iter().any(|tool| tool == name);
                                    if ui.checkbox(&mut enabled, name).changed() {
                                        if wildcard {
                                            self.state.agent_tools = all_tools.clone();
                                            wildcard = false;
                                        }
                                        if enabled {
                                            if !self
                                                .state
                                                .agent_tools
                                                .iter()
                                                .any(|tool| tool == name)
                                            {
                                                self.state.agent_tools.push(name.clone());
                                            }
                                        } else {
                                            self.state.agent_tools.retain(|tool| tool != name);
                                        }
                                    }
                                }
                            });
                        ui.add_space(12.0);
                        ui.separator();
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.add(icons::icon(Icon::MapPin, MUTED, 11.0));
                            ui.label(egui::RichText::new("BIRTHPLACE").size(10.0).color(MUTED));
                        });
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.state.place_input)
                                .hint_text("Bangkok, Thailand")
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(6.0);
                        if ui
                            .add_sized(
                                [ui.available_width(), 28.0],
                                egui::Button::image_and_text(
                                    icons::icon(Icon::Check, ACCENT, 13.0),
                                    "Resolve offline",
                                ),
                            )
                            .clicked()
                        {
                            resolve_place = true;
                        }
                        if self.state.place.is_some() {
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new(self.state.place_summary())
                                    .size(11.0)
                                    .color(MUTED),
                            );
                        }
                        if let Some(notice) = &self.state.notice {
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new(notice).size(11.0).color(WARN));
                        }

                        ui.add_space(16.0);
                        ui.separator();
                        ui.add_space(10.0);
                        let route_text = self
                            .state
                            .last_route
                            .as_ref()
                            .map(|route| {
                                let mut text = serde_json::to_string_pretty(route)
                                    .unwrap_or_else(|_| "{}".to_string());
                                truncate(&mut text, 2400);
                                text
                            })
                            .unwrap_or_else(|| "No turn yet.".to_string());
                        ui.horizontal(|ui| {
                            ui.add(icons::icon(Icon::Terminal, MUTED, 11.0));
                            ui.label(egui::RichText::new("LAST ROUTE").size(10.0).color(MUTED));
                            if ui
                                .add(
                                    egui::Button::image(icons::icon(Icon::Copy, MUTED, 12.0))
                                        .frame(false),
                                )
                                .clicked()
                            {
                                ui.ctx().copy_text(route_text.clone());
                            }
                        });
                        ui.add_space(4.0);
                        egui::Frame::new()
                            .fill(CARD)
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                ui.label(egui::RichText::new(route_text).monospace().size(10.5));
                            });

                        ui.add_space(16.0);
                        ui.separator();
                        ui.add_space(10.0);
                        egui::CollapsingHeader::new("Tools")
                            .default_open(false)
                            .show(ui, |ui| {
                                for (name, summary) in self.state.router.registry().list() {
                                    ui.horizontal(|ui| {
                                        let icon = if name.starts_with("astro.") {
                                            Icon::Orbit
                                        } else {
                                            Icon::Calculator
                                        };
                                        ui.add(icons::icon(icon, MUTED, 11.0));
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(name).size(11.0).color(ACCENT),
                                            );
                                            ui.label(
                                                egui::RichText::new(summary)
                                                    .size(10.0)
                                                    .color(MUTED),
                                            );
                                        });
                                    });
                                    ui.add_space(2.0);
                                }
                            });
                    });
            });
        if resolve_place {
            let query = self.state.place_input.trim().to_string();
            if !query.is_empty() {
                self.state.set_place(&query);
            }
        }
        if save_agent {
            self.state.save_agent();
        }
    }

    fn composer(&mut self, ui: &mut egui::Ui) -> bool {
        let mut send = false;
        egui::Frame::new()
            .fill(PANEL)
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let response = ui.add_sized(
                        [ui.available_width() - 92.0, 36.0],
                        egui::TextEdit::singleline(&mut self.state.input)
                            .hint_text(
                                "Ask in Thai or English, for example: แก้สมการ x^2 - 5*x + 6 = 0",
                            )
                            .desired_width(f32::INFINITY),
                    );
                    let enter = response.has_focus()
                        && ui.input(|input| input.key_pressed(egui::Key::Enter));
                    if enter {
                        send = true;
                        response.request_focus();
                    }
                    if ui
                        .add_sized(
                            [44.0, 36.0],
                            egui::Button::image(icons::icon(Icon::Send, BG, 15.0)).fill(ACCENT),
                        )
                        .clicked()
                    {
                        send = true;
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Enter to send  ·  no model in the routing path")
                        .size(10.0)
                        .color(MUTED),
                );
            });
        send
    }

    fn transcript(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("transcript")
            .stick_to_bottom(true)
            .show(ui, |ui| {
                if self.state.turns.is_empty() {
                    ui.add_space(40.0);
                    ui.vertical_centered(|ui| {
                        ui.add(icons::icon(Icon::Sparkles, MUTED, 28.0));
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("Ask a question that a deterministic tool can answer.")
                                .size(18.0)
                                .color(TEXT),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(
                                "Try: 9.8 - 9.11    ·    แยกตัวประกอบ x^2 - 1    ·    ดูดวง 1992-08-08 16:49",
                            )
                            .size(12.0)
                            .color(MUTED),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("Set a birthplace in the inspector to fill lat/lon and timezone.")
                                .size(11.0)
                                .color(MUTED),
                        );
                    });
                }
                for turn in &self.state.turns {
                    ui.add_space(10.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                        egui::Frame::new()
                            .fill(BUBBLE)
                            .corner_radius(egui::CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                ui.label(egui::RichText::new(&turn.input).size(13.5));
                            });
                    });
                    let tool = turn
                        .route
                        .pointer("/tool")
                        .and_then(|value| value.as_str())
                        .unwrap_or("—");
                    let confidence = turn
                        .route
                        .pointer("/confidence")
                        .and_then(|value| value.as_u64())
                        .unwrap_or(0);
                    let direct = turn
                        .route
                        .pointer("/execution")
                        .and_then(|value| value.as_str())
                        == Some("direct");
                    ui.horizontal(|ui| {
                        let icon = if tool.starts_with("astro.") {
                            Icon::Orbit
                        } else {
                            Icon::Calculator
                        };
                        ui.add(icons::icon(icon, MUTED, 11.0));
                        ui.label(
                            egui::RichText::new(format!("{tool}   ·   confidence {confidence}"))
                                .size(10.0)
                                .color(ACCENT),
                        );
                        if direct {
                            ui.label(
                                egui::RichText::new("direct")
                                    .size(9.0)
                                    .color(ACCENT)
                                    .background_color(CARD),
                            );
                        }
                    });
                    ui.add_space(4.0);
                    egui::Frame::new()
                        .fill(CARD)
                        .corner_radius(egui::CornerRadius::same(10))
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                            let mut answer = turn.answer.clone();
                            let truncated = answer.len() > 5000;
                            truncate(&mut answer, 5000);
                            let monospace = answer.trim_start().starts_with('{');
                            if monospace {
                                egui::ScrollArea::vertical()
                                    .id_salt(format!("answer-{}", turn.seq))
                                    .max_height(320.0)
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new(&answer)
                                                .monospace()
                                                .size(11.0)
                                                .color(TEXT),
                                        );
                                    });
                            } else {
                                ui.label(egui::RichText::new(&answer).size(13.0).color(TEXT));
                            }
                            if truncated {
                                ui.label(
                                    egui::RichText::new("Answer truncated in the panel. The full turn is in SQLite.")
                                        .size(10.0)
                                        .color(MUTED),
                                );
                            }
                        });
                }
                ui.add_space(18.0);
            });
    }

    fn status_color(&self) -> egui::Color32 {
        match self.state.last_status {
            0 => ACCENT,
            1 => ERROR,
            _ => WARN,
        }
    }
}

impl eframe::App for NowApp {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        root.ctx().set_visuals(self.visuals());
        self.sidebar(root);
        self.inspector(root);

        egui::Panel::top("header")
            .exact_size(54.0)
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(22, 14)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.add(icons::folder(18.0));
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(self.state.chat_title())
                                .size(15.0)
                                .strong()
                                .color(TEXT),
                        );
                        let project = self
                            .state
                            .current_project()
                            .map(|project| project.name.clone())
                            .unwrap_or_default();
                        let agent = self
                            .state
                            .current_agent()
                            .map(|agent| agent.name.clone())
                            .unwrap_or_default();
                        ui.label(
                            egui::RichText::new(format!("{project}  ·  {agent}"))
                                .size(9.5)
                                .color(MUTED),
                        );
                    });
                    ui.add_space(10.0);
                    ui.add(icons::icon(Icon::CircleDot, self.status_color(), 10.0));
                    ui.label(
                        egui::RichText::new(&self.state.last_line)
                            .size(10.5)
                            .color(self.status_color()),
                    );
                });
            });

        let mut send = false;
        egui::Panel::bottom("composer")
            .exact_size(92.0)
            .frame(egui::Frame::new().fill(BG))
            .show(root, |ui| {
                send = self.composer(ui);
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(22, 0)),
            )
            .show(root, |ui| {
                self.transcript(ui);
            });

        if send {
            self.state.submit();
        }
    }
}

fn truncate(text: &mut String, max: usize) {
    if text.len() <= max {
        return;
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text.push_str("\n...");
}
