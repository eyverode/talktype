//! Talktype-keys based keyboard shortcut implementation
//!
//! This module provides an alternative to Tauri's global-shortcut plugin
//! using the handy-keys library for more control over keyboard events.
//!
//! ## Architecture
//!
//! One thread waits on the keyboard listener and dispatches each match at once.
//! Bindings live in a shared table, so registering never waits for that thread
//! and nothing polls: a poll on Windows adds up to a 15 ms timer tick to every
//! press and release.
//!
//! ## Recording Mode
//!
//! For UI key capture, a separate `KeyboardListener` is created on-demand and
//! polled from a dedicated recording thread. Events are emitted to the frontend
//! via Tauri's event system.

use handy_keys::{BlockingHotkeys, Hotkey, KeyEvent, KeyboardListener};
use log::{debug, error, info, warn};
use serde::Serialize;
use specta::Type;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

use crate::settings::{self, get_settings, ShortcutBinding};

use super::handler::handle_shortcut_event;

/// How often the listening thread checks whether it should stop. Key events wake
/// it at once; this only bounds how long shutdown takes.
const STOP_CHECK: Duration = Duration::from_millis(100);

struct Binding {
    hotkey: Hotkey,
    hotkey_string: String,
    pressed: bool,
}

/// Registered bindings by id, and which of them are down.
#[derive(Default)]
struct Bindings(HashMap<String, Binding>);

/// A binding that went down (`true`) or up.
type Edge = (String, String, bool);

impl Bindings {
    /// The bindings `event` presses or releases.
    fn process(&mut self, event: &KeyEvent) -> Vec<Edge> {
        let mut edges = Vec::new();
        for (id, binding) in &mut self.0 {
            let hotkey = &binding.hotkey;
            let holds = hotkey.modifiers.matches(event.modifiers);
            let changes = if event.is_key_down {
                !binding.pressed && holds && hotkey.key == event.key
            } else {
                // A modifier event (no key) that still matches must not release
                // a modifier-only binding: Shift tapped while Ctrl is held.
                binding.pressed
                    && match event.key {
                        Some(_) => hotkey.key == event.key,
                        None => !holds,
                    }
            };
            if changes {
                binding.pressed = event.is_key_down;
                edges.push((id.clone(), binding.hotkey_string.clone(), event.is_key_down));
            }
        }
        edges
    }
}

/// State for the handy-keys shortcut manager
pub struct TalktypeKeysState {
    bindings: Arc<Mutex<Bindings>>,
    /// Hotkeys the listener keeps from reaching other applications
    blocking: BlockingHotkeys,
    running: Arc<AtomicBool>,
    /// The listening thread (wrapped in Mutex for Sync, allows proper join on drop)
    thread_handle: Mutex<Option<JoinHandle<()>>>,
    /// Recording listener for UI key capture (only active during recording)
    recording_listener: Mutex<Option<KeyboardListener>>,
    /// Flag indicating if we're in recording mode
    is_recording: AtomicBool,
    /// The binding ID being recorded (if any)
    recording_binding_id: Mutex<Option<String>>,
    /// Flag to stop recording loop
    recording_running: Arc<AtomicBool>,
}

/// Key event sent to frontend during recording mode
#[derive(Debug, Clone, Serialize, Type)]
pub struct FrontendKeyEvent {
    /// Currently pressed modifier keys
    pub modifiers: Vec<String>,
    /// The key that was pressed (if any)
    pub key: Option<String>,
    /// Whether this is a key down event
    pub is_key_down: bool,
    /// The full hotkey string (e.g., "option+space")
    pub hotkey_string: String,
}

impl TalktypeKeysState {
    /// Create a new TalktypeKeysState
    pub fn new(app: AppHandle) -> Result<Self, String> {
        let blocking = BlockingHotkeys::default();
        // Created here rather than inside the thread so a startup failure (e.g.
        // missing Accessibility permission) reaches the caller, which can then
        // fall back to the Tauri implementation.
        let listener = KeyboardListener::new_with_blocking(blocking.clone())
            .map_err(|e| format!("Failed to create keyboard listener: {e}"))?;
        let bindings = Arc::new(Mutex::new(Bindings::default()));
        let running = Arc::new(AtomicBool::new(true));
        let thread_handle = {
            let (bindings, running) = (Arc::clone(&bindings), Arc::clone(&running));
            thread::spawn(move || Self::listen(&app, &listener, &bindings, &running))
        };

        Ok(Self {
            bindings,
            blocking,
            running,
            thread_handle: Mutex::new(Some(thread_handle)),
            recording_listener: Mutex::new(None),
            is_recording: AtomicBool::new(false),
            recording_binding_id: Mutex::new(None),
            recording_running: Arc::new(AtomicBool::new(false)),
        })
    }

