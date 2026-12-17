//! Code shared by the Velopack binaries: the error type, zip extraction, process and path helpers.

#[macro_use]
extern crate log;

pub mod error;
pub mod fastzip;
pub mod runtime_arch;

mod util_common;
pub use util_common::*;

#[cfg(target_os = "windows")]
pub mod known_path;
#[cfg(target_os = "windows")]
mod win_path;
#[cfg(target_os = "windows")]
pub use win_path::*;

#[cfg(target_os = "windows")]
mod util_windows;
#[cfg(target_os = "windows")]
pub use util_windows::*;

#[cfg(target_os = "macos")]
mod util_osx;
#[cfg(target_os = "macos")]
pub use util_osx::*;

#[cfg(target_os = "linux")]
mod util_linux;
#[cfg(target_os = "linux")]
pub use util_linux::*;
