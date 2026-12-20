//! Local microphone capture, right-control push-to-talk and Whisper transcription.
mod capture;
pub mod model_download;
mod ptt;
mod whisper;

pub use capture::CaptureSession;
pub use model_download::{
    DownloadProgress, ModelDownloadError, ModelSpec, download_model, install_from_reader,
};
pub use ptt::{PttEvent, spawn_right_control_listener};
pub use whisper::WhisperRecognizer;
