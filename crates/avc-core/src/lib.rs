//! Platform-independent command, policy and execution contracts.
pub mod action;
pub mod cancel;
pub mod command;
pub mod engine;
pub mod policy;

pub use action::{Action, ActionPlan, Direction, Risk};
pub use cancel::CancellationToken;
pub use command::{normalize_command, parse_local};
pub use engine::{
    ActionExecutor, ActionOutcome, CommandEngine, EngineError, ExecutionContext, IntentProvider,
    RunReport,
};
pub use policy::{PolicyDecision, SafetyPolicy};

pub mod shortcuts;
pub use shortcuts::{Scope, Shortcut};
