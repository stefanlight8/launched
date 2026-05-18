use iced::{
    Result, Size,
    window::{self, settings::PlatformSpecific},
};

use crate::gui::state::State;

#[cfg(target_os = "macos")]
fn platform_specific() -> PlatformSpecific {
    PlatformSpecific {
        titlebar_transparent: true,
        fullsize_content_view: false,
        ..Default::default()
    }
}

#[cfg(not(target_os = "macos"))]
fn platform_specific() -> PlatformSpecific {
    PlatformSpecific::default()
}

pub fn run() -> Result {
    iced::application(State::default, State::update, State::view)
        .window(window::Settings {
            size: Size {
                width: 500.0,
                height: 600.0,
            },
            platform_specific: platform_specific(),
            ..Default::default()
        })
        .font(include_bytes!("../../static/fonts/Sintony-Regular.ttf"))
        .font(include_bytes!("../../static/fonts/Sintony-Bold.ttf"))
        .default_font(State::default_font())
        .title("LaunchED")
        .run()
}