    /// Dispatches shortcuts as their keys move, until told to stop.
    fn listen(
        app: &AppHandle,
        listener: &KeyboardListener,
        bindings: &Mutex<Bindings>,
        running: &AtomicBool,
    ) {
        while running.load(Ordering::SeqCst) {
            let event = match listener.recv_timeout(STOP_CHECK) {
                Ok(event) => event,
                Err(handy_keys::Error::Timeout) => continue,
                Err(e) => {
                    warn!("Keyboard listener stopped: {e}");
                    break;
                }
            };
            // The lock is gone before dispatching: an action may register or
            // unregister the cancel shortcut.
            let edges = match bindings.lock() {
                Ok(mut bindings) => bindings.process(&event),
                Err(_) => break,
            };
            for (id, hotkey_string, is_pressed) in edges {
                debug!("Shortcut '{id}' ({hotkey_string}) pressed={is_pressed}");
                handle_shortcut_event(app, &id, &hotkey_string, is_pressed);
            }
        }
    }

    /// Register a shortcut binding
    pub fn register(&self, binding: &ShortcutBinding) -> Result<(), String> {
        let hotkey_string = binding.current_binding.clone();
        let hotkey: Hotkey = hotkey_string
            .parse()
            .map_err(|e| format!("Failed to parse hotkey '{hotkey_string}': {e}"))?;
        let mut bindings = self
            .bindings
            .lock()
            .map_err(|_| "Failed to lock the bindings")?;
        if bindings.0.values().any(|b| b.hotkey == hotkey) {
            return Err(format!("Hotkey '{hotkey_string}' is already registered"));
        }
        let mut blocking = self
            .blocking
            .lock()
            .map_err(|_| "Failed to lock the blocked hotkeys")?;
        blocking.insert(hotkey);
        let previous = bindings.0.insert(
            binding.id.clone(),
            Binding {
                hotkey,
                hotkey_string,
                pressed: false,
            },
        );
        if let Some(previous) = previous {
            blocking.remove(&previous.hotkey);
        }
        debug!("Registered shortcut: {} -> {hotkey:?}", binding.id);
        Ok(())
    }

    /// Unregister a shortcut binding
    pub fn unregister(&self, binding: &ShortcutBinding) -> Result<(), String> {
        let mut bindings = self
            .bindings
            .lock()
            .map_err(|_| "Failed to lock the bindings")?;
        if let Some(removed) = bindings.0.remove(&binding.id) {
            self.blocking
                .lock()
                .map_err(|_| "Failed to lock the blocked hotkeys")?
                .remove(&removed.hotkey);
            debug!("Unregistered shortcut: {}", binding.id);
        }
        Ok(())
    }

    /// Start recording mode for a specific binding
    pub fn start_recording(&self, app: &AppHandle, binding_id: String) -> Result<(), String> {
        if self.is_recording.load(Ordering::SeqCst) {
            return Err("Already recording".into());
        }

        // Create a new keyboard listener for recording
        let listener = KeyboardListener::new()
            .map_err(|e| format!("Failed to create keyboard listener: {}", e))?;

        {
            let mut recording = self
                .recording_listener
                .lock()
                .map_err(|_| "Failed to lock recording_listener")?;
            *recording = Some(listener);
        }
        {
            let mut binding = self
                .recording_binding_id
                .lock()
                .map_err(|_| "Failed to lock recording_binding_id")?;
            *binding = Some(binding_id);
        }

        self.is_recording.store(true, Ordering::SeqCst);
        self.recording_running.store(true, Ordering::SeqCst);

        // Start a thread to emit key events to the frontend
        let app_clone = app.clone();
        let recording_running = Arc::clone(&self.recording_running);
        thread::spawn(move || {
            Self::recording_loop(app_clone, recording_running);
        });

        debug!("Started handy-keys recording mode");
        Ok(())
    }

    /// Recording loop - emits key events to frontend during recording
    fn recording_loop(app: AppHandle, running: Arc<AtomicBool>) {
        while running.load(Ordering::SeqCst) {
            let event = {
                let state = match app.try_state::<TalktypeKeysState>() {
                    Some(s) => s,
                    None => break,
                };
                let listener = state.recording_listener.lock().ok();
                listener.as_ref().and_then(|l| l.as_ref()?.try_recv())
            };

            if let Some(key_event) = event {
                // Convert to frontend-friendly format
                let frontend_event = FrontendKeyEvent {
                    modifiers: modifiers_to_strings(key_event.modifiers),
                    key: key_event.key.map(|k| k.to_string().to_lowercase()),
                    is_key_down: key_event.is_key_down,
                    hotkey_string: key_event
                        .as_hotkey()
                        .map(|h| h.to_handy_string())
                        .unwrap_or_default(),
                };

                // Emit to frontend
                if let Err(e) = app.emit("hook-keys-event", &frontend_event) {
                    error!("Failed to emit key event: {}", e);
                }
            } else {
                thread::sleep(std::time::Duration::from_millis(10));
            }
        }

        debug!("Recording loop ended");
    }

