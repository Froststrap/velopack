use std::{os::windows::process::CommandExt, path::Path, process::Command as Process};
use velopack_shared::error::Result;

pub fn register_intent_to_delete_self(delay_seconds: usize, root_dir: &Path) -> Result<()> {
    info!("Scheduling removal of install directory...");
    let root_str = root_dir.to_string_lossy().to_string();
    // The delay lets us exit before the rmdir. ping waits ~1s between echos and, unlike choice/timeout, needs no
    // console input: we're often started without one (Apps & Features, a test host), and with CREATE_NO_WINDOW
    // neither our stdin nor CON is readable, so choice failed at once and the rmdir raced our own exit.
    let command = format!("ping -n {} 127.0.0.1 >nul & rmdir /s /q \"{}\"", delay_seconds + 1, root_str);
    info!("Running: cmd.exe /C {}", command);

    let parent_dir = root_dir.parent().unwrap_or(root_dir);

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    Process::new("cmd.exe")
        .arg("/C")
        .raw_arg(command)
        .current_dir(parent_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    Ok(())
}
