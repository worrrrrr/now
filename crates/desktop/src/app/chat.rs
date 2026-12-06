//! Transcript, turn navigation, empty state, and the trajectory view.

use eframe::egui::{self, Align, RichText};

use crate::TurnView;

use super::icons::{self, Icon};
use super::theme::{self, *};
use super::{DomainFilter, MainTab, NowApp};

impl NowApp {
    pub(crate) fn transcript(&mut self, ui: &mut egui::Ui) {
        let mut jump = None;
        ui.horizontal_top(|ui| {
            let rail = 20.0;
            let width = (ui.available_width() - rail).max(240.0);
            ui.allocate_ui_with_layout(
                egui::vec2(width, ui.available_height()),
                egui::Layout::top_down(egui::Align::Min),
                |ui| self.transcript_scroll(ui),
            );
            ui.add_space(2.0);
            jump = self.turn_rail(ui);
        });
        if let Some(index) = jump {
            self.scroll_to_turn = Some(index);
            self.main_tab = MainTab::Chat;
        }
    }

    fn transcript_scroll(&mut self, ui: &mut egui::Ui) {
        let target = self.scroll_to_turn;
        let mut reached = false;
        let mut fill = None;
        egui::ScrollArea::vertical()
            .id_salt("transcript")
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                let width = (ui.available_width() - 32.0).clamp(240.0, 720.0);
                let offset = ((ui.available_width() - width) / 2.0).max(0.0);
                ui.add_space(16.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(offset);
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        if self.state.turns.is_empty() {
                            fill = empty_state(ui);
                        } else {
                            for (index, turn) in self.state.turns.iter().enumerate() {
                                let top = ui.cursor().min.y;
                                turn_card(ui, turn);
                                if !reached && target == Some(index) {
                                    let rect = egui::Rect::from_min_max(
                                        egui::pos2(ui.min_rect().left(), top),
                                        egui::pos2(ui.min_rect().right(), ui.cursor().min.y),
                                    );
                                    ui.scroll_to_rect(rect, Some(Align::TOP));
                                    reached = true;
                                }
                            }
                        }
                        ui.add_space(24.0);
                    });
                });
            });
        if reached {
            self.scroll_to_turn = None;
        }
        if let Some(text) = fill {
            self.state.input = text;
        }
    }

    fn turn_rail(&mut self, ui: &mut egui::Ui) -> Option<usize> {
        let count = self.state.turns.len();
        if count == 0 {
            return None;
        }
        let mut jump = None;
        let height = ui.available_height().max(80.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, height), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.center().x - 5.0, rect.top() + 8.0),
                egui::vec2(10.0, height - 16.0),
            ),
            egui::CornerRadius::same(5),
            COLOR_TRACK,
        );
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::top_down(Align::Center)),
            |ui| {
                for (index, turn) in self.state.turns.iter().enumerate() {
                    let (bar, response) = ui.allocate_exact_size(
                        egui::vec2(14.0, ((height - 16.0) / count as f32).max(4.0)),
                        egui::Sense::click(),
                    );
                    let hovered = response.hovered();
                    ui.painter().rect_filled(
                        egui::Rect::from_center_size(
                            bar.center(),
                            egui::vec2(if hovered { 12.0 } else { 7.0 }, 2.0),
                        ),
                        egui::CornerRadius::same(1),
                        if hovered { MUTED } else { FAINT },
                    );
                    let label = format!(
                        "Go to turn {} · {}",
                        turn.seq,
                        theme::truncate(turn.input.trim(), 60)
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &label)
                    });
                    let response = response.on_hover_text(label);
                    if response.clicked() {
                        jump = Some(index);
                    }
                }
            },
        );
        jump
    }

    pub(crate) fn trajectory(&mut self, ui: &mut egui::Ui) {
        let width = (ui.available_width() - 32.0).clamp(240.0, 980.0);
        let offset = ((ui.available_width() - width) / 2.0).max(0.0);
        let mut jump_seq = None;
        ui.horizontal_top(|ui| {
            ui.add_space(offset);
            ui.vertical(|ui| {
                ui.set_width(width);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    theme::section(ui, Icon::Route, "TRAJECTORY");
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!(
                            "{} turn{} · {} tool call{}",
                            self.state.turns.len(),
                            if self.state.turns.len() == 1 { "" } else { "s" },
                            self.state
                                .turns
                                .iter()
                                .filter(|turn| {
                                    turn.route.pointer("/tool").is_some()
                                        && turn.route.pointer("/execution").and_then(|v| v.as_str())
                                            != Some("agent")
                                })
                                .count(),
                            if self.state.turns.len() == 1 { "" } else { "s" }
                        ))
                        .size(10.0)
                        .color(FAINT),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.trajectory_search)
                                .hint_text("Search trajectory")
                                .desired_width(200.0),
                        );
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    for (filter, label) in [
                        (DomainFilter::All, "All"),
                        (DomainFilter::Calc, "Calc"),
                        (DomainFilter::Astro, "Astro"),
                    ] {
                        let selected = self.filter == filter;
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(label).size(10.5).color(if selected {
                                        TEXT
                                    } else {
                                        MUTED
                                    }),
                                )
                                .selected(selected)
                                .frame(false)
                                .fill(if selected {
                                    CARD
                                } else {
                                    egui::Color32::TRANSPARENT
                                }),
                            )
                            .clicked()
                        {
                            self.filter = filter;
                        }
                    }
                });
                ui.add_space(8.0);
                let turns = self.filtered_turns();
                if let Some(index) = gantt(ui, &turns) {
                    jump_seq = turns.get(index).map(|turn| turn.seq);
                }
                ui.add_space(10.0);
                egui::ScrollArea::vertical()
                    .id_salt("trajectory")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if turns.is_empty() {
                            ui.label(
                                RichText::new("No trajectory rows match this filter.")
                                    .size(11.0)
                                    .color(FAINT),
                            );
                        }
                        for turn in &turns {
                            trajectory_row(ui, turn);
                        }
                    });
            });
        });
        if let Some(seq) = jump_seq
            && let Some(index) = self.state.turns.iter().position(|turn| turn.seq == seq)
        {
            self.scroll_to_turn = Some(index);
            self.main_tab = MainTab::Chat;
        }
    }

    fn filtered_turns(&self) -> Vec<&TurnView> {
        let needle = self.trajectory_search.to_lowercase();
        self.state
            .turns
            .iter()
            .filter(|turn| match self.filter {
                DomainFilter::All => true,
                DomainFilter::Calc => domain(turn) == "calc",
                DomainFilter::Astro => domain(turn) == "astro",
            })
            .filter(|turn| {
                needle.is_empty()
                    || turn.input.to_lowercase().contains(&needle)
                    || turn.answer.to_lowercase().contains(&needle)
            })
            .collect()
    }
}

