# ADR-0016: Archive the project

- Status: Accepted
- Date: 2026-12-30
- Partially supersedes: ADR-0015 items 6 to 9 (see Consequences).

## Context

ADR-0015 froze features and started a stage in which the author would work
through the core path by hand. Its checkpoint, 2027-01-09, asked for an accepted
Rust execution plane block and one extracted module; otherwise the author would
reconsider archiving. By 2026-12-30 no block had been accepted, and the author
chose to stop rather than move the date.

ADR-0015 also left three gaps open as hand-written exercises. They were small
enough to close before stopping.

## Decision

1. **Archive.** The project is archived as of 2026-12-30. No features,
   measurement runs or study stage follow, and fixes are not promised.
2. **The owning-the-core stage ended unfinished.** The remaining exercises were
   closed by coding agents at the author's request. No document may describe the
   core path as written by hand.
3. **Gaps closed.**
   - *`internal_failure` on the 4th checkout trial (pi, 2026-11-08).* A task
     failure, not an infrastructure fault. The Agent made two of the three
     expected world calls and then submitted. The suite aggregate was 0.8667,
     below the required 1.0, so the Run failed. A Run that fails without a more
     specific kind is labelled `internal_failure` by both the Runner and the
     control plane. The completion-ack parsing bug fixed on 2026-11-08 occurs
     after the control plane has written the terminal state, so it could not
     change the result. The trial counts as a failure in pass^k, as published. A
     regression test in `test_cp_completion.py` pins the case.
   - *`golden_e2e`* now covers `order-support.v1`.
   - *The pi adapter* checks `pi --version` before a Run. Anything other than
     1.3.x ends with the allowlisted code `PI_VERSION_UNSUPPORTED`
     (`agent_startup`), an addition to the ADR-0009 list.
   - *`lib.rs`* in the Runner crate is split: configuration, token handoff and
     JSONL framing are separate modules, with no behaviour change. The large
     `supervise_attempt` function was left alone.
4. **Dropped.** The measurement work in ADR-0015 item 8 was not run, so the
   published pass^k numbers stay at one local model and n = 5. H0-1 (GitHub
   About) and H0-2 (public name) are `wontfix`.
5. **Known limitations, kept.** Those in ADR-0015 item 9, plus one: the label
   `internal_failure` does not distinguish "submitted but did not satisfy the
   assertions" from an internal fault. Read the assertions, not the label.

## Consequences

- ADR-0015 items 1 to 5 and 10 (positioning, claims, core and secondary parts,
  language) still hold. Items 6 to 9 are closed by this ADR.
- ROADMAP.md, README.md, AGENTS.md and the living docs describe an archived
  project. Dated records in `docs/history/` stay as written, apart from marked
  follow-up notes.
- Reopening the project needs a new ADR.
