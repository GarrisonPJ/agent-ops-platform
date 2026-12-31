# Plug in your own Agent

An Agent-under-test is a process that the Runner starts for one Run. It acts
only through the Run's Environment MCP server, and the Control Plane judges the
result from what the Environment observed. This page is the process contract.
Registry format, deployment paths and the pi prerequisites are in the
[Agent registry runbook](operations/agent-registry.md). The trust decisions are
[ADR-0008](adr/0008-environment-mcp-server-and-env-side-capture.md) and
[ADR-0009](adr/0009-agent-registry-trust-boundary.md).

## What the process receives

- **stdin:** one JSON line, the `EvaluationSpec`. The task is `task`; the step
  budget is `policy.max_steps` (6 without a Policy); Policy instructions are in
  `policy.instruction_patch`; the time budget is `limits.timeout_ms`.
- **Environment variables:** the Runner clears the environment and passes only
  `PATH`, every `AGENTOPS_PROVIDER_*` variable, `AGENTOPS_ENV_MCP_URL`,
  `AGENTOPS_ENV_TOKEN` and `AGENTOPS_TASK_PROMPT`. There is no `HOME`.
- **Working directory:** `AGENTOPS_AGENT_WORKDIR`, when the Runner sets it.
- **Tools:** `AGENTOPS_ENV_MCP_URL` is a loopback Streamable HTTP MCP endpoint.
  Every request needs `Authorization: Bearer <AGENTOPS_ENV_TOKEN>`.
  `tools/list` returns the Environment's world tools plus `submit_result`.
  `report_usage` is not listed but can be called directly.

`app.fixture_agent.read_spec` is a ready-made strict parser for the stdin line.
It accepts only the built-in Environment ids, and it rejects an
`AGENTOPS_TASK_PROMPT` that differs from `task`.

## What the process must do

1. Act only through the MCP tools.
2. When the task is complete, call `submit_result` once, with no arguments.
   Later calls are rejected.
3. Exit within the Run timeout, with exit code 0 after an accepted submission.

Exit code 0 is not success. A Run succeeds only when the Environment accepted
the submission and its final check, the registered assertions aggregate to at
least 1.0, and nothing failed during execution
([ADR-0012](adr/0012-h1-canonical-cutover-and-control-plane-success.md)).
A nonzero exit fails the Run even after a submission. So does exit 0 without one.

Every world tool call counts against the step budget, including refused ones.

The process must not score itself, emit RunEvents, or put the token in argv,
files or output. Its stdout and stderr are untrusted: they count against
`limits.max_output_bytes` and are not stored.

Optional: an Agent with real Provider usage can call `report_usage` with
cumulative totals (`token_prompt`, `token_completion`, `context_window`).
Without it, token and context figures stay unknown.

## Reporting why it failed

Before a failing exit, print one code from the closed list in
[`agent_error_codes.py`](../backend/app/agent_error_codes.py) as the **last line
of stderr**, ending with a newline. The Runner reports it only if that line
matches a listed code exactly. Stdout, earlier lines, free text and lines over
64 bytes are dropped.

The code is the Agent's own claim. It is stored in the Run's metrics as
`agent_error_code` and `agent_error_category`, and it never changes status,
score or success. The category only helps the failure analyzer attribute a
failed Run:

| Category | Examples | Meaning |
|---|---|---|
| `provider` | `PROVIDER_UNAVAILABLE`, `PROVIDER_TIMEOUT` | The model endpoint was unusable |
| `environment_connection` | `MCP_CONNECTION_FAILED` | The MCP server could not be used |
| `agent_startup` | `INVALID_SPEC`, `PI_NOT_FOUND` | The Agent never started working |
| `agent_behavior` | `PROVIDER_STEP_LIMIT`, `AGENT_TIMEOUT` | The Agent's or model's own outcome |

Adding a code means editing the Python list and `AGENT_ERROR_CODES` in
`runner/crates/agentops-protocol/src/lib.rs` together.

## Register it

Add an entry to the registry file (`config/agents.toml`, or the file named by
`AGENTOPS_AGENT_REGISTRY`):

```toml
[[agents]]
id = "my-agent.v1"
name = "My agent"
kind = "external"
description = "Shown by GET /api/agents."
command = ["python", "-m", "my_agent"]
```

The API and the Runner must both see the entry. `command` is operator
configuration: an API request selects an `agent_id` and never a command. The
program and its dependencies must exist on the Runner host or in its image.

For examples that use the in-repo MCP client, read
[`fixture_agent.py`](../backend/app/fixture_agent.py) (deterministic) and
[`reference_agent.py`](../backend/app/reference_agent.py) (model loop). Any MCP
client that speaks Streamable HTTP and sends the bearer header also works.

## Test it

- Unit-test against the real Environment MCP server without a model. The tests
  in `backend/phase1_tests/test_independent_agents.py` and `test_pi_agent.py`
  show the pattern, the latter with a fake `pi` executable.
- Run it end to end: start a [host-run stack](operations/local-model.md#host-run-alternative-the-four-environment-acceptance-path)
  with your registry, create an Experiment with your `agent_id`, and read the
  Run's events, terminal status and `metrics`.

## The pi adapter

[`pi_agent.py`](../backend/app/pi_agent.py) registers the
[pi coding agent](https://www.npmjs.com/package/@earendil-works/pi-coding-agent)
as `pi-coding-agent.v1`. It is a thin translation layer, and a model for
wrapping another external agent:

- It writes a private per-Run pi configuration with one MCP server (the
  Environment) and one model provider built from `AGENTOPS_PROVIDER_*`.
- It disables pi's own tools, extensions, skills and context files, and shares
  the reference Agent's system instructions.
- It passes the task on stdin and derives a failure code from pi's JSONL
  instead of trusting pi's exit code.
- It runs `pi --version` first and stops with `PI_VERSION_UNSUPPORTED` unless
  the answer is a 1.3.x release. The adapter was verified against pi 1.3.0.

It is opt-in through `config/agents.external.toml` and needs a host Runner: the
default registry and the Runner image do not include pi. CI never installs or
calls pi.

pi can reject a malformed tool call itself. Such a call never reaches the
Environment, so it is missing from the trajectory and does not use a step. pi
also never calls `report_usage`. Compare Agents by status and the success gate,
not by quality score.
