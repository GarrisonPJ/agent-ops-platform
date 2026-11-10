# ADR-0015: Portfolio positioning, feature freeze, and owning the core

- Status: Accepted
- Date: 2026-11-10
- Partially supersedes: ADR-0007, 0008, 0009, 0010, 0011, 0013, 0014 (see Consequences).

## Context

The project's positioning drifted into product language aimed at an
imagined user base, although it has no users. Most of the code was written by
coding agents under the author's direction, faster than the author could absorb
it. Phase 2 hardening ended without defining what comes next.

## Decision

1. **Positioning.** This repository is a personal learning project and portfolio
   piece. It is not a product: no target user base, no support commitment.
2. **What it is.** A task execution platform whose workload is AI agent
   reliability testing: a Python control plane issues leases; a Rust execution
   plane runs each trial with fencing and crash recovery.
3. **Measurement claims.** pass^k results are a method demonstration (four
   built-in Environments with one task each; so far one local model, n=5), not a
   benchmark. The estimator is borrowed from tau-bench. The project does not
   claim to be better than evaluation tools (Inspect, tau-bench) or
   observability platforms (Langfuse, Phoenix, Braintrust). Failure
   classification plus calibration is no longer described as a differentiator.
4. **Core path (author-owned).** Run lifecycle; lease, fencing and crash
   recovery in the Rust runner; the Environment and Agent contract; trials and
   pass^k.
5. **Secondary / experimental.** Failure analyzer, Policy and replay, OTel
   export, frontend. Code is kept, not extended, not part of the headline.
6. **Feature freeze.** Agent-led Phase 2 hardening ended on 2026-11-10 and the
   project is feature-frozen. There is no Phase 3. H2-2, H2-3, H2-5 (Agents SDK,
   Codex, Claude Code adapters) and H5 (the human-labelled agreement and
   calibration study, including H5-2 and the H5 learn chapter) are wontfix.
   H0-1 (GitHub About) and H0-2 (public name) are deferred until after the
   2027-01-09 checkpoint.
7. **Next stage: owning the core.** The author works through the core path by
   hand, in this order: run the system and follow one Run end to end; Rust
   execution plane; pass^k; Environment/Agent contract; Run lifecycle. A block is
   accepted when the author can explain it without notes and has landed one
   hand-written change. The first change splits
   `runner/crates/agentops-runner/src/lib.rs` into modules without changing
   behaviour. Checkpoint 2027-01-09: the Rust execution plane block is accepted
   and the first module is extracted; otherwise the author reconsiders archiving
   the project.
8. **Planned measurement work** (allowed under the freeze; configuration only):
   firm up the temperature-0 result with the same four Environments and two
   agents, at least three models, n >= 20 per group, temperature 0 versus
   sampled runs with per-run seeds, local models first.
9. **Open gaps.** Left as hand-written exercises on the core path: the
   unexplained `internal_failure` on the 4th checkout trial (first, since it
   affects the credibility of pass^k data); `golden_e2e` does not cover
   order-support; the pi adapter has no version check. Known limitations,
   wontfix: a successful order-support Run scores 0.667 because analyzer keyword
   matching hits ledger text; the `tool_priority` field is not read by any Agent.
10. **Language.** External docs (README, ROADMAP) are English only; the Chinese
    copies are deleted. `docs/learn/` stays in Chinese.

Two facts every document must state consistently: Ollama is not verified (the
verified local path is llama.cpp), and deployment is single-user on a single
trusted host.

## Consequences

Earlier ADRs are not edited; this ADR supersedes the following parts.

- ADR-0013: the H5 amendment (`author_self_labeled` study) is not pursued, and
  analyzer v3 as a whole becomes secondary.
- ADR-0010: the H3-2 Policy validation parts become secondary; trial groups and
  pass^k remain core.
- ADR-0011 (OTel export) and ADR-0014 (Recorded Preview) become secondary.
- ADR-0007, ADR-0008, ADR-0009: statements about Codex, Claude Code and Agents
  SDK adapters (including optional H2-5) now mean "not planned".
- ROADMAP.md is rewritten to match; README and other living docs follow.
- Future work outside the measurement item above needs a new ADR.
