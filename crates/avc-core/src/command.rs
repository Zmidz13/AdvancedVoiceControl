use crate::action::{Action, ActionPlan, Direction};

pub fn normalize_command(input: &str) -> String {
    let lower = input.to_lowercase();
    let folded: String = lower
        .chars()
        .map(|character| match character {
            'á' | 'à' | 'ã' | 'â' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect();
    folded
        .chars()
        .map(|character| {
            if character.is_alphanumeric()
                || character.is_whitespace()
                || matches!(character, ':' | '/' | '.' | '-' | '_')
            {
                character
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn contains_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| text.contains(needle))
}

fn spoken_count(text: &str, default: u8) -> u8 {
    text.split_whitespace()
        .find_map(|word| {
            word.parse::<u8>().ok().or(match word {
                "um" | "uma" | "one" | "uno" | "una" => Some(1),
                "dois" | "duas" | "two" | "dos" => Some(2),
                "tres" | "three" => Some(3),
                "quatro" | "four" | "cuatro" => Some(4),
                "cinco" | "five" => Some(5),
                "seis" | "six" => Some(6),
                "sete" | "seven" | "siete" => Some(7),
                "oito" | "eight" | "ocho" => Some(8),
                "nove" | "nine" | "nueve" => Some(9),
                "dez" | "ten" | "diez" => Some(10),
                _ => None,
            })
        })
        .unwrap_or(default)
        .clamp(1, 20)
}

fn direction(text: &str) -> Option<Direction> {
    if contains_any(text, &["esquerda", "left", "izquierda"]) {
        Some(Direction::Left)
    } else if contains_any(text, &["direita", "right", "derecha"]) {
        Some(Direction::Right)
    } else if contains_any(text, &["cima", "up", "arriba"]) {
        Some(Direction::Up)
    } else if contains_any(text, &["baixo", "down", "abajo"]) {
        Some(Direction::Down)
    } else {
        None
    }
}

pub fn parse_local(input: &str) -> Option<ActionPlan> {
    let raw = input.trim();
    let raw_lower = raw.to_lowercase();
    if (raw_lower.starts_with("abre ")
        || raw_lower.starts_with("abrir ")
        || raw_lower.starts_with("open "))
        && let Some(url) = raw
            .split_whitespace()
            .find(|word| word.starts_with("https://") || word.starts_with("http://"))
    {
        return Some(ActionPlan::single(Action::BrowserOpenUrl {
            url: url.trim_end_matches(['.', ',', ';']).to_owned(),
        }));
    }
    let text = normalize_command(input)
        .trim_end_matches('.')
        .trim()
        .to_owned();
    match text.as_str() {
        "ativa o modo escuro" | "ativar modo escuro" | "dark mode" | "modo oscuro" => {
            return Some(ActionPlan::single(Action::WindowsTheme { dark: true }));
        }
        "ativa o modo claro" | "ativar modo claro" | "light mode" | "modo claro" => {
            return Some(ActionPlan::single(Action::WindowsTheme { dark: false }));
        }
        "vai ao chatgpt" | "vai para o chatgpt" | "go to chatgpt" | "ve a chatgpt" => {
            return Some(ActionPlan::single(Action::NamedTab {
                site: "chatgpt".into(),
                close: false,
            }));
        }
        _ => {}
    }
    for prefix in [
        "fecha o separador do ",
        "fecha a aba do ",
        "close tab ",
        "cierra la pestaña de ",
    ] {
        if let Some(site) = text.strip_prefix(prefix) {
            return Some(ActionPlan::single(Action::NamedTab {
                site: site.into(),
                close: true,
            }));
        }
    }
    if text.is_empty() {
        return None;
    }

    if matches!(
        text.as_str(),
        "para"
            | "stop"
            | "cancela"
            | "cancelar"
            | "interrompe"
            | "interromper"
            | "cancel"
            | "detener"
            | "alto"
            | "para tudo"
            | "stop everything"
            | "cancel everything"
            | "para scroll"
            | "para o scroll"
            | "stop scrolling"
    ) || text.starts_with("para a tarefa")
        || text.starts_with("stop the task")
    {
        return Some(ActionPlan::single(Action::Stop));
    }

    if contains_any(
        &text,
        &[
            "scroll continuamente",
            "scroll sem parar",
            "continua a fazer scroll",
            "keep scrolling",
            "scroll continuously",
            "desplaza continuamente",
        ],
    ) {
        return Some(ActionPlan::single(Action::ScrollContinuously {
            direction: direction(&text).unwrap_or(Direction::Down),
        }));
    }

    if text.starts_with("abre ")
        || text.starts_with("abrir ")
        || text.starts_with("open ")
        || text.starts_with("abre el ")
        || text.starts_with("abre la ")
        || text.starts_with("abrir el ")
        || text.starts_with("abrir la ")
    {
        let site_aliases = [
            ("chatgpt", "https://chatgpt.com"),
            ("youtube", "https://www.youtube.com"),
            ("reddit", "https://www.reddit.com"),
            ("deepseek", "https://chat.deepseek.com"),
        ];
        if let Some((_, url)) = site_aliases.iter().find(|(alias, _)| text.contains(alias)) {
            return Some(ActionPlan::single(Action::BrowserOpenUrl {
                url: (*url).to_owned(),
            }));
        }
        let app_aliases = [
            ("google chrome", "chrome"),
            ("chrome", "chrome"),
            ("brave", "brave"),
            ("discord", "discord"),
            ("edge", "edge"),
            ("firefox", "firefox"),
            ("spotify", "spotify"),
            ("calculadora", "calculator"),
            ("calculator", "calculator"),
            ("bloco de notas", "notepad"),
            ("bloc de notas", "notepad"),
            ("notepad", "notepad"),
            ("explorador de ficheiros", "explorer"),
            ("explorador de archivos", "explorer"),
            ("file explorer", "explorer"),
            ("explorador", "explorer"),
            ("word", "word"),
            ("excel", "excel"),
            ("powerpoint", "powerpoint"),
            ("outlook", "outlook"),
            ("teams", "teams"),
            ("vscode", "vscode"),
            ("visual studio code", "vscode"),
        ];
        if let Some((_, app)) = app_aliases.iter().find(|(alias, _)| text.contains(alias)) {
            return Some(ActionPlan::single(Action::OpenApp {
                app: (*app).to_owned(),
            }));
        }
        if let Some(url) = text
            .split_whitespace()
            .find(|word| word.starts_with("https://") || word.starts_with("http://"))
        {
            return Some(ActionPlan::single(Action::BrowserOpenUrl {
                url: url.to_owned(),
            }));
        }
    }

    if text.starts_with("fecha ")
        || text.starts_with("fechar ")
        || text.starts_with("close ")
        || text.starts_with("cierra ")
        || text.starts_with("cerrar ")
    {
        let app_aliases = [
            ("discord", "discord"),
            ("brave", "brave"),
            ("chrome", "chrome"),
            ("edge", "edge"),
            ("firefox", "firefox"),
            ("spotify", "spotify"),
            ("word", "word"),
            ("excel", "excel"),
            ("powerpoint", "powerpoint"),
            ("outlook", "outlook"),
            ("teams", "teams"),
            ("vscode", "vscode"),
            ("notepad", "notepad"),
            ("bloco de notas", "notepad"),
        ];
        if let Some((_, app)) = app_aliases.iter().find(|(alias, _)| text.contains(alias)) {
            return Some(ActionPlan::single(Action::CloseApp {
                app: (*app).to_owned(),
            }));
        }
    }

    if contains_any(
        &text,
        &[
            "aumenta o volume",
            "aumentar volume",
            "sube el volumen",
            "subir volumen",
            "increase volume",
            "volume up",
        ],
    ) {
        return Some(ActionPlan::single(Action::VolumeUp {
            steps: spoken_count(&text, 2),
        }));
    }
    if contains_any(
        &text,
        &[
            "diminui o volume",
            "diminuir volume",
            "baixa o volume",
            "baja el volumen",
            "decrease volume",
            "volume down",
        ],
    ) {
        return Some(ActionPlan::single(Action::VolumeDown {
            steps: spoken_count(&text, 2),
        }));
    }
    if contains_any(
        &text,
        &[
            "silencia",
            "silenciar",
            "mute",
            "quita el sonido",
            "tira o som",
        ],
    ) {
        return Some(ActionPlan::single(Action::VolumeMute));
    }

    if text.starts_with("pesquisa ") || text.starts_with("search ") || text.starts_with("busca ") {
        let (engine, query) = if let Some(query) = text.strip_prefix("search youtube ") {
            ("youtube", query)
        } else if let Some(query) = text.strip_prefix("pesquisa youtube ") {
            ("youtube", query)
        } else if let Some(query) = text.strip_prefix("search reddit ") {
            ("reddit", query)
        } else if let Some(query) = text.strip_prefix("pesquisa no reddit ") {
            ("reddit", query)
        } else {
            (
                "google",
                text.split_once(' ').map(|(_, query)| query).unwrap_or(""),
            )
        };
        if !query.trim().is_empty() {
            return Some(ActionPlan::single(Action::BrowserSearch {
                query: query.trim().to_owned(),
                engine: engine.into(),
            }));
        }
    }

    if contains_any(
        &text,
        &[
            "novo separador",
            "nova aba",
            "nova guia",
            "nova pestaña",
            "new tab",
            "nueva pestaña",
        ],
    ) {
        return Some(ActionPlan::single(Action::BrowserNewTab));
    }
    if matches!(
        text.as_str(),
        "fecha aba" | "fecha o separador" | "close tab" | "cierra la pestaña" | "cerrar pestaña"
    ) {
        return Some(ActionPlan::single(Action::BrowserCloseTab));
    }
    if contains_any(
        &text,
        &[
            "separador seguinte",
            "proxima aba",
            "next tab",
            "siguiente pestaña",
        ],
    ) {
        return Some(ActionPlan::single(Action::BrowserNextTab));
    }
    if contains_any(
        &text,
        &[
            "separador anterior",
            "aba anterior",
            "previous tab",
            "pestaña anterior",
        ],
    ) {
        return Some(ActionPlan::single(Action::BrowserPreviousTab));
    }

    if let Some(index) = text
        .split_whitespace()
        .find_map(|word| word.parse::<u8>().ok())
        && contains_any(
            &text,
            &[
                "vai para o separador",
                "vai para a aba",
                "go to tab",
                "ve a la pestaña",
                "ir a la pestaña",
            ],
        )
        && (1..=9).contains(&index)
    {
        return Some(ActionPlan::single(Action::BrowserGoToTab { index }));
    }

    if contains_any(&text, &["rola", "scroll", "desplaza", "desplazate"])
        && let Some(direction) = direction(&text)
    {
        return Some(ActionPlan::single(Action::Scroll {
            direction,
            amount: 3,
        }));
    }

    if contains_any(
        &text,
        &[
            "move o cursor",
            "mover o cursor",
            "move o rato",
            "move o mouse",
            "move the cursor",
            "move mouse",
            "mueve el cursor",
            "mueve el raton",
        ],
    ) && let Some(direction) = direction(&text)
    {
        return Some(ActionPlan::single(Action::MovePointer {
            direction,
            steps: spoken_count(&text, 1),
        }));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portuguese_accents_are_normalized() {
        assert_eq!(normalize_command("Aumenta o VOLUME!"), "aumenta o volume");
        assert_eq!(normalize_command("próxima ação"), "proxima acao");
    }

    #[test]
    fn local_commands_do_not_need_a_provider() {
        assert_eq!(
            parse_local("abre o Discord"),
            Some(ActionPlan::single(Action::OpenApp {
                app: "discord".into()
            }))
        );
        assert_eq!(parse_local("para"), Some(ActionPlan::single(Action::Stop)));
        assert_eq!(
            parse_local("nova aba"),
            Some(ActionPlan::single(Action::BrowserNewTab))
        );
        assert_eq!(
            parse_local("vai para o separador 3"),
            Some(ActionPlan::single(Action::BrowserGoToTab { index: 3 }))
        );
    }

    #[test]
    fn english_and_spanish_aliases_are_supported() {
        assert_eq!(
            parse_local("open Discord"),
            Some(ActionPlan::single(Action::OpenApp {
                app: "discord".into()
            }))
        );
        assert_eq!(
            parse_local("nueva pestaña"),
            Some(ActionPlan::single(Action::BrowserNewTab))
        );
        assert_eq!(
            parse_local("sube el volumen"),
            Some(ActionPlan::single(Action::VolumeUp { steps: 2 }))
        );
    }

    #[test]
    fn closing_an_application_is_a_typed_action() {
        assert_eq!(
            parse_local("fecha o Discord"),
            Some(ActionPlan::single(Action::CloseApp {
                app: "discord".into()
            }))
        );
    }

    #[test]
    fn browser_sites_and_searches_are_local_intents() {
        assert_eq!(
            parse_local("abre o ChatGPT"),
            Some(ActionPlan::single(Action::BrowserOpenUrl {
                url: "https://chatgpt.com".into()
            }))
        );
        assert_eq!(
            parse_local("pesquisa no reddit rust automation"),
            Some(ActionPlan::single(Action::BrowserSearch {
                query: "rust automation".into(),
                engine: "reddit".into()
            }))
        );
    }

    #[test]
    fn spoken_number_words_are_understood() {
        assert_eq!(
            parse_local("move o cursor cinco vezes para a direita"),
            Some(ActionPlan::single(Action::MovePointer {
                direction: Direction::Right,
                steps: 5
            }))
        );
    }

    #[test]
    fn unknown_intent_is_not_guessed() {
        assert_eq!(parse_local("faz uma coisa qualquer"), None);
    }
}

#[test]
fn distinguishes_tabs_and_punctuated_stop() {
    assert_eq!(parse_local("PARA.").unwrap().actions, [Action::Stop]);
    assert_eq!(
        parse_local("Fecha o separador do X").unwrap().actions,
        [Action::NamedTab {
            site: "x".into(),
            close: true
        }]
    );
    assert!(matches!(
        parse_local("Vai ao ChatGPT").unwrap().actions[0],
        Action::NamedTab { close: false, .. }
    ));
    assert!(matches!(
        parse_local("Abre um novo separador com o ChatGPT")
            .unwrap()
            .actions[0],
        Action::BrowserOpenUrl { .. }
    ));
}
