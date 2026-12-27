#[derive(Debug, PartialEq, Eq)]
pub enum TaskComplexity {
    Low,
    Medium,
    High,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RouterPolicy {
    pub cheap_model: String,
    pub strong_model: String,
    pub max_cheap_tokens: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RouteDecision {
    pub complexity: TaskComplexity,
    pub model: String,
    pub fallback_model: Option<String>,
    pub reason: String,
}

pub fn route_request(
    prompt: &str,
    estimated_tokens: usize,
    policy: &RouterPolicy,
) -> RouteDecision {
    let lower = prompt.to_lowercase();
    let has_critical_signal = lower.contains("panic")
        || lower.contains("traceback")
        || lower.contains("stacktrace")
        || lower.contains("fatal");

    if has_critical_signal || estimated_tokens > policy.max_cheap_tokens {
        RouteDecision {
            complexity: TaskComplexity::High,
            model: policy.strong_model.clone(),
            fallback_model: Some(policy.cheap_model.clone()),
            reason: "high complexity or token budget exceeded".to_string(),
        }
    } else if estimated_tokens > policy.max_cheap_tokens / 2 {
        RouteDecision {
            complexity: TaskComplexity::Medium,
            model: policy.strong_model.clone(),
            fallback_model: Some(policy.cheap_model.clone()),
            reason: "moderate context size".to_string(),
        }
    } else {
        RouteDecision {
            complexity: TaskComplexity::Low,
            model: policy.cheap_model.clone(),
            fallback_model: Some(policy.strong_model.clone()),
            reason: "short prompt within cheap budget".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_policy() -> RouterPolicy {
        RouterPolicy {
            cheap_model: "fast-small".to_string(),
            strong_model: "strong-main".to_string(),
            max_cheap_tokens: 500,
        }
    }

    #[test]
    fn routes_short_prompt_to_cheap_model() {
        let d = route_request("resume este texto", 80, &default_policy());
        assert_eq!(d.model, "fast-small");
        assert_eq!(d.complexity, TaskComplexity::Low);
    }

    #[test]
    fn routes_stacktrace_to_strong_model_with_fallback() {
        let d = route_request("RUST PANIC stacktrace here", 120, &default_policy());
        assert_eq!(d.model, "strong-main");
        assert_eq!(d.fallback_model.as_deref(), Some("fast-small"));
    }
}
