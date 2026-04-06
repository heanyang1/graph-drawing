use raylib::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::graph::Graph;
use crate::mode::{Mode, ModeState};
use crate::theme::*;
use crate::utils::{invert_color, load_settings};

pub enum ModeType {
    AddNode,
    AddUndirectedEdge,
    AddDirectedEdge,
    ChangeColor,
    ChangeSize,
    Move,
    Delete,
    LightsOut,
    Save,
    Load,
}

pub struct App {
    pub graph: Rc<RefCell<Graph>>,
    pub current_mode: Box<dyn Mode>,
    pub selected_color: Color,
    pub hovered_node: Option<usize>,
    pub hovered_label: Option<usize>,
    pub hovered_edge: Option<usize>,
    pub mode_state: ModeState,
    pub is_dark_mode: bool,
    pub is_typing: bool,
    pub input_text: String,
    pub input_position: Vector2,
    pub input_target: String,
    pub toolbar_font_size: i32,
    pub node_label_font_size: i32,
    pub show_node_number: bool,
    pub ui_font_size: i32,
    pub default_node_radius: f32,
    pub default_edge_thickness: f32,
    pub is_dragging: bool,
}

impl App {
    pub fn new() -> Self {
        let graph = Rc::new(RefCell::new(Graph::new()));
        let mut mode_state = ModeState::new();
        mode_state.set_selected_color(Color::BLUE);
        App {
            graph: graph.clone(),
            current_mode: Box::new(crate::mode::AddNodeMode::new(graph, Color::BLUE)),
            selected_color: Color::BLUE,
            hovered_node: None,
            hovered_label: None,
            hovered_edge: None,
            mode_state,
            is_dark_mode: true,
            is_typing: false,
            input_text: String::new(),
            input_position: Vector2 { x: 0.0, y: 0.0 },
            input_target: String::new(),
            toolbar_font_size: 16,
            node_label_font_size: 16,
            show_node_number: true,
            ui_font_size: 16,
            default_node_radius: 30.0,
            default_edge_thickness: 2.0,
            is_dragging: false,
        }
    }

    pub fn start_typing(&mut self, position: Vector2) {
        self.is_typing = true;
        self.input_text = String::new();
        self.input_position = position;
    }

    pub fn cancel_typing(&mut self) {
        self.is_typing = false;
        self.input_text.clear();
    }

    pub fn confirm_typing(&mut self) -> Option<(Vector2, String)> {
        if self.input_text.is_empty() {
            self.is_typing = false;
            self.input_text.clear();
            return None;
        }
        let pos = self.input_position;
        let text = self.input_text.clone();
        self.is_typing = false;
        self.input_text.clear();
        Some((pos, text))
    }

    pub fn apply_setting(&mut self, target: &str, value: &str) {
        if let Ok(val) = value.parse::<i32>() {
            match target {
                "ui_font" => {
                    self.ui_font_size = val.clamp(8, 32);
                    self.toolbar_font_size = self.ui_font_size;
                }
                "label_font" => {
                    self.node_label_font_size = val.clamp(8, 32);
                }
                "is_dark" => {
                    self.is_dark_mode = val != 0;
                }
                _ => {}
            }
        } else if let Ok(val) = value.parse::<f32>() {
            match target {
                "node_radius" => {
                    self.default_node_radius = val.clamp(10.0, 100.0);
                }
                "edge_thick" => {
                    self.default_edge_thickness = val.clamp(1.0, 10.0);
                }
                _ => {}
            }
        }
    }

    pub fn load_settings_from_file(&mut self, path: &str) -> std::io::Result<()> {
        let settings = load_settings(path)?;
        if let Some(size) = settings.ui_font_size {
            self.ui_font_size = size.clamp(8, 32);
            self.toolbar_font_size = self.ui_font_size;
        }
        if let Some(size) = settings.node_label_font_size {
            self.node_label_font_size = size.clamp(8, 32);
        }
        if let Some(radius) = settings.node_radius {
            self.default_node_radius = radius.clamp(10.0, 100.0);
        }
        if let Some(thickness) = settings.edge_thickness {
            self.default_edge_thickness = thickness.clamp(1.0, 10.0);
        }
        if let Some(dark) = settings.is_dark_mode {
            self.is_dark_mode = dark;
        }
        if let Some(show_num) = settings.is_show_number {
            self.show_node_number = show_num;
        }
        Ok(())
    }

