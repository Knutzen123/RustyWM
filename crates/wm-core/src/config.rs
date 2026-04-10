//! Configuration Module
//! 
//! Provides configuration traits and structures for the WM.

use serde::{Deserialize, Serialize};
use crate::layout_engine::LayoutType;

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub general: GeneralConfig,
    pub layouts: LayoutConfig,
    pub keybindings: Vec<KeyBinding>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub focus_follows_mouse: bool,
    pub border_width: u32,
    pub active_border_color: String,
    pub inactive_border_color: String,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            focus_follows_mouse: false,
            border_width: 2,
            active_border_color: "#4c7899".to_string(),
            inactive_border_color: "#282828".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutConfig {
    pub default_layout: LayoutType,
    pub stack_horizontal: bool,
    pub master_count: usize,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            default_layout: LayoutType::Stack,
            stack_horizontal: false,
            master_count: 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBinding {
    pub modifiers: Vec<String>,
    pub key: String,
    pub action: String,
}

/// Trait for configuration loading
pub trait ConfigLoader: Send + Sync {
    /// Load configuration from path
    fn load(&self, path: &str) -> Result<Config, ConfigError>;
    
    /// Save configuration to path
    fn save(&self, config: &Config, path: &str) -> Result<(), ConfigError>;
    
    /// Watch for configuration changes (hot-reload)
    fn watch(&mut self, path: &str) -> Result<(), ConfigError>;
}

/// Configuration error types
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Parse error: {0}")]
    Parse(String),
    
    #[error("Validation error: {0}")]
    Validation(String),
}

/// Default implementation placeholder
pub struct DefaultConfigLoader;

impl ConfigLoader for DefaultConfigLoader {
    fn load(&self, _path: &str) -> Result<Config, ConfigError> {
        Ok(Config {
            general: GeneralConfig::default(),
            layouts: LayoutConfig::default(),
            keybindings: vec![],
        })
    }
    
    fn save(&self, _config: &Config, _path: &str) -> Result<(), ConfigError> {
        Ok(())
    }
    
    fn watch(&mut self, _path: &str) -> Result<(), ConfigError> {
        Ok(())
    }
}
