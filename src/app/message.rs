use crate::app::screen::Screen;

#[derive(Clone)]
pub enum Message {
    AccountSelected(String),
    VersionSelected(String),
    LanguageSelected(String),
    ChangeScreen(Screen),
}
