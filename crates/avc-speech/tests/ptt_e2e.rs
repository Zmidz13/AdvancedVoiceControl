//! End-to-end push-to-talk tests using a fake audio source.
//!
//! These tests drive the production gate and capture worker with
//! synthetic key events and a fake session that returns a fixed sample
//! buffer. No microphone is opened, no global keyboard hook is
//! installed, and no real user audio is recorded or leaves the machine,
//! so they are safe to run in Windows CI.
use avc_speech::{
    CaptureSessionHandle, PttEvent, PttGate, PttKey, PttKeyChange, ptt_enabled, run_capture_worker,
    spawn_right_control_listener_if_ready,
};
use crossbeam_channel::{Receiver, Sender, unbounded};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

const TIMEOUT: Duration = Duration::from_secs(5);

/// Deterministic synthetic samples. Deliberately not speech.
fn fake_samples() -> Vec<f32> {
    (0..16).map(|index| index as f32 / 16.0).collect()
}

struct FakeSession {
    samples: Vec<f32>,
    finished: Arc<AtomicBool>,
}

impl CaptureSessionHandle for FakeSession {
    fn into_samples(self) -> Vec<f32> {
        self.finished.store(true, Ordering::SeqCst);
        self.samples
    }
}

#[derive(Clone, Default)]
struct FakeCounters {
    starts: Arc<AtomicUsize>,
    finished_sessions: Arc<AtomicBool>,
    fail_next_start: Arc<AtomicBool>,
}

/// Spawns the production capture worker with a factory that counts how
/// many times a (fake) microphone session would have been opened.
fn spawn_fake_worker(counters: FakeCounters) -> (Sender<bool>, Receiver<PttEvent>) {
    let (signal_tx, signal_rx) = unbounded::<bool>();
    let (event_tx, event_rx) = unbounded::<PttEvent>();
    thread::spawn(move || {
        run_capture_worker(signal_rx, event_tx, move || {
            counters.starts.fetch_add(1, Ordering::SeqCst);
            if counters.fail_next_start.swap(false, Ordering::SeqCst) {
                return Err("fake microphone unavailable".to_owned());
            }
            Ok(FakeSession {
                samples: fake_samples(),
                finished: counters.finished_sessions.clone(),
            })
        });
    });
    (signal_tx, event_rx)
}

/// Feeds key changes through the production gate, exactly as the rdev
/// hook callback does, forwarding only real start/stop transitions.
fn feed(gate: &mut PttGate, signal_tx: &Sender<bool>, changes: &[PttKeyChange]) {
    for change in changes {
        if let Some(pressed) = gate.on_change(*change) {
            signal_tx.send(pressed).expect("capture worker alive");
        }
    }
}

fn press(key: PttKey) -> PttKeyChange {
    PttKeyChange::Pressed(key)
}

fn release(key: PttKey) -> PttKeyChange {
    PttKeyChange::Released(key)
}

#[test]
fn e2e_only_right_ctrl_starts_a_capture_session() {
    let counters = FakeCounters::default();
    let (signal_tx, events) = spawn_fake_worker(counters.clone());
    let mut gate = PttGate::new();

    feed(
        &mut gate,
        &signal_tx,
        &[
            press(PttKey::LeftControl),
            press(PttKey::Other),
            release(PttKey::LeftControl),
            press(PttKey::RightControl),
            // Auto-repeat while held must not open a second session.
            press(PttKey::RightControl),
        ],
    );

    assert!(matches!(
        events.recv_timeout(TIMEOUT).expect("recording started"),
        PttEvent::RecordingStarted
    ));
    assert_eq!(counters.starts.load(Ordering::SeqCst), 1);
    assert!(events.try_recv().is_err(), "no second session started");
}

#[test]
fn e2e_releasing_right_ctrl_closes_the_capture_session() {
    let counters = FakeCounters::default();
    let (signal_tx, events) = spawn_fake_worker(counters.clone());
    let mut gate = PttGate::new();

    feed(&mut gate, &signal_tx, &[press(PttKey::RightControl)]);
    assert!(matches!(
        events.recv_timeout(TIMEOUT).expect("recording started"),
        PttEvent::RecordingStarted
    ));
    assert!(!counters.finished_sessions.load(Ordering::SeqCst));

    feed(&mut gate, &signal_tx, &[release(PttKey::RightControl)]);

    match events.recv_timeout(TIMEOUT).expect("recording stopped") {
        PttEvent::RecordingStopped(samples) => assert_eq!(samples, fake_samples()),
        other => panic!("expected RecordingStopped, got {other:?}"),
    }
    assert!(
        counters.finished_sessions.load(Ordering::SeqCst),
        "session must be finished (microphone closed) on release"
    );
    assert_eq!(counters.starts.load(Ordering::SeqCst), 1);
}

#[test]
fn e2e_left_ctrl_release_does_not_close_capture() {
    let counters = FakeCounters::default();
    let (signal_tx, events) = spawn_fake_worker(counters.clone());
    let mut gate = PttGate::new();

    feed(
        &mut gate,
        &signal_tx,
        &[
            press(PttKey::RightControl),
            release(PttKey::LeftControl),
            release(PttKey::Other),
        ],
    );
    assert!(matches!(
        events.recv_timeout(TIMEOUT).expect("recording started"),
        PttEvent::RecordingStarted
    ));
    assert!(
        events.try_recv().is_err(),
        "capture must still be open after Left Ctrl release"
    );
    assert!(!counters.finished_sessions.load(Ordering::SeqCst));

    feed(&mut gate, &signal_tx, &[release(PttKey::RightControl)]);
    assert!(matches!(
        events.recv_timeout(TIMEOUT).expect("recording stopped"),
        PttEvent::RecordingStopped(_)
    ));
    assert!(counters.finished_sessions.load(Ordering::SeqCst));
}

#[test]
fn e2e_failed_session_start_reports_error_and_next_press_retries() {
    let counters = FakeCounters::default();
    counters.fail_next_start.store(true, Ordering::SeqCst);
    let (signal_tx, events) = spawn_fake_worker(counters.clone());
    let mut gate = PttGate::new();

    feed(
        &mut gate,
        &signal_tx,
        &[press(PttKey::RightControl), release(PttKey::RightControl)],
    );
    match events.recv_timeout(TIMEOUT).expect("error event") {
        PttEvent::Error(message) => assert!(message.contains("fake microphone")),
        other => panic!("expected Error, got {other:?}"),
    }

    // A later press starts a fresh session instead of staying stuck.
    feed(
        &mut gate,
        &signal_tx,
        &[press(PttKey::RightControl), release(PttKey::RightControl)],
    );
    assert!(matches!(
        events.recv_timeout(TIMEOUT).expect("recording started"),
        PttEvent::RecordingStarted
    ));
    assert!(matches!(
        events.recv_timeout(TIMEOUT).expect("recording stopped"),
        PttEvent::RecordingStopped(_)
    ));
    assert_eq!(counters.starts.load(Ordering::SeqCst), 2);
}

#[test]
fn e2e_microphone_is_not_opened_when_no_model_is_installed() {
    assert!(!ptt_enabled(false));
    assert!(ptt_enabled(true));

    // The production entry point used by the desktop runtime must refuse
    // to start any listener (and therefore never open a microphone)
    // while no model is installed.
    let (event_tx, event_rx) = unbounded::<PttEvent>();
    let started = spawn_right_control_listener_if_ready(
        false,
        "fake-device-that-must-not-be-opened".to_owned(),
        event_tx,
    );
    assert!(!started);
    assert!(
        event_rx.try_recv().is_err(),
        "no capture event may be produced when push-to-talk is disabled"
    );
}
