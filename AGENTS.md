# Contributor and agent guide

## Where to look

- [CONTEXT.md](CONTEXT.md): vocabulary, state machines and invariants. In prose say Environment; protocol v1 keeps the field `scenario_id`.
- [docs/architecture.md](docs/architecture.md): which component owns what.
- [docs/adr/](docs/adr/): why the boundaries have this shape. Add an ADR before changing one.
- [docs/plug-in-your-agent.md](docs/plug-in-your-agent.md) and [docs/scenario-development.md](docs/scenario-development.md): add an Agent or an Environment.
- [docs/operations/](docs/operations/README.md): runbooks.

## Conventions

- **Python module docstring:** what the module is, where it sits in one Run, the invariant it must not break, and the next file to read.
- **Comments:** explain an invariant or a non-obvious ordering, not the next line.
- **Frontend state:** server cache in RTK Query (`services/api.ts`); cross-route UI state in a Redux slice (`store/`); page-local state in `useState` or `useRef`. Promote state to a slice when a component outside the page needs it.
- **Wire protocol:** Pydantic models own it. Run `make contracts` after changing one, and change the Rust structs in the same commit.
- **CI stays deterministic:** fixture Agent and local fake Providers only; no GPU, model download or network key.

## Before committing

Run `make fmt` after editing Rust or frontend source, then the tests for the part you changed: `make test-backend`, `make test-frontend`, `make test-rust`, `make check-contracts`.
