use std::sync::mpsc::Receiver;

#[cfg(target_os = "windows")]
mod windows;


#[derive(Debug, Clone, Copy)]
pub struct WindowRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy)]
pub enum WindowEvent {
    Moved(WindowRect),
    Resized(WindowRect),
    Minimized,
    Restored,
    Hidden,
    Shown,
    Closed,
}

pub struct WindowTracker {
    event_rx: Receiver<WindowEvent>,
}