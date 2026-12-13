use crate::action::{ActionPlan, Risk};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyDecision {
    Allow,
    NeedsConfirmation { actions: Vec<usize> },
    Deny { reason: String },
}

#[derive(Debug, Clone)]
pub struct SafetyPolicy {
    pub max_actions: usize,
    pub confirm_high_risk: bool,
}

impl Default for SafetyPolicy {
    fn default() -> Self {
        Self {
            max_actions: 12,
            confirm_high_risk: true,
        }
    }
}

impl SafetyPolicy {
    pub fn evaluate(&self, plan: &ActionPlan, explicitly_confirmed: bool) -> PolicyDecision {
        if let Err(reason) = plan.validate_shape(self.max_actions) {
            return PolicyDecision::Deny {
                reason: reason.to_owned(),
            };
        }
        let high_risk: Vec<usize> = plan
            .actions
            .iter()
            .enumerate()
            .filter_map(|(index, action)| (action.risk() == Risk::High).then_some(index))
            .collect();
        if self.confirm_high_risk && !explicitly_confirmed && !high_risk.is_empty() {
            return PolicyDecision::NeedsConfirmation { actions: high_risk };
        }
        PolicyDecision::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    #[test]
    fn destructive_actions_need_explicit_confirmation() {
        let policy = SafetyPolicy::default();
        let plan = ActionPlan::single(Action::Shutdown);
        assert_eq!(
            policy.evaluate(&plan, false),
            PolicyDecision::NeedsConfirmation { actions: vec![0] }
        );
        assert_eq!(policy.evaluate(&plan, true), PolicyDecision::Allow);
    }
    #[test]
    fn closing_an_application_needs_confirmation() {
        let policy = SafetyPolicy::default();
        let plan = ActionPlan::single(Action::CloseApp {
            app: "discord".into(),
        });
        assert_eq!(
            policy.evaluate(&plan, false),
            PolicyDecision::NeedsConfirmation { actions: vec![0] }
        );
    }

    #[test]
    fn oversized_plan_is_denied() {
        let policy = SafetyPolicy {
            max_actions: 1,
            confirm_high_risk: true,
        };
        let plan = ActionPlan {
            actions: vec![Action::Stop, Action::Stop],
            ..Default::default()
        };
        assert!(matches!(
            policy.evaluate(&plan, false),
            PolicyDecision::Deny { .. }
        ));
    }
}
