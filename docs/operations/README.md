# Operations runbooks

Repeatable procedures for the Phase 1 system and the H1 local-model integration;
they do not cover Phase 2 trial/pass^k operation (see `docs/learn/06-pass-k.md`). The project is feature-frozen as of 2026-11-10 ([ADR-0015](../adr/0015-portfolio-positioning-and-feature-freeze.md)). Decisions
live in ADRs; executable status lives only in `docs/agents/phase2-tasks.md`.
Historical acceptance is archived separately, not presented as current proof.

| Topic | Document |
|---|---|
| Fault classification and probes | [fault-matrix.md](fault-matrix.md) |
| Reliability, token rotation, and local validation | [reliability-and-local-validation.md](reliability-and-local-validation.md) |
| Current acceptance procedure and evidence boundaries | [system-acceptance.md](system-acceptance.md) |
| Operator Agent registry and recovery gate | [agent-registry.md](agent-registry.md) |
| Direct local-model setup, capture command and acceptance limits | [local-model.md](local-model.md) |
| Backup and disposable restore rehearsal | [backup-restore.md](backup-restore.md) |
| Experiment retention and redaction | [data-retention.md](data-retention.md) |
| Optional OTel GenAI span export | [otel-export.md](otel-export.md) |

Machine-readable rollup: `GET /api/operations/state`. Out-of-process probe:
`make health-probe` or `python scripts/health_probe.py --include-state`.
