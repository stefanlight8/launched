use {
    crate::gui::{element::Element, tabs::Tab},
    iced_aw::TabLabel,
};

pub struct Settings;

#[derive(Debug, Clone)]
pub enum SettingsMessage {}

impl Settings {
    pub fn new() -> Settings {
        Settings
    }
}

impl Tab for Settings {
    type Message = SettingsMessage;

    fn title(&self) -> String {
        "Settings".to_string()
    }

    fn tab_label(&self) -> TabLabel {
        TabLabel::Text(self.title())
    }

    fn content(&self) -> Element<'_, Self::Message> {
        "Settings".into()
    }
}
