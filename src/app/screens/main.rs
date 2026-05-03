use {
    crate::app::{message::Message, screen::Screen, state::State},
    iced::{
        Element, Length,
        widget::{button, checkbox, column, pick_list, row, scrollable, text},
    },
};

pub fn main_view(state: &State) -> Element<'_, Message> {
    let accounts = vec!["stefanlight".to_string(), "Add account".to_string()];
    let account = Some("stefanlight".to_string());

    let versions = vec![
        "Elite Dangerous: Odyssey (Live)".to_string(),
        "Settings".to_string(),
    ];
    let version = Some("Elite Dangerous: Odyssey (Live)".to_string());

    let languages = vec!["English".to_string()];
    let language = Some("English".to_string());

    column![
        scrollable(
            column![
                text("Accounts").style(text::secondary),
                row![
                    pick_list(accounts, account, Message::AccountSelected).width(Length::Fill),
                    button("+"),
                    button("-").style(button::danger)
                ]
                .spacing(6),
                text("Language").style(text::secondary),
                pick_list(languages, language, Message::LanguageSelected).width(Length::Fill),
            ]
            .spacing(6),
        )
        .height(Length::Fill),
        pick_list(versions, version, Message::VersionSelected).width(Length::Fill),
        text("Updates").style(text::secondary),
        "Current version: 4.3.3.0",
        button("Check for updates"),
        text("Game").style(text::secondary),
        row![
            button("Settings")
                .on_press(Message::ChangeScreen(Screen::Settings))
                .width(Length::Fill),
            button("Play").width(Length::Fill)
        ]
        .width(Length::Fill)
        .spacing(6),
        row![
            checkbox(state.close_launcher_after_start),
            "Close launcher after start"
        ]
        .spacing(6),
    ]
    .padding(6)
    .spacing(6)
    .into()
}
