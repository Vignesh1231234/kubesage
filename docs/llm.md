# Optional LLM mode

KubeSage is **offline-first**. The LLM is an optional prose layer for long-tail
errors; it never replaces the deterministic rule engine.

- Offline rules always run first and always print.
- If `KUBESAGE_LLM_*` is not configured, no network code runs.
- If the request fails, KubeSage prints the offline answer and a warning to
  stderr; it does not fail the command.
- API keys are read from the environment at runtime and are never written to
  disk or included in output.

## Environment contract

| Variable | Required | Example |
|---|:---:|---|
| `KUBESAGE_LLM_BASE_URL` | yes | `http://localhost:11434/v1` |
| `KUBESAGE_LLM_MODEL` | yes | `qwen2.5:0.5b` |
| `KUBESAGE_LLM_API_KEY` | no* | `ollama` / `sk-...` |

\* Local OpenAI-compatible servers usually ignore the key, but some clients
require a non-empty value. Set any placeholder for local use.

The client calls:

```text
POST {KUBESAGE_LLM_BASE_URL}/chat/completions
Authorization: Bearer {KUBESAGE_LLM_API_KEY}   # only when non-empty
Content-Type: application/json
```

```json
{
  "model": "qwen2.5:0.5b",
  "stream": false,
  "messages": [
    { "role": "system", "content": "You are a senior Kubernetes SRE..." },
    { "role": "user", "content": "Kubernetes error:\n...\n\nOffline hints:\n..." }
  ]
}
```

The response must contain `choices[0].message.content` (OpenAI-compatible).

## Examples

### Ollama (fully local)

```bash
ollama serve
ollama pull qwen2.5:0.5b

export KUBESAGE_LLM_BASE_URL="http://localhost:11434/v1"
export KUBESAGE_LLM_MODEL="qwen2.5:0.5b"
export KUBESAGE_LLM_API_KEY="ollama"

kubesage why 'pod web-1 CrashLoopBackOff'
```

### llama.cpp server

```bash
llama-server -m model.gguf --port 8080 --alias local

export KUBESAGE_LLM_BASE_URL="http://localhost:8080/v1"
export KUBESAGE_LLM_MODEL="local"
export KUBESAGE_LLM_API_KEY="local"
```

### OpenAI

```bash
export KUBESAGE_LLM_BASE_URL="https://api.openai.com/v1"
export KUBESAGE_LLM_API_KEY="sk-..."
export KUBESAGE_LLM_MODEL="gpt-4o-mini"
```

### vLLM / LM Studio / any OpenAI-compatible server

Point `KUBESAGE_LLM_BASE_URL` at the server's `/v1` root and set the model name
it exposes.

## Security notes

- A hosted endpoint receives the error text and the offline hints. Use a local
  endpoint for sensitive clusters.
- KubeSage does not send your kubeconfig, credentials, or environment.
- The LLM is asked to prefer read-only diagnostics, but its text is not trusted:
  the deterministic offline fix list is always shown separately.
- To disable LLM mode, unset `KUBESAGE_LLM_BASE_URL` (or `KUBESAGE_LLM_MODEL`).

## Troubleshooting

| Symptom | Fix |
|---|---|
| `LLM unavailable ... connection refused` | Is the server running? Is the port right? |
| `LLM HTTP 401` | Set a valid `KUBESAGE_LLM_API_KEY` |
| `LLM HTTP 404` | Base URL must include `/v1` and point at an OpenAI-compatible server |
| Empty explanation | The server returned no `choices[0].message.content` |
| Slow responses | Use a smaller local model; the offline answer already printed |
