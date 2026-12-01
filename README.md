<p align="center">
  <img src="assets/banner.svg" alt="KubeSage animated banner" width="100%"/>
</p>

<h1 align="center">KubeSage</h1>

<p align="center">
  <a href="https://github.com/Vignesh1231234/kubesage">
    <img src="https://readme-typing-svg.demolab.com?font=JetBrains+Mono&amp;weight=700&amp;size=24&amp;pause=1100&amp;color=22D3EE&amp;center=true&amp;vCenter=true&amp;width=900&amp;lines=kubectl+explain-error;Paste+any+Kubernetes+error;Get+root+cause+%2B+exact+fix;112+rules+%E2%80%A2+offline+%E2%80%A2+no+telemetry" alt="kubectl explain-error — paste any Kubernetes error, get root cause + exact fix"/>
  </a>
</p>

<p align="center">
  <b>Paste or pipe <i>any</i> Kubernetes error. Get the root cause, a confidence score, and the exact <code>kubectl</code> fix — in plain English.</b><br/>
  <sub>Offline-first · deterministic rule engine · kube-rs cluster mode · ratatui TUI · optional local LLM</sub>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.74%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Rust"/>
  <img src="https://img.shields.io/badge/Kubernetes-326CE5?style=for-the-badge&amp;logo=kubernetes&amp;logoColor=white" alt="Kubernetes"/>
  <img src="https://img.shields.io/badge/kube--rs-0.88-326CE5?style=for-the-badge" alt="kube-rs"/>
  <img src="https://img.shields.io/badge/Tokio-1.x-4EAA25?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Tokio"/>
  <img src="https://img.shields.io/badge/ratatui-0.29-FB8C00?style=for-the-badge" alt="ratatui"/>
  <img src="https://img.shields.io/badge/clap-4-5E5E5E?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="clap"/>
  <img src="https://img.shields.io/badge/MIT-22C55E?style=for-the-badge" alt="MIT license"/>
</p>

<p align="center">
  <a href="https://github.com/Vignesh1231234/kubesage/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Vignesh1231234/kubesage/ci.yml?branch=main&amp;style=for-the-badge&amp;logo=githubactions&amp;logoColor=white&amp;label=CI" alt="CI"/></a>
  <img src="https://img.shields.io/github/stars/Vignesh1231234/kubesage?style=for-the-badge&amp;logo=github" alt="Stars"/>
  <img src="https://img.shields.io/github/forks/Vignesh1231234/kubesage?style=for-the-badge&amp;logo=github" alt="Forks"/>
  <img src="https://img.shields.io/github/issues/Vignesh1231234/kubesage?style=for-the-badge&amp;logo=github" alt="Issues"/>
  <img src="https://img.shields.io/github/last-commit/Vignesh1231234/kubesage?style=for-the-badge&amp;logo=git" alt="Last commit"/>
  <img src="https://img.shields.io/github/repo-size/Vignesh1231234/kubesage?style=for-the-badge" alt="Repo size"/>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/offline--first-22C55E?style=flat-square" alt="offline-first"/>
  <img src="https://img.shields.io/badge/LLM-optional-7C3AED?style=flat-square" alt="LLM optional"/>
  <img src="https://img.shields.io/badge/privacy-no%20telemetry-0EA5E9?style=flat-square" alt="no telemetry"/>
  <img src="https://img.shields.io/badge/unsafe-forbidden-DC2626?style=flat-square" alt="forbid unsafe"/>
  <img src="https://img.shields.io/badge/fixes-dry--run%20only-0EA5E9?style=flat-square" alt="dry-run only"/>
  <img src="https://img.shields.io/badge/PRs-welcome-ff69b4?style=flat-square" alt="PRs welcome"/>
  <img src="https://img.shields.io/badge/good%20first%20issues-10-8B5CF6?style=flat-square" alt="10 good first issues"/>
</p>

