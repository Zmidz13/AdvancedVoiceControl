use crate::CaptureSession;
use crossbeam_channel::Sender;
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::Duration,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

#[derive(Debug)]
pub enum PttEvent {
    RecordingStarted,
    RecordingStopped(Vec<f32>, u64),
    Emergency,
    Error(String),
}
pub fn shortcut(text: &str) -> Option<Vec<i32>> {
    let mut keys = vec![];
    for token in text.split('+') {
        let token = token.trim().to_ascii_uppercase();
        let key = match token.as_str() {
            "RIGHTCTRL" | "CTRL DIREITO" => 163,
            "CTRL" => 17,
            "SHIFT" => 16,
            "ALT" => 18,
            "SPACE" | "ESPAÇO" => 32,
            s if s.len() > 1
                && s.starts_with('F')
                && (1..=12).contains(&s[1..].parse::<i32>().ok()?) =>
            {
                111 + s[1..].parse::<i32>().ok()?
            }
            s if s.len() == 1 && s.as_bytes()[0].is_ascii_uppercase() => i32::from(s.as_bytes()[0]),
            _ => return None,
        };
        if keys.contains(&key) {
            return None;
        }
        keys.push(key);
    }
    let triggers = keys.iter().filter(|k| !(16..=18).contains(*k)).count();
    (triggers == 1 && !(keys.len() == 1 && keys[0] <= 90)).then_some(keys)
}
pub fn valid_pair(a: &str, b: &str) -> bool {
    match (shortcut(a), shortcut(b)) {
        (Some(a), Some(b)) => {
            !a.iter().any(|k| *k > 18 && b.contains(k))
                && !(a.contains(&163) && b.contains(&17) || a.contains(&17) && b.contains(&163))
        }
        _ => false,
    }
}
pub fn listen(
    device: String,
    ptt: Option<String>,
    stop: String,
    epoch: Arc<AtomicU64>,
    output: Sender<PttEvent>,
) {
    let talk = ptt.and_then(|s| shortcut(&s)).unwrap_or_default();
    let emergency = shortcut(&stop).unwrap_or_else(|| vec![123]);
    thread::spawn(move || {
        let down = |keys: &[i32]| {
            !keys.is_empty() && keys.iter().all(|k| unsafe { GetAsyncKeyState(*k) } < 0)
        };
        let mut session = None;
        let mut pressed = false;
        let mut stopping = false;
        let mut generation = 0;
        loop {
            thread::sleep(Duration::from_millis(20));
            let stop = down(&emergency);
            let held = down(&talk);
            if stop && !stopping && output.send(PttEvent::Emergency).is_err() {
                break;
            }
            stopping = stop;
            if stop || generation != epoch.load(Ordering::Acquire) {
                session = None;
            }
            if held && !pressed && !stop {
                generation = epoch.load(Ordering::Acquire);
                match CaptureSession::start(&device) {
                    Ok(s) => {
                        session = Some(s);
                        let _ = output.send(PttEvent::RecordingStarted);
                    }
                    Err(e) => {
                        let _ = output.send(PttEvent::Error(e.to_string()));
                    }
                }
            } else if !held && let Some(s) = session.take() {
                let _ = output.send(PttEvent::RecordingStopped(s.finish(), generation));
            }
            pressed = held;
        }
    });
}
#[test]
fn conflicts() {
    assert!(valid_pair("RightCtrl", "F12"));
    assert!(valid_pair("Ctrl+Shift+K", "Alt+F9"));
    assert!(!valid_pair("F9", "Ctrl+F9"));
    assert!(!valid_pair("Alt+K", "K+Alt"));
    assert!(!valid_pair("A", "F1"));
}
