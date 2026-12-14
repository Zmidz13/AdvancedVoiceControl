use avc_core::{
    Action, ActionExecutor, ActionOutcome, CancellationToken, Direction, ExecutionContext,
};
use std::{env, fs, path::PathBuf, process::Command, thread, time::Duration};
use windows_sys::Win32::{
    Foundation::POINT,
    UI::Input::KeyboardAndMouse::{
        KEYEVENTF_KEYUP, MOUSEEVENTF_WHEEL, VK_CONTROL, VK_SHIFT, VK_TAB, VK_VOLUME_DOWN,
        VK_VOLUME_MUTE, VK_VOLUME_UP, keybd_event, mouse_event,
    },
    UI::WindowsAndMessaging::{GetCursorPos, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SetCursorPos},
};

pub struct WindowsExecutor {
    pub default_browser: String,
}

impl Default for WindowsExecutor {
    fn default() -> Self {
        Self {
            default_browser: "brave".into(),
        }
    }
}

impl WindowsExecutor {
    fn executable_candidates(app: &str) -> Result<Vec<PathBuf>, String> {
        let local = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_default();
        let program = env::var_os("PROGRAMFILES")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
        let x86 = env::var_os("PROGRAMFILES(X86)")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"));
        let mut candidates = Vec::new();

        match app.to_lowercase().as_str() {
            "mspaint" => candidates.push(PathBuf::from(r"C:\Windows\System32\mspaint.exe")),
            "taskmgr" => candidates.push(PathBuf::from(r"C:\Windows\System32\Taskmgr.exe")),
            "zoom" => candidates.push(
                PathBuf::from(env::var_os("APPDATA").unwrap_or_default())
                    .join(r"Zoom\bin\Zoom.exe"),
            ),
            "discord" => {
                if let Ok(entries) = fs::read_dir(local.join("Discord")) {
                    let mut versions: Vec<_> = entries
                        .flatten()
                        .filter(|entry| entry.file_name().to_string_lossy().starts_with("app-"))
                        .collect();
                    versions.sort_by_key(|entry| entry.file_name());
                    versions.reverse();
                    candidates.extend(
                        versions
                            .into_iter()
                            .map(|entry| entry.path().join("Discord.exe")),
                    );
                }
            }
            "brave" => candidates.extend([
                program.join(r"BraveSoftware\Brave-Browser\Application\brave.exe"),
                x86.join(r"BraveSoftware\Brave-Browser\Application\brave.exe"),
                local.join(r"BraveSoftware\Brave-Browser\Application\brave.exe"),
            ]),
            "chrome" => candidates.extend([
                program.join(r"Google\Chrome\Application\chrome.exe"),
                x86.join(r"Google\Chrome\Application\chrome.exe"),
                local.join(r"Google\Chrome\Application\chrome.exe"),
            ]),
            "edge" => candidates.extend([
                program.join(r"Microsoft\Edge\Application\msedge.exe"),
                x86.join(r"Microsoft\Edge\Application\msedge.exe"),
            ]),
            "firefox" => candidates.extend([
                program.join(r"Mozilla Firefox\firefox.exe"),
                x86.join(r"Mozilla Firefox\firefox.exe"),
            ]),
            "spotify" => candidates.extend([
                local.join(r"Microsoft\WindowsApps\Spotify.exe"),
                local.join(r"Programs\Spotify\Spotify.exe"),
            ]),
            "calculator" => candidates.push(PathBuf::from(r"C:\Windows\System32\calc.exe")),
            "notepad" => candidates.push(PathBuf::from(r"C:\Windows\System32\notepad.exe")),
            "explorer" => candidates.push(PathBuf::from(r"C:\Windows\explorer.exe")),
            "word" => candidates.extend([
                program.join(r"Microsoft Office\root\Office16\WINWORD.EXE"),
                x86.join(r"Microsoft Office\root\Office16\WINWORD.EXE"),
            ]),
            "excel" => candidates.extend([
                program.join(r"Microsoft Office\root\Office16\EXCEL.EXE"),
                x86.join(r"Microsoft Office\root\Office16\EXCEL.EXE"),
            ]),
            "powerpoint" => candidates.extend([
                program.join(r"Microsoft Office\root\Office16\POWERPNT.EXE"),
                x86.join(r"Microsoft Office\root\Office16\POWERPNT.EXE"),
            ]),
            "outlook" => candidates.extend([
                program.join(r"Microsoft Office\root\Office16\OUTLOOK.EXE"),
                x86.join(r"Microsoft Office\root\Office16\OUTLOOK.EXE"),
            ]),
            "teams" => candidates.extend([
                local.join(r"Microsoft\WindowsApps\ms-teams.exe"),
                local.join(r"Programs\Microsoft Teams\current\Teams.exe"),
            ]),
            "vscode" => candidates.extend([
                local.join(r"Programs\Microsoft VS Code\Code.exe"),
                program.join(r"Microsoft VS Code\Code.exe"),
            ]),
            _ => {
                return Err(format!("Aplicação não autorizada pelo AVC: {app}"));
            }
        }
        Ok(candidates)
    }

