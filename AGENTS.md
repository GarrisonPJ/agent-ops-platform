# Project Guide

## Current stage: owning the core

The project is feature-frozen ([ADR-0015](docs/adr/0015-portfolio-positioning-and-feature-freeze.md)). The goal now is for the author to understand and own the core path, not to ship more code.

- **Core path — the author writes these changes by hand:** Run lifecycle; lease, fencing and crash recovery (`runner/`); the Environment and Agent contract (`backend/app/env_server.py`, `backend/app/scenarios/`, `backend/app/reference_agent.py`, `backend/app/pi_agent.py`); trials and pass^k (`backend/app/trials.py`). For this code, explain, quiz and review. Do not write or refactor it unless the author asks for that in the current session.
- **Secondary — kept, not extended:** failure analyzer, Policy and replay, OTel export, frontend. Fix bugs here when asked. Do not add features.
- **Do not propose** new features, new Harness stages or a Phase 3. H2-2, H2-3, H2-5 and H5 are `wontfix`.
- **Docs language:** README and ROADMAP are English only. `docs/learn/` stays in Chinese.

## Agent skills

### Issue tracker

Executable tasks are tracked in `docs/agents/phase2-tasks.md` (Phase 2 was closed by ADR-0015; the file is now a record). `.scratch/` holds only PRDs and local evidence; it is git-ignored, and tracked docs must not cite it. See `docs/agents/issue-tracker.md`.

### Triage labels

Five canonical roles: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context layout with `CONTEXT.md` at root. See `docs/agents/domain.md`. ADR-0007..0014 define Phase 2 — Harness (0012..0014 are H1 follow-ups); in prose a Scenario is called an Environment while protocol v1 keeps `scenario_id`. ADR-0015 freezes features and defines the current stage.

### Development standards

Phase 2 work follows [docs/agents/development-standards.md](docs/agents/development-standards.md): module docstring four-part header, learn-chapter definition of done, one issue per task, ADR before unplanned work, CI determinism.

### Learning path

[docs/learn/README.md](docs/learn/README.md) is the reading order for understanding the system; each Harness stage's definition of done includes its learn chapter.

### State management convention

- **Server cache** → RTK Query (`services/api.ts`)
- **Cross-route UI state** → Redux slice (`store/`)
- **Page-local ephemeral state** → `useState` / `useRef`

New features follow this rule. If a `useState` value is needed by a component outside the current page, promote it to a Redux slice.

### Formatting

After editing Rust or frontend source, run `make fmt` from the repo root before committing. CI checks `cargo fmt --check` in the rust job; frontend uses Prettier via `npm run format:check`.
