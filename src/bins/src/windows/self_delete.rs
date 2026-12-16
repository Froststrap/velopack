use crate::shared::error::Result;
use std::{os::windows::process::CommandExt, path::Path, process::Command as Process};

pub fn register_intent_to_delete_self(delay_seconds: usize, root_dir: &Path) -> Result<()> {
    info!("Scheduling removal of install directory...");
    let root_str = root_dir.to_string_lossy().to_string();
    // choice reads its stdin, which is inherited from whoever started us. When that isn't a console (Apps & Features,
    // a service, a test host with stdin redirected) it fails at once with "The file is either empty or does not contain
    // the valid choices", so the rmdir races our own exit. CREATE_NO_WINDOW still gives cmd a (hidden) console, so
    // read from that instead.
    let command = format!("choice /C Y /N /D Y /T {} <CON & rmdir /s /q \"{}\"", delay_seconds, root_str);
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
