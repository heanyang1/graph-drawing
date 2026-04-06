mod app;
mod gaussian_elimination;
mod graph;
mod mode;
mod theme;
mod utils;

use app::{App, ModeType};
use raylib::prelude::*;
use theme::get_bg_color;
use theme::get_text_color;

fn main() {
    let screen_width = 1200;
    let screen_height = 800;

    let (mut rl, thread) = raylib::init()
        .size(screen_width, screen_height)
        .title("Graph Drawing App")
        .resizable()
        .build();

    let mut app = App::new();
    if let Err(e) = app.load_settings_from_file("settings.json") {
        eprintln!("Failed to load settings: {}", e);
    }
    let toolbar_width = 180.0;

    while !rl.window_should_close() {
        let mouse_pos = rl.get_mouse_position();

        app.hovered_node = None;
        app.hovered_label = None;
        app.hovered_edge = None;

        if mouse_pos.x > toolbar_width as f32 {
            app.hovered_node = app.graph.borrow().find_node_at(mouse_pos);

            if app.hovered_node.is_none() {
                app.hovered_label = app.graph.borrow().find_label_at(mouse_pos);
            }

            if app.hovered_node.is_none() && app.hovered_label.is_none() {
                app.hovered_edge = app.graph.borrow().find_edge_at(mouse_pos, 10.0);
            }
        }

        app.handle_key_input(&mut rl);

        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_ESCAPE) && app.is_typing {
            app.cancel_typing();
            app.input_target.clear();
        }

        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_ENTER) && app.is_typing {
            if app.input_target.is_empty() {
                if let Some((pos, text)) = app.confirm_typing() {
                    app.graph.borrow_mut().add_label(
                        pos,
                        app.selected_color,
                        text,
                        Some(app.node_label_font_size),
                    );
                }
            } else {
                let target = app.input_target.clone();
                let value = app.input_text.clone();
                app.apply_setting(&target, &value);
                app.is_typing = false;
                app.input_text.clear();
                app.input_target.clear();
            }
        }

        if !app.is_typing {
            if let Some(pos) = app.mode_state.pending_label_position.take() {
                app.start_typing(pos);
            }
        }

        if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT)
            && (app.mode_state.dragging_node.is_some() || app.mode_state.dragging_label.is_some())
        {
            app.is_dragging = true;
            app.current_mode.on_mouse_dragged(
                mouse_pos,
                MouseButton::MOUSE_BUTTON_LEFT,
                &mut app.mode_state,
            );
        }

        if rl.is_mouse_button_released(MouseButton::MOUSE_BUTTON_LEFT) {
            app.is_dragging = false;
            app.current_mode.on_mouse_released(
                mouse_pos,
                MouseButton::MOUSE_BUTTON_LEFT,
                &mut app.mode_state,
            );
        }

        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            let in_toolbar = mouse_pos.x <= toolbar_width as f32;

            if in_toolbar {
                let button_height = 40.0;
                let button_margin = 5.0;
                let mut y_offset = 10.0;
                let mut clicked = false;

                if mouse_pos.y >= y_offset && mouse_pos.y <= y_offset + button_height {
                    app.set_mode(ModeType::AddNode);
                    clicked = true;
                }
                y_offset += button_height + button_margin;

                if !clicked && mouse_pos.y >= y_offset && mouse_pos.y <= y_offset + button_height {
                    app.set_mode(ModeType::AddUndirectedEdge);
                    clicked = true;
                }
                y_offset += button_height + button_margin;

                if !clicked && mouse_pos.y >= y_offset && mouse_pos.y <= y_offset + button_height {
                    app.set_mode(ModeType::AddDirectedEdge);
                    clicked = true;
                }
                y_offset += button_height + button_margin;

                if !clicked && mouse_pos.y >= y_offset && mouse_pos.y <= y_offset + button_height {
                    app.set_mode(ModeType::ChangeColor);
                    clicked = true;
                }
                y_offset += button_height + button_margin;

                if !clicked && mouse_pos.y >= y_offset && mouse_pos.y <= y_offset + button_height {
                    app.set_mode(ModeType::ChangeSize);
                    clicked = true;
                }
                y_offset += button_height + button_margin;

                if !clicked && mouse_pos.y >= y_offset && mouse_pos.y <= y_offset + button_height {
                    app.set_mode(ModeType::Move);
                    clicked = true;
                }
                y_offset += button_height + button_margin;

                if !clicked && mouse_pos.y >= y_offset && mouse_pos.y <= y_offset + button_height {
                    app.set_mode(ModeType::Delete);
                    clicked = true;
                }
                y_offset += button_height + button_margin;

                if !clicked && mouse_pos.y >= y_offset && mouse_pos.y <= y_offset + button_height {
                    app.set_mode(ModeType::LightsOut);
                    clicked = true;
                }
                y_offset += button_height + button_margin;

                if !clicked && mouse_pos.y >= y_offset && mouse_pos.y <= y_offset + button_height {
                    app.set_mode(ModeType::Save);
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Graph", &["txt"])
                        .set_file_name("graph.txt")
                        .save_file()
                    {
                        if let Err(e) = app
                            .graph
                            .borrow()
                            .save_to_file(path.to_str().unwrap_or("graph.txt"))
                        {
                            eprintln!("Failed to save graph: {}", e);
                        }
                    }
                    clicked = true;
                }
                y_offset += button_height + button_margin;

                if !clicked && mouse_pos.y >= y_offset && mouse_pos.y <= y_offset + button_height {
                    app.set_mode(ModeType::Load);
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Graph", &["txt"])
                        .pick_file()
                    {
                        if let Err(e) = app
                            .graph
                            .borrow_mut()
                            .load_from_file(path.to_str().unwrap_or("graph.txt"))
                        {
                            eprintln!("Failed to load graph: {}", e);
                        }
                    }
                    clicked = true;
                }
                y_offset += button_height + button_margin;

                if !clicked {
                    let color_y = y_offset + 20.0 + 25.0;
                    if mouse_pos.y >= color_y {
                        app.handle_color_palette_click(mouse_pos, color_y);
                    }
                }
            } else {
                app.current_mode.on_mouse_pressed(
                    mouse_pos,
                    MouseButton::MOUSE_BUTTON_LEFT,
                    app.hovered_node,
                    app.hovered_label,
                    app.hovered_edge,
                    &mut app.mode_state,
                );
            }
        }

        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_RIGHT) {
            app.current_mode.on_mouse_pressed(
                mouse_pos,
                MouseButton::MOUSE_BUTTON_RIGHT,
                app.hovered_node,
                app.hovered_label,
                app.hovered_edge,
                &mut app.mode_state,
            );
        }

        if rl.is_mouse_button_released(MouseButton::MOUSE_BUTTON_RIGHT) {
            app.current_mode.on_mouse_released(
                mouse_pos,
                MouseButton::MOUSE_BUTTON_RIGHT,
                &mut app.mode_state,
            );
        }

        if app.mode_state.first_node_for_edge.is_some() {
            app.mode_state.preview_end = Some(mouse_pos);
        }

        let mut draw_handle = rl.begin_drawing(&thread);

        draw_handle.clear_background(get_bg_color(app.is_dark_mode));

        app.draw_graph(&mut draw_handle);
        app.draw_toolbar(draw_handle.get_screen_height(), &mut draw_handle);
        app.draw_text_input(&mut draw_handle);

        draw_handle.draw_text(
            &format!("Mode: {}", app.current_mode.name()),
            (toolbar_width + 10.0) as i32,
            10,
            20,
            get_text_color(app.is_dark_mode),
        );

        if let Some(first) = app.mode_state.first_node_for_edge {
            draw_handle.draw_text(
                &format!("Select second node (click node {})", first),
                (toolbar_width + 10.0) as i32,
                40,
                16,
                Color::YELLOW,
            );
        }
    }
}
