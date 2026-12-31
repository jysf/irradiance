# SPEC-129 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-129-<cycle>.md`.

## Instructions

- [x] **design** — spec, `DEC-106` (proposed) and probes, 2026-12-30. The maintainer approved the names and asked for the build to be prepared the same day.
- [x] **build** — `prompts/SPEC-129-build.md`, `HANDOFF-267`, 2026-12-30. Every pin and mutant count matched; `CatmullRom` costs 1.82x at one thread and 1.61x at eight.
- [x] **verify** — `prompts/SPEC-129-verify.md`, `HANDOFF-269`, 2026-12-30. **APPROVED at `8327ded`**, with three follow-ups. The default equals `v0.3.2` byte for byte, an independent oracle found no mismatch in 378,965 samples, and M1 to M11 went red.
- [x] **ship** — 2026-12-31, in the orchestrating session. FU-1 to FU-3 were fixed first, in PR 538. Costs re-summed, `DEC-106` accepted, spec archived, `STAGE-046` closed.
