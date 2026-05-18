pub mod galnet;
pub mod settings;

use {crate::gui::element::Element, iced_aw::TabLabel};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabId {
    Galnet,
    Settings,
}

pub trait Tab {
    type Message;

    fn title(&self) -> String;

    fn tab_label(&self) -> TabLabel;

    fn view(&self) -> Element<'_, Self::Message> {
        self.content().into()
    }

    fn content(&self) -> Element<'_, Self::Message>;
}