const COLOR_TRACK: egui::Color32 = egui::Color32::from_rgb(24, 24, 24);

fn empty_state(ui: &mut egui::Ui) -> Option<String> {
    let mut fill = None;
    ui.add_space(64.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("What should now do?").size(20.0).color(TEXT));
        ui.add_space(4.0);
        ui.label(
            RichText::new("A deterministic kernel. Direct routes return tool output verbatim.")
                .size(11.5)
                .color(MUTED),
        );
        ui.add_space(20.0);
        for (title, detail, command) in [
            ("Arithmetic", "exact decimal evaluation", "9.8 - 9.11"),
            ("Solve", "exact symbolic roots", "solve x^2 - 5*x + 6 = 0"),
            (
                "Number theory",
                "prime factorisation",
                "/calc factorint 360",
            ),
        ] {
            let response = ui.add(
                egui::Button::new(
                    RichText::new(format!("{title}  ·  {detail}"))
                        .size(11.0)
                        .color(MUTED),
                )
                .fill(FIELD)
                .stroke(egui::Stroke::new(1.0, BORDER)),
            );
            if response.clicked() {
                fill = Some(command.to_string());
            }
        }
        ui.add_space(10.0);
        ui.label(
            RichText::new("Enter sends · Shift+Enter adds a line")
                .size(10.0)
                .color(FAINT),
        );
    });
    fill
}

