//! One local worker per Portuguese recognizer. No audio files or TCP listener.
use anyhow::{Context, Result, bail};
use crossbeam_channel::{Receiver, Sender, bounded};
use std::{
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
pub const MODEL: &str = "inesc-id/WhisperLv3-FT";
const REVISION: &str = "f8de19439c8c10134c87dc9b4eb75f963985a35f";
fn paths() -> Option<(PathBuf, PathBuf)> {
    let python = PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("AdvancedVoiceControl/inesc/Scripts/python.exe");
    let model = PathBuf::from(std::env::var_os("USERPROFILE")?)
        .join(".cache/huggingface/hub/models--rnribeiro--faster-whisper-large-v3-ft/snapshots")
        .join(REVISION);
    (python.is_file()
        && [
            "config.json",
            "model.bin",
            "tokenizer.json",
            "preprocessor_config.json",
            "vocabulary.json",
        ]
        .iter()
        .all(|f| model.join(f).is_file()))
    .then_some((python, model))
}
pub fn available() -> bool {
    paths().is_some()
}
struct Worker {
    child: Child,
    send: Sender<Vec<u8>>,
    receive: Receiver<String>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Worker {
    fn start(threads: i32) -> Result<Self> {
        let (python, model) = paths().context("Instala o módulo INESC-ID.")?;
        let mut child = Command::new(python)
            .args(["-I", "-u", "-X", "utf8", "-c", include_str!("inesc.py")])
            .arg(model)
            .arg(threads.clamp(1, 16).to_string())
            .env_remove("DEEPSEEK_API_KEY")
            .env_remove("AVC_API_KEY")
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let (send, requests) = bounded::<Vec<u8>>(1);
        let (results, receive) = bounded(1);
        thread::spawn(move || {
            while let Ok(bytes) = requests.recv() {
                if stdin
                    .write_all(&(bytes.len() as u32).to_le_bytes())
                    .and_then(|_| stdin.write_all(&bytes))
                    .and_then(|_| stdin.flush())
                    .is_err()
                {
                    break;
                }
                drop(bytes);
                let mut line = String::new();
                if !matches!(stdout.read_line(&mut line),Ok(n) if n>0)
                    || results.send(line).is_err()
                {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            send,
            receive,
        })
    }
}
pub struct Portuguese {
    threads: i32,
    worker: Option<Worker>,
}
impl Portuguese {
    pub fn new(threads: i32) -> Result<Self> {
        anyhow::ensure!(available(), "INESC-ID indisponível.");
        Ok(Self {
            threads,
            worker: None,
        })
    }
    pub fn transcribe(&mut self, audio: &[f32], abort: &dyn Fn() -> bool) -> Result<String> {
        anyhow::ensure!(
            (5600..=5_760_000).contains(&audio.len()),
            "Duração do áudio inválida."
        );
        if self.worker.is_none() {
            self.worker = Some(Worker::start(self.threads)?);
        }
        let worker = self.worker.take().unwrap();
        let bytes = audio.iter().flat_map(|x| x.to_le_bytes()).collect();
        worker
            .send
            .send(bytes)
            .map_err(|_| anyhow::anyhow!("INESC-ID indisponível."))?;
        let start = Instant::now();
        loop {
            if abort() || start.elapsed() > Duration::from_secs(120) {
                bail!("Transcrição interrompida.")
            }
            match worker.receive.recv_timeout(Duration::from_millis(25)) {
                Ok(response) => {
                    let (device, text) = response
                        .split_once('\t')
                        .context("Resposta de voz inválida.")?;
                    tracing::info!("INESC-ID backend: {}", device);
                    #[cfg(test)]
                    println!("INESC-ID {device} {:?}", start.elapsed());
                    self.worker = Some(worker);
                    anyhow::ensure!(!text.trim().is_empty(), "Não foi detetada fala no áudio.");
                    return Ok(text.trim().to_owned());
                }
                Err(crossbeam_channel::RecvTimeoutError::Timeout) => continue,
                Err(_) => bail!(
                    "INESC-ID indisponível. Verifica o módulo de voz ou escolhe outro modelo."
                ),
            }
        }
    }
}