    pub fn handle_key_input(&mut self, rl: &mut RaylibHandle) {
        if !self.is_typing {
            return;
        }

        if let Some(c) = rl.get_char_pressed() {
            self.input_text.push(c);
        }

        if rl.is_key_pressed(raylib::consts::KeyboardKey::KEY_BACKSPACE) {
            self.input_text.pop();
        }
    }

    pub fn draw_text_input(&self, draw_handle: &mut RaylibDrawHandle) {
        if !self.is_typing {
            return;
        }

        if !self.input_target.is_empty() {
            let settings_labels = [
                ("UI Font Size", self.ui_font_size),
                ("Label Font Size", self.node_label_font_size),
                ("Node Radius", self.default_node_radius as i32),
                ("Edge Thickness", self.default_edge_thickness as i32),
                ("Dark Mode", if self.is_dark_mode { 1 } else { 0 }),
            ];
            if let Some(idx) = [
                "ui_font",
                "label_font",
                "node_radius",
                "edge_thick",
                "is_dark",
            ]
            .iter()
            .position(|t| *t == self.input_target)
            {
                let (label, _current_val) = settings_labels[idx];

                draw_handle.draw_rectangle(
                    10,
                    10,
                    200,
                    80,
                    if self.is_dark_mode {
                        Color::new(50, 50, 50, 255)
                    } else {
                        Color::WHITE
                    },
                );
                draw_handle.draw_rectangle_lines(10, 10, 200, 80, Color::GRAY);

                let prompt_text = format!("Set {}:", label);
                draw_handle.draw_text(
                    &prompt_text,
                    20,
                    20,
                    self.ui_font_size,
                    get_text_color(self.is_dark_mode),
                );

                let current_text = match self.input_target.as_str() {
                    "ui_font" | "label_font" => format!("{}", self.ui_font_size),
                    "node_radius" => format!("{:.0}", self.default_node_radius),
                    "edge_thick" => format!("{:.1}", self.default_edge_thickness),
                    _ => self.input_text.clone(),
                };
                let display_text = if self.input_text.is_empty() {
                    current_text
                } else {
                    self.input_text.clone()
                };
                draw_handle.draw_rectangle(
                    15,
                    50,
                    190,
                    30,
                    if self.is_dark_mode {
                        Color::new(60, 60, 60, 255)
                    } else {
                        Color::new(240, 240, 240, 255)
                    },
                );
                draw_handle.draw_text(
                    &display_text,
                    25,
                    57,
                    self.ui_font_size,
                    get_text_color(self.is_dark_mode),
                );
            }
            return;
        }

        let input_width = 300.0;
        let input_height = 60.0;
        let x = (self.input_position.x - input_width / 2.0).max(180.0) as i32;
        let y = (self.input_position.y - input_height / 2.0 - 50.0) as i32;

        draw_handle.draw_rectangle(
            x - 5,
            y - 5,
            (input_width + 10.0) as i32,
            (input_height + 10.0) as i32,
            Color::new(80, 80, 80, 255),
        );
        draw_handle.draw_rectangle(
            x,
            y,
            input_width as i32,
            input_height as i32,
            if self.is_dark_mode {
                Color::new(50, 50, 50, 255)
            } else {
                Color::WHITE
            },
        );
        draw_handle.draw_rectangle_lines(
            x,
            y,
            input_width as i32,
            input_height as i32,
            if self.is_dark_mode {
                Color::WHITE
            } else {
                Color::BLACK
            },
        );

        let display_text = if self.input_text.is_empty() {
            "Enter label text..."
        } else {
            &self.input_text
        };
        let text_color = if self.input_text.is_empty() {
            Color::GRAY
        } else {
            get_text_color(self.is_dark_mode)
        };
        draw_handle.draw_text(display_text, x + 10, y + 20, 20, text_color);

        draw_handle.draw_text(
            "Press ENTER to confirm, ESC to cancel",
            x,
            y + input_height as i32 + 10,
            14,
            get_text_color(self.is_dark_mode),
        );
    }