fn turn_card(ui: &mut egui::Ui, turn: &TurnView) {
    let route = &turn.route;
    let tool = route
        .pointer("/tool")
        .and_then(|value| value.as_str())
        .unwrap_or("route");
    let direct = route.pointer("/execution").and_then(|value| value.as_str()) == Some("direct");
    let confidence = route
        .pointer("/confidence")
        .and_then(|value| value.as_u64())
        .unwrap_or(0);

    user_bubble(ui, &turn.input);
    ui.add_space(3.0);
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 18.0),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            if theme::icon_button(ui, Icon::Copy, FAINT, 11.0, "Copy answer").clicked() {
                ui.ctx().copy_text(turn.answer.clone());
            }
            ui.label(
                RichText::new(time_of(&turn.created_at))
                    .size(9.5)
                    .color(FAINT),
            );
        },
    );
    ui.add_space(8.0);

    ui.horizontal(|ui| {
        let which = if tool.starts_with("astro.") {
            Icon::Orbit
        } else if tool.starts_with("calc.") {
            Icon::Calculator
        } else {
            Icon::Sparkles
        };
        ui.add(icons::icon(
            which,
            if tool.starts_with("astro.") {
                VIOLET
            } else {
                MUTED
            },
            11.0,
        ));
        ui.label(RichText::new(tool).monospace().size(9.5).color(MUTED));
        if direct {
            ui.label(RichText::new("direct").size(8.5).color(GREEN));
        }
        ui.label(RichText::new(confidence.to_string()).size(8.5).color(FAINT));
    });
    ui.add_space(4.0);

    let decision = route.pointer("/decision").and_then(|value| value.as_str());
    if decision == Some("needs_input") || decision == Some("clarify") {
        let message = if decision == Some("needs_input") {
            route
                .pointer("/missing")
                .and_then(|value| value.as_array())
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default()
        } else {
            route
                .pointer("/reason")
                .and_then(|value| value.as_str())
                .unwrap_or("Ambiguous input.")
                .to_string()
        };
        egui::Frame::new()
            .fill(FIELD)
            .stroke(egui::Stroke::new(1.0, BORDER))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(icons::icon(Icon::CircleDot, AMBER, 11.0));
                    ui.label(
                        RichText::new(format!("{}: {message}", decision.unwrap_or("note")))
                            .size(11.0)
                            .color(AMBER),
                    );
                });
            });
        return;
    }

    if tool.starts_with("astro.") {
        astro_card(ui, turn);
    } else if tool.starts_with("calc.") {
        ui.label(
            RichText::new(&turn.answer)
                .monospace()
                .size(15.0)
                .color(TEXT),
        );
    } else {
        ui.label(RichText::new(&turn.answer).size(12.5).color(TEXT));
    }

    ui.add_space(6.0);
    egui::CollapsingHeader::new(
        RichText::new(format!("Route · {} · {}", route_domain(route), tool))
            .size(9.5)
            .color(FAINT),
    )
    .id_salt(("route", turn.seq))
    .default_open(false)
    .show(ui, |ui| {
        let pretty = serde_json::to_string_pretty(route).unwrap_or_else(|_| "{}".to_string());
        ui.add(
            egui::Label::new(RichText::new(pretty).monospace().size(9.5).color(MUTED))
                .selectable(true),
        );
    });
    ui.add_space(18.0);
}

