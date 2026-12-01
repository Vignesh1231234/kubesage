use thiserror::Error;

/// Top-level error type for kubesage.
#[derive(Debug, Error)]
pub enum KubesageError {
    #[error("no Kubernetes cluster connection: {0}")]
    KubeConnection(String),

    #[error("resource not found: {0}")]
    NotFound(String),

    #[error(
        "no input provided; paste an error, pipe via stdin, or use `kubesage diagnose pod/<name>`"
    )]
    NoInput,

    #[error("rule error: {0}")]
    Rule(String),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Regex(#[from] regex::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}
