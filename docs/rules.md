# Rules

KubeSage ships **112 deterministic Kubernetes failure rules**. They are data, not
model weights: same input + same rule set = same ranked output.

- Registry: [`src/rules/registry.rs`](../src/rules/registry.rs)
- Types + matching: [`src/rules/mod.rs`](../src/rules/mod.rs)
- Tests: [`tests/offline_rules.rs`](../tests/offline_rules.rs)

## How matching works

Each rule has one or more matchers. **At least one** must fire.

| Matcher | Semantics |
|---|---|
| `Contains(s)` | case-insensitive substring |
| `Regex(p)` | `regex` crate pattern (add `(?i)` for case-insensitive) |

The base confidence is the rule's `confidence`. Every extra matcher that fires
adds `+0.02`, clamped to `0.99`. Diagnoses are sorted by confidence, then by
matched-pattern count.

## Categories (112)

| Category | Count | Focus |
|---|:---:|---|
| network | 15 | DNS, connections, TLS, CNI, NetworkPolicy, CoreDNS |
| scheduling | 14 | Pending, insufficient resources, taints, affinity, PDB |
| storage | 13 | PVC/PV, mounts, CSI, NFS, StorageClass, filesystem |
| container | 13 | create/run errors, exit codes, exec format, permissions |
| resources | 11 | OOMKilled, eviction, quota, disk pressure, HPA |
| node | 9 | NotReady, pressure, kubelet, certs, imagefs, GC |
| security | 9 | PodSecurity, SELinux/AppArmor, sysctls, capabilities |
| lifecycle | 6 | terminating, hooks, grace period, init, finalizers |
| api | 6 | CRDs, apiserver, etcd, admission, Helm, operators |
| image | 4 | ErrImagePull, ImagePullBackOff, missing image, registry auth |
| rbac | 4 | forbidden, expired token, namespace/ServiceAccount |
| probes | 4 | liveness, readiness, startup, wrong port/path |
| pod | 3 | CrashLoopBackOff, restart count, failed events |
| config | 1 | missing Secret/ConfigMap |

## Adding a rule

1. Append a `r(...)` entry to `builtin_rules()` in `src/rules/registry.rs`.
2. Keep the id `SCREAMING_SNAKE_CASE` and globally unique.
3. Use the narrowest matcher that still catches the real error. Prefer a
   `Contains` on the exact Kubernetes reason and add a second matcher for the
   distinguishing detail.
4. Fixes must be safe: read-only diagnostics or clearly labelled remediation.
   Never add a command that mutates a cluster without a warning.
5. Add a test in `tests/offline_rules.rs` with a realistic `kubectl describe`
   or log snippet.

Example:

```rust
r(
    "CONFIGMAP_MISSING",
    "Secret / ConfigMap not found",
    "config",
    vec![c("configmap \""), c("not found")],
    "The pod references a ConfigMap that does not exist in this namespace.",
    vec![
        "Create the missing ConfigMap or fix the reference.",
        "Check the namespace — resources are namespaced.",
    ],
    vec![
        "kubectl get configmap -n <ns>",
        "kubectl describe pod <name> -n <ns>",
    ],
    0.93,
    vec!["https://kubernetes.io/docs/concepts/configuration/configmap/"],
)
```

## Verify

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo run -- --no-color why 'your realistic error text'
```

## Avoiding false positives

- Anchor on Kubernetes-specific phrases (`ImagePullBackOff`, `FailedMount`,
  `forbidden: User`), not generic words like `error` or `failed`.
- A broad rule should use a lower base confidence than a specific one.
- If two rules overlap, that is fine — KubeSage ranks them. Duplicated fixes are
  deduplicated by `kubesage fix`.
- Report real-world misses/false positives with the exact `kubectl describe`
  output (redact names/secrets).
