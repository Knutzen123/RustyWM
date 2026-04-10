//! WM Compositor Binary
//! 
//! Main entry point for the Wayland compositor using wlroots bindings.

use wm_core::{Config, LayoutType, PluginManager, CompositorEvent};

mod event_loop;
mod wlroots_init;
mod overlay;

fn main() {
    println!("Starting Wayland Compositor...");
    
    // Initialize plugin manager
    let mut plugin_manager = PluginManager::new();
    
    // TODO: Register plugins here
    // plugin_manager.register(Box::new(MyPlugin::new()));
    
    // Initialize plugins
    let results = plugin_manager.init_all();
    for (i, result) in results.iter().enumerate() {
        match result {
            Ok(_) => log::info!("Plugin {} initialized successfully", i),
            Err(e) => log::error!("Plugin {} failed to initialize: {}", i, e),
        }
    }
    
    // Load configuration
    let config = Config {
        general: wm_core::GeneralConfig::default(),
        layouts: wm_core::LayoutConfig {
            default_layout: LayoutType::Stack,
            stack_horizontal: false,
            master_count: 1,
        },
        keybindings: vec![],
    };
    
    println!("Configuration loaded: {:?}", config.layouts.default_layout);
    
    // Initialize wlroots backend (requires wayland feature)
    #[cfg(feature = "wayland")]
    {
        match wlroots_init::initialize() {
            Ok(compositor) => {
                log::info!("wlroots initialized successfully");
                
                // Start event loop
                event_loop::run(compositor);
            }
            Err(e) => {
                log::error!("Failed to initialize wlroots: {}", e);
                std::process::exit(1);
            }
        }
    }
    
    #[cfg(not(feature = "wayland"))]
    {
        log::warn!("Running without Wayland support. Enable 'wayland' feature for full functionality.");
        println!("Compositor structure initialized. Build with --features wayland for wlroots support.");
    }
    
    // Shutdown plugins
    let shutdown_results = plugin_manager.shutdown_all();
    for (i, result) in shutdown_results.iter().enumerate() {
        match result {
            Ok(_) => log::info!("Plugin {} shut down successfully", i),
            Err(e) => log::error!("Plugin {} failed to shut down: {}", i, e),
        }
    }
    
    println!("Compositor shutting down...");
}
