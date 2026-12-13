use crate::{i18n::tr, settings::AppSettings};
use avc_provider::ModelInfo;
type Load = std::thread::JoinHandle<Result<Vec<ModelInfo>, String>>;
#[derive(Default)]
pub struct Catalog {
    items: Vec<ModelInfo>,
    job: Option<Load>,
    error: Option<String>,
    queried: bool,
    search: String,
}
impl Catalog {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn show(&mut self, ui: &mut egui::Ui, settings: &mut AppSettings) -> bool {
        let lang = &settings.locale;
        let t = |key: &'static str| tr(lang, key);
        let mut changed = false;
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            match self
                .job
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err("HTTP".into()))
            {
                Ok(items) => self.items = items,
                Err(reason) => self.error = Some(reason),
            }
        }
        let url = settings.ai_base_url.trim().trim_end_matches('/');
        let preset = matches!(
            url,
            "https://api.deepseek.com"
                | "https://api.openai.com/v1"
                | "https://api.anthropic.com/v1"
                | "https://generativelanguage.googleapis.com/v1beta/openai"
                | "https://openrouter.ai/api/v1"
                | "http://127.0.0.1:11434/v1"
                | "http://127.0.0.1:1234/v1"
        );
        ui.horizontal_wrapped(|ui| {
            if !self.items.is_empty() {
                egui::ComboBox::from_id_salt("provider_models")
                    .width(275.)
                    .selected_text(&settings.ai_model)
                    .show_ui(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.search)
                                .hint_text(t("Procurar modelos")),
                        );
                        for item in &self.items {
                            if !item.id.to_lowercase().contains(&self.search.to_lowercase()) {
                                continue;
                            }
                            let label = if item.vision == Some(true) {
                                format!("{} · {}", item.id, t("Visão"))
                            } else {
                                item.id.clone()
                            };
                            if ui
                                .selectable_value(&mut settings.ai_model, item.id.clone(), label)
                                .changed()
                            {
                                changed = true;
                                settings.vision = false;
                            }
                        }
                    });
            } else if ui.text_edit_singleline(&mut settings.ai_model).changed() {
                changed = true;
                settings.vision = false;
            }
            if self.job.is_some() {
                ui.spinner();
                ui.label(t("A consultar…"));
            } else if ui.button(t("Atualizar")).clicked() || (!self.queried && preset) {
                self.queried = true;
                self.error = None;
                self.search.clear();
                let base = url.to_owned();
                self.job = Some(std::thread::spawn(move || {
                    crate::vault::client(&base, "catalog", 1)?.models()
                }));
            }
        });
        if let Some(reason) = &self.error {
            ui.small(format!(
                "{} · {}",
                reason,
                t("Escreve o modelo manualmente.")
            ));
        }
        if !self.items.is_empty() {
            ui.collapsing(t("Escreve o modelo manualmente."), |ui| {
                if ui.text_edit_singleline(&mut settings.ai_model).changed() {
                    changed = true;
                    settings.vision = false;
                }
            });
        }
        let vision = self
            .items
            .iter()
            .find(|m| m.id == settings.ai_model)
            .and_then(|m| m.vision)
            .or_else(|| avc_provider::known_vision(url, &settings.ai_model).then_some(true));
        ui.horizontal_wrapped(|ui| {
            ui.label(t(match vision {
                Some(true) => "Visão",
                Some(false) => "Apenas texto",
                None => "Visão não confirmada",
            }));
            if vision == Some(false) && settings.vision {
                settings.vision = false;
                changed = true;
            }
            changed |= ui
                .add_enabled(
                    vision != Some(false),
                    egui::Checkbox::new(
                        &mut settings.vision,
                        t("Permitir pedidos de imagem com pré-visualização"),
                    ),
                )
                .changed();
        });
        changed
    }
}
