//! Local microphone capture, right-control push-to-talk and Whisper transcription.
mod capture;
mod ptt;
mod whisper;

pub use capture::CaptureSession;
pub use ptt::{PttEvent, spawn_right_control_listener};
pub use whisper::WhisperRecognizer;
