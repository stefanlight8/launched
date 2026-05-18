use iced::{
    Background, Border, Shadow,
    overlay::menu::{Catalog, Style},
    theme::palette::deviate,
};

use crate::gui::theme::Theme;

pub struct Menu;

impl Catalog for Theme {
    type Class<'a> = Menu;

    fn default<'a>() -> <Self as Catalog>::Class<'a> {
        Menu
    }

    fn style(&self, class: &<Self as Catalog>::Class<'_>) -> Style {
        Style {
            background: Background::Color(deviate(self.background, 0.10)),
            text_color: self.text,
            border: Border {
                radius: self.radius,
                ..Default::default()
            },
            shadow: Shadow::default(),
            selected_background: Background::Color(deviate(self.background, 0.15)),
            selected_text_color: self.text,
        }
    }
}
