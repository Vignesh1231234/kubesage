//! Command-line interface.

use clap::{Parser, Subcommand, ValueEnum};

/// kubesage — kubectl explain-error.
#[derive(Parser, Debug)]
#[command(
    name = "kubesage",
    version,
    about = "Paste or pipe any Kubernetes error and get the root cause and exact fix in plain English.",
    long_about = None
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Disable colored output.
    #[arg(long, global = true)]
    pub no_color: bool,

    /// Output format.
    #[arg(long, global = true, value_enum, default_value_t = Format::Pretty)]
    pub format: Format,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum Format {
    Pretty,
    Json,
    Markdown,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Diagnose a pasted error (arg) or pipe it via stdin.
    Why {
        /// The error text. If omitted, read from stdin.
        error: Option<String>,
    },

    /// Diagnose a live resource with kube-rs (or pipe `kubectl describe` output).
    Diagnose {
        /// Resource reference, e.g. `pod/<name>`.
        resource: String,
        /// Namespace.
        #[arg(short, long, default_value = "default")]
        namespace: String,
        /// Also pipe kubectl output; reads stdin if not connected to a cluster.
        #[arg(long)]
        from_stdin: bool,
    },

    /// Cluster-wide health scan with kube-rs (or pipe `kubectl get/describe` text).
    Scan,

    /// Print copy-paste kubectl fixes (safe: kubesage never executes them).
    Fix {
        /// The error text. If omitted, read from stdin.
        error: Option<String>,
        /// Only print; never execute. (kubesage never executes fixes anyway.)
        #[arg(long, default_value_t = true)]
        dry_run: bool,
    },

    /// Interactive ratatui TUI.
    Tui,
}
