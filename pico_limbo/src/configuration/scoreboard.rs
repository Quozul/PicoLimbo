use crate::configuration::require_boolean::{require_false, require_true};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum ScoreboardConfig {
    Enabled(EnabledScoreboardConfig),
    Disabled(DisabledScoreboardConfig),
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnabledScoreboardConfig {
    #[serde(deserialize_with = "require_true")]
    enabled: bool,
    pub title: String,
    /// Lines displayed in the sidebar, from top to bottom.
    /// `%online%` and `%max_players%` placeholders are replaced when a player joins.
    pub lines: Vec<String>,
}

#[derive(Deserialize, Serialize, Default)]
pub struct DisabledScoreboardConfig {
    #[serde(deserialize_with = "require_false")]
    enabled: bool,
}

impl Default for ScoreboardConfig {
    fn default() -> Self {
        Self::Enabled(EnabledScoreboardConfig {
            enabled: false,
            title: "<bold>PicoLimbo</bold>".to_string(),
            lines: vec!["<gray>Players: <white>%online%/%max_players%</white></gray>".to_string()],
        })
    }
}
