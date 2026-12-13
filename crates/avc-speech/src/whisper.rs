use anyhow::{Context, Result};
use std::path::Path;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub struct WhisperRecognizer {
    context: WhisperContext,
    language: String,
    threads: i32,
}

impl WhisperRecognizer {
    pub fn load(model_path: &Path, language: &str, threads: i32) -> Result<Self> {
        if !model_path.is_file() {
            anyhow::bail!(
                "Whisper model not found at {}. Download a GGML model first.",
                model_path.display()
            );
        }
        let context = WhisperContext::new_with_params(
            model_path.to_string_lossy().as_ref(),
            WhisperContextParameters::default(),
        )
        .context("Could not initialise the local Whisper model.")?;
        Ok(Self {
            context,
            language: language.to_owned(),
            threads: threads.max(1),
        })
    }

    pub fn transcribe(&self, samples_16khz_mono: &[f32]) -> Result<String> {
        if samples_16khz_mono.len() < 5_600 {
            anyhow::bail!("Utterance is too short to transcribe.");
        }
        let mut state = self
            .context
            .create_state()
            .context("Could not create Whisper state.")?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        if self.language != "auto" {
            params.set_language(Some(&self.language));
        }
        params.set_n_threads(self.threads);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_print_special(false);
        params.set_no_context(true);
        state
            .full(params, samples_16khz_mono)
            .context("Whisper transcription failed.")?;
        let transcript = state
            .as_iter()
            .map(|segment| segment.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        let transcript = transcript.trim().to_owned();
        if transcript.is_empty() {
            anyhow::bail!("No speech was recognised.");
        }
        Ok(transcript)
    }
}
