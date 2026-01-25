use super::*;

#[test]
fn test_generate_icon_returns_valid_bytes() {
    let bytes = generate_icon(50, IconColor::Green);
    assert!(!bytes.is_empty());
}

#[test]
fn test_icon_color_green() {
    let rgba = IconColor::Green.to_rgba();
    // Tailwind green-500: #22c55e
    assert_eq!(rgba[0], 34);
    assert_eq!(rgba[1], 197);
    assert_eq!(rgba[2], 94);
    assert_eq!(rgba[3], 255);
}

#[test]
fn test_icon_color_orange() {
    let rgba = IconColor::Orange.to_rgba();
    // Tailwind amber-500: #f59e0b
    assert_eq!(rgba[0], 245);
    assert_eq!(rgba[1], 158);
    assert_eq!(rgba[2], 11);
    assert_eq!(rgba[3], 255);
}

#[test]
fn test_icon_color_red() {
    let rgba = IconColor::Red.to_rgba();
    // Tailwind red-500: #ef4444
    assert_eq!(rgba[0], 239);
    assert_eq!(rgba[1], 68);
    assert_eq!(rgba[2], 68);
    assert_eq!(rgba[3], 255);
}

#[test]
fn test_icon_color_from_percentage_green() {
    assert_eq!(IconColor::from_percentage(0), IconColor::Green);
    assert_eq!(IconColor::from_percentage(50), IconColor::Green);
    assert_eq!(IconColor::from_percentage(69), IconColor::Green);
}

#[test]
fn test_icon_color_from_percentage_orange() {
    assert_eq!(IconColor::from_percentage(70), IconColor::Orange);
    assert_eq!(IconColor::from_percentage(80), IconColor::Orange);
    assert_eq!(IconColor::from_percentage(90), IconColor::Orange);
}

#[test]
fn test_icon_color_from_percentage_red() {
    assert_eq!(IconColor::from_percentage(91), IconColor::Red);
    assert_eq!(IconColor::from_percentage(100), IconColor::Red);
}

#[cfg(target_os = "macos")]
#[test]
fn test_macos_icon_is_png() {
    let bytes = generate_icon(50, IconColor::Green);
    assert!(bytes.len() > 8);
    assert_eq!(
        &bytes[0..8],
        &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]
    );
}

#[cfg(target_os = "windows")]
#[test]
fn test_windows_icon_is_ico() {
    let bytes = generate_icon(50, IconColor::Green);
    assert!(bytes.len() > 4);
    assert_eq!(&bytes[0..4], &[0x00, 0x00, 0x01, 0x00]);
}

#[test]
fn test_generate_icon_different_percentages() {
    let bytes_0 = generate_icon(0, IconColor::Green);
    let bytes_50 = generate_icon(50, IconColor::Green);
    let bytes_100 = generate_icon(100, IconColor::Red);

    assert!(!bytes_0.is_empty());
    assert!(!bytes_50.is_empty());
    assert!(!bytes_100.is_empty());
}
