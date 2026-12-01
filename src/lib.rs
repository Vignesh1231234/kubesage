#![forbid(unsafe_code)]
pub mod cli;
pub mod diagnosis;
pub mod error;
pub mod kube;
pub mod llm;
pub mod output;
pub mod rules;
pub mod tui;

pub use diagnosis::{diagnose, Diagnosis};
pub use error::KubesageError;
pub use rules::{Matcher, Rule};