    fn launch(app: &str) -> Result<ActionOutcome, String> {
        let candidates = Self::executable_candidates(app)?;
        let executable = candidates
            .into_iter()
            .find(|candidate| {
                if candidate.components().count() == 1 {
                    true
                } else {
                    candidate.is_file()
                }
            })
            .ok_or_else(|| {
                format!("Não foi possível encontrar um executável instalado para {app}.")
            })?;
        Command::new(&executable).spawn().map_err(|error| {
            format!(
                "Não foi possível abrir {app} em {}: {error}",
                executable.display()
            )
        })?;
        Ok(ActionOutcome {
            summary: format!("Pedido para abrir {app} enviado."),
            verified: false,
        })
    }

    fn key(vk: u16) {
        unsafe {
            keybd_event(vk as u8, 0, 0, 0);
            keybd_event(vk as u8, 0, KEYEVENTF_KEYUP, 0);
        }
    }

    fn combo(modifiers: &[u16], key: u16) {
        unsafe {
            for modifier in modifiers {
                keybd_event(*modifier as u8, 0, 0, 0);
            }
            keybd_event(key as u8, 0, 0, 0);
            keybd_event(key as u8, 0, KEYEVENTF_KEYUP, 0);
            for modifier in modifiers.iter().rev() {
                keybd_event(*modifier as u8, 0, KEYEVENTF_KEYUP, 0);
            }
        }
    }

    fn ensure_browser(&self, open_if_missing: bool) -> Result<(), String> {
        let is_browser = |name: &str| {
            matches!(
                name,
                "brave.exe" | "chrome.exe" | "msedge.exe" | "firefox.exe"
            )
        };
        let current = crate::foreground_process_name()
            .unwrap_or_default()
            .to_lowercase();
        if is_browser(&current) {
            return Ok(());
        }
        if !open_if_missing {
            return Err(
                "É necessário ter uma janela do navegador em primeiro plano para esta ação. Nada foi alterado.".into(),
            );
        }
        Self::launch(&self.default_browser)?;
        thread::sleep(Duration::from_millis(650));
        let current = crate::foreground_process_name()
            .unwrap_or_default()
            .to_lowercase();
        if is_browser(&current) {
            Ok(())
        } else {
            Err("Não foi possível confirmar o foco da janela do navegador. Nenhum atalho foi enviado.".into())
        }
    }

    fn browser_shortcut(
        &self,
        modifiers: &[u16],
        key: u16,
        label: &str,
        open_if_missing: bool,
        cancel: &CancellationToken,
    ) -> Result<ActionOutcome, String> {
        self.ensure_browser(open_if_missing)?;
        cancel.check().map_err(|e| e.to_string())?;
        Self::combo(modifiers, key);
        Ok(ActionOutcome {
            summary: format!("Atalho do navegador enviado: {label}."),
            verified: false,
        })
    }

    fn open_url(url: &str) -> Result<ActionOutcome, String> {
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return Err("Só são aceites endereços HTTP e HTTPS.".into());
        }
        Command::new(r"C:\Windows\System32\rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .map_err(|error| format!("Não foi possível abrir o endereço: {error}"))?;
        Ok(ActionOutcome {
            summary: format!("Endereço enviado para o navegador predefinido: {url}"),
            verified: false,
        })
    }

    fn scroll(
        direction: Direction,
        amount: u32,
        cancel: &CancellationToken,
    ) -> Result<ActionOutcome, String> {
        let delta: i32 = match direction {
            Direction::Up | Direction::Left => 120,
            Direction::Down | Direction::Right => -120,
        };
        for _ in 0..amount.clamp(1, 30) {
            cancel.check().map_err(|error| error.to_string())?;
            unsafe {
                mouse_event(MOUSEEVENTF_WHEEL, 0, 0, delta, 0);
            }
            thread::sleep(Duration::from_millis(45));
        }
        Ok(ActionOutcome {
            summary: "Deslocamento concluído.".into(),
            verified: false,
        })
    }

