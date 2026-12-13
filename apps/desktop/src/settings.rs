use std::{fs, path::Path};

use toml::Value;

const DEFAULT_CONFIG: &str = include_str!("../../../config/default.toml");

#[derive(Clone, Debug)]
pub struct AppSettings {
    pub favorites: Vec<String>,
    pub aliases: std::collections::BTreeMap<String, String>,
    pub corner: u8,
    pub seconds: u8,
    pub feedback: bool,
    pub vision: bool,
    pub ptt: String,
    pub emergency: String,
    pub speech_model: String,
    pub ptt_enabled: bool,
    pub dark: bool,
    pub speak: bool,
    pub clarify: bool,
    pub locale: String,
    pub wake: bool,
    pub phrase: String,
    pub sensitivity: u8,
    pub accent: String,
    pub motion: bool,
    pub history: bool,
    pub suggestions: bool,
    pub start_minimized: bool,
    pub input_device: String,
    pub speech_language: String,
    pub speech_threads: u8,
    pub ai_enabled: bool,
    pub ai_first: bool,
    pub ai_model: String,
    pub ai_base_url: String,
    pub default_browser: String,
    pub max_actions: u8,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            favorites: Vec::new(),
            aliases: Default::default(),
            corner: 0,
            seconds: 2,
            feedback: true,
            vision: false,
            ptt: "RightCtrl".into(),
            emergency: "F12".into(),
            speech_model: "ggml-small.bin".into(),
            ptt_enabled: true,
            dark: false,
            speak: false,
            clarify: true,
            locale: "pt-PT".into(),
            wake: false,
            phrase: "Olá Atlas".into(),
            sensitivity: 55,
            accent: "blue".into(),
            motion: true,
            history: true,
            suggestions: true,
            start_minimized: false,
            input_device: String::new(),
            speech_language: "pt".into(),
            speech_threads: 6,
            ai_enabled: false,
            ai_first: false,
            ai_model: "deepseek-flash".into(),
            ai_base_url: "https://api.deepseek.com".into(),
            default_browser: "brave".into(),
            max_actions: 12,
        }
    }
}

impl AppSettings {
    pub fn load(path: &Path) -> Self {
        let document = fs::read_to_string(path)
            .ok()
            .and_then(|raw| toml::from_str::<Value>(&raw).ok())
            .or_else(|| toml::from_str::<Value>(DEFAULT_CONFIG).ok());

        document
            .as_ref()
            .map(Self::from_document)
            .unwrap_or_default()
    }

