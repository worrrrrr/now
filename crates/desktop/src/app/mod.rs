//! Native egui shell for `now`. Layout follows the audited reference:
//! left tree, two-row header, centered transcript and composer, right dock.
//!
//! The whole shell lives in the library so headless tests can drive it with
//! `egui_kittest` instead of a real window.

use crate::AppState;
use eframe::egui;

mod chat;
mod composer;
pub mod icons;
mod inspector;
mod modals;
mod sidebar;
mod theme;
pub mod tokens;

use icons::Icon;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MainTab {
    Chat,
    Trajectory,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum InspectorTab {
    Agent,
    Route,
    Place,
    Tools,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeleteTarget {
    Project,
    Agent,
    Chat,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DomainFilter {
    All,
    Calc,
    Astro,
}

pub struct NowApp {
    state: AppState,
    pending_delete: Option<DeleteTarget>,
    main_tab: MainTab,
    inspector_tab: InspectorTab,
    sidebar_open: bool,
    inspector_open: bool,
    settings_open: bool,
    search_open: bool,
    search: String,
    add_open: bool,
    filter: DomainFilter,
    trajectory_search: String,
    scroll_to_turn: Option<usize>,
}

/// Fonts and image loaders shared by the real window and the headless harness.
pub fn install(ctx: &egui::Context) {
    theme::install_fonts(ctx);
    egui_extras::install_image_loaders(ctx);
}

pub fn run() -> eframe::Result {
    std::thread::spawn(now_geo::warm);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 820.0])
            .with_min_inner_size([980.0, 640.0])
            .with_icon(app_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "now",
        options,
        Box::new(|cc| {
            install(&cc.egui_ctx);
            Ok(Box::new(NowApp::new()))
        }),
    )
}

fn app_icon() -> std::sync::Arc<egui::IconData> {
    let image = image::load_from_memory(include_bytes!("../../assets/icon.png"))
        .expect("bundled icon is a valid png")
        .to_rgba8();
    let (width, height) = image.dimensions();
    std::sync::Arc::new(egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}

impl Default for NowApp {
    fn default() -> Self {
        Self::new()
    }
}

impl NowApp {
    pub fn new() -> Self {
        Self::with_state(AppState::new())
    }

    /// Build the shell over an existing state, used by headless tests.
    pub fn headless(state: AppState) -> Self {
        Self::with_state(state)
    }

    fn with_state(state: AppState) -> Self {
        Self {
            state,
            pending_delete: None,
            main_tab: MainTab::Chat,
            inspector_tab: InspectorTab::Agent,
            sidebar_open: true,
            inspector_open: true,
            settings_open: false,
            search_open: false,
            search: String::new(),
            add_open: false,
            filter: DomainFilter::All,
            trajectory_search: String::new(),
            scroll_to_turn: None,
        }
    }

    pub fn state(&self) -> &AppState {
        &self.state
    }

    /// Which conversation view is active, for headless assertions.
    pub fn active_view(&self) -> &'static str {
        match self.main_tab {
            MainTab::Chat => "chat",
            MainTab::Trajectory => "trajectory",
        }
    }

    /// A turn that the transcript still has to scroll into view.
    pub fn pending_scroll(&self) -> Option<usize> {
        self.scroll_to_turn
    }

    /// Draw one frame. `eframe` calls this through the `App` impl; tests call it
    /// directly inside a kittest harness.
    pub fn draw(&mut self, root: &mut egui::Ui) {
        root.ctx().set_visuals(theme::visuals());
        if self.sidebar_open {
            self.sidebar(root);
        }
        if self.inspector_open {
            self.inspector(root);
        }
        self.header(root);

        egui::Panel::bottom("composer")
            .frame(egui::Frame::new().fill(theme::BG))
            .show(root, |ui| {
                self.composer(ui);
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::BG))
            .show(root, |ui| {
                self.conversation(ui);
            });

        let ctx = root.ctx().clone();
        self.settings_modal(&ctx);
        self.delete_modal(&ctx);
    }

    fn header(&mut self, root: &mut egui::Ui) {
        egui::Panel::top("header")
            .exact_size(76.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(16, 0)),
            )
            .show(root, |ui| {
                ui.add_space(9.0);
                ui.horizontal(|ui| {
                    if !self.sidebar_open
                        && theme::icon_button(
                            ui,
                            Icon::PanelLeft,
                            theme::MUTED,
                            14.0,
                            "Open sidebar",
                        )
                        .clicked()
                    {
                        self.sidebar_open = true;
                    }
                    ui.label(
                        egui::RichText::new(self.state.chat_title())
                            .size(13.5)
                            .strong()
                            .color(theme::TEXT),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add(icons::icon(Icon::CircleDot, theme::GREEN, 10.0));
                        ui.label(
                            egui::RichText::new("Direct mode")
                                .size(10.5)
                                .color(theme::MUTED),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::icon_button(
                            ui,
                            Icon::PanelRight,
                            theme::MUTED,
                            14.0,
                            "Toggle inspector",
                        )
                        .clicked()
                        {
                            self.inspector_open = !self.inspector_open;
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("···").size(15.0).color(theme::MUTED),
                                )
                                .frame(false),
                            )
                            .on_hover_text("Workspace settings")
                            .clicked()
                        {
                            self.settings_open = true;
                        }
                    });
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if theme::tab(ui, "Chat", self.main_tab == MainTab::Chat).clicked() {
                        self.main_tab = MainTab::Chat;
                    }
                    if theme::tab(ui, "Trajectory", self.main_tab == MainTab::Trajectory).clicked()
                    {
                        self.main_tab = MainTab::Trajectory;
                    }
                });
            });
    }

    fn conversation(&mut self, ui: &mut egui::Ui) {
        match self.main_tab {
            MainTab::Chat => self.transcript(ui),
            MainTab::Trajectory => self.trajectory(ui),
        }
    }
}

impl eframe::App for NowApp {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(root);
    }
}
