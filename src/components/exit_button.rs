use eframe::egui::{self, Button, Color32, Response, RichText, Stroke, Ui, Vec2, Widget};

pub struct ExitButton {
    min_width: f32,
    min_height: f32,
}

impl ExitButton {
    pub fn new() -> Self {
        // Значения по умолчанию
        Self {
            min_width: 52.0,
            min_height: 30.0,
        }
    }

    // Можно менять размеры при создании, если нужно
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.min_width = width;
        self.min_height = height;
        self
    }
}

impl Widget for ExitButton {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.horizontal(|ui| {
            // let button = Button::new(RichText::new("Exit").color(Color32::RED))
            let button = Button::new(RichText::new("Exit"))
                .min_size(Vec2::new(self.min_width, self.min_height))
                .stroke(Stroke::new(2.0, Color32::RED))
                .fill(Color32::TRANSPARENT);

            if ui
                .add(button)
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                std::process::exit(0);
            };
        })
        .response
    }
}
