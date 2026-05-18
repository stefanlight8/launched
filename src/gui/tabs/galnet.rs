use {
    crate::gui::{element::Element, tabs::Tab},
    iced_aw::TabLabel,
};

pub struct Galnet;

#[derive(Debug, Clone)]
pub enum GalnetMessage {}

impl Galnet {
    pub fn new() -> Galnet {
        Galnet
    }
}

impl Tab for Galnet {
    type Message = GalnetMessage;

    fn title(&self) -> String {
        "GalNet".to_string()
    }

    fn tab_label(&self) -> TabLabel {
        TabLabel::Text(self.title())
    }

    fn content(&self) -> Element<'_, Self::Message> {
        "GalNet".into()
    }
}
