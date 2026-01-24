use super::*;

#[test]
fn test_positioner_module_loads() {
    let _ = get_tray_position();
}

#[test]
fn test_get_default_window_position() {
    let pos = get_default_window_position();
    assert!(matches!(
        pos,
        Position::TrayBottomCenter | Position::TrayCenter
    ));
}

#[test]
fn test_tray_position_is_tray_center() {
    let pos = get_tray_position();
    assert!(matches!(pos, Position::TrayCenter));
}
