use crate::{
    runtime::{RuntimeHandle, UiEvent, UserCommand, start},
    theme,
};
use eframe::egui::{self, Align, Color32, Frame, Layout, RichText, Stroke};
use std::{collections::VecDeque, time::Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Overview,
    Activity,
    Settings,
}

pub struct AdvancedVoiceControlApp {
    runtime: RuntimeHandle,
    section: Section,
    input: String,
    status: String,
    recording: bool,
    model_ready: bool,
    transcript: String,
    response: String,
    confirmation: Option<String>,
    question: Option<String>,
    logs: VecDeque<String>,
    downloading: bool,
    download_downloaded: u64,
    download_total: Option<u64>,
}

impl AdvancedVoiceControlApp {
    pub fn new() -> Self {
        Self {
            runtime: start(),
            section: Section::Overview,
            input: String::new(),
            status: "Starting local engine…".into(),
            recording: false,
            model_ready: false,
            transcript: String::new(),
            response: String::new(),
            confirmation: None,
            question: None,
            logs: VecDeque::new(),
            downloading: false,
            download_downloaded: 0,
            download_total: None,
        }
    }

    fn send_text(&mut self, text: String) {
        let text = text.trim().to_owned();
        if !text.is_empty() {
            let _ = self.runtime.commands.send(UserCommand::Text(text));
        }
    }

