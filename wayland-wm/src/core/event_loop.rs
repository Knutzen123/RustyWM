//! EventLoop module for handling Wayland events.
//!
//! Integrates with calloop for event loop management.

use anyhow::Result;
use calloop::{EventLoop as CalloopEventLoop, LoopHandle, RegistrationToken};
use std::time::Duration;

/// Main event loop for the compositor.
/// 
/// Wraps calloop and manages all event sources including:
/// - Wayland display socket
/// - Input devices
/// - Timers
/// - Signal notifications
pub struct EventLoop {
    /// Internal calloop event loop
    loop_inner: CalloopEventLoop<()>,
    /// Handle for registering new event sources
    handle: LoopHandle<'static, ()>,
    /// Whether the loop is running
    running: bool,
}

impl EventLoop {
    /// Create a new event loop.
    pub fn new() -> Result<Self> {
        let event_loop = CalloopEventLoop::<()>::try_new()?;
        let handle = event_loop.handle();
        
        Ok(Self {
            loop_inner: event_loop,
            handle,
            running: false,
        })
    }

    /// Get the loop handle for registering event sources.
    pub fn handle(&self) -> &LoopHandle<'static, ()> {
        &self.handle
    }

    /// Register a timer event.
    pub fn register_timer<F>(
        &self,
        duration: Duration,
        callback: F,
    ) -> Result<RegistrationToken>
    where
        F: FnMut(&mut ()) + 'static,
    {
        // Placeholder implementation
        todo!("Implement timer registration")
    }

    /// Register a signal handler.
    pub fn register_signal<F>(
        &self,
        signal: i32,
        callback: F,
    ) -> Result<RegistrationToken>
    where
        F: FnMut(&mut (), i32) + 'static,
    {
        // Placeholder implementation
        todo!("Implement signal registration")
    }

    /// Run the event loop.
    pub fn run(&mut self) -> Result<()> {
        self.running = true;
        
        while self.running {
            self.loop_inner.dispatch(Some(Duration::from_millis(1000)), &mut ())?;
        }
        
        Ok(())
    }

    /// Stop the event loop.
    pub fn stop(&mut self) {
        self.running = false;
    }

    /// Check if the event loop is running.
    pub fn is_running(&self) -> bool {
        self.running
    }
}

impl Default for EventLoop {
    fn default() -> Self {
        Self::new().expect("Failed to create event loop")
    }
}
