use {
    crate::app::{message::Message, screen::Screen, state::State},
    iced::{
        Element, Length,
        widget::{button, column, row, scrollable, space, text},
    },
};

pub fn settings_view(state: &State) -> Element<'_, Message> {
    column![
        scrollable(text("Settings"))
            .width(Length::Fill)
            .height(Length::Fill),
        row![
            button("Back").on_press(Message::ChangeScreen(Screen::Main)),
            space().width(Length::Fill),
            button("Apply")
        ]
    ]
    .padding(6)
    .spacing(6)
    .into()
}
