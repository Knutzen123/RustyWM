//! Overlay Surface Module
//! 
//! Handles compositor overlay UI (launcher, notifications, etc.) via layer_shell_v1.
//! Implements Buffer-Commit with softbuffer/wgpu fallback and UX-Tokens.

use log::{debug, info, warn};
use std::sync::Arc;
use std::time::Instant;

// UX Design Tokens (from launcher_overlay_tokens.json)
const BLUR_RADIUS: f32 = 18.0;
const GRID_COLUMNS: usize = 6;
const CELL_MIN_WIDTH: f32 = 92.0;
const CELL_MAX_WIDTH: f32 = 124.0;
const GAP_SIZE: f32 = 14.0;
const FOCUS_RING_WIDTH: f32 = 3.0;
const FRAME_TARGET_MS: f32 = 16.0;

/// Overlay types supported by the compositor
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayType {
    AppList,
    WindowSwitcher,
    SystemToggles,
    Notification,
}

/// Overlay configuration with UX tokens
#[derive(Debug, Clone)]
pub struct OverlayConfig {
    pub overlay_type: OverlayType,
    pub position: OverlayPosition,
    pub auto_hide: bool,
    pub timeout_ms: Option<u64>,
    pub blur_radius: f32,
    pub grid_columns: usize,
    pub cell_width_range: (f32, f32),
    pub gap_size: f32,
    pub focus_ring_width: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayPosition {
    TopLeft,
    TopCenter,
    TopRight,
    Center,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            overlay_type: OverlayType::AppList,
            position: OverlayPosition::Center,
            auto_hide: true,
            timeout_ms: None,
            blur_radius: BLUR_RADIUS,
            grid_columns: GRID_COLUMNS,
            cell_width_range: (CELL_MIN_WIDTH, CELL_MAX_WIDTH),
            gap_size: GAP_SIZE,
            focus_ring_width: FOCUS_RING_WIDTH,
        }
    }
}

/// Render backend selection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderBackend {
    SoftBuffer,
    Wgpu,
    Fallback,
}

/// Surface lifecycle state
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SurfaceState {
    Uninitialized,
    Configured,
    Committed,
    Damaged,
    Destroyed,
}

/// Buffer representation for commit
pub struct FrameBuffer {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u32>, // RGBA
    pub timestamp: Instant,
}

impl FrameBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            data: vec![0; (width * height) as usize],
            timestamp: Instant::now(),
        }
    }

    pub fn clear(&mut self, color: u32) {
        self.data.fill(color);
        self.timestamp = Instant::now();
    }
}

/// Layer type for layer_shell_v1
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(feature = "real-hw"), derive(Default))]
pub enum Layer {
    #[default]
    Background,
    Bottom,
    Top,
    Overlay,
}

/// Anchor bits for layer surface positioning
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    bits: u8,
}

impl Anchor {
    pub const NONE: Self = Anchor { bits: 0 };
    pub const TOP: Self = Anchor { bits: 1 };
    pub const BOTTOM: Self = Anchor { bits: 2 };
    pub const LEFT: Self = Anchor { bits: 4 };
    pub const RIGHT: Self = Anchor { bits: 8 };

    pub fn empty() -> Self {
        Self::NONE
    }

    pub fn insert(&mut self, other: Anchor) {
        self.bits |= other.bits;
    }

    pub fn contains(&self, other: Anchor) -> bool {
        (self.bits & other.bits) != 0
    }
}

/// Layer Shell Surface wrapper
pub struct LayerSurface {
    pub state: SurfaceState,
    pub buffer: Option<FrameBuffer>,
    pub output_name: String,
    pub namespace: String,
    pub layer: Layer,
    pub anchor: Anchor,
    pub exclusive_zone: i32,
}

impl LayerSurface {
    pub fn new(output_name: &str, namespace: &str, layer: Layer) -> Self {
        let mut anchor = Anchor::empty();
        
        // Default anchor based on typical overlay behavior
        anchor.insert(Anchor::TOP);
        anchor.insert(Anchor::BOTTOM);
        anchor.insert(Anchor::LEFT);
        anchor.insert(Anchor::RIGHT);

        Self {
            state: SurfaceState::Uninitialized,
            buffer: None,
            output_name: output_name.to_string(),
            namespace: namespace.to_string(),
            layer,
            anchor,
            exclusive_zone: 0,
        }
    }

    pub fn configure(&mut self, width: u32, height: u32) {
        debug!("Configuring layer surface {}x{} on {}", width, height, self.output_name);
        self.buffer = Some(FrameBuffer::new(width, height));
        self.state = SurfaceState::Configured;
    }

    pub fn commit(&mut self) -> Result<(), String> {
        if self.state != SurfaceState::Configured && self.state != SurfaceState::Damaged {
            return Err("Surface not configured or damaged".to_string());
        }
        
        // Simulate buffer commit (real implementation would use wl_surface.commit)
        debug!("Committing buffer for surface {}", self.namespace);
        self.state = SurfaceState::Committed;
        Ok(())
    }

