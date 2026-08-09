use eframe::{App, egui::CentralPanel};

use crate::{components::exit_button::ExitButton, scenes::Scene};

#[derive(Default)]
pub struct Application {
    current_scene: Scene,
}

impl App for Application {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        CentralPanel::default().show(ui, |ui| {
            ui.add(ExitButton::new());
            self.current_scene.render(ui);
        });
    }
}
