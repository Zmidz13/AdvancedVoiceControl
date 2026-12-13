use avc_core::{
    Action, ActionExecutor, ActionOutcome, CancellationToken, Direction, ExecutionContext,
};
use std::{env, fs, path::PathBuf, process::Command, thread, time::Duration};
use windows_sys::Win32::{
    Foundation::POINT,
    UI::Input::KeyboardAndMouse::{
        KEYEVENTF_KEYUP, MOUSEEVENTF_WHEEL, VK_CONTROL, VK_F4, VK_MENU, VK_SHIFT, VK_TAB,
        VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP, keybd_event, mouse_event,
    },
    UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos},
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
            "calculator" => candidates.push(PathBuf::from("calc.exe")),
            "notepad" => candidates.push(PathBuf::from("notepad.exe")),
            "explorer" => candidates.push(PathBuf::from("explorer.exe")),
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
                return Err(format!(
                    "Application is not in the AVC launch allowlist: {app}"
                ));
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
            .ok_or_else(|| format!("Could not find an installed executable for {app}."))?;
        Command::new(&executable).spawn().map_err(|error| {
            format!(
                "Could not launch {app} at {}: {error}",
                executable.display()
            )
        })?;
        Ok(ActionOutcome {
            summary: format!("Launch request sent to {app}."),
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
                "A browser window must be focused for this tab action; nothing was changed.".into(),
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
            Err("Could not verify that a browser window received focus; no browser shortcut was sent.".into())
        }
    }

    fn browser_shortcut(
        &self,
        modifiers: &[u16],
        key: u16,
        label: &str,
        open_if_missing: bool,
    ) -> Result<ActionOutcome, String> {
        self.ensure_browser(open_if_missing)?;
        Self::combo(modifiers, key);
        Ok(ActionOutcome {
            summary: format!("Browser shortcut sent: {label}."),
            verified: false,
        })
    }

    fn open_url(url: &str) -> Result<ActionOutcome, String> {
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return Err("Only HTTP and HTTPS URLs are accepted.".into());
        }
        Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .map_err(|error| format!("Could not open URL: {error}"))?;
        Ok(ActionOutcome {
            summary: format!("Handed URL to the default browser: {url}"),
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
            summary: "Scroll action completed.".into(),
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
            return Err("Windows rejected the cursor movement.".into());
        }
        Ok(ActionOutcome {
            summary: "Pointer moved.".into(),
            verified: true,
        })
    }

    fn close_foreground(app: &str) -> Result<ActionOutcome, String> {
        let title = crate::foreground_title().unwrap_or_default().to_lowercase();
        let process = crate::foreground_process_name()
            .unwrap_or_default()
            .to_lowercase();
        let needle = app.to_lowercase();
        let matches = title.contains(&needle)
            || match needle.as_str() {
                "word" => process == "winword.exe",
                "excel" => process == "excel.exe",
                "powerpoint" => process == "powerpnt.exe",
                "edge" => process == "msedge.exe",
                "vscode" => process == "code.exe",
                other => process.starts_with(other),
            };
        if !matches {
            return Err(format!(
                "The foreground window does not appear to be {app}; nothing was closed."
            ));
        }
        Self::combo(&[VK_MENU], VK_F4);
        Ok(ActionOutcome {
            summary: format!("Close shortcut sent to the foreground {app} window."),
            verified: false,
        })
    }
}

impl WindowsExecutor {
    pub fn supports(action: &Action) -> bool {
        matches!(
            action,
            Action::Stop
                | Action::OpenApp { .. }
                | Action::CloseApp { .. }
                | Action::VolumeUp { .. }
                | Action::VolumeDown { .. }
                | Action::VolumeMute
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
        _context: &ExecutionContext,
        cancel: &CancellationToken,
    ) -> Result<ActionOutcome, String> {
        cancel.check().map_err(|error| error.to_string())?;
        match action {
            Action::Stop => { cancel.cancel(); Ok(ActionOutcome { summary: "Cancellation requested.".into(), verified: true }) }
            Action::OpenApp { app } => Self::launch(app),
            Action::CloseApp { app } => Self::close_foreground(app),
            Action::VolumeUp { steps } => {
                for _ in 0..(*steps).clamp(1, 10) { Self::key(VK_VOLUME_UP); }
                Ok(ActionOutcome { summary: "System volume increased.".into(), verified: false })
            }
            Action::VolumeDown { steps } => {
                for _ in 0..(*steps).clamp(1, 10) { Self::key(VK_VOLUME_DOWN); }
                Ok(ActionOutcome { summary: "System volume decreased.".into(), verified: false })
            }
            Action::VolumeMute => {
                Self::key(VK_VOLUME_MUTE);
                Ok(ActionOutcome { summary: "System mute toggled.".into(), verified: false })
            }
            Action::BrowserNewTab => self.browser_shortcut(&[VK_CONTROL], b'T' as u16, "new tab", true),
            Action::BrowserCloseTab => self.browser_shortcut(&[VK_CONTROL], b'W' as u16, "close tab", false),
            Action::BrowserNextTab => self.browser_shortcut(&[VK_CONTROL], VK_TAB, "next tab", false),
            Action::BrowserPreviousTab => self.browser_shortcut(&[VK_CONTROL, VK_SHIFT], VK_TAB, "previous tab", false),
            Action::BrowserGoToTab { index } => {
                if !(1..=9).contains(index) { return Err("Tab index must be between 1 and 9.".into()); }
                self.browser_shortcut(&[VK_CONTROL], b'0' as u16 + u16::from(*index), "select tab", false)
            }
            Action::BrowserOpenUrl { url } => Self::open_url(url),
            Action::BrowserSearch { query, engine } => {
                let base = match engine.to_lowercase().as_str() {
                    "google" => "https://www.google.com/search?q=",
                    "bing" => "https://www.bing.com/search?q=",
                    "youtube" => "https://www.youtube.com/results?search_query=",
                    "reddit" => "https://www.reddit.com/search/?q=",
                    _ => return Err("Search engine is not supported.".into()),
                };
                Self::open_url(&format!("{base}{}", urlencoding::encode(query)))
            }
            Action::Scroll { direction, amount } => Self::scroll(*direction, *amount, cancel),
            Action::ScrollContinuously { direction } => {
                let delta: i32 = match direction { Direction::Up | Direction::Left => 120, Direction::Down | Direction::Right => -120 };
                loop {
                    cancel.check().map_err(|error| error.to_string())?;
                    unsafe { mouse_event(MOUSEEVENTF_WHEEL, 0, 0, delta, 0); }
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
                Ok(ActionOutcome { summary: "Wait completed.".into(), verified: true })
            }
            Action::TypeText { .. } => Err("Text entry is not enabled until the Unicode input and focus-safety layer is complete.".into()),
            Action::AskUser { question } => Err(format!("User input is required: {question}")),
            Action::DeleteFile { .. } | Action::SendMessage { .. } | Action::Shutdown | Action::Restart =>
                Err("This high-impact action is not implemented in the current release.".into()),
        }
    }
}
