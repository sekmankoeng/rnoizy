#[cfg(any(windows, target_os = "macos"))]
pub mod desktop;

#[cfg(not(any(windows, target_os = "macos")))]
pub mod linux;
