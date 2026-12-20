//! Safe download and installation of the local Whisper GGML model.
//!
//! Model weights are never committed to this repository. The default model
//! is `ggml-small.bin` from the upstream ggerganov/whisper.cpp project on
//! Hugging Face (MIT licence; see `docs/speech-models.md` for attribution).
//!
//! Downloads are written to a temporary file in the destination directory,
//! validated against the expected size and upstream SHA-256 checksum when
//! one is pinned in the [`ModelSpec`], and only then moved into place. Any
//! failure (cancellation, interrupted transfer, size or checksum mismatch)
//! removes the temporary file and leaves an existing model untouched.

use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};
use thiserror::Error;

/// File name of the default Whisper model.
pub const DEFAULT_MODEL_FILE_NAME: &str = "ggml-small.bin";

/// Upstream source of the default model (ggerganov/whisper.cpp on Hugging Face).
pub const DEFAULT_MODEL_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin";

/// Size in bytes of the pinned upstream `ggml-small.bin`.
pub const DEFAULT_MODEL_SIZE: u64 = 487_601_967;

/// SHA-256 of the pinned upstream `ggml-small.bin`.
///
/// This is the LFS object id published by Hugging Face for the file in the
/// ggerganov/whisper.cpp repository. If upstream republishes the model, the
/// size and checksum must be updated together here and in
/// `scripts/download-model.ps1`.
pub const DEFAULT_MODEL_SHA256: &str =
    "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b";

/// Human-readable source and licence attribution for the default model.
pub const MODEL_SOURCE_ATTRIBUTION: &str =
    "ggml-small.bin from ggerganov/whisper.cpp on Hugging Face (MIT licence)";

const CHUNK_SIZE: usize = 64 * 1024;

/// What to download and how to validate it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSpec {
    pub url: String,
    pub file_name: String,
    /// Expected exact size, when the upstream size is known.
    pub expected_size: Option<u64>,
    /// Expected SHA-256 (hex), when an upstream checksum is published.
    pub expected_sha256: Option<String>,
}

impl ModelSpec {
    /// The pinned default model: ggml-small.bin from ggerganov/whisper.cpp.
    pub fn whisper_small() -> Self {
        Self {
            url: DEFAULT_MODEL_URL.to_owned(),
            file_name: DEFAULT_MODEL_FILE_NAME.to_owned(),
            expected_size: Some(DEFAULT_MODEL_SIZE),
            expected_sha256: Some(DEFAULT_MODEL_SHA256.to_owned()),
        }
    }
}

impl Default for ModelSpec {
    fn default() -> Self {
        Self::whisper_small()
    }
}

/// Progress reported while a download is in flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
}

impl DownloadProgress {
    pub fn fraction(&self) -> Option<f64> {
        let total = self.total_bytes?;
        if total == 0 {
            return None;
        }
        Some((self.downloaded_bytes as f64 / total as f64).clamp(0.0, 1.0))
    }
}

#[derive(Debug, Error)]
pub enum ModelDownloadError {
    #[error("The model download was cancelled.")]
    Cancelled,
    #[error("Downloaded model has an invalid size: expected {expected} bytes, got {actual} bytes.")]
    InvalidSize { expected: u64, actual: u64 },
    #[error(
        "Downloaded model failed checksum verification: expected SHA-256 {expected}, got {actual}."
    )]
    ChecksumMismatch { expected: String, actual: String },
    #[error("Could not download the model from {url}: {message}")]
    Http { url: String, message: String },
    #[error("Model download failed: {0}")]
    Io(#[from] io::Error),
}

/// Downloads `spec` over HTTPS into `destination`, reporting progress.
///
/// The transfer streams to a temporary file next to `destination`; the file
/// is validated (size and checksum) and atomically moved into place only
/// after validation succeeds. On any error, including cancellation through
/// `is_cancelled`, the temporary file is removed and an existing model at
/// `destination` is preserved unchanged.
pub fn download_model(
    spec: &ModelSpec,
    destination: &Path,
    is_cancelled: &dyn Fn() -> bool,
    on_progress: &mut dyn FnMut(DownloadProgress),
) -> Result<PathBuf, ModelDownloadError> {
    if is_cancelled() {
        return Err(ModelDownloadError::Cancelled);
    }
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .user_agent(concat!("AdvancedVoiceControl/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|error| ModelDownloadError::Http {
            url: spec.url.clone(),
            message: error.to_string(),
        })?;
    let mut response = client
        .get(&spec.url)
        .send()
        .map_err(|error| ModelDownloadError::Http {
            url: spec.url.clone(),
            message: error.to_string(),
        })?;
    let status = response.status();
    if !status.is_success() {
        return Err(ModelDownloadError::Http {
            url: spec.url.clone(),
            message: format!("upstream returned HTTP {status}"),
        });
    }
    let total_bytes = response.content_length();
    install_from_reader(
        &mut response,
        spec,
        destination,
        total_bytes,
        is_cancelled,
        on_progress,
    )
}

