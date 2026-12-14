use avc_core::{ActionOutcome, CancellationToken};
use std::{
    os::windows::process::CommandExt,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub fn run(mode: &str, cancel: &CancellationToken) -> Result<ActionOutcome, String> {
    execute(mode, "", None, cancel)
}
pub fn speak(text: &str, cancel: &CancellationToken) -> Result<(), String> {
    execute("speak", text, None, cancel).map(|_| ())
}
pub fn target(
    mode: &str,
    text: &str,
    context: &avc_core::ExecutionContext,
    cancel: &CancellationToken,
) -> Result<ActionOutcome, String> {
    let target = context.window.ok_or("Sem janela ativa.")?;
    if crate::identity(target.0) != Some(target) {
        return Err("A janela mudou. Repete o pedido.".into());
    }
    execute(mode, text, Some(target), cancel)
}
fn execute(
    mode: &str,
    text: &str,
    window: Option<(usize, u32)>,
    cancel: &CancellationToken,
) -> Result<ActionOutcome, String> {
    cancel.check().map_err(|e| e.to_string())?;
    if matches!(
        mode,
        "button" | "selectNamed" | "closeNamed" | "current" | "chatgpt" | "closeX"
    ) && window.is_none()
    {
        return Err("Sem janela de destino.".into());
    }
    let mut child = Command::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("automation.ps1"),
        ])
        .env("AVC_OPERATION", mode)
        .env("AVC_WINDOW", window.map_or(0, |(h, _)| h).to_string())
        .env("AVC_PROCESS", window.map_or(0, |(_, pid)| pid).to_string())
        .env("AVC_RESPONSE", text)
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Não foi possível iniciar a automação do Windows.")?;
    let start = Instant::now();
    loop {
        if cancel.is_cancelled()
            || start.elapsed() > Duration::from_secs(if mode == "speak" { 45 } else { 10 })
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Automação interrompida ou tempo esgotado.".into());
        }
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            if !status.success() {
                return Err("Não foi possível verificar o alvo ou o resultado. Confirma a janela antes de repetir.".into());
            }
            return Ok(ActionOutcome {
                summary: match mode {
                    "button" => "Clique enviado.",
                    "selectNamed" => "Separador selecionado.",
                    "chatgpt" => "ChatGPT selecionado.",
                    "dark" | "light" => "Preferência de tema verificada.",
                    _ => "Separador fechado.",
                }
                .into(),
                verified: mode != "button",
            });
        }
        thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interactive_modes_require_a_bound_window() {
        let cancel = CancellationToken::new();
        for mode in [
            "button",
            "selectNamed",
            "closeNamed",
            "current",
            "chatgpt",
            "closeX",
        ] {
            assert_eq!(
                run(mode, &cancel),
                Err("Sem janela de destino.".into())
            );
        }
    }
}
