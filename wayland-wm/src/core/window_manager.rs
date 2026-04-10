//! WindowManager module for handling surfaces, outputs, and views.

use anyhow::Result;
use std::collections::HashMap;

/// Represents a Wayland surface/view.
#[derive(Debug, Clone)]
pub struct View {
    /// Unique identifier for the view
    pub id: u32,
    /// Title of the window
    pub title: Option<String>,
    /// App ID (for XDG shells)
    pub app_id: Option<String>,
    /// Whether the view is focused
    pub focused: bool,
    /// Geometry of the view
    pub geometry: ViewGeometry,
}

/// Geometry information for a view.
#[derive(Debug, Clone, Default)]
pub struct ViewGeometry {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Represents an output (monitor).
#[derive(Debug, Clone)]
pub struct Output {
    /// Unique identifier for the output
    pub id: u32,
    /// Name of the output (e.g., "HDMI-A-1")
    pub name: String,
    /// Physical size in mm
    pub physical_size: (i32, i32),
    /// Current mode (resolution + refresh rate)
    pub current_mode: OutputMode,
    /// Available modes
    pub modes: Vec<OutputMode>,
    /// Scale factor
    pub scale: f64,
    /// Transform (rotation)
    pub transform: OutputTransform,
}

/// Output mode (resolution and refresh rate).
#[derive(Debug, Clone)]
pub struct OutputMode {
    pub width: i32,
    pub height: i32,
    pub refresh_rate: i32, // in mHz
}

/// Output transform (rotation/flip).
#[derive(Debug, Clone, Copy, Default)]
pub enum OutputTransform {
    #[default]
    Normal,
    Rotated90,
    Rotated180,
    Rotated270,
    Flipped,
    FlippedRotated90,
    FlippedRotated180,
    FlippedRotated270,
}

/// Main window manager structure.
///
/// Manages all surfaces, outputs, and input devices.
pub struct WindowManager {
    /// All active views
    views: HashMap<u32, View>,
    /// All active outputs
    outputs: HashMap<u32, Output>,
    /// Currently focused view
    focused_view: Option<u32>,
    /// Next available view ID
    next_view_id: u32,
    /// Next available output ID
    next_output_id: u32,
}

impl WindowManager {
    /// Create a new window manager.
    pub fn new() -> Self {
        Self {
            views: HashMap::new(),
            outputs: HashMap::new(),
            focused_view: None,
            next_view_id: 1,
            next_output_id: 1,
        }
    }

    /// Add a new view.
    pub fn add_view(&mut self, title: Option<String>, app_id: Option<String>) -> u32 {
        let id = self.next_view_id;
        self.next_view_id += 1;

        let view = View {
            id,
            title,
            app_id,
            focused: false,
            geometry: ViewGeometry::default(),
        };

        self.views.insert(id, view);
        id
    }

    /// Remove a view by ID.
    pub fn remove_view(&mut self, id: u32) -> Option<View> {
        if self.focused_view == Some(id) {
            self.focused_view = None;
        }
        self.views.remove(&id)
    }

    /// Get a view by ID.
    pub fn get_view(&self, id: u32) -> Option<&View> {
        self.views.get(&id)
    }

    /// Get a mutable reference to a view by ID.
    pub fn get_view_mut(&mut self, id: u32) -> Option<&mut View> {
        self.views.get_mut(&id)
    }

    /// Add a new output.
    pub fn add_output(&mut self, name: String) -> u32 {
        let id = self.next_output_id;
        self.next_output_id += 1;

        let output = Output {
            id,
            name,
            physical_size: (0, 0),
            current_mode: OutputMode {
                width: 0,
                height: 0,
                refresh_rate: 0,
            },
            modes: Vec::new(),
            scale: 1.0,
            transform: OutputTransform::default(),
        };

        self.outputs.insert(id, output);
        id
    }

    /// Remove an output by ID.
    pub fn remove_output(&mut self, id: u32) -> Option<Output> {
        self.outputs.remove(&id)
    }

    /// Get an output by ID.
    pub fn get_output(&self, id: u32) -> Option<&Output> {
        self.outputs.get(&id)
    }

    /// Focus a view.
    pub fn focus_view(&mut self, id: u32) -> Result<()> {
        if !self.views.contains_key(&id) {
            anyhow::bail!("View {} not found", id);
        }

        // Unfocus previous
        if let Some(prev_id) = self.focused_view {
            if let Some(prev_view) = self.views.get_mut(&prev_id) {
                prev_view.focused = false;
            }
        }

        // Focus new
        if let Some(view) = self.views.get_mut(&id) {
            view.focused = true;
            self.focused_view = Some(id);
        }

        Ok(())
    }

    /// Get the currently focused view.
    pub fn get_focused_view(&self) -> Option<&View> {
        self.focused_view.and_then(|id| self.views.get(&id))
    }

    /// Get all views.
    pub fn views(&self) -> impl Iterator<Item = &View> {
        self.views.values()
    }

    /// Get all outputs.
    pub fn outputs(&self) -> impl Iterator<Item = &Output> {
        self.outputs.values()
    }

    /// Get the number of views.
    pub fn view_count(&self) -> usize {
        self.views.len()
    }

    /// Get the number of outputs.
    pub fn output_count(&self) -> usize {
        self.outputs.len()
    }
}

impl Default for WindowManager {
    fn default() -> Self {
        Self::new()
    }
}
