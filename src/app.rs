use eframe::{App, egui::CentralPanel};

use crate::{
    components::{exit_button::ExitButton, scene_switch_button::SceneSwitchButton},
    scenes::Scene,
};
#[derive(Default)]
pub struct Application {
    current_scene: Scene,
}

impl App for Application {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(ExitButton::new());
                let to_about = SceneSwitchButton::new("About".to_string());
                let to_home = SceneSwitchButton::new("Home".to_string());

                if ui
                    .add(to_about.create())
                    .on_hover_cursor(eframe::egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    self.current_scene = Scene::About
                }

                if ui
                    .add(to_home.create())
                    .on_hover_cursor(eframe::egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    self.current_scene = Scene::Home
                }
            });
            self.current_scene.render(ui);
        });
    }
}
