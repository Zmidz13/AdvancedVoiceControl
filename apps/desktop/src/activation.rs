//! Hands-free input is filtered before logging, display or provider routing.
fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
}
pub fn valid(phrase: &str) -> bool {
    (3..=60).contains(&phrase.trim().chars().count())
        && phrase.chars().filter(|c| c.is_alphanumeric()).count() >= 3
}
pub fn extract<'a>(phrase: &str, text: &'a str) -> Option<&'a str> {
    if !valid(phrase) {
        return None;
    }
    let mut rest = text;
    for expected in words(phrase) {
        rest = rest.trim_start_matches(|c: char| !c.is_alphanumeric());
        let next = words(rest).next()?;
        if avc_core::normalize_command(next) != avc_core::normalize_command(expected) {
            return None;
        }
        rest = &rest[next.len()..];
    }
    let command = rest.trim_start_matches(|c: char| !c.is_alphanumeric());
    (!command.is_empty()).then_some(command)
}
#[test]
fn rejects_partial_or_missing_wake_phrases() {
    for s in [
        "olá atlas",
        "olá atlases, stop",
        "fala com olá atlas",
        "abre o browser",
        "",
    ] {
        assert_eq!(extract("Olá Atlas", s), None);
    }
    assert!(extract("...", "open notepad").is_none());
}
#[test]
fn preserves_original_command() {
    assert_eq!(
        extract("Olá Atlas", "Olá, ATLAS! Abre o Discord."),
        Some("Abre o Discord.")
    );
    assert_eq!(extract("Hey Sol", "hey sol, Volume up"), Some("Volume up"));
}

#[test]
#[ignore = "local Portuguese mono PCM and INESC-ID module required"]
fn portuguese_voice_command() {
    let mut model = avc_speech::inesc::Portuguese::new(6).unwrap();
    let bytes = std::fs::read(std::env::var("AVC_TEST_PCM").unwrap()).unwrap();
    let samples: Vec<_> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| i16::from_le_bytes(*b) as f32 / 32768.)
        .collect();
    let text = model.transcribe(&samples, &|| false).unwrap();
    println!("{text}");
    let command = extract("Olá Atlas", &text).expect("wake phrase");
    assert!(matches!(
        avc_core::parse_local(command).unwrap().actions[0],
        avc_core::Action::VolumeUp { .. }
    ));
}
