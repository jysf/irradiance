# SPEC-125 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-125-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-08 (design PR); no new DEC; probes on `f7fbe9e`: the cached 0.2.7 present, `just semver-check-offline` 202 of 202 both ways, the package list equal to 0.2.7's 22 paths, `pb-guard` 0 findings with the local pin file, no PROJ-007 code, `Error` 40 bytes on both; three Open Questions for the maintainer
- [x] **build** — completed 2026-12-08, HANDOFF-255: the 0.3.0 prep PR (Phase 1) on `release/0.3.0-prep`, candidate `27f8347`; every step-11 gate green; two reconciliation corrections (the colour develop's optional `FixBadPixelsConstant`, `check_required_processing` on `Colour`) and the vacuous post-bump semver check reported in the handback
- [ ] **verify** — a cold verify of the prep PR, handoff minted at verify
- [ ] **ship** — prep-complete, cut-deferred; the maintainer tags the prep merge by SHA and publishes
