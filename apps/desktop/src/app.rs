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
    download: Option<crate::models::Download>,
    key: String,
    test: Option<std::thread::JoinHandle<String>>,
    mic: Option<(avc_speech::CaptureSession, std::time::Instant)>,
    grid: Option<crate::overlay::Grid>,
    shortcut: String,
    notice: Option<(String, String)>,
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
            key: String::new(),
            test: None,
            mic: None,
            download: None,
            notice: None,
            grid: None,
            shortcut: if settings.ptt_enabled {
                settings.ptt.replace("RightCtrl", "Ctrl direito")
            } else {
                "Desativado".into()
            },
            section: Section::Overview,
            input: String::new(),
            status: "A iniciar…".into(),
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
                UiEvent::Grid => {
                    self.confirmation = None;
                    self.grid = crate::overlay::Grid::capture();
                    if self.grid.is_none() {
                        self.notice = Some((
                            "Grelha".into(),
                            "Não foi possível identificar a janela ativa.".into(),
                        ));
                    }
                }
                UiEvent::Cell(n) => {
                    self.confirmation = None;
                    self.notice = Some((
                        "Grelha".into(),
                        self.grid.take().map_or_else(
                            || "Diz «mostra a grelha» primeiro.".into(),
                            |g| g.select(n),
                        ),
                    ));
                }
                UiEvent::Status(value) => {
                    if value == "Cancelado" {
                        self.response = "Cancelado".into();
                    }
                    self.status = value;
                }
                UiEvent::Recording(value) => self.recording = value,
                UiEvent::Transcript(value) => {
                    self.transcript = value;
                    self.response.clear();
                    self.question = None;
                    self.notice = None;
                }
                UiEvent::Activity(value) => {
                    self.logs.push_back(value);
                    while self.logs.len() > 80 {
                        self.logs.pop_front();
                    }
                }
                UiEvent::Response(value) => {
                    self.notice = Some(("Resultado".into(), value.clone()));
                    self.response = value;
                }
                UiEvent::ConfirmationRequired(value) => self.confirmation = Some(value),
                UiEvent::Question(value) => self.question = Some(value),
                UiEvent::ModelReady(value) => self.model_ready = value,
                UiEvent::ClearPending => {
                    self.grid = None;
                    self.mic = None;
                    self.notice = None;
                    self.confirmation = None;
                    self.question = None;
                }
                UiEvent::Error(value) => {
                    self.notice = Some(("Erro".into(), value.clone()));
                    self.logs.push_back(format!("ERRO · {value}"));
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
            .fill(theme::surface())
            .inner_margin(egui::Margin::same(18))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 14.0, theme::blue());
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
                                .color(theme::text()),
                        );
                        ui.label(
                            RichText::new("CONTROLO POR VOZ")
                                .size(11.0)
                                .strong()
                                .color(theme::muted()),
                        );
                    });
                });
                ui.add_space(34.0);
                ui.label(
                    RichText::new(crate::i18n::tr(&self.settings.locale, "ÁREA DE TRABALHO"))
                        .size(11.0)
                        .strong()
                        .color(theme::muted()),
                );
                ui.add_space(10.0);
                self.nav_item(
                    ui,
                    "01",
                    crate::i18n::tr(&self.settings.locale, "Visão geral"),
                    Section::Overview,
                );
                self.nav_item(
                    ui,
                    "02",
                    crate::i18n::tr(&self.settings.locale, "Atividade"),
                    Section::Activity,
                );
                self.nav_item(
                    ui,
                    "03",
                    crate::i18n::tr(&self.settings.locale, "Definições"),
                    Section::Settings,
                );
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    Frame::new()
                        .fill(theme::surface_soft())
                        .corner_radius(14)
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.painter().circle_filled(
                                    ui.cursor().min + egui::vec2(4.0, 8.0),
                                    4.0,
                                    theme::green(),
                                );
                                ui.add_space(13.0);
                                ui.label(
                                    RichText::new("FUNCIONAMENTO LOCAL")
                                        .size(11.0)
                                        .strong()
                                        .color(theme::green()),
                                );
                            });
                            ui.add_space(5.0);
                            ui.label(
                                RichText::new("Sem telemetria. O microfone não está sempre ativo.")
                                    .size(12.0)
                                    .color(theme::muted()),
                            );
                        });
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("v0.1.0-alpha.2")
                            .size(12.0)
                            .color(theme::muted()),
                    );
                });
            });
    }

    fn nav_item(&mut self, ui: &mut egui::Ui, glyph: &str, label: &str, section: Section) {
        let selected = self.section == section;
        let fill = if selected {
            theme::blue_soft()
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
                        theme::blue()
                    } else {
                        theme::muted()
                    }));
                    ui.label(
                        RichText::new(label)
                            .size(12.0)
                            .strong()
                            .color(theme::text())
                            .color(if selected {
                                theme::blue()
                            } else {
                                theme::muted()
                            }),
                    );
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
                        Section::Overview => {
                            crate::i18n::tr(&self.settings.locale, "A tua voz, sob controlo.")
                        }
                        Section::Activity => crate::i18n::tr(&self.settings.locale, "Atividade"),
                        Section::Settings => crate::i18n::tr(&self.settings.locale, "Definições"),
                    })
                    .size(25.0)
                    .strong()
                    .color(theme::text()),
                );
                ui.label(
                    RichText::new(crate::i18n::tr(
                        &self.settings.locale,
                        "Uma forma simples e capaz de controlar o teu computador.",
                    ))
                    .size(11.0)
                    .color(theme::muted()),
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
                        theme::red()
                    } else {
                        theme::muted()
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
                        theme::green()
                    } else {
                        theme::amber()
                    },
                );
            });
        });
        ui.add_space(22.0);
    }

    fn status_pill(&self, ui: &mut egui::Ui, text: &str, color: Color32) {
        Frame::new()
            .fill(theme::surface())
            .stroke(Stroke::new(1.0, theme::border()))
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
            let hero_width = ui.available_width() * 0.56;
            ui.allocate_ui_with_layout(egui::vec2(hero_width, 224.0), Layout::top_down(Align::Min), |ui| {
                Frame::new().fill(theme::blue_soft()).stroke(Stroke::new(1.0, theme::border()))
                    .corner_radius(22).inner_margin(22).show(ui, |ui| {
                        ui.set_min_width(ui.available_width()); ui.label(RichText::new("ASSISTENTE DE VOZ  ·  LOCAL PRIMEIRO").size(11.0).strong().color(theme::blue()));
                        ui.add_space(13.0);
                        ui.label(RichText::new(if self.recording{"Estou a ouvir…"}else{crate::i18n::tr(&self.settings.locale,"Pronto quando precisares.")}).size(24.0).strong().color(theme::text()));
                        ui.label(RichText::new(if self.model_ready&&self.shortcut!="Desativado"{"Mantém o atalho premido enquanto falas. Larga para enviar."}else{"Usa o campo de texto ou configura a entrada de voz nas Definições."}).size(11.5).color(theme::muted()));
                        ui.add_space(17.0);
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(54.0, 54.0), egui::Sense::hover());
                            let color = if self.recording { theme::red() } else { theme::blue() };
                            ui.painter().circle_filled(rect.center(), 26.0, color);
                            ui.painter().circle_stroke(rect.center(), 31.0, Stroke::new(1.0, color.gamma_multiply(0.35)));
                            for i in -2i32..=2{
                                let x=rect.center().x+i as f32*6.;
                                let height=if self.recording{ui.ctx().request_repaint();8.+(ui.input(|s|s.time) as f32*9.+i as f32).sin()*5.}else{[13.,8.,4.][i.unsigned_abs() as usize]};
                                ui.painter().line_segment([egui::pos2(x,rect.center().y-height),egui::pos2(x,rect.center().y+height)],Stroke::new(2.5,Color32::WHITE));
                            }
                            ui.vertical(|ui| {
                                ui.label(RichText::new(if self.recording { "A ouvir" } else { "Atalho de voz" }).size(12.0).strong().color(theme::text()));
                                ui.label(RichText::new(&self.shortcut).size(12.0).color(theme::muted()));
                            });
                        });
                    });
            });
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 224.0), Layout::top_down(Align::Min), |ui| {
                Frame::new().fill(theme::surface()).stroke(Stroke::new(1.0, theme::border()))
                    .corner_radius(22).inner_margin(19).show(ui, |ui| {
                        ui.label(RichText::new("ESTADO DO SISTEMA").size(11.0).strong().color(theme::muted()));
                        ui.add_space(13.0);
                        self.metric(ui, "Motor de voz", if self.model_ready { "Whisper pronto" } else { "Não instalado" }, if self.model_ready { theme::green() } else { theme::amber() });
                        self.metric(ui, "Fornecedor de IA", "Opcional", theme::blue());
                        self.metric(ui, "Microfone", if self.recording { "Ativo" } else { "Desligado" }, if self.recording { theme::red() } else { theme::green() });
                        self.metric(ui, "Telemetria", "Desativada", theme::green());
                        ui.add_space(2.0);
                        ui.label(RichText::new(&self.status).size(11.5).color(theme::muted()));
                    });
            });
        });

        ui.add_space(19.0);
        ui.label(
            RichText::new(crate::i18n::tr(&self.settings.locale, "AÇÕES RÁPIDAS"))
                .size(11.0)
                .strong()
                .color(theme::muted()),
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
                        egui::Button::new(
                            RichText::new(label)
                                .size(12.0)
                                .strong()
                                .color(theme::text()),
                        )
                        .fill(theme::surface())
                        .stroke(Stroke::new(1.0, theme::border()))
                        .corner_radius(11),
                    )
                    .clicked()
                {
                    self.send_text(command.into());
                }
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(crate::i18n::tr(&self.settings.locale, "Parar"))
                            .size(12.0)
                            .strong()
                            .color(theme::red()),
                    )
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0, theme::border()))
                    .corner_radius(11),
                )
                .clicked()
            {
                let _ = self.runtime.commands.send(UserCommand::Stop);
            }
        });

        ui.add_space(17.0);
        if self.question.is_none() {
            self.command_composer(ui);
        }
        if !self.transcript.is_empty() || !self.response.is_empty() {
            ui.add_space(10.0);
            Frame::new()
                .fill(theme::surface())
                .stroke(Stroke::new(1.0, theme::border()))
                .corner_radius(14)
                .inner_margin(12)
                .show(ui, |ui| {
                    if !self.transcript.is_empty() {
                        ui.label(
                            RichText::new("ÚLTIMO PEDIDO")
                                .size(8.5)
                                .strong()
                                .color(theme::muted()),
                        );
                        ui.label(
                            RichText::new(&self.transcript)
                                .size(11.0)
                                .color(theme::text()),
                        );
                    }
                    if !self.response.is_empty() {
                        ui.add_space(5.0);
                        ui.label(
                            RichText::new("RESULTADO")
                                .size(8.5)
                                .strong()
                                .color(theme::muted()),
                        );
                        ui.label(
                            RichText::new(&self.response)
                                .size(11.0)
                                .color(theme::text()),
                        );
                    }
                });
        }

        ui.add_space(17.0);
        self.recent_activity(ui);
        let _ = ctx;
    }

    fn metric(&self, ui: &mut egui::Ui, label: &str, value: &str, color: Color32) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(12.0).color(theme::muted()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(value).size(12.0).strong().color(color));
            });
        });
        ui.add_space(9.0);
    }

    fn command_composer(&mut self, ui: &mut egui::Ui) {
        Frame::new()
            .fill(theme::surface())
            .stroke(Stroke::new(1.0, theme::border()))
            .corner_radius(15)
            .inner_margin(9)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(">").size(18.0).color(theme::blue()));
                    let response = ui.add_sized(
                        [ui.available_width() - 94.0, 38.0],
                        egui::TextEdit::singleline(&mut self.input).hint_text(crate::i18n::tr(
                            &self.settings.locale,
                            "Escreve um comando…",
                        )),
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
                            egui::Button::new(
                                RichText::new(crate::i18n::tr(&self.settings.locale, "Enviar"))
                                    .color(Color32::WHITE),
                            )
                            .fill(theme::blue())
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
                RichText::new(crate::i18n::tr(&self.settings.locale, "ATIVIDADE RECENTE"))
                    .size(11.0)
                    .strong()
                    .color(theme::muted()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(if self.logs.len() == 1 {
                        "1 evento".into()
                    } else {
                        format!("{} eventos", self.logs.len())
                    })
                    .size(11.0)
                    .color(theme::muted()),
                );
            });
        });
        ui.add_space(7.0);
        Frame::new()
            .fill(theme::surface())
            .stroke(Stroke::new(1.0, theme::border()))
            .corner_radius(15)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if self.logs.is_empty() {
                    ui.label(
                        RichText::new("Os teus comandos e ações recentes vão aparecer aqui.")
                            .size(12.0)
                            .color(theme::muted()),
                    );
                } else {
                    for entry in self.logs.iter().rev().take(5) {
                        ui.horizontal(|ui| {
                            ui.painter().circle_filled(
                                ui.cursor().min + egui::vec2(4.0, 8.0),
                                3.0,
                                theme::blue(),
                            );
                            ui.add_space(12.0);
                            ui.label(RichText::new(entry).size(12.0).color(theme::text()));
                        });
                    }
                }
            });
    }

    fn activity_page(&self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new(crate::i18n::tr(
                &self.settings.locale,
                "Histórico de execução",
            ))
            .size(17.0)
            .strong()
            .color(theme::text()),
        );
        ui.add_space(12.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for entry in self.logs.iter().rev() {
                    Frame::new()
                        .fill(theme::surface())
                        .stroke(Stroke::new(1.0, theme::border()))
                        .corner_radius(12)
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.label(RichText::new(entry).size(11.0).color(theme::text()));
                        });
                    ui.add_space(6.0);
                }
            });
    }

    fn settings_page(&mut self, ui: &mut egui::Ui) {
        let mut changed = ui
            .checkbox(
                &mut self.settings.dark,
                crate::i18n::tr(&self.settings.locale, "Modo escuro"),
            )
            .changed();
        ui.horizontal_wrapped(|ui| {
            ui.label("Idioma da navegação");
            for (id, label) in [
                ("pt-PT", "Português"),
                ("en", "English · beta"),
                ("es", "Español · beta"),
            ] {
                changed |= ui
                    .selectable_value(&mut self.settings.locale, id.into(), label)
                    .changed();
            }
        });
        let mut refresh_input_devices = false;
        let input_devices = self.input_devices.clone();
        egui::ScrollArea::vertical()
            .max_height((ui.available_height() - 112.0).max(200.0))
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                Frame::new()
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0, theme::border()))
                    .corner_radius(16)
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.label(RichText::new(crate::i18n::tr(&self.settings.locale,"ENTRADA DE VOZ")).size(11.0).strong().color(theme::muted()));
                        ui.add_space(8.0);
                        changed|=ui.checkbox(&mut self.settings.ptt_enabled,"Premir para falar").changed();
                        ui.horizontal_wrapped(|ui|{
                            ui.label("Falar");
                            changed|=ui.add(egui::TextEdit::singleline(&mut self.settings.ptt).desired_width(125.)).changed();
                            ui.label("Parar tudo");
                            changed|=ui.add(egui::TextEdit::singleline(&mut self.settings.emergency).desired_width(125.)).changed();
                        });
                        ui.small("Exemplos · RightCtrl, F8, Ctrl+Shift+K, Alt+Space. Evita atalhos de outras aplicações.");
                        if !avc_speech::valid_pair(&self.settings.ptt,&self.settings.emergency){ui.colored_label(theme::red(),"Atalhos em conflito ou inválidos");}
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Microfone").size(12.0).color(theme::muted()));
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
                            ui.label(RichText::new("Idioma de reconhecimento").size(12.0).color(theme::muted()));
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
                            ui.label(RichText::new("Threads de processamento").size(12.0).color(theme::muted()));
                            changed |= ui.add(
                                egui::Slider::new(&mut self.settings.speech_threads, 1..=16)
                                    .suffix(" threads"),
                            ).changed();
                        });
                        if let Some((session,_))=&self.mic{
                            ui.add(egui::ProgressBar::new(session.peak().sqrt().min(1.)).text("Nível do microfone"));
                            if ui.button("Terminar teste").clicked(){self.mic=None}
                        }else if ui.button("Testar microfone · 5 segundos").clicked(){
                            match avc_speech::CaptureSession::start(&self.settings.input_device){
                                Ok(s)=>self.mic=Some((s,std::time::Instant::now())),
                                Err(e)=>self.settings_notice=Some(e.to_string())
                            }
                        }
                        ui.separator();
                        ui.label(RichText::new("Whisper local").strong().color(theme::text()));
                        ui.small("Tiny usa menos memória. Small privilegia a precisão. Depois da instalação funciona sem Internet.");
                        let dir=self.settings_path.parent().unwrap().parent().unwrap().join("models");
                        for (i,(name,size,_)) in crate::models::MODELS.into_iter().enumerate(){
                            ui.horizontal_wrapped(|ui|{
                                changed|=ui.radio_value(&mut self.settings.speech_model,name.into(),format!("{} · {} MB",name.trim_start_matches("ggml-").trim_end_matches(".bin"),size/1000000)).changed();
                                let path=dir.join(name);
                                if path.metadata().is_ok_and(|m|m.len()==size){ui.colored_label(theme::green(),"Instalado");}
                                else if self.download.is_none()&&ui.button(if path.with_extension("part").exists(){"Retomar"}else{"Transferir"}).clicked(){
                                    self.download=Some(crate::models::Download::start(dir.clone(),i));
                                }
                            });
                        }
                        if let Some(dl)=&self.download&&dl.ui(ui){self.settings_notice=self.download.take().map(|d|d.finish());}
                    });

                ui.add_space(10.0);
                Frame::new()
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0, theme::border()))
                    .corner_radius(16)
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.label(RichText::new(crate::i18n::tr(&self.settings.locale,"INTELIGÊNCIA ARTIFICIAL")).size(11.0).strong().color(theme::muted()));
                        ui.add_space(8.0);
                        changed |= ui.checkbox(&mut self.settings.ai_enabled, "Ativar interpretação por IA").changed();
                        changed|=ui.checkbox(&mut self.settings.speak,"Ler respostas informativas com a voz do Windows").changed();
                        changed|=ui.checkbox(&mut self.settings.clarify,"Pedir esclarecimentos se houver dúvidas").changed();
                        ui.small("Serviços remotos recebem o texto e a aplicação ativa e podem ter custos. Modelos sugeridos sujeitos a disponibilidade.");
                        ui.horizontal_wrapped(|ui|{
                            for (name,url,model) in [
                                ("DeepSeek","https://api.deepseek.com","deepseek-chat"),
                                ("OpenAI","https://api.openai.com/v1","gpt-4o-mini"),
                                ("Anthropic","https://api.anthropic.com/v1","claude-sonnet-4-5"),
                                ("Gemini","https://generativelanguage.googleapis.com/v1beta/openai","gemini-2.5-flash"),
                                ("OpenRouter","https://openrouter.ai/api/v1","openai/gpt-4o-mini"),
                                ("Ollama · local","http://127.0.0.1:11434/v1","llama3.2"),
                                ("LM Studio · local","http://127.0.0.1:1234/v1","local-model"),
                            ]{
                                if ui.selectable_label(self.settings.ai_base_url==url,name).clicked(){
                                    self.settings.ai_base_url=url.into();
                                    self.settings.ai_model=model.into();
                                    self.key.clear();
                                    changed=true;
                                }
                            }
                        });
                        ui.label("Modelo · indica o identificador disponível no serviço");
                        changed |= ui.text_edit_singleline(&mut self.settings.ai_model).changed();
                        ui.label("Endereço do fornecedor");
                        if ui.add(egui::TextEdit::singleline(&mut self.settings.ai_base_url).desired_width(f32::INFINITY)).changed(){self.key.clear();changed=true;}
                        ui.small("A chave é guardada no Windows para este endereço. O teste envia uma frase curta e pode ter custos.");
                        ui.horizontal_wrapped(|ui|{
                            ui.add(egui::TextEdit::singleline(&mut self.key).password(true).hint_text("Nova chave API").desired_width(160.));
                            if ui.add_enabled(!self.key.is_empty(),egui::Button::new("Guardar chave")).clicked(){
                                self.settings_notice=Some(crate::vault::update(&self.settings.ai_base_url,Some(&self.key)).map_or_else(|e|e,|_|"Chave guardada.".into()));
                                self.key.clear();
                            }
                            if ui.button("Remover chave").clicked(){
                                self.settings_notice=Some(crate::vault::update(&self.settings.ai_base_url,None).map_or_else(|e|e,|_|"Chave removida. Reinicia para desligar a sessão.".into()));
                            }
                            if self.test.is_some(){ui.spinner();}
                            else if ui.add_enabled(self.key.is_empty(),egui::Button::new("Testar ligação")).clicked(){
                                let settings=self.settings.clone();
                                self.test=Some(std::thread::spawn(move||{
                                    use avc_core::IntentProvider;
                                    crate::vault::client(&settings.ai_base_url,&settings.ai_model,220).and_then(|client|client.interpret("Aumenta o volume",&Default::default())).map_or_else(|e|e,|_|"Ligação validada. Nenhuma ação executada.".into())
                                }));
                            }
                        });
                    });

                ui.add_space(10.0);
                Frame::new()
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0, theme::border()))
                    .corner_radius(16)
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width()); ui.label(RichText::new(crate::i18n::tr(&self.settings.locale,"COMPORTAMENTO")).size(11.0).strong().color(theme::muted()));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Navegador predefinido").size(12.0).color(theme::muted()));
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
                            ui.label(RichText::new("Limite de ações por pedido").size(12.0).color(theme::muted()));
                            changed |= ui.add(
                                egui::Slider::new(&mut self.settings.max_actions, 1..=24)
                                    .suffix(" ações"),
                            ).changed();
                        });
                        changed |= ui.checkbox(
                            &mut self.settings.start_minimized,
                            "Iniciar minimizado",
                        ).changed();
                        ui.label(RichText::new("A confirmação de ações sensíveis permanece sempre ativa.").size(11.5).color(theme::muted()));
                    });

                ui.add_space(10.0);
                Frame::new()
                    .fill(theme::surface_soft())
                    .corner_radius(14)
                    .inner_margin(14)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width()); ui.label(RichText::new(crate::i18n::tr(&self.settings.locale,"PRIVACIDADE")).size(11.0).strong().color(theme::muted()));
                        ui.add_space(5.0);
                        ui.label(RichText::new("Pesquisa externa: desativada").size(12.0).color(theme::text()));
                        ui.label(RichText::new("Telemetria: desativada").size(12.0).color(theme::text()));
                        ui.label(RichText::new("Retenção de áudio: desativada").size(12.0).color(theme::text()));
                        ui.label(RichText::new("Controlo remoto: desativado por predefinição").size(12.0).color(theme::text()));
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
                egui::Button::new(RichText::new(crate::i18n::tr(&self.settings.locale,"Guardar definições")).strong().color(Color32::WHITE))
                    .fill(theme::blue())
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
                ui.label(RichText::new("Existem alterações por guardar.").size(11.5).color(theme::amber()));
            }
        });
        if let Some(notice) = &self.settings_notice {
            let color = if notice.starts_with("Erro ao guardar:") {
                theme::red()
            } else {
                theme::green()
            };
            ui.label(RichText::new(notice).size(12.0).color(color));
        }
        ui.label(
            RichText::new("As alterações entram em vigor no próximo arranque.")
                .size(11.0)
                .color(theme::muted()),
        );
    }
}

