use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    Low,
    Moderate,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    Stop,
    Shortcut {
        key: crate::Shortcut,
    },
    NamedTab {
        site: String,
        close: bool,
    },
    WindowsTheme {
        dark: bool,
    },
    OpenApp {
        app: String,
    },
    FocusApp {
        app: String,
    },
    MinimizeWindow {
        app: Option<String>,
    },
    MaximizeWindow {
        app: Option<String>,
    },
    RestoreWindow {
        app: Option<String>,
    },
    CloseApp {
        app: String,
    },
    SetVolume {
        level: u8,
    },
    InvokeButton {
        label: String,
    },
    OpenFolder {
        folder: String,
    },
    VolumeUp {
        steps: u8,
    },
    VolumeDown {
        steps: u8,
    },
    VolumeMute,
    BrowserNewTab,
    BrowserCloseTab,
    BrowserNextTab,
    BrowserPreviousTab,
    BrowserGoToTab {
        index: u8,
    },
    BrowserOpenUrl {
        url: String,
    },
    BrowserSearch {
        query: String,
        engine: String,
    },
    Scroll {
        direction: Direction,
        amount: u32,
    },
    ScrollContinuously {
        direction: Direction,
    },
    MovePointer {
        direction: Direction,
        steps: u8,
    },
    TypeText {
        text: String,
    },
    Wait {
        milliseconds: u64,
    },
    AskUser {
        question: String,
    },
    DeleteFile {
        path: String,
    },
    SendMessage {
        service: String,
        recipient: String,
        body: String,
    },
    Shutdown,
    Restart,
}

impl Action {
    pub fn risk(&self) -> Risk {
        match self {
            Self::Shortcut { key } if key.scope() == crate::Scope::Sensitive => Risk::High,
            Self::Shortcut { .. }
            | Self::Stop
            | Self::FocusApp { .. }
            | Self::MinimizeWindow { .. }
            | Self::MaximizeWindow { .. }
            | Self::RestoreWindow { .. }
            | Self::SetVolume { .. }
            | Self::OpenFolder { .. }
            | Self::VolumeUp { .. }
            | Self::VolumeDown { .. }
            | Self::VolumeMute
            | Self::BrowserNewTab
            | Self::BrowserNextTab
            | Self::BrowserPreviousTab
            | Self::BrowserGoToTab { .. }
            | Self::Scroll { .. }
            | Self::ScrollContinuously { .. }
            | Self::MovePointer { .. }
            | Self::Wait { .. } => Risk::Low,
            Self::WindowsTheme { .. }
            | Self::NamedTab { close: false, .. }
            | Self::OpenApp { .. }
            | Self::BrowserOpenUrl { .. }
            | Self::BrowserSearch { .. }
            | Self::AskUser { .. } => Risk::Moderate,
            Self::NamedTab { close: true, .. }
            | Self::InvokeButton { .. }
            | Self::CloseApp { .. }
            | Self::BrowserCloseTab
            | Self::TypeText { .. }
            | Self::DeleteFile { .. }
            | Self::SendMessage { .. }
            | Self::Shutdown
            | Self::Restart => Risk::High,
        }
    }

    pub fn requires_confirmation(&self) -> bool {
        self.risk() == Risk::High
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ActionPlan {
    #[serde(default)]
    pub needs_screen: bool,
    #[serde(default)]
    pub actions: Vec<Action>,
    #[serde(default)]
    pub target_application: Option<String>,
    #[serde(default)]
    pub question: Option<String>,
    #[serde(default)]
    pub response: Option<String>,
}

impl ActionPlan {
    pub fn single(action: Action) -> Self {
        Self {
            actions: vec![action],
            ..Self::default()
        }
    }

    pub fn validate_shape(&self, max_actions: usize) -> Result<(), &'static str> {
        if self.needs_screen {
            return if self.actions.is_empty() && self.question.is_none() && self.response.is_none()
            {
                Ok(())
            } else {
                Err("O pedido de imagem deve ser isolado.")
            };
        }
        if self.question.is_some() && !self.actions.is_empty() {
            return Err("Uma pergunta não pode incluir ações.");
        }
        if self.actions.len() > 1 && self.actions.iter().any(Action::requires_confirmation) {
            return Err("Confirma cada ação sensível separadamente.");
        }
        if self.actions.len() > max_actions {
            return Err("The plan exceeds the configured action limit.");
        }
        if self
            .actions
            .iter()
            .any(|action| matches!(action, Action::Stop))
            && self.actions.len() != 1
        {
            return Err("A stop action must be the only action in a plan.");
        }
        if self.actions.is_empty() && self.question.is_none() && self.response.is_none() {
            return Err("The plan contains no action or response.");
        }
        for action in &self.actions {
            match action {
                Action::SetVolume { level } if *level > 100 => {
                    return Err("O volume deve estar entre 0 e 100.");
                }
                Action::InvokeButton { label } | Action::NamedTab { site: label, .. }
                    if label.trim().is_empty()
                        || label.len() > 160
                        || label.chars().any(char::is_control) =>
                {
                    return Err("Nome de controlo inválido.");
                }
                Action::BrowserGoToTab { index } if !(1..=9).contains(index) => {
                    return Err("Browser tab index must be between 1 and 9.");
                }
                Action::BrowserOpenUrl { url }
                    if !(url.starts_with("https://") || url.starts_with("http://")) =>
                {
                    return Err("Only explicit HTTP or HTTPS URLs are accepted.");
                }
                Action::BrowserSearch { query, .. } if query.trim().is_empty() => {
                    return Err("Search query cannot be empty.");
                }
                Action::TypeText { text }
                    if text.trim().is_empty()
                        || text.len() > 4000
                        || text.chars().any(char::is_control) =>
                {
                    return Err(
                        "O ditado requer uma linha de texto sem teclas de controlo (até 4000 bytes).",
                    );
                }
                Action::DeleteFile { path } if path.trim().is_empty() => {
                    return Err("A file path is required.");
                }
                Action::SendMessage {
                    recipient, body, ..
                } if recipient.trim().is_empty() || body.trim().is_empty() => {
                    return Err("A recipient and message body are required.");
                }
                _ => {}
            }
        }
        Ok(())
    }
}
