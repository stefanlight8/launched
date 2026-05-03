mod app;
mod backend;
mod environment;
mod runtime;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    app::run()?;

    Ok(())
}