    fn poll_events(&mut self) {
        while let Ok(event) = self.runtime.events.try_recv() {
            match event {
                UiEvent::Status(value) => self.status = value,
                UiEvent::Recording(value) => self.recording = value,
                UiEvent::Transcript(value) => {
                    self.transcript = value;
                    self.question = None;
                }
                UiEvent::Activity(value) => {
                    self.logs.push_back(value);
                    while self.logs.len() > 80 {
                        self.logs.pop_front();
                    }
                }
                UiEvent::Response(value) => self.response = value,
                UiEvent::ConfirmationRequired(value) => self.confirmation = Some(value),
                UiEvent::Question(value) => self.question = Some(value),
                UiEvent::ModelReady(value) => self.model_ready = value,
                UiEvent::ModelDownloadProgress {
                    downloaded_bytes,
                    total_bytes,
                } => {
                    self.downloading = true;
                    self.download_downloaded = downloaded_bytes;
                    self.download_total = total_bytes;
                }
                UiEvent::ModelDownloadFinished => {
                    self.downloading = false;
                    self.download_downloaded = 0;
                    self.download_total = None;
                }
                UiEvent::ClearPending => {
                    self.confirmation = None;
                    self.question = None;
                }
                UiEvent::Error(value) => {
                    self.logs.push_back(format!("ERROR · {value}"));
                    self.response = value;
                    while self.logs.len() > 80 {
                        self.logs.pop_front();
                    }
                }
            }
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        Frame::new()
            .fill(theme::SURFACE)
            .inner_margin(egui::Margin::same(18))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 14.0, theme::BLUE);
                    let center = rect.center();
                    ui.painter().line_segment(
                        [
                            center + egui::vec2(-13.0, 1.0),
                            center + egui::vec2(-8.0, -7.0),
                        ],
                        Stroke::new(2.5, Color32::WHITE),
                    );
                    ui.painter().line_segment(
                        [
                            center + egui::vec2(-8.0, -7.0),
                            center + egui::vec2(-2.0, 8.0),
                        ],
                        Stroke::new(2.5, Color32::WHITE),
                    );
                    ui.painter().line_segment(
                        [
                            center + egui::vec2(-2.0, 8.0),
                            center + egui::vec2(4.0, -11.0),
                        ],
                        Stroke::new(2.5, Color32::WHITE),
                    );
                    ui.painter().line_segment(
                        [
                            center + egui::vec2(4.0, -11.0),
                            center + egui::vec2(10.0, 1.0),
                        ],
                        Stroke::new(2.5, Color32::WHITE),
                    );
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("ADVANCED")
                                .size(14.0)
                                .strong()
                                .color(theme::TEXT),
                        );
                        ui.label(
                            RichText::new("VOICE CONTROL")
                                .size(9.0)
                                .strong()
                                .color(theme::MUTED),
                        );
                    });
                });
                ui.add_space(34.0);
                ui.label(
                    RichText::new("WORKSPACE")
                        .size(9.0)
                        .strong()
                        .color(theme::MUTED),
                );
                ui.add_space(10.0);
                self.nav_item(ui, "◈", "Overview", Section::Overview);
                self.nav_item(ui, "◷", "Activity", Section::Activity);
                self.nav_item(ui, "⚙", "Settings", Section::Settings);
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    Frame::new()
                        .fill(theme::SURFACE_SOFT)
                        .corner_radius(14)
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.painter().circle_filled(
                                    ui.cursor().min + egui::vec2(4.0, 8.0),
                                    4.0,
                                    theme::GREEN,
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new("LOCAL-FIRST MODE")
                                        .size(9.0)
                                        .strong()
                                        .color(theme::GREEN),
                                );
                            });
                            ui.add_space(5.0);
                            ui.label(
                                RichText::new("No telemetry. No always-on microphone.")
                                    .size(10.0)
                                    .color(theme::MUTED),
                            );
                        });
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("v0.1.0 · Rust")
                            .size(10.0)
                            .color(theme::MUTED),
                    );
                });
            });
    }

    fn nav_item(&mut self, ui: &mut egui::Ui, glyph: &str, label: &str, section: Section) {
        let selected = self.section == section;
        let fill = if selected {
            theme::BLUE_SOFT
        } else {
            Color32::TRANSPARENT
        };
        let response = Frame::new()
            .fill(fill)
            .corner_radius(11)
            .inner_margin(egui::Margin::symmetric(11, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(glyph).size(16.0).color(if selected {
                        theme::BLUE
                    } else {
                        theme::MUTED
                    }));
                    ui.label(RichText::new(label).size(12.0).strong().color(if selected {
                        theme::BLUE
                    } else {
                        theme::MUTED
                    }));
                });
            })
            .response
            .interact(egui::Sense::click());
        if response.clicked() {
            self.section = section;
        }
        ui.add_space(4.0);
    }

    fn header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(match self.section {
                        Section::Overview => "Your voice, in control.",
                        Section::Activity => "Activity",
                        Section::Settings => "Preferences",
                    })
                    .size(25.0)
                    .strong()
                    .color(theme::TEXT),
                );
                ui.label(
                    RichText::new("A calmer, more capable way to use your computer.")
                        .size(11.0)
                        .color(theme::MUTED),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                self.status_pill(
                    ui,
                    if self.recording {
                        "LISTENING"
                    } else {
                        "MICROPHONE OFF"
                    },
                    if self.recording {
                        theme::RED
                    } else {
                        theme::MUTED
                    },
                );
                ui.add_space(8.0);
                self.status_pill(
                    ui,
                    if self.model_ready {
                        "WHISPER READY"
                    } else {
                        "MODEL MISSING"
                    },
                    if self.model_ready {
                        theme::GREEN
                    } else {
                        theme::AMBER
                    },
                );
            });
        });
        ui.add_space(22.0);
    }

    fn status_pill(&self, ui: &mut egui::Ui, text: &str, color: Color32) {
        Frame::new()
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(20)
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.painter()
                        .circle_filled(ui.cursor().min + egui::vec2(4.0, 8.0), 3.0, color);
                    ui.add_space(8.0);
                    ui.label(RichText::new(text).size(8.5).strong().color(color));
                });
            });
    }

    fn overview(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal_top(|ui| {
            let hero_width = ui.available_width() * 0.62;
            ui.allocate_ui_with_layout(egui::vec2(hero_width, 224.0), Layout::top_down(Align::Min), |ui| {
                Frame::new().fill(theme::BLUE_SOFT).stroke(Stroke::new(1.0, Color32::from_rgb(218, 230, 251)))
                    .corner_radius(22).inner_margin(22).show(ui, |ui| {
                        ui.label(RichText::new("VOICE ASSISTANT  ·  LOCAL FIRST").size(9.0).strong().color(theme::BLUE));
                        ui.add_space(13.0);
                        ui.label(RichText::new("Ready when you are.").size(24.0).strong().color(theme::TEXT));
                        ui.label(RichText::new("Hold Right Ctrl, say what you need, then release. Your everyday commands are handled locally first.").size(11.5).color(theme::MUTED));
                        ui.add_space(17.0);
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(54.0, 54.0), egui::Sense::hover());
                            let color = if self.recording { theme::RED } else { theme::BLUE };
                            ui.painter().circle_filled(rect.center(), 26.0, color);
                            ui.painter().circle_stroke(rect.center(), 31.0, Stroke::new(1.0, color.gamma_multiply(0.35)));
                            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "●", egui::FontId::proportional(22.0), Color32::WHITE);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(if self.recording { "Listening now" } else { "Push to talk" }).size(12.0).strong().color(theme::TEXT));
                                ui.label(RichText::new("Right Ctrl  ·  Hold to speak").size(10.0).color(theme::MUTED));
                            });
                        });
                    });
            });
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 224.0), Layout::top_down(Align::Min), |ui| {
                Frame::new().fill(theme::SURFACE).stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(22).inner_margin(19).show(ui, |ui| {
                        ui.label(RichText::new("SYSTEM STATUS").size(9.0).strong().color(theme::MUTED));
                        ui.add_space(13.0);
                        self.metric(ui, "Speech engine", if self.model_ready { "Whisper ready" } else { "Not installed" }, if self.model_ready { theme::GREEN } else { theme::AMBER });
                        self.metric(ui, "AI provider", "Optional", theme::BLUE);
                        self.metric(ui, "Microphone", if self.recording { "Active" } else { "Off" }, if self.recording { theme::RED } else { theme::GREEN });
                        self.metric(ui, "Telemetry", "Disabled", theme::GREEN);
                        ui.add_space(2.0);
                        ui.label(RichText::new(&self.status).size(9.5).color(theme::MUTED));
                    });
            });
        });

        ui.add_space(19.0);
        ui.label(
            RichText::new("QUICK ACTIONS")
                .size(9.0)
                .strong()
                .color(theme::MUTED),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (label, command) in [
                ("Open Discord", "abre o Discord"),
                ("Open Brave", "abre o Brave"),
                ("Volume up", "aumenta o volume"),
                ("New tab", "nova aba"),
            ] {
                if ui
                    .add(
                        egui::Button::new(RichText::new(label).size(10.5).strong())
                            .fill(theme::SURFACE)
                            .stroke(Stroke::new(1.0, theme::BORDER))
                            .corner_radius(11),
                    )
                    .clicked()
                {
                    self.send_text(command.into());
                }
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("Stop").size(10.5).strong().color(theme::RED))
                        .fill(theme::SURFACE)
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .corner_radius(11),
                )
                .clicked()
            {
                let _ = self.runtime.commands.send(UserCommand::Stop);
            }
        });

        ui.add_space(17.0);
        self.command_composer(ui);
        if !self.transcript.is_empty() || !self.response.is_empty() {
            ui.add_space(10.0);
            Frame::new()
                .fill(theme::SURFACE)
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(14)
                .inner_margin(12)
                .show(ui, |ui| {
                    if !self.transcript.is_empty() {
                        ui.label(
                            RichText::new("LAST REQUEST")
                                .size(8.5)
                                .strong()
                                .color(theme::MUTED),
                        );
                        ui.label(
                            RichText::new(&self.transcript)
                                .size(11.0)
                                .color(theme::TEXT),
                        );
                    }
                    if !self.response.is_empty() {
                        ui.add_space(5.0);
                        ui.label(
                            RichText::new("RESULT")
                                .size(8.5)
                                .strong()
                                .color(theme::MUTED),
                        );
                        ui.label(RichText::new(&self.response).size(11.0).color(theme::TEXT));
                    }
                });
        }

        if let Some(message) = self.confirmation.clone() {
            ui.add_space(12.0);
            Frame::new()
                .fill(Color32::from_rgb(255, 248, 231))
                .stroke(Stroke::new(1.0, Color32::from_rgb(240, 218, 169)))
                .corner_radius(16)
                .inner_margin(14)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Confirmation required")
                                .size(12.0)
                                .strong()
                                .color(theme::AMBER),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Dismiss").clicked() {
                                let _ = self.runtime.commands.send(UserCommand::Dismiss);
                                self.confirmation = None;
                            }
                            if ui
                                .button(RichText::new("Confirm action").strong())
                                .clicked()
                            {
                                let _ = self.runtime.commands.send(UserCommand::Confirm);
                                self.confirmation = None;
                            }
                        });
                    });
                    ui.label(RichText::new(message).size(10.5).color(theme::TEXT));
                });
        }

        if let Some(question) = self.question.clone() {
            ui.add_space(10.0);
            Frame::new()
                .fill(theme::BLUE_SOFT)
                .corner_radius(14)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("JUNY NEEDS A LITTLE CONTEXT")
                            .size(9.0)
                            .strong()
                            .color(theme::BLUE),
                    );
                    ui.label(RichText::new(question).size(11.0).color(theme::TEXT));
                    if ui.button("Dismiss").clicked() {
                        self.question = None;
                    }
                });
        }

        ui.add_space(17.0);
        self.recent_activity(ui);
        let _ = ctx;
    }

    fn metric(&self, ui: &mut egui::Ui, label: &str, value: &str, color: Color32) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(10.0).color(theme::MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(value).size(10.0).strong().color(color));
            });
        });
        ui.add_space(9.0);
    }

    fn command_composer(&mut self, ui: &mut egui::Ui) {
        Frame::new()
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(15)
            .inner_margin(9)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("⌘").size(18.0).color(theme::BLUE));
                    let response = ui.add_sized(
                        [ui.available_width() - 94.0, 38.0],
                        egui::TextEdit::singleline(&mut self.input).hint_text("Type a command…"),
                    );
                    if response.lost_focus()
                        && ui.input(|input| input.key_pressed(egui::Key::Enter))
                    {
                        let text = std::mem::take(&mut self.input);
                        self.send_text(text);
                    }
                    if ui
                        .add_sized(
                            [82.0, 38.0],
                            egui::Button::new("Send  ↗")
                                .fill(theme::BLUE)
                                .corner_radius(10),
                        )
                        .clicked()
                    {
                        let text = std::mem::take(&mut self.input);
                        self.send_text(text);
                    }
                });
            });
    }

    fn recent_activity(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("RECENT ACTIVITY")
                    .size(9.0)
                    .strong()
                    .color(theme::MUTED),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} events", self.logs.len()))
                        .size(9.0)
                        .color(theme::MUTED),
                );
            });
        });
        ui.add_space(7.0);
        Frame::new()
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(15)
            .inner_margin(12)
            .show(ui, |ui| {
                if self.logs.is_empty() {
                    ui.label(
                        RichText::new("Your recent commands and actions will appear here.")
                            .size(10.5)
                            .color(theme::MUTED),
                    );
                } else {
                    for entry in self.logs.iter().rev().take(5) {
                        ui.horizontal(|ui| {
                            ui.painter().circle_filled(
                                ui.cursor().min + egui::vec2(4.0, 8.0),
                                3.0,
                                theme::BLUE,
                            );
                            ui.add_space(7.0);
                            ui.label(RichText::new(entry).size(10.5).color(theme::TEXT));
                        });
                    }
                }
            });
    }

    fn activity_page(&self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Execution history").size(17.0).strong());
        ui.add_space(12.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for entry in self.logs.iter().rev() {
                    Frame::new()
                        .fill(theme::SURFACE)
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .corner_radius(12)
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.label(RichText::new(entry).size(11.0).color(theme::TEXT));
                        });
                    ui.add_space(6.0);
                }
            });
    }

    fn settings_page(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Preferences").size(17.0).strong());
        ui.add_space(12.0);
        Frame::new()
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(16)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.label(
                    RichText::new("VOICE INPUT")
                        .size(9.0)
                        .strong()
                        .color(theme::MUTED),
                );
                ui.add_space(8.0);
                self.setting_row(ui, "Push-to-talk key", "Right Ctrl only");
                self.setting_row(
                    ui,
                    "Microphone lifecycle",
                    "Open while pressed · close on release",
                );
                self.setting_row(ui, "Speech recognition", "Local Whisper.cpp");
                self.setting_row(
                    ui,
                    "Model status",
                    if self.model_ready {
                        "Ready"
                    } else {
                        "Missing — download ggml-small.bin or add it to the models folder"
                    },
                );
                if !self.model_ready {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "Source: ggml-small.bin from ggerganov/whisper.cpp on Hugging Face (MIT licence). 465 MiB. The download is verified against the upstream size and SHA-256 checksum before it is installed, and an existing model is kept if the download fails.",
                        )
                        .size(9.5)
                        .color(theme::MUTED),
                    );
                    ui.add_space(8.0);
                    if self.downloading {
                        let fraction = match self.download_total {
                            Some(total) if total > 0 => {
                                (self.download_downloaded as f32 / total as f32).clamp(0.0, 1.0)
                            }
                            _ => 0.0,
                        };
                        ui.add(egui::ProgressBar::new(fraction));
                        ui.add_space(6.0);
                        let detail = match self.download_total {
                            Some(total) if total > 0 => {
                                format!(
                                    "Downloading model… {:.1} MiB of {:.1} MiB ({:.0}%)",
                                    self.download_downloaded as f64 / 1_048_576.0,
                                    total as f64 / 1_048_576.0,
                                    fraction * 100.0,
                                )
                            }
                            _ => format!(
                                "Downloading model… {:.1} MiB",
                                self.download_downloaded as f64 / 1_048_576.0,
                            ),
                        };
                        ui.label(RichText::new(detail).size(10.0).color(theme::TEXT));
                        ui.add_space(8.0);
                        if ui.button("Cancel download").clicked() {
                            let _ = self
                                .runtime
                                .commands
                                .send(UserCommand::CancelDownload);
                        }
                    } else if ui.button("Download Whisper model").clicked() {
                        self.downloading = true;
                        self.download_downloaded = 0;
                        self.download_total = None;
                        let _ = self.runtime.commands.send(UserCommand::DownloadModel);
                    }
                    if self.downloading {
                        ui.label(
                            RichText::new(
                                "Cancelling removes the partial download and keeps any existing model.",
                            )
                            .size(9.5)
                            .color(theme::MUTED),
                        );
                    } else {
                        ui.label(
                            RichText::new(
                                "Restart AVC after the download finishes to enable voice input.",
                            )
                            .size(9.5)
                            .color(theme::MUTED),
                        );
                    }
                }
            });
        ui.add_space(10.0);
        Frame::new()
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(16)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.label(
                    RichText::new("PRIVACY & INTELLIGENCE")
                        .size(9.0)
                        .strong()
                        .color(theme::MUTED),
                );
                ui.add_space(8.0);
                self.setting_row(ui, "AI provider", "Optional · OpenAI-compatible");
                self.setting_row(ui, "External search tools", "Disabled");
                self.setting_row(ui, "Telemetry", "Disabled");
                self.setting_row(ui, "Audio retention", "Disabled");
                self.setting_row(ui, "Remote control", "Disabled by default");
            });
        ui.add_space(10.0);
        ui.label(
            RichText::new(
                "Settings file: %LOCALAPPDATA%\\AdvancedVoiceControl\\config\\settings.toml",
            )
            .size(9.5)
            .color(theme::MUTED),
        );
    }

    fn setting_row(&self, ui: &mut egui::Ui, label: &str, value: &str) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(10.5).color(theme::MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(value).size(10.5).strong().color(theme::TEXT));
            });
        });
        ui.add_space(8.0);
    }
}

impl eframe::App for AdvancedVoiceControlApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_events();
        let ctx = ui.ctx().clone();
        egui::Panel::left("avc_sidebar")
            .default_size(232.0)
            .resizable(false)
            .show(ui, |sidebar_ui| self.sidebar(sidebar_ui));
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme::BACKGROUND)
                    .inner_margin(egui::Margin::same(26)),
            )
            .show(ui, |content_ui| {
                self.header(content_ui);
                match self.section {
                    Section::Overview => self.overview(content_ui, &ctx),
                    Section::Activity => self.activity_page(content_ui),
                    Section::Settings => self.settings_page(content_ui),
                }
            });
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}