    /// Stop recording mode
    pub fn stop_recording(&self) -> Result<(), String> {
        self.is_recording.store(false, Ordering::SeqCst);
        self.recording_running.store(false, Ordering::SeqCst);

        {
            let mut recording = self
                .recording_listener
                .lock()
                .map_err(|_| "Failed to lock recording_listener")?;
            *recording = None;
        }
        {
            let mut binding = self
                .recording_binding_id
                .lock()
                .map_err(|_| "Failed to lock recording_binding_id")?;
            *binding = None;
        }

        debug!("Stopped handy-keys recording mode");
        Ok(())
    }
}

impl Drop for TalktypeKeysState {
    fn drop(&mut self) {
        // Signal recording to stop
        self.recording_running.store(false, Ordering::SeqCst);
        self.is_recording.store(false, Ordering::SeqCst);

        self.running.store(false, Ordering::SeqCst);
        if let Ok(mut handle) = self.thread_handle.lock() {
            if let Some(h) = handle.take() {
                let _ = h.join();
            }
        }
    }
}

/// Convert handy-keys Modifiers to a list of strings
fn modifiers_to_strings(modifiers: handy_keys::Modifiers) -> Vec<String> {
    let mut result = Vec::new();

    if modifiers.contains(handy_keys::Modifiers::CTRL) {
        result.push("ctrl".to_string());
    }
    if modifiers.contains(handy_keys::Modifiers::OPT) {
        #[cfg(target_os = "macos")]
        result.push("option".to_string());
        #[cfg(not(target_os = "macos"))]
        result.push("alt".to_string());
    }
    if modifiers.contains(handy_keys::Modifiers::SHIFT) {
        result.push("shift".to_string());
    }
    if modifiers.contains(handy_keys::Modifiers::CMD) {
        #[cfg(target_os = "macos")]
        result.push("command".to_string());
        #[cfg(not(target_os = "macos"))]
        result.push("super".to_string());
    }
    if modifiers.contains(handy_keys::Modifiers::FN) {
        result.push("fn".to_string());
    }

    result
}

/// Validate a shortcut string for the TalktypeKeys implementation.
/// TalktypeKeys is more permissive: allows modifier-only combos and the fn key.
pub fn validate_shortcut(raw: &str) -> Result<(), String> {
    if raw.trim().is_empty() {
        return Err("Shortcut cannot be empty".into());
    }
    // TalktypeKeys accepts modifier-only, key-only, and modifier+key combos
    // Just verify the string is parseable
    raw.parse::<Hotkey>()
        .map(|_| ())
        .map_err(|e| format!("Invalid shortcut for TalktypeKeys: {}", e))
}

/// Initialize handy-keys shortcuts
pub fn init_shortcuts(app: &AppHandle) -> Result<(), String> {
    let state = TalktypeKeysState::new(app.clone())?;

    let default_bindings = settings::get_default_settings().bindings;
    let user_settings = settings::load_or_create_app_settings(app);

    // Register all bindings except cancel (which is dynamic)
    for (id, default_binding) in default_bindings {
        if id == "cancel" {
            continue;
        }
        // Skip post-processing shortcut when the feature is disabled
        if id == "transcribe_with_post_process" && !user_settings.post_process_enabled {
            continue;
        }

        let binding = user_settings
            .bindings
            .get(&id)
            .cloned()
            .unwrap_or(default_binding);

        if let Err(e) = state.register(&binding) {
            error!(
                "Failed to register handy-keys shortcut {} during init: {}",
                id, e
            );
        }
    }

    app.manage(state);
    info!("handy-keys shortcuts initialized");
    Ok(())
}

/// Register a shortcut
pub fn register_shortcut(app: &AppHandle, binding: ShortcutBinding) -> Result<(), String> {
    let state = app
        .try_state::<TalktypeKeysState>()
        .ok_or("TalktypeKeysState not initialized")?;
    state.register(&binding)
}

/// Unregister a shortcut
pub fn unregister_shortcut(app: &AppHandle, binding: ShortcutBinding) -> Result<(), String> {
    let state = app
        .try_state::<TalktypeKeysState>()
        .ok_or("TalktypeKeysState not initialized")?;
    state.unregister(&binding)
}

