//! Named starting points for the kernel.

pub const DEFAULT_MODEL: &str = "lfm3:1.7b";

#[derive(Debug, Clone)]
pub struct Scenario {
    pub name: String,
    pub goal: String,
    pub model: String,
}

impl Scenario {
    pub fn brief(goal: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            name: "brief".to_string(),
            goal: goal.into(),
            model: model.into(),
        }
    }
}
