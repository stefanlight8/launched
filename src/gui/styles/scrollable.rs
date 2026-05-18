use iced::{
    Background, Border, Shadow,
    theme::palette::deviate,
    widget::{
        container,
        scrollable::{self, AutoScroll, Catalog, Rail, Scroller, Status},
    },
};

use crate::gui::theme::Theme;

pub struct Scrollable;

impl Catalog for Theme {
    type Class<'a> = Scrollable;

    fn default<'a>() -> Self::Class<'a> {
        Scrollable
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> scrollable::Style {
        let rail = Rail {
            background: None,
            border: Border::default(),
            scroller: Scroller {
                background: Background::Color(deviate(self.background, 0.35)),
                border: Border {
                    width: 5.0,
                    radius: self.radius,
                    ..Default::default()
                },
            },
        };

        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            auto_scroll: AutoScroll {
                background: Background::Color(deviate(self.background, 0.35)),
                border: Border::default(),
                shadow: Shadow::default(),
                icon: self.text,
            },
            gap: None,
        }
    }
}
