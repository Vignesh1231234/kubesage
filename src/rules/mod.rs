//! Offline Kubernetes rule engine.

pub mod registry;

use regex::Regex;
use serde::{Deserialize, Serialize};

/// A matcher used to detect a known failure pattern in error text/events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Matcher {
    /// Case-insensitive substring match.
    Contains(String),
    /// Regular expression (case-insensitive applied by caller if desired).
    Regex(String),
}

impl Matcher {
    /// Returns true if this matcher fires against `text`.
    pub fn is_match(&self, text: &str) -> bool {
        match self {
            Matcher::Contains(needle) => text.to_lowercase().contains(&needle.to_lowercase()),
            Matcher::Regex(pattern) => Regex::new(pattern)
                .map(|re| re.is_match(text))
                .unwrap_or(false),
        }
    }
}

/// A single known Kubernetes failure pattern with cause + fix.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub title: String,
    pub category: String,
    /// At least one matcher must fire.
    pub matchers: Vec<Matcher>,
    /// Human-readable root cause in plain English.
    pub cause: String,
    /// Ordered remediation steps.
    pub fix: Vec<String>,
    /// Copy-paste kubectl commands (safe; read-only or clearly destructive-marked).
    pub kubectl_fix: Vec<String>,
    /// Baseline confidence 0.0..=1.0.
    pub confidence: f32,
    /// Reference URLs (docs).
    pub references: Vec<String>,
}

impl Rule {
    /// Number of matchers that fire against `text`.
    pub fn match_count(&self, text: &str) -> usize {
        self.matchers.iter().filter(|m| m.is_match(text)).count()
    }

    /// True if at least one matcher fires.
    pub fn applies_to(&self, text: &str) -> bool {
        self.match_count(text) > 0
    }
}

/// Built-in rule registry (embedded; users can extend via drop-in files in later stages).
pub fn rules() -> Vec<Rule> {
    registry::builtin_rules()
}
