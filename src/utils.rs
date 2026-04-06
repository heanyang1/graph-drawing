use raylib::prelude::*;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Settings {
    pub ui_font_size: Option<i32>,
    pub node_label_font_size: Option<i32>,
    pub node_radius: Option<f32>,
    pub edge_thickness: Option<f32>,
    pub is_dark_mode: Option<bool>,
    pub is_show_number: Option<bool>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            ui_font_size: Some(16),
            node_label_font_size: Some(16),
            node_radius: Some(30.0),
            edge_thickness: Some(2.0),
            is_dark_mode: Some(true),
            is_show_number: Some(true),
        }
    }
}

pub fn load_settings(path: &str) -> std::io::Result<Settings> {
    let content = std::fs::read_to_string(path)?;
    let settings: Settings = serde_json::from_str(&content)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    Ok(settings)
}

pub fn point_to_line_distance(point: Vector2, line_start: Vector2, line_end: Vector2) -> f32 {
    let dx = line_end.x - line_start.x;
    let dy = line_end.y - line_start.y;
    let length_sq = dx * dx + dy * dy;

    if length_sq < 0.0001 {
        let diff = Vector2 {
            x: point.x - line_start.x,
            y: point.y - line_start.y,
        };
        return (diff.x * diff.x + diff.y * diff.y).sqrt();
    }

    let t = ((point.x - line_start.x) * dx + (point.y - line_start.y) * dy) / length_sq;
    let t = t.clamp(0.0, 1.0);

    let closest_x = line_start.x + t * dx;
    let closest_y = line_start.y + t * dy;

    let dist_x = point.x - closest_x;
    let dist_y = point.y - closest_y;
    (dist_x * dist_x + dist_y * dist_y).sqrt()
}

pub fn color_to_hex(color: Color) -> String {
    format!("{:02X}{:02X}{:02X}", color.r, color.g, color.b)
}

pub fn hex_to_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    Color { r, g, b, a: 255 }
}

pub fn invert_color(color: Color) -> Color {
    Color::new(255 - color.r, 255 - color.g, 255 - color.b, color.a)
}
