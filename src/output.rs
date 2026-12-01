//! Output rendering: colored root-cause tree, tables, JSON.

use comfy_table::{Cell, Color, Table};
use owo_colors::OwoColorize;

use crate::diagnosis::Diagnosis;

/// Render a colored summary table of diagnoses.
pub fn render_table(diags: &[Diagnosis]) -> String {
    let mut table = Table::new();
    table.set_header(vec!["Rule", "Title", "Confidence", "Category"]);
    for d in diags {
        let conf = format!("{:.0}%", d.confidence * 100.0);
        table.add_row(vec![
            Cell::new(&d.rule_id).fg(Color::Cyan),
            Cell::new(&d.title),
            Cell::new(conf).fg(confidence_color(d.confidence)),
            Cell::new(&d.category),
        ]);
    }
    table.to_string()
}

fn confidence_color(c: f32) -> Color {
    if c >= 0.9 {
        Color::Green
    } else if c >= 0.75 {
        Color::Yellow
    } else {
        Color::Red
    }
}

/// Render detailed diagnoses (tree + kubectl fixes), colored.
pub fn render_details(diags: &[Diagnosis]) -> String {
    if diags.is_empty() {
        return format!("{}", "No known pattern matched.".yellow());
    }
    let mut out = String::new();
    for (i, d) in diags.iter().enumerate() {
        out.push_str(&format!(
            "\n{} {}\n",
            format!("[{}.]", i + 1).bold(),
            d.title.bold().cyan()
        ));
        out.push_str(&format!(
            "    confidence: {}\n",
            format!("{:.0}%", d.confidence * 100.0).green()
        ));
        out.push_str(&format!("    rule: {}\n", d.rule_id.dimmed()));
        out.push_str(&format!("\n    {}\n", "root cause".bold()));
        out.push_str(&format!("    {}\n", d.root_cause));
        out.push_str(&format!("\n    {}\n", "fix".bold()));
        for f in &d.fix {
            out.push_str(&format!("      - {}\n", f));
        }
        if !d.kubectl_fix.is_empty() {
            out.push_str(&format!("\n    {}\n", "copy-paste kubectl".bold().green()));
            for k in &d.kubectl_fix {
                out.push_str(&format!("      {}\n", k.bright_blue()));
            }
        }
        if !d.references.is_empty() {
            out.push_str(&format!("\n    {}\n", "references".bold().dimmed()));
            for r in &d.references {
                out.push_str(&format!("      {}\n", r.dimmed()));
            }
        }
    }
    out
}

/// JSON output.
pub fn render_json(diags: &[Diagnosis]) -> String {
    serde_json::to_string_pretty(diags).unwrap_or_else(|_| "[]".to_string())
}
