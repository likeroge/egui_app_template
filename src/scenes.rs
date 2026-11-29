use eframe::egui;
pub mod about;
pub mod home;

#[derive(Debug, Default, PartialEq, PartialOrd)]
pub enum Scene {
    #[default]
    Home,
    About,
}

impl Scene {
    pub fn render(&self, ui: &mut egui::Ui) {
        match self {
            Scene::Home => {
                home::render_home(ui);
            }
            Scene::About => about::render_about(ui),
        }
    }
}
