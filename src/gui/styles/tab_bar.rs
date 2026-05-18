use iced::{Background, theme::palette::deviate};
use iced_aw::{
    card::Status,
    tab_bar::{Catalog, Style},
};

use crate::gui::theme::Theme;

pub struct TabBar;

impl Catalog for Theme {
    type Class<'a> = TabBar;

    fn default<'a>() -> Self::Class<'a> {
        TabBar
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        Style {
            tab_border_radius: self.radius,
            tab_label_border_color: self.background,
            tab_label_background: match status {
                Status::Hovered => Background::Color(deviate(self.background, 0.10)),
                Status::Selected => Background::Color(deviate(self.background, 0.15)),
                _ => Background::Color(self.background),
            },
            icon_color: self.text,
            icon_border_radius: self.radius,
            text_color: self.text,
            ..Default::default()
        }
    }
}
