//! Left shell: identity, primary rows, workspace tree, account footer.

use eframe::egui::{self, RichText};

use super::icons::{self, Icon};
use super::theme::{self, *};
use super::{InspectorTab, NowApp};

impl NowApp {
    pub(crate) fn sidebar(&mut self, root: &mut egui::Ui) {
        let mut switch_project = None;
        let mut switch_to = None;
        let mut new_project = false;
        let mut new_chat = false;
        let mut open_inspector = None;
        let mut close = false;

        egui::Panel::left("sidebar")
            .exact_size(280.0)
            .frame(
                egui::Frame::new()
                    .fill(SHELL)
                    .inner_margin(egui::Margin::symmetric(10, 8)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("now").size(18.0).strong().color(TEXT));
                    theme::badge(ui, "OS", MUTED);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::icon_button(ui, Icon::PanelLeft, MUTED, 14.0, "Collapse sidebar")
                            .on_hover_text("Collapse sidebar")
                            .clicked()
                        {
                            close = true;
                        }
                    });
                });
                ui.add_space(10.0);

                if ui
                    .add_sized(
                        [ui.available_width(), 34.0],
                        egui::Button::image_and_text(
                            icons::icon(Icon::Plus, TEXT, 14.0),
                            RichText::new("New session").size(12.0),
                        )
                        .fill(CARD),
                    )
                    .clicked()
                {
                    new_chat = true;
                }
                ui.add_space(6.0);

                for (which, label, tab) in [
                    (Icon::Sparkles, "Agents", InspectorTab::Agent),
                    (Icon::Wrench, "Tools", InspectorTab::Tools),
                    (Icon::MapPin, "Places", InspectorTab::Place),
                ] {
                    if theme::row(ui, 32.0, false, label, |ui| {
                        ui.add(icons::icon(which, MUTED, 15.0));
                        ui.add_space(2.0);
                        ui.label(RichText::new(label).size(12.5).color(MUTED));
                    })
                    .clicked()
                    {
                        open_inspector = Some(tab);
                    }
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Workspaces").size(11.5).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::icon_button(ui, Icon::FolderPlus, MUTED, 13.0, "New project")
                            .on_hover_text("New project")
                            .clicked()
                        {
                            new_project = true;
                        }
                        if theme::icon_button(ui, Icon::Search, MUTED, 13.0, "Search chats")
                            .on_hover_text("Search chats")
                            .clicked()
                        {
                            self.search_open = !self.search_open;
                        }
                    });
                });

                if self.search_open {
                    ui.add_space(2.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text("Search chats")
                            .desired_width(f32::INFINITY),
                    );
                }
                ui.add_space(4.0);

                let needle = self.search.to_lowercase();
                let selected_project = self.state.project_id.clone();
                let selected_chat = self.state.session.clone();
                let projects: Vec<(String, String)> = self
                    .state
                    .projects
                    .iter()
                    .map(|project| (project.id.clone(), project.name.clone()))
                    .collect();
                let sessions: Vec<(String, String, String, i64)> = self
                    .state
                    .sessions
                    .iter()
                    .map(|session| {
                        (
                            session.id.clone(),
                            session.project_id.clone(),
                            session.title.clone(),
                            session.turns,
                        )
                    })
                    .collect();

                egui::ScrollArea::vertical()
                    .id_salt("workspace-tree")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (id, name) in &projects {
                            let selected = *id == selected_project;
                            let project_name = name.to_lowercase();
                            let chats: Vec<&(String, String, String, i64)> = sessions
                                .iter()
                                .filter(|(_, project_id, _, _)| project_id == id)
                                .filter(|(_, _, title, _)| {
                                    needle.is_empty()
                                        || project_name.contains(&needle)
                                        || title.to_lowercase().contains(&needle)
                                })
                                .collect();
                            if !needle.is_empty()
                                && !project_name.contains(&needle)
                                && chats.is_empty()
                            {
                                continue;
                            }
                            let response = theme::row(ui, 30.0, false, name, |ui| {
                                ui.add(icons::folder(16.0));
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(theme::truncate(name, 24))
                                        .size(12.5)
                                        .color(if selected { TEXT } else { MUTED }),
                                );
                            });
                            if response.clicked() {
                                switch_project = Some(id.clone());
                            }
                            if selected {
                                for (chat_id, _, title, turns) in chats {
                                    let active = *chat_id == selected_chat;
                                    let label = if title.trim().is_empty() {
                                        "New chat"
                                    } else {
                                        title.as_str()
                                    };
                                    let response = theme::row(ui, 27.0, active, label, |ui| {
                                        ui.add_space(16.0);
                                        ui.label(
                                            RichText::new(theme::truncate(label, 27))
                                                .size(11.5)
                                                .strong()
                                                .color(if active { TEXT } else { MUTED }),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(turns.to_string())
                                                        .size(9.5)
                                                        .color(FAINT),
                                                );
                                            },
                                        );
                                    })
                                    .on_hover_text(label);
                                    if response.clicked() {
                                        switch_to = Some(chat_id.clone());
                                    }
                                }
                            }
                        }
                    });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add(icons::icon(Icon::Terminal, FAINT, 12.0));
                        ui.label(
                            RichText::new(format!("local kernel · v{}", env!("CARGO_PKG_VERSION")))
                                .size(10.0)
                                .color(FAINT),
                        );
                    });
                });
            });

        if close {
            self.sidebar_open = false;
        }
        if new_project {
            self.state.create_project();
        }
        if new_chat {
            self.state.new_session();
        }
        if let Some(project) = switch_project {
            self.state.switch_project(project);
        }
        if let Some(session) = switch_to {
            self.state.switch_session(session);
        }
        if let Some(tab) = open_inspector {
            self.inspector_open = true;
            self.inspector_tab = tab;
        }
    }
}
