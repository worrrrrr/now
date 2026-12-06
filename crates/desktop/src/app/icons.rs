//! Lucide SVG icons and the Material folder icon for the native UI.

use eframe::egui::{self, Color32, Image, Vec2};

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)] // The enum is the available icon set; not every variant is used yet.
pub enum Icon {
    ArrowUp,
    Calculator,
    Check,
    ChevronDown,
    ChevronRight,
    CircleDot,
    Command,
    Copy,
    File,
    Folder,
    FolderPlus,
    Grid2x2,
    MapPin,
    MessageSquare,
    Minus,
    Orbit,
    PanelLeft,
    PanelRight,
    Plus,
    Route,
    Search,
    Send,
    Settings,
    Sparkles,
    SquareFunction,
    Terminal,
    Trash,
    Wrench,
    X,
}

pub fn icon(which: Icon, tint: Color32, size: f32) -> Image<'static> {
    Image::new(source(which))
        .fit_to_exact_size(Vec2::splat(size))
        .tint(tint)
}

/// Material Icon Theme folder, already colored. Do not tint it.
pub fn folder(size: f32) -> Image<'static> {
    Image::new(egui::include_image!(
        "../../assets/icons/folder-material.svg"
    ))
    .fit_to_exact_size(Vec2::splat(size))
}

fn source(which: Icon) -> egui::ImageSource<'static> {
    match which {
        Icon::ArrowUp => egui::include_image!("../../assets/icons/arrow-up.svg"),
        Icon::Calculator => egui::include_image!("../../assets/icons/calculator.svg"),
        Icon::Check => egui::include_image!("../../assets/icons/check.svg"),
        Icon::ChevronDown => egui::include_image!("../../assets/icons/chevron-down.svg"),
        Icon::ChevronRight => egui::include_image!("../../assets/icons/chevron-right.svg"),
        Icon::CircleDot => egui::include_image!("../../assets/icons/circle-dot.svg"),
        Icon::Command => egui::include_image!("../../assets/icons/command.svg"),
        Icon::Copy => egui::include_image!("../../assets/icons/copy.svg"),
        Icon::File => egui::include_image!("../../assets/icons/file.svg"),
        Icon::Folder => egui::include_image!("../../assets/icons/folder.svg"),
        Icon::FolderPlus => egui::include_image!("../../assets/icons/folder-plus.svg"),
        Icon::Grid2x2 => egui::include_image!("../../assets/icons/grid-2x2.svg"),
        Icon::MapPin => egui::include_image!("../../assets/icons/map-pin.svg"),
        Icon::MessageSquare => egui::include_image!("../../assets/icons/message-square.svg"),
        Icon::Minus => egui::include_image!("../../assets/icons/minus.svg"),
        Icon::Orbit => egui::include_image!("../../assets/icons/orbit.svg"),
        Icon::PanelLeft => egui::include_image!("../../assets/icons/panel-left.svg"),
        Icon::PanelRight => egui::include_image!("../../assets/icons/panel-right.svg"),
        Icon::Plus => egui::include_image!("../../assets/icons/plus.svg"),
        Icon::Route => egui::include_image!("../../assets/icons/route.svg"),
        Icon::Search => egui::include_image!("../../assets/icons/search.svg"),
        Icon::Send => egui::include_image!("../../assets/icons/send.svg"),
        Icon::Settings => egui::include_image!("../../assets/icons/settings.svg"),
        Icon::Sparkles => egui::include_image!("../../assets/icons/sparkles.svg"),
        Icon::SquareFunction => egui::include_image!("../../assets/icons/square-function.svg"),
        Icon::Terminal => egui::include_image!("../../assets/icons/terminal.svg"),
        Icon::Trash => egui::include_image!("../../assets/icons/trash.svg"),
        Icon::Wrench => egui::include_image!("../../assets/icons/wrench.svg"),
        Icon::X => egui::include_image!("../../assets/icons/x.svg"),
    }
}
