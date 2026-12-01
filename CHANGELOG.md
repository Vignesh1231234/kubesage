# Changelog

All notable changes to KubeSage. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Semantic Versioning.

## [Unreleased]

## [0.1.0] - 2026-12-01

### Added
- `kubesage why` — diagnose pasted error text or stdin, fully offline.
- `kubesage diagnose pod/<name> -n <ns>` — live cluster diagnosis via kube-rs, with piped `kubectl` fallback.
- `kubesage scan` — cluster-wide health scan via kube-rs, with piped-text fallback.
- `kubesage fix --dry-run` — order-preserving, deduplicated copy-paste kubectl fixes; never executes anything.
- `kubesage tui` — interactive ratatui UI (list + details, `↑/↓`/`j/k`, `q`/Esc), offline-first.
- Offline rule engine with **112 built-in Kubernetes failure rules** across network, scheduling, storage, container, resources, node, security, lifecycle, API, image, RBAC, probes, pod, and config.
- Colored root-cause tree, confidence score, rule ids, references, and copy-paste kubectl fixes.
- `--format pretty|json|markdown` and `--no-color` (now truly ANSI-free for tables and details).
- Optional provider-agnostic LLM mode (`KUBESAGE_LLM_BASE_URL`, `KUBESAGE_LLM_API_KEY`, `KUBESAGE_LLM_MODEL`); offline rules always run first, keys are never stored, and it works fully locally with Ollama/llama.cpp.
- Single static binary; `profile.release` strip + LTO + `panic=abort`; `#![forbid(unsafe_code)]`.
- Real project media generated from the running CLI: 7 PNG screenshots, an autoplaying `assets/demo.gif`, and `assets/demo.mp4`.
- MIT license; community kit (CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, templates); CI + release workflows; `docs/LAUNCH.md`.

### Fixed
- `--no-color` previously left ANSI escapes in the detailed diagnosis output and table; it is now fully plain for pipes, logs, CI, and screenshots.
- `kubesage fix` printed the same kubectl command once per matching rule; output is now deduplicated while preserving order.
- CLI help no longer describes completed kube-rs/TUI/LLM features as “scaffolded”.