<p align="center">
  <a href="#-see-it-in-action">Demo</a> ·
  <a href="#-screenshots">Screenshots</a> ·
  <a href="#-quickstart-60-seconds">Quickstart</a> ·
  <a href="#-commands">Commands</a> ·
  <a href="#-112-built-in-rules">Rules</a> ·
  <a href="#-optional-llm-offline-rules-always-run-first">LLM</a> ·
  <a href="#-install">Install</a> ·
  <a href="#-contributing">Contributing</a> ·
  <a href="#-star-history">Star history</a>
</p>

---

## 🎬 See it in action

<p align="center">
  <a href="assets/demo.mp4"><img src="assets/demo.gif" alt="Animated KubeSage terminal demo: OOMKilled → 97% confidence → root cause → kubectl fixes" width="92%"/></a>
</p>

<p align="center">
  <sub>▶ <a href="assets/demo.mp4"><b>Watch the MP4</b></a> · <a href="assets/demo.svg">animated SVG</a> · every frame is rendered from <b>real CLI output</b>, not a mockup.</sub>
</p>

```console
$ kubesage why 'pod web-1 OOMKilled exit code 137'
+-------------------+-----------------------------------+------------+-----------+
| Rule              | Title                             | Confidence | Category  |
+================================================================================+
| OOMKILLED         | OOMKilled                         | 97%        | resources |
|-------------------+-----------------------------------+------------+-----------|
| CGROUP_OOM        | cgroup OOM                        | 87%        | resources |
+-------------------+-----------------------------------+------------+-----------+

[1.] OOMKilled
    confidence: 97%
    rule: OOMKILLED

    root cause
    The container was killed by the kernel because it exceeded its memory limit
    (or node memory pressure).

    fix
      - Raise memory limits/requests for the container.
      - Profile actual memory usage; fix leaks or unbounded caches.
      - Check node memory pressure and other pods' usage.

    copy-paste kubectl
      kubectl top pod <name> -n <ns>
      kubectl describe pod <name> -n <ns>
```

---

## 📸 Screenshots

<table>
  <tr>
    <td width="50%" align="center" valign="top">
      <a href="assets/screenshots/01-why-oomkilled.png"><img src="assets/screenshots/01-why-oomkilled.png" alt="kubesage why OOMKilled screenshot" width="100%"/></a>
      <br/><sub><b>01 · why</b> — paste an error, get ranked root causes</sub>
    </td>
    <td width="50%" align="center" valign="top">
      <a href="assets/screenshots/02-pipe-kubectl.png"><img src="assets/screenshots/02-pipe-kubectl.png" alt="kubectl describe piped into kubesage why" width="100%"/></a>
      <br/><sub><b>02 · the real workflow</b> — pipe <code>kubectl describe</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top">
      <a href="assets/screenshots/03-json.png"><img src="assets/screenshots/03-json.png" alt="KubeSage JSON output" width="100%"/></a>
      <br/><sub><b>03 · JSON</b> — machine-readable for CI and dashboards</sub>
    </td>
    <td width="50%" align="center" valign="top">
      <a href="assets/screenshots/04-markdown.png"><img src="assets/screenshots/04-markdown.png" alt="KubeSage Markdown output" width="100%"/></a>
      <br/><sub><b>04 · Markdown</b> — paste into an incident doc</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top">
      <a href="assets/screenshots/05-fix-dry-run.png"><img src="assets/screenshots/05-fix-dry-run.png" alt="KubeSage safe deduplicated kubectl fixes" width="100%"/></a>
      <br/><sub><b>05 · fix</b> — deduplicated, copy-paste, never executed</sub>
    </td>
    <td width="50%" align="center" valign="top">
      <a href="assets/screenshots/06-help.png"><img src="assets/screenshots/06-help.png" alt="KubeSage CLI help" width="100%"/></a>
      <br/><sub><b>06 · help</b> — a tiny, focused command surface</sub>
    </td>
  </tr>
</table>

