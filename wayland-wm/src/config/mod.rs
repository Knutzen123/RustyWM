//! Config module for loading and managing compositor configuration.
//!
//! Supports hot-reload of configuration files using notify.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs;
use std::sync::Arc;
use std::time::Duration;

/// Main configuration structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// General settings
    #[serde(default)]
    pub general: GeneralConfig,
    
    /// Layout settings
    #[serde(default)]
    pub layout: LayoutConfig,
    
    /// Keybindings
    #[serde(default)]
    pub keybindings: Vec<KeyBinding>,
    
    /// Plugin settings
    #[serde(default)]
    pub plugins: Vec<PluginConfig>,
}

/// General configuration options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    /// Compositor name
    #[serde(default = "default_name")]
    pub name: String,
    
    /// Enable logging
    #[serde(default = "default_true")]
    pub enable_logging: bool,
    
    /// Log level (trace, debug, info, warn, error)
    #[serde(default = "default_log_level")]
    pub log_level: String,
    
    /// Cursor theme
    #[serde(default)]
    pub cursor_theme: Option<String>,
    
    /// Cursor size
    #[serde(default = "default_cursor_size")]
    pub cursor_size: u32,
}

/// Layout configuration options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutConfig {
    /// Default layout mode (monocle, stack)
    #[serde(default = "default_layout_mode")]
    pub default_mode: String,
    
    /// Border width in pixels
    #[serde(default = "default_border_width")]
    pub border_width: u32,
    
    /// Active border color (RGB hex)
    #[serde(default = "default_active_color")]
    pub active_border_color: String,
    
    /// Inactive border color (RGB hex)
    #[serde(default = "default_inactive_color")]
    pub inactive_border_color: String,
    
    /// Gap size in pixels
    #[serde(default)]
    pub gap_size: u32,
}

/// Key binding definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBinding {
    /// Modifier keys (e.g., "Mod4", "Mod4+Shift")
    pub modifiers: String,
    
    /// Key name (e.g., "Return", "q", "Tab")
    pub key: String,
    
    /// Action to perform
    pub action: String,
    
    /// Optional arguments for the action
    #[serde(default)]
    pub args: Vec<String>,
}

/// Plugin configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    /// Plugin name/identifier
    pub name: String,
    
    /// Whether the plugin is enabled
    #[serde(default = "default_true")]
    pub enabled: bool,
    
    /// Plugin-specific configuration
    #[serde(default)]
    pub config: toml::Value,
}

fn default_name() -> String {
    "wayland_wm".to_string()
}

fn default_true() -> bool {
    true
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_cursor_size() -> u32 {
    24
}

fn default_layout_mode() -> String {
    "monocle".to_string()
}

fn default_border_width() -> u32 {
    2
}

fn default_active_color() -> String {
    "#4c7899".to_string()
}

fn default_inactive_color() -> String {
    "#333333".to_string()
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            name: default_name(),
            enable_logging: default_true(),
            log_level: default_log_level(),
            cursor_theme: None,
            cursor_size: default_cursor_size(),
        }
    }
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            default_mode: default_layout_mode(),
            border_width: default_border_width(),
            active_border_color: default_active_color(),
            inactive_border_color: default_inactive_color(),
            gap_size: 0,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            layout: LayoutConfig::default(),
            keybindings: Vec::new(),
            plugins: Vec::new(),
        }
    }
}

/// Configuration loader with hot-reload support.
pub struct ConfigLoader {
    /// Current configuration
    config: Arc<Config>,
    /// Path to the configuration file
    config_path: PathBuf,
    /// File watcher (placeholder)
    _watcher: Option<()>, // Would be notify::RecommendedWatcher in real impl
}

impl ConfigLoader {
    /// Create a new config loader from a file path.
    pub fn new<P: AsRef<Path>>(config_path: P) -> Result<Self> {
        let config_path = config_path.as_ref().to_path_buf();
        
        let config = if config_path.exists() {
            Self::load_from_file(&config_path)?
        } else {
            Config::default()
        };

        Ok(Self {
            config: Arc::new(config),
            config_path,
            _watcher: None,
        })
    }

    /// Load configuration from a file.
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Config> {
        let content = fs::read_to_string(path.as_ref())
            .with_context(|| format!("Failed to read config file: {:?}", path.as_ref()))?;
        
        let config: Config = toml::from_str(&content)
            .with_context(|| "Failed to parse TOML configuration")?;
        
        Ok(config)
    }

    /// Get the current configuration.
    pub fn config(&self) -> Arc<Config> {
        Arc::clone(&self.config)
    }

    /// Reload configuration from file.
    pub fn reload(&mut self) -> Result<Arc<Config>> {
        let new_config = Self::load_from_file(&self.config_path)?;
        self.config = Arc::new(new_config);
        Ok(Arc::clone(&self.config))
    }

    /// Start watching for configuration changes.
    /// 
    /// This would use notify crate in a real implementation.
    pub fn start_watch<F>(&mut self, callback: F) -> Result<()>
    where
        F: Fn(Config) + Send + 'static,
    {
        // Placeholder for notify integration
        // In real implementation:
        // 1. Create notify::RecommendedWatcher
        // 2. Watch config_path
        // 3. On event, call reload() and then callback()
        
        log::info!("Config watch started (placeholder implementation)");
        
        Ok(())
    }

    /// Stop watching for configuration changes.
    pub fn stop_watch(&mut self) {
        self._watcher = None;
        log::info!("Config watch stopped");
    }

    /// Get the config file path.
    pub fn config_path(&self) -> &Path {
        &self.config_path
    }

    /// Save current configuration to file.
    pub fn save(&self) -> Result<()> {
        let content = toml::to_string_pretty(self.config.as_ref())
            .context("Failed to serialize config to TOML")?;
        
        fs::write(&self.config_path, content)
            .with_context(|| format!("Failed to write config file: {:?}", self.config_path))?;
        
        Ok(())
    }
}

/// Default configuration file paths to check.
pub const DEFAULT_CONFIG_PATHS: &[&str] = &[
    "~/.config/wayland_wm/config.toml",
    "/etc/wayland_wm/config.toml",
];

/// Get the default configuration path.
pub fn get_default_config_path() -> PathBuf {
    // Expand tilde and check standard locations
    if let Some(home) = std::env::var_os("HOME") {
        let path = PathBuf::from(home).join(".config/wayland_wm/config.toml");
        if path.exists() {
            return path;
        }
    }
    
    // Fall back to system config
    PathBuf::from("/etc/wayland_wm/config.toml")
}
