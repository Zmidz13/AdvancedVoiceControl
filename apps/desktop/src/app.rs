use crate::feedback::{Indicator, State};
use crate::i18n::{examples, tr};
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
    Commands,
    Activity,
    Settings,
}

pub struct AdvancedVoiceControlApp {
    runtime: RuntimeHandle,
    language_job: Option<std::thread::JoinHandle<bool>>,
    edit_commands: bool,
    preview: Option<crate::vision::Preview>,
    catalog: crate::catalog::Catalog,
    query: String,
    tab: usize,
    listening: bool,
    wake_at_start: bool,
    active_phrase: String,
    emergency: String,
    active_model: String,
    focus_input: bool,
    provider_ready: bool,
    download: Option<crate::models::Download>,
    key: String,
    test: Option<std::thread::JoinHandle<String>>,
    mic: Option<(avc_speech::CaptureSession, std::time::Instant)>,
    grid: Option<crate::overlay::Grid>,
    shortcut: String,
    indicator: Option<Indicator>,
    level: f32,
    reply: String,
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
        crate::i18n::load(&local_data.join("AdvancedVoiceControl/languages"));
        let mut settings = AppSettings::load(&settings_path);
        if !matches!(settings.locale.as_str(), "pt-PT" | "en" | "es")
            && !crate::i18n::installed(&settings.locale)
        {
            settings.locale = "pt-PT".into();
        }
        let input_devices = avc_speech::list_input_devices().unwrap_or_default();

