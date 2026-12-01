# 🚀 LAUNCH.md — ready-to-post copy

> Fill `assets/banner.png`, `assets/demo.gif`, repo URL, and contact. Post once CI is green.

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
- offline rule engine, 100+ common Kubernetes failure patterns → plain-English root cause + confidence + copy-paste kubectl fix
- optional provider-agnostic LLM (Ollama/OpenAI-compatible/Anthropic) via env key; no telemetry; works fully local
- `kubesage diagnose pod/x`, `kubesage scan`, `kubesage fix --dry-run`, `kubesage tui`
- single static Rust binary; one-command install (cargo/brew/docker/releases); MIT

Repo: https://github.com/example/kubesage
```

---

## Reddit

### r/rust
**Title:** `KubeSage: a single-static-binary Kubernetes error explainer in Rust (offline rule engine + optional LLM)`
**Body:** "Built with clap + tokio + kube-rs + ratatui. `kubesage why` is fully offline. 100+ data-driven rules. `#![forbid(unsafe_code)]`, clippy-clean, typed `thiserror`, tests, CI matrix. MIT. Contributions welcome — new rules are data. Repo: ..."

### r/selfhosted
**Title:** `Self-hosted 'kubectl explain-error' — no telemetry, fully local, optional local LLM`
**Body:** "KubeSage runs locally, no data leaves your machine, offline mode touches nothing. Optional LLM can point at your self-hosted Ollama. Single static binary. ..."

### r/devops
**Title:** `Stop Googling Kubernetes errors — `kubesage why` prints root cause + exact kubectl fix`
**Body:** "Paste any error. CrashLoopBackOff, ImagePullBackOff, OOMKilled, Pending, FailedMount, RBAC, PVC, probes... Get root cause + confidence + copy-paste kubectl. Works offline. Pipe kubectl output. `kubesage scan` for cluster health. MIT. ..."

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
2/ Offline rule engine: 100+ known failures.
CrashLoopBackOff, ImagePullBackOff, OOMKilled, Pending, FailedScheduling,
Insufficient cpu/memory, Pending PVC, FailedMount, RBAC Forbidden,
expired token, x509, connection refused, DNS, probe failed,
CreateContainerConfigError, taints, affinity, Evicted, stuck Terminating,
CRD missing, quota, Secret/ConfigMap missing, NotReady, CSI... 
→ confidence score + copy-paste kubectl.
```
```
3/ No telemetry. No cluster needed for `why`. Fully local.
Optional provider-agnostic LLM (Ollama/OpenAI/Anthropic) via env key.

One command: `cargo install kubesage`
Static binary / brew / docker / GitHub Releases.

MIT · single binary · `#![forbid(unsafe_code)]`
repo: https://github.com/example/kubesage
```

---

## Product Hunt

**Name:** KubeSage
**Tagline:** `kubectl explain-error` — root cause + exact fix in plain English.
**Description:** KubeSage turns any Kubernetes error into a clear root cause and copy-paste `kubectl` fix. Offline-first, no telemetry, single static Rust binary, optional local LLM. Free & MIT.
**Categories:** Developer Tools, DevOps, Kubernetes, CLI, Open Source.
**First comment (maker):** "Hi PH! Built KubeSage for SREs/devs drowning in cryptic kubectl errors. `kubesage why` is instant + offline; `kubesage scan` for cluster health; `kubesage tui`. One-command install; MIT. Would love feedback + rule contributions!"

---

## Key links
- Install: `cargo install kubesage` / brew / docker / Releases
- Docs: `docs/rules.md`, `docs/llm.md`
- Contribute: `CONTRIBUTING.md` + `issues/`
