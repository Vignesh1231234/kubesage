use std::io::{Read, Write};

use clap::Parser;
use kubesage::cli::{Cli, Commands, Format};
use kubesage::error::KubesageError;
use kubesage::output::{render_details, render_json, render_table};
use kubesage::{diagnose, rules::rules};

fn read_stdin() -> String {
    let mut buf = String::new();
    let _ = std::io::stdin().read_to_string(&mut buf);
    buf
}

fn get_input(arg: Option<String>) -> Result<String, KubesageError> {
    match arg {
        Some(s) if !s.trim().is_empty() => Ok(s),
        _ => {
            let s = read_stdin();
            if s.trim().is_empty() {
                Err(KubesageError::NoInput)
            } else {
                Ok(s)
            }
        }
    }
}

fn run(cli: Cli) -> Result<(), KubesageError> {
    let known = rules();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();

    match cli.command {
        Commands::Why { error } => {
            let text = get_input(error)?;
            let diags = diagnose(&text, &known);
            emit(&mut out, cli.format, &diags, !cli.no_color)?;
            // Stage 5: optional provider-agnostic LLM augmentation (offline rules always run first).
            if let Some(cfg) = kubesage::llm::LlmConfig::from_env() {
                let hints = render_json(&diags);
                let rt = tokio::runtime::Runtime::new()
                    .map_err(|e| KubesageError::KubeConnection(e.to_string()))?;
                match rt.block_on(kubesage::llm::explain(&cfg, &text, &hints)) {
                    Ok(s) if !s.trim().is_empty() => {
                        writeln!(out, "\n--- LLM explanation ({}) ---\n{}", cfg.model, s).ok();
                    }
                    Ok(_) => {}
                    Err(e) => eprintln!("kubesage: LLM unavailable (offline rules used): {e}"),
                }
            }
        }
        Commands::Diagnose {
            resource,
            namespace,
            from_stdin,
        } => {
            // Stage 2: kube-rs live cluster. Offline-first; falls back to piped kubectl.
            let mut fallback = String::new();
            if from_stdin {
                fallback = read_stdin();
            }
            let name = resource
                .strip_prefix("pod/")
                .unwrap_or(&resource)
                .to_string();
            let rt = tokio::runtime::Runtime::new()
                .map_err(|e| KubesageError::KubeConnection(e.to_string()))?;
            let diags = rt.block_on(kubesage::kube::diagnose_pod(
                &name, &namespace, &known, &fallback,
            ))?;
            emit(&mut out, cli.format, &diags, !cli.no_color)?;
        }
        Commands::Scan => {
            // Stage 3: cluster-wide health. Offline-first; falls back to piped kubectl.
            let fallback = read_stdin();
            let rt = tokio::runtime::Runtime::new()
                .map_err(|e| KubesageError::KubeConnection(e.to_string()))?;
            let diags = rt.block_on(kubesage::kube::scan_cluster(None, &known, &fallback))?;
            emit(&mut out, cli.format, &diags, !cli.no_color)?;
        }
        Commands::Fix { error, dry_run } => {
            let _ = dry_run; // kubesage never executes fixes.
            let text = get_input(error)?;
            let diags = diagnose(&text, &known);
            match cli.format {
                Format::Json => writeln!(out, "{}", render_json(&diags)).ok(),
                _ => {
                    // Order-preserving dedupe: multiple matched rules often share fixes.
                    let mut seen = std::collections::HashSet::new();
                    for d in &diags {
                        for k in &d.kubectl_fix {
                            if seen.insert(k.clone()) {
                                writeln!(out, "{k}").ok();
                            }
                        }
                    }
                    None
                }
            };
        }
        Commands::Tui => {
            // Stage 4: ratatui TUI. Offline-first; reads piped kubectl if stdin isn't a TTY.
            use std::io::IsTerminal;
            let mut text = String::new();
            if !std::io::stdin().is_terminal() {
                text = read_stdin();
            }
            let diags = diagnose(&text, &known);
            drop(out);
            kubesage::tui::run(diags)
                .map_err(|e| KubesageError::Other(anyhow::anyhow!("tui error: {e}")))?;
        }
    }
    Ok(())
}

fn emit(
    out: &mut dyn Write,
    format: Format,
    diags: &[kubesage::Diagnosis],
    color: bool,
) -> Result<(), KubesageError> {
    match format {
        Format::Json => writeln!(out, "{}", render_json(diags)).ok(),
        Format::Markdown => writeln!(out, "{}", render_markdown(diags)).ok(),
        Format::Pretty => {
            writeln!(out, "{}", render_table(diags, color)).ok();
            writeln!(out, "{}", render_details(diags, color)).ok();
            None
        }
    };
    Ok(())
}

fn render_markdown(diags: &[kubesage::Diagnosis]) -> String {
    let mut s = String::from("# KubeSage diagnosis\n\n");
    for d in diags {
        s.push_str(&format!(
            "## {} ({:.0}%)\n\n",
            d.title,
            d.confidence * 100.0
        ));
        s.push_str(&format!("**Root cause:** {}\n\n", d.root_cause));
        s.push_str("**Fix:**\n");
        for f in &d.fix {
            s.push_str(&format!("- {}\n", f));
        }
        s.push('\n');
        if !d.kubectl_fix.is_empty() {
            s.push_str("```sh\n");
            for k in &d.kubectl_fix {
                s.push_str(&format!("{}\n", k));
            }
            s.push_str("```\n\n");
        }
    }
    s
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("kubesage: error: {e}");
        std::process::exit(1);
    }
}
