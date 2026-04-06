use raylib::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::gaussian_elimination::GaussianElimination;
use crate::graph::{EdgeType, Graph};
use rfd::FileDialog;

pub trait Mode {
    fn new(graph: Rc<RefCell<Graph>>, selected_color: Color) -> Self
    where
        Self: Sized;
    fn name(&self) -> &str;
    fn on_mouse_pressed(
        &mut self,
        mouse_pos: Vector2,
        button: MouseButton,
        hovered_node: Option<usize>,
        hovered_label: Option<usize>,
        hovered_edge: Option<usize>,
        state: &mut ModeState,
    );
    fn on_mouse_released(&mut self, mouse_pos: Vector2, button: MouseButton, state: &mut ModeState);
    fn on_mouse_dragged(&mut self, mouse_pos: Vector2, button: MouseButton, state: &mut ModeState);
    fn draw_preview(&self, draw_handle: &mut RaylibDrawHandle, state: &ModeState);
}

#[derive(Clone)]
pub struct ModeState {
    pub first_node_for_edge: Option<usize>,
    pub dragging_node: Option<usize>,
    pub dragging_label: Option<usize>,
    pub preview_end: Option<Vector2>,
    pub pending_label_position: Option<Vector2>,
    pub selected_color: Color,
}

impl ModeState {
    pub fn new() -> Self {
        ModeState {
            first_node_for_edge: None,
            dragging_node: None,
            dragging_label: None,
            preview_end: None,
            pending_label_position: None,
            selected_color: Color::BLUE,
        }
    }

    pub fn set_selected_color(&mut self, color: Color) {
        self.selected_color = color;
    }
}

impl Default for ModeState {
    fn default() -> Self {
        Self::new()
    }
}

pub struct AddNodeMode {
    graph: Rc<RefCell<Graph>>,
}

impl Mode for AddNodeMode {
    fn new(graph: Rc<RefCell<Graph>>, _selected_color: Color) -> Self {
        AddNodeMode { graph }
    }

    fn name(&self) -> &str {
        "Add Node/Label"
    }

    fn on_mouse_pressed(
        &mut self,
        mouse_pos: Vector2,
        button: MouseButton,
        hovered_node: Option<usize>,
        hovered_label: Option<usize>,
        _hovered_edge: Option<usize>,
        state: &mut ModeState,
    ) {
        if hovered_node.is_none() && hovered_label.is_none() {
            match button {
                MouseButton::MOUSE_BUTTON_LEFT => {
                    self.graph
                        .borrow_mut()
                        .add_node(mouse_pos, state.selected_color, Some(30.0));
                }
                MouseButton::MOUSE_BUTTON_RIGHT => {
                    state.pending_label_position = Some(mouse_pos);
                }
                _ => {}
            }
        }
    }

