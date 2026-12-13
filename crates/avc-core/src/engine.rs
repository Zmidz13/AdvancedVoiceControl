use crate::{
    action::{Action, ActionPlan},
    cancel::CancellationToken,
    policy::{PolicyDecision, SafetyPolicy},
};
use thiserror::Error;

#[derive(Debug, Clone, Default)]
pub struct ExecutionContext {
    pub locale: String,
    /// Local window handle and owning process. Never included in provider requests.
    pub window: Option<(usize, u32)>,
    pub foreground_application: Option<String>,
    pub foreground_title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionOutcome {
    pub summary: String,
    pub verified: bool,
}

pub trait IntentProvider: Send + Sync {
    fn vision_target(&self) -> Option<String> {
        None
    }
    fn interpret_screen(
        &self,
        _text: &str,
        _context: &ExecutionContext,
        _png: &[u8],
    ) -> Result<ActionPlan, String> {
        Err("Visão indisponível.".into())
    }

    fn interpret(&self, transcript: &str, context: &ExecutionContext)
    -> Result<ActionPlan, String>;
}

pub trait ActionExecutor: Send + Sync {
    fn execute(
        &self,
        action: &Action,
        context: &ExecutionContext,
        cancel: &CancellationToken,
    ) -> Result<ActionOutcome, String>;
}

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("O pedido foi cancelado.")]
    Cancelled,
    #[error("Nenhum comando local correspondeu ao pedido e não há fornecedor de IA configurado.")]
    NoProvider,
    #[error("O fornecedor de intenções falhou: {0}")]
    Provider(String),
    #[error("O executor da plataforma falhou: {0}")]
    Executor(String),
    #[error("O plano foi rejeitado: {0}")]
    InvalidPlan(String),
}

#[derive(Debug, Clone, Default)]
pub struct RunReport {
    pub unverified: bool,
    pub summaries: Vec<String>,
    pub needs_confirmation: Vec<usize>,
    pub question: Option<String>,
    pub response: Option<String>,
    pub cancelled: bool,
}

pub struct CommandEngine {
    pub policy: SafetyPolicy,
    pub cancel: CancellationToken,
}

impl Default for CommandEngine {
    fn default() -> Self {
        Self {
            policy: SafetyPolicy::default(),
            cancel: CancellationToken::new(),
        }
    }
}

impl CommandEngine {
    pub fn plan(
        &self,
        transcript: &str,
        context: &ExecutionContext,
        provider: Option<&dyn IntentProvider>,
    ) -> Result<ActionPlan, EngineError> {
        if let Some(plan) = crate::command::parse_local(transcript) {
            return Ok(plan);
        }
        provider
            .ok_or(EngineError::NoProvider)?
            .interpret(transcript, context)
            .map_err(EngineError::Provider)
    }

    /// The flag reports recovery from a provider error. Never retry a dispatched action.
    pub fn plan_with_preference(
        &self,
        transcript: &str,
        context: &ExecutionContext,
        provider: Option<&dyn IntentProvider>,
        prefer: bool,
    ) -> Result<(ActionPlan, bool), EngineError> {
        if prefer && let Some(provider) = provider {
            self.cancel.check().map_err(|_| EngineError::Cancelled)?;
            let local = crate::parse_local(transcript);
            if let Some(plan) = &local
                && matches!(
                    plan.actions.as_slice(),
                    [Action::Stop] | [Action::TypeText { .. }]
                )
            {
                return Ok((plan.clone(), false));
            }
            let result = provider.interpret(transcript, context);
            self.cancel.check().map_err(|_| EngineError::Cancelled)?;
            return match result {
                Ok(plan) => Ok((plan, false)),
                Err(reason) => local
                    .map(|plan| (plan, true))
                    .ok_or(EngineError::Provider(reason)),
            };
        }
        self.plan(transcript, context, provider).map(|p| (p, false))
    }

