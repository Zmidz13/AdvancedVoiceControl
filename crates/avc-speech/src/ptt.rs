use crate::CaptureSession;
use crossbeam_channel::Sender;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::Duration,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

#[derive(Debug)]
pub enum PttEvent {
    RecordingStarted,
    Level(f32),
    RecordingStopped(Vec<f32>, u64),
    Ambient(Vec<f32>, u64),
    Listening(bool),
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
    hands_free: Arc<AtomicBool>,
    sensitivity: Arc<std::sync::atomic::AtomicU8>,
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
        let mut ambient: Option<CaptureSession> = None;
        let mut detector = Detector::default();
        let mut ticks = 0;
        let mut ambient_epoch = epoch.load(Ordering::Acquire);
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
            let current_epoch = epoch.load(Ordering::Acquire);
            if held || stop || !hands_free.load(Ordering::Acquire) || ambient_epoch != current_epoch
            {
                ambient_epoch = current_epoch;
                if ambient.take().is_some() {
                    detector = Detector::default();
                    let _ = output.send(PttEvent::Listening(false));
                }
            } else if !pressed {
                if ambient.is_none() {
                    match CaptureSession::start(&device) {
                        Ok(s) => {
                            ambient = Some(s);
                            let _ = output.send(PttEvent::Listening(true));
                        }
                        Err(e) => {
                            hands_free.store(false, Ordering::Release);
                            let _ = output.send(PttEvent::Error(e.to_string()));
                        }
                    }
                }
                ticks += 1;
                if ticks >= 4
                    && let Some(s) = &ambient
                {
                    ticks = 0;
                    if let Some(samples) =
                        detector.push(s.take_audio(), sensitivity.load(Ordering::Acquire))
                    {
                        let _ = output.send(PttEvent::Ambient(samples, ambient_epoch));
                    }
                }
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
            if let Some(s) = &session {
                let _ = output.send(PttEvent::Level(s.peak()));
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

/// Keep only 320 ms of lead-in, 720 ms of trailing silence and at most 12 s per request.
#[derive(Default)]
struct Detector {
    buffer: Vec<f32>,
    speech: usize,
    quiet: usize,
}
impl Detector {
    fn push(&mut self, chunk: Vec<f32>, sensitivity: u8) -> Option<Vec<f32>> {
        if chunk.is_empty() {
            return None;
        }
        let rms = (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32).sqrt();
        let threshold = 0.06 * 0.04_f32.powf(sensitivity as f32 / 100.);
        if rms > threshold {
            self.speech += chunk.len();
            self.quiet = 0
        } else {
            self.quiet += chunk.len()
        }
        self.buffer.extend(chunk);
        if self.speech == 0 {
            let excess = self.buffer.len().saturating_sub(5120);
            self.buffer.drain(..excess);
        } else if self.quiet >= 11520 || self.buffer.len() >= 192000 {
            let done = std::mem::take(self);
            if done.speech >= 3200 {
                return Some(done.buffer);
            }
        }
        None
    }
}
#[test]
fn silence_is_bounded_and_only_speech_triggers() {
    let mut d = Detector::default();
    for _ in 0..50 {
        assert!(d.push(vec![0.; 1280], 55).is_none());
    }
    assert!(d.buffer.len() <= 5120);
    assert!(d.push(vec![0.1; 8000], 55).is_none());
    assert!(d.push(vec![0.; 12000], 55).is_some());
    assert!(d.buffer.is_empty());
}
