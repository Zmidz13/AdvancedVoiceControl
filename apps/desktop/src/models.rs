use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};
pub const MODELS: [(&str, u64, &str); 3] = [
    (
        "ggml-tiny.bin",
        77691713,
        "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21",
    ),
    (
        "ggml-base.bin",
        147951465,
        "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
    ),
    (
        "ggml-small.bin",
        487601967,
        "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b",
    ),
];

#[derive(Default)]
pub struct Progress {
    pub bytes: AtomicU64,
    pub cancel: AtomicBool,
}
pub struct Download {
    progress: Arc<Progress>,
    total: u64,
    job: std::thread::JoinHandle<anyhow::Result<()>>,
}
impl Download {
    pub fn start(dir: PathBuf, index: usize) -> Self {
        let progress = Arc::<Progress>::default();
        let state = progress.clone();
        let (name, total, hash) = MODELS[index];
        let job = std::thread::spawn(move || {
            std::fs::create_dir_all(&dir)?;
            let path = dir.join(name);
            let part = path.with_extension("part");
            let mut offset = part.metadata().map_or(0, |m| m.len());
            if offset > total {
                offset = 0
            }
            let mut buf = [0; 65536];
            let check = || -> anyhow::Result<()> {
                anyhow::ensure!(
                    !state.cancel.load(Ordering::Relaxed),
                    "Transferência em pausa."
                );
                Ok(())
            };
            if offset < total {
                let client = reqwest::blocking::Client::builder()
                    .connect_timeout(Duration::from_secs(10))
                    .timeout(Duration::from_secs(900))
                    .build()?;
                let mut request = client.get(format!(
                    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{name}"
                ));
                if offset > 0 {
                    request = request.header("Range", format!("bytes={offset}-"))
                }
                let mut response = request.send()?.error_for_status()?;
                if response.status() != 206 {
                    offset = 0
                }
                let mut file = OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(offset == 0)
                    .append(offset > 0)
                    .open(&part)?;
                loop {
                    check()?;
                    let n = response.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    offset += n as u64;
                    anyhow::ensure!(offset <= total, "Tamanho inesperado.");
                    file.write_all(&buf[..n])?;
                    state.bytes.store(offset, Ordering::Relaxed);
                }
                file.sync_all()?;
            }
            anyhow::ensure!(
                offset == total,
                "Transferência incompleta. Retoma para continuar."
            );
            let mut digest = Sha256::new();
            let mut file = File::open(&part)?;
            loop {
                check()?;
                let n = file.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                digest.update(&buf[..n]);
            }
            drop(file);
            if format!("{:x}", digest.finalize()) != hash {
                std::fs::remove_file(part)?;
                anyhow::bail!(
                    "O modelo não passou a verificação de integridade. Repete a transferência."
                )
            }
            check()?;
            std::fs::rename(part, path)?;
            Ok(())
        });
        Self {
            progress,
            total,
            job,
        }
    }
    pub fn ui(&self, ui: &mut egui::Ui, locale: &str) -> bool {
        let n = self.progress.bytes.load(Ordering::Relaxed);
        ui.add(
            egui::ProgressBar::new(n as f32 / self.total as f32).text(format!(
                "{} / {} MB",
                n / 1000000,
                self.total / 1000000
            )),
        );
        if ui
            .button(crate::i18n::tr(locale, "Pausar transferência"))
            .clicked()
        {
            self.progress.cancel.store(true, Ordering::Relaxed)
        }
        self.job.is_finished()
    }
    pub fn finish(self) -> String {
        match self.job.join() {
            Ok(Ok(())) => "Modelo verificado. Guarda a escolha e reinicia a aplicação.".into(),
            Ok(Err(e)) if e.is::<reqwest::Error>() => {
                "Falha na ligação. Verifica a rede e tenta novamente.".into()
            }
            Ok(Err(e)) => e.to_string(),
            _ => "Erro na transferência.".into(),
        }
    }
}
#[test]
#[ignore = "downloads the Tiny model"]
fn tiny_resume() {
    let dir = std::env::temp_dir().join(format!("avc-download-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let dl = Download::start(dir.clone(), 0);
    while dl.progress.bytes.load(Ordering::Relaxed) == 0 && !dl.job.is_finished() {
        std::thread::sleep(Duration::from_millis(5))
    }
    dl.progress.cancel.store(true, Ordering::Relaxed);
    assert!(dl.job.join().unwrap().is_err());
    assert!(dir.join("ggml-tiny.part").exists());
    Download::start(dir.clone(), 0).job.join().unwrap().unwrap();
    std::fs::remove_file(dir.join(MODELS[0].0)).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