/// Streams `reader` to a temporary file, validates it against `spec`, then
/// atomically moves it to `destination`. This is the transport-independent
/// core of [`download_model`]; `total_bytes` should be the Content-Length
/// when the transport provides one.
pub fn install_from_reader<R: Read>(
    reader: &mut R,
    spec: &ModelSpec,
    destination: &Path,
    total_bytes: Option<u64>,
    is_cancelled: &dyn Fn() -> bool,
    on_progress: &mut dyn FnMut(DownloadProgress),
) -> Result<PathBuf, ModelDownloadError> {
    if let Some(parent) = destination.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let temp_path = temporary_path(destination);

    let result = stream_to_temp(
        reader,
        spec,
        &temp_path,
        total_bytes,
        is_cancelled,
        on_progress,
    );
    if let Err(error) = result {
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }

    match replace_atomically(&temp_path, destination) {
        Ok(()) => Ok(destination.to_path_buf()),
        Err(error) => {
            let _ = fs::remove_file(&temp_path);
            Err(error)
        }
    }
}

fn stream_to_temp<R: Read>(
    reader: &mut R,
    spec: &ModelSpec,
    temp_path: &Path,
    total_bytes: Option<u64>,
    is_cancelled: &dyn Fn() -> bool,
    on_progress: &mut dyn FnMut(DownloadProgress),
) -> Result<(), ModelDownloadError> {
    let mut file = fs::File::create(temp_path)?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut buffer = [0u8; CHUNK_SIZE];

    loop {
        if is_cancelled() {
            return Err(ModelDownloadError::Cancelled);
        }
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])?;
        hasher.update(&buffer[..read]);
        downloaded += read as u64;
        on_progress(DownloadProgress {
            downloaded_bytes: downloaded,
            total_bytes,
        });
    }

    if let Some(expected) = spec.expected_size
        && downloaded != expected
    {
        return Err(ModelDownloadError::InvalidSize {
            expected,
            actual: downloaded,
        });
    }
    if let Some(expected) = total_bytes
        && downloaded != expected
    {
        return Err(ModelDownloadError::InvalidSize {
            expected,
            actual: downloaded,
        });
    }

    if let Some(expected) = spec.expected_sha256.as_deref() {
        let expected = expected.trim().to_ascii_lowercase();
        let actual = hex(&hasher.finalize());
        if actual != expected {
            return Err(ModelDownloadError::ChecksumMismatch { expected, actual });
        }
    }

    file.sync_all()?;
    Ok(())
}

/// Temporary download path in the same directory as the destination, so the
/// final rename stays on one filesystem and is atomic.
fn temporary_path(destination: &Path) -> PathBuf {
    let file_name = destination
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "model.bin".to_owned());
    let temp_name = format!("{file_name}.part-download-{}", std::process::id());
    match destination.parent() {
        Some(parent) => parent.join(temp_name),
        None => PathBuf::from(temp_name),
    }
}

