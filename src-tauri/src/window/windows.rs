use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::thread;
use tokio::sync::mpsc::{channel, Receiver, Sender};
use windows::core::{BOOL, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Debug, Clone, Copy)]
pub struct WindowRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy)]
pub enum WindowEventType {
    Moved(WindowRect),
    Resized(WindowRect),
    Minimized,
    Restored,
    Hidden,
    Shown,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SafeHWND(usize);

impl SafeHWND {
    pub fn new(hwnd: HWND) -> Self {
        SafeHWND(hwnd.0 as usize)
    }

    pub fn as_hwnd(&self) -> HWND {
        HWND(self.0 as *mut core::ffi::c_void)
    }
}

impl From<SafeHWND> for HWND {
    fn from(value: SafeHWND) -> Self {
        value.as_hwnd()
    }
}

impl From<&SafeHWND> for HWND {
    fn from(value: &SafeHWND) -> Self {
        value.as_hwnd()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WindowEvent {
    pub hwnd: SafeHWND,
    pub event: WindowEventType,
}

// Global tracker instance
static GLOBAL_TRACKER: LazyLock<MultiWindowTrackerInner> = LazyLock::new(|| {
    MultiWindowTrackerInner::new().expect("Failed to create window tracker")
});

struct MultiWindowTrackerInner {
    event_rx: Mutex<Receiver<WindowEvent>>,
    tracked_windows: Arc<Mutex<HashMap<SafeHWND, String>>>,
}

impl MultiWindowTrackerInner {
    fn new() -> Result<Self, String> {
        let (event_tx, event_rx) = channel(128);
        let tracked_windows = Arc::new(Mutex::new(HashMap::new()));

        // Clone for the hook thread
        let tracked_windows_clone = Arc::clone(&tracked_windows);

        // Spawn hook thread
        thread::spawn(move || {
            let callback_state = CallbackState {
                tracked_windows: tracked_windows_clone,
                event_tx,
            };

            CALLBACK_STATE.with(|state| {
                *state.borrow_mut() = Some(callback_state);
            });

            unsafe {
                // Initialize COM
                let _ = windows::Win32::System::Com::CoInitializeEx(
                    None,
                    windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
                );

                // Set up event hooks
                let hooks = vec![
                    SetWinEventHook(
                        EVENT_OBJECT_LOCATIONCHANGE,
                        EVENT_OBJECT_LOCATIONCHANGE,
                        None,
                        Some(event_callback),
                        0,
                        0,
                        WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                    ),
                    SetWinEventHook(
                        EVENT_SYSTEM_MOVESIZEEND,
                        EVENT_SYSTEM_MOVESIZEEND,
                        None,
                        Some(event_callback),
                        0,
                        0,
                        WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                    ),
                    SetWinEventHook(
                        EVENT_SYSTEM_MINIMIZESTART,
                        EVENT_SYSTEM_MINIMIZEEND,
                        None,
                        Some(event_callback),
                        0,
                        0,
                        WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                    ),
                    SetWinEventHook(
                        EVENT_OBJECT_SHOW,
                        EVENT_OBJECT_HIDE,
                        None,
                        Some(event_callback),
                        0,
                        0,
                        WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                    ),
                    SetWinEventHook(
                        EVENT_OBJECT_DESTROY,
                        EVENT_OBJECT_DESTROY,
                        None,
                        Some(event_callback),
                        0,
                        0,
                        WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                    ),
                ];

                // Message loop to keep hooks alive
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                // Cleanup hooks
                for hook in hooks {
                    let _ = UnhookWinEvent(hook);
                }

                windows::Win32::System::Com::CoUninitialize();
            }
        });

        // Give hook thread time to initialize
        thread::sleep(std::time::Duration::from_millis(100));

        Ok(MultiWindowTrackerInner {
            event_rx: Mutex::new(event_rx),
            tracked_windows,
        })
    }
}

// Thread-local state for hook callback
struct CallbackState {
    tracked_windows: Arc<Mutex<HashMap<SafeHWND, String>>>,
    event_tx: Sender<WindowEvent>,
}

thread_local! {
    static CALLBACK_STATE: std::cell::RefCell<Option<CallbackState>> = std::cell::RefCell::new(None);
}
unsafe extern "system" fn event_callback(
    _h_win_event_hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _id_event_thread: u32,
    _dwms_event_time: u32,
) {
    // Only process window-level events
    if id_object != OBJID_WINDOW.0 {
        return;
    }

    let safe = SafeHWND::new(hwnd);

    CALLBACK_STATE.with(|state| {
        if let Some(callback_state) = state.borrow().as_ref() {
            // Check if this window is being tracked
            let is_tracked = {
                let windows = callback_state.tracked_windows.lock().unwrap();
                windows.contains_key(&safe)
            };

            if !is_tracked {
                return;
            }

            // Determine event type
            let event_type = match event {
                EVENT_OBJECT_LOCATIONCHANGE => {
                    get_window_rect(hwnd).map(WindowEventType::Moved)
                }
                EVENT_SYSTEM_MOVESIZEEND => {
                    get_window_rect(hwnd).map(WindowEventType::Resized)
                }
                EVENT_SYSTEM_MINIMIZESTART => Some(WindowEventType::Minimized),
                EVENT_SYSTEM_MINIMIZEEND => Some(WindowEventType::Restored),
                EVENT_OBJECT_HIDE => Some(WindowEventType::Hidden),
                EVENT_OBJECT_SHOW => Some(WindowEventType::Shown),
                EVENT_OBJECT_DESTROY => Some(WindowEventType::Closed),
                _ => None,
            };

            if let Some(evt_type) = event_type {
                let _ = callback_state.event_tx.blocking_send(WindowEvent {
                    hwnd: safe,
                    event: evt_type,
                });
            }
        }
    });
}

// Helper function to get window rectangle
fn get_window_rect(hwnd: HWND) -> Option<WindowRect> {
    unsafe {
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_ok() {
            Some(WindowRect {
                x: rect.left,
                y: rect.top,
                width: rect.right - rect.left,
                height: rect.bottom - rect.top,
            })
        } else {
            None
        }
    }
}
#[derive(Clone)]
pub struct MultiWindowTracker;

impl MultiWindowTracker {
    /// Get a handle to the global window tracker
    pub fn get() -> Self {
        // Force lazy initialization
        LazyLock::force(&GLOBAL_TRACKER);
        MultiWindowTracker
    }

    /// Add a window to track with a custom identifier
    pub fn track_window(&self, hwnd: HWND, identifier: impl Into<String>) {
        let mut windows = GLOBAL_TRACKER.tracked_windows.lock().unwrap();
        windows.insert(SafeHWND::new(hwnd), identifier.into());
    }

    /// Remove a window from tracking
    pub fn untrack_window(&self, hwnd: HWND) {
        let mut windows = GLOBAL_TRACKER.tracked_windows.lock().unwrap();
        windows.remove(&SafeHWND::new(hwnd));
    }

    /// Check if a window is being tracked
    pub fn is_tracking(&self, hwnd: HWND) -> bool {
        let windows = GLOBAL_TRACKER.tracked_windows.lock().unwrap();
        windows.contains_key(&SafeHWND::new(hwnd))
    }

    /// Get the identifier for a tracked window
    pub fn get_identifier(&self, hwnd: HWND) -> Option<String> {
        let windows = GLOBAL_TRACKER.tracked_windows.lock().unwrap();
        windows.get(&SafeHWND::new(hwnd)).cloned()
    }

    /// Get all currently tracked windows
    pub fn get_tracked_windows(&self) -> Vec<(HWND, String)> {
        let windows = GLOBAL_TRACKER.tracked_windows.lock().unwrap();
        windows
            .iter()
            .map(|(hwnd, id)| (hwnd.into(), id.clone()))
            .collect()
    }

    /// Get the number of tracked windows
    pub fn tracked_count(&self) -> usize {
        let windows = GLOBAL_TRACKER.tracked_windows.lock().unwrap();
        windows.len()
    }

    /// Try to receive the next window event (non-blocking)
    pub fn try_recv(&self) -> Option<WindowEvent> {
        GLOBAL_TRACKER.event_rx.lock().unwrap().try_recv().ok()
    }

    pub async fn recv() -> Option<WindowEvent> {
        GLOBAL_TRACKER.event_rx.lock().unwrap().recv().await
    }

    pub fn blocking_recv(&self) -> Option<WindowEvent> {
        GLOBAL_TRACKER.event_rx.lock().unwrap().blocking_recv()
    }

    /// Get the current position of a window
    pub fn get_current_position(&self, hwnd: HWND) -> Option<WindowRect> {
        get_window_rect(hwnd)
    }
}

// Helper functions for finding windows

/// Find a window by its exact title
pub fn find_window_by_title(title: &str) -> Option<HWND> {
    unsafe {
        let title_wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        if let Ok(hwnd) = FindWindowW(None, PCWSTR(title_wide.as_ptr())) {
            Some(hwnd)
        } else {
            None
        }
    }
}

/// Find a window by its class name
pub fn find_window_by_class(class_name: &str) -> Option<HWND> {
    unsafe {
        let class_wide: Vec<u16> = class_name.encode_utf16().chain(std::iter::once(0)).collect();
        if let Ok(hwnd) = FindWindowW(PCWSTR(class_wide.as_ptr()), None) {
            Some(hwnd)
        } else {
            None
        }
    }
}

/// Get the title of a window
pub fn get_window_title(hwnd: HWND) -> String {
    unsafe {
        let mut title = vec![0u16; 256];
        let len = GetWindowTextW(hwnd, &mut title);
        if len > 0 {
            String::from_utf16_lossy(&title[..len as usize])
        } else {
            String::new()
        }
    }
}

/// Check if a window is visible
pub fn is_window_visible(hwnd: HWND) -> bool {
    unsafe { IsWindowVisible(hwnd).as_bool() }
}

/// Check if a window is minimized
pub fn is_window_minimized(hwnd: HWND) -> bool {
    unsafe { IsIconic(hwnd).as_bool() }
}

/// Enumerate all top-level windows
pub fn enumerate_windows() -> Vec<HWND> {
    let mut windows = Vec::new();

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let windows = &mut *(lparam.0 as *mut Vec<HWND>);
        windows.push(hwnd);
        true.into()
    }

    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut windows as *mut _ as isize));
    }

    windows
}

/// Find all windows matching a title pattern (case-insensitive substring)
pub fn find_windows_by_title_pattern(pattern: &str) -> Vec<HWND> {
    let pattern_lower = pattern.to_lowercase();
    enumerate_windows()
        .into_iter()
        .filter(|&hwnd| {
            let title = get_window_title(hwnd).to_lowercase();
            !title.is_empty() && title.contains(&pattern_lower)
        })
        .collect()
}