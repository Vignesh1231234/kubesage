# Contributing to KubeSage

Thanks! We love PRs. KubeSage is intentionally simple: **rules are data**, output is clean, code is typed & tested.

## Quick start

```bash
cargo build
cargo test
cargo fmt --all
cargo clippy --all-targets -- -D warnings
```

## Adding a rule (most popular contribution!)

Rules live in `src/rules/registry.rs` (and `src/rules/data/*.yaml` in later versions). A rule is data:

```rust
r(
    "MY_FAILURE",                 // id
    "My Failure",                 // title
    "category",                   // pod|scheduling|storage|network|rbac|container|resources|lifecycle|api|config|node|image|probes
    vec![c("substring"), re("(?i)regex")],   // matchers
    "plain-English root cause",   // cause
    vec!["fix step 1", "fix step 2"],
    vec!["kubectl ..."],
    0.85,                         // confidence 0.0..=1.0
    vec!["https://kubernetes.io/docs/..."],
),
```

**Requirements for a new rule PR:**
1. At least one matcher; prefer precise patterns to avoid false positives.
2. Correct kubectl commands (safe; read-only or clearly safe).
3. A test in `tests/` with a sample error string (real-world snippet preferred).
4. Reference a Kubernetes doc URL.

## Good first issues

See [issues/](issues/). Great starting points: add a rule, improve output, add a test fixture.

## Code style

- `cargo fmt`. `cargo clippy` clean. No `unwrap()`/`expect()` in library code. `thiserror` for errors.
- Keep `kubesage why` fully offline.
- Keep `fix` **dry-run / non-mutating**.

## PR process

Fork → branch → add tests → `cargo test` green → open PR with a short summary. Fill the PR template.

## Code of Conduct

Be kind. See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## License

By contributing, you agree your contributions are MIT licensed.
