//! Plugin Module
//! 
//! Provides plugin interface and management structures.

use crate::layout_engine::{View, Rect, WorkspaceId};
use crate::config::Config;

/// Events that plugins can hook into
#[derive(Debug, Clone)]
pub enum CompositorEvent {
    ViewCreated(View),
    ViewDestroyed(usize),
    ViewFocused(usize),
    WorkspaceChanged(WorkspaceId),
    ConfigReloaded(Config),
    KeyPressed { modifiers: Vec<String>, key: String },
}

/// Plugin trait for extending compositor functionality
pub trait Plugin: Send + Sync {
    /// Get plugin name
    fn name(&self) -> &str;
    
    /// Get plugin version
    fn version(&self) -> &str;
    
    /// Initialize plugin
    fn init(&mut self) -> Result<(), PluginError>;
    
    /// Handle compositor event
    fn on_event(&mut self, event: &CompositorEvent) -> Result<(), PluginError>;
    
    /// Shutdown plugin
    fn shutdown(&mut self) -> Result<(), PluginError>;
}

/// Plugin error types
#[derive(Debug, thiserror::Error)]
pub enum PluginError {
    #[error("Initialization failed: {0}")]
    InitFailed(String),
    
    #[error("Event handling failed: {0}")]
    EventError(String),
    
    #[error("Shutdown failed: {0}")]
    ShutdownError(String),
}

/// Plugin manager to handle multiple plugins
pub struct PluginManager {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginManager {
    pub fn new() -> Self {
        Self { plugins: vec![] }
    }
    
    /// Register a plugin
    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }
    
    /// Initialize all registered plugins
    pub fn init_all(&mut self) -> Vec<Result<(), PluginError>> {
        self.plugins
            .iter_mut()
            .map(|plugin| plugin.init())
            .collect()
    }
    
    /// Dispatch event to all plugins
    pub fn dispatch(&mut self, event: &CompositorEvent) -> Vec<Result<(), PluginError>> {
        self.plugins
            .iter_mut()
            .map(|plugin| plugin.on_event(event))
            .collect()
    }
    
    /// Shutdown all plugins
    pub fn shutdown_all(&mut self) -> Vec<Result<(), PluginError>> {
        self.plugins
            .iter_mut()
            .rev()
            .map(|plugin| plugin.shutdown())
            .collect()
    }
    
    /// Get number of registered plugins
    pub fn count(&self) -> usize {
        self.plugins.len()
    }
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}