    fn move_pointer(direction: Direction, steps: u8) -> Result<ActionOutcome, String> {
        let mut point = POINT { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut point);
        }
        let distance = 24_i32 * i32::from(steps.clamp(1, 20));
        match direction {
            Direction::Up => point.y -= distance,
            Direction::Down => point.y += distance,
            Direction::Left => point.x -= distance,
            Direction::Right => point.x += distance,
        }
        let ok = unsafe { SetCursorPos(point.x, point.y) };
        if ok == 0 {
            return Err("O Windows recusou o movimento do cursor.".into());
        }
        Ok(ActionOutcome {
            summary: "Cursor movido.".into(),
            verified: true,
        })
    }
}

impl WindowsExecutor {
    pub fn supports(action: &Action) -> bool {
        matches!(
            action,
            Action::Stop
                | Action::Shortcut { .. }
                | Action::OpenApp { .. }
                | Action::CloseApp { .. }
                | Action::FocusApp { .. }
                | Action::TypeText { .. }
                | Action::MinimizeWindow { .. }
                | Action::MaximizeWindow { .. }
                | Action::RestoreWindow { .. }
                | Action::InvokeButton { .. }
                | Action::OpenFolder { .. }
                | Action::SetVolume { .. }
                | Action::VolumeUp { .. }
                | Action::VolumeDown { .. }
                | Action::VolumeMute
                | Action::NamedTab { .. }
                | Action::WindowsTheme { .. }
                | Action::BrowserNewTab
                | Action::BrowserCloseTab
                | Action::BrowserNextTab
                | Action::BrowserPreviousTab
                | Action::BrowserGoToTab { .. }
                | Action::BrowserOpenUrl { .. }
                | Action::BrowserSearch { .. }
                | Action::Scroll { .. }
                | Action::ScrollContinuously { .. }
                | Action::MovePointer { .. }
                | Action::Wait { .. }
        )
    }
}

