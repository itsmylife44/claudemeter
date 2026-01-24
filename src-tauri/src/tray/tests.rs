use super::*;

#[test]
fn test_tray_manager_new() {
    let manager = TrayManager::new();
    assert_eq!(manager.percentage(), 0);
    assert_eq!(manager.color(), IconColor::Green);
}

#[test]
fn test_tray_manager_default() {
    let manager = TrayManager::default();
    assert_eq!(manager.percentage(), 0);
    assert_eq!(manager.color(), IconColor::Green);
}

#[test]
fn test_tray_manager_update() {
    let mut manager = TrayManager::new();
    manager.update(75, IconColor::Orange);
    assert_eq!(manager.percentage(), 75);
    assert_eq!(manager.color(), IconColor::Orange);
}

#[test]
fn test_tray_manager_update_multiple() {
    let mut manager = TrayManager::new();

    manager.update(50, IconColor::Green);
    assert_eq!(manager.percentage(), 50);
    assert_eq!(manager.color(), IconColor::Green);

    manager.update(85, IconColor::Orange);
    assert_eq!(manager.percentage(), 85);
    assert_eq!(manager.color(), IconColor::Orange);

    manager.update(95, IconColor::Red);
    assert_eq!(manager.percentage(), 95);
    assert_eq!(manager.color(), IconColor::Red);
}

#[test]
fn test_main_window_label() {
    assert_eq!(MAIN_WINDOW_LABEL, "main");
}
