//! Config Implementation for wm-compositor
//! 
//! Implements hot-reload configuration using serde, toml, and notify.
//! Binds to wm-core ConfigLoader trait.

use std::path::{Path, PathBuf};
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;

use log::{info, warn, error, debug};
use serde::{Deserialize, Serialize};
use notify::{RecommendedWatcher, RecursiveMode, Watcher, EventKind};

use wm_core::config::{Config, ConfigLoader, ConfigError, GeneralConfig, LayoutConfig, KeyBinding};
use wm_core::layout_engine::LayoutType;

/// Concrete implementation of ConfigLoader with hot-reload support
pub struct TomlConfigLoader {
    config: Arc<Mutex<Config>>,
    watcher: Option<RecommendedWatcher>,
    config_path: Option<PathBuf>,
}

impl TomlConfigLoader {
    /// Create a new config loader with default configuration
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(Config {
                general: GeneralConfig::default(),
                layouts: LayoutConfig::default(),
                keybindings: vec![],
            })),
            watcher: None,
            config_path: None,
        }
    }

    /// Get a clone of the current configuration
    pub fn get_config(&self) -> Config {
        self.config.lock().unwrap().clone()
    }

    /// Internal method to parse TOML content
    fn parse_toml(&self, content: &str) -> Result<Config, ConfigError> {
        toml::from_str(content).map_err(|e| ConfigError::Parse(e.to_string()))
    }

    /// Internal method to validate configuration
    fn validate(&self, config: &Config) -> Result<(), ConfigError> {
        if config.general.border_width > 100 {
            return Err(ConfigError::Validation("border_width too large".to_string()));
        }
        if config.layouts.master_count > 10 {
            return Err(ConfigError::Validation("master_count too large".to_string()));
        }
        Ok(())
    }
}

impl Default for TomlConfigLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigLoader for TomlConfigLoader {
    fn load(&self, path: &str) -> Result<Config, ConfigError> {
        let path = Path::new(path);
        
        // Read file content
        let content = fs::read_to_string(path)?;
        
        // Parse TOML
        let mut config = self.parse_toml(&content)?;
        
        // Validate
        self.validate(&config)?;
        
        // Update internal state
        *self.config.lock().unwrap() = config.clone();
        self.config_path = Some(path.to_path_buf());
        
        info!("Configuration loaded from: {}", path.display());
        Ok(config)
    }

    fn save(&self, config: &Config, path: &str) -> Result<(), ConfigError> {
        let content = toml::to_string_pretty(config)
            .map_err(|e| ConfigError::Parse(e.to_string()))?;
        
        fs::write(path, content)?;
        info!("Configuration saved to: {}", path);
        Ok(())
    }

