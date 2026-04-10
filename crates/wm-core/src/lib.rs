//! WM Core Library
//! 
//! Contains layout engines, configuration traits, and plugin interfaces.
//! Pure Rust logic with no Wayland dependencies.

pub mod layout_engine;
pub mod config;
pub mod plugin;

pub use layout_engine::*;
pub use config::*;
pub use plugin::*;
