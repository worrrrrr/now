//! Workspace settings and the single confirmation dialog used by every delete.

use eframe::egui::{self, RichText};

use super::icons::{self, Icon};
use super::theme::{self, *};
use super::{DeleteTarget, NowApp};

impl NowApp {
    pub(crate) fn settings_modal(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let mut open = self.settings_open;
        let mut save_project = false;
        let mut save_chat = false;
        let mut delete_project = false;
        let mut delete_chat = false;

        egui::Window::new("Workspace settings")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(460.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add(icons::folder(14.0));
                    ui.label(
                        RichText::new(&self.state.project_name)
                            .size(11.0)
                            .color(MUTED),
                    );
                    ui.label(RichText::new("/").size(11.0).color(FAINT));
                    ui.add(icons::icon(Icon::MessageSquare, FAINT, 11.0));
                    ui.label(
                        RichText::new(theme::truncate(&self.state.chat_title(), 40))
                            .size(11.0)
                            .color(MUTED),
                    );
                });
                ui.add_space(8.0);
                theme::section(ui, Icon::FolderPlus, "PROJECT");
                ui.add_space(3.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.state.project_name)
                        .hint_text("Project name")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(3.0);
                ui.add(
                    egui::TextEdit::multiline(&mut self.state.project_instructions)
                        .hint_text("Project instructions")
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::image_and_text(
                            icons::icon(Icon::Check, GREEN, 12.0),
                            "Save project",
                        ))
                        .clicked()
                    {
                        save_project = true;
                    }
                    if ui
                        .add(egui::Button::image_and_text(
                            icons::icon(Icon::Trash, RED, 12.0),
                            "Delete project",
                        ))
                        .clicked()
                    {
                        delete_project = true;
                    }
                });
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);
                theme::section(ui, Icon::MessageSquare, "CHAT");
                ui.add_space(3.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.state.chat_title_input)
                        .hint_text("Chat title")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::image_and_text(
                            icons::icon(Icon::Check, GREEN, 12.0),
                            "Save chat",
                        ))
                        .clicked()
                    {
                        save_chat = true;
                    }
                    if ui
                        .add(egui::Button::image_and_text(
                            icons::icon(Icon::Trash, RED, 12.0),
                            "Delete chat",
                        ))
                        .clicked()
                    {
                        delete_chat = true;
                    }
                });
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);
                theme::section(ui, Icon::Terminal, "STORAGE");
                ui.add_space(3.0);
                ui.label(
                    RichText::new("SQLite · WAL · per-user path · every turn is journaled")
                        .size(9.5)
                        .color(FAINT),
                );
                if let Some(notice) = &self.state.notice {
                    ui.add_space(6.0);
                    ui.label(RichText::new(notice).size(10.0).color(AMBER));
                }
            });

        self.settings_open = open;
        if save_project {
            self.state.save_project();
        }
        if save_chat {
            self.state.save_chat_title();
        }
        if delete_project {
            self.settings_open = false;
            self.pending_delete = Some(DeleteTarget::Project);
        }
        if delete_chat {
            self.settings_open = false;
            self.pending_delete = Some(DeleteTarget::Chat);
        }
    }

    pub(crate) fn delete_modal(&mut self, ctx: &egui::Context) {
        let Some(target) = self.pending_delete else {
            return;
        };
        let mut cancel = false;
        let mut confirm = false;
        egui::Window::new("Confirm delete")
            .collapsible(false)
            .resizable(false)
            .default_width(380.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                let (title, detail) = match target {
                    DeleteTarget::Project => (
                        self.state.project_name.clone(),
                        "Deletes the project, its agents, chats, turns, and birthplace profiles.",
                    ),
                    DeleteTarget::Agent => (
                        self.state.agent_name.clone(),
                        "Chats move to another agent in this project. The last agent is kept.",
                    ),
                    DeleteTarget::Chat => (
                        self.state.chat_title_input.clone(),
                        "Deletes the chat, its turns, and its birthplace profile.",
                    ),
                };
                ui.horizontal(|ui| {
                    ui.add(icons::icon(Icon::Trash, RED, 13.0));
                    ui.label(
                        RichText::new(format!("Delete \"{title}\"?"))
                            .size(12.5)
                            .strong(),
                    );
                });
                ui.add_space(4.0);
                ui.label(RichText::new(detail).size(10.5).color(MUTED));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                    if ui.add(egui::Button::new("Delete").fill(RED)).clicked() {
                        confirm = true;
                    }
                });
            });
        if confirm {
            self.pending_delete = None;
            match target {
                DeleteTarget::Project => self.state.delete_project(),
                DeleteTarget::Agent => self.state.delete_agent(),
                DeleteTarget::Chat => self.state.delete_chat(),
            }
        } else if cancel {
            self.pending_delete = None;
        }
    }
}
