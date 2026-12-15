#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![expect(rustdoc::missing_crate_level_docs)]

use std::sync::Arc;

mod app;
mod state;
mod storage;
mod style;
mod ui;

fn load_icon() -> eframe::egui::IconData {
    let icon_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("appicon.ico");

    let image = image::open(icon_path)
        .expect("failed to load app icon")
        .to_rgba8();
    let (width, height) = image.dimensions();

    eframe::egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result {
    env_logger::init();

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,

        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([350.0, 590.0])
            // width: fits the 300px-wide modals plus their frame margins
            // height: fits the keyboard shortcuts modal without clipping
            .with_min_inner_size([340.0, 360.0])
            .with_icon(Arc::new(load_icon())),

        ..Default::default()
    };

    eframe::run_native(
        "todos",
        options,
        Box::new(|cc| Ok(Box::new(app::MyApp::new(cc)))),
    )
}
