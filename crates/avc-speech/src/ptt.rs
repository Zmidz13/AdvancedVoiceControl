use crate::CaptureSession;
use crossbeam_channel::{Sender, unbounded};
use rdev::{Event, EventType, Key, listen};
use std::thread;

#[derive(Debug)]
pub enum PttEvent {
    RecordingStarted,
    RecordingStopped(Vec<f32>),
    Error(String),
}

/// Listens for Right Ctrl only. Audio capture is delegated to a worker and is
/// created on key-down and dropped on key-up; Left Ctrl is intentionally ignored.
pub fn spawn_right_control_listener(device_name: String, output: Sender<PttEvent>) {
    let (signal_tx, signal_rx) = unbounded::<bool>();
    let audio_output = output.clone();

    let _audio_worker = thread::Builder::new()
        .name("avc-audio-session".into())
        .spawn(move || {
            let mut active: Option<CaptureSession> = None;
            while let Ok(pressed) = signal_rx.recv() {
                if pressed {
                    if active.is_some() {
                        continue;
                    }
                    match CaptureSession::start(&device_name) {
                        Ok(session) => {
                            active = Some(session);
                            let _ = audio_output.send(PttEvent::RecordingStarted);
                        }
                        Err(error) => {
                            let _ = audio_output.send(PttEvent::Error(error.to_string()));
                        }
                    }
                } else if let Some(session) = active.take() {
                    let samples = session.finish();
                    let _ = audio_output.send(PttEvent::RecordingStopped(samples));
                }
            }
        });

    let hook_output = output.clone();
    let _hook_worker = thread::Builder::new()
        .name("avc-right-control-hook".into())
        .spawn(move || {
            let mut pressed = false;
            let callback = move |event: Event| match event.event_type {
                EventType::KeyPress(Key::ControlRight) if !pressed => {
                    pressed = true;
                    let _ = signal_tx.send(true);
                }
                EventType::KeyRelease(Key::ControlRight) if pressed => {
                    pressed = false;
                    let _ = signal_tx.send(false);
                }
                _ => {}
            };
            if let Err(error) = listen(callback) {
                let _ = hook_output.send(PttEvent::Error(format!(
                    "Falha ao iniciar o gancho global do teclado: {error:?}"
                )));
            }
        });
}
