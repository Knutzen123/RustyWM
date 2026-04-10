//! Layout Engine Module
//! 
//! Provides tiling layout algorithms (Monocle, Stack) with pure Rust geometry.
//! No Wayland dependencies - operates on abstract Rect and View structures.

use serde::{Deserialize, Serialize};

/// Represents a rectangular area on screen
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self { x, y, width, height }
    }
}

/// Represents a window/view in the compositor
#[derive(Debug, Clone)]
pub struct View {
    pub id: usize,
    pub title: String,
    pub is_focused: bool,
}

impl View {
    pub fn new(id: usize, title: &str) -> Self {
        Self {
            id,
            title: title.to_string(),
            is_focused: false,
        }
    }
}

/// Workspace identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkspaceId(pub usize);

/// Monitor identifier  
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MonitorId(pub usize);

/// Monitor description with geometry
#[derive(Debug, Clone)]
pub struct Monitor {
    pub id: MonitorId,
    pub name: String,
    pub rect: Rect,
}

impl Monitor {
    pub fn new(id: MonitorId, name: &str, rect: Rect) -> Self {
        Self { id, name: name.to_string(), rect }
    }
}

/// Layout strategy types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutType {
    Monocle,
    Stack,
}

/// Result of layout calculation
#[derive(Debug, Clone)]
pub struct LayoutResult {
    pub view_id: usize,
    pub rect: Rect,
}

/// Layout Engine Trait
pub trait LayoutEngine: Send + Sync {
    /// Get the layout type
    fn layout_type(&self) -> LayoutType;
    
    /// Calculate positions for all views in a workspace
    fn calculate(&self, views: &[View], monitor_rect: Rect) -> Vec<LayoutResult>;
    
    /// Handle resize event
    fn resize(&mut self, view_id: usize, delta_x: i32, delta_y: i32, delta_w: i32, delta_h: i32);
}

/// Monocle Layout - All windows fill the entire screen, stacked on top of each other
pub struct MonocleLayout;

impl MonocleLayout {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MonocleLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutEngine for MonocleLayout {
    fn layout_type(&self) -> LayoutType {
        LayoutType::Monocle
    }
    
    fn calculate(&self, views: &[View], monitor_rect: Rect) -> Vec<LayoutResult> {
        views
            .iter()
            .map(|view| LayoutResult {
                view_id: view.id,
                rect: monitor_rect,
            })
            .collect()
    }
    
    fn resize(&mut self, _view_id: usize, _delta_x: i32, _delta_y: i32, _delta_w: i32, _delta_h: i32) {
        // Monocle ignores resize requests - all windows fill the screen
    }
}

/// Stack Layout - Windows are tiled vertically or horizontally
pub struct StackLayout {
    /// If true, stack horizontally; otherwise vertically
    horizontal: bool,
    /// Number of master windows (full size)
    master_count: usize,
}

impl StackLayout {
    pub fn new(horizontal: bool, master_count: usize) -> Self {
        Self { horizontal, master_count }
    }
    
    pub fn with_defaults() -> Self {
        Self::new(false, 1)
    }
}

impl Default for StackLayout {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl LayoutEngine for StackLayout {
    fn layout_type(&self) -> LayoutType {
        LayoutType::Stack
    }
    
    fn calculate(&self, views: &[View], monitor_rect: Rect) -> Vec<LayoutResult> {
        if views.is_empty() {
            return vec![];
        }
        
        let mut results = Vec::with_capacity(views.len());
        let total_views = views.len();
        
        if self.horizontal {
            // Horizontal stacking: master(s) on left, others stacked on right
            let master_width = if total_views > self.master_count && self.master_count > 0 {
                monitor_rect.width / 2
            } else {
                monitor_rect.width
            };
            
            let mut current_x = monitor_rect.x;
            let mut current_y = monitor_rect.y;
            
            for (i, view) in views.iter().enumerate() {
                let is_master = i < self.master_count;
                
                let (width, height) = if is_master {
                    (master_width, monitor_rect.height)
                } else {
                    let remaining_views = total_views - self.master_count;
                    if remaining_views > 0 {
                        (monitor_rect.width - master_width, monitor_rect.height / remaining_views as u32)
                    } else {
                        (monitor_rect.width, monitor_rect.height)
                    }
                };
                
                let rect = Rect::new(current_x, current_y, width, height);
                results.push(LayoutResult { view_id: view.id, rect });
                
                if is_master {
                    current_x += width as i32;
                } else {
                    current_y += height as i32;
                }
            }
        } else {
            // Vertical stacking: master(s) on top, others stacked below
            let master_height = if total_views > self.master_count && self.master_count > 0 {
                monitor_rect.height / 2
            } else {
                monitor_rect.height
            };
            
            let mut current_x = monitor_rect.x;
            let mut current_y = monitor_rect.y;
            
            for (i, view) in views.iter().enumerate() {
                let is_master = i < self.master_count;
                
                let (width, height) = if is_master {
                    (monitor_rect.width, master_height)
                } else {
                    let remaining_views = total_views - self.master_count;
                    if remaining_views > 0 {
                        (monitor_rect.width / remaining_views as u32, monitor_rect.height - master_height)
                    } else {
                        (monitor_rect.width, monitor_rect.height)
                    }
                };
                
                let rect = Rect::new(current_x, current_y, width, height);
                results.push(LayoutResult { view_id: view.id, rect });
                
                if is_master {
                    current_y += height as i32;
                } else {
                    current_x += width as i32;
                }
            }
        }
        
        results
    }
    
