use eframe::egui::{
    self, Color32, CornerRadius, FontDefinitions, Margin, Stroke, Style, Vec2, Visuals,
};

/// Глобальная тема (цвета, скругления и т.п.)
pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts()); // свои шрифты (по желанию)
    ctx.set_global_style(style());
}

fn style() -> Style {
    let mut style = Style::default();

    // --- Общие настройки ---
    style.spacing.item_spacing = Vec2::new(10.0, 8.0); // отступы между виджетами
    style.spacing.button_padding = Vec2::new(14.0, 6.0); // внутренние отступы кнопок
    style.spacing.window_margin = Margin::symmetric(12, 10); // поля внутри панелей

    // --- Визуал: тёмная или светлая база ---
    style.visuals = Visuals::dark();
    style.visuals.panel_fill = Color32::DARK_GRAY;
    style.visuals.window_fill = Color32::from_rgb(32, 34, 42);
    style.visuals.window_corner_radius = CornerRadius::same(10);
    style.visuals.menu_corner_radius = CornerRadius::same(8);

    // Выделение текста и курсор выделения
    style.visuals.selection.bg_fill = Color32::GRAY;
    style.visuals.selection.stroke = Stroke::new(1.0, Color32::YELLOW);

    // --- Стиль виджетов по состояниям ---
    // (в egui виджеты имеют 5 состояний: inactive, hovered, active, open, noninteractive)
    let base = &mut style.visuals.widgets;

    base.inactive.bg_fill = Color32::GRAY;
    base.inactive.fg_stroke = Stroke::new(1.0, Color32::YELLOW);

    base.hovered.bg_fill = Color32::from_rgb(60, 64, 78);
    base.hovered.fg_stroke = Stroke::new(1.0, Color32::from_rgb(255, 255, 255));

    base.active.bg_fill = Color32::from_rgb(64, 120, 255);
    base.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);

    style.visuals.override_text_color = Some(Color32::YELLOW);

    style
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();

    // fonts.font_data.insert(
    //     "roboto".into(),
    //     std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
    //         "../assets/Roboto-Regular.ttf"
    //     ))),
    // );
    //
    //     fonts
    //         .families
    //         .entry(FontFamily::Proportional)
    //         .or_default()
    //         .insert(0, "roboto".into());

    fonts
}
