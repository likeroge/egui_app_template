#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod components;
mod scenes;
mod styles;

use eframe::{NativeOptions, egui::vec2, run_native};

use crate::app::Application;

fn main() {
    let mut options = NativeOptions::default();
    options.viewport = options
        .viewport
        .with_inner_size(vec2(600.0, 600.0))
        .with_maximize_button(false)
        .with_resizable(false);

    let application = Application::default();
    let boxed_application = Box::new(application);

    // run_native("App name", options, Box::new(|_cc| Ok(boxed_application)))
    run_native(
        "App name",
        options,
        Box::new(|_cc| {
            styles::apply(&_cc.egui_ctx);
            Ok(boxed_application)
        }),
    )
    .expect("Could not start application");
}
