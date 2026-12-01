# Changelog

All notable changes to KubeSage. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Semantic Versioning.

## [Unreleased]

## [0.1.0] - 2026-12-01

### Added
- `kubesage why` — diagnose pasted error text or stdin, offline.
- `kubesage diagnose pod/<name> -n <ns>` — (kube-rs cluster mode scaffolded; Stage 1 offline + piped kubectl).
- `kubesage scan`, `kubesage fix --dry-run`, `kubesage tui` (scaffolded).
- Offline rule engine: 20+ built-in Kubernetes failure rules (goal: 100+).
- Colored root-cause tree, confidence score, copy-paste kubectl fix, `--format pretty|json|markdown`, `--no-color`.
- `Cli` + `Diagnosis` + `Rule` + `Matcher` library API.
- Optional provider-agnostic LLM mode (scaffolded).
- Single static binary; `profile.release` strip + LTO + `panic=abort`.
- MIT license; community kit (CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, templates); CI + release workflows; docs/LAUNCH.md.
