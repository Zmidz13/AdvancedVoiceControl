const LABELS: &[(&str, &str, &str)] = &[
    ("Visão geral", "Overview", "Resumen"),
    ("Atividade", "Activity", "Actividad"),
    ("Definições", "Settings", "Ajustes"),
    (
        "A tua voz, sob controlo.",
        "Voice control",
        "Control por voz",
    ),
    (
        "Uma forma simples e capaz de controlar o teu computador.",
        "Control your computer by voice.",
        "Controla tu ordenador con la voz.",
    ),
    ("Modo escuro", "Dark mode", "Modo oscuro"),
    ("Guardar definições", "Save settings", "Guardar ajustes"),
    (
        "Escreve um comando…",
        "Enter a command…",
        "Escribe un comando…",
    ),
    ("Enviar", "Send", "Enviar"),
    ("Parar", "Stop", "Parar"),
    ("ATIVIDADE RECENTE", "RECENT ACTIVITY", "ACTIVIDAD RECIENTE"),
    ("AÇÕES RÁPIDAS", "QUICK ACTIONS", "ACCIONES RÁPIDAS"),
    ("ÁREA DE TRABALHO", "WORKSPACE", "ESPACIO DE TRABAJO"),
    (
        "Pronto quando precisares.",
        "Ready when you are.",
        "Listo cuando quieras.",
    ),
    (
        "Histórico de execução",
        "Task history",
        "Historial de tareas",
    ),
    ("ENTRADA DE VOZ", "VOICE INPUT", "ENTRADA DE VOZ"),
    (
        "INTELIGÊNCIA ARTIFICIAL",
        "ARTIFICIAL INTELLIGENCE",
        "INTELIGENCIA ARTIFICIAL",
    ),
    ("PRIVACIDADE", "PRIVACY", "PRIVACIDAD"),
    ("COMPORTAMENTO", "BEHAVIOR", "COMPORTAMIENTO"),
];
pub fn tr(locale: &str, key: &'static str) -> &'static str {
    if let Some((_, en, es)) = LABELS.iter().find(|row| row.0 == key) {
        match locale {
            "en" => en,
            "es" => es,
            _ => key,
        }
    } else {
        key
    }
}
