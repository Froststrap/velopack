//! Windows install and uninstall: shortcuts, registry entries, runtime prerequisites and the splash screen.
//! Only `setup_errors` exists on other platforms (its strings are tested everywhere).

#[cfg(target_os = "windows")]
#[macro_use]
extern crate log;

use velopack_l18n as dialogs;

pub mod setup_errors;

#[cfg(target_os = "windows")]
mod install;
#[cfg(target_os = "windows")]
pub use install::*;
#[cfg(target_os = "windows")]
mod uninstall;
#[cfg(target_os = "windows")]
pub use uninstall::*;

#[cfg(target_os = "windows")]
pub mod mitigate;
#[cfg(target_os = "windows")]
pub mod prerequisite;
#[cfg(target_os = "windows")]
pub mod registry;
#[cfg(target_os = "windows")]
pub mod runtimes;
#[cfg(target_os = "windows")]
pub mod splash;
#[cfg(target_os = "windows")]
pub mod webview2;

#[cfg(target_os = "windows")]
mod self_delete;
#[cfg(target_os = "windows")]
pub use self_delete::*;
#[cfg(target_os = "windows")]
mod shortcuts;
#[cfg(target_os = "windows")]
pub use shortcuts::*;
#[cfg(target_os = "windows")]
mod util;
#[cfg(target_os = "windows")]
pub use util::*;