    pub fn damage(&mut self, x: i32, y: i32, width: i32, height: i32) {
        debug!("Damaging region ({}, {}, {}, {})", x, y, width, height);
        if self.state == SurfaceState::Committed {
            self.state = SurfaceState::Damaged;
        }
    }
}

/// Overlay manager with layer_shell_v1 integration
pub struct OverlayManager {
    surfaces: Vec<Arc<std::sync::Mutex<LayerSurface>>>,
    render_backend: RenderBackend,
    active_overlays: std::collections::HashMap<String, OverlayConfig>,
}

impl OverlayManager {
    pub fn new() -> Self {
        info!("Initializing OverlayManager with UX tokens");
        info!("  - Blur: {}px, Grid: {} columns, Gap: {}px", BLUR_RADIUS, GRID_COLUMNS, GAP_SIZE);
        info!("  - Cell width: {}-{}px, Focus ring: {}px", CELL_MIN_WIDTH, CELL_MAX_WIDTH, FOCUS_RING_WIDTH);
        
        // Detect best render backend
        let backend = Self::detect_render_backend();
        info!("Using render backend: {:?}", backend);

        Self {
            surfaces: Vec::new(),
            render_backend: backend,
            active_overlays: std::collections::HashMap::new(),
        }
    }

    fn detect_render_backend() -> RenderBackend {
        // Try wgpu first, fallback to softbuffer
        #[cfg(feature = "wgpu")]
        {
            if Self::probe_wgpu() {
                return RenderBackend::Wgpu;
            }
        }
        
        // Softbuffer is always available as fallback
        RenderBackend::SoftBuffer
    }

    #[cfg(feature = "wgpu")]
    fn probe_wgpu() -> bool {
        // Probe for GPU availability
        // Real implementation would try to create an instance
        false // Default to false for headless/CI
    }

    /// Create a new layer surface for an output
    pub fn create_surface(&mut self, output_name: &str, namespace: &str) -> Arc<std::sync::Mutex<LayerSurface>> {
        let surface = LayerSurface::new(
            output_name,
            namespace,
            smithay::wayland::layer::Layer::Overlay,
        );
        
        let arc_surface = Arc::new(std::sync::Mutex::new(surface));
        self.surfaces.push(arc_surface.clone());
        
        debug!("Created layer surface '{}' on output '{}'", namespace, output_name);
        arc_surface
    }

    /// Show an overlay with config
    pub fn show(&mut self, config: OverlayConfig) -> Result<(), String> {
        let key = format!("{:?}", config.overlay_type);
        
        if self.active_overlays.contains_key(&key) {
            debug!("Overlay {:?} already active, updating config", config.overlay_type);
        } else {
            info!("Showing overlay: {:?}", config.overlay_type);
        }
        
        self.active_overlays.insert(key, config);
        Ok(())
    }

    /// Hide overlay by type
    pub fn hide(&mut self, overlay_type: OverlayType) {
        let key = format!("{:?}", overlay_type);
        if self.active_overlays.remove(&key).is_some() {
            debug!("Hidden overlay: {:?}", overlay_type);
        }
    }

    /// Hide all overlays
    pub fn hide_all(&mut self) {
        let count = self.active_overlays.len();
        self.active_overlays.clear();
        debug!("Hidden {} overlays", count);
    }

    /// Render frame with <16ms target
    pub fn render_frame(&mut self) -> Result<f32, String> {
        let start = Instant::now();
        
        for surface_arc in &self.surfaces {
            let mut surface = surface_arc.lock().map_err(|e| e.to_string())?;
            
            if surface.state == SurfaceState::Uninitialized {
                continue;
            }

            if let Some(ref mut buffer) = surface.buffer {
                // Stateless render logic
                self.render_to_buffer(buffer, &surface.namespace)?;
                
                // Commit buffer
                surface.commit()?;
            }
        }

        let elapsed = start.elapsed().as_secs_f32() * 1000.0;
        
        if elapsed > FRAME_TARGET_MS {
            warn!("Frame time exceeded target: {:.2}ms > {}ms", elapsed, FRAME_TARGET_MS);
        } else {
            debug!("Frame rendered in {:.2}ms", elapsed);
        }

        Ok(elapsed)
    }

