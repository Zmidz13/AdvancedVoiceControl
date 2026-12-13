use crate::{
    runtime::{RuntimeHandle, UiEvent, UserCommand, start},
    settings::AppSettings,
    theme,
};
use eframe::egui::{self, Align, Color32, Frame, Layout, RichText, Stroke};
use std::{collections::VecDeque, path::PathBuf, time::Duration};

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
    settings: AppSettings,
    settings_path: PathBuf,
    input_devices: Vec<String>,
    settings_dirty: bool,
    settings_notice: Option<String>,
}

impl AdvancedVoiceControlApp {
    pub fn new() -> Self {
        let local_data = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let settings_path = local_data
            .join("AdvancedVoiceControl")
            .join("config")
            .join("settings.toml");
        let settings = AppSettings::load(&settings_path);
        let input_devices = avc_speech::list_input_devices().unwrap_or_default();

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
            settings,
            settings_path,
            input_devices,
            settings_dirty: false,
            settings_notice: None,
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
                            RichText::new("CONTROLO POR VOZ")
                                .size(9.0)
                                .strong()
                                .color(theme::MUTED),
                        );
                    });
                });
                ui.add_space(34.0);
                ui.label(
                    RichText::new("ÁREA DE TRABALHO")
                        .size(9.0)
                        .strong()
                        .color(theme::MUTED),
                );
                ui.add_space(10.0);
                self.nav_item(ui, "01", "Visão geral", Section::Overview);
                self.nav_item(ui, "02", "Atividade", Section::Activity);
                self.nav_item(ui, "03", "Definições", Section::Settings);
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
                                    RichText::new("FUNCIONAMENTO LOCAL")
                                        .size(9.0)
                                        .strong()
                                        .color(theme::GREEN),
                                );
                            });
                            ui.add_space(5.0);
                            ui.label(
                                RichText::new("Sem telemetria. O microfone não está sempre ativo.")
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
                        Section::Overview => "A tua voz, sob controlo.",
                        Section::Activity => "Atividade",
                        Section::Settings => "Definições",
                    })
                    .size(25.0)
                    .strong()
                    .color(theme::TEXT),
                );
                ui.label(
                    RichText::new("Uma forma simples e capaz de controlar o teu computador.")
                        .size(11.0)
                        .color(theme::MUTED),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                self.status_pill(
                    ui,
                    if self.recording {
                        "A OUVIR"
                    } else {
                        "MICROFONE DESLIGADO"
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
                        "WHISPER PRONTO"
                    } else {
                        "MODELO EM FALTA"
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
                        ui.label(RichText::new("ASSISTENTE DE VOZ  ·  LOCAL PRIMEIRO").size(9.0).strong().color(theme::BLUE));
                        ui.add_space(13.0);
                        ui.label(RichText::new("Pronto quando precisares.").size(24.0).strong().color(theme::TEXT));
                        ui.label(RichText::new("Mantém Ctrl direito premido, diz o que precisas e larga a tecla. Os comandos habituais são processados localmente.").size(11.5).color(theme::MUTED));
                        ui.add_space(17.0);
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(54.0, 54.0), egui::Sense::hover());
                            let color = if self.recording { theme::RED } else { theme::BLUE };
                            ui.painter().circle_filled(rect.center(), 26.0, color);
                            ui.painter().circle_stroke(rect.center(), 31.0, Stroke::new(1.0, color.gamma_multiply(0.35)));
                            ui.painter().circle_filled(rect.center(), 6.0, Color32::WHITE);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(if self.recording { "A ouvir" } else { "Premir para falar" }).size(12.0).strong().color(theme::TEXT));
                                ui.label(RichText::new("Ctrl direito  ·  manter premido").size(10.0).color(theme::MUTED));
                            });
                        });
                    });
            });
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 224.0), Layout::top_down(Align::Min), |ui| {
                Frame::new().fill(theme::SURFACE).stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(22).inner_margin(19).show(ui, |ui| {
                        ui.label(RichText::new("ESTADO DO SISTEMA").size(9.0).strong().color(theme::MUTED));
                        ui.add_space(13.0);
                        self.metric(ui, "Motor de voz", if self.model_ready { "Whisper pronto" } else { "Não instalado" }, if self.model_ready { theme::GREEN } else { theme::AMBER });
                        self.metric(ui, "Fornecedor de IA", "Opcional", theme::BLUE);
                        self.metric(ui, "Microfone", if self.recording { "Ativo" } else { "Desligado" }, if self.recording { theme::RED } else { theme::GREEN });
                        self.metric(ui, "Telemetria", "Desativada", theme::GREEN);
                        ui.add_space(2.0);
                        ui.label(RichText::new(&self.status).size(9.5).color(theme::MUTED));
                    });
            });
        });

        ui.add_space(19.0);
        ui.label(
            RichText::new("AÇÕES RÁPIDAS")
                .size(9.0)
                .strong()
                .color(theme::MUTED),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (label, command) in [
                ("Abrir Discord", "abre o Discord"),
                ("Abrir Brave", "abre o Brave"),
                ("Aumentar volume", "aumenta o volume"),
                ("Nova aba", "nova aba"),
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
                    egui::Button::new(RichText::new("Parar").size(10.5).strong().color(theme::RED))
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
                            RichText::new("ÚLTIMO PEDIDO")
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
                            RichText::new("RESULTADO")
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
                            RichText::new("É necessária confirmação")
                                .size(12.0)
                                .strong()
                                .color(theme::AMBER),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Ignorar").clicked() {
                                let _ = self.runtime.commands.send(UserCommand::Dismiss);
                                self.confirmation = None;
                            }
                            if ui
                                .button(RichText::new("Confirmar ação").strong())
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
                        RichText::new("A JUNY PRECISA DE MAIS CONTEXTO")
                            .size(9.0)
                            .strong()
                            .color(theme::BLUE),
                    );
                    ui.label(RichText::new(question).size(11.0).color(theme::TEXT));
                    if ui.button("Ignorar").clicked() {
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
                    ui.label(RichText::new(">").size(18.0).color(theme::BLUE));
                    let response = ui.add_sized(
                        [ui.available_width() - 94.0, 38.0],
                        egui::TextEdit::singleline(&mut self.input)
                            .hint_text("Escreve um comando…"),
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
                            egui::Button::new("Enviar")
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
                RichText::new("ATIVIDADE RECENTE")
                    .size(9.0)
                    .strong()
                    .color(theme::MUTED),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} eventos", self.logs.len()))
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
                        RichText::new("Os teus comandos e ações recentes vão aparecer aqui.")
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
        ui.label(RichText::new("Histórico de execução").size(17.0).strong());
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
        ui.label(RichText::new("Definições").size(17.0).strong());
        ui.add_space(12.0);

        let mut changed = false;
        let mut refresh_input_devices = false;
        let input_devices = self.input_devices.clone();
        egui::ScrollArea::vertical()
            .max_height((ui.available_height() - 90.0).max(200.0))
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                Frame::new()
                    .fill(theme::SURFACE)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(16)
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.label(RichText::new("ENTRADA DE VOZ").size(9.0).strong().color(theme::MUTED));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Tecla para falar").size(10.5).color(theme::MUTED));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new("Ctrl direito · exclusivo").size(10.5).strong().color(theme::TEXT));
                            });
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Microfone").size(10.5).color(theme::MUTED));
                            let selected = if self.settings.input_device.is_empty() {
                                "Predefinição do Windows".to_owned()
                            } else {
                                self.settings.input_device.clone()
                            };
                            egui::ComboBox::from_id_salt("avc_input_device")
                                .selected_text(selected)
                                .show_ui(ui, |ui| {
                                    changed |= ui.selectable_value(
                                        &mut self.settings.input_device,
                                        String::new(),
                                        "Predefinição do Windows",
                                    ).changed();
                                    for device in &input_devices {
                                        changed |= ui.selectable_value(
                                            &mut self.settings.input_device,
                                            device.clone(),
                                            device,
                                        ).changed();
                                    }
                                });
                            if ui.small_button("Atualizar").clicked() {
                                refresh_input_devices = true;
                            }
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Idioma de reconhecimento").size(10.5).color(theme::MUTED));
                            let language_label = match self.settings.speech_language.as_str() {
                                "pt" => "Português",
                                "en" => "Inglês",
                                "es" => "Espanhol",
                                _ => "Deteção automática",
                            };
                            egui::ComboBox::from_id_salt("avc_speech_language")
                                .selected_text(language_label)
                                .show_ui(ui, |ui| {
                                    for (code, label) in [
                                        ("pt", "Português"),
                                        ("en", "Inglês"),
                                        ("es", "Espanhol"),
                                        ("auto", "Deteção automática"),
                                    ] {
                                        changed |= ui.selectable_value(
                                            &mut self.settings.speech_language,
                                            code.to_owned(),
                                            label,
                                        ).changed();
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Threads de processamento").size(10.5).color(theme::MUTED));
                            changed |= ui.add(
                                egui::Slider::new(&mut self.settings.speech_threads, 1..=16)
                                    .suffix(" threads"),
                            ).changed();
                        });
                        ui.add_space(5.0);
                        ui.label(RichText::new(if self.model_ready {
                            "Whisper está carregado e pronto."
                        } else {
                            "Modelo Whisper em falta: ggml-small.bin."
                        }).size(10.0).color(if self.model_ready { theme::GREEN } else { theme::AMBER }));
                        ui.label(RichText::new("O microfone só é aberto enquanto manténs Ctrl direito premido.").size(9.5).color(theme::MUTED));
                    });

                ui.add_space(10.0);
                Frame::new()
                    .fill(theme::SURFACE)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(16)
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.label(RichText::new("INTELIGÊNCIA ARTIFICIAL").size(9.0).strong().color(theme::MUTED));
                        ui.add_space(8.0);
                        changed |= ui.checkbox(&mut self.settings.ai_enabled, "Ativar interpretação por IA").changed();
                        let api_key_configured = std::env::var("AVC_API_KEY")
                            .is_ok_and(|value| !value.trim().is_empty());
                        ui.label(RichText::new(if api_key_configured {
                            "Chave API: configurada (valor oculto)"
                        } else {
                            "Chave API: não configurada · define AVC_API_KEY no ficheiro .env"
                        }).size(9.5).color(if api_key_configured { theme::GREEN } else { theme::AMBER }));
                        ui.add_space(8.0);
                        ui.label(RichText::new("Modelo").size(10.0).color(theme::MUTED));
                        changed |= ui.text_edit_singleline(&mut self.settings.ai_model).changed();
                        ui.add_space(5.0);
                        ui.label(RichText::new("Endereço do fornecedor").size(10.0).color(theme::MUTED));
                        changed |= ui.text_edit_singleline(&mut self.settings.ai_base_url).changed();
                        ui.label(RichText::new("A chave API nunca é apresentada nesta janela. A IA recebe texto transcrito, não áudio.").size(9.5).color(theme::MUTED));
                        ui.label(RichText::new("AVC_MODEL e AVC_API_BASE_URL no ficheiro .env têm prioridade sobre estes campos.").size(9.5).color(theme::MUTED));
                        if self.settings.ai_enabled && !api_key_configured {
                            ui.label(RichText::new("A IA ficará indisponível até configurares uma chave API.").size(9.5).color(theme::AMBER));
                        }
                    });

                ui.add_space(10.0);
                Frame::new()
                    .fill(theme::SURFACE)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(16)
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.label(RichText::new("COMPORTAMENTO").size(9.0).strong().color(theme::MUTED));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Navegador predefinido").size(10.5).color(theme::MUTED));
                            let browser_label = match self.settings.default_browser.as_str() {
                                "chrome" => "Google Chrome",
                                "edge" => "Microsoft Edge",
                                "firefox" => "Mozilla Firefox",
                                _ => "Brave",
                            };
                            egui::ComboBox::from_id_salt("avc_default_browser")
                                .selected_text(browser_label)
                                .show_ui(ui, |ui| {
                                    for (value, label) in [
                                        ("brave", "Brave"),
                                        ("chrome", "Google Chrome"),
                                        ("edge", "Microsoft Edge"),
                                        ("firefox", "Mozilla Firefox"),
                                    ] {
                                        changed |= ui.selectable_value(
                                            &mut self.settings.default_browser,
                                            value.to_owned(),
                                            label,
                                        ).changed();
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Limite de ações por pedido").size(10.5).color(theme::MUTED));
                            changed |= ui.add(
                                egui::Slider::new(&mut self.settings.max_actions, 1..=24)
                                    .suffix(" ações"),
                            ).changed();
                        });
                        changed |= ui.checkbox(
                            &mut self.settings.start_minimized,
                            "Iniciar minimizado",
                        ).changed();
                        ui.label(RichText::new("A confirmação de ações sensíveis permanece sempre ativa.").size(9.5).color(theme::MUTED));
                    });

                ui.add_space(10.0);
                Frame::new()
                    .fill(theme::SURFACE_SOFT)
                    .corner_radius(14)
                    .inner_margin(14)
                    .show(ui, |ui| {
                        ui.label(RichText::new("PRIVACIDADE").size(9.0).strong().color(theme::MUTED));
                        ui.add_space(5.0);
                        ui.label(RichText::new("Pesquisa externa: desativada").size(10.0).color(theme::TEXT));
                        ui.label(RichText::new("Telemetria: desativada").size(10.0).color(theme::TEXT));
                        ui.label(RichText::new("Retenção de áudio: desativada").size(10.0).color(theme::TEXT));
                        ui.label(RichText::new("Controlo remoto: desativado por predefinição").size(10.0).color(theme::TEXT));
                    });
            });

        if refresh_input_devices && let Ok(devices) = avc_speech::list_input_devices() {
            self.input_devices = devices;
        }

        if changed {
            self.settings_dirty = true;
            self.settings_notice = None;
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let save = ui.add_enabled(
                self.settings_dirty,
                egui::Button::new(RichText::new("Guardar definições").strong())
                    .fill(theme::BLUE)
                    .corner_radius(10),
            );
            if save.clicked() {
                match self.settings.save(&self.settings_path) {
                    Ok(()) => {
                        self.settings_dirty = false;
                        self.settings_notice = Some(
                            "Definições guardadas. Fecha e volta a abrir a aplicação para aplicar as alterações.".into(),
                        );
                    }
                    Err(error) => self.settings_notice = Some(format!("Erro ao guardar: {error}")),
                }
            }
            if self.settings_dirty {
                ui.label(RichText::new("Existem alterações por guardar.").size(9.5).color(theme::AMBER));
            }
        });
        if let Some(notice) = &self.settings_notice {
            let color = if notice.starts_with("Erro ao guardar:") {
                theme::RED
            } else {
                theme::GREEN
            };
            ui.label(RichText::new(notice).size(10.0).color(color));
        }
        ui.label(
            RichText::new(format!("Ficheiro: {}", self.settings_path.display()))
                .size(9.0)
                .color(theme::MUTED),
        );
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
