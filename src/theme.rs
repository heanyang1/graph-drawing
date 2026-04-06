use raylib::prelude::*;

pub fn get_bg_color(is_dark: bool) -> Color {
    if is_dark {
        Color::new(30, 30, 30, 255)
    } else {
        Color::new(220, 220, 220, 255)
    }
}

pub fn get_toolbar_bg_color(is_dark: bool) -> Color {
    if is_dark {
        Color::new(40, 40, 40, 255)
    } else {
        Color::new(200, 200, 200, 255)
    }
}

pub fn get_button_color(is_selected: bool, is_dark: bool) -> Color {
    if is_selected {
        Color::new(60, 100, 180, 255)
    } else if is_dark {
        Color::new(60, 60, 60, 255)
    } else {
        Color::new(180, 180, 180, 255)
    }
}

pub fn get_text_color(is_dark: bool) -> Color {
    if is_dark {
        Color::WHITE
    } else {
        Color::BLACK
    }
}

pub fn get_divider_color(is_dark: bool) -> Color {
    if is_dark {
        Color::DARKGRAY
    } else {
        Color::GRAY
    }
}
