use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub start_on_login: bool,
    pub refresh_interval_seconds: u64,
    pub show_notifications: bool,
    #[serde(default)]
    pub persistent_popover: bool,
    #[serde(default)]
    pub compact_view: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            start_on_login: false,
            refresh_interval_seconds: 300,
            show_notifications: true,
            persistent_popover: false,
            compact_view: false,
        }
    }
}

impl AppSettings {
    pub fn refresh_interval_minutes(&self) -> u64 {
        self.refresh_interval_seconds / 60
    }

    pub fn set_refresh_interval_minutes(&mut self, minutes: u64) {
        self.refresh_interval_seconds = minutes * 60;
    }
}

#[cfg(test)]
mod tests;
