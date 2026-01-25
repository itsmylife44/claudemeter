use super::*;

#[test]
fn test_default_settings() {
    let settings = AppSettings::default();
    assert!(!settings.start_on_login);
    assert_eq!(settings.refresh_interval_seconds, 300);
    assert!(settings.show_notifications);
    assert!(!settings.persistent_popover);
    assert!(!settings.compact_view);
}

#[test]
fn test_refresh_interval_minutes() {
    let settings = AppSettings {
        refresh_interval_seconds: 600,
        ..Default::default()
    };
    assert_eq!(settings.refresh_interval_minutes(), 10);
}

#[test]
fn test_set_refresh_interval_minutes() {
    let mut settings = AppSettings::default();
    settings.set_refresh_interval_minutes(10);
    assert_eq!(settings.refresh_interval_seconds, 600);
}

#[test]
fn test_settings_serialization() {
    let settings = AppSettings {
        start_on_login: true,
        refresh_interval_seconds: 120,
        show_notifications: false,
        persistent_popover: true,
        compact_view: true,
    };

    let json = serde_json::to_string(&settings).unwrap();
    let deserialized: AppSettings = serde_json::from_str(&json).unwrap();

    assert!(deserialized.start_on_login);
    assert_eq!(deserialized.refresh_interval_seconds, 120);
    assert!(!deserialized.show_notifications);
    assert!(deserialized.persistent_popover);
    assert!(deserialized.compact_view);
}