    pub fn draw_toolbar(&self, screen_height: i32, draw_handle: &mut RaylibDrawHandle) {
        let toolbar_width = 180.0;
        let button_height = 40.0;
        let button_margin = 5.0;

        draw_handle.draw_rectangle(
            0,
            0,
            toolbar_width as i32,
            screen_height,
            get_toolbar_bg_color(self.is_dark_mode),
        );
        draw_handle.draw_line(
            toolbar_width as i32,
            0,
            toolbar_width as i32,
            screen_height,
            get_divider_color(self.is_dark_mode),
        );

        let modes: Vec<(&str, fn(Rc<RefCell<Graph>>, Color) -> Box<dyn Mode>)> = vec![
            ("Add Node/Label", |g, c| {
                Box::new(crate::mode::AddNodeMode::new(g, c))
            }),
            ("Add Undir Edge", |g, c| {
                Box::new(crate::mode::AddUndirectedEdgeMode::new(g, c))
            }),
            ("Add Dir Edge", |g, c| {
                Box::new(crate::mode::AddDirectedEdgeMode::new(g, c))
            }),
            ("Change Color", |g, c| {
                Box::new(crate::mode::ChangeColorMode::new(g, c))
            }),
            ("Change Size", |g, c| {
                Box::new(crate::mode::ChangeSizeMode::new(g, c))
            }),
            ("Move", |g, c| Box::new(crate::mode::MoveMode::new(g, c))),
            ("Delete", |g, c| {
                Box::new(crate::mode::DeleteMode::new(g, c))
            }),
            ("Lights Out", |g, c| {
                Box::new(crate::mode::LightsOutMode::new(g, c))
            }),
            ("Save", |g, c| Box::new(crate::mode::SaveMode::new(g, c))),
            ("Load", |g, c| Box::new(crate::mode::LoadMode::new(g, c))),
        ];

        let mut y_offset = 10.0;
        for (label, _creator) in &modes {
            let is_selected = self.current_mode.name() == *label;
            let button_color = get_button_color(is_selected, self.is_dark_mode);
            let text_color = get_text_color(self.is_dark_mode);

            draw_handle.draw_rectangle(
                10,
                y_offset as i32,
                (toolbar_width - 20.0) as i32,
                button_height as i32,
                button_color,
            );
            draw_handle.draw_rectangle_lines(
                10,
                y_offset as i32,
                (toolbar_width - 20.0) as i32,
                button_height as i32,
                get_divider_color(self.is_dark_mode),
            );
            draw_handle.draw_text(
                label,
                20,
                (y_offset + 10.0) as i32,
                self.toolbar_font_size,
                text_color,
            );

            y_offset += button_height + button_margin;
        }

        y_offset += 20.0;
        draw_handle.draw_text(
            "Color:",
            10,
            y_offset as i32,
            16,
            get_text_color(self.is_dark_mode),
        );
        y_offset += 25.0;

        let palette_colors = vec![
            Color::RED,
            Color::GREEN,
            Color::BLUE,
            Color::YELLOW,
            Color::ORANGE,
            Color::PURPLE,
            Color::PINK,
            Color::BROWN,
            Color::WHITE,
            Color::BLACK,
        ];

        let color_size = 38.0;
        let color_margin = 2.0;
        let colors_per_row = 4;

        for (i, &color) in palette_colors.iter().enumerate() {
            let row = i / colors_per_row;
            let col = i % colors_per_row;
            let cx = 10.0 + col as f32 * (color_size + color_margin);
            let cy = y_offset + row as f32 * (color_size + color_margin);

            draw_handle.draw_rectangle(
                cx as i32,
                cy as i32,
                color_size as i32,
                color_size as i32,
                color,
            );
            draw_handle.draw_rectangle_lines(
                cx as i32,
                cy as i32,
                color_size as i32,
                color_size as i32,
                Color::GRAY,
            );

            if color == self.selected_color {
                draw_handle.draw_rectangle_lines(
                    cx as i32,
                    cy as i32,
                    color_size as i32,
                    color_size as i32,
                    Color::WHITE,
                );
            }
        }
    }

