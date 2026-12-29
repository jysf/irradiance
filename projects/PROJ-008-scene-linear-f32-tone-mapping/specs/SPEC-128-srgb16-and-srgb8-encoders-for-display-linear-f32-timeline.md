# SPEC-128 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-128-<cycle>.md`.

## Instructions

- [x] **design** (2026-12-29, the STAGE-039 orchestrating session): minted SPEC-128 with `just new-spec` on `main` at `18d0a71`; ran the quantiser probe over every `f32` in `[0, 1]`; wrote the spec and `DEC-105` (proposed); wrote HANDOFF-265 and `prompts/SPEC-128-build.md`. The design PR is for jysf to review before the build starts.
- [ ] **build**: a separate Claude Code session cut from `main` after the design PR merges, following `prompts/SPEC-128-build.md` and HANDOFF-265, on branch `feat/spec-128-srgb-f32-encoders`.
- [ ] **verify**: a separate, cold Claude Code session; its prompt and handoff are written by the orchestrator after the build PR merges.
- [ ] **ship**: a separate Claude Code session; its prompt is written after the verify PR merges.
