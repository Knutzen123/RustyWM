//! Wayland compositor with wlroots bindings.
//!
//! This is a scaffold project providing the core structure for a
//! Wayland compositor built on wlroots-rs.

pub mod core;
pub mod config;
pub mod layouts;
pub mod plugins;

// Re-export main types for convenience
pub use core::{EventLoop, WindowManager, LayoutEngine};
pub use config::{Config, ConfigLoader};
pub use layouts::{LayoutMode, MonocleLayout, StackLayout};
pub use plugins::{Plugin, PluginInfo, PluginManager, CompositorEvent};

use anyhow::Result;

/// Compositor application state.
pub struct Compositor {
    /// Event loop
    event_loop: EventLoop,
    /// Window manager
    window_manager: WindowManager,
    /// Layout engine
    layout_engine: LayoutEngine,
    /// Configuration loader
    config_loader: Option<ConfigLoader>,
    /// Plugin manager
    plugin_manager: PluginManager,
}

impl Compositor {
    /// Create a new compositor instance.
    pub fn new() -> Result<Self> {
        Ok(Self {
            event_loop: EventLoop::new()?,
            window_manager: WindowManager::new(),
            layout_engine: LayoutEngine::new(),
            config_loader: None,
            plugin_manager: PluginManager::new(),
        })
    }

    /// Load configuration from a file.
    pub fn load_config(&mut self, path: &std::path::Path) -> Result<()> {
        let loader = ConfigLoader::new(path)?;
        self.config_loader = Some(loader);
        Ok(())
    }

    /// Get mutable reference to window manager.
    pub fn window_manager(&mut self) -> &mut WindowManager {
        &mut self.window_manager
    }

    /// Get mutable reference to layout engine.
    pub fn layout_engine(&mut self) -> &mut LayoutEngine {
        &mut self.layout_engine
    }

    /// Get mutable reference to plugin manager.
    pub fn plugin_manager(&mut self) -> &mut PluginManager {
        &mut self.plugin_manager
    }

    /// Run the compositor.
    pub fn run(&mut self) -> Result<()> {
        log::info!("Starting wayland_wm compositor");
        
        // Initialize logging
        env_logger::init();

        // Start event loop
        self.event_loop.run()?;

        log::info!("Compositor shutdown complete");
        Ok(())
    }

    /// Stop the compositor.
    pub fn stop(&mut self) {
        self.event_loop.stop();
    }
}

impl Default for Compositor {
    fn default() -> Self {
        Self::new().expect("Failed to create compositor")
    }
}

fn main() -> Result<()> {
    let mut compositor = Compositor::new()?;
    
    // Try to load config from default location
    let config_path = config::get_default_config_path();
    if config_path.exists() {
        compositor.load_config(&config_path)?;
    }

    compositor.run()
}