<p align="center">
  <a href="assets/screenshots/07-tui.png"><img src="assets/screenshots/07-tui.png" alt="KubeSage ratatui TUI preview" width="82%"/></a>
  <br/><sub><b>07 · tui</b> — <code>kubectl describe pod x | kubesage tui</code> (preview rendered from real diagnosis data)</sub>
</p>

---

## 📊 Statistics

| Metric | Value |
|---|---|
| **Built-in rules** | **112** across **14 categories**, fully offline |
| **Commands** | `why` · `diagnose` · `scan` · `fix` · `tui` |
| **Output formats** | `pretty` · `json` · `markdown` |
| **Cluster mode** | kube-rs `0.88.1` + `k8s-openapi 0.21` (`v1_29`) + Tokio |
| **Rule matching** | case-insensitive `Contains` + `Regex`, deterministic confidence scoring |
| **Unsafe code** | `#![forbid(unsafe_code)]` |
| **Network** | none by default; optional LLM only when you set `KUBESAGE_LLM_*` |
| **Telemetry** | **none** |
| **Mutations** | **none** — `fix` only prints commands |
| **Binary** | single static executable · strip + LTO + `panic=abort` |
| **Tests** | 11 integration/unit tests + `fmt` + `clippy -D warnings` in CI |
| **License** | MIT |

<p align="center">
  <a href="https://github.com/Vignesh1231234/kubesage">
    <img height="150" src="https://github-readme-stats.vercel.app/api/pin/?username=Vignesh1231234&amp;repo=kubesage&amp;theme=tokyonight&amp;hide_border=true" alt="KubeSage repo card"/>
  </a>
  <a href="https://github.com/Vignesh1231234">
    <img height="150" src="https://github-readme-stats.vercel.app/api?username=Vignesh1231234&amp;show_icons=true&amp;theme=tokyonight&amp;hide_border=true&amp;hide_title=true&amp;rank_icon=github" alt="GitHub stats"/>
  </a>
</p>

---

## 🧠 Why KubeSage?

`kubectl explain` explains **schemas**. KubeSage explains **your actual failure**.

| | `kubectl explain` | AI chat | **KubeSage** |
|---|:---:|:---:|:---:|
| Sees your real error / pod events | ❌ | ✅ | ✅ |
| Works with no cluster, no internet | ✅ | ❌ | ✅ |
| Deterministic, reproducible answers | ✅ | ❌ | ✅ |
| Exact copy-paste `kubectl` fixes | ❌ | ⚠️ | ✅ |
| Confidence + rule id + references | ❌ | ❌ | ✅ |
| No account, no telemetry, no upload | ✅ | ❌ | ✅ |
| Runs fully local (optional LLM) | — | ❌ | ✅ |

KubeSage is the tool you reach for at 2am when a pod is `CrashLoopBackOff`, `OOMKilled`, `Pending`, or `ImagePullBackOff` and the error is buried in 200 lines of `kubectl describe`.

---

## 🚀 Quickstart (60 seconds)

```bash
# Build/install straight from GitHub (no crates.io release yet)
cargo install --git https://github.com/Vignesh1231234/kubesage

# 1) Paste an error — works offline, no cluster required
kubesage why 'pod web-1 CrashLoopBackOff'

# 2) Or pipe real kubectl output (the killer workflow)
kubectl describe pod web-1 -n prod | kubesage why

# 3) Live cluster mode (kube-rs reads pods + events)
kubesage diagnose pod/web-1 -n prod
kubesage scan

# 4) Safe fixes + interactive TUI
kubesage fix --dry-run 'pod web-1 OOMKilled exit code 137'
kubectl describe pod web-1 -n prod | kubesage tui
```

> **No cluster?** All of `why`, `fix`, `--format json|markdown`, and piped-input mode work entirely offline. Cluster mode gracefully falls back to piped text.

---

## 🖥️ Commands