    fn from_document(document: &Value) -> Self {
        let defaults = Self::default();
        Self {
            favorites: read_value(document, "ui", "favorites")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
            aliases: read_value(document, "commands", "aliases")
                .and_then(Value::as_table)
                .into_iter()
                .flatten()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned())))
                .collect(),
            corner: read_integer(document, "ui", "corner")
                .unwrap_or(0)
                .clamp(0, 3) as u8,
            seconds: read_integer(document, "ui", "seconds")
                .unwrap_or(2)
                .clamp(1, 8) as u8,
            feedback: read_bool(document, "ui", "feedback").unwrap_or(true),
            vision: read_bool(document, "ai", "vision").unwrap_or(false),
            ptt: read_string(document, "audio", "push_to_talk_key").unwrap_or(defaults.ptt),
            emergency: read_string(document, "audio", "emergency").unwrap_or(defaults.emergency),
            speech_model: read_string(document, "speech", "model").unwrap_or(defaults.speech_model),
            ptt_enabled: read_bool(document, "audio", "ptt_enabled")
                .unwrap_or(defaults.ptt_enabled),
            dark: read_bool(document, "ui", "dark").unwrap_or(defaults.dark),
            speak: read_bool(document, "ai", "speak").unwrap_or(defaults.speak),
            clarify: read_bool(document, "ai", "clarify").unwrap_or(defaults.clarify),
            locale: read_string(document, "ui", "locale").unwrap_or(defaults.locale),
            wake: read_bool(document, "audio", "wake").unwrap_or(defaults.wake),
            phrase: read_string(document, "audio", "phrase").unwrap_or(defaults.phrase),
            sensitivity: read_integer(document, "audio", "sensitivity")
                .unwrap_or(55)
                .clamp(1, 100) as u8,
            accent: read_string(document, "ui", "accent").unwrap_or(defaults.accent),
            motion: read_bool(document, "ui", "motion").unwrap_or(defaults.motion),
            history: read_bool(document, "ui", "history").unwrap_or(defaults.history),
            suggestions: read_bool(document, "ui", "suggestions").unwrap_or(defaults.suggestions),
            start_minimized: read_bool(document, "app", "start_minimized")
                .unwrap_or(defaults.start_minimized),
            input_device: read_string(document, "audio", "input_device")
                .unwrap_or(defaults.input_device),
            speech_language: read_string(document, "speech", "language")
                .unwrap_or(defaults.speech_language),
            speech_threads: read_integer(document, "speech", "threads")
                .unwrap_or(defaults.speech_threads as i64)
                .clamp(1, 16) as u8,
            ai_first: read_bool(document, "ai", "prefer_provider").unwrap_or(false),
            ai_enabled: read_bool(document, "ai", "enabled").unwrap_or(defaults.ai_enabled),
            ai_model: read_string(document, "ai", "model").unwrap_or(defaults.ai_model),
            ai_base_url: read_string(document, "ai", "base_url").unwrap_or(defaults.ai_base_url),
            default_browser: read_string(document, "browser", "default")
                .unwrap_or(defaults.default_browser),
            max_actions: read_integer(document, "agent", "max_actions")
                .unwrap_or(defaults.max_actions as i64)
                .clamp(1, 24) as u8,
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        let mut document = if path.exists() {
            let raw = fs::read_to_string(path)
                .map_err(|error| format!("Não foi possível ler as definições atuais: {error}"))?;
            toml::from_str::<Value>(&raw).map_err(|error| {
                format!("O ficheiro de definições contém TOML inválido: {error}")
            })?
        } else {
            toml::from_str::<Value>(DEFAULT_CONFIG)
                .map_err(|error| format!("As definições predefinidas são inválidas: {error}"))?
        };

        set_value(
            &mut document,
            "app",
            "start_minimized",
            Value::Boolean(self.start_minimized),
        )?;
        set_value(
            &mut document,
            "audio",
            "input_device",
            Value::String(self.input_device.clone()),
        )?;
        set_value(
            &mut document,
            "speech",
            "language",
            Value::String(self.speech_language.clone()),
        )?;
        set_value(
            &mut document,
            "speech",
            "threads",
            Value::Integer(self.speech_threads.clamp(1, 16) as i64),
        )?;
        set_value(
            &mut document,
            "ai",
            "enabled",
            Value::Boolean(self.ai_enabled),
        )?;
        set_value(
            &mut document,
            "ai",
            "model",
            Value::String(self.ai_model.trim().to_owned()),
        )?;
        set_value(
            &mut document,
            "ai",
            "base_url",
            Value::String(self.ai_base_url.trim().trim_end_matches('/').to_owned()),
        )?;
        set_value(
            &mut document,
            "browser",
            "default",
            Value::String(self.default_browser.clone()),
        )?;
        set_value(
            &mut document,
            "agent",
            "max_actions",
            Value::Integer(self.max_actions.clamp(1, 24) as i64),
        )?;

        set_value(
            &mut document,
            "audio",
            "push_to_talk_key",
            Value::String(self.ptt.clone()),
        )?;
        set_value(
            &mut document,
            "audio",
            "emergency",
            Value::String(self.emergency.clone()),
        )?;
        set_value(
            &mut document,
            "speech",
            "model",
            Value::String(self.speech_model.clone()),
        )?;
        set_value(
            &mut document,
            "audio",
            "ptt_enabled",
            Value::Boolean(self.ptt_enabled),
        )?;
        set_value(&mut document, "ui", "dark", Value::Boolean(self.dark))?;
        set_value(&mut document, "ai", "speak", Value::Boolean(self.speak))?;
        set_value(&mut document, "ai", "clarify", Value::Boolean(self.clarify))?;
        set_value(
            &mut document,
            "ui",
            "locale",
            Value::String(self.locale.clone()),
        )?;
        set_value(&mut document, "audio", "wake", Value::Boolean(self.wake))?;
        set_value(
            &mut document,
            "audio",
            "phrase",
            Value::String(self.phrase.clone()),
        )?;
        set_value(
            &mut document,
            "audio",
            "sensitivity",
            Value::Integer(self.sensitivity as i64),
        )?;
        set_value(
            &mut document,
            "ui",
            "accent",
            Value::String(self.accent.clone()),
        )?;
        set_value(&mut document, "ui", "motion", Value::Boolean(self.motion))?;
        set_value(&mut document, "ui", "history", Value::Boolean(self.history))?;
        set_value(
            &mut document,
            "ui",
            "suggestions",
            Value::Boolean(self.suggestions),
        )?;
        set_value(
            &mut document,
            "ui",
            "favorites",
            Value::Array(self.favorites.iter().cloned().map(Value::String).collect()),
        )?;
        set_value(
            &mut document,
            "commands",
            "aliases",
            Value::Table(
                self.aliases
                    .iter()
                    .filter(|(_, v)| !v.trim().is_empty())
                    .map(|(k, v)| (k.clone(), Value::String(v.trim().to_owned())))
                    .collect(),
            ),
        )?;
        set_value(
            &mut document,
            "ui",
            "corner",
            Value::Integer(self.corner.into()),
        )?;
        set_value(
            &mut document,
            "ui",
            "seconds",
            Value::Integer(self.seconds.into()),
        )?;
        set_value(
            &mut document,
            "ui",
            "feedback",
            Value::Boolean(self.feedback),
        )?;
        set_value(
            &mut document,
            "ai",
            "prefer_provider",
            Value::Boolean(self.ai_first),
        )?;
        set_value(&mut document, "ai", "vision", Value::Boolean(self.vision))?;
        let serialized = toml::to_string_pretty(&document)
            .map_err(|error| format!("Não foi possível serializar as definições: {error}"))?;
        let parent = path
            .parent()
            .ok_or_else(|| "O caminho das definições não é válido.".to_owned())?;
        fs::create_dir_all(parent)
            .map_err(|error| format!("Não foi possível criar a pasta das definições: {error}"))?;

        let temporary = path.with_extension("toml.tmp");
        let backup = path.with_extension("toml.bak");
        fs::write(&temporary, serialized)
            .map_err(|error| format!("Não foi possível guardar o ficheiro temporário: {error}"))?;

        if path.exists() {
            let _ = fs::remove_file(&backup);
            if let Err(error) = fs::rename(path, &backup) {
                let _ = fs::remove_file(&temporary);
                return Err(format!(
                    "Não foi possível preparar a substituição das definições: {error}"
                ));
            }
        }

        if let Err(error) = fs::rename(&temporary, path) {
            if backup.exists() {
                let _ = fs::rename(&backup, path);
            }
            let _ = fs::remove_file(&temporary);
            return Err(format!(
                "Não foi possível finalizar a gravação das definições: {error}"
            ));
        }

        if backup.exists() {
            let _ = fs::remove_file(backup);
        }
        Ok(())
    }

    pub fn valid_aliases(&self) -> bool {
        let mut used = std::collections::HashSet::new();
        self.aliases.iter().all(|(source, alias)| {
            if alias.trim().is_empty() {
                return true;
            }
            let key = avc_core::normalize_command(alias);
            let name = key.trim_end_matches('.');
            name.chars().count() >= 3
                && name.len() <= 120
                && source != "Para"
                && crate::i18n::examples("pt-PT").any(|(_, s)| s == source)
                && !matches!(
                    name,
                    "sim"
                        | "nao"
                        | "yes"
                        | "confirmo"
                        | "oui"
                        | "non"
                        | "nein"
                        | "mostra a grelha"
                        | "mostrar grelha"
                        | "show grid"
                        | "mostrar cuadricula"
                )
                && avc_core::parse_local(crate::i18n::canonical(name)).is_none()
                && used.insert(name.to_owned())
        })
    }
    fn validate(&self) -> Result<(), String> {
        if self.wake && !crate::activation::valid(&self.phrase) {
            return Err("Escolhe uma frase de ativação com 3 a 60 caracteres.".into());
        }
        if !avc_speech::valid_pair(&self.ptt, &self.emergency) {
            return Err("Atalhos inválidos ou em conflito.".into());
        }
        if !self.valid_aliases() {
            return Err("Esta frase já está reservada.".into());
        }
        if self.ai_enabled {
            if self.ai_model.trim().is_empty() {
                return Err("Indica o nome do modelo de IA.".into());
            }
            let base_url = self.ai_base_url.trim().trim_end_matches('/');
            if !avc_provider::valid_endpoint(base_url) {
                return Err(
                    "O endereço do fornecedor de IA tem de usar HTTPS (exceto localhost).".into(),
                );
            }
        }
        if !["brave", "chrome", "edge", "firefox"].contains(&self.default_browser.as_str()) {
            return Err("O navegador predefinido selecionado não é suportado.".into());
        }
        Ok(())
    }
}