    /// Stateless render to buffer
    fn render_to_buffer(&self, buffer: &mut FrameBuffer, namespace: &str) -> Result<(), String> {
        // Clear with background color from tokens
        let bg_color = 0xFF1A1A2E; // Dark blue-ish background
        buffer.clear(bg_color);

        // Calculate grid layout
        let cell_width = self.calculate_cell_width(buffer.width);
        let total_gap_width = (GRID_COLUMNS - 1) as f32 * GAP_SIZE;
        let total_width = GRID_COLUMNS as f32 * cell_width + total_gap_width;
        
        let start_x = ((buffer.width as f32 - total_width) / 2.0) as u32;
        let start_y = ((buffer.height as f32 - cell_width) / 2.0) as u32; // Square cells

        // Draw grid cells (placeholder logic)
        for col in 0..GRID_COLUMNS {
            let x = start_x + (col as u32 * (cell_width as u32 + GAP_SIZE as u32));
            let y = start_y;
            
            // Draw cell background
            self.draw_rect(buffer, x, y, cell_width as u32, cell_width as u32, 0xFF2D2D44);
            
            // Draw focus ring if active (simulated)
            if col == 0 {
                self.draw_focus_ring(buffer, x, y, cell_width as u32, cell_width as u32);
            }
        }

        debug!("Rendered grid to buffer for {}", namespace);
        Ok(())
    }

    fn calculate_cell_width(&self, buffer_width: u32) -> f32 {
        let min_total = GRID_COLUMNS as f32 * CELL_MIN_WIDTH + (GRID_COLUMNS - 1) as f32 * GAP_SIZE;
        let max_total = GRID_COLUMNS as f32 * CELL_MAX_WIDTH + (GRID_COLUMNS - 1) as f32 * GAP_SIZE;
        
        let available = buffer_width as f32;
        
        if available <= min_total {
            CELL_MIN_WIDTH
        } else if available >= max_total {
            CELL_MAX_WIDTH
        } else {
            // Interpolate
            let ratio = (available - min_total) / (max_total - min_total);
            CELL_MIN_WIDTH + ratio * (CELL_MAX_WIDTH - CELL_MIN_WIDTH)
        }
    }

    fn draw_rect(&self, buffer: &mut FrameBuffer, x: u32, y: u32, w: u32, h: u32, color: u32) {
        for row in 0..h {
            for col in 0..w {
                let px = x + col;
                let py = y + row;
                if px < buffer.width && py < buffer.height {
                    let idx = (py * buffer.width + px) as usize;
                    buffer.data[idx] = color;
                }
            }
        }
    }

    fn draw_focus_ring(&self, buffer: &mut FrameBuffer, x: u32, y: u32, w: u32, h: u32) {
        let ring = FOCUS_RING_WIDTH as u32;
        let ring_color = 0xFF00D4FF; // Cyan focus ring
        
        // Top and bottom
        for i in 0..ring {
            self.draw_rect(buffer, x, y + i, w, 1, ring_color);
            self.draw_rect(buffer, x, y + h - 1 - i, w, 1, ring_color);
        }
        
        // Left and right
        for i in 0..ring {
            self.draw_rect(buffer, x + i, y, 1, h, ring_color);
            self.draw_rect(buffer, x + w - 1 - i, y, 1, h, ring_color);
        }
    }

    /// Get current render backend
    pub fn render_backend(&self) -> RenderBackend {
        self.render_backend
    }
}

impl Default for OverlayManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_overlay_config_defaults() {
        let config = OverlayConfig::default();
        assert_eq!(config.blur_radius, BLUR_RADIUS);
        assert_eq!(config.grid_columns, GRID_COLUMNS);
        assert_eq!(config.gap_size, GAP_SIZE);
        assert_eq!(config.focus_ring_width, FOCUS_RING_WIDTH);
    }

    #[test]
    fn test_cell_width_calculation() {
        let manager = OverlayManager::new();
        
        // Small buffer
        let small_width = manager.calculate_cell_width(600);
        assert_eq!(small_width, CELL_MIN_WIDTH);
        
        // Large buffer
        let large_width = manager.calculate_cell_width(1200);
        assert!(large_width >= CELL_MIN_WIDTH && large_width <= CELL_MAX_WIDTH);
        
        // Very large buffer
        let max_width = manager.calculate_cell_width(2000);
        assert_eq!(max_width, CELL_MAX_WIDTH);
    }

    #[test]
    fn test_frame_render_time() {
        let mut manager = OverlayManager::new();
        
        // Create a test surface
        let _surface = manager.create_surface("eDP-1", "test-overlay");
        
        // Configure surface
        if let Some(surface_arc) = manager.surfaces.first() {
            let mut surface = surface_arc.lock().unwrap();
            surface.configure(1920, 1080);
        }
        
        // Render and check time
        let frame_time = manager.render_frame().unwrap();
        assert!(frame_time < FRAME_TARGET_MS, "Frame time {}ms exceeded {}ms", frame_time, FRAME_TARGET_MS);
    }

    #[test]
    fn test_surface_lifecycle() {
        let mut surface = LayerSurface::new("DP-1", "test", Layer::Top);
        
        assert_eq!(surface.state, SurfaceState::Uninitialized);
        
        surface.configure(800, 600);
        assert_eq!(surface.state, SurfaceState::Configured);
        assert!(surface.buffer.is_some());
        
        surface.commit().unwrap();
        assert_eq!(surface.state, SurfaceState::Committed);
        
        surface.damage(0, 0, 100, 100);
        assert_eq!(surface.state, SurfaceState::Damaged);
    }
}