| Command | What it does | Example |
|---|---|---|
| `kubesage why` | Diagnose error text from an argument or stdin | `kubesage why 'OOMKilled exit code 137'` |
| `kubesage diagnose` | Diagnose a live pod with kube-rs (events, container states, restarts) | `kubesage diagnose pod/web-1 -n prod` |
| `kubesage scan` | Cluster-wide health scan (kube-rs), piped-text fallback | `kubesage scan` |
| `kubesage fix` | Print unique copy-paste kubectl fixes; never mutates | `kubesage fix --dry-run 'ErrImagePull'` |
| `kubesage tui` | Interactive ratatui list + details; `↑/↓`, `j/k`, `q`/Esc | `kubectl describe pod x \| kubesage tui` |

**Global flags**

| Flag | Values | Default |
|---|---|---|
| `--format` | `pretty`, `json`, `markdown` | `pretty` |
| `--no-color` | disable ANSI (pipe-safe) | off |

---

## 🏗️ How it works

<p align="center">
  <img src="assets/architecture.svg" alt="KubeSage architecture diagram" width="92%"/>
</p>

1. **Ingest** — error text from an argument, stdin, or the Kubernetes API.
2. **Normalize** — pod status, events, container states, exit codes, and restart counts become one searchable blob.
3. **Match offline** — 112 deterministic rules (`Contains`/`Regex`) score confidence. No model, no network.
4. **Explain** — rank diagnoses, show a root-cause tree, references, and exact copy-paste `kubectl` fixes.
5. **Augment (optional)** — only if `KUBESAGE_LLM_*` is configured, an OpenAI-compatible model adds prose *after* the offline answer. Failures fall back silently to offline.
6. **Render** — colored pretty output, JSON, Markdown, or the ratatui TUI.

---

## 🧩 112 built-in rules

| Category | Rules | Examples |
|---|:---:|---|
| **Network** | 15 | connection refused, DNS failure, timeout, CNI, CoreDNS, NetworkPolicy, TLS |
| **Scheduling** | 14 | `FailedScheduling`, insufficient CPU/memory, taints, affinity, PDB |
| **Storage** | 13 | pending PVC, `FailedMount`, NFS, CSI, StorageClass, read-only FS |
| **Container** | 13 | `CreateContainerConfigError`, exit 1/127/139, exec format, permissions |
| **Resources** | 11 | `OOMKilled`, eviction, quota, disk pressure, cgroup OOM, HPA |
| **Node** | 9 | `NotReady`, pressure, kubelet, imagefs full, cert rotation, GC |
| **Security** | 9 | PodSecurity, SELinux/AppArmor, sysctls, non-root, privileged, capabilities |
| **Lifecycle** | 6 | stuck terminating, postStart/preStop hooks, grace period, init, finalizers |
| **API** | 6 | missing CRD/kind, apiserver, etcd, admission webhook, Helm, operator |
| **Image** | 4 | `ErrImagePull`, `ImagePullBackOff`, missing image, registry auth |
| **RBAC** | 4 | forbidden, expired ServiceAccount token, namespace/SA issues |
| **Probes** | 4 | liveness/readiness/startup failures, wrong port/path |
| **Pod** | 3 | `CrashLoopBackOff`, high restart count, failed events |
| **Config** | 1 | missing Secret/ConfigMap |

> Rules are **data, not code**. Adding one is a small, reviewable PR — see [CONTRIBUTING.md](CONTRIBUTING.md) and the [10 good-first-issues](issues/).

---

## 🔌 Optional LLM (offline rules always run first)

KubeSage is **not** an LLM wrapper. The deterministic engine is the product. If you want a longer explanation for a long-tail error, point it at any OpenAI-compatible endpoint:

```bash
# Fully local (Ollama) — no data leaves your machine
export KUBESAGE_LLM_BASE_URL="http://localhost:11434/v1"
export KUBESAGE_LLM_MODEL="qwen2.5:0.5b"
export KUBESAGE_LLM_API_KEY="ollama"      # can be any non-empty string for local endpoints

kubesage why 'pod web-1 CrashLoopBackOff'
```