    pub fn execute(
        &self,
        plan: &ActionPlan,
        context: &ExecutionContext,
        executor: &dyn ActionExecutor,
        confirmed: bool,
    ) -> Result<RunReport, EngineError> {
        match self.policy.evaluate(plan, confirmed) {
            PolicyDecision::Allow => {}
            PolicyDecision::NeedsConfirmation { actions } => {
                return Ok(RunReport {
                    needs_confirmation: actions,
                    question: Some("Confirma esta ação antes de continuar.".into()),
                    ..Default::default()
                });
            }
            PolicyDecision::Deny { reason } => return Err(EngineError::InvalidPlan(reason)),
        }
        let mut report = RunReport {
            question: plan.question.clone(),
            response: plan.response.clone(),
            ..Default::default()
        };
        for action in &plan.actions {
            if self.cancel.check().is_err() {
                report.cancelled = true;
                return Err(EngineError::Cancelled);
            }
            if matches!(action, Action::Stop) {
                self.cancel.cancel();
                report.cancelled = true;
                return Ok(report);
            }
            let outcome = executor
                .execute(action, context, &self.cancel)
                .map_err(|e| {
                    if self.cancel.is_cancelled() {
                        EngineError::Cancelled
                    } else {
                        EngineError::Executor(e)
                    }
                })?;
            if self.cancel.check().is_err() {
                report.cancelled = true;
                return Err(EngineError::Cancelled);
            }
            report.unverified |= !outcome.verified;
            report.summaries.push(outcome.summary);
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct FakeExecutor;
    impl ActionExecutor for FakeExecutor {
        fn execute(
            &self,
            action: &Action,
            _: &ExecutionContext,
            _: &CancellationToken,
        ) -> Result<ActionOutcome, String> {
            Ok(ActionOutcome {
                summary: format!("{action:?}"),
                verified: true,
            })
        }
    }
    #[test]
    fn engine_prefers_local_commands() {
        let engine = CommandEngine::default();
        let plan = engine
            .plan("aumenta o volume", &ExecutionContext::default(), None)
            .unwrap();
        assert_eq!(plan.actions, vec![Action::VolumeUp { steps: 2 }]);
    }
    #[test]
    fn engine_does_not_run_destructive_action_without_confirmation() {
        let engine = CommandEngine::default();
        let plan = ActionPlan::single(Action::Shutdown);
        let report = engine
            .execute(&plan, &ExecutionContext::default(), &FakeExecutor, false)
            .unwrap();
        assert_eq!(report.needs_confirmation, vec![0]);
    }
}

#[test]
fn provider_preference_reaches_ai_but_preserves_offline_and_stop() {
    struct Model;
    impl IntentProvider for Model {
        fn interpret(&self, s: &str, _: &ExecutionContext) -> Result<ActionPlan, String> {
            match s {
                "minimizar janela" => Ok(ActionPlan::single(Action::MaximizeWindow { app: None })),
                "fechar brave" => Err("offline".into()),
                _ => panic!("reserved local command reached model"),
            }
        }
    }
    let engine = CommandEngine::default();
    let route = |s, first| {
        engine
            .plan_with_preference(s, &Default::default(), Some(&Model), first)
            .unwrap()
    };
    assert!(matches!(
        route("minimizar janela", false).0.actions[0],
        Action::MinimizeWindow { .. }
    ));
    assert!(matches!(
        route("minimizar janela", true).0.actions[0],
        Action::MaximizeWindow { .. }
    ));
    let (plan, recovered) = route("fechar brave", true);
    assert!(recovered && plan.actions[0].requires_confirmation());
    assert_eq!(route("para", true).0.actions, [Action::Stop]);
    assert!(matches!(
        route("escreve teste", true).0.actions[0],
        Action::TypeText { .. }
    ));
    engine.cancel.cancel();
    assert!(matches!(
        engine.plan_with_preference("fechar brave", &Default::default(), Some(&Model), true),
        Err(EngineError::Cancelled)
    ));
}
