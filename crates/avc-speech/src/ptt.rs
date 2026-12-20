use crate::CaptureSession;
use crossbeam_channel::{Receiver, Sender, unbounded};
use rdev::{EventType, Key, listen};
use std::thread;

#[derive(Debug)]
pub enum PttEvent {
    RecordingStarted,
    RecordingStopped(Vec<f32>),
    Error(String),
}

/// Identity of a key relevant to push-to-talk. Only `RightControl` is a
/// trigger; the explicit `LeftControl` variant exists so tests can prove
/// that the left key is ignored rather than merely unhandled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PttKey {
    RightControl,
    LeftControl,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PttKeyChange {
    Pressed(PttKey),
    Released(PttKey),
}

/// Maps a raw `rdev` event type to a push-to-talk key change. Non-keyboard
/// events (mouse, wheel) return `None`.
pub fn ptt_change_from_rdev(event_type: &EventType) -> Option<PttKeyChange> {
    match event_type {
        EventType::KeyPress(Key::ControlRight) => Some(PttKeyChange::Pressed(PttKey::RightControl)),
        EventType::KeyPress(Key::ControlLeft) => Some(PttKeyChange::Pressed(PttKey::LeftControl)),
        EventType::KeyRelease(Key::ControlRight) => {
            Some(PttKeyChange::Released(PttKey::RightControl))
        }
        EventType::KeyRelease(Key::ControlLeft) => {
            Some(PttKeyChange::Released(PttKey::LeftControl))
        }
        EventType::KeyPress(_) => Some(PttKeyChange::Pressed(PttKey::Other)),
        EventType::KeyRelease(_) => Some(PttKeyChange::Released(PttKey::Other)),
        _ => None,
    }
}

/// Pure push-to-talk decision gate.
///
/// Only a first Right Ctrl press starts a capture and only the matching
/// release stops it. Key auto-repeat presses, stray releases, and any
/// other key (including Left Ctrl) are ignored. `on_change` returns
/// `Some(true)` to start, `Some(false)` to stop, and `None` to ignore.
#[derive(Debug, Default)]
pub struct PttGate {
    pressed: bool,
}

impl PttGate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    pub fn on_change(&mut self, change: PttKeyChange) -> Option<bool> {
        match change {
            PttKeyChange::Pressed(PttKey::RightControl) if !self.pressed => {
                self.pressed = true;
                Some(true)
            }
            PttKeyChange::Released(PttKey::RightControl) if self.pressed => {
                self.pressed = false;
                Some(false)
            }
            _ => None,
        }
    }
}

/// A live capture session. Production code uses [`CaptureSession`]
/// (backed by cpal); automated tests supply a fake implementation so CI
/// never opens a real microphone or records real audio.
pub trait CaptureSessionHandle {
    fn into_samples(self) -> Vec<f32>;
}

impl CaptureSessionHandle for CaptureSession {
    fn into_samples(self) -> Vec<f32> {
        CaptureSession::finish(self)
    }
}

/// Capture-session worker: creates a session on the first start signal,
/// ignores repeat start signals while one is active, and finishes (and
/// thereby closes) the session on the stop signal. This is the loop the
/// production listener runs, parameterised over how sessions are created
/// so tests can inject a fake audio source.
pub fn run_capture_worker<S, F>(
    signal_rx: Receiver<bool>,
    output: Sender<PttEvent>,
    mut start_session: F,
) where
    S: CaptureSessionHandle,
    F: FnMut() -> Result<S, String>,
{
    let mut active: Option<S> = None;
    while let Ok(pressed) = signal_rx.recv() {
        if pressed {
            if active.is_some() {
                continue;
            }
            match start_session() {
                Ok(session) => {
                    active = Some(session);
                    let _ = output.send(PttEvent::RecordingStarted);
                }
                Err(error) => {
                    let _ = output.send(PttEvent::Error(error));
                }
            }
        } else if let Some(session) = active.take() {
            let samples = session.into_samples();
            let _ = output.send(PttEvent::RecordingStopped(samples));
        }
    }
}

/// Push-to-talk may only open the microphone when a speech model is
/// installed. The runtime uses this predicate before starting any
/// listener, so a missing model means no capture device is ever opened.
pub fn ptt_enabled(model_ready: bool) -> bool {
    model_ready
}