    fn on_mouse_released(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn on_mouse_dragged(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn draw_preview(&self, _draw_handle: &mut RaylibDrawHandle, _state: &ModeState) {}
}

pub struct AddUndirectedEdgeMode {
    graph: Rc<RefCell<Graph>>,
}

impl Mode for AddUndirectedEdgeMode {
    fn new(graph: Rc<RefCell<Graph>>, _selected_color: Color) -> Self {
        AddUndirectedEdgeMode { graph }
    }

    fn name(&self) -> &str {
        "Add Undir Edge"
    }

    fn on_mouse_pressed(
        &mut self,
        mouse_pos: Vector2,
        button: MouseButton,
        hovered_node: Option<usize>,
        _hovered_label: Option<usize>,
        _hovered_edge: Option<usize>,
        state: &mut ModeState,
    ) {
        if button == MouseButton::MOUSE_BUTTON_LEFT {
            if let Some(node_id) = hovered_node {
                if let Some(first_id) = state.first_node_for_edge {
                    if first_id != node_id {
                        self.graph.borrow_mut().add_edge(
                            first_id,
                            node_id,
                            EdgeType::Undirected,
                            state.selected_color,
                            Some(2.0),
                        );
                    }
                    state.first_node_for_edge = None;
                } else {
                    state.first_node_for_edge = Some(node_id);
                    state.preview_end = Some(mouse_pos);
                }
            } else {
                state.first_node_for_edge = None;
                state.preview_end = None;
            }
        }
    }

    fn on_mouse_released(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn on_mouse_dragged(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn draw_preview(&self, draw_handle: &mut RaylibDrawHandle, state: &ModeState) {
        if let (Some(first_node), Some(end_pos)) = (state.first_node_for_edge, state.preview_end) {
            if let Some(source) = self
                .graph
                .borrow()
                .nodes()
                .iter()
                .find(|n| n.id() == first_node)
            {
                draw_handle.draw_line_ex(source.position(), end_pos, 2.0, Color::GRAY);
            }
        }
    }
}

pub struct AddDirectedEdgeMode {
    graph: Rc<RefCell<Graph>>,
}

impl Mode for AddDirectedEdgeMode {
    fn new(graph: Rc<RefCell<Graph>>, _selected_color: Color) -> Self {
        AddDirectedEdgeMode { graph }
    }

    fn name(&self) -> &str {
        "Add Dir Edge"
    }

    fn on_mouse_pressed(
        &mut self,
        mouse_pos: Vector2,
        button: MouseButton,
        hovered_node: Option<usize>,
        _hovered_label: Option<usize>,
        _hovered_edge: Option<usize>,
        state: &mut ModeState,
    ) {
        if button == MouseButton::MOUSE_BUTTON_LEFT {
            if let Some(node_id) = hovered_node {
                if let Some(first_id) = state.first_node_for_edge {
                    if first_id != node_id {
                        self.graph.borrow_mut().add_edge(
                            first_id,
                            node_id,
                            EdgeType::Directed,
                            state.selected_color,
                            Some(2.0),
                        );
                    }
                    state.first_node_for_edge = None;
                } else {
                    state.first_node_for_edge = Some(node_id);
                    state.preview_end = Some(mouse_pos);
                }
            } else {
                state.first_node_for_edge = None;
                state.preview_end = None;
            }
        }
    }

    fn on_mouse_released(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn on_mouse_dragged(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn draw_preview(&self, draw_handle: &mut RaylibDrawHandle, state: &ModeState) {
        if let (Some(first_node), Some(end_pos)) = (state.first_node_for_edge, state.preview_end) {
            if let Some(source) = self
                .graph
                .borrow()
                .nodes()
                .iter()
                .find(|n| n.id() == first_node)
            {
                draw_handle.draw_line_ex(source.position(), end_pos, 2.0, Color::GRAY);
            }
        }
    }
}

pub struct ChangeColorMode {
    graph: Rc<RefCell<Graph>>,
}

impl Mode for ChangeColorMode {
    fn new(graph: Rc<RefCell<Graph>>, _selected_color: Color) -> Self {
        ChangeColorMode { graph }
    }

    fn name(&self) -> &str {
        "Change Color"
    }

    fn on_mouse_pressed(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        hovered_node: Option<usize>,
        hovered_label: Option<usize>,
        hovered_edge: Option<usize>,
        state: &mut ModeState,
    ) {
        if let Some(node_id) = hovered_node {
            self.graph
                .borrow_mut()
                .set_node_color(node_id, state.selected_color);
        } else if let Some(label_id) = hovered_label {
            self.graph
                .borrow_mut()
                .set_label_color(label_id, state.selected_color);
        } else if let Some(edge_id) = hovered_edge {
            self.graph
                .borrow_mut()
                .set_edge_color(edge_id, state.selected_color);
        }
    }

    fn on_mouse_released(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn on_mouse_dragged(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn draw_preview(&self, _draw_handle: &mut RaylibDrawHandle, _state: &ModeState) {}
}

pub struct ChangeSizeMode {
    graph: Rc<RefCell<Graph>>,
}

impl Mode for ChangeSizeMode {
    fn new(graph: Rc<RefCell<Graph>>, _selected_color: Color) -> Self {
        ChangeSizeMode { graph }
    }

    fn name(&self) -> &str {
        "Change Size"
    }

    fn on_mouse_pressed(
        &mut self,
        _mouse_pos: Vector2,
        button: MouseButton,
        hovered_node: Option<usize>,
        hovered_label: Option<usize>,
        hovered_edge: Option<usize>,
        _state: &mut ModeState,
    ) {
        let mut graph = self.graph.borrow_mut();
        match button {
            MouseButton::MOUSE_BUTTON_LEFT => {
                if let Some(node_id) = hovered_node {
                    graph.increase_node_size(node_id);
                } else if let Some(label_id) = hovered_label {
                    graph.increase_label_size(label_id);
                } else if let Some(edge_id) = hovered_edge {
                    graph.increase_edge_thickness(edge_id);
                }
            }
            MouseButton::MOUSE_BUTTON_RIGHT => {
                if let Some(node_id) = hovered_node {
                    graph.decrease_node_size(node_id);
                } else if let Some(label_id) = hovered_label {
                    graph.decrease_label_size(label_id);
                } else if let Some(edge_id) = hovered_edge {
                    graph.decrease_edge_thickness(edge_id);
                }
            }
            _ => {}
        }
    }

    fn on_mouse_released(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn on_mouse_dragged(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn draw_preview(&self, _draw_handle: &mut RaylibDrawHandle, _state: &ModeState) {}
}

pub struct MoveMode {
    graph: Rc<RefCell<Graph>>,
}

impl Mode for MoveMode {
    fn new(graph: Rc<RefCell<Graph>>, _selected_color: Color) -> Self {
        MoveMode { graph }
    }

    fn name(&self) -> &str {
        "Move"
    }

    fn on_mouse_pressed(
        &mut self,
        _mouse_pos: Vector2,
        button: MouseButton,
        hovered_node: Option<usize>,
        hovered_label: Option<usize>,
        _hovered_edge: Option<usize>,
        state: &mut ModeState,
    ) {
        if button == MouseButton::MOUSE_BUTTON_LEFT {
            if let Some(node_id) = hovered_node {
                state.dragging_node = Some(node_id);
            } else if let Some(label_id) = hovered_label {
                state.dragging_label = Some(label_id);
            }
        }
    }

    fn on_mouse_released(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        state: &mut ModeState,
    ) {
        state.dragging_node = None;
        state.dragging_label = None;
    }

    fn on_mouse_dragged(&mut self, mouse_pos: Vector2, button: MouseButton, state: &mut ModeState) {
        if button == MouseButton::MOUSE_BUTTON_LEFT {
            let mut graph = self.graph.borrow_mut();
            if let Some(node_id) = state.dragging_node {
                graph.move_node(node_id, mouse_pos);
            }
            if let Some(label_id) = state.dragging_label {
                graph.move_label(label_id, mouse_pos);
            }
        }
    }

    fn draw_preview(&self, _draw_handle: &mut RaylibDrawHandle, _state: &ModeState) {}
}

pub struct DeleteMode {
    graph: Rc<RefCell<Graph>>,
}

impl Mode for DeleteMode {
    fn new(graph: Rc<RefCell<Graph>>, _selected_color: Color) -> Self {
        DeleteMode { graph }
    }

    fn name(&self) -> &str {
        "Delete"
    }

    fn on_mouse_pressed(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        hovered_node: Option<usize>,
        hovered_label: Option<usize>,
        hovered_edge: Option<usize>,
        state: &mut ModeState,
    ) {
        let mut graph = self.graph.borrow_mut();
        if let Some(node_id) = hovered_node {
            graph.delete_node(node_id);
            state.first_node_for_edge = None;
        } else if let Some(label_id) = hovered_label {
            graph.delete_label(label_id);
        } else if let Some(edge_id) = hovered_edge {
            graph.delete_edge(edge_id);
        }
    }

    fn on_mouse_released(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn on_mouse_dragged(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn draw_preview(&self, _draw_handle: &mut RaylibDrawHandle, _state: &ModeState) {}
}

pub struct LightsOutMode {
    graph: Rc<RefCell<Graph>>,
    current_colors: Option<Vec<bool>>,
}

impl LightsOutMode {
    fn set_graph_color(graph: Rc<RefCell<Graph>>, color: Color, pred: Vec<bool>) {
        graph.borrow_mut().for_each_node(
            |i| pred[i],
            |node| node.set_color(color),
            |node| node.set_color(Color::BLACK),
        );
    }
}

impl Mode for LightsOutMode {
    fn new(graph: Rc<RefCell<Graph>>, _selected_color: Color) -> Self {
        let graph_clone = graph.clone();
        let mut graph_mut = graph.borrow_mut();

        for edge in graph_mut.edges_mut() {
            edge.set_edge_type(EdgeType::Undirected);
        }

        for node in graph_mut.nodes_mut() {
            if node.color() != Color::YELLOW {
                node.set_color(Color::BLACK);
            }
        }

        LightsOutMode {
            graph: graph_clone,
            current_colors: None,
        }
    }

    fn name(&self) -> &str {
        "Lights Out"
    }

    fn on_mouse_pressed(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        hovered_node: Option<usize>,
        _hovered_label: Option<usize>,
        _hovered_edge: Option<usize>,
        _state: &mut ModeState,
    ) {
        match _button {
            MouseButton::MOUSE_BUTTON_RIGHT => {
                let parameters = {
                    let graph = self.graph.borrow();
                    self.current_colors = Some(
                        graph
                            .nodes()
                            .iter()
                            .map(|n| n.color() == Color::YELLOW)
                            .collect(),
                    );
                    let mut result: Vec<Vec<bool>> =
                        vec![vec![false; graph.nodes().len()]; graph.nodes().len()];
                    // The parameters are adjacent matrix plus a identity matrix.
                    for edge in graph.edges() {
                        result[edge.source_node_id()][edge.target_node_id()] = true;
                        result[edge.target_node_id()][edge.source_node_id()] = true;
                    }
                    for i in 0..graph.nodes().len() {
                        result[i][i] = true;
                    }
                    result
                };
                match GaussianElimination::run(self.current_colors.clone().unwrap(), parameters) {
                    Some(result) => {
                        Self::set_graph_color(self.graph.clone(), Color::RED, result);
                    }
                    None => (),
                }
            }
            MouseButton::MOUSE_BUTTON_LEFT => {
                if let Some(node_id) = hovered_node {
                    let mut graph = self.graph.borrow_mut();

                    let current_color = graph
                        .nodes()
                        .iter()
                        .find(|n| n.id() == node_id)
                        .map(|n| n.color())
                        .unwrap_or(Color::BLACK);

                    let new_color = if current_color == Color::YELLOW {
                        Color::BLACK
                    } else {
                        Color::YELLOW
                    };

                    graph.set_node_color(node_id, new_color);

                    let neighbors: Vec<usize> = graph
                        .edges()
                        .iter()
                        .filter(|e| e.source_node_id() == node_id || e.target_node_id() == node_id)
                        .filter_map(|e| {
                            if e.source_node_id() == node_id {
                                Some(e.target_node_id())
                            } else if e.target_node_id() == node_id {
                                Some(e.source_node_id())
                            } else {
                                None
                            }
                        })
                        .collect();

                    for neighbor_id in neighbors {
                        let neighbor_color = graph
                            .nodes()
                            .iter()
                            .find(|n| n.id() == neighbor_id)
                            .map(|n| n.color())
                            .unwrap_or(Color::BLACK);

                        let neighbor_new_color = if neighbor_color == Color::YELLOW {
                            Color::BLACK
                        } else {
                            Color::YELLOW
                        };

                        graph.set_node_color(neighbor_id, neighbor_new_color);
                    }
                }
            }
            _ => (),
        }
    }

    fn on_mouse_released(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
        match _button {
            MouseButton::MOUSE_BUTTON_RIGHT => {
                let current_colors = self.current_colors.as_ref().unwrap().clone();
                Self::set_graph_color(self.graph.clone(), Color::YELLOW, current_colors);
                self.current_colors = None;
            }
            _ => {}
        }
    }

    fn on_mouse_dragged(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn draw_preview(&self, _draw_handle: &mut RaylibDrawHandle, _state: &ModeState) {}
}

pub struct SaveMode {
    graph: Rc<RefCell<Graph>>,
}

impl Mode for SaveMode {
    fn new(graph: Rc<RefCell<Graph>>, _selected_color: Color) -> Self {
        SaveMode { graph }
    }

    fn name(&self) -> &str {
        "Save"
    }

    fn on_mouse_pressed(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _hovered_node: Option<usize>,
        _hovered_label: Option<usize>,
        _hovered_edge: Option<usize>,
        _state: &mut ModeState,
    ) {
        if let Some(path) = FileDialog::new()
            .add_filter("Graph", &["txt"])
            .set_file_name("graph.txt")
            .save_file()
        {
            if let Err(e) = self
                .graph
                .borrow()
                .save_to_file(path.to_str().unwrap_or("graph.txt"))
            {
                eprintln!("Failed to save graph: {}", e);
            }
        }
    }

    fn on_mouse_released(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn on_mouse_dragged(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn draw_preview(&self, _draw_handle: &mut RaylibDrawHandle, _state: &ModeState) {}
}

pub struct LoadMode {
    graph: Rc<RefCell<Graph>>,
}

impl Mode for LoadMode {
    fn new(graph: Rc<RefCell<Graph>>, _selected_color: Color) -> Self {
        LoadMode { graph }
    }

    fn name(&self) -> &str {
        "Load"
    }

    fn on_mouse_pressed(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _hovered_node: Option<usize>,
        _hovered_label: Option<usize>,
        _hovered_edge: Option<usize>,
        _state: &mut ModeState,
    ) {
        if let Some(path) = FileDialog::new().add_filter("Graph", &["txt"]).pick_file() {
            if let Err(e) = self
                .graph
                .borrow_mut()
                .load_from_file(path.to_str().unwrap_or("graph.txt"))
            {
                eprintln!("Failed to load graph: {}", e);
            }
        }
    }

    fn on_mouse_released(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn on_mouse_dragged(
        &mut self,
        _mouse_pos: Vector2,
        _button: MouseButton,
        _state: &mut ModeState,
    ) {
    }

    fn draw_preview(&self, _draw_handle: &mut RaylibDrawHandle, _state: &ModeState) {}
}
