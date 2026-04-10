//! Config Reload Integration Tests

use wm_compositor::config::TomlConfigLoader;
use wm_core::config::ConfigLoader;
use wm_core::layout_engine::LayoutType;
use std::io::Write;
use tempfile::NamedTempFile;
use std::fs;
use std::thread;
use std::time::Duration;

#[test]
fn test_config_validation_valid() {
    let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
    
    let valid_config = r#"
[general]
focus_follows_mouse = false
border_width = 2
active_border_color = "#4c7899"
inactive_border_color = "#282828"

[layouts]
default_layout = "Stack"
stack_horizontal = false
master_count = 1

[[keybindings]]
modifiers = ["Mod"]
key = "Return"
action = "spawn_terminal"
"#;
    
    temp_file.write_all(valid_config.as_bytes()).unwrap();
    
    let loader = TomlConfigLoader::new();
    let result = loader.load(temp_file.path().to_str().unwrap());
    
    assert!(result.is_ok(), "Valid config should load successfully");
    let config = result.unwrap();
    
    assert_eq!(config.general.border_width, 2);
    assert_eq!(config.general.active_border_color, "#4c7899");
    assert_eq!(config.layouts.default_layout, LayoutType::Stack);
    assert_eq!(config.keybindings.len(), 1);
}

#[test]
fn test_fallback_defaults() {
    let loader = TomlConfigLoader::new();
    let default_config = loader.get_config();
    
    assert_eq!(default_config.general.border_width, 2);
    assert_eq!(default_config.general.active_border_color, "#4c7899");
    assert_eq!(default_config.layouts.default_layout, LayoutType::Stack);
    assert_eq!(default_config.layouts.master_count, 1);
    
    let mut temp_file = NamedTempFile::new().unwrap();
    temp_file.write_all(b"not valid toml {{{").unwrap();
    
    let result = loader.load(temp_file.path().to_str().unwrap());
    assert!(result.is_err(), "Invalid config should return error");
    
    let loader2 = TomlConfigLoader::new();
    let config2 = loader2.get_config();
    assert_eq!(config2.general.border_width, 2);
}

#[test]
fn test_hot_reload_simulation() {
    let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
    
    let initial_config = r#"
[general]
border_width = 2
active_border_color = "#4c7899"

[layouts]
default_layout = "Stack"
master_count = 1
"#;
    
    temp_file.write_all(initial_config.as_bytes()).unwrap();
    temp_file.flush().unwrap();
    
    let mut loader = TomlConfigLoader::new();
    loader.load(temp_file.path().to_str().unwrap()).unwrap();
    
    let config_before = loader.get_config();
    assert_eq!(config_before.general.border_width, 2);
    assert_eq!(config_before.layouts.default_layout, LayoutType::Stack);
    
    let updated_config = r#"
[general]
border_width = 5
active_border_color = "#00ff00"

[layouts]
default_layout = "Monocle"
master_count = 3
"#;
    
    fs::write(temp_file.path(), updated_config).unwrap();
    thread::sleep(Duration::from_millis(10));
    
    let result = loader.load(temp_file.path().to_str().unwrap());
    assert!(result.is_ok());
    
    let config_after = loader.get_config();
    assert_eq!(config_after.general.border_width, 5);
    assert_eq!(config_after.general.active_border_color, "#00ff00");
    assert_eq!(config_after.layouts.default_layout, LayoutType::Monocle);
    assert_eq!(config_after.layouts.master_count, 3);
}

#[test]
fn test_validation_rejects_invalid_values() {
    let mut temp_file = NamedTempFile::new().unwrap();
    
    let invalid_config = r#"
[general]
border_width = 999
active_border_color = "#ff0000"

[layouts]
default_layout = "Stack"
master_count = 1
"#;
    
    temp_file.write_all(invalid_config.as_bytes()).unwrap();
    
    let loader = TomlConfigLoader::new();
    let result = loader.load(temp_file.path().to_str().unwrap());
    
    assert!(result.is_err(), "Should reject border_width > 100");
    
    match result {
        Err(wm_core::config::ConfigError::Validation(msg)) => {
            assert!(msg.contains("border_width"), "Error should mention border_width");
        }
        _ => panic!("Expected Validation error"),
    }
}

#[test]
fn test_sequential_reloads() {
    let mut temp_file = NamedTempFile::new().unwrap();
    let loader = TomlConfigLoader::new();
    
    let config1 = r#"
[general]
border_width = 2
active_border_color = "#111111"
[layouts]
default_layout = "Stack"
master_count = 1
"#;
    fs::write(temp_file.path(), config1).unwrap();
    loader.load(temp_file.path().to_str().unwrap()).unwrap();
    assert_eq!(loader.get_config().general.border_width, 2);
    
    let config2 = r#"
[general]
border_width = 4
active_border_color = "#222222"
[layouts]
default_layout = "Monocle"
master_count = 2
"#;
    fs::write(temp_file.path(), config2).unwrap();
    loader.load(temp_file.path().to_str().unwrap()).unwrap();
    assert_eq!(loader.get_config().general.border_width, 4);
    assert_eq!(loader.get_config().layouts.default_layout, LayoutType::Monocle);
    
    let config3 = r#"
[general]
border_width = 6
active_border_color = "#333333"
[layouts]
default_layout = "Stack"
master_count = 3
"#;
    fs::write(temp_file.path(), config3).unwrap();
    loader.load(temp_file.path().to_str().unwrap()).unwrap();
    assert_eq!(loader.get_config().general.border_width, 6);
    assert_eq!(loader.get_config().layouts.master_count, 3);
}
