//! LayoutEngine module for window layout strategies.
//!
//! Supports multiple layout modes:
//! - Monocle: Single window takes full screen
//! - Stack: Windows stacked on top of each other

use crate::core::window_manager::{View, ViewGeometry};
use anyhow::Result;

/// Layout mode enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayoutMode {
    /// Single window takes full screen
    #[default]
    Monocle,
    /// Windows stacked with visible borders
    Stack,
}

/// Layout information for a view.
#[derive(Debug, Clone)]
pub struct LayoutInfo {
    /// The view ID
    pub view_id: u32,
    /// Computed geometry for this view
    pub geometry: ViewGeometry,
    /// Whether this view is currently visible
    pub visible: bool,
}

/// Result of a layout computation.
#[derive(Debug, Clone)]
pub struct LayoutResult {
    /// Layout information for each view
    pub layouts: Vec<LayoutInfo>,
    /// The layout mode used
    pub mode: LayoutMode,
}

/// Trait for layout engines.
pub trait LayoutStrategy: Send + Sync {
    /// Get the name of this layout strategy.
    fn name(&self) -> &str;

    /// Compute layout for the given views.
    /// 
    /// # Arguments
    /// * `views` - Slice of views to layout
    /// * `output_width` - Width of the output area
    /// * `output_height` - Height of the output area
    /// * `focused_id` - ID of the currently focused view (if any)
    fn compute_layout(
        &self,
        views: &[View],
        output_width: i32,
        output_height: i32,
        focused_id: Option<u32>,
    ) -> LayoutResult;
}

/// Monocle layout strategy - single window takes full screen.
pub struct MonocleLayout;

impl LayoutStrategy for MonocleLayout {
    fn name(&self) -> &str {
        "Monocle"
    }

    fn compute_layout(
        &self,
        views: &[View],
        output_width: i32,
        output_height: i32,
        focused_id: Option<u32>,
    ) -> LayoutResult {
        let mut layouts = Vec::new();

        for view in views {
            let is_focused = Some(view.id) == focused_id;
            layouts.push(LayoutInfo {
                view_id: view.id,
                geometry: if is_focused {
                    ViewGeometry {
                        x: 0,
                        y: 0,
                        width: output_width,
                        height: output_height,
                    }
                } else {
                    // Non-focused windows are hidden in monocle mode
                    ViewGeometry {
                        x: 0,
                        y: 0,
                        width: 0,
                        height: 0,
                    }
                },
                visible: is_focused,
            });
        }

        LayoutResult {
            layouts,
            mode: LayoutMode::Monocle,
        }
    }
}

/// Stack layout strategy - windows stacked with visible borders.
pub struct StackLayout {
    /// Border size between windows
    pub border_size: i32,
    /// Gap around the edge of the screen
    pub gap_size: i32,
}

impl Default for StackLayout {
    fn default() -> Self {
        Self {
            border_size: 2,
            gap_size: 4,
        }
    }
}

impl LayoutStrategy for StackLayout {
    fn name(&self) -> &str {
        "Stack"
    }

    fn compute_layout(
        &self,
        views: &[View],
        output_width: i32,
        output_height: i32,
        focused_id: Option<u32>,
    ) -> LayoutResult {
        let mut layouts = Vec::new();
        
        let available_width = output_width - (2 * self.gap_size);
        let available_height = output_height - (2 * self.gap_size);

        for (index, view) in views.iter().enumerate() {
            let is_focused = Some(view.id) == focused_id;
            
            // In stack mode, all windows are visible but layered
            // Focused window is on top, others are slightly smaller
            let (x, y, width, height) = if is_focused {
                (
                    self.gap_size,
                    self.gap_size,
                    available_width,
                    available_height,
                )
            } else {
                // Non-focused windows are slightly smaller and centered
                let shrink = 50 + (index as i32 * 10);
                (
                    self.gap_size + shrink / 2,
                    self.gap_size + shrink / 2,
                    (available_width - shrink).max(100),
                    (available_height - shrink).max(100),
                )
            };

            layouts.push(LayoutInfo {
                view_id: view.id,
                geometry: ViewGeometry { x, y, width, height },
                visible: true,
            });
        }

        LayoutResult {
            layouts,
            mode: LayoutMode::Stack,
        }
    }
}

/// Main layout engine that manages layout strategies.
pub struct LayoutEngine {
    /// Current layout strategy
    current_strategy: Box<dyn LayoutStrategy>,
    /// Available layout strategies
    strategies: Vec<Box<dyn LayoutStrategy>>,
}

impl LayoutEngine {
    /// Create a new layout engine with default strategy.
    pub fn new() -> Self {
        let monocle = Box::new(MonocleLayout);
        let stack = Box::new(StackLayout::default());
        
        let strategies: Vec<Box<dyn LayoutStrategy>> = vec![monocle, stack];
        let current_strategy = Box::new(MonocleLayout);

        Self {
            current_strategy,
            strategies,
        }
    }

    /// Create with a specific initial strategy.
    pub fn with_strategy(strategy: LayoutMode) -> Self {
        let mut engine = Self::new();
        engine.set_strategy(strategy);
        engine
    }

    /// Get the current layout mode.
    pub fn current_mode(&self) -> LayoutMode {
        match self.current_strategy.name() {
            "Monocle" => LayoutMode::Monocle,
            "Stack" => LayoutMode::Stack,
            _ => LayoutMode::Monocle,
        }
    }

    /// Set the layout strategy.
    pub fn set_strategy(&mut self, mode: LayoutMode) {
        match mode {
            LayoutMode::Monocle => {
                self.current_strategy = Box::new(MonocleLayout);
            }
            LayoutMode::Stack => {
                self.current_strategy = Box::new(StackLayout::default());
            }
        }
    }

    /// Get available layout strategies.
    pub fn available_strategies(&self) -> Vec<&str> {
        self.strategies.iter().map(|s| s.name()).collect()
    }

    /// Compute layout using the current strategy.
    pub fn compute(&self, views: &[View], width: i32, height: i32, focused: Option<u32>) -> LayoutResult {
        self.current_strategy.compute_layout(views, width, height, focused)
    }

    /// Cycle to the next layout strategy.
    pub fn cycle_strategy(&mut self) {
        let current_name = self.current_strategy.name();
        let mut found = false;
        
        for strategy in &self.strategies {
            if found {
                // Clone the strategy (we'd need Clone trait for this)
                // For now, just set based on name
                match strategy.name() {
                    "Monocle" => self.current_strategy = Box::new(MonocleLayout),
                    "Stack" => self.current_strategy = Box::new(StackLayout::default()),
                    _ => {}
                }
                return;
            }
            if strategy.name() == current_name {
                found = true;
            }
        }
        
        // Wrap around to first
        if let Some(first) = self.strategies.first() {
            match first.name() {
                "Monocle" => self.current_strategy = Box::new(MonocleLayout),
                "Stack" => self.current_strategy = Box::new(StackLayout::default()),
                _ => {}
            }
        }
    }
}

impl Default for LayoutEngine {
    fn default() -> Self {
        Self::new()
    }
}
