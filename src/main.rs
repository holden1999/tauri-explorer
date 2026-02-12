#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod fs;
mod preview;
mod ui;

use eframe::NativeOptions;
use std::sync::Arc;
use tokio::runtime::Runtime;

fn main() -> eframe::Result {
    let rt = Arc::new(Runtime::new().expect("Failed to create Tokio runtime"));
    
    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_icon(load_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "FastFile",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(app::FastFileApp::new(cc, rt)))
        }),
    )
}

fn load_icon() -> Arc<egui::IconData> {
    // Use a simple icon for now
    Arc::new(egui::IconData::default())
}