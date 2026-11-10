# AgentOps Workbench Roadmap

This file records project status and direction. `CONTEXT.md` owns domain vocabulary and invariants; ADRs in `docs/adr/` own accepted decisions, and [ADR-0015](docs/adr/0015-portfolio-positioning-and-feature-freeze.md) is the current positioning decision. Task-level tracking is in [docs/agents/phase2-tasks.md](docs/agents/phase2-tasks.md). Dated records are in [`docs/history/`](docs/history/).

## What this project is

A personal learning project and portfolio piece. It is not a product: there is no target user base and no support commitment.

It is a task execution platform whose workload is AI agent reliability testing. A Python control plane issues leases; a Rust execution plane runs each trial with fencing and crash recovery.

pass^k results are a method demonstration (four built-in Environments with one task each; so far one local model, n=5), not a benchmark. The estimator is borrowed from tau-bench. The project does not claim to be better than existing evaluation tools or observability platforms (see Related work).

## Status

- **Phase 1 (complete):** Runner recovery, OpenAI-compatible provider, observability and operational hardening, scenario onboarding, closed-loop depth (classified failures, replay, policy activation), reliability hardening with a six-contract analyzer regression gate in CI. Records: [Phase 1 verification log](docs/history/phase1-verification-log.md).
- **Phase 2 H0, facade and decisions:** ADR-0007 to 0011, LICENSE, standards, learn map and task list are in the repo. H0-1 (GitHub About) and H0-2 (public name) are deferred until after the 2027-01-09 checkpoint.
- **H1, Environment/Agent split:** complete locally. Separate Environment (MCP server) and registered Agent processes, Rust dispatch and completion, control-plane scoring, canonical checkout/research/fault v2 plus `order-support.v1`. Direct reference-Agent Runs against a local llama.cpp service ([record](docs/history/h1-live-model-acceptance-2026-11-01.md)). Acceptance boundaries: [system acceptance](docs/operations/system-acceptance.md).
- **H2, external agents:** H2-1 (pi adapter, `pi-coding-agent.v1`) and H2-4 (plug-in guide) done; same local model run with the reference Agent and pi on all four Environments ([record](docs/history/h2-pi-live-acceptance-2026-11-03.md)). H2-2, H2-3, H2-5 (Agents SDK, Codex, Claude Code adapters): wontfix.
- **H3, trials and pass^k:** trial groups, pass^k computed on read, strict group validation. At temperature 0 every real group repeated one trajectory, so pass^5 equalled pass^1 ([record](docs/history/h3-pass-k-live-2026-11-04.md)). Temperature 1 did not help because the endpoint pins a default sampler seed ([record](docs/history/h3-pass-k-temp1-2026-11-05.md)). The opt-in `AGENTOPS_PROVIDER_SEED=per-run` gives each Run its own seed; the reference Agent's fault group then diverged ([record](docs/history/h3-pass-k-seed-2026-11-07.md)); pi re-run on 2026-11-08 ([record](docs/history/h3-pi-per-run-seed-2026-11-08.md)).
- **H4, OTel export:** complete; default off; one Run's trace checked against a local Phoenix ([chapter](docs/learn/07-otel-mapping.md)).
- **H5, calibration study:** H5-1 (docs aligned with code) done. H5-2 and the H5 learn chapter: wontfix.
- **H6, packaging:** README, write-up and Recorded E2E done. The verified local model path is llama.cpp; Ollama is not verified.
- **2026-11-08..10 hardening:** a Rust Runner `RunResponse` parsing bug (missing `trial_group_id`/`trial_index` under `deny_unknown_fields`) that made completion acks fail since H3 was fixed and is guarded by cross-language contract tests; the Runner now completes a Run as `internal_failure` when a claim response cannot be parsed instead of leaking the lease.

## Feature freeze

Agent-led Phase 2 hardening ended on 2026-11-10 and the project is feature-frozen. See [ADR-0015](docs/adr/0015-portfolio-positioning-and-feature-freeze.md). Only the planned measurement work below and the author's hand-written work on the core path proceed.

## Next stage: owning the core

Most of the code was written by coding agents under the author's direction. The next stage is for the author to work through the core path by hand, in this order:

1. Run the system and follow one Run end to end.
2. Rust execution plane.
3. pass^k.
4. Environment/Agent contract.
5. Run lifecycle.

A block is accepted when the author can explain it without notes and has landed one hand-written change. The first change is splitting `runner/crates/agentops-runner/src/lib.rs` into modules without changing behaviour.

**Checkpoint, 2027-01-09:** the Rust execution plane block is accepted and the first module is extracted. Otherwise the author reconsiders archiving the project.

## Planned measurement work

Allowed under the freeze because it needs configuration only: firm up the temperature-0 result with the same four Environments and two agents, at least three models, n >= 20 per group, temperature 0 versus sampled runs with per-run seeds, local models first.

## Core path and secondary parts

- **Core path (author-owned):** Run lifecycle; lease, fencing and crash recovery in the Rust runner; the Environment and Agent contract; trials and pass^k.
- **Secondary / experimental (code kept, not extended, not part of the headline):** failure analyzer, Policy and replay, OTel export, frontend.

## Open gaps and known limitations

Hand-written exercises on the core path:

- The unexplained `internal_failure` on the 4th checkout trial. Do this first; it affects the credibility of pass^k data.
- `golden_e2e` does not cover order-support.
- The pi adapter has no version check.

Known limitations, wontfix:

- A successful order-support Run scores 0.667 because analyzer keyword matching hits ledger text.
- The `tool_priority` field is not read by any Agent.
- Deployment is single-user on a single trusted host. Compose demo PostgreSQL credentials are for local use only.
- Environment-side capture cannot see agent internals; the analyzer reports `unknown` dimensions in that case.

## Conditional safety gate

Before enabling side-effecting tools, untrusted external endpoints or accounts, or shared/public operation:

- Write a threat-model ADR.
- Add authentication, authorization, audit records, secret redaction, and resource limits.
- Define a PreToolUse decision boundary with explicit allow, block, and escalation semantics.
- Test SSRF, command injection, cross-tenant access, cancellation, and budget enforcement.

Given the freeze, none of this is planned.

## Non-goals

No Phase 3. No trace UI features, annotation queues, dataset management, multi-tenancy/auth, Kubernetes, containerised CLI agents, LLM-as-judge, training export, Docker socket access, vector memory, billing, automatic policy activation, or a "general evaluation platform" narrative. No new calibration mechanics.

## Related work

- **Inspect** is an evaluation framework and **tau-bench** is an agent benchmark; tau-bench is also the source of the pass^k estimator used here. Both are more mature and broader than this project.
- **Langfuse, Phoenix, Braintrust** are observability and evaluation platforms with trace UI, datasets and experiment tooling. This project has an optional OTel export and was checked against a local Phoenix only.

This project does not claim to be better than any of them.

## History

- [Phase 1 verification log](docs/history/phase1-verification-log.md)
- [Calibration evidence log](docs/history/calibration-evidence-log.md)