    pub fn handle_color_palette_click(&mut self, mouse_pos: Vector2, toolbar_y_offset: f32) {
        if self.is_typing {
            return;
        }

        let palette_colors = vec![
            Color::RED,
            Color::GREEN,
            Color::BLUE,
            Color::YELLOW,
            Color::ORANGE,
            Color::PURPLE,
            Color::PINK,
            Color::BROWN,
            Color::WHITE,
            Color::BLACK,
        ];

        let color_size = 38.0;
        let color_margin = 2.0;
        let colors_per_row = 4;
        let palette_x = 10.0;
        let palette_y = toolbar_y_offset;

        for (i, &color) in palette_colors.iter().enumerate() {
            let row = i / colors_per_row;
            let col = i % colors_per_row;
            let cx = palette_x + col as f32 * (color_size + color_margin);
            let cy = palette_y + row as f32 * (color_size + color_margin);

            if mouse_pos.x >= cx
                && mouse_pos.x <= cx + color_size
                && mouse_pos.y >= cy
                && mouse_pos.y <= cy + color_size
            {
                self.selected_color = color;
                self.mode_state.set_selected_color(color);
                return;
            }
        }
    }

    pub fn set_mode(&mut self, mode_type: ModeType) {
        match mode_type {
            ModeType::AddNode => {
                self.current_mode = Box::new(crate::mode::AddNodeMode::new(
                    self.graph.clone(),
                    self.selected_color,
                ));
            }
            ModeType::AddUndirectedEdge => {
                self.current_mode = Box::new(crate::mode::AddUndirectedEdgeMode::new(
                    self.graph.clone(),
                    self.selected_color,
                ));
            }
            ModeType::AddDirectedEdge => {
                self.current_mode = Box::new(crate::mode::AddDirectedEdgeMode::new(
                    self.graph.clone(),
                    self.selected_color,
                ));
            }
            ModeType::ChangeColor => {
                self.current_mode = Box::new(crate::mode::ChangeColorMode::new(
                    self.graph.clone(),
                    self.selected_color,
                ));
            }
            ModeType::ChangeSize => {
                self.current_mode = Box::new(crate::mode::ChangeSizeMode::new(
                    self.graph.clone(),
                    self.selected_color,
                ));
            }
            ModeType::Move => {
                self.current_mode = Box::new(crate::mode::MoveMode::new(
                    self.graph.clone(),
                    self.selected_color,
                ));
            }
            ModeType::Delete => {
                self.current_mode = Box::new(crate::mode::DeleteMode::new(
                    self.graph.clone(),
                    self.selected_color,
                ));
            }
            ModeType::LightsOut => {
                self.current_mode = Box::new(crate::mode::LightsOutMode::new(
                    self.graph.clone(),
                    self.selected_color,
                ));
            }
            ModeType::Save => {
                self.current_mode = Box::new(crate::mode::SaveMode::new(
                    self.graph.clone(),
                    self.selected_color,
                ));
            }
            ModeType::Load => {
                self.current_mode = Box::new(crate::mode::LoadMode::new(
                    self.graph.clone(),
                    self.selected_color,
                ));
            }
        }
        self.mode_state = ModeState::new();
        self.mode_state.set_selected_color(self.selected_color);
        self.is_dragging = false;
    }

