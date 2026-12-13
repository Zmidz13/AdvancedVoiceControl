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
                "Modelo Whisper não encontrado em {}. Transfere primeiro um modelo GGML.",
                model_path.display()
            );
        }
        let context = WhisperContext::new_with_params(
            model_path.to_string_lossy().as_ref(),
            WhisperContextParameters::default(),
        )
        .context("Não foi possível inicializar o modelo Whisper local.")?;
        Ok(Self {
            context,
            language: language.to_owned(),
            threads: threads.max(1),
        })
    }

    pub fn transcribe(&self, samples_16khz_mono: &[f32]) -> Result<String> {
        if samples_16khz_mono.len() < 5_600 {
            anyhow::bail!("O áudio é demasiado curto para ser transcrito.");
        }
        let mut state = self
            .context
            .create_state()
            .context("Não foi possível criar o estado do Whisper.")?;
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
            .context("A transcrição do Whisper falhou.")?;
        let transcript = state
            .as_iter()
            .map(|segment| segment.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        let transcript = transcript.trim().to_owned();
        if transcript.is_empty() {
            anyhow::bail!("Não foi detetada fala no áudio.");
        }
        Ok(transcript)
    }
}
