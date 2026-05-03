use {
    crate::app::{
        message::Message,
        screen::Screen,
        screens::{main::main_view, settings::settings_view},
    },
    iced::{Element, Task, Theme, widget::text},
};

pub struct State {
    screen: Screen,
    pub close_launcher_after_start: bool,
}

impl State {
    pub fn new() -> Self {
        Self {
            screen: Screen::Main,
            close_launcher_after_start: false,
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ChangeScreen(screen) => self.screen = screen,
            _ => (),
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        match self.screen {
            Screen::Main => main_view(self),
            Screen::Settings => settings_view(self),
            _ => text("not implemented").into(),
        }
    }
}
