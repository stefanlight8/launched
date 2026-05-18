mod app;
mod backend;
mod environment;
mod gui;
mod product;
mod runtime;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    app::gui::run()?;

    Ok(())
}