/// Listens for Right Ctrl only. Audio capture is delegated to a worker and is
/// created on key-down and dropped on key-up; Left Ctrl is intentionally ignored.
///
/// Returns `false` without spawning any thread (and therefore without
/// opening a microphone) when `model_ready` is false.
pub fn spawn_right_control_listener_if_ready(
    model_ready: bool,
    device_name: String,
    output: Sender<PttEvent>,
) -> bool {
    if !ptt_enabled(model_ready) {
        return false;
    }
    spawn_right_control_listener(device_name, output);
    true
}

/// Listens for Right Ctrl only, unconditionally. Prefer
/// [`spawn_right_control_listener_if_ready`] so the microphone stays
/// closed while no model is installed.
pub fn spawn_right_control_listener(device_name: String, output: Sender<PttEvent>) {
    let (signal_tx, signal_rx) = unbounded::<bool>();
    let audio_output = output.clone();

    let _audio_worker = thread::Builder::new()
        .name("avc-audio-session".into())
        .spawn(move || {
            run_capture_worker(signal_rx, audio_output, || {
                CaptureSession::start(&device_name).map_err(|error| error.to_string())
            });
        });

    let hook_output = output.clone();
    let _hook_worker = thread::Builder::new()
        .name("avc-right-control-hook".into())
        .spawn(move || {
            let mut gate = PttGate::new();
            let callback = move |event: rdev::Event| {
                if let Some(change) = ptt_change_from_rdev(&event.event_type)
                    && let Some(pressed) = gate.on_change(change)
                {
                    let _ = signal_tx.send(pressed);
                }
            };
            if let Err(error) = listen(callback) {
                let _ = hook_output.send(PttEvent::Error(format!(
                    "Global keyboard hook failed: {error:?}"
                )));
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_starts_only_on_first_right_ctrl_press() {
        let mut gate = PttGate::new();
        assert_eq!(
            gate.on_change(PttKeyChange::Pressed(PttKey::RightControl)),
            Some(true)
        );
        // Key auto-repeat must not start a second session.
        assert_eq!(
            gate.on_change(PttKeyChange::Pressed(PttKey::RightControl)),
            None
        );
        assert!(gate.is_pressed());
    }

    #[test]
    fn gate_ignores_left_ctrl_and_other_keys() {
        let mut gate = PttGate::new();
        for key in [PttKey::LeftControl, PttKey::Other] {
            assert_eq!(gate.on_change(PttKeyChange::Pressed(key)), None);
            assert_eq!(gate.on_change(PttKeyChange::Released(key)), None);
        }
        assert!(!gate.is_pressed());
    }

    #[test]
    fn gate_stops_only_on_right_ctrl_release() {
        let mut gate = PttGate::new();
        // Stray release before any press is ignored.
        assert_eq!(
            gate.on_change(PttKeyChange::Released(PttKey::RightControl)),
            None
        );
        assert_eq!(
            gate.on_change(PttKeyChange::Pressed(PttKey::RightControl)),
            Some(true)
        );
        // Releasing Left Ctrl while Right Ctrl is held must not stop capture.
        assert_eq!(
            gate.on_change(PttKeyChange::Released(PttKey::LeftControl)),
            None
        );
        assert!(gate.is_pressed());
        assert_eq!(
            gate.on_change(PttKeyChange::Released(PttKey::RightControl)),
            Some(false)
        );
        assert!(!gate.is_pressed());
    }

    #[test]
    fn rdev_right_ctrl_events_map_to_right_control_changes() {
        assert_eq!(
            ptt_change_from_rdev(&EventType::KeyPress(Key::ControlRight)),
            Some(PttKeyChange::Pressed(PttKey::RightControl))
        );
        assert_eq!(
            ptt_change_from_rdev(&EventType::KeyRelease(Key::ControlRight)),
            Some(PttKeyChange::Released(PttKey::RightControl))
        );
        assert_eq!(
            ptt_change_from_rdev(&EventType::KeyPress(Key::ControlLeft)),
            Some(PttKeyChange::Pressed(PttKey::LeftControl))
        );
        assert_eq!(
            ptt_change_from_rdev(&EventType::KeyRelease(Key::ControlLeft)),
            Some(PttKeyChange::Released(PttKey::LeftControl))
        );
    }

    #[test]
    fn ptt_requires_an_installed_model() {
        assert!(!ptt_enabled(false));
        assert!(ptt_enabled(true));
    }
}
