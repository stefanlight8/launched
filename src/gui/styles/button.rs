use iced::{
    Background, Border, Shadow,
    theme::palette::Primary,
    widget::button::{Catalog, Status, Style},
};

use crate::gui::theme::Theme;

#[derive(Default)]
pub enum Button {
    #[default]
    Primary,
}

impl Catalog for Theme {
    type Class<'a> = Button;

    fn default<'a>() -> Self::Class<'a> {
        Button::default()
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        let primary = Primary::generate(self.primary, self.background, self.text);

        Style {
            background: Some(Background::Color(primary.base.color)),
            text_color: primary.base.text,
            border: Border {
                radius: self.radius,
                ..Default::default()
            },
            shadow: Shadow::default(),
            ..Default::default()
        }
    }
}
