//! Core modules for the Wayland compositor.
//!
//! This module contains the fundamental building blocks:
//! - EventLoop: Main event processing loop
//! - WindowManager: Surface and output management
//! - LayoutEngine: Window layout strategies

pub mod event_loop;
pub mod window_manager;
pub mod layout_engine;

pub use event_loop::EventLoop;
pub use window_manager::WindowManager;
pub use layout_engine::LayoutEngine;
