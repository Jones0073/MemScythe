pub mod error;
pub mod process;
pub mod region;

mod platform;

pub use error::{Error, Result};
pub use process::{Pid, ProcessMemory};
pub use region::{Address, MemoryMapRegion, RegionPermissions};

#[cfg(target_os = "linux")]
pub use platform::linux::LinuxProcess as NativeProcess;

#[cfg(target_os = "windows")]
pub use platform::windows::WindowsProcess as NativeProcess;
