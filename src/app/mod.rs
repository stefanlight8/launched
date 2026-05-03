mod message;
mod screen;
mod screens;
mod state;

use {
    iced::{Result, Size, application, window::Settings},
    state::State,
};

pub fn run() -> Result {
    let default_size = Size {
        width: 400f32,
        height: 400f32,
    };

    application(State::new, State::update, State::view)
        .theme(State::theme)
        .window(Settings {
            size: default_size,
            min_size: Some(default_size),
            ..Default::default()
        })
        .title("launched")
        .run()
}
