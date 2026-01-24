pub use tauri_plugin_positioner::{Position, WindowExt};

#[cfg(test)]
mod tests;

pub fn get_tray_position() -> Position {
    Position::TrayCenter
}

#[cfg(target_os = "macos")]
pub fn get_default_window_position() -> Position {
    Position::TrayBottomCenter
}

#[cfg(target_os = "windows")]
pub fn get_default_window_position() -> Position {
    Position::TrayBottomCenter
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn get_default_window_position() -> Position {
    Position::TrayCenter
}
