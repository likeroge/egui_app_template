use eframe::egui::{self, Color32, RichText};

pub fn render_home(ui: &mut egui::Ui) {
    let heading_text = RichText::new("Home screen").color(Color32::RED).size(32.0);
    ui.heading(heading_text);
    ui.label("This is HOME sceen");
}