impl eframe::App for AdvancedVoiceControlApp {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_events();
        if self.mic.as_ref().is_some_and(|(_, time)| {
            time.elapsed() > Duration::from_secs(5) || self.section != Section::Settings
        }) {
            self.mic = None;
        }
        if self.test.as_ref().is_some_and(|test| test.is_finished()) {
            self.settings_notice = self.test.take().and_then(|t| t.join().ok());
        }
        let dark = self.settings.dark;
        if theme::dark() != dark {
            theme::set_dark(dark);
            theme::apply(ui.ctx());
        }

        let ctx = ui.ctx().clone();
        egui::Panel::left("avc_sidebar")
            .default_size(232.0)
            .resizable(false)
            .show(ui, |sidebar_ui| self.sidebar(sidebar_ui));
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme::background())
                    .inner_margin(egui::Margin::same(26)),
            )
            .show(ui, |content_ui| {
                self.header(content_ui);
                match self.section {
                    Section::Overview => {
                        egui::ScrollArea::vertical().show(content_ui, |ui| self.overview(ui, &ctx));
                    }
                    Section::Activity => self.activity_page(content_ui),
                    Section::Settings => self.settings_page(content_ui),
                }
            });
        let popup = self
            .confirmation
            .clone()
            .map(|m| ("Confirmação".to_string(), m))
            .or_else(|| self.question.clone().map(|m| ("Pergunta".to_string(), m)))
            .or_else(|| self.notice.clone());
        if let Some((title, text)) = popup {
            let mut open = true;
            let size = crate::overlay::screen(&ctx);
            let viewport = egui::ViewportBuilder::default()
                .with_title("AVC · Assistente")
                .with_inner_size([400., 178.])
                .with_position([size.x - 420., size.y - 248.])
                .with_decorations(false)
                .with_resizable(false)
                .with_active(false)
                .with_always_on_top();
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("notice"),
                viewport,
                |ui, _| {
                    if ui.input(|i| i.viewport().close_requested()) {
                        open = false;
                    }
                    egui::CentralPanel::default()
                        .frame(
                            Frame::new()
                                .fill(theme::surface())
                                .stroke(Stroke::new(1., theme::border()))
                                .inner_margin(14),
                        )
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.colored_label(theme::blue(), RichText::new(&title).strong());
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.button("×").clicked() {
                                        open = false;
                                    }
                                });
                            });
                            egui::ScrollArea::vertical().max_height(52.).show(ui, |ui| {
                                ui.label(&text);
                            });
                            if self.confirmation.is_some() && ui.button("Confirmar ação").clicked()
                            {
                                let _ = self.runtime.commands.send(UserCommand::Confirm);
                                self.confirmation = None;
                            }
                            if self.question.is_some() {
                                self.command_composer(ui);
                            }
                        });
                },
            );
            if !open {
                if self.question.is_some() || self.confirmation.is_some() {
                    let _ = self.runtime.commands.send(UserCommand::Dismiss);
                }
                self.notice = None;
            }
        }
        if let Some(grid) = &self.grid {
            if grid.valid() {
                grid.draw(&ctx);
            } else {
                self.grid = None;
            }
        }
        ctx.request_repaint_after(Duration::from_millis(150));
    }
}