        Self {
            runtime: start(),
            language_job: None,
            edit_commands: false,
            preview: None,
            catalog: Default::default(),
            query: String::new(),
            tab: 0,
            listening: false,
            wake_at_start: settings.wake,
            active_phrase: settings.phrase.clone(),
            emergency: settings.emergency.clone(),
            active_model: if settings.speech_model == avc_speech::inesc::MODEL {
                "INESC-ID".into()
            } else {
                std::env::var("AVC_WHISPER_MODEL")
                    .ok()
                    .and_then(|path| {
                        std::path::Path::new(&path).file_name()?.to_str().map(|s| {
                            s.trim_start_matches("ggml-")
                                .trim_end_matches(".bin")
                                .to_string()
                        })
                    })
                    .unwrap_or_else(|| {
                        settings
                            .speech_model
                            .trim_start_matches("ggml-")
                            .trim_end_matches(".bin")
                            .to_owned()
                    })
            },
            focus_input: false,
            provider_ready: false,
            key: String::new(),
            test: None,
            mic: None,
            download: None,
            indicator: None,
            level: 0.,
            reply: String::new(),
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

    fn signal(&mut self, state: State) {
        self.indicator = Some(Indicator::new(state));
    }
    fn poll_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.runtime.events.try_recv() {
            match event {
                UiEvent::ProviderReady(ready) => self.provider_ready = ready,
                UiEvent::Preview(r) => {
                    self.preview = Some(crate::vision::Preview::new(ctx, r));
                    self.indicator = None;
                }
                UiEvent::Numbers(h, markers) => {
                    self.grid = crate::overlay::Grid::numbered(h, markers);
                    if self.grid.is_none() {
                        self.response = "Sem botões visíveis no monitor principal.".into();
                        self.signal(State::Failed);
                    } else {
                        self.indicator = None;
                    }
                }
                UiEvent::Grid => {
                    self.confirmation = None;
                    self.grid = crate::overlay::Grid::capture();
                    if self.grid.is_none() {
                        self.response = "Não foi possível identificar a janela ativa.".into();
                        self.signal(State::Failed);
                    } else {
                        self.indicator = None;
                    }
                }
                UiEvent::Refine(n) => {
                    if self.grid.as_mut().is_some_and(|grid| grid.refine(n)) {
                        self.indicator = None;
                    } else {
                        self.response =
                            "Mostra a grelha e escolhe uma célula que ainda possa ser ampliada."
                                .into();
                        self.signal(State::Failed);
                    }
                }
                UiEvent::Cell(n) => {
                    if let Some(grid) = &self.grid
                        && let Some(buttons) = &grid.buttons
                    {
                        if grid.valid()
                            && let Some(button) = buttons.get(usize::from(n).wrapping_sub(1))
                        {
                            let _ = self
                                .runtime
                                .commands
                                .send(UserCommand::ChooseButton(grid.window, button.label.clone()));
                            self.grid = None;
                        } else {
                            self.response = "Escolhe um número visível.".into();
                            self.signal(State::Failed);
                        }
                        continue;
                    }
                    self.confirmation = None;
                    self.response = self
                        .grid
                        .take()
                        .map_or_else(|| "Diz «mostra a grelha» primeiro.".into(), |g| g.select(n));
                    self.signal(if self.response.starts_with("Clique enviado") {
                        State::Sent
                    } else {
                        State::Failed
                    });
                }
                UiEvent::Completed(verified) => {
                    self.signal(if verified { State::Done } else { State::Sent })
                }
                UiEvent::Level(level) => self.level = level,
                UiEvent::Status(value) => {
                    if value == "Cancelado" {
                        self.response = "Cancelado".into();
                        self.signal(State::Cancelled);
                    }
                    self.status = value;
                }
                UiEvent::Listening(value) => self.listening = value,
                UiEvent::Recording(value) => {
                    self.recording = value;
                    self.level = 0.;
                    self.signal(if value { State::Listening } else { State::Busy });
                }
                UiEvent::Transcript(value) => {
                    self.transcript = value;
                    self.response.clear();
                    self.question = None;
                    self.signal(State::Busy);
                }
                UiEvent::Activity(value) => {
                    if !self.settings.history {
                        continue;
                    }
                    self.logs.push_back(value);
                    while self.logs.len() > 80 {
                        self.logs.pop_front();
                    }
                }
                UiEvent::Response(value) => {
                    if self.indicator.as_ref().is_some_and(|i| i.busy()) {
                        self.indicator = None;
                    }
                    self.response = value;
                }
                UiEvent::ConfirmationRequired(value) => {
                    self.indicator = None;
                    self.confirmation = Some(value);
                }
                UiEvent::Question(value) => {
                    self.indicator = None;
                    self.reply.clear();
                    self.question = Some(value);
                }
                UiEvent::ModelReady(value) => self.model_ready = value,
                UiEvent::ClearPending => {
                    self.preview = None;
                    self.grid = None;
                    self.mic = None;
                    self.indicator = None;
                    self.confirmation = None;
                    self.question = None;
                }
                UiEvent::Error(value) => {
                    self.signal(State::Failed);
                    if self.settings.history {
                        self.logs
                            .push_back(format!("{} · {value}", tr(&self.settings.locale, "Erro")));
                    }
                    self.response = value;
                    while self.logs.len() > 80 {
                        self.logs.pop_front();
                    }
                }
            }
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let lang = &self.settings.locale;
        Frame::new()
            .fill(theme::surface())
            .inner_margin(18)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.add_space(12.);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(38., 38.), egui::Sense::hover());
                    ui.painter().rect_filled(r, 13., theme::primary());
                    for i in -2i32..=2 {
                        let p = r.center() + egui::vec2(i as f32 * 5., 0.);
                        let a = egui::vec2(0., [10., 6., 3.][i.unsigned_abs() as usize]);
                        ui.painter()
                            .line_segment([p - a, p + a], Stroke::new(2.6, Color32::WHITE));
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.;
                        ui.label(
                            RichText::new("Advanced")
                                .size(17.)
                                .strong()
                                .color(theme::text()),
                        );
                        ui.label(
                            RichText::new("Voice Control")
                                .size(14.)
                                .color(theme::muted()),
                        );
                    });
                });
                ui.add_space(38.);
                for (i, (section, label)) in [
                    (Section::Overview, "Assistente"),
                    (Section::Commands, "Comandos"),
                    (Section::Activity, "Atividade"),
                    (Section::Settings, "Definições"),
                ]
                .into_iter()
                .enumerate()
                {
                    let active = self.section == section;
                    let color = if active {
                        theme::blue()
                    } else {
                        theme::muted()
                    };
                    let button = egui::Button::new(
                        RichText::new(format!("     {}", tr(lang, label)))
                            .color(color)
                            .size(15.),
                    )
                    .fill(if active {
                        theme::blue_soft()
                    } else {
                        Color32::TRANSPARENT
                    })
                    .corner_radius(11)
                    .stroke(Stroke::NONE);
                    let response = ui.add_sized([ui.available_width(), 44.], button);
                    let center = response.rect.left_center() + egui::vec2(21., 0.);
                    let painter = ui.painter();
                    let stroke = Stroke::new(1.7, color);
                    let pos = |x, y| center + egui::vec2(x, y);
                    match i {
                        0 => {
                            for n in -2i32..=2 {
                                let x = n as f32 * 3.5;
                                let h = 7. - n.abs() as f32 * 2.5;
                                painter.line_segment([pos(x, -h), pos(x, h)], stroke);
                            }
                        }
                        1 => {
                            for x in [-4., 4.] {
                                for y in [-4., 4.] {
                                    painter.rect_stroke(
                                        egui::Rect::from_center_size(pos(x, y), egui::vec2(5., 5.)),
                                        1.,
                                        stroke,
                                        egui::StrokeKind::Middle,
                                    );
                                }
                            }
                        }
                        2 => {
                            painter.circle_stroke(center, 7., stroke);
                            painter.line_segment([pos(0., -4.), center], stroke);
                            painter.line_segment([center, pos(3., 2.)], stroke);
                        }
                        _ => {
                            for y in [-4., 4.] {
                                painter.line_segment([pos(-8., y), pos(8., y)], stroke);
                                painter.circle_filled(pos(-y, y), 3., color);
                            }
                        }
                    }
                    if response.clicked() {
                        self.section = section;
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.label(
                        RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                            .size(12.)
                            .color(theme::muted()),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new(tr(lang, "Sem telemetria"))
                            .size(13.)
                            .color(theme::muted()),
                    );
                    ui.colored_label(
                        if self.listening || self.recording || self.mic.is_some() {
                            theme::amber()
                        } else {
                            theme::green()
                        },
                        tr(
                            lang,
                            if self.listening || self.recording || self.mic.is_some() {
                                "O microfone está aberto"
                            } else if self.provider_ready {
                                "IA configurada"
                            } else {
                                "No dispositivo"
                            },
                        ),
                    );
                });
            });
    }
    fn header(&mut self, ui: &mut egui::Ui) {
        let lang = &self.settings.locale;
        ui.horizontal(|ui| {
            let title = match self.section {
                Section::Overview => "Assistente",
                Section::Commands => "Comandos",
                Section::Activity => "Atividade",
                Section::Settings => "Definições",
            };
            ui.label(
                RichText::new(tr(lang, title))
                    .size(27.)
                    .strong()
                    .color(theme::text()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(format!("{}   {}", tr(lang, "Parar"), self.emergency))
                                .color(theme::red()),
                        )
                        .fill(theme::surface())
                        .stroke(Stroke::new(1., theme::border()))
                        .corner_radius(10),
                    )
                    .clicked()
                {
                    let _ = self.runtime.commands.send(UserCommand::Stop);
                }
                if self.model_ready {
                    ui.colored_label(theme::muted(), format!("Whisper · {}", self.active_model));
                }
            });
        });
        ui.add_space(16.);
    }
    fn overview(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let locale = self.settings.locale.clone();
        let t = |key: &'static str| tr(&locale, key);
        let voice = self.model_ready && self.shortcut != "Desativado";
        Frame::new()
            .fill(theme::surface())
            .stroke(Stroke::new(1., theme::border()))
            .corner_radius(22)
            .inner_margin(20)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 106.),
                        egui::Sense::hover(),
                    );
                    let animate = self.recording && self.settings.motion;
                    if animate {
                        ctx.request_repaint();
                    }
                    let now = if animate {
                        ctx.input(|i| i.time as f32) * 5.
                    } else {
                        0.
                    };
                    let center = rect.center();
                    let color = if self.recording {
                        theme::red()
                    } else {
                        theme::blue()
                    };
                    for i in -45i32..=45 {
                        let f = i as f32 / 45.;
                        let x = center.x + f * rect.width() * 0.43;
                        let env = (1. - f.abs()).powf(1.6);
                        let h = 2.
                            + env
                                * (12.
                                    + 22. * (f * 11. + now).cos().abs()
                                    + 11. * (f * 39. - now).sin());
                        let c = theme::surface().lerp_to_gamma(color, 0.22 + 0.78 * env);
                        ui.painter().line_segment(
                            [egui::pos2(x, center.y - h), egui::pos2(x, center.y + h)],
                            Stroke::new((rect.width() / 175.).clamp(2., 5.), c),
                        );
                    }
                    let title = if self.recording {
                        "A ouvir…"
                    } else if self.status == "A transcrever…" {
                        "A transcrever…"
                    } else if self.listening {
                        "À espera da frase"
                    } else if voice {
                        "Pronto para ouvir"
                    } else {
                        "Escreve um pedido"
                    };
                    ui.label(
                        RichText::new(t(title))
                            .size(28.)
                            .strong()
                            .color(theme::text()),
                    );
                    if self.listening {
                        ui.label(
                            RichText::new(format!(
                                "{} «{}, {}»",
                                t("Diz"),
                                self.active_phrase,
                                examples(&locale).next().unwrap().1
                            ))
                            .color(theme::muted()),
                        );
                    }
                    if voice {
                        ui.label(
                            RichText::new(format!(
                                "{}   ·   {}",
                                tr(&locale, &self.shortcut),
                                t(if self.recording {
                                    "Larga o atalho para enviar"
                                } else {
                                    "Mantém premido para falar"
                                })
                            ))
                            .size(15.)
                            .color(theme::muted()),
                        );
                    }
                    if self.wake_at_start && self.model_ready {
                        if ui
                            .button(t(if self.listening {
                                "Desligar escuta"
                            } else {
                                "Retomar escuta"
                            }))
                            .clicked()
                        {
                            let _ = self
                                .runtime
                                .commands
                                .send(UserCommand::HandsFree(!self.listening));
                        }
                    } else if !voice && ui.button(t("Configurar voz")).clicked() {
                        self.tab = if self.model_ready { 0 } else { 1 };
                        self.section = Section::Settings;
                    }
                    ui.add_space(12.);
                });
                if self.question.is_none() {
                    self.command_composer(ui);
                }
            });
        ui.add_space(12.);
        if !self.transcript.is_empty() || !self.response.is_empty() {
            ui.label(
                RichText::new(t("Último pedido"))
                    .color(theme::muted())
                    .size(13.),
            );
            if !self.transcript.is_empty() {
                ui.label(&self.transcript);
            }
            if !self.response.is_empty() {
                ui.colored_label(theme::blue(), tr(&locale, &self.response));
            }
            ui.add_space(8.);
        }
        if self.settings.suggestions {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(t("Experimenta um comando"))
                        .size(17.)
                        .color(theme::text())
                        .strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.link(t("Ver todos")).clicked() {
                        self.section = Section::Commands;
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                for ((_, key), (_, example)) in examples("pt-PT")
                    .zip(examples(&locale))
                    .filter(|((_, key), _)| {
                        self.settings.favorites.is_empty()
                            || self.settings.favorites.iter().any(|k| k == key)
                    })
                    .take(if self.settings.favorites.is_empty() {
                        3
                    } else {
                        13
                    })
                {
                    let example = self
                        .settings
                        .aliases
                        .get(key)
                        .filter(|s| !s.trim().is_empty())
                        .map_or(example, String::as_str);
                    if ui
                        .add(
                            egui::Button::new(example)
                                .fill(theme::surface())
                                .stroke(Stroke::new(1., theme::border()))
                                .corner_radius(12.),
                        )
                        .clicked()
                    {
                        self.input = example.into();
                        self.focus_input = true;
                    }
                }
            });
            ui.add_space(10.);
        }
        if self.settings.history {
            ui.label(
                RichText::new(t("Atividade recente"))
                    .size(17.)
                    .strong()
                    .color(theme::text()),
            );
            self.history_rows(ui, 3);
        }
    }
    fn library(&mut self, ui: &mut egui::Ui) {
        let locale = self.settings.locale.clone();
        let lang = &locale;
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(tr(
                    lang,
                    if self.edit_commands {
                        "Voltar"
                    } else {
                        "Personalizar"
                    },
                ))
                .clicked()
            {
                self.edit_commands = !self.edit_commands;
            }
            if self.edit_commands {
                ui.label(tr(lang, "Os favoritos substituem as sugestões iniciais."));
                if !self.settings.valid_aliases() {
                    ui.colored_label(theme::red(), tr(lang, "Esta frase já está reservada."));
                }
                if ui
                    .add_enabled(
                        self.settings_dirty && self.settings.valid_aliases(),
                        egui::Button::new(tr(lang, "Guardar definições")),
                    )
                    .clicked()
                {
                    match self.settings.save(&self.settings_path) {
                        Ok(()) => {
                            self.settings_dirty = false;
                            self.apply_voice();
                            self.edit_commands = false;
                        }
                        Err(error) => {
                            self.response = error;
                            self.signal(State::Failed)
                        }
                    }
                }
            } else {
                ui.label(tr(lang, "Escolhe um exemplo para o rever antes de enviar."));
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .desired_width(f32::INFINITY)
                .hint_text(tr(lang, "Pesquisar comandos…")),
        );
        let filter = avc_core::normalize_command(&self.query);
        egui::ScrollArea::vertical().show(ui, |ui| {
            let mut found = false;
            for ((_, key), (group, text)) in examples("pt-PT").zip(examples(lang)) {
                let category = tr(lang, group);
                if !avc_core::normalize_command(&format!("{category} {text}")).contains(&filter) {
                    continue;
                }
                found = true;
                Frame::new()
                    .fill(theme::surface())
                    .inner_margin(13)
                    .corner_radius(13)
                    .show(ui, |ui| {
                        if self.edit_commands {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                let mut favorite = self.settings.favorites.iter().any(|k| k == key);
                                if ui.checkbox(&mut favorite, tr(lang, "Favorito")).changed() {
                                    self.settings.favorites.retain(|k| k != key);
                                    if favorite {
                                        self.settings.favorites.push(key.to_owned());
                                    }
                                    self.settings_dirty = true;
                                }
                                ui.label(text);
                                if key != "Para" {
                                    let phrase =
                                        self.settings.aliases.entry(key.to_owned()).or_default();
                                    self.settings_dirty |= ui
                                        .add(
                                            egui::TextEdit::singleline(phrase)
                                                .hint_text(tr(lang, "Frase alternativa"))
                                                .desired_width(220.),
                                        )
                                        .changed();
                                }
                            });
                            return;
                        }
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [108., 30.],
                                egui::Label::new(
                                    RichText::new(category).size(13.).color(theme::blue()),
                                ),
                            );
                            ui.label(text);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button(tr(lang, "Usar exemplo")).clicked() {
                                    self.input = text.into();
                                    self.focus_input = true;
                                    self.section = Section::Overview;
                                }
                            });
                        });
                    });
            }
            if !found {
                ui.label(tr(lang, "Nenhum comando encontrado."));
            }
        });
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
                    if self.focus_input {
                        response.request_focus();
                        self.focus_input = false;
                    }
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
                            .fill(theme::primary())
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

    fn history_rows(&self, ui: &mut egui::Ui, count: usize) {
        let lang = &self.settings.locale;
        if self.logs.is_empty() {
            ui.label(tr(
                lang,
                if self.settings.history {
                    "Ainda não há atividade."
                } else {
                    "O histórico está desativado."
                },
            ));
            return;
        }
        Frame::new()
            .fill(theme::surface())
            .corner_radius(14)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                for (i, entry) in self.logs.iter().rev().take(count).enumerate() {
                    if i > 0 {
                        ui.separator();
                    }
                    let text = entry
                        .strip_prefix("Comando: ")
                        .map(|s| format!("{} · {s}", tr(lang, "Comando")))
                        .unwrap_or_else(|| tr(lang, entry).to_string());
                    ui.horizontal(|ui| {
                        ui.colored_label(theme::blue(), "•");
                        ui.label(text);
                    });
                }
            });
    }
    fn activity_page(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(tr(&self.settings.locale, "Nesta sessão"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled(
                        !self.logs.is_empty(),
                        egui::Button::new(tr(&self.settings.locale, "Limpar histórico")),
                    )
                    .clicked()
                {
                    self.logs.clear();
                    self.response.clear();
                    self.transcript.clear();
                }
            });
        });
        egui::ScrollArea::vertical().show(ui, |ui| self.history_rows(ui, 80));
    }
    fn apply_voice(&mut self) {
        self.active_phrase = self.settings.phrase.clone();
        self.wake_at_start = self.settings.wake;
        let _ = self
            .runtime
            .commands
            .send(UserCommand::VoicePreferences(Box::new(
                self.settings.clone(),
            )));
    }
    fn settings_page(&mut self, ui: &mut egui::Ui) {
        let locale = self.settings.locale.clone();
        let t = |key: &'static str| tr(&locale, key);
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            for (index, key) in ["Voz e atalhos", "Modelos", "IA", "Idiomas", "Preferências"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(
                    &mut self.tab,
                    index,
                    if *key == "IA" && locale != "pt-PT" && locale != "es" && locale != "fr" {
                        if locale == "de" { "KI" } else { "AI" }
                    } else {
                        t(key)
                    },
                );
            }
        });
        ui.add_space(6.);
        let mut refresh_input_devices = false;
        let input_devices = self.input_devices.clone();
        egui::ScrollArea::vertical()
            .id_salt(("settings",self.tab))
            .max_height((ui.available_height() - 108.0).max(190.0))
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                if self.tab<=1{Frame::new()
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0, theme::border()))
                    .corner_radius(16)
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        if self.tab==0{
                        ui.label(RichText::new(crate::i18n::tr(&self.settings.locale,"ENTRADA DE VOZ")).size(11.0).strong().color(theme::muted()));
                        ui.add_space(8.0);
                        changed|=ui.checkbox(&mut self.settings.ptt_enabled,t("Premir para falar")).changed();
                        ui.horizontal_wrapped(|ui|{
                            ui.label(t("Falar"));
                            changed|=ui.add(egui::TextEdit::singleline(&mut self.settings.ptt).desired_width(125.)).changed();
                            ui.label(t("Parar tudo"));
                            changed|=ui.add(egui::TextEdit::singleline(&mut self.settings.emergency).desired_width(125.)).changed();
                        });
                        ui.label(t("Exemplos · RightCtrl, F8, Ctrl+Shift+K, Alt+Space. Evita atalhos de outras aplicações."));
                        if !avc_speech::valid_pair(&self.settings.ptt,&self.settings.emergency){ui.colored_label(theme::red(),t("Atalhos em conflito ou inválidos"));}
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(t("Microfone")).size(12.0).color(theme::muted()));
                            let selected = if self.settings.input_device.is_empty() {
                                t("Predefinição do Windows").to_owned()
                            } else {
                                self.settings.input_device.clone()
                            };
                            egui::ComboBox::from_id_salt("avc_input_device")
                                .selected_text(selected)
                                .show_ui(ui, |ui| {
                                    changed |= ui.selectable_value(
                                        &mut self.settings.input_device,
                                        String::new(),
                                        t("Predefinição do Windows"),
                                    ).changed();
                                    for device in &input_devices {
                                        changed |= ui.selectable_value(
                                            &mut self.settings.input_device,
                                            device.clone(),
                                            device,
                                        ).changed();
                                    }
                                });
                            if ui.small_button(t("Atualizar")).clicked() {
                                refresh_input_devices = true;
                            }
                        });
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(t("Threads de processamento")).size(12.0).color(theme::muted()));
                            changed |= ui.add(
                                egui::Slider::new(&mut self.settings.speech_threads, 1..=16)
                                    .suffix(" threads"),
                            ).changed();
                        });
                        if let Some((session,_))=&self.mic{
                            ui.add(egui::ProgressBar::new(session.peak().sqrt().min(1.)).text("Nível do microfone"));
                            if ui.button(t("Terminar teste")).clicked(){self.mic=None}
                        }else if ui.button(t("Testar microfone · 5 segundos")).clicked(){
                            match avc_speech::CaptureSession::start(&self.settings.input_device){
                                Ok(s)=>self.mic=Some((s,std::time::Instant::now())),
                                Err(e)=>self.settings_notice=Some(e.to_string())
                            }
                        }
                        ui.separator();
                        ui.label(RichText::new(t("Ativação por voz")).strong().color(theme::text()).size(17.));
                        changed|=ui.checkbox(&mut self.settings.wake,t("Escuta local contínua ao iniciar")).changed();
                        ui.label(t("O microfone fica aberto. Diz a frase e o pedido sem pausa. Só o pedido após a frase pode seguir para a IA. Usa a tecla de emergência para desligar."));
                        ui.horizontal_wrapped(|ui|{
                            ui.label(t("Frase de ativação"));
                            changed|=ui.text_edit_singleline(&mut self.settings.phrase).changed();
                            ui.label(t("Sensibilidade"));
                            changed|=ui.add(egui::Slider::new(&mut self.settings.sensitivity,1..=100)).changed();
                        });
                        if self.settings.wake&&!crate::activation::valid(&self.settings.phrase){ui.colored_label(theme::red(),t("Escolhe uma frase de ativação com 3 a 60 caracteres."));}
                        }else{
                        ui.label(t("Usa o mesmo modelo Whisper para todos os idiomas."));
                        ui.label(RichText::new(t("Whisper local")).strong().color(theme::text()));
                        ui.label(t("Tiny usa menos memória. Small privilegia a precisão. Depois da instalação funciona sem Internet."));
                        let dir=self.settings_path.parent().unwrap().parent().unwrap().join("models");
                        if avc_speech::inesc::available()&&ui.radio_value(&mut self.settings.speech_model,avc_speech::inesc::MODEL.into(),"INESC-ID · Português (Portugal) · 1.56 GB").changed(){self.settings.speech_language="pt".into();changed=true;}
                        for (i,(name,size,_)) in crate::models::MODELS.into_iter().enumerate(){
                            ui.horizontal_wrapped(|ui|{
                                changed|=ui.radio_value(&mut self.settings.speech_model,name.into(),format!("{} · {} MB",name.trim_start_matches("ggml-").trim_end_matches(".bin"),size/1000000)).changed();
                                let path=dir.join(name);
                                if path.metadata().is_ok_and(|m|m.len()==size){ui.colored_label(theme::green(),t("Instalado"));}
                                else if self.download.is_none()&&ui.button(if path.with_extension("part").exists(){t("Retomar")}else{t("Transferir")}).clicked(){
                                    self.download=Some(crate::models::Download::start(dir.clone(),i));
                                }
                            });
                        }
                        if let Some(dl)=&self.download&&dl.ui(ui,&locale){self.settings_notice=self.download.take().map(|d|d.finish());}
                    }
                    });}

                if self.tab==2{
                Frame::new()
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0, theme::border()))
                    .corner_radius(16)
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.label(RichText::new(crate::i18n::tr(&self.settings.locale,"INTELIGÊNCIA ARTIFICIAL")).size(11.0).strong().color(theme::muted()));
                        ui.add_space(8.0);
                        changed |= ui.checkbox(&mut self.settings.ai_enabled, t("Ativar interpretação por IA")).changed();
                        changed|=ui.add_enabled(self.settings.ai_enabled,egui::Checkbox::new(&mut self.settings.ai_first,t("Consultar a IA primeiro, mesmo nos comandos locais (pode ter custos)"))).changed();
                        changed|=ui.checkbox(&mut self.settings.speak,t("Ler respostas informativas com a voz do Windows")).changed();
                        changed|=ui.checkbox(&mut self.settings.clarify,t("Pedir esclarecimentos se houver dúvidas")).changed();
                        ui.label(t("Serviços remotos recebem o texto e a aplicação ativa e podem ter custos. Modelos sugeridos sujeitos a disponibilidade."));
                        ui.horizontal_wrapped(|ui|{
                            for (name,url,model) in [
                                ("DeepSeek","https://api.deepseek.com","deepseek-flash"),
                                ("OpenAI","https://api.openai.com/v1","gpt-4o-mini"),
                                ("Anthropic","https://api.anthropic.com/v1","claude-sonnet-4-5"),
                                ("Gemini","https://generativelanguage.googleapis.com/v1beta/openai","gemini-2.5-flash"),
                                ("OpenRouter","https://openrouter.ai/api/v1","openai/gpt-4o-mini"),
                                ("Ollama · local","http://127.0.0.1:11434/v1","llama3.2"),
                                ("LM Studio · local","http://127.0.0.1:1234/v1","local-model"),
                            ]{
                                if ui.selectable_label(self.settings.ai_base_url==url,name).clicked(){
                                    self.settings.vision=false;self.catalog.reset();self.settings.ai_base_url=url.into();
                                    self.settings.ai_model=model.into();
                                    self.key.clear();
                                    changed=true;
                                }
                            }
                        });
                        ui.label(t("Modelo · indica o identificador disponível no serviço"));
                        changed|=self.catalog.show(ui,&mut self.settings);
                        ui.label(t("Endereço do fornecedor"));
                        if ui.add(egui::TextEdit::singleline(&mut self.settings.ai_base_url).desired_width(f32::INFINITY)).changed(){self.settings.vision=false;self.catalog.reset();self.key.clear();changed=true;}
                        ui.label(t("A chave é guardada no Windows para este endereço. O teste envia uma frase curta e pode ter custos."));
                        ui.horizontal_wrapped(|ui|{
                            ui.add(egui::TextEdit::singleline(&mut self.key).password(true).hint_text("Nova chave API").desired_width(160.));
                            if ui.add_enabled(!self.key.is_empty(),egui::Button::new(t("Guardar chave"))).clicked(){
                                self.settings_notice=Some(crate::vault::update(&self.settings.ai_base_url,Some(&self.key)).map_or_else(|e|e,|_|"Chave guardada.".into()));
                                self.key.clear();self.catalog.reset();let _=self.runtime.commands.send(UserCommand::ReloadKey);
                            }
                            if ui.button(t("Remover chave")).clicked(){
                                self.catalog.reset();self.settings_notice=Some(crate::vault::update(&self.settings.ai_base_url,None).map_or_else(|e|e,|_|"Chave removida.".into()));let _=self.runtime.commands.send(UserCommand::ReloadKey);
                            }
                            if self.test.is_some(){ui.spinner();}
                            else if ui.add_enabled(self.key.is_empty(),egui::Button::new(t("Testar ligação"))).clicked(){
                                let settings=self.settings.clone();
                                self.test=Some(std::thread::spawn(move||{
                                    use avc_core::IntentProvider;
                                    crate::vault::client(&settings.ai_base_url,&settings.ai_model,220).and_then(|client|client.interpret("Aumenta o volume",&Default::default())).map_or_else(|e|e,|_|"Ligação validada. Nenhuma ação executada.".into())
                                }));
                            }
                        });
                    });}

                if self.tab==4{
                Frame::new()
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0, theme::border()))
                    .corner_radius(16)
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.label(RichText::new(t("Aparência")).size(18.).color(theme::text()));
                        changed|=ui.checkbox(&mut self.settings.dark,t("Modo escuro")).changed();
                        ui.horizontal_wrapped(|ui|{
                            ui.label(t("Cor de destaque"));
                            for (id,label) in [("blue","Azul"),("violet","Violeta"),("green","Verde")]{
                                changed|=ui.selectable_value(&mut self.settings.accent,id.into(),t(label)).changed();
                            }
                        });
                        changed|=ui.checkbox(&mut self.settings.feedback,t("Indicador flutuante")).changed();
                        ui.horizontal_wrapped(|ui|{
                            ui.label(t("Canto"));
                            let corners = ["Inferior direito", "Inferior esquerdo", "Superior direito", "Superior esquerdo"];
                            egui::ComboBox::from_id_salt("feedback_corner")
                                .selected_text(t(corners[self.settings.corner.min(3) as usize]))
                                .width(164.)
                                .show_ui(ui, |ui| {
                                    for (i,key) in corners.into_iter().enumerate() {
                                        changed |= ui.selectable_value(&mut self.settings.corner,i as u8,t(key)).changed();
                                    }
                                });
                            changed|=ui.add(egui::Slider::new(&mut self.settings.seconds,1..=8).suffix(" s")).changed();
                            if ui.button(t("Pré-visualizar")).clicked(){self.signal(State::Done);}
                        });
                        changed|=ui.checkbox(&mut self.settings.motion,t("Animar a onda sonora")).changed();
                        changed|=ui.checkbox(&mut self.settings.suggestions,t("Mostrar sugestões")).changed();
                        if ui.checkbox(&mut self.settings.history,t("Manter histórico nesta sessão")).changed(){
                            changed=true;
                            if !self.settings.history{self.logs.clear();self.transcript.clear();self.response.clear();}
                        }
                        ui.separator();
                        ui.set_min_width(ui.available_width()); ui.label(RichText::new(crate::i18n::tr(&self.settings.locale,"COMPORTAMENTO")).size(11.0).strong().color(theme::muted()));
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(t("Navegador predefinido")).size(12.0).color(theme::muted()));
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
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(t("Limite de ações por pedido")).size(12.0).color(theme::muted()));
                            changed |= ui.add(
                                egui::Slider::new(&mut self.settings.max_actions, 1..=24)
                                    .suffix(format!(" {}",t("Ações"))),
                            ).changed();
                        });
                        changed |= ui.checkbox(
                            &mut self.settings.start_minimized,
                            t("Iniciar minimizado"),
                        ).changed();
                        ui.label(RichText::new(t("A confirmação de ações sensíveis permanece sempre ativa.")).size(11.5).color(theme::muted()));
                    });

                ui.add_space(10.0);
                Frame::new()
                    .fill(theme::surface_soft())
                    .corner_radius(14)
                    .inner_margin(14)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width()); ui.label(RichText::new(crate::i18n::tr(&self.settings.locale,"PRIVACIDADE")).size(11.0).strong().color(theme::muted()));
                        ui.add_space(5.0);
                        ui.label(RichText::new(t("Pesquisa externa: desativada")).size(12.0).color(theme::text()));
                        ui.label(RichText::new(t("Telemetria: desativada")).size(12.0).color(theme::text()));
                        ui.label(RichText::new(t("Retenção de áudio: desativada")).size(12.0).color(theme::text()));
                        ui.label(RichText::new(t("Controlo remoto: desativado por predefinição")).size(12.0).color(theme::text()));
                    });
                }
                if self.tab==3{
                    Frame::new().fill(theme::surface()).corner_radius(16.).inner_margin(20).show(ui,|ui|{
                        ui.set_min_width(ui.available_width());
                        ui.label(RichText::new(t("Idioma da interface")).size(18.).color(theme::text()));
                        ui.horizontal_wrapped(|ui|{
                            for (id,label) in [("pt-PT","Português"),("en","English"),("es","Español")].into_iter().chain(crate::i18n::EXTRA){
                                if matches!(id,"pt-PT"|"en"|"es")||crate::i18n::installed(id){
                                    changed|=ui.selectable_value(&mut self.settings.locale,id.into(),label).changed();
                                }
                            }
                        });
                        ui.separator();
                        ui.label(RichText::new(t("Pacotes de idioma")).size(18.).color(theme::text()));
                        for (id,name) in crate::i18n::EXTRA{
                            ui.horizontal_wrapped(|ui|{
                                ui.add_sized([115.,32.],egui::Label::new(name));
                                if crate::i18n::installed(id){ui.colored_label(theme::green(),t("Instalado"));}
                                else if self.language_job.is_some(){ui.spinner();}
                                else if ui.button(t("Transferir")).clicked(){
                                    let dir=self.settings_path.parent().unwrap().parent().unwrap().join("languages");
                                    self.language_job=Some(std::thread::spawn(move||crate::i18n::download(&dir,id).is_ok()));
                                }
                            });
                        }
                        ui.separator();
                        ui.label(t("Idioma de reconhecimento"));
                        ui.horizontal_wrapped(|ui|{
                            for (code,label) in [("auto",t("Deteção automática")),("pt","Português"),("en","English"),("es","Español"),("fr","Français"),("de","Deutsch")]{
                                changed|=ui.selectable_value(&mut self.settings.speech_language,code.into(),label).changed();
                            }
                        });
                        ui.label(t("Usa o mesmo modelo Whisper para todos os idiomas."));
                    });
                }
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
                egui::Button::new(
                    RichText::new(crate::i18n::tr(&self.settings.locale, "Guardar definições"))
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(theme::primary())
                .corner_radius(10),
            );
            if save.clicked() {
                match self.settings.save(&self.settings_path) {
                    Ok(()) => {
                        self.settings_dirty = false;
                        self.apply_voice();
                        self.settings_notice =
                            Some(t("Definições guardadas. A IA foi atualizada.").into());
                    }
                    Err(error) => self.settings_notice = Some(format!("Erro ao guardar: {error}")),
                }
            }
            if self.settings_dirty {
                ui.label(
                    RichText::new(t("Existem alterações por guardar."))
                        .size(11.5)
                        .color(theme::amber()),
                );
            }
        });
        if let Some(notice) = &self.settings_notice {
            let color = if notice.starts_with("Erro ao guardar:")
                || notice.contains("falhou")
                || notice.starts_with("Não")
            {
                theme::red()
            } else {
                theme::green()
            };
            ui.label(RichText::new(tr(&locale, notice)).size(12.0).color(color));
        }
        ui.label(
            RichText::new(t(
                "Reinicia para alterar o microfone, o modelo de voz ou os atalhos.",
            ))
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
        self.poll_events(ui.ctx());
        if self.language_job.as_ref().is_some_and(|j| j.is_finished()) {
            let success = self.language_job.take().unwrap().join().unwrap_or(false);
            self.settings_notice = Some(
                if success {
                    "Instalado"
                } else {
                    "Transferência falhou."
                }
                .into(),
            );
        }
        if self.mic.as_ref().is_some_and(|(_, time)| {
            time.elapsed() > Duration::from_secs(5)
                || self.section != Section::Settings
                || self.tab != 0
        }) {
            self.mic = None;
        }
        if self.test.as_ref().is_some_and(|test| test.is_finished()) {
            self.settings_notice = self.test.take().and_then(|t| t.join().ok());
        }
        let dark = self.settings.dark;
        if theme::accent(&self.settings.accent) || theme::dark() != dark {
            theme::set_dark(dark);
            theme::apply(ui.ctx());
        }

        let ctx = ui.ctx().clone();
        egui::Panel::left("avc_sidebar")
            .default_size(220.0)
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
                    Section::Commands => self.library(content_ui),
                    Section::Activity => self.activity_page(content_ui),
                    Section::Settings => self.settings_page(content_ui),
                }
            });
        if let Some(preview) = &self.preview
            && !preview.show(&ctx, &self.settings)
        {
            self.preview = None;
            self.signal(State::Busy);
        }
        let popup = self
            .confirmation
            .clone()
            .map(|m| ("Confirmação".to_string(), m))
            .or_else(|| self.question.clone().map(|m| ("Pergunta".to_string(), m)));
        if self
            .indicator
            .as_ref()
            .is_some_and(|i| !i.active(self.settings.seconds))
        {
            self.indicator = None;
        }
        if self.settings.feedback
            && let Some(i) = &self.indicator
        {
            i.draw(&ctx, &self.settings, self.level);
        }
        if let Some((title, text)) = popup
            && !self.recording
        {
            let mut open = true;
            let size = crate::overlay::screen(&ctx);
            let viewport = egui::ViewportBuilder::default()
                .with_title("AVC · Assistente")
                .with_inner_size([368., 150.])
                .with_position(crate::feedback::position(
                    self.settings.corner,
                    size,
                    egui::vec2(368., 150.),
                ))
                .with_decorations(false)
                .with_resizable(false)
                .with_active(false)
                .with_always_on_top();
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("notice"),
                viewport,
                |ui, _| {
                    if ui.input(|i| {
                        i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)
                    }) {
                        open = false;
                    }
                    egui::CentralPanel::default()
                        .frame(
                            Frame::new()
                                .fill(theme::surface())
                                .stroke(Stroke::new(1., theme::border()))
                                .inner_margin(10),
                        )
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.colored_label(
                                    theme::blue(),
                                    RichText::new(tr(&self.settings.locale, &title)).strong(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.button(tr(&self.settings.locale, "Fechar")).clicked() {
                                        open = false;
                                    }
                                });
                            });
                            egui::ScrollArea::vertical().max_height(52.).show(ui, |ui| {
                                ui.label(tr(&self.settings.locale, &text));
                            });
                            if self.confirmation.is_some()
                                && ui
                                    .button(tr(&self.settings.locale, "Confirmar ação"))
                                    .clicked()
                            {
                                let _ = self.runtime.commands.send(UserCommand::Confirm);
                                self.confirmation = None;
                            }
                            if self.question.is_some() {
                                ui.horizontal(|ui| {
                                    let response = ui.add(
                                        egui::TextEdit::singleline(&mut self.reply)
                                            .hint_text(tr(&self.settings.locale, "Resposta…"))
                                            .desired_width(225.),
                                    );
                                    if ui.button(tr(&self.settings.locale, "Enviar")).clicked()
                                        || response.lost_focus()
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                    {
                                        let text = std::mem::take(&mut self.reply);
                                        self.send_text(text);
                                    }
                                });
                            }
                        });
                },
            );
            if !open {
                if self.question.is_some() || self.confirmation.is_some() {
                    let _ = self.runtime.commands.send(UserCommand::Dismiss);
                }
                self.indicator = None;
            }
        }
        if let Some(grid) = &self.grid {
            if grid.valid() {
                grid.draw(&ctx);
            } else {
                self.grid = None;
            }
        }
        ctx.request_repaint_after(Duration::from_millis(if self.recording { 32 } else { 90 }));
    }
}
