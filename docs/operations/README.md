# Operations runbooks

Repeatable procedures for running and checking the system. Design decisions are
in the [ADRs](../adr/).

| Topic | Document |
|---|---|
| Fault classification and probes | [fault-matrix.md](fault-matrix.md) |
| Reliability, token rotation, and local validation | [reliability-and-local-validation.md](reliability-and-local-validation.md) |
| Operator Agent registry and recovery gate | [agent-registry.md](agent-registry.md) |
| Writing your own Agent | [plug-in-your-agent.md](../plug-in-your-agent.md) |
| Direct local-model setup, capture command and limits | [local-model.md](local-model.md) |
| Backup and disposable restore rehearsal | [backup-restore.md](backup-restore.md) |
| Experiment retention and redaction | [data-retention.md](data-retention.md) |
| Optional OTel GenAI span export | [otel-export.md](otel-export.md) |

Machine-readable rollup: `GET /api/operations/state`. Out-of-process probe:
`make health-probe` or `python scripts/health_probe.py --include-state`.