impl ActionExecutor for WindowsExecutor {
    fn execute(
        &self,
        action: &Action,
        context: &ExecutionContext,
        cancel: &CancellationToken,
    ) -> Result<ActionOutcome, String> {
        cancel.check().map_err(|error| error.to_string())?;
        if matches!(
            action,
            Action::BrowserCloseTab | Action::NamedTab { .. } | Action::InvokeButton { .. }
        ) && (context.window.is_none()
            || crate::identity(unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow()
            } as usize)
                != context.window
            || context.foreground_title.is_none()
            || crate::foreground_context()
                != (
                    context.foreground_application.clone(),
                    context.foreground_title.clone(),
                ))
        {
            return Err("A janela mudou. Repete o pedido com o alvo em primeiro plano.".into());
        }
        match action {
            Action::Shortcut { key } => {
                if key.scope() == avc_core::Scope::Browser {
                    self.ensure_browser(false)?;
                }
                crate::shortcuts::run(*key, context)
            }
            Action::InvokeButton { label } => {
                crate::automation::target("button", label, context, cancel)
            }
            Action::SetVolume { level } => crate::volume::set(*level),
            Action::OpenFolder { folder } => {
                let arg = match folder.as_str() {
                    "downloads" => "shell:Downloads",
                    "pictures" => "shell:My Pictures",
                    "documents" => "shell:Personal",
                    "desktop" => "shell:Desktop",
                    "music" => "shell:My Music",
                    "videos" => "shell:My Video",
                    _ => return Err("Pasta desconhecida.".into()),
                };
                Command::new(r"C:\Windows\explorer.exe")
                    .arg(arg)
                    .spawn()
                    .map_err(|e| e.to_string())?;
                Ok(ActionOutcome {
                    summary: "Pasta pedida ao Explorador.".into(),
                    verified: false,
                })
            }
            Action::WindowsTheme { dark } => {
                crate::automation::run(if *dark { "dark" } else { "light" }, cancel)
            }
            Action::NamedTab { site, close } => match (site.as_str(), close) {
                ("chatgpt", false) => {
                    crate::automation::target("chatgpt", "", context, cancel)
                }
                ("x", true) => crate::automation::target("closeX", "", context, cancel),
                _ => crate::automation::target(
                    if *close { "closeNamed" } else { "selectNamed" },
                    site,
                    context,
                    cancel,
                ),
            },
            Action::Stop => {
                cancel.cancel();
                Ok(ActionOutcome {
                    summary: "Cancelamento solicitado.".into(),
                    verified: true,
                })
            }
            Action::OpenApp { app } => Self::launch(app),
            Action::CloseApp { app } => crate::windows::close(app, context),
            Action::FocusApp { app } => crate::windows::focus(app, context),
            Action::MinimizeWindow { app } => {
                crate::windows::state(app.as_deref(), context, SW_MINIMIZE)
            }
            Action::MaximizeWindow { app } => {
                crate::windows::state(app.as_deref(), context, SW_MAXIMIZE)
            }
            Action::RestoreWindow { app } => {
                crate::windows::state(app.as_deref(), context, SW_RESTORE)
            }
            Action::VolumeUp { steps } => {
                for _ in 0..(*steps).clamp(1, 10) {
                    cancel.check().map_err(|e| e.to_string())?;
                    Self::key(VK_VOLUME_UP);
                }
                Ok(ActionOutcome {
                    summary: "Volume do sistema aumentado.".into(),
                    verified: false,
                })
            }
            Action::VolumeDown { steps } => {
                for _ in 0..(*steps).clamp(1, 10) {
                    cancel.check().map_err(|e| e.to_string())?;
                    Self::key(VK_VOLUME_DOWN);
                }
                Ok(ActionOutcome {
                    summary: "Volume do sistema reduzido.".into(),
                    verified: false,
                })
            }
            Action::VolumeMute => {
                Self::key(VK_VOLUME_MUTE);
                Ok(ActionOutcome {
                    summary: "Estado de silêncio do sistema alternado.".into(),
                    verified: false,
                })
            }
            Action::BrowserNewTab => {
                self.browser_shortcut(&[VK_CONTROL], b'T' as u16, "nova aba", true, cancel)
            }
            Action::BrowserCloseTab => {
                crate::automation::target("current", "", context, cancel)
            }
            Action::BrowserNextTab => {
                self.browser_shortcut(&[VK_CONTROL], VK_TAB, "separador seguinte", false, cancel)
            }
            Action::BrowserPreviousTab => self.browser_shortcut(
                &[VK_CONTROL, VK_SHIFT],
                VK_TAB,
                "separador anterior",
                false,
                cancel,
            ),
            Action::BrowserGoToTab { index } => {
                if !(1..=9).contains(index) {
                    return Err("O número do separador tem de estar entre 1 e 9.".into());
                }
                self.browser_shortcut(
                    &[VK_CONTROL],
                    b'0' as u16 + u16::from(*index),
                    "selecionar separador",
                    false,
                    cancel,
                )
            }
            Action::BrowserOpenUrl { url } => Self::open_url(url),
            Action::BrowserSearch { query, engine } => {
                let base = match engine.to_lowercase().as_str() {
                    "google" => "https://www.google.com/search?q=",
                    "bing" => "https://www.bing.com/search?q=",
                    "youtube" => "https://www.youtube.com/results?search_query=",
                    "reddit" => "https://www.reddit.com/search/?q=",
                    _ => return Err("O motor de pesquisa não é suportado.".into()),
                };
                Self::open_url(&format!("{base}{}", urlencoding::encode(query)))
            }
            Action::Scroll { direction, amount } => Self::scroll(*direction, *amount, cancel),
            Action::ScrollContinuously { direction } => {
                let delta: i32 = match direction {
                    Direction::Up | Direction::Left => 120,
                    Direction::Down | Direction::Right => -120,
                };
                loop {
                    cancel.check().map_err(|error| error.to_string())?;
                    unsafe {
                        mouse_event(MOUSEEVENTF_WHEEL, 0, 0, delta, 0);
                    }
                    thread::sleep(Duration::from_millis(90));
                }
            }
            Action::MovePointer { direction, steps } => Self::move_pointer(*direction, *steps),
            Action::Wait { milliseconds } => {
                let duration = Duration::from_millis((*milliseconds).min(30_000));
                let start = std::time::Instant::now();
                while start.elapsed() < duration {
                    cancel.check().map_err(|error| error.to_string())?;
                    thread::sleep(Duration::from_millis(25));
                }
                Ok(ActionOutcome {
                    summary: "Espera concluída.".into(),
                    verified: true,
                })
            }
            Action::TypeText { text } => crate::shortcuts::type_text(text, context),
            Action::AskUser { question } => Err(format!(
                "É necessária uma resposta do utilizador: {question}"
            )),
            Action::DeleteFile { .. }
            | Action::SendMessage { .. }
            | Action::Shutdown
            | Action::Restart => {
                Err("Esta ação de alto impacto ainda não está implementada nesta versão.".into())
            }
        }
    }
}

#[test]
fn active_wait_can_be_interrupted() {
    let token = CancellationToken::new();
    let stop = token.clone();
    let job = thread::spawn(move || {
        WindowsExecutor::default().execute(
            &Action::Wait { milliseconds: 5000 },
            &Default::default(),
            &token,
        )
    });
    thread::sleep(Duration::from_millis(70));
    stop.cancel();
    let start = std::time::Instant::now();
    assert!(job.join().unwrap().is_err());
    assert!(start.elapsed() < Duration::from_secs(1));
}
