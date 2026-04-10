# Wayland WM - Rust Wayland Compositor Scaffold

A scaffold project for building a Wayland compositor with wlroots bindings.

## Project Structure

```
wayland-wm/
├── Cargo.toml          # Project dependencies and metadata
├── build.rs            # Build script for protocol generation
├── config.example.toml # Example configuration file
├── README.md           # This file
└── src/
    ├── main.rs         # Entry point and Compositor struct
    ├── core/
    │   ├── mod.rs              # Core module exports
    │   ├── event_loop.rs       # EventLoop (calloop integration)
    │   ├── window_manager.rs   # WindowManager (views, outputs)
    │   └── layout_engine.rs    # LayoutEngine (Monocle/Stack layouts)
    ├── config/
    │   └── mod.rs      # ConfigLoader with hot-reload support
    ├── layouts/
    │   └── mod.rs      # Layout re-exports
    └── plugins/
        └── mod.rs      # PluginHook interface and PluginManager
```

## Core Modules

### EventLoop
- Built on `calloop` for event processing
- Manages Wayland socket, input devices, timers, and signals
- Provides registration API for custom event sources

### WindowManager
- Tracks all views (windows) and outputs (monitors)
- Handles focus management
- Provides view/output lifecycle methods

### LayoutEngine
- `LayoutStrategy` trait for extensible layouts
- `MonocleLayout`: Single window takes full screen
- `StackLayout`: Windows stacked with visible borders
- Runtime layout switching support

### ConfigLoader
- TOML-based configuration
- Hot-reload capability via `notify` crate
- Default values for all settings
- Keybinding definitions

### PluginHook Interface
- `Plugin` trait for implementing extensions
- `CompositorEvent` enum for hook points
- `PluginManager` for lifecycle management
- Event blocking/handling responses

## Building

**Note:** This is a scaffold project. Full compilation requires:
- wlroots development libraries
- Wayland protocols
- Proper system setup for Wayland compositors

```bash
# Check syntax only (recommended for scaffold)
cargo check

# Build (requires full Wayland/wlroots setup)
cargo build

# Build with async plugin support
cargo build --features async-plugins
```

## Configuration

Copy the example config to your config directory:

```bash
mkdir -p ~/.config/wayland_wm
cp config.example.toml ~/.config/wayland_wm/config.toml
```

## Extending

### Adding a Custom Layout

```rust
use wayland_wm::core::layout_engine::{LayoutStrategy, LayoutResult};
use wayland_wm::core::window_manager::View;

pub struct MyCustomLayout;

impl LayoutStrategy for MyCustomLayout {
    fn name(&self) -> &str { "Custom" }
    
    fn compute_layout(
        &self,
        views: &[View],
        output_width: i32,
        output_height: i32,
        focused_id: Option<u32>,
    ) -> LayoutResult {
        // Implement your layout logic
        todo!()
    }
}
```

### Creating a Plugin

```rust
use wayland_wm::plugins::{Plugin, PluginInfo, PluginContext, CompositorEvent, EventResponse};

pub struct MyPlugin;

impl Plugin for MyPlugin {
    fn info(&self) -> &PluginInfo {
        &PluginInfo {
            id: "my_plugin".to_string(),
            name: "My Plugin".to_string(),
            version: "0.1.0".to_string(),
            author: None,
            description: None,
        }
    }
    
    fn on_event(&mut self, event: &CompositorEvent, _ctx: &PluginContext) -> EventResponse {
        match event {
            CompositorEvent::ViewCreated { view_id, .. } => {
                log::info!("New view created: {}", view_id);
            }
            _ => {}
        }
        EventResponse::Continue
    }
}
```

## License

MIT
