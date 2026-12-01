//! Output rendering: colored root-cause tree, tables, JSON.

use comfy_table::{Cell, Color, Table};
use owo_colors::OwoColorize;

use crate::diagnosis::Diagnosis;

/// Render a summary table of diagnoses. When `color` is false, emit plain text
/// (no ANSI escapes) so output is safe for pipes, logs, CI, and screenshots.
pub fn render_table(diags: &[Diagnosis], color: bool) -> String {
    let mut table = Table::new();
    table.set_header(vec!["Rule", "Title", "Confidence", "Category"]);
    for d in diags {
        let conf = format!("{:.0}%", d.confidence * 100.0);
        let rule_cell = if color {
            Cell::new(&d.rule_id).fg(Color::Cyan)
        } else {
            Cell::new(&d.rule_id)
        };
        let conf_cell = if color {
            Cell::new(conf).fg(confidence_color(d.confidence))
        } else {
            Cell::new(conf)
        };
        table.add_row(vec![
            rule_cell,
            Cell::new(&d.title),
            conf_cell,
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

fn bold(s: &str, color: bool) -> String {
    if color {
        format!("{}", s.bold())
    } else {
        s.to_string()
    }
}

fn bold_cyan(s: &str, color: bool) -> String {
    if color {
        format!("{}", s.bold().cyan())
    } else {
        s.to_string()
    }
}

fn green(s: &str, color: bool) -> String {
    if color {
        format!("{}", s.green())
    } else {
        s.to_string()
    }
}

fn bold_green(s: &str, color: bool) -> String {
    if color {
        format!("{}", s.bold().green())
    } else {
        s.to_string()
    }
}

fn dimmed(s: &str, color: bool) -> String {
    if color {
        format!("{}", s.dimmed())
    } else {
        s.to_string()
    }
}

fn bright_blue(s: &str, color: bool) -> String {
    if color {
        format!("{}", s.bright_blue())
    } else {
        s.to_string()
    }
}

fn yellow(s: &str, color: bool) -> String {
    if color {
        format!("{}", s.yellow())
    } else {
        s.to_string()
    }
}

/// Render detailed diagnoses (tree + kubectl fixes). `color` controls ANSI output.
pub fn render_details(diags: &[Diagnosis], color: bool) -> String {
    if diags.is_empty() {
        return yellow("No known pattern matched.", color);
    }
    let mut out = String::new();
    for (i, d) in diags.iter().enumerate() {
        out.push_str(&format!(
            "\n{} {}\n",
            bold(&format!("[{}.]", i + 1), color),
            bold_cyan(&d.title, color)
        ));
        out.push_str(&format!(
            "    confidence: {}\n",
            green(&format!("{:.0}%", d.confidence * 100.0), color)
        ));
        out.push_str(&format!("    rule: {}\n", dimmed(&d.rule_id, color)));
        out.push_str(&format!("\n    {}\n", bold("root cause", color)));
        out.push_str(&format!("    {}\n", d.root_cause));
        out.push_str(&format!("\n    {}\n", bold("fix", color)));
        for f in &d.fix {
            out.push_str(&format!("      - {}\n", f));
        }
        if !d.kubectl_fix.is_empty() {
            out.push_str(&format!(
                "\n    {}\n",
                bold_green("copy-paste kubectl", color)
            ));
            for k in &d.kubectl_fix {
                out.push_str(&format!("      {}\n", bright_blue(k, color)));
            }
        }
        if !d.references.is_empty() {
            out.push_str(&format!(
                "\n    {}\n",
                bold(&dimmed("references", color), color)
            ));
            for r in &d.references {
                out.push_str(&format!("      {}\n", dimmed(r, color)));
            }
        }
    }
    out
}

/// JSON output.
pub fn render_json(diags: &[Diagnosis]) -> String {
    serde_json::to_string_pretty(diags).unwrap_or_else(|_| "[]".to_string())
}