/// Moves `temp_path` over `destination`.
///
/// `fs::rename` atomically overwrites on Unix. On Windows it fails when the
/// destination exists, so fall back to moving the old file aside first and
/// restoring it if installing the new file fails.
fn replace_atomically(temp_path: &Path, destination: &Path) -> Result<(), ModelDownloadError> {
    match fs::rename(temp_path, destination) {
        Ok(()) => Ok(()),
        Err(first_error) => {
            if !destination.exists() {
                return Err(first_error.into());
            }
            let backup_path = {
                let mut name = destination
                    .file_name()
                    .map(|value| value.to_os_string())
                    .unwrap_or_default();
                name.push(format!(".backup-{}", std::process::id()));
                match destination.parent() {
                    Some(parent) => parent.join(name),
                    None => PathBuf::from(name),
                }
            };
            fs::rename(destination, &backup_path)?;
            match fs::rename(temp_path, destination) {
                Ok(()) => {
                    let _ = fs::remove_file(&backup_path);
                    Ok(())
                }
                Err(error) => {
                    let _ = fs::rename(&backup_path, destination);
                    Err(error.into())
                }
            }
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    fn spec_for(payload: &[u8]) -> ModelSpec {
        ModelSpec {
            url: "https://example.invalid/model.bin".into(),
            file_name: "model.bin".into(),
            expected_size: Some(payload.len() as u64),
            expected_sha256: Some(hex(&Sha256::digest(payload))),
        }
    }

    fn temp_dir(test_name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "avc-model-download-{test_name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn dir_entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// Reader that yields `payload` and then fails, simulating a connection
    /// that drops mid-transfer.
    struct FailingReader {
        remaining: &'static [u8],
    }

    impl Read for FailingReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.remaining.is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "connection dropped",
                ));
            }
            let n = self.remaining.len().min(buf.len());
            buf[..n].copy_from_slice(&self.remaining[..n]);
            self.remaining = &self.remaining[n..];
            Ok(n)
        }
    }

    #[test]
    fn default_spec_pins_upstream_source_size_and_checksum() {
        let spec = ModelSpec::whisper_small();
        assert_eq!(spec.file_name, "ggml-small.bin");
        assert_eq!(
            spec.url,
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin"
        );
        assert_eq!(spec.expected_size, Some(487_601_967));
        assert_eq!(
            spec.expected_sha256.as_deref(),
            Some("1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b")
        );
        assert!(spec.url.starts_with("https://"));
        assert!(MODEL_SOURCE_ATTRIBUTION.contains("MIT"));
    }

    #[test]
    fn successful_install_writes_file_reports_progress_and_cleans_temp() {
        let dir = temp_dir("success");
        let destination = dir.join("model.bin");
        let payload = b"validated model bytes".repeat(1024);
        let mut reader = io::Cursor::new(payload.clone());
        let mut progress = Vec::new();

        let installed = install_from_reader(
            &mut reader,
            &spec_for(&payload),
            &destination,
            Some(payload.len() as u64),
            &|| false,
            &mut |update| progress.push(update),
        )
        .unwrap();

        assert_eq!(installed, destination);
        assert_eq!(fs::read(&destination).unwrap(), payload);
        assert_eq!(dir_entries(&dir), ["model.bin"]);
        assert!(!progress.is_empty());
        assert_eq!(
            progress.last().unwrap().downloaded_bytes,
            payload.len() as u64
        );
        assert_eq!(progress.last().unwrap().fraction(), Some(1.0));
        assert!(
            progress
                .windows(2)
                .all(|pair| pair[0].downloaded_bytes <= pair[1].downloaded_bytes)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn successful_download_replaces_existing_model_only_after_validation() {
        let dir = temp_dir("replace");
        let destination = dir.join("model.bin");
        fs::write(&destination, b"previous model").unwrap();
        let payload = b"replacement model".repeat(512);
        let mut reader = io::Cursor::new(payload.clone());

        install_from_reader(
            &mut reader,
            &spec_for(&payload),
            &destination,
            None,
            &|| false,
            &mut |_| {},
        )
        .unwrap();

        assert_eq!(fs::read(&destination).unwrap(), payload);
        assert_eq!(dir_entries(&dir), ["model.bin"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pre_cancelled_download_preserves_existing_model_and_leaves_no_temp() {
        let dir = temp_dir("pre-cancelled");
        let destination = dir.join("model.bin");
        fs::write(&destination, b"keep me").unwrap();
        let payload = b"bytes".repeat(1024);
        let mut reader = io::Cursor::new(payload.clone());

        let error = install_from_reader(
            &mut reader,
            &spec_for(&payload),
            &destination,
            Some(payload.len() as u64),
            &|| true,
            &mut |_| {},
        )
        .unwrap_err();

        assert!(matches!(error, ModelDownloadError::Cancelled));
        assert_eq!(fs::read(&destination).unwrap(), b"keep me");
        assert_eq!(dir_entries(&dir), ["model.bin"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancellation_mid_download_preserves_existing_model_and_leaves_no_temp() {
        let dir = temp_dir("cancel-mid");
        let destination = dir.join("model.bin");
        fs::write(&destination, b"keep me").unwrap();
        let payload = vec![7u8; CHUNK_SIZE * 4];
        let mut reader = io::Cursor::new(payload.clone());
        let cancelled = Arc::new(AtomicBool::new(false));
        let flag = cancelled.clone();

        let error = install_from_reader(
            &mut reader,
            &spec_for(&payload),
            &destination,
            Some(payload.len() as u64),
            &move || flag.load(Ordering::SeqCst),
            &mut |_| cancelled.store(true, Ordering::SeqCst),
        )
        .unwrap_err();

        assert!(matches!(error, ModelDownloadError::Cancelled));
        assert_eq!(fs::read(&destination).unwrap(), b"keep me");
        assert_eq!(dir_entries(&dir), ["model.bin"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn interrupted_download_preserves_existing_model_and_leaves_no_temp() {
        let dir = temp_dir("interrupted");
        let destination = dir.join("model.bin");
        fs::write(&destination, b"keep me").unwrap();
        let payload: &'static [u8] = Box::leak(vec![3u8; CHUNK_SIZE * 2].into_boxed_slice());
        let mut reader = FailingReader { remaining: payload };

        let error = install_from_reader(
            &mut reader,
            &spec_for(payload),
            &destination,
            Some(payload.len() as u64),
            &|| false,
            &mut |_| {},
        )
        .unwrap_err();

        assert!(matches!(error, ModelDownloadError::Io(_)));
        assert_eq!(fs::read(&destination).unwrap(), b"keep me");
        assert_eq!(dir_entries(&dir), ["model.bin"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn truncated_download_is_reported_as_invalid_size() {
        let dir = temp_dir("truncated");
        let destination = dir.join("model.bin");
        let payload = b"short".repeat(128);
        let mut reader = io::Cursor::new(payload.clone());
        // The transport promised more bytes than the body actually delivers.
        let spec = ModelSpec {
            expected_size: None,
            expected_sha256: None,
            ..spec_for(&payload)
        };

        let error = install_from_reader(
            &mut reader,
            &spec,
            &destination,
            Some(payload.len() as u64 + 4096),
            &|| false,
            &mut |_| {},
        )
        .unwrap_err();

        assert!(matches!(
            error,
            ModelDownloadError::InvalidSize { expected, actual }
                if expected == payload.len() as u64 + 4096 && actual == payload.len() as u64
        ));
        assert!(!destination.exists());
        assert!(dir_entries(&dir).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unexpected_size_is_rejected_and_preserves_existing_model() {
        let dir = temp_dir("invalid-size");
        let destination = dir.join("model.bin");
        fs::write(&destination, b"keep me").unwrap();
        let payload = b"bytes".repeat(256);
        let mut reader = io::Cursor::new(payload.clone());
        let mut spec = spec_for(&payload);
        spec.expected_size = Some(payload.len() as u64 + 1);

        let error = install_from_reader(
            &mut reader,
            &spec,
            &destination,
            None,
            &|| false,
            &mut |_| {},
        )
        .unwrap_err();

        assert!(matches!(
            error,
            ModelDownloadError::InvalidSize { expected, actual }
                if expected == payload.len() as u64 + 1 && actual == payload.len() as u64
        ));
        assert_eq!(fs::read(&destination).unwrap(), b"keep me");
        assert_eq!(dir_entries(&dir), ["model.bin"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn checksum_mismatch_is_rejected_and_preserves_existing_model() {
        let dir = temp_dir("checksum-mismatch");
        let destination = dir.join("model.bin");
        fs::write(&destination, b"keep me").unwrap();
        let payload = b"bytes".repeat(256);
        let mut reader = io::Cursor::new(payload.clone());
        let mut spec = spec_for(&payload);
        spec.expected_sha256 = Some("0".repeat(64));

        let error = install_from_reader(
            &mut reader,
            &spec,
            &destination,
            Some(payload.len() as u64),
            &|| false,
            &mut |_| {},
        )
        .unwrap_err();

        assert!(matches!(
            error,
            ModelDownloadError::ChecksumMismatch { ref expected, ref actual }
                if expected == &"0".repeat(64) && actual.len() == 64 && actual != expected
        ));
        assert_eq!(fs::read(&destination).unwrap(), b"keep me");
        assert_eq!(dir_entries(&dir), ["model.bin"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn checksum_comparison_is_case_insensitive() {
        let dir = temp_dir("checksum-case");
        let destination = dir.join("model.bin");
        let payload = b"case insensitive".repeat(64);
        let mut reader = io::Cursor::new(payload.clone());
        let mut spec = spec_for(&payload);
        spec.expected_sha256 = spec.expected_sha256.map(|value| value.to_uppercase());

        install_from_reader(
            &mut reader,
            &spec,
            &destination,
            None,
            &|| false,
            &mut |_| {},
        )
        .unwrap();

        assert_eq!(fs::read(&destination).unwrap(), payload);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn progress_without_total_has_no_fraction() {
        let progress = DownloadProgress {
            downloaded_bytes: 10,
            total_bytes: None,
        };
        assert_eq!(progress.fraction(), None);
        let zero_total = DownloadProgress {
            downloaded_bytes: 0,
            total_bytes: Some(0),
        };
        assert_eq!(zero_total.fraction(), None);
    }
}