fn user_bubble(ui: &mut egui::Ui, input: &str) {
    let available = ui.available_width();
    let bubble_width = (available * 0.76).max(120.0);
    let galley = ui.painter().layout(
        input.to_owned(),
        egui::FontId::proportional(12.5),
        TEXT,
        bubble_width - 26.0,
    );
    let size = egui::vec2(galley.size().x + 26.0, galley.size().y + 16.0);
    let (row, _) = ui.allocate_exact_size(egui::vec2(available, size.y), egui::Sense::hover());
    let rect = egui::Rect::from_min_size(egui::pos2(row.right() - size.x, row.top()), size);
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(10), CARD);
    ui.painter()
        .galley(rect.min + egui::vec2(13.0, 8.0), galley, TEXT);
}

fn route_domain(route: &serde_json::Value) -> &str {
    route
        .pointer("/domain")
        .and_then(|value| value.as_str())
        .unwrap_or("route")
}

fn domain(turn: &TurnView) -> &str {
    route_domain(&turn.route)
}

fn time_of(created_at: &str) -> String {
    created_at
        .get(11..16)
        .filter(|time| time.len() == 5)
        .unwrap_or("--:--")
        .to_string()
}

fn gantt(ui: &mut egui::Ui, turns: &[&TurnView]) -> Option<usize> {
    let mut clicked = None;
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 54.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(7), FIELD);
    for (lane, label) in ["Input", "Model", "Tools"].iter().enumerate() {
        let y = rect.top() + 8.0 + lane as f32 * 14.0;
        painter.text(
            egui::pos2(rect.left() + 10.0, y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(8.0),
            FAINT,
        );
    }
    if turns.is_empty() {
        return clicked;
    }
    let track_left = rect.left() + 52.0;
    let track_width = (rect.width() - 64.0).max(20.0);
    let step = track_width / turns.len() as f32;
    for (index, turn) in turns.iter().enumerate() {
        let x = track_left + index as f32 * step;
        let width = (step - 3.0).clamp(2.0, 48.0);
        let domain = domain(turn);
        let tool_color = if domain == "astro" {
            VIOLET
        } else if domain == "calc" {
            GREEN
        } else {
            ORANGE
        };
        for (lane, color) in [
            (0usize, egui::Color32::from_rgb(72, 72, 72)),
            (1usize, ORANGE),
            (2usize, tool_color),
        ] {
            let y = rect.top() + 5.0 + lane as f32 * 14.0;
            let bar = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, 8.0));
            painter.rect_filled(bar, egui::CornerRadius::same(2), color);
            let response = ui.interact(
                bar,
                ui.scope_id().with(("gantt", index, lane)),
                egui::Sense::click(),
            );
            let name = format!(
                "Jump to turn {} ({})",
                turn.seq,
                match lane {
                    0 => "input",
                    1 => "model",
                    _ => "tools",
                }
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &name)
            });
            let response = response.on_hover_text(format!(
                "#{} · {} · {} · click to open",
                turn.seq,
                domain,
                theme::truncate(turn.input.trim(), 70)
            ));
            if response.clicked() {
                clicked = Some(index);
            }
        }
    }
    clicked
}

fn trajectory_row(ui: &mut egui::Ui, turn: &TurnView) {
    let route = &turn.route;
    let tool = route
        .pointer("/tool")
        .and_then(|value| value.as_str())
        .unwrap_or("route");
    let domain = route_domain(route);
    let color = if domain == "astro" {
        VIOLET
    } else if domain == "calc" {
        GREEN
    } else {
        ORANGE
    };
    ui.horizontal(|ui| {
        let (dot, _) = ui.allocate_exact_size(egui::vec2(14.0, 20.0), egui::Sense::hover());
        ui.painter().circle_filled(dot.center(), 2.0, color);
        egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(
                color.r(),
                color.g(),
                color.b(),
                28,
            ))
            .corner_radius(egui::CornerRadius::same(3))
            .inner_margin(egui::Margin::symmetric(5, 1))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(domain.to_uppercase())
                        .monospace()
                        .size(8.5)
                        .color(color),
                );
            });
        ui.add_sized(
            [130.0, 18.0],
            egui::Label::new(
                RichText::new(theme::truncate(tool, 24))
                    .monospace()
                    .size(9.0)
                    .color(FAINT),
            )
            .truncate(),
        );
        ui.label(
            RichText::new(theme::truncate(turn.input.trim(), 110))
                .size(9.5)
                .color(MUTED),
        );
    });
    ui.add_space(2.0);
}

