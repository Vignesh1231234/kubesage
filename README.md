<p align="center">
  <img src="assets/banner.svg" alt="KubeSage animated banner" width="100%"/>
</p>

<h1 align="center">KubeSage</h1>
<p align="center"><b>"kubectl explain-error"</b> — paste or pipe <i>any</i> Kubernetes error and get the <b>root cause + exact fix in plain English</b>.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.74%2B-orange?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/>
  <img src="https://img.shields.io/badge/Kubernetes-326CE5?style=for-the-badge&logo=kubernetes&logoColor=white" alt="Kubernetes"/>
  <img src="https://img.shields.io/badge/kube--rs-0.88-326CE5?style=for-the-badge" alt="kube-rs"/>
  <img src="https://img.shields.io/badge/clap-4-5E5E5E?style=for-the-badge" alt="clap"/>
  <img src="https://img.shields.io/badge/ratatui-0.29-FB8C00?style=for-the-badge" alt="ratatui"/>
  <img src="https://img.shields.io/badge/tokio-1-4EAA25?style=for-the-badge" alt="tokio"/>
</p>
<p align="center">
  <img src="https://img.shields.io/badge/async-async%2Fawait-6E4AFF?style=flat-square" alt="async"/>
  <img src="https://img.shields.io/badge/TUI-ratatui-FB8C00?style=flat-square" alt="tui"/>
  <img src="https://img.shields.io/badge/CLI-clap-5E5E5E?style=flat-square" alt="cli"/>
  <img src="https://img.shields.io/badge/offline-first-22C55E?style=flat-square" alt="offline-first"/>
  <img src="https://img.shields.io/badge/LLM-optional-7C3AED?style=flat-square" alt="llm"/>
  <img src="https://img.shields.io/badge/privacy-no%20telemetry-0EA5E9?style=flat-square" alt="privacy"/>
  <img src="https://img.shields.io/badge/unsafe-forbidden-DC2626?style=flat-square" alt="forbid unsafe"/>
  <img src="https://img.shields.io/badge/license-MIT-22C55E?style=flat-square" alt="MIT"/>
</p>

<p align="center">
  <a href="https://github.com/Vignesh1231234/kubesage/actions/workflows/ci.yml"><img src="https://github.com/Vignesh1231234/kubesage/actions/workflows/ci.yml/badge.svg" alt="CI"/></a>
  <img src="https://img.shields.io/crates/v/kubesage.svg" alt="crates.io"/>
  <img src="https://img.shields.io/badge/install-one%20command-success" alt="install"/>
</p>

---

## ✨ Live demo (animated)

<p align="center"><img src="assets/demo.svg" alt="KubeSage animated terminal demo" width="85%"/></p>

```console
$ kubesage why 'pod web-1 OOMKilled exit code 137'
+-----------+----------+------------+-----------+
| RULE      | TITLE    | CONFIDENCE | CATEGORY  |
+===============================================+
| OOMKILLED | OOMKilled| 97%        | resources |
+-----------+----------+------------+-----------+
root cause: container killed because it exceeded its memory limit...
copy-paste kubectl: kubectl top pod web-1 -n default
```

## 🏗️ Architecture

<p align="center"><img src="assets/architecture.svg" alt="KubeSage architecture" width="92%"/></p>

## 🎬 Video

Prefer a real recording? `kubectl describe pod x | kubesage tui` + any screen recorder, or run the offline demo above. An animated terminal recording is embedded in **`assets/demo.svg`** (renders on GitHub).

---

## 📊 Statistics

| Metric | Value |
|---|---|
| **Built-in rules** | **112** (offline, data-driven) |
| **Output formats** | `pretty`, `json`, `markdown` |
| **Modes** | offline · kube-rs · `scan` · `fix --dry-run` · `tui` · optional LLM |
| **Runtime deps (Kubernetes)** | kube-rs `0.88.1` + `k8s-openapi 0.21` + `tokio` |
| **Unsafe code** | `#![forbid(unsafe_code)]` |
| **Network** | none (offline); optional LLM only if you configure it |
| **Telemetry** | **none** |
| **Static binary** | yes · strip + LTO + `panic=abort` |
| **License** | MIT |
| **Rust** | 1.74+ |

### Skills
`Rust` · `clap` · `kube-rs` · `k8s-openapi` · `tokio` · `ratatui` · `crossterm` · `serde` · `reqwest` · `thiserror` · `anyhow` · `regex` · `owo-colors` · `comfy-table` · `Kubernetes` · `CI/CD` · `GitHub Actions`

---

## 🚀 Useful in under 60 seconds

```bash
cargo install kubesage
kubesage why 'pod web-1 CrashLoopBackOff'        # offline, instant
kubectl describe pod web-1 | kubesage why        # pipe any kubectl output
kubesage diagnose pod/web-1 -n prod              # live cluster (kube-rs)
kubesage scan                                    # cluster-wide health
kubesage fix --dry-run                           # copy-paste kubectl (never mutates)
kubesage tui                                     # interactive TUI
```

## 🔌 Optional LLM (provider-agnostic, offline rules always run first)

```bash
export KUBESAGE_LLM_BASE_URL="http://localhost:11434/v1"
export KUBESAGE_LLM_MODEL="qwen2.5:0.5b"
export KUBESAGE_LLM_API_KEY="..."        # never stored; fully local works (Ollama)
kubesage why 'pod web-1 CrashLoopBackOff'
```

## 📦 Install

```bash
cargo install kubesage
# or: brew install Vignesh1231234/tap/kubesage
# or: docker run --rm -it ghcr.io/Vignesh1231234/kubesage kubesage why '...'
# or download a prebuilt static binary from GitHub Releases
```

## ✅ Verify

```bash
cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test --all && cargo build --release
```

## 🤝 Contributing

New **rules are data**! See [CONTRIBUTING.md](CONTRIBUTING.md) + **10 good-first-issues** in [issues/](issues/). CI runs `fmt`, `clippy`, `test`, `build`. License **MIT**.

---

<p align="center">Built with Rust 🦀 · <b>MIT</b> · no telemetry · offline-first.</p>
