use image::{ImageBuffer, Rgba, RgbaImage};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconColor {
    Green,
    Orange,
    Red,
}

impl IconColor {
    pub fn to_rgba(&self) -> Rgba<u8> {
        match self {
            IconColor::Green => Rgba([34, 197, 94, 255]),
            IconColor::Orange => Rgba([245, 158, 11, 255]),
            IconColor::Red => Rgba([239, 68, 68, 255]),
        }
    }

    pub fn from_percentage(percentage: u8) -> Self {
        match percentage {
            0..=69 => IconColor::Green,
            70..=90 => IconColor::Orange,
            _ => IconColor::Red,
        }
    }
}

#[cfg(target_os = "macos")]
pub fn generate_icon(percentage: u8, _color: IconColor) -> Vec<u8> {
    generate_macos_template_icon(percentage)
}

#[cfg(target_os = "windows")]
pub fn generate_icon(percentage: u8, color: IconColor) -> Vec<u8> {
    generate_windows_icon(percentage, color)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn generate_icon(percentage: u8, color: IconColor) -> Vec<u8> {
    generate_colored_ring_icon(22, percentage, color)
}

fn generate_macos_template_icon(percentage: u8) -> Vec<u8> {
    let size = 22u32;
    let mut img: RgbaImage = ImageBuffer::new(size, size);

    let center = size as f32 / 2.0;
    let outer_radius = (size as f32 / 2.0) - 1.0;
    let inner_radius = outer_radius - 3.0;
    let stroke_width = 2.5;

    let bg_color = Rgba([0, 0, 0, 80]);
    let fg_color = Rgba([0, 0, 0, 255]);

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let distance = (dx * dx + dy * dy).sqrt();

            if distance >= inner_radius && distance <= outer_radius {
                img.put_pixel(x, y, bg_color);
            }
        }
    }

    let angle_end = (percentage as f32 / 100.0) * std::f32::consts::PI * 2.0;
    let start_angle = -std::f32::consts::PI / 2.0;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let distance = (dx * dx + dy * dy).sqrt();

            let ring_center = (outer_radius + inner_radius) / 2.0;
            let ring_width = stroke_width;

            if (distance - ring_center).abs() <= ring_width {
                let mut angle = dy.atan2(dx);

                if angle < start_angle {
                    angle += std::f32::consts::PI * 2.0;
                }

                let normalized_angle = angle - start_angle;

                if normalized_angle <= angle_end {
                    img.put_pixel(x, y, fg_color);
                }
            }
        }
    }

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

fn generate_colored_ring_icon(size: u32, percentage: u8, color: IconColor) -> Vec<u8> {
    let mut img: RgbaImage = ImageBuffer::new(size, size);

    let center = size as f32 / 2.0;
    let outer_radius = (size as f32 / 2.0) - 1.0;
    let inner_radius = outer_radius - 3.0;
    let stroke_width = 2.5;

    let bg_color = Rgba([63, 63, 90, 255]);
    let fg_color = color.to_rgba();

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let distance = (dx * dx + dy * dy).sqrt();

            if distance >= inner_radius && distance <= outer_radius {
                img.put_pixel(x, y, bg_color);
            }
        }
    }

    let angle_end = (percentage as f32 / 100.0) * std::f32::consts::PI * 2.0;
    let start_angle = -std::f32::consts::PI / 2.0;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let distance = (dx * dx + dy * dy).sqrt();

            let ring_center = (outer_radius + inner_radius) / 2.0;
            let ring_width = stroke_width;

            if (distance - ring_center).abs() <= ring_width {
                let mut angle = dy.atan2(dx);

                if angle < start_angle {
                    angle += std::f32::consts::PI * 2.0;
                }

                let normalized_angle = angle - start_angle;

                if normalized_angle <= angle_end {
                    img.put_pixel(x, y, fg_color);
                }
            }
        }
    }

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

#[cfg(target_os = "windows")]
fn generate_windows_icon(percentage: u8, color: IconColor) -> Vec<u8> {
    let sizes = [16u32, 32, 48];
    let mut ico_data = Vec::new();

    ico_data.extend_from_slice(&[0, 0]);
    ico_data.extend_from_slice(&[1, 0]);
    ico_data.extend_from_slice(&(sizes.len() as u16).to_le_bytes());

    let mut image_data_list: Vec<Vec<u8>> = Vec::new();
    let mut offset = 6 + (sizes.len() * 16);

    for &size in &sizes {
        let png_bytes = generate_colored_ring_icon(size, percentage, color);

        ico_data.push(if size >= 256 { 0 } else { size as u8 });
        ico_data.push(if size >= 256 { 0 } else { size as u8 });
        ico_data.push(0);
        ico_data.push(0);
        ico_data.extend_from_slice(&[1, 0]);
        ico_data.extend_from_slice(&[32, 0]);
        ico_data.extend_from_slice(&(png_bytes.len() as u32).to_le_bytes());
        ico_data.extend_from_slice(&(offset as u32).to_le_bytes());

        offset += png_bytes.len();
        image_data_list.push(png_bytes);
    }

    for img_data in image_data_list {
        ico_data.extend(img_data);
    }

    ico_data
}
