# SPEC-125 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-125-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-08 (design PR); no new DEC; probes on `f7fbe9e`: the cached 0.2.7 present, `just semver-check-offline` 202 of 202 both ways, the package list equal to 0.2.7's 22 paths, `pb-guard` 0 findings with the local pin file, no PROJ-007 code, `Error` 40 bytes on both; three Open Questions for the maintainer
- [x] **build** — completed 2026-12-08, HANDOFF-255: the 0.3.0 prep PR (Phase 1) on `release/0.3.0-prep`, candidate `27f8347`; every step-11 gate green; two reconciliation corrections (the colour develop's optional `FixBadPixelsConstant`, `check_required_processing` on `Colour`) and the vacuous post-bump semver check reported in the handback
- [x] **verify** — completed 2026-12-08, HANDOFF-256: approved at `27f8347`; V-1 (the colour develop's new refusal covers a malformed optional `FixBadPixelsConstant`, `GainMap` or `WarpRectilinear` anywhere in `OpcodeList1`) fixed in the CHANGELOG and notes; V-2 to V-7 low or nit, follow-ups after the tag or the maintainer's call
- [x] **ship** — 2026-12-08 (v0.3.0 tagged, annotated, on `7ccb684` and published by the maintainer at 02:54:27Z on 2026-12-09; the tag and crates.io's metadata checked read-only; V-2 to V-7 and the lenient-optional-opcode idea recorded as open signals; cost re-measured whole, totals in the spec)