```bash
# Or a hosted OpenAI-compatible API
export KUBESAGE_LLM_BASE_URL="https://api.openai.com/v1"
export KUBESAGE_LLM_API_KEY="sk-..."      # never stored, never committed
export KUBESAGE_LLM_MODEL="gpt-4o-mini"
```

- Uses `POST {base_url}/chat/completions`.
- Offline diagnoses print **first**; LLM prose is appended only for `why`.
- Any network/API error falls back to the offline answer.
- No telemetry, no key storage. If you use a hosted endpoint, the error text is sent there — use a local endpoint for sensitive clusters.

---

## 📦 Install

**From source (recommended today)**

```bash
git clone https://github.com/Vignesh1231234/kubesage
cd kubesage
cargo build --release
./target/release/kubesage why 'pod x CrashLoopBackOff'
```

**Via Cargo (builds from git)**

```bash
cargo install --git https://github.com/Vignesh1231234/kubesage
```

**Windows**

```powershell
git clone https://github.com/Vignesh1231234/kubesage
cd kubesage
cargo build --release
.\target\release\kubesage.exe why "pod x OOMKilled exit code 137"
```

> **Windows without the MSVC linker?** Use the GNU toolchain:
> `rustup toolchain install stable-x86_64-pc-windows-gnu` then
> `cargo +stable-x86_64-pc-windows-gnu build --release`.

> Prebuilt binaries, crates.io, Homebrew, and Docker packaging are on the roadmap. The CI/release workflows already exist; only distribution is pending. No fake install commands here.

---

## 🛡️ Safety & privacy

- **Never executes fixes.** `fix` prints commands; `--dry-run` is the only mode. Review before you run.
- **No telemetry.** No analytics, no phone-home, no accounts.
- **No writes to your cluster.** Cluster mode uses read-only pod/event/scan calls.
- **Offline by default.** Network is used only when you explicitly configure an LLM endpoint.
- **`#![forbid(unsafe_code)]`** at the crate root.
- **Deterministic.** Same input → same ranked answer, rule ids, and confidence.

---

## 🛠️ Development

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release

# Regenerate README screenshots/GIF/MP4 from the real binary
python scripts/make_media.py
```

Project layout:

```text
src/
├── main.rs          # CLI dispatch
├── cli.rs           # clap commands + global flags
├── diagnosis.rs     # scoring, sorting, root-cause tree
├── output.rs        # pretty table/details, JSON, Markdown
├── rules/           # Matcher, Rule, 112-rule registry
├── kube/            # kube-rs pod diagnosis + cluster scan
├── llm.rs           # optional OpenAI-compatible client
└── tui.rs           # ratatui + crossterm UI
tests/offline_rules.rs
scripts/make_media.py
```

---

## 🤝 Contributing

Contributions are very welcome — especially **new rules**, false-positive reports, and distro packaging.

- Read [CONTRIBUTING.md](CONTRIBUTING.md).
- Pick a [good first issue](issues/) — there are **10** scoped, beginner-friendly tasks.
- Run `fmt`, `clippy`, and `test` before opening a PR.
- Be kind: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Security: [SECURITY.md](SECURITY.md).

If KubeSage saved you a 2am page, **star the repo** — it genuinely helps.

---

## ⭐ Star history

<p align="center">
  <a href="https://star-history.com/#Vignesh1231234/kubesage&Date">
    <img src="https://api.star-history.com/svg?repos=Vignesh1231234/kubesage&amp;type=Date" alt="KubeSage star history" width="80%"/>
  </a>
</p>

---

<p align="center">
  <sub>Built with Rust 🦀 · MIT · no telemetry · offline-first · fixes are dry-run only</sub>
</p>

<p align="center">
  <a href="https://github.com/Vignesh1231234/kubesage"><b>⭐ Star KubeSage</b></a> ·
  <a href="https://github.com/Vignesh1231234/kubesage/issues">Report a bug</a> ·
  <a href="https://github.com/Vignesh1231234/kubesage/issues/new?labels=enhancement">Request a rule</a>
</p>
