# Security Policy

## Supported versions

Latest released minor. Use the newest version.

## Reporting a vulnerability

Please **do not** open a public issue. Email `security@kubesage.example` (or use GitHub Security Advisories). We'll acknowledge within 72 hours and work on a fix.

## Scope

KubeSage runs locally. It makes **no network calls in offline mode**, sends **no telemetry**, and **never stores** LLM API keys. `kubesage fix` **never executes** cluster changes (`--dry-run` always; output only). Reports about misleading diagnosis are appreciated but are not security vulnerabilities unless they lead to unsafe action; we clearly mark suggested `kubectl` as user-run.

## Hardening notes

- No `unsafe`.
- `#![forbid(unsafe_code)]`.
- Secrets referenced in Kubernetes are never printed back in full.
