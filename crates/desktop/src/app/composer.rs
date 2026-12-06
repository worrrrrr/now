//! Composer: chips, slash suggestions, insert menu, agent switch, send.

use eframe::egui::{self, RichText};

use super::NowApp;
use super::icons::{self, Icon};
use super::theme::{self, *};
use super::tokens::{self, ChipKind};

const COMMANDS: [(&str, &str, &str); 4] = [
    ("/calc ", "Evaluate", "exact arithmetic and algebra"),
    ("/calc solve ", "Solve", "exact symbolic roots"),
    ("/calc factorint ", "Factor", "prime factorisation"),
    ("/calc diff ", "Differentiate", "symbolic derivative"),
];

const ASTRO_TEMPLATE: &str = "/astro bazi --date 1992-08-08 --time 16:49 --tz Asia/Bangkok ";

impl NowApp {
    pub(crate) fn composer(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        let width = ui.available_width().min(720.0);
        let offset = ((ui.available_width() - width) / 2.0).max(0.0);
        let mut send = false;
        ui.horizontal(|ui| {
            ui.add_space(offset);
            ui.vertical(|ui| {
                ui.set_width(width);
                send = self.composer_body(ui);
            });
        });
        ui.add_space(3.0);
        ui.vertical_centered(|ui| {
            let notice = self.state.notice.clone();
            let turns = self.state.turns.len();
            let tools = self
                .state
                .turns
                .iter()
                .filter(|turn| turn.route.pointer("/tool").is_some())
                .count();
            let text = match notice {
                Some(notice) => notice,
                None => format!(
                    "{turns} turn{} · {tools} tool{} · deterministic · v{}",
                    if turns == 1 { "" } else { "s" },
                    if tools == 1 { "" } else { "s" },
                    env!("CARGO_PKG_VERSION")
                ),
            };
            ui.label(RichText::new(theme::truncate(&text, 96)).size(9.5).color(
                if self.state.notice.is_some() {
                    AMBER
                } else {
                    FAINT
                },
            ));
        });
        ui.add_space(5.0);
        if send {
            self.state.submit();
        }
    }