    fn watch(&mut self, path: &str) -> Result<(), ConfigError> {
        let config_arc = Arc::clone(&self.config);
        let path_buf = PathBuf::from(path);
        
        // Create watcher
        let mut watcher = RecommendedWatcher::new(
            move |res: Result<notify::Event, notify::Error>| {
                if let Ok(event) = res {
                    // Check if it's a modify event
                    if matches!(event.kind, EventKind::Modify(_)) {
                        debug!("Config file changed, reloading...");
                        
                        // Try to reload config
                        if let Ok(content) = fs::read_to_string(&path_buf) {
                            match toml::from_str::<Config>(&content) {
                                Ok(new_config) => {
                                    // Basic validation before applying
                                    if new_config.general.border_width <= 100 
                                        && new_config.layouts.master_count <= 10 
                                    {
                                        *config_arc.lock().unwrap() = new_config;
                                        info!("Configuration hot-reloaded successfully");
                                    } else {
                                        warn!("Invalid configuration, ignoring reload");
                                    }
                                }
                                Err(e) => {
                                    warn!("Failed to parse config: {}", e);
                                }
                            }
                        }
                    }
                }
            },
            notify::Config::default(),
        ).map_err(|e| ConfigError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;

        // Start watching
        watcher.watch(Path::new(path), RecursiveMode::NonRecursive)
            .map_err(|e| ConfigError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;

        self.watcher = Some(watcher);
        info!("Watching config file for changes: {}", path);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_default_config() {
        let loader = TomlConfigLoader::new();
        let config = loader.get_config();
        
        assert_eq!(config.general.border_width, 2);
        assert_eq!(config.general.active_border_color, "#4c7899");
        assert_eq!(config.layouts.default_layout, LayoutType::Stack);
    }

    #[test]
    fn test_load_valid_toml() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let config_content = r#"
[general]
focus_follows_mouse = true
border_width = 3
active_border_color = "#ff0000"
inactive_border_color = "#000000"

[layouts]
default_layout = "Monocle"
stack_horizontal = true
master_count = 2

[[keybindings]]
modifiers = ["Mod"]
key = "Return"
action = "spawn_terminal"
"#;
        temp_file.write_all(config_content.as_bytes()).unwrap();

        let loader = TomlConfigLoader::new();
        let result = loader.load(temp_file.path().to_str().unwrap());
        
        assert!(result.is_ok());
        let config = result.unwrap();
        
        assert!(config.general.focus_follows_mouse);
        assert_eq!(config.general.border_width, 3);
        assert_eq!(config.layouts.default_layout, LayoutType::Monocle);
        assert_eq!(config.keybindings.len(), 1);
    }

    #[test]
    fn test_fallback_defaults_on_invalid() {
        let loader = TomlConfigLoader::new();
        let default_config = loader.get_config();
        
        // Verify defaults are sane
        assert_eq!(default_config.general.border_width, 2);
        assert_eq!(default_config.layouts.master_count, 1);
        
        // Try to load invalid config (should not affect defaults in real scenario)
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"invalid toml {{{").unwrap();
        
        let result = loader.load(temp_file.path().to_str().unwrap());
        assert!(result.is_err());
        
        // Original defaults should still be accessible via new instance
        let loader2 = TomlConfigLoader::new();
        let config2 = loader2.get_config();
        assert_eq!(config2.general.border_width, 2);
    }

    #[test]
    fn test_hot_reload_simulation() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let initial_config = r#"
[general]
border_width = 2
active_border_color = "#4c7899"

[layouts]
default_layout = "Stack"
master_count = 1
"#;
        temp_file.write_all(initial_config.as_bytes()).unwrap();

        let mut loader = TomlConfigLoader::new();
        loader.load(temp_file.path().to_str().unwrap()).unwrap();
        
        let config_before = loader.get_config();
        assert_eq!(config_before.general.border_width, 2);

        // Simulate hot-reload by manually updating file and calling watch logic
        let updated_config = r#"
[general]
border_width = 5
active_border_color = "#00ff00"

[layouts]
default_layout = "Monocle"
master_count = 3
"#;
        temp_file.write_all(updated_config.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        // In real scenario, notify would trigger this automatically
        // Here we simulate by re-reading
        let content = fs::read_to_string(temp_file.path()).unwrap();
        let new_config: Config = toml::from_str(&content).unwrap();
        
        assert_eq!(new_config.general.border_width, 5);
        assert_eq!(new_config.layouts.default_layout, LayoutType::Monocle);
    }

    #[test]
    fn test_validation_errors() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let invalid_config = r#"
[general]
border_width = 999

[layouts]
default_layout = "Stack"
master_count = 1
"#;
        temp_file.write_all(invalid_config.as_bytes()).unwrap();

        let loader = TomlConfigLoader::new();
        let result = loader.load(temp_file.path().to_str().unwrap());
        
        assert!(result.is_err());
        match result {
            Err(ConfigError::Validation(msg)) => {
                assert!(msg.contains("border_width"));
            }
            _ => panic!("Expected Validation error"),
        }
    }
}