fn astro_card(ui: &mut egui::Ui, turn: &TurnView) {
    let Ok(chart) = serde_json::from_str::<serde_json::Value>(&turn.answer) else {
        ui.label(RichText::new(&turn.answer).size(12.0));
        return;
    };
    let positions = chart
        .get("positions")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    let sun = positions.iter().find(|position| position["body"] == "Sun");
    let moon = positions.iter().find(|position| position["body"] == "Moon");
    let asc = chart
        .pointer("/angles/ascendant")
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);
    let track = chart
        .get("track")
        .and_then(|value| value.as_str())
        .unwrap_or("chart");
    let date = turn
        .route
        .pointer("/args/date")
        .and_then(|value| value.as_str())
        .unwrap_or("");
    let place = turn
        .route
        .pointer("/args/place")
        .and_then(|value| value.as_str())
        .unwrap_or("");

    egui::Frame::new()
        .fill(FIELD)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(icons::icon(Icon::Orbit, VIOLET, 12.0));
                ui.label(RichText::new(track).size(10.5).strong().color(TEXT));
                ui.label(
                    RichText::new(format!("{date}  {place}"))
                        .size(9.0)
                        .color(FAINT),
                );
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Sun {}  ·  Moon {}  ·  Asc {}",
                    sun.and_then(|position| position["sign"].as_str())
                        .unwrap_or("—"),
                    moon.and_then(|position| position["sign"].as_str())
                        .unwrap_or("—"),
                    sign_name(asc)
                ))
                .size(10.0)
                .color(MUTED),
            );
            ui.add_space(6.0);
            egui::Grid::new(("astro-positions", turn.seq))
                .num_columns(4)
                .spacing([12.0, 2.0])
                .show(ui, |ui| {
                    for (index, position) in positions.iter().enumerate() {
                        let body = position["body"].as_str().unwrap_or("—");
                        let sign = position["sign"].as_str().unwrap_or("—");
                        let degree = position["degree_in_sign"].as_f64().unwrap_or(0.0);
                        let house = position["house"].as_u64().unwrap_or(0);
                        ui.label(RichText::new(format!("{body:<9}")).size(9.5).color(MUTED));
                        ui.label(
                            RichText::new(format!("{sign} {degree:.1}°"))
                                .size(9.5)
                                .color(TEXT),
                        );
                        ui.label(RichText::new(format!("H{house}")).size(9.0).color(FAINT));
                        if index % 2 == 1 || index + 1 == positions.len() {
                            ui.end_row();
                        }
                    }
                });
            ui.add_space(6.0);
            egui::CollapsingHeader::new(RichText::new("Raw chart JSON").size(9.5).color(FAINT))
                .id_salt(("astro-json", turn.seq))
                .default_open(false)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(200.0)
                        .id_salt(("astro-json-scroll", turn.seq))
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&turn.answer)
                                        .monospace()
                                        .size(9.0)
                                        .color(MUTED),
                                )
                                .selectable(true),
                            );
                        });
                });
        });
}

fn sign_name(degree: f64) -> &'static str {
    const SIGNS: [&str; 12] = [
        "Aries",
        "Taurus",
        "Gemini",
        "Cancer",
        "Leo",
        "Virgo",
        "Libra",
        "Scorpio",
        "Sagittarius",
        "Capricorn",
        "Aquarius",
        "Pisces",
    ];
    SIGNS[((degree.rem_euclid(360.0)) / 30.0).floor() as usize % 12]
}