    pub fn draw_graph(&self, draw_handle: &mut RaylibDrawHandle) {
        use crate::graph::EdgeType;
        let toolbar_width = 180.0;
        let graph = self.graph.borrow();

        for edge in graph.edges() {
            let source = graph
                .nodes()
                .iter()
                .find(|n| n.id() == edge.source_node_id());
            let target = graph
                .nodes()
                .iter()
                .find(|n| n.id() == edge.target_node_id());

            if let (Some(s), Some(t)) = (source, target) {
                let is_hovered = self.hovered_edge == Some(edge.id());
                let color = if is_hovered {
                    invert_color(edge.color())
                } else {
                    edge.color()
                };

                if edge.edge_type() == EdgeType::Directed {
                    let angle =
                        (t.position().y - s.position().y).atan2(t.position().x - s.position().x);
                    let start_x = s.position().x + s.radius() * angle.cos();
                    let start_y = s.position().y + s.radius() * angle.sin();
                    let end_x = t.position().x - t.radius() * angle.cos();
                    let end_y = t.position().y - t.radius() * angle.sin();

                    draw_handle.draw_line_ex(
                        Vector2 {
                            x: start_x,
                            y: start_y,
                        },
                        Vector2 { x: end_x, y: end_y },
                        edge.thickness(),
                        color,
                    );

                    let arrow_len = edge.thickness() * 3.0 + 12.0;
                    let spread = std::f32::consts::PI / 6.0;

                    let back_angle1 = angle + std::f32::consts::PI - spread;
                    let back_angle2 = angle + std::f32::consts::PI + spread;

                    let a1_x = end_x + arrow_len * back_angle1.cos();
                    let a1_y = end_y + arrow_len * back_angle1.sin();
                    let a2_x = end_x + arrow_len * back_angle2.cos();
                    let a2_y = end_y + arrow_len * back_angle2.sin();

                    draw_handle.draw_line_ex(
                        Vector2 { x: end_x, y: end_y },
                        Vector2 { x: a1_x, y: a1_y },
                        edge.thickness(),
                        color,
                    );
                    draw_handle.draw_line_ex(
                        Vector2 { x: end_x, y: end_y },
                        Vector2 { x: a2_x, y: a2_y },
                        edge.thickness(),
                        color,
                    );
                } else {
                    draw_handle.draw_line_ex(
                        Vector2 {
                            x: s.position().x,
                            y: s.position().y,
                        },
                        Vector2 {
                            x: t.position().x,
                            y: t.position().y,
                        },
                        edge.thickness(),
                        color,
                    );
                }
            }
        }

        self.current_mode
            .draw_preview(draw_handle, &self.mode_state);

        for node in graph.nodes() {
            let is_hovered = self.hovered_node == Some(node.id());
            let display_color = if is_hovered {
                invert_color(node.color())
            } else {
                node.color()
            };

            draw_handle.draw_circle_v(node.position(), node.radius(), display_color);
            draw_handle.draw_circle_lines(
                node.position().x as i32,
                node.position().y as i32,
                node.radius(),
                get_text_color(self.is_dark_mode),
            );

            if self.show_node_number {
                let id_text = node.id().to_string();
                let font_size = self.node_label_font_size;
                let text_width = id_text.len() as i32 * (font_size / 2);
                draw_handle.draw_text(
                    &id_text,
                    (node.position().x as i32) - text_width / 2,
                    (node.position().y as i32) - font_size / 3,
                    font_size,
                    get_text_color(self.is_dark_mode),
                );
            }
        }

        for label in graph.labels() {
            let is_hovered = self.hovered_label == Some(label.id());
            let display_color = if is_hovered {
                invert_color(label.color())
            } else {
                label.color()
            };

            let font_size = self.node_label_font_size;
            let text_width = (label.text().len() as i32) * (font_size / 2);
            let x = label.position().x as i32 - text_width / 2;
            let y = label.position().y as i32 - font_size / 2;

            draw_handle.draw_text(label.text(), x, y, font_size, display_color);
        }

        draw_handle.draw_rectangle(
            toolbar_width as i32,
            0,
            1,
            draw_handle.get_screen_height(),
            get_divider_color(self.is_dark_mode),
        );
    }
}