fn read_value<'a>(document: &'a Value, table: &str, key: &str) -> Option<&'a Value> {
    document.get(table)?.get(key)
}

fn read_string(document: &Value, table: &str, key: &str) -> Option<String> {
    read_value(document, table, key)?
        .as_str()
        .map(str::to_owned)
}

fn read_bool(document: &Value, table: &str, key: &str) -> Option<bool> {
    read_value(document, table, key)?.as_bool()
}

fn read_integer(document: &Value, table: &str, key: &str) -> Option<i64> {
    read_value(document, table, key)?.as_integer()
}

fn set_value(document: &mut Value, table: &str, key: &str, value: Value) -> Result<(), String> {
    let root = document
        .as_table_mut()
        .ok_or_else(|| "A raiz do ficheiro de definições não é uma tabela TOML.".to_owned())?;
    let section = root
        .entry(table.to_owned())
        .or_insert_with(|| Value::Table(Default::default()));
    let section = section
        .as_table_mut()
        .ok_or_else(|| format!("A secção [{table}] não é uma tabela TOML."))?;
    section.insert(key.to_owned(), value);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_defaults_from_the_application_config() {
        let settings =
            AppSettings::from_document(&toml::from_str::<Value>(DEFAULT_CONFIG).unwrap());
        assert_eq!(settings.speech_language, "pt");
        assert_eq!(settings.speech_threads, 6);
        assert_eq!(settings.default_browser, "brave");
        assert!(!settings.ai_enabled);
    }

    #[test]
    fn saves_and_reloads_user_settings() {
        let path = std::env::temp_dir().join(format!("avc-settings-{}.toml", std::process::id()));
        let settings = AppSettings {
            start_minimized: true,
            favorites: vec!["Silencia".into()],
            aliases: [("Silencia".into(), "quiet please".into())].into(),
            wake: true,
            phrase: "Hey Orbit".into(),
            sensitivity: 78,
            accent: "violet".into(),
            history: false,
            dark: true,
            ptt: "Ctrl+F8".into(),
            emergency: "F9".into(),
            speak: true,
            clarify: false,
            input_device: "Microphone test".into(),
            speech_language: "en".into(),
            speech_threads: 8,
            ai_first: true,
            ai_enabled: true,
            default_browser: "chrome".into(),
            max_actions: 18,
            ..AppSettings::default()
        };
        let existing = DEFAULT_CONFIG.replace("port = 8765", "port = 9876");
        fs::write(&path, existing).unwrap();

        settings.save(&path).unwrap();
        let loaded = AppSettings::load(&path);
        let persisted = fs::read_to_string(&path).unwrap();
        let document: Value = toml::from_str(&persisted).unwrap();
        assert_eq!(
            document
                .get("remote")
                .and_then(|section| section.get("port"))
                .and_then(Value::as_integer),
            Some(9876),
        );
        assert!(loaded.dark && loaded.speak && !loaded.clarify);
        assert_eq!(loaded.ptt, "Ctrl+F8");
        assert_eq!(loaded.emergency, "F9");
        assert!(loaded.wake && !loaded.history);
        assert_eq!(loaded.phrase, "Hey Orbit");
        assert_eq!(loaded.sensitivity, 78);
        assert_eq!(loaded.accent, "violet");
        assert_eq!(loaded.aliases, settings.aliases);
        assert_eq!(loaded.favorites, settings.favorites);
        assert!(loaded.start_minimized);
        assert_eq!(loaded.input_device, "Microphone test");
        assert_eq!(loaded.speech_language, "en");
        assert_eq!(loaded.speech_threads, 8);
        assert!(loaded.ai_enabled && loaded.ai_first);
        assert_eq!(loaded.default_browser, "chrome");
        assert_eq!(loaded.max_actions, 18);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_insecure_remote_ai_endpoints() {
        let settings = AppSettings {
            ai_enabled: true,
            ai_base_url: "http://example.com".into(),
            ..AppSettings::default()
        };
        assert!(settings.validate().is_err());
    }

    #[test]
    fn rejects_hosts_that_only_start_with_localhost_names() {
        for ai_base_url in [
            "http://localhost.attacker.test",
            "http://127.0.0.1.evil.test",
        ] {
            let settings = AppSettings {
                ai_enabled: true,
                ai_base_url: ai_base_url.into(),
                ..AppSettings::default()
            };
            assert!(settings.validate().is_err());
        }
    }
}

#[test]
fn shortcuts_cannot_redefine_stop_or_confirmation() {
    for phrase in ["PARA!", "Sim", "yes", "Aumenta o volume", "stop"] {
        let mut settings = AppSettings::default();
        settings.aliases.insert("Silencia".into(), phrase.into());
        assert!(!settings.valid_aliases());
    }
}
