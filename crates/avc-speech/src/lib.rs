//! Local microphone capture, right-control push-to-talk and Whisper transcription.
mod capture;
mod ptt;
mod whisper;

pub use capture::CaptureSession;
pub use ptt::{
    CaptureSessionHandle, PttEvent, PttGate, PttKey, PttKeyChange, ptt_change_from_rdev,
    ptt_enabled, run_capture_worker, spawn_right_control_listener,
    spawn_right_control_listener_if_ready,
};
pub use whisper::WhisperRecognizer;
