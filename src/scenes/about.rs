use eframe::egui::{self, Color32, RichText};

pub fn render_about(ui: &mut egui::Ui) {
    let heading_text = RichText::new("About screen").color(Color32::RED).size(32.0);
    ui.heading(heading_text);
    ui.label("This is about sceen");
}
