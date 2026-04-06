# AGENTS.md - Graph Drawing Application

## Project Overview

This is a Rust application using [raylib](https://www.raylib.com/) for 2D graphics rendering and [rfd](https://github.com/PolyMeilex/rfd) for native file dialogs. It provides an interactive graph drawing tool with nodes, edges, labels, and various editing capabilities.

## Build Commands

```bash
# Build the project
cargo build

# Build in release mode
cargo build --release

# Run the application
cargo run

# Run in release mode
cargo run --release
```

### Testing

```bash
# Run all tests
cargo test

# Run a single test by name
cargo test test_name_here
```

### Linting & Formatting

```bash
# Run clippy for linting
cargo clippy

# Run clippy with warnings as errors
cargo clippy -- -D warnings

# Format code
cargo fmt

# Check formatting
cargo fmt -- --check
```

## Code Style Guidelines

### Imports

- Use `raylib::prelude::*` for raylib types (Color, Vector2, RaylibHandle, RaylibDrawHandle)
- Group imports: std → external → local
- Use explicit imports: `use crate::module::Item;`

```rust
// Good
use raylib::prelude::*;
use std::collections::HashMap;
use crate::graph::{EdgeType, Graph};
use crate::theme::*;
use crate::utils::invert_color;

// Avoid
use crate::*;
```

### Formatting & Types

- Follow standard Rust formatting (run `cargo fmt`)
- Use 4 spaces for indentation, keep lines under 100 characters
- Use explicit types in function signatures
- Use `f32` for screen coordinates and graphics; `i32` for font sizes
- Prefer `Option<T>` over null pointers

```rust
// Good
pub fn add_node(&mut self, position: Vector2, color: Color, radius: Option<f32>) -> usize

// Avoid
pub fn add_node(&mut self, pos, col, rad) -> isize
```

### Naming Conventions

- **Structs/Enums**: `PascalCase` (e.g., `Graph`, `EdgeType`, `Mode`)
- **Functions/Methods**: `snake_case` (e.g., `add_node`, `find_node_at`)
- **Public Fields**: `snake_case` (e.g., `pub id: usize`)
- **Constants**: `SCREAMING_SNAKE_CASE`

### Error Handling

- Use `std::io::Result<()>` for file operations
- Use `eprintln!` for user-facing errors in GUI
- Return `Option<T>` when failure is expected

```rust
pub fn save_to_file(&self, filename: &str) -> std::io::Result<()> {
    std::fs::write(filename, content)
}

pub fn find_node_at(&self, position: Vector2) -> Option<usize> { ... }
```

### Struct Design

- Use `pub` fields for simple data containers (Node, Edge, Label)
- Use getter/setter methods for complex state (App)
- Implement `Default` or `new()` constructors

### Pattern Usage

- Use `if let` for optional matching
- Use `iter().find()` for lookups
- Use `retain()` for in-place filtering

### GUI Graphics Specific

- Screen coordinates use `Vector2` with `f32` components
- Mouse position: `rl.get_mouse_position()` returns `Vector2`
- Colors: `raylib::prelude::Color` (e.g., `Color::RED`, `Color::new(r, g, b, a)`)
- Drawing: Use `RaylibDrawHandle` methods (`draw_circle_v`, `draw_line_ex`, etc.)
- Input: Use `RaylibHandle` for keyboard/mouse state checks

### Module Structure

```
src/
├── main.rs    # Entry point, main loop, mode selection
├── app.rs     # App state, ModeType enum, UI rendering
├── graph.rs   # Graph data structures and operations
├── mode.rs    # Mode trait and implementations
├── theme.rs   # Theme color functions
└── utils.rs   # Utility functions
```

## Mode System

The application uses a vim-like mode system. Each mode has internal state and callback functions triggered by mouse events.

### Mode Trait

```rust
pub trait Mode {
    fn new(graph: Rc<RefCell<Graph>>, selected_color: Color) -> Self
    where
        Self: Sized;
    fn name(&self) -> &str;
    fn on_mouse_pressed(&mut self, mouse_pos: Vector2, button: MouseButton, ...);
    fn on_mouse_released(&mut self, mouse_pos: Vector2, button: MouseButton, ...);
    fn on_mouse_dragged(&mut self, mouse_pos: Vector2, button: MouseButton, ...);
    fn draw_preview(&self, draw_handle: &mut RaylibDrawHandle, state: &ModeState);
}
```

### ModeState

Contains internal state for each mode:
- `first_node_for_edge`: First node selected when creating edges
- `dragging_node` / `dragging_label`: Currently dragged element
- `preview_end`: Preview line endpoint for edge creation
- `pending_label_position`: Position for label text input
- `selected_color`: Current selected color

### Available Modes

| Mode | Left Click | Right Click |
|------|------------|--------------|
| Add Node/Label | Add node | Add label (prompts for text) |
| Add Undir Edge | Click two nodes to create edge | - |
| Add Dir Edge | Click two nodes to create edge | - |
| Change Color | Change element color | - |
| Change Size | Increase size | Decrease size |
| Move | Drag node/label | - |
| Delete | Delete element | - |
| Lights Out | Toggle node and neighbors | - |

### Mode Type Enum

```rust
pub enum ModeType {
    AddNode,
    AddUndirectedEdge,
    AddDirectedEdge,
    ChangeColor,
    ChangeSize,
    Move,
    Delete,
    LightsOut,
}
```

## Development Notes

- Toolbar width: 180.0 pixels
- Coordinate system: origin at top-left (standard for raylib)
- Color palette: 10 preset colors (RED, GREEN, BLUE, YELLOW, ORANGE, PURPLE, PINK, BROWN, WHITE, BLACK)
- File format: custom text format starting with "GRAPH" and ending with "END"
- Modes are created when button is clicked, destroyed when another mode is selected
- Graph reference passed to mode constructor via `Rc<RefCell<Graph>>`

## Dependencies

- `raylib = "5.5"` - Graphics rendering
- `rfd = "0.14"` - Native file dialogs