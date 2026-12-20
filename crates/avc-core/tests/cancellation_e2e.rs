//! End-to-end cancellation tests through `CommandEngine`.
//!
//! A fake executor stands in for the Windows executor: it follows the
//! same contract (check the cancellation token between steps and
//! inside repeated actions) without sending real mouse, keyboard, or
//! volume events, so these tests are safe to run in Windows CI.
use avc_core::{
    Action, ActionExecutor, ActionOutcome, ActionPlan, CancellationToken, CommandEngine, Direction,
    EngineError, ExecutionContext, parse_local,
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(5);

/// Mirrors `WindowsExecutor` continuous scrolling: repeatedly emit one
/// step, then observe cancellation before the next step.
struct ContinuousScrollExecutor {
    steps: Arc<AtomicUsize>,
}

impl ActionExecutor for ContinuousScrollExecutor {
    fn execute(
        &self,
        action: &Action,
        _context: &ExecutionContext,
        cancel: &CancellationToken,
    ) -> Result<ActionOutcome, String> {
        match action {
            Action::ScrollContinuously { .. } => loop {
                cancel.check().map_err(|error| error.to_string())?;
                self.steps.fetch_add(1, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(5));
            },
            _ => Ok(ActionOutcome {
                summary: format!("{action:?}"),
                verified: true,
            }),
        }
    }
}

struct RecordingExecutor {
    executed: Arc<Mutex<Vec<Action>>>,
}

impl RecordingExecutor {
    fn new() -> (Self, Arc<Mutex<Vec<Action>>>) {
        let executed = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                executed: executed.clone(),
            },
            executed,
        )
    }
}

impl ActionExecutor for RecordingExecutor {
    fn execute(
        &self,
        action: &Action,
        _context: &ExecutionContext,
        _cancel: &CancellationToken,
    ) -> Result<ActionOutcome, String> {
        self.executed
            .lock()
            .expect("executor log")
            .push(action.clone());
        Ok(ActionOutcome {
            summary: format!("{action:?}"),
            verified: true,
        })
    }
}

fn wait_until_start<F: Fn() -> bool>(condition: F) {
    let deadline = Instant::now() + TIMEOUT;
    while !condition() {
        assert!(Instant::now() < deadline, "timed out waiting for executor");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn e2e_stop_cancels_continuous_scrolling() {
    let engine = Arc::new(CommandEngine::default());
    let steps = Arc::new(AtomicUsize::new(0));
    let executor = ContinuousScrollExecutor {
        steps: steps.clone(),
    };
    let plan = ActionPlan::single(Action::ScrollContinuously {
        direction: Direction::Down,
    });

    let (result_tx, result_rx) = mpsc::channel();
    let scrolling_engine = engine.clone();
    thread::spawn(move || {
        let result =
            scrolling_engine.execute(&plan, &ExecutionContext::default(), &executor, false);
        let _ = result_tx.send(result.map_err(|error| error.to_string()));
    });

    wait_until_start(|| steps.load(Ordering::SeqCst) >= 3);

    // The same signal the desktop Stop button and the voice "stop"
    // command send to the shared engine token.
    engine.cancel.cancel();

    let result = result_rx
        .recv_timeout(TIMEOUT)
        .expect("continuous scroll must stop promptly");
    match result {
        Err(message) => assert_eq!(
            message,
            EngineError::Cancelled.to_string(),
            "cancellation must surface as Cancelled, not a provider error"
        ),
        Ok(_) => panic!("continuous scrolling must be cancelled by Stop"),
    }

    let stopped_at = steps.load(Ordering::SeqCst);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(
        steps.load(Ordering::SeqCst),
        stopped_at,
        "no further scroll steps may run after Stop"
    );
}

#[test]
fn e2e_stop_cancels_a_multi_action_plan_between_steps() {
    let engine = CommandEngine::default();
    let executed = Arc::new(Mutex::new(Vec::new()));

    // Cancels the shared token after the first action, standing in for
    // Stop being requested while the plan is running.
    struct CancelAfterFirst {
        executed: Arc<Mutex<Vec<Action>>>,
        cancel: CancellationToken,
    }
    impl ActionExecutor for CancelAfterFirst {
        fn execute(
            &self,
            action: &Action,
            _context: &ExecutionContext,
            _cancel: &CancellationToken,
        ) -> Result<ActionOutcome, String> {
            let mut executed = self.executed.lock().expect("executor log");
            executed.push(action.clone());
            let first = executed.len() == 1;
            drop(executed);
            if first {
                self.cancel.cancel();
            }
            Ok(ActionOutcome {
                summary: format!("{action:?}"),
                verified: true,
            })
        }
    }

    let executor = CancelAfterFirst {
        executed: executed.clone(),
        cancel: engine.cancel.clone(),
    };
    let plan = ActionPlan {
        actions: vec![
            Action::VolumeUp { steps: 1 },
            Action::VolumeUp { steps: 1 },
            Action::VolumeUp { steps: 1 },
        ],
        ..Default::default()
    };

    let result = engine.execute(&plan, &ExecutionContext::default(), &executor, false);
    assert!(matches!(result, Err(EngineError::Cancelled)));
    assert_eq!(
        executed.lock().expect("executor log").len(),
        1,
        "actions after Stop must not run"
    );
}

#[test]
fn e2e_pre_cancelled_plan_runs_no_actions() {
    let engine = CommandEngine::default();
    engine.cancel.cancel();
    let (executor, executed) = RecordingExecutor::new();
    let plan = ActionPlan::single(Action::VolumeUp { steps: 1 });

    let result = engine.execute(&plan, &ExecutionContext::default(), &executor, false);
    assert!(matches!(result, Err(EngineError::Cancelled)));
    assert!(executed.lock().expect("executor log").is_empty());
}

#[test]
fn e2e_stop_command_cancels_token_without_calling_the_executor() {
    for spoken in ["para", "stop"] {
        let engine = CommandEngine::default();
        let (executor, executed) = RecordingExecutor::new();
        let plan = parse_local(spoken).expect("stop is a local command");
        assert_eq!(plan.actions, vec![Action::Stop]);

        let report = engine
            .execute(&plan, &ExecutionContext::default(), &executor, false)
            .expect("stop plan executes");
        assert!(report.cancelled, "Stop must report cancellation");
        assert!(engine.cancel.is_cancelled());
        assert!(
            executed.lock().expect("executor log").is_empty(),
            "the executor must not run any action for Stop itself"
        );
    }
}

#[test]
fn e2e_unrelated_executor_error_is_not_reported_as_cancellation() {
    struct FailingExecutor;
    impl ActionExecutor for FailingExecutor {
        fn execute(
            &self,
            _action: &Action,
            _context: &ExecutionContext,
            _cancel: &CancellationToken,
        ) -> Result<ActionOutcome, String> {
            Err("boom".to_owned())
        }
    }

    let engine = CommandEngine::default();
    let plan = ActionPlan::single(Action::VolumeUp { steps: 1 });
    let result = engine.execute(&plan, &ExecutionContext::default(), &FailingExecutor, false);
    assert!(matches!(result, Err(EngineError::Provider(message)) if message == "boom"));
    assert!(!engine.cancel.is_cancelled());
}
