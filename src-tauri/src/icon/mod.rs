//! Icon generation module for cross-platform system tray icons.
//!
//! - macOS: Generates template PNG (monochrome, transparent) for auto dark/light mode
//! - Windows: Generates ICO with percentage baked in (16x16, 32x32, 64x64)

use image::{ImageBuffer, Rgba, RgbaImage};

#[cfg(test)]
mod tests;

/// Color variants for the icon based on usage percentage thresholds.
/// - Green: < 70% usage
/// - Orange: 70-90% usage  
/// - Red: > 90% usage
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconColor {
    Green,
    Orange,
    Red,
}

impl IconColor {
    /// Returns the RGBA color values for this icon color.
    pub fn to_rgba(&self) -> Rgba<u8> {
        match self {
            IconColor::Green => Rgba([76, 175, 80, 255]), // Material Green 500
            IconColor::Orange => Rgba([255, 152, 0, 255]), // Material Orange 500
            IconColor::Red => Rgba([244, 67, 54, 255]),   // Material Red 500
        }
    }

    /// Determines the appropriate color based on usage percentage.
    pub fn from_percentage(percentage: u8) -> Self {
        match percentage {
            0..=69 => IconColor::Green,
            70..=90 => IconColor::Orange,
            _ => IconColor::Red,
        }
    }
}

/// Generates a platform-specific icon for the system tray.
///
/// # Arguments
/// * `percentage` - The usage percentage (0-100) to display
/// * `color` - The color variant for the icon
///
/// # Returns
/// A vector of bytes representing the icon in platform-specific format:
/// - macOS: PNG bytes (template image, monochrome)
/// - Windows: ICO bytes with percentage rendered
#[cfg(target_os = "macos")]
pub fn generate_icon(percentage: u8, color: IconColor) -> Vec<u8> {
    generate_macos_icon(percentage, color)
}

#[cfg(target_os = "windows")]
pub fn generate_icon(percentage: u8, color: IconColor) -> Vec<u8> {
    generate_windows_icon(percentage, color)
}

/// Fallback for other platforms (used in tests on non-target platforms)
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn generate_icon(percentage: u8, color: IconColor) -> Vec<u8> {
    generate_macos_icon(percentage, color)
}

/// Generates a macOS template icon (PNG format).
/// Template icons are monochrome and the system handles dark/light mode.
fn generate_macos_icon(_percentage: u8, color: IconColor) -> Vec<u8> {
    let size = 22u32; // macOS menu bar icon size
    let mut img: RgbaImage = ImageBuffer::new(size, size);

    let rgba = color.to_rgba();

    // Draw a simple filled circle
    let center = size as f32 / 2.0;
    let radius = (size as f32 / 2.0) - 2.0;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let distance = (dx * dx + dy * dy).sqrt();

            if distance <= radius {
                img.put_pixel(x, y, rgba);
            }
        }
    }

    // Encode as PNG
    let mut png_bytes: Vec<u8> = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut png_bytes);
    image::ImageEncoder::write_image(
        encoder,
        img.as_raw(),
        size,
        size,
        image::ExtendedColorType::Rgba8,
    )
    .expect("Failed to encode PNG");

    png_bytes
}

/// Generates a Windows ICO icon with the percentage baked in.
#[cfg(target_os = "windows")]
fn generate_windows_icon(percentage: u8, color: IconColor) -> Vec<u8> {
    // Generate multiple sizes for ICO format
    let sizes = [16u32, 32, 64];
    let mut ico_data = Vec::new();

    // ICO header
    ico_data.extend_from_slice(&[0, 0]); // Reserved
    ico_data.extend_from_slice(&[1, 0]); // Type: 1 = ICO
    ico_data.extend_from_slice(&(sizes.len() as u16).to_le_bytes()); // Number of images

    // We'll store the image data after the directory
    let mut image_data_list: Vec<Vec<u8>> = Vec::new();
    let mut offset = 6 + (sizes.len() * 16); // Header + directory entries

    for &size in &sizes {
        let img = generate_icon_image(size, percentage, color);

        // Encode as PNG for the ICO
        let mut png_bytes: Vec<u8> = Vec::new();
        let encoder = image::codecs::png::PngEncoder::new(&mut png_bytes);
        image::ImageEncoder::write_image(
            encoder,
            img.as_raw(),
            size,
            size,
            image::ExtendedColorType::Rgba8,
        )
        .expect("Failed to encode PNG for ICO");

        // Directory entry
        ico_data.push(if size >= 256 { 0 } else { size as u8 }); // Width
        ico_data.push(if size >= 256 { 0 } else { size as u8 }); // Height
        ico_data.push(0); // Color palette
        ico_data.push(0); // Reserved
        ico_data.extend_from_slice(&[1, 0]); // Color planes
        ico_data.extend_from_slice(&[32, 0]); // Bits per pixel
        ico_data.extend_from_slice(&(png_bytes.len() as u32).to_le_bytes()); // Size
        ico_data.extend_from_slice(&(offset as u32).to_le_bytes()); // Offset

        offset += png_bytes.len();
        image_data_list.push(png_bytes);
    }

    // Append all image data
    for img_data in image_data_list {
        ico_data.extend(img_data);
    }

    ico_data
}

/// Generates an icon image of the specified size with percentage displayed.
#[cfg(target_os = "windows")]
fn generate_icon_image(size: u32, percentage: u8, color: IconColor) -> RgbaImage {
    let mut img: RgbaImage = ImageBuffer::new(size, size);

    let rgba = color.to_rgba();
    let center = size as f32 / 2.0;
    let radius = (size as f32 / 2.0) - 1.0;

    // Draw filled circle
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let distance = (dx * dx + dy * dy).sqrt();

            if distance <= radius {
                img.put_pixel(x, y, rgba);
            }
        }
    }

    if size >= 32 {
        let angle_end = (percentage as f32 / 100.0) * std::f32::consts::PI * 2.0;
        let inner_radius = radius * 0.6;

        for y in 0..size {
            for x in 0..size {
                let dx = x as f32 - center;
                let dy = y as f32 - center;
                let distance = (dx * dx + dy * dy).sqrt();
                let angle = dy.atan2(dx) + std::f32::consts::PI;

                if distance <= inner_radius && angle <= angle_end {
                    // Darken the inner portion to show progress
                    let current = img.get_pixel(x, y);
                    let darkened = Rgba([
                        (current[0] as f32 * 0.7) as u8,
                        (current[1] as f32 * 0.7) as u8,
                        (current[2] as f32 * 0.7) as u8,
                        current[3],
                    ]);
                    img.put_pixel(x, y, darkened);
                }
            }
        }
    }

    img
}
