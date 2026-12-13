//! Local microphone capture, right-control push-to-talk and Whisper transcription.
mod capture;
mod ptt;
mod whisper;

pub use capture::CaptureSession;
pub use capture::list_input_devices;
pub use ptt::{PttEvent, listen, valid_pair};
pub use whisper::WhisperRecognizer;

pub mod inesc;
