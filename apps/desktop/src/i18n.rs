use std::{collections::HashMap, sync::LazyLock};
const LABELS: &str = include_str!("locales/interface.tsv");
pub const COMMANDS: &str = include_str!("locales/commands.tsv");
type Row = [&'static str; 3];
static CATALOG: LazyLock<HashMap<&'static str, Row>> = LazyLock::new(|| {
    LABELS
        .lines()
        .map(|line| {
            let mut fields = line.split('\t');
            let row = std::array::from_fn(|_| fields.next().unwrap_or_default());
            (row[0], row)
        })
        .collect()
});
pub fn column(locale: &str) -> usize {
    match locale {
        "en" => 1,
        "es" => 2,
        _ => 0,
    }
}
pub fn tr<'a>(locale: &str, key: &'a str) -> &'a str {
    let extended = match key {
        "Consultar a IA primeiro, mesmo nos comandos locais (pode ter custos)" => Some([
            "Ask AI first, even for local commands (may incur costs)",
            "Consultar primero a la IA incluso para órdenes locales (puede tener costes)",
            "Consulter l’IA en priorité, même en local (frais possibles)",
            "KI zuerst fragen, auch bei lokalen Befehlen (evtl. kostenpflichtig)",
        ]),
        "Definições guardadas. A IA foi atualizada." => Some([
            "Settings saved. AI updated.",
            "Ajustes guardados. IA actualizada.",
            "Paramètres enregistrés. IA mise à jour.",
            "Einstellungen gespeichert. KI aktualisiert.",
        ]),
        "Reinicia para alterar o microfone, o modelo de voz ou os atalhos." => Some([
            "Restart for microphone, speech model or shortcut changes.",
            "Reinicia para cambiar micrófono, modelo de voz o atajos.",
            "Redémarrer pour changer de micro, de modèle vocal ou de raccourcis.",
            "Für Mikrofon, Sprachmodell oder Tastenkürzel neu starten.",
        ]),
        "Inferior direito" => Some([
            "Bottom right",
            "Abajo a la derecha",
            "En bas à droite",
            "Unten rechts",
        ]),
        "Inferior esquerdo" => Some([
            "Bottom left",
            "Abajo a la izquierda",
            "En bas à gauche",
            "Unten links",
        ]),
        "Superior direito" => Some([
            "Top right",
            "Arriba a la derecha",
            "En haut à droite",
            "Oben rechts",
        ]),
        "Superior esquerdo" => Some([
            "Top left",
            "Arriba a la izquierda",
            "En haut à gauche",
            "Oben links",
        ]),
        "Enviar esta imagem uma vez?" => Some([
            "Send this image once?",
            "¿Enviar esta imagen una vez?",
            "Envoyer cette image une fois ?",
            "Dieses Bild einmal senden?",
        ]),
        "Visão" => Some(["Vision", "Visión", "Vision", "Bildanalyse"]),
        "Apenas texto" => Some(["Text only", "Solo texto", "Texte seul", "Nur Text"]),
        "Visão não confirmada" => Some([
            "Vision unconfirmed",
            "Visión sin confirmar",
            "Vision non confirmée",
            "Bildanalyse unbestätigt",
        ]),
        "Permitir pedidos de imagem com pré-visualização" => Some([
            "Allow image requests with preview",
            "Permitir imágenes con vista previa",
            "Autoriser les images avec aperçu",
            "Bildanfragen mit Vorschau erlauben",
        ]),
        "Procurar modelos" => Some([
            "Find models",
            "Buscar modelos",
            "Rechercher des modèles",
            "Modelle suchen",
        ]),
        "A consultar…" => Some(["Loading…", "Cargando…", "Chargement…", "Wird geladen…"]),
        "Escreve o modelo manualmente." => Some([
            "Enter a model manually.",
            "Introduce el modelo manualmente.",
            "Saisissez un modèle.",
            "Modell manuell eingeben.",
        ]),
        "Indicador flutuante" => Some([
            "Floating indicator",
            "Indicador flotante",
            "Indicateur flottant",
            "Schwebende Anzeige",
        ]),
        "Concluído" => Some(["Done", "Hecho", "Terminé", "Erledigt"]),
        "Enviado" => Some(["Sent", "Enviado", "Envoyé", "Gesendet"]),
        "A processar…" => Some(["Working…", "Procesando…", "Traitement…", "Verarbeitung…"]),
        "Pré-visualizar" => Some(["Preview", "Vista previa", "Aperçu", "Vorschau"]),
        "Resposta…" => Some(["Reply…", "Respuesta…", "Réponse…", "Antwort…"]),
        "Canto" => Some(["Corner", "Esquina", "Coin", "Ecke"]),
        "Personalizar" => Some(["Customise", "Personalizar", "Personnaliser", "Anpassen"]),
        "Frase alternativa" => Some([
            "Custom phrase",
            "Frase alternativa",
            "Phrase personnalisée",
            "Eigener Satz",
        ]),
        "Esta frase já está reservada." => Some([
            "This phrase is already in use.",
            "Esta frase ya está en uso.",
            "Cette phrase est déjà utilisée.",
            "Dieser Satz ist bereits belegt.",
        ]),
        "Favorito" => Some(["Favourite", "Favorito", "Favori", "Favorit"]),
        "Voltar" => Some(["Back", "Volver", "Retour", "Zurück"]),
        "Os favoritos substituem as sugestões iniciais." => Some([
            "Favourites replace the starter suggestions.",
            "Los favoritos sustituyen las sugerencias iniciales.",
            "Les favoris remplacent les suggestions initiales.",
            "Favoriten ersetzen die ersten Vorschläge.",
        ]),
        _ => None,
    };
    if let Some(row) = extended {
        return match locale {
            "en" => row[0],
            "es" => row[1],
            "fr" => row[2],
            "de" => row[3],
            _ => key,
        };
    }
    if let Some(value) = pack(locale).and_then(|p| p.get(key)) {
        return value;
    }
    CATALOG
        .get(key)
        .map(|row| row[column(locale)])
        .filter(|s| !s.is_empty())
        .unwrap_or(key)
}
pub fn examples(locale: &str) -> impl Iterator<Item = (&'static str, &'static str)> {
    let index = column(locale);
    let extra = pack(locale);
    COMMANDS
        .lines()
        .enumerate()
        .filter_map(move |(number, line)| {
            let mut row = line.split('\t');
            Some((
                row.next()?,
                extra
                    .and_then(|p| p.get(&format!("@{number}")))
                    .map(String::as_str)
                    .unwrap_or(row.nth(index)?),
            ))
        })
        .chain(
            include_str!("locales/windows.tsv")
                .lines()
                .filter_map(move |line| {
                    let mut row = line.split('\t');
                    Some((
                        row.next()?,
                        row.nth(if extra.is_some() { 1 } else { index })?,
                    ))
                }),
        )
        .chain(avc_core::shortcuts::examples(if extra.is_some() {
            1
        } else {
            index
        }))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_catalog() {
        assert_eq!(
            CATALOG.len(),
            LABELS.lines().count(),
            "duplicate translation keys"
        );
        for (text, n) in [(LABELS, 3), (COMMANDS, 4)] {
            for line in text.lines() {
                assert_eq!(line.split('\t').count(), n, "{line}");
                assert!(
                    line.split('\t').all(|field| !field.trim().is_empty()),
                    "{line}"
                );
            }
        }
        assert_eq!(tr("unknown", "Assistente"), "Assistente");
    }
    #[test]
    fn all_translated_examples_resolve_to_the_same_local_plan() {
        for lang in ["en", "es"] {
            for ((group, base), (_, example)) in examples("pt-PT").zip(examples(lang)) {
                assert!(CATALOG.contains_key(group));
                let plan = avc_core::parse_local(base).expect(base);
                assert_eq!(Some(plan), avc_core::parse_local(example), "{example}");
            }
        }
    }
}

