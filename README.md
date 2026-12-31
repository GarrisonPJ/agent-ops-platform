# AgentOps Workbench

**A self-hosted reliability harness for tool-using agents.** Run an operator-registered Agent (a deterministic fixture, a reference OpenAI-compatible loop, or the external pi coding agent) against a deterministic, resettable Environment. Get pass^k over repeated trials, a rule-based failure analysis, and a candidate-Policy comparison against its baseline. A person, not the Agent or analyzer, decides whether to activate a Policy.

The repository is `agent-ops-platform`; the product qualifier distinguishes it from the unrelated [AgentOps-AI SDK](https://github.com/AgentOps-AI/agentops).

## Status

Archived; no further development is planned. Most of the code was written by coding agents.

- **Core path:** Run lifecycle; lease, fencing and crash recovery in the Rust Runner; the Environment and Agent contract; trials and pass^k.
- **Secondary, experimental:** failure analyzer, Policy and replay, OTel export, frontend.

```text
Experiment → Baseline → Trace → Analysis → Candidate Policy
           → Replay → Before / After → Human Activate or Reject
```

## Quickstart

Requirements: Docker with Compose and Make. The fixture path needs no model, GPU, cloud API key, or external service.

```bash
cp .env.example .env
make demo
```

Open [http://localhost:5173](http://localhost:5173): create an Experiment, observe the failed baseline, inspect Analysis, replay the candidate, then Activate or Reject. Checkout's canonical path is `checkout-api-latency.v2`: baseline repeats logs six times; replay follows health → metrics → logs and succeeds in three world calls. The first activation may queue eligible RegressionCase replays; review them and explicitly activate again afterward.

```bash
make logs      # API, Runner, Web logs
make down      # stop the stack; preserve named volumes
```

The user running `make` must be able to reach the Docker daemon (on Linux, membership in the `docker` group). If the API times out connecting to the database or published ports do not respond, see [local environment faults](docs/operations/reliability-and-local-validation.md#wsl-proxy-and-local-verification-boundary) before debugging code.

Replace the example `RUNNER_TOKEN` before use outside local development. API and Runner must receive the same explicit token. Demo database credentials are local-only; trusted-network deployment requires a separate secret/access review. Do not expose the stack publicly.

## Local-model path

You need an **already installed**, operator-managed OpenAI-compatible endpoint; this repo installs no runtime or model. With the stack from the quickstart:

1. Set the Runner-only variables (the API key comes from your own secret source):

   ```bash
   AGENTOPS_PROVIDER_BASE_URL=http://127.0.0.1:8080/v1
   AGENTOPS_PROVIDER_API_KEY=<from your secret source>
   AGENTOPS_PROVIDER_MODEL=swift-1.5-27b-iq3xxs
   AGENTOPS_PROVIDER_TIMEOUT_MS=60000
   AGENTOPS_PROVIDER_MAX_RETRIES=1
   # Optional; blank/unset omits each field. Check endpoint support first.
   AGENTOPS_PROVIDER_MAX_TOKENS=256
   AGENTOPS_PROVIDER_TEMPERATURE=0
   AGENTOPS_PROVIDER_REASONING_EFFORT=none
   AGENTOPS_PROVIDER_PARALLEL_TOOL_CALLS=false
   # Optional integer, or `per-run` for an independent sampler seed per Run (needed for independent trials).
   AGENTOPS_PROVIDER_SEED=per-run
   ```

2. Restart the Runner so it picks them up.
3. In the UI, run an Experiment with `reference-openai-compatible.v1`.

This is the setup the acceptance runs exercised: a Windows-native llama.cpp service. **Ollama is not verified by this repo's acceptance runs.** An untested example: `AGENTOPS_PROVIDER_BASE_URL=http://127.0.0.1:11434/v1` with `AGENTOPS_PROVIDER_MODEL=qwen3:8b`.

`127.0.0.1` refers to the Runner's network namespace: a container needs a separately verified route to a Windows/host service. Do not broaden listening or disable firewalls to make it work. Start with modest context/concurrency; VRAM includes weights **and** KV cache. The [local-model runbook](docs/operations/local-model.md) covers direct setup, bounded generation settings and `scripts/local_model_acceptance.py`. CI uses fake Providers and never downloads models.

## Agents

`GET /api/agents` returns metadata, never commands. Normal `config/agents.toml` registers:

| Agent ID | Role |
|---|---|
| `fixture-agent.v1` | Deterministic MCP decisions; default fixture/CI path |
| `reference-openai-compatible.v1` | MCP tool loop using Runner-only OpenAI-compatible configuration |
| `pi-coding-agent.v1` | External pi 1.3.x (verified with 1.3.0) on a host Runner; opt-in registry (`config/agents.external.toml`); other versions are refused |

Omitted `agent_id` selects by `execution_mode`; explicit registered IDs win and unknown IDs fail closed. The browser cannot supply argv, Provider URLs, models, or credentials. To add your own, see [plug in your Agent](docs/plug-in-your-agent.md) and the [registry runbook](docs/operations/agent-registry.md).

## Architecture and trust

```mermaid
flowchart LR
    B[Browser: React / RTK Query] -->|HTTP + SSE| CP[FastAPI Control Plane]
    CP -->|sole DB access| DB[(PostgreSQL)]
    R[Rust Runner] -->|claim / heartbeat / events / complete| CP
    R -->|spec + capability| E[app.env_server<br/>MCP Environment]
    R -->|registered argv + task| A[Agent: fixture / reference / pi]
    A -->|loopback MCP tools| E
    E -->|trusted JSONL facts| R
    A -. optional chat/completions .-> P[Operator model endpoint]
    CP -. optional OTel GenAI spans, off by default .-> O[OTel backend]
```

- CP alone owns persistence, assertion scoring, Run terminal state, and authoritative completion ACKs. Rust is not a second scorer.
- Agent stdout is bounded diagnostics, never trusted world evidence. Environment-owned final-check operands are validated against CP-registered expectations.
- Success requires valid submit/check evidence, registered aggregate `>= 1.0`, and no overriding execution failure. EOF, exit zero, readiness, HTTP 200, and local eligibility alone are insufficient.
- Events persist before SSE; contiguous sequences, idempotent retry, Job → Run locking, and lease fencing protect recovery.
- One CSPRNG capability per logical Run survives replacement via a protected named handoff volume. Delete it only after a validated authoritative ACK.
- Linux/WSL children share a process group; cancellation uses TERM, a shared two-second grace, then KILL. JSONL lines and combined output are bounded.
- The host and operator registry are trusted. File validation is not a sandbox against malicious same-user processes.
- Provider usage remains Agent-reported; missing telemetry stays unknown. Credentials, endpoint values, and hidden reasoning are not persisted.
- Policy activation always requires successful positive replay, eligible RegressionCase success, and explicit human action.

See [domain invariants](CONTEXT.md), [architecture](docs/architecture.md), and [ADRs](docs/adr/).

## Screenshots

Recorded Preview, dark theme, no backend.

| | |
|---|---|
| [Experiments](docs/screenshots/current-experiments.png) | Experiments list with latest Run status and score |
| [Experiment detail](docs/screenshots/current-experiment-detail.png) | Policy state (no active policy, validated candidate) and the Experiment's Runs |
| [Run: Trace](docs/screenshots/current-run-trace.png) | Failed baseline Run, Trace view showing the first tool step |
| [Run: Analysis](docs/screenshots/current-run-analysis.png) | Same Run, Analysis view with failure classifications and dominant failure |
| [Run: Improve](docs/screenshots/current-run-improve.png) | Candidate policy diff and before/after replay comparison |

![Experiment detail](docs/screenshots/current-experiment-detail.png)
![Run: Improve](docs/screenshots/current-run-improve.png)

## pass^k example

pass^k is the chance that k independent trials all succeed, estimated without bias as `C(c, k) / C(n, k)` from c successes in n trials (the estimator comes from τ-bench; see [ADR-0010](docs/adr/0010-trial-groups-and-pass-k.md)).

This table is a **method demonstration, not a benchmark**: one task per Environment, one local model, n = 5, k = 5, Environment seed 42. Setup: Windows llama.cpp `b12018`, `swift-1.5-27b-iq3xxs`, context 8192, `reference-openai-compatible.v1`, `temperature=1`, `max_tokens=256`, `reasoning_effort=none`, `parallel_tool_calls=false`, `AGENTOPS_PROVIDER_SEED=per-run`, run on 2026-11-07.

| Environment | successes | pass^1 | pass^5 | distinct trajectories |
|---|---|---|---|---|
| research | 5/5 | 1.0 | 1.0 | 1 |
| fault | 2/5 | 0.4 | 0.0 | 3 |
| checkout | 0/5 | 0.0 | 0.0 | 1 |
| order | 5/5 | 1.0 | 1.0 | 1 |

- **Occasional success is not reliable success:** fault has pass^1 0.4 but pass^5 0.0.
- **Repeated trials must be independent.** At temperature 0 every measured group repeated one trajectory, so pass^5 only repeated pass^1. At temperature 1 the server's fixed default sampler seed still produced copies for the reference Agent. `per-run` gives each Run its own seed.

## Related tools

Langfuse, Phoenix and Braintrust store and render traces, datasets and replay diffs; Inspect is a mature evaluation framework. This project does not replace them or claim to be better. It focuses on the execution plane: leases, fencing and crash recovery. Its optional [OTel export](docs/operations/otel-export.md) lets those tools read the traces.

## Known limitations

- Single user on one trusted host. The Compose database credentials are for local use only.
- `internal_failure` is also the default label for a Run that submitted without satisfying its assertions. Read the assertions to tell that apart from an internal fault.
- The failure analyzer is checked by a deterministic six-contract regression gate (`provisional_mechanics`). That is not an accuracy figure.
- A successful order-support Run scores 0.667, because analyzer keyword matching hits ledger text.
- Controlled calibration capture does not cover order-support.
- No Agent reads the Policy field `tool_priority`.
- The Environment cannot see inside an Agent; the analyzer reports those dimensions as `unknown`.
- `supervise_attempt` in the Runner is one function of about 800 lines.

## Recorded Preview

```bash
cd frontend
npm ci
VITE_MOCK_API=true npm run dev
```

**Recorded Demo Data** identifies this offline UI adapter. The checked-in checkout fixture comes from actual canonical v2 baseline/replay execution; only IDs and bounded lifecycle timestamps are normalized. Nullable usage stays nullable, and the accepted `submit_result` control is retained exactly once per Run. TypeScript does not reimplement scoring, analysis, or state transitions. Preview is not live-model evidence or a hosted service.

## Verification

```bash
make test-backend       # run from backend/ internally
make test-frontend
make test-rust
make fmt-check
make check-contracts

# Against a fresh, isolated running stack
python3 scripts/golden_e2e.py
# Destructive to that stack's Runner process only: kills and recreates it
python3 scripts/recovery_e2e.py

cd frontend && npm run e2e:recorded
```

Use Linux Node 22, Python 3.12, Rust 1.96, PostgreSQL 16, and locked dependencies for the CI baseline. PostgreSQL tests require fresh owned databases; SQLite/skips are not concurrency evidence. The [runbook](docs/operations/reliability-and-local-validation.md) covers toolchain, proxies, recursive Runner dependency admission, calibration/restore, and evidence limits.

Contract guards: the backend tests pin every Runner wire struct, enum and the agent error-code allowlist against the Rust side (`backend/phase1_tests/test_runner_protocol_contract.py`), and a snapshot of real backend responses is validated by zod in the frontend (`frontend/src/test/contract/`; regenerate with `UPDATE_CONTRACT_SNAPSHOT=1`).

`make check-contracts` exports the schemas and compares them with Git's index. After an intended protocol change, commit the regenerated schemas.

## Repository and reading map

| Path | Purpose |
|---|---|
| `backend/` | CP, Environment server, independent Agents, migrations and tests |
| `runner/` | Rust protocol, Runner and CLI |
| `frontend/` | Four-route workbench and Recorded Preview |
| `contracts/v1/` | Python-owned generated schemas and cross-language fixtures |
| `config/` | Normal registry and explicit recovery-gate registry |
| `infra/docker/`, `scripts/` | Local stack and bounded integration gates |
| [CONTEXT.md](CONTEXT.md) | Vocabulary, state machines and invariants |
| [docs/architecture.md](docs/architecture.md), [docs/adr/](docs/adr/) | Component ownership and design decisions |
| [docs/plug-in-your-agent.md](docs/plug-in-your-agent.md) | Register your own Agent |
| [docs/scenario-development.md](docs/scenario-development.md) | Add an Environment |
| [docs/operations/](docs/operations/README.md) | Repeatable operator procedures |
| [docs/evaluation-calibration.md](docs/evaluation-calibration.md) | Analyzer calibration tooling |

## Non-goals

No tracing SaaS, accounts, multi-tenancy, billing, Kubernetes, Docker-socket execution, untrusted code sandbox, vector memory, training export, LLM-as-judge, automatic activation, new Trace UI, annotation queues, or dataset management. MCP is a loopback Environment transport, not an open tool bus. Shared or public access requires the [safety gate](docs/architecture.md#conditional-safety-gate) first.

## License

MIT — see [LICENSE](LICENSE).
