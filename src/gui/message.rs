use crate::{
    gui::tabs::{TabId, galnet::GalnetMessage, settings::SettingsMessage},
    product::Product,
};

#[derive(Debug, Clone)]
pub enum Message {
    Galnet(GalnetMessage),
    Settings(SettingsMessage),
    SelectProduct(Product),
    SelectTab(TabId),
}