use sha2::{Digest, Sha256};
use std::{io::Read, path::Path, sync::OnceLock, time::Duration};
type Pack = HashMap<String, String>;
pub const EXTRA: [(&str, &str); 2] = [("fr", "Français"), ("de", "Deutsch")];
static PACKS: [OnceLock<Pack>; 2] = [OnceLock::new(), OnceLock::new()];
fn slot(id: &str) -> Option<&'static OnceLock<Pack>> {
    EXTRA
        .iter()
        .position(|(key, _)| *key == id)
        .map(|i| &PACKS[i])
}
fn pack(id: &str) -> Option<&'static Pack> {
    slot(id)?.get()
}
pub fn installed(id: &str) -> bool {
    pack(id).is_some()
}
fn checked(id: &str, bytes: &[u8]) -> Option<Pack> {
    let hash = match id {
        "de" => "84096f1906e1f28da663c80828eacf34cc8376b834a32c452f81d0df12716f7b",
        "fr" => "453c3e8eddc90c19c9c3aaf9574433ab0205455122928ed8d375a2ffa34df034",
        _ => return None,
    };
    if format!("{:x}", Sha256::digest(bytes)) != hash {
        return None;
    }
    let map: Pack = std::str::from_utf8(bytes)
        .ok()?
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
    if CATALOG.keys().any(|k| !map.contains_key(*k))
        || (0..COMMANDS.lines().count()).any(|i| !map.contains_key(&format!("@{i}")))
    {
        return None;
    }
    Some(map)
}
pub fn load(dir: &Path) {
    for (id, _) in EXTRA {
        if let Ok(bytes) = std::fs::read(dir.join(format!("{id}.tsv")))
            && let Some(map) = checked(id, &bytes)
        {
            let _ = slot(id).unwrap().set(map);
        }
    }
}
pub fn download(dir: &Path, id: &str) -> anyhow::Result<()> {
    let cell = slot(id).ok_or_else(|| anyhow::anyhow!("unknown locale"))?;
    let url = format!(
        "https://raw.githubusercontent.com/Zmidz13/AdvancedVoiceControl/cfcccfc26110bebfa47e48c648ee13cb17c518b8/languages/{id}.tsv"
    );
    let mut bytes = Vec::new();
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()?
        .get(url)
        .send()?
        .error_for_status()?
        .take(65536)
        .read_to_end(&mut bytes)?;
    let map = checked(id, &bytes).ok_or_else(|| anyhow::anyhow!("invalid pack"))?;
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{id}.tmp"));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(tmp, dir.join(format!("{id}.tsv")))?;
    let _ = cell.set(map);
    Ok(())
}
pub fn canonical(text: &str) -> &str {
    let normalized = avc_core::normalize_command(text);
    for (id, _) in EXTRA {
        if installed(id) {
            for ((_, example), (_, source)) in examples(id).zip(examples("pt-PT")) {
                if avc_core::normalize_command(example) == normalized.trim_end_matches('.') {
                    return source;
                }
            }
        }
    }
    text
}
#[test]
fn verify_optional_packs() {
    for (id, bytes) in [
        ("de", include_bytes!("../../../languages/de.tsv").as_slice()),
        ("fr", include_bytes!("../../../languages/fr.tsv").as_slice()),
    ] {
        let text = std::str::from_utf8(bytes).unwrap().replace("\r\n", "\n");
        assert!(checked(id, &bytes[1..]).is_none());
        let _ = slot(id).unwrap().set(checked(id, text.as_bytes()).unwrap());
        for (_, example) in examples(id) {
            assert!(
                avc_core::parse_local(canonical(example)).is_some(),
                "{example}"
            );
        }
        assert_eq!(
            tr(id, "Assistente"),
            if id == "fr" { "Assistant" } else { "Assistent" }
        );
    }
}
#[test]
#[ignore = "uses the public language pack repository"]
fn fetch_and_reload() {
    let dir = std::env::temp_dir().join(format!("avc-language-{}", std::process::id()));
    for (id, _) in EXTRA {
        download(&dir, id).unwrap();
        let file = dir.join(format!("{id}.tsv"));
        assert!(checked(id, &std::fs::read(&file).unwrap()).is_some());
        std::fs::remove_file(file).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}
