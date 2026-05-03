#[cfg(target_os = "windows")]
mod native;

#[cfg(not(target_os = "windows"))]
mod crossover;

pub trait Environment {}