    fn composer_body(&mut self, ui: &mut egui::Ui) -> bool {
        let menu_width = ui.available_width().max(260.0);
        let mut send = false;
        let mut switch_agent = None;
        let mut remove = None;
        let mut insert = None;
        let mut add_rect = None;

        egui::Frame::new()
            .fill(FIELD)
            .stroke(egui::Stroke::new(1.0, BORDER))
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                let chips = tokens::chips(&self.state.input);
                if !chips.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        for chip in &chips {
                            let text = chip.text(&self.state.input).to_string();
                            let which = match chip.kind {
                                ChipKind::Command => Icon::Command,
                                ChipKind::Mention => Icon::File,
                            };
                            egui::Frame::new()
                                .fill(CARD)
                                .corner_radius(egui::CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.add(icons::icon(which, MUTED, 10.0));
                                        ui.label(
                                            RichText::new(theme::truncate(&text, 30))
                                                .size(10.5)
                                                .color(TEXT),
                                        );
                                        let label = format!("Remove {text}");
                                        if theme::icon_button(ui, Icon::X, FAINT, 9.0, &label)
                                            .clicked()
                                        {
                                            remove = Some(chip.clone());
                                        }
                                    });
                                });
                        }
                    });
                    ui.add_space(3.0);
                }

                let response = ui.add(
                    egui::TextEdit::multiline(&mut self.state.input)
                        .hint_text("Message or run a task. / commands, @ files or sessions")
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .frame(egui::Frame::NONE),
                );
                let enter = response.has_focus()
                    && ui.input(|input| {
                        input.key_pressed(egui::Key::Enter) && !input.modifiers.shift
                    });
                if enter {
                    ui.input_mut(|input| {
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                    });
                    send = true;
                }

                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    let plus = theme::icon_button(ui, Icon::Plus, MUTED, 14.0, "Insert a command")
                        .on_hover_text("Insert a command");
                    if plus.clicked() {
                        self.add_open = !self.add_open;
                    }
                    add_rect = Some(plus.rect);
                    ui.add_space(4.0);
                    ui.add(icons::icon(Icon::CircleDot, GREEN, 9.0));
                    ui.label(
                        RichText::new("Direct · deterministic")
                            .size(10.0)
                            .color(MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let can_send = !self.state.input.trim().is_empty();
                        let (rect, clicked) =
                            ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::click());
                        ui.painter().circle_filled(
                            rect.center(),
                            17.0,
                            if can_send { BLUE } else { CARD },
                        );
                        ui.put(
                            rect.shrink(9.0),
                            icons::icon(
                                Icon::ArrowUp,
                                if can_send {
                                    egui::Color32::WHITE
                                } else {
                                    FAINT
                                },
                                16.0,
                            ),
                        );
                        clicked.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::accesskit::Role::Button,
                                can_send,
                                "Send",
                            )
                        });
                        if clicked.on_hover_text("Send").clicked() && can_send {
                            send = true;
                        }
                        let combo = ui.scope(|ui| {
                            let widgets = &mut ui.visuals_mut().widgets;
                            widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
                            widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
                            widgets.hovered.weak_bg_fill = CARD;
                            widgets.active.weak_bg_fill = CARD;
                            egui::ComboBox::from_id_salt("composer-agent")
                                .selected_text(
                                    RichText::new(
                                        self.state
                                            .current_agent()
                                            .map(|agent| agent.name.clone())
                                            .unwrap_or_else(|| "No agent".to_string()),
                                    )
                                    .size(10.0)
                                    .color(MUTED),
                                )
                                .width(150.0)
                                .show_ui(ui, |ui| {
                                    for agent in &self.state.agents {
                                        if ui
                                            .selectable_label(
                                                agent.id == self.state.agent_id,
                                                RichText::new(&agent.name).size(11.0),
                                            )
                                            .clicked()
                                        {
                                            switch_agent = Some(agent.id.clone());
                                        }
                                    }
                                })
                        });
                        let combo_id = combo.inner.response.id;
                        ui.ctx().accesskit_node_builder(combo_id, |builder| {
                            builder.set_label("Agent");
                        });
                    });
                });
            });

        if let Some(rect) = add_rect
            && self.add_open
        {
            let mut close = false;
            egui::Area::new(egui::Id::unique(("insert-menu",)))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(rect.left(), (rect.top() - 236.0).max(8.0)))
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style())
                        .fill(PANEL)
                        .stroke(egui::Stroke::new(1.0, BORDER))
                        .show(ui, |ui| {
                            ui.set_width(menu_width - 16.0);
                            theme::section(ui, Icon::Command, "COMMANDS");
                            ui.add_space(2.0);
                            for (command, title, detail) in COMMANDS {
                                if menu_row(ui, title, detail, command) {
                                    insert = Some(command.to_string());
                                    close = true;
                                }
                            }
                            if menu_row(ui, "Chart", "bazi chart with birthplace", ASTRO_TEMPLATE) {
                                insert = Some(ASTRO_TEMPLATE.to_string());
                                close = true;
                            }
                            if menu_row(ui, "Expression", "plain arithmetic", "9.8 - 9.11") {
                                insert = Some("9.8 - 9.11".to_string());
                                close = true;
                            }
                        });
                });
            if ui.ctx().input(|input| input.key_pressed(egui::Key::Escape)) {
                close = true;
            }
            if close {
                self.add_open = false;
            }
        }

        let trimmed = self.state.input.trim_start();
        if trimmed.starts_with('/') && !trimmed.contains(char::is_whitespace) {
            let mut chosen = None;
            egui::Area::new(egui::Id::unique(("slash-menu",)))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(
                    ui.min_rect().left() + 8.0,
                    (ui.min_rect().top() - 176.0).max(8.0),
                ))
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style())
                        .fill(PANEL)
                        .stroke(egui::Stroke::new(1.0, BORDER))
                        .show(ui, |ui| {
                            ui.set_width(menu_width - 16.0);
                            theme::section(ui, Icon::Command, "COMMANDS");
                            ui.add_space(2.0);
                            for (command, title, detail) in COMMANDS {
                                if menu_row(ui, title, detail, command) {
                                    chosen = Some(command.to_string());
                                }
                            }
                        });
                });
            if let Some(command) = chosen {
                self.state.input = command;
            }
        }

        if let Some(chip) = remove {
            self.state.input = tokens::remove(&self.state.input, &chip);
        }
        if let Some(text) = insert {
            self.state.input = text;
        }
        if let Some(agent) = switch_agent {
            self.state.switch_agent(agent);
        }
        send
    }
}

fn menu_row(ui: &mut egui::Ui, title: &str, detail: &str, command: &str) -> bool {
    theme::row(ui, 27.0, false, title, |ui| {
        ui.label(RichText::new(title).size(11.0).color(TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(detail).size(9.0).color(FAINT));
        });
    })
    .on_hover_text(command.to_string())
    .clicked()
}
