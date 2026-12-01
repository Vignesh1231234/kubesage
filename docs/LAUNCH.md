# 🚀 LAUNCH.md — ready-to-post copy

> Assets are real: `assets/banner.svg`, `assets/demo.gif`, `assets/demo.mp4`,
> and `assets/screenshots/`. Repo: https://github.com/Vignesh1231234/kubesage
> Post once CI is green.

---

## Hacker News — `Show HN`

**Title:** `Show HN: KubeSage – "kubectl explain-error", offline + Rust, single static binary`

**Body:**
```
I built KubeSage because every time kubectl says CrashLoopBackOff / ImagePullBackOff /
OOMKilled / Pending / FailedMount / Forbidden / "0/3 nodes are available", I lose time
figuring out the real cause and the exact next command.

KubeSage:
- `kubesage why '<error>'` or pipe `kubectl ... | kubesage why`
- offline rule engine: 112 common Kubernetes failure patterns → plain-English root
  cause + confidence + copy-paste kubectl fix
- optional provider-agnostic LLM (Ollama/OpenAI-compatible) via env vars; no telemetry;
  works fully local; offline rules always run first
- `kubesage diagnose pod/x`, `kubesage scan`, `kubesage fix --dry-run`, `kubesage tui`
- single static Rust binary; `cargo install --git` today; MIT

Repo: https://github.com/Vignesh1231234/kubesage
```

---

## Reddit

### r/rust
**Title:** `KubeSage: a single-static-binary Kubernetes error explainer in Rust (offline rule engine + optional LLM)`

**Body:** "Built with clap + tokio + kube-rs + ratatui. `kubesage why` is fully
offline. 112 data-driven rules. `#![forbid(unsafe_code)]`, clippy-clean, typed
`thiserror`, tests, CI matrix. MIT. Contributions welcome — new rules are data.
Repo: https://github.com/Vignesh1231234/kubesage"

### r/selfhosted
**Title:** `Self-hosted 'kubectl explain-error' — no telemetry, fully local, optional local LLM`

**Body:** "KubeSage runs locally; no data leaves your machine, and offline mode
touches nothing. Optional LLM can point at your self-hosted Ollama. Single static
binary. 112 rules. MIT. Repo: https://github.com/Vignesh1231234/kubesage"

### r/devops
**Title:** `Stop Googling Kubernetes errors — kubesage why prints root cause + exact kubectl fix`

**Body:** "Paste any error. CrashLoopBackOff, ImagePullBackOff, OOMKilled, Pending,
FailedMount, RBAC, PVC, probes, scheduling, TLS, DNS... Get root cause + confidence
+ copy-paste kubectl. Works offline. Pipe kubectl output. `kubesage scan` for
cluster health. MIT. Repo: https://github.com/Vignesh1231234/kubesage"

---

## X / Twitter

**Thread:**
```
1/ I got tired of Googling Kubernetes errors.

So I built KubeSage — "kubectl explain-error". 🦀

Paste ANY K8s error → plain-English root cause + exact kubectl fix. Offline. Single static binary. MIT.

kubesage why 'pod x CrashLoopBackOff'
kubectl describe pod x | kubesage why

🧵
```
```
2/ Offline rule engine: 112 known failures across 14 categories.
CrashLoopBackOff, ImagePullBackOff, OOMKilled, Pending, FailedScheduling,
Insufficient cpu/memory, Pending PVC, FailedMount, RBAC Forbidden,
expired token, x509, connection refused, DNS, probe failed,
CreateContainerConfigError, taints, affinity, Evicted, stuck Terminating,
CRD missing, quota, Secret/ConfigMap missing, NotReady, CSI...
→ confidence score + copy-paste kubectl.
```
```
3/ No telemetry. No cluster needed for `why`. Fully local.
Optional OpenAI-compatible LLM (Ollama/vLLM/llama.cpp/hosted) via env vars.

Install today: cargo install --git https://github.com/Vignesh1231234/kubesage
Static binary · MIT · #![forbid(unsafe_code)]

repo: https://github.com/Vignesh1231234/kubesage
```

---

## Product Hunt

**Name:** KubeSage
**Tagline:** `kubectl explain-error` — root cause + exact fix in plain English.
**Description:** KubeSage turns any Kubernetes error into a clear root cause and
copy-paste `kubectl` fix. Offline-first, no telemetry, single static Rust binary,
optional local LLM. Free & MIT.
**Categories:** Developer Tools, DevOps, Kubernetes, CLI, Open Source.
**First comment (maker):** "Hi PH! Built KubeSage for SREs/devs drowning in cryptic
kubectl errors. `kubesage why` is instant + offline; `kubesage scan` for cluster
health; `kubesage tui`. Install with `cargo install --git`; MIT. Would love
feedback + rule contributions!"

---

## Key links
- Repo: https://github.com/Vignesh1231234/kubesage
- Install: `cargo install --git https://github.com/Vignesh1231234/kubesage`
- Rules: [`docs/rules.md`](rules.md)
- LLM: [`docs/llm.md`](llm.md)
- Contribute: [`CONTRIBUTING.md`](../CONTRIBUTING.md) + [`issues/`](../issues/)
