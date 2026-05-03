mod mount;

use {mount::Mount, std::process::Command};

pub struct Runtime {
    command: Command,
    mounts: Vec<Mount>,
}
