use iced::{
    Background, Border,
    theme::palette::deviate,
    widget::pick_list::{Catalog, Status, Style},
};

use crate::gui::theme::Theme;

pub struct PickList;

impl Catalog for Theme {
    type Class<'a> = PickList;

    fn default<'a>() -> <Self as Catalog>::Class<'a> {
        PickList
    }

    fn style(&self, class: &<Self as Catalog>::Class<'_>, status: Status) -> Style {
        Style {
            text_color: self.text,
            placeholder_color: deviate(self.text, 0.50),
            handle_color: deviate(self.background, 0.35),
            background: Background::Color(deviate(self.background, 0.10)),
            border: Border {
                radius: self.radius,
                ..Default::default()
            },
        }
    }
}
