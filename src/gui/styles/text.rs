use iced::widget::text::{Catalog, Style};

use crate::gui::theme::Theme;

pub struct Text;

impl Catalog for Theme {
    type Class<'a> = Text;

    fn default<'a>() -> Self::Class<'a> {
        Text
    }

    fn style(&self, item: &Self::Class<'_>) -> Style {
        Style {
            color: Some(self.text),
        }
    }
}
