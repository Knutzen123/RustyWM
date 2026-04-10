//! Plugin system module.
//!
//! Defines the PluginHook interface for extending compositor functionality.

use anyhow::Result;
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

/// Plugin metadata.
#[derive(Debug, Clone)]
pub struct PluginInfo {
    /// Unique plugin identifier
    pub id: String,
    /// Human-readable name
    pub name: String,
    /// Version string
    pub version: String,
    /// Author name
    pub author: Option<String>,
    /// Description
    pub description: Option<String>,
}

/// Event types that plugins can hook into.
#[derive(Debug, Clone)]
pub enum CompositorEvent {
    /// A new view was created
    ViewCreated { view_id: u32, title: Option<String> },
    /// A view was destroyed
    ViewDestroyed { view_id: u32 },
    /// View focus changed
    FocusChanged { old_id: Option<u32>, new_id: Option<u32> },
    /// Output was added
    OutputAdded { output_id: u32, name: String },
    /// Output was removed
    OutputRemoved { output_id: u32 },
    /// Keyboard input received
    KeyboardInput { key: u32, modifiers: u32, state: KeyState },
    /// Pointer motion
    PointerMotion { dx: f64, dy: f64 },
    /// Pointer button pressed/released
    PointerButton { button: u32, state: KeyState },
    /// Layout changed
    LayoutChanged { mode: String },
    /// Configuration reloaded
    ConfigReloaded,
    /// Custom event from another plugin
    Custom { name: String, data: Arc<dyn Any + Send + Sync> },
}

/// Key state (pressed/released).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    Pressed,
    Released,
}

/// Result of event processing by a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventResponse {
    /// Continue processing, event not handled
    Continue,
    /// Event was handled, stop processing
    Handled,
    /// Event was handled and should be blocked from default behavior
    Blocked,
}

/// Trait that all plugins must implement.
pub trait Plugin: Send + Sync {
    /// Get plugin information.
    fn info(&self) -> &PluginInfo;

    /// Initialize the plugin. Called when the plugin is loaded.
    fn initialize(&mut self, ctx: &PluginContext) -> Result<()> {
        Ok(())
    }

    /// Handle a compositor event.
    /// 
    /// Returns EventResponse to indicate how the event was handled.
    fn on_event(&mut self, event: &CompositorEvent, ctx: &PluginContext) -> EventResponse {
        EventResponse::Continue
    }

    /// Called when configuration is reloaded.
    fn on_config_reload(&mut self, config: &toml::Value, ctx: &PluginContext) -> Result<()> {
        Ok(())
    }

    /// Clean up resources before unloading.
    fn shutdown(&mut self, ctx: &PluginContext) -> Result<()> {
        Ok(())
    }
}

/// Context provided to plugins for interacting with the compositor.
pub struct PluginContext {
    /// Handle to register callbacks
    pub hooks: HookRegistry,
    /// Plugin-specific configuration
    pub config: Option<toml::Value>,
}

impl PluginContext {
    /// Create a new plugin context.
    pub fn new(config: Option<toml::Value>) -> Self {
        Self {
            hooks: HookRegistry::new(),
            config,
        }
    }
}

/// Registry for plugin hooks.
pub struct HookRegistry {
    /// Registered hooks
    hooks: HashMap<String, Box<dyn Fn(&CompositorEvent) -> EventResponse + Send + Sync>>,
}

impl HookRegistry {
    /// Create a new hook registry.
    pub fn new() -> Self {
        Self {
            hooks: HashMap::new(),
        }
    }

    /// Register a hook handler.
    pub fn register<F>(&mut self, name: String, handler: F)
    where
        F: Fn(&CompositorEvent) -> EventResponse + Send + Sync + 'static,
    {
        self.hooks.insert(name, Box::new(handler));
    }

    /// Remove a hook handler.
    pub fn unregister(&mut self, name: &str) {
        self.hooks.remove(name);
    }

    /// Invoke a hook by name.
    pub fn invoke(&self, name: &str, event: &CompositorEvent) -> EventResponse {
        if let Some(hook) = self.hooks.get(name) {
            hook(event)
        } else {
            EventResponse::Continue
        }
    }

    /// Get the number of registered hooks.
    pub fn hook_count(&self) -> usize {
        self.hooks.len()
    }
}

impl Default for HookRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Plugin manager that loads and manages plugins.
pub struct PluginManager {
    /// Loaded plugins
    plugins: Vec<Box<dyn Plugin>>,
    /// Plugin contexts
    contexts: HashMap<String, PluginContext>,
}

impl PluginManager {
    /// Create a new plugin manager.
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
            contexts: HashMap::new(),
        }
    }

    /// Load a plugin.
    pub fn load(&mut self, mut plugin: Box<dyn Plugin>, config: Option<toml::Value>) -> Result<()> {
        let plugin_id = plugin.info().id.clone();
        
        // Check if already loaded
        if self.plugins.iter().any(|p| p.info().id == plugin_id) {
            anyhow::bail!("Plugin {} is already loaded", plugin_id);
        }

        let context = PluginContext::new(config);
        
        // Initialize the plugin
        plugin.initialize(&context)?;

        self.contexts.insert(plugin_id.clone(), context);
        self.plugins.push(plugin);

        log::info!("Loaded plugin: {}", plugin_id);
        Ok(())
    }

    /// Unload a plugin by ID.
    pub fn unload(&mut self, plugin_id: &str) -> Result<()> {
        let index = self.plugins
            .iter()
            .position(|p| p.info().id == plugin_id)
            .ok_or_else(|| anyhow::anyhow!("Plugin {} not found", plugin_id))?;

        let mut plugin = self.plugins.remove(index);
        let context = self.contexts.remove(plugin_id)
            .unwrap_or_else(|| PluginContext::new(None));

        plugin.shutdown(&context)?;

        log::info!("Unloaded plugin: {}", plugin_id);
        Ok(())
    }

    /// Get a list of loaded plugin IDs.
    pub fn loaded_plugins(&self) -> Vec<&str> {
        self.plugins.iter().map(|p| p.info().id.as_str()).collect()
    }

    /// Dispatch an event to all plugins.
    /// 
    /// Returns true if any plugin blocked the event.
    pub fn dispatch_event(&mut self, event: &CompositorEvent) -> bool {
        let mut blocked = false;

        for plugin in &mut self.plugins {
            let context = self.contexts.get_mut(plugin.info().id.as_str())
                .expect("Context should exist for loaded plugin");
            
            match plugin.on_event(event, context) {
                EventResponse::Handled => {
                    // Continue processing but note it was handled
                }
                EventResponse::Blocked => {
                    blocked = true;
                    break;
                }
                EventResponse::Continue => {
                    // Continue to next plugin
                }
            }
        }

        blocked
    }

    /// Reload configuration for all plugins.
    pub fn reload_configs(&mut self, configs: &HashMap<String, toml::Value>) -> Result<()> {
        for plugin in &mut self.plugins {
            let plugin_id = plugin.info().id.clone();
            if let Some(context) = self.contexts.get_mut(&plugin_id) {
                if let Some(config) = configs.get(&plugin_id) {
                    plugin.on_config_reload(config, context)?;
                }
            }
        }
        Ok(())
    }

    /// Get the number of loaded plugins.
    pub fn plugin_count(&self) -> usize {
        self.plugins.len()
    }
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}

// Re-export main traits and types
pub use {Plugin, PluginContext, PluginInfo, PluginManager, CompositorEvent, EventResponse};