/// Start key recording mode
#[tauri::command]
#[specta::specta]
pub fn start_hook_keys_recording(app: AppHandle, binding_id: String) -> Result<(), String> {
    let settings = get_settings(&app);
    if settings.keyboard_implementation != settings::KeyboardImplementation::TalktypeKeys {
        return Err("handy-keys is not the active keyboard implementation".into());
    }

    // While Secure Input is active the tap receives no KeyDown/KeyUp, so the
    // recorder would silently capture just the modifier and overwrite the
    // binding with it (issue #1578). Refuse instead; the frontend maps this
    // marker to a localized explanation, and the noted impact makes the
    // warning banner appear with the full story.
    if crate::secure_input::is_enabled_now() {
        crate::secure_input::note_recorder_blocked(&app);
        return Err("secure-input-active".into());
    }

    let state = app
        .try_state::<TalktypeKeysState>()
        .ok_or("TalktypeKeysState not initialized")?;

    // Suspend every registered shortcut so a combo that overlaps an existing
    // binding can't fire it (or have its keys swallowed) mid-capture.
    super::suspend_all_shortcuts(&app);

    let result = state.start_recording(&app, binding_id);
    if result.is_err() {
        super::resume_all_shortcuts(&app);
    }
    result
}

/// Stop key recording mode
#[tauri::command]
#[specta::specta]
pub fn stop_hook_keys_recording(app: AppHandle) -> Result<(), String> {
    let settings = get_settings(&app);
    if settings.keyboard_implementation != settings::KeyboardImplementation::TalktypeKeys {
        return Err("handy-keys is not the active keyboard implementation".into());
    }

    let state = app
        .try_state::<TalktypeKeysState>()
        .ok_or("TalktypeKeysState not initialized")?;

    // Restore shortcuts from settings regardless of how recording ended.
    // A commit has already registered the new binding via change_binding;
    // re-registering it here fails cleanly and is ignored.
    let result = state.stop_recording();
    super::resume_all_shortcuts(&app);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use handy_keys::{Key, Modifiers};

    fn bindings(list: &[(&str, &str)]) -> Bindings {
        Bindings(
            list.iter()
                .map(|(id, keys)| {
                    let binding = Binding {
                        hotkey: keys.parse().unwrap(),
                        hotkey_string: keys.to_string(),
                        pressed: false,
                    };
                    (id.to_string(), binding)
                })
                .collect(),
        )
    }

    fn event(modifiers: Modifiers, key: Option<Key>, is_key_down: bool) -> KeyEvent {
        KeyEvent {
            modifiers,
            key,
            is_key_down,
            changed_modifier: None,
        }
    }

    /// What `event` did, without the hotkey text.
    fn step(bindings: &mut Bindings, event: KeyEvent) -> Vec<(String, bool)> {
        let edges = bindings.process(&event);
        edges.into_iter().map(|(id, _, down)| (id, down)).collect()
    }

    #[test]
    fn a_held_key_fires_once_down_and_once_up() {
        let mut b = bindings(&[("transcribe", "ctrl+space")]);
        let down = || event(Modifiers::CTRL_LEFT, Some(Key::Space), true);
        assert_eq!(step(&mut b, down()), [("transcribe".to_string(), true)]);
        assert!(step(&mut b, down()).is_empty(), "auto-repeat");
        let other = event(Modifiers::CTRL_LEFT, Some(Key::J), false);
        assert!(step(&mut b, other).is_empty(), "another key");
        let up = event(Modifiers::CTRL_LEFT, Some(Key::Space), false);
        assert_eq!(step(&mut b, up), [("transcribe".to_string(), false)]);
    }

    #[test]
    fn letting_go_of_the_modifier_first_releases() {
        let mut b = bindings(&[("transcribe", "ctrl+space")]);
        step(&mut b, event(Modifiers::CTRL_LEFT, Some(Key::Space), true));
        let up = event(Modifiers::empty(), None, false);
        assert_eq!(step(&mut b, up), [("transcribe".to_string(), false)]);
    }

    #[test]
    fn other_modifiers_do_not_press_or_release() {
        let mut b = bindings(&[("transcribe", "ctrl")]);
        assert!(step(&mut b, event(Modifiers::SHIFT_LEFT, None, true)).is_empty());
        let ctrl = event(Modifiers::CTRL_LEFT, None, true);
        assert_eq!(step(&mut b, ctrl), [("transcribe".to_string(), true)]);
        // Shift came up; Ctrl is still down.
        assert!(step(&mut b, event(Modifiers::CTRL_LEFT, None, false)).is_empty());
        let up = event(Modifiers::empty(), None, false);
        assert_eq!(step(&mut b, up), [("transcribe".to_string(), false)]);
    }
}
