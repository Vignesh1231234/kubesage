//! Root-cause diagnosis: match normalized error text against the offline rule engine.

use serde::{Deserialize, Serialize};

use crate::rules::Rule;

/// A single diagnosis produced from matching a rule.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnosis {
    pub rule_id: String,
    pub title: String,
    pub category: String,
    pub root_cause: String,
    pub confidence: f32,
    pub matched_patterns: usize,
    pub fix: Vec<String>,
    pub kubectl_fix: Vec<String>,
    pub references: Vec<String>,
}

impl Diagnosis {
    /// A small root-cause tree rendered as plain text.
    pub fn tree(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!(
            "KUBERNETES ERROR (matched rule: {})\n",
            self.rule_id
        ));
        s.push_str(&format!(
            "  reason: {} [confidence {:.0}%]\n",
            self.title,
            self.confidence * 100.0
        ));
        s.push_str(&format!("  category: {}\n", self.category));
        s.push_str(&format!("  root cause: {}\n", self.root_cause));
        s.push_str("  fixes:\n");
        for (i, f) in self.fix.iter().enumerate() {
            s.push_str(&format!("    {}. {}\n", i + 1, f));
        }
        if !self.kubectl_fix.is_empty() {
            s.push_str("  kubectl fix:\n");
            for k in &self.kubectl_fix {
                s.push_str(&format!("    $\n      {}\n", k));
            }
        }
        s
    }
}

/// Run `text` through `rules`, returning diagnoses sorted by confidence + match count.
pub fn diagnose(text: &str, rules: &[Rule]) -> Vec<Diagnosis> {
    let haystack = text;
    let mut out: Vec<Diagnosis> = rules
        .iter()
        .filter(|rule| rule.applies_to(haystack))
        .map(|rule| {
            let matched = rule.match_count(haystack);
            // boost confidence slightly when multiple patterns match, clamp to 0.99
            let boosted = (rule.confidence + 0.02 * (matched.saturating_sub(1) as f32)).min(0.99);
            Diagnosis {
                rule_id: rule.id.clone(),
                title: rule.title.clone(),
                category: rule.category.clone(),
                root_cause: rule.cause.clone(),
                confidence: boosted,
                matched_patterns: matched,
                fix: rule.fix.clone(),
                kubectl_fix: rule.kubectl_fix.clone(),
                references: rule.references.clone(),
            }
        })
        .collect();

    out.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.matched_patterns.cmp(&a.matched_patterns))
    });
    out
}
