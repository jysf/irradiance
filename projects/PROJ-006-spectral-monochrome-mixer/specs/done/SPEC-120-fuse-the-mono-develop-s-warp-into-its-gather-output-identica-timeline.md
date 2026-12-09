# SPEC-120 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-120-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-04 (PR 455, merged as `23234b5`); `DEC-101` item 4 (keep the exact-length scratch) confirmed by the maintainer on 2026-12-04
- [x] **build** — `prompts/SPEC-120-build.md`, HANDOFF-242; completed 2026-12-04 on `feat/spec-120-mono-fused-warp` (PR 456): every AC met, output unchanged, mono develop 0.646x to 0.662x on the warped Leicas in rounds, peak 0.786x to 0.798x
- [x] **verify** — HANDOFF-243; completed 2026-12-04 on `claude/spec-120-verify` (PR 457, base `feat/spec-120-mono-fused-warp`): ✅ APPROVED, no source change; two tests and a CHANGELOG correction added; 12 own mutants red; the sweep's 96 `SCRATCHLEN` lines only; mono develop 0.642x to 0.672x on the warped Leicas, Pixel 0.869x, M11 noise (0.993x to 1.007x, null 1.001x)
- [x] **ship** — completed 2026-12-04: `DEC-101` accepted, amendment lines in `DEC-060` §3 and §4 and `DEC-095` item 2; the four cycles re-summed from their transcripts (the build's USD corrected to the per-component figure); follow-ups F-1 to F-8 dispositioned; archived
