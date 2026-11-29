use eframe::egui::{self, Button, Color32, RichText, Stroke, Ui, Vec2};

pub struct SceneSwitchButton {
    min_width: f32,
    min_height: f32,
    title: String,
}

impl SceneSwitchButton {
    pub fn new(title: String) -> Self {
        // Значения по умолчанию
        Self {
            min_width: 52.0,
            min_height: 30.0,
            title: title,
        }
    }

    // Можно менять размеры при создании, если нужно
    pub fn size(&mut self, width: f32, height: f32) -> &mut Self {
        self.min_width = width;
        self.min_height = height;
        self
    }
    // pub fn create(self) -> Button<'static> {
    pub fn create<'a>(&self) -> Button<'a> {
        let button = Button::new(RichText::new(&self.title).color(Color32::RED))
            .min_size(Vec2::new(self.min_width, self.min_height))
            .stroke(Stroke::new(2.0, Color32::RED))
            .fill(Color32::TRANSPARENT);

        button
    }
}