    fn resize(&mut self, _view_id: usize, delta_x: i32, delta_y: i32, _delta_w: i32, _delta_h: i32) {
        // Simple resize handling - adjust master count based on drag direction
        if delta_x > 10 || delta_y > 10 {
            self.master_count = (self.master_count + 1).min(4);
        } else if delta_x < -10 || delta_y < -10 {
            self.master_count = self.master_count.saturating_sub(1);
        }
    }
}

/// Factory function to create layout engines
pub fn create_layout_engine(layout_type: LayoutType) -> Box<dyn LayoutEngine> {
    match layout_type {
        LayoutType::Monocle => Box::new(MonocleLayout::new()),
        LayoutType::Stack => Box::new(StackLayout::with_defaults()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_one_n_windows() {
        let layout = StackLayout::with_defaults();
        let monitor = Rect::new(0, 0, 1920, 1080);
        
        // 0 windows
        let result = layout.calculate(&[], monitor);
        assert_eq!(result.len(), 0);
        
        // 1 window
        let views = vec![View::new(1, "Window 1")];
        let result = layout.calculate(&views, monitor);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].rect, monitor);
        
        // N windows (5)
        let views: Vec<View> = (1..=5).map(|i| View::new(i, &format!("Window {}", i))).collect();
        let result = layout.calculate(&views, monitor);
        assert_eq!(result.len(), 5);
        
        // Verify all windows are within monitor bounds
        for r in &result {
            assert!(r.rect.x >= monitor.x);
            assert!(r.rect.y >= monitor.y);
            assert!(r.rect.x + r.rect.width as i32 <= monitor.x + monitor.width as i32);
            assert!(r.rect.y + r.rect.height as i32 <= monitor.y + monitor.height as i32);
        }
    }

    #[test]
    fn test_resize_chain() {
        let mut layout = StackLayout::with_defaults();
        let views: Vec<View> = (1..=3).map(|i| View::new(i, &format!("Window {}", i))).collect();
        let monitor = Rect::new(0, 0, 1920, 1080);
        
        // Initial layout
        let initial = layout.calculate(&views, monitor);
        assert_eq!(initial.len(), 3);
        
        // Resize chain: increase master count
        layout.resize(1, 20, 0, 0, 0);
        let after_increase = layout.calculate(&views, monitor);
        assert_eq!(after_increase.len(), 3);
        
        // Resize chain: decrease master count
        layout.resize(1, -20, 0, 0, 0);
        let after_decrease = layout.calculate(&views, monitor);
        assert_eq!(after_decrease.len(), 3);
        
        // Verify layout remains consistent (all windows still positioned)
        assert!(after_increase.iter().all(|r| r.rect.width > 0 && r.rect.height > 0));
        assert!(after_decrease.iter().all(|r| r.rect.width > 0 && r.rect.height > 0));
    }

    #[test]
    fn test_monitor_workspace_assignment() {
        let layout = MonocleLayout::new();
        
        // Simulate multi-monitor setup
        let monitors = vec![
            Monitor::new(MonitorId(0), "HDMI-1", Rect::new(0, 0, 1920, 1080)),
            Monitor::new(MonitorId(1), "DP-1", Rect::new(1920, 0, 2560, 1440)),
        ];
        
        let views: Vec<View> = (1..=4).map(|i| View::new(i, &format!("Window {}", i))).collect();
        
        // Assign windows to different monitors/workspaces
        let mut all_results = Vec::new();
        
        for (idx, monitor) in monitors.iter().enumerate() {
            let monitor_views = if idx == 0 {
                views[..2].to_vec()
            } else {
                views[2..].to_vec()
            };
            
            let results = layout.calculate(&monitor_views, monitor.rect);
            all_results.extend(results);
        }
        
        // Verify all windows are assigned
        assert_eq!(all_results.len(), 4);
        
        // Verify each window is within its assigned monitor bounds
        let assigned_views: Vec<(usize, Rect)> = vec![
            (1, monitors[0].rect),
            (2, monitors[0].rect),
            (3, monitors[1].rect),
            (4, monitors[1].rect),
        ];
        
        for (view_id, expected_monitor_rect) in assigned_views {
            let result = all_results.iter().find(|r| r.view_id == view_id).unwrap();
            assert_eq!(result.rect, expected_monitor_rect);
        }
    }
}
