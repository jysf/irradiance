# SPEC-118 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-118-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-03 (open questions Q1 to Q5 await the maintainer before build; Q5 is the orchestrator's, for PROJ-007's SPEC-102)
- [x] **build** — completed 2026-12-03, `prompts/SPEC-118-build.md`, HANDOFF-237 (maintainer answered Q1 to Q5 as recommended: raise to every mandatory opcode up to 1.7.1.0, the Q2 Monochrom's backward version 1.4.0.0, reuse `UnsupportedOpcodeVersion`, accept full-sensor refusals and tell onyx, no PROJ-007 edit)
- [x] **verify** — completed 2026-12-03, HANDOFF-238: approved at 9dd159f with notes N-1 to N-5 (none blocking)
- [x] **ship** — completed 2026-12-03 (verify notes: N-1 fixed in AC11 and HANDOFF-237, N-2 fixed by a list-3 [1.4.0.1, 1.5.0.0] test shown red under V9, N-3 and N-5 recorded as signals, N-4 closed; the SPEC-102 staleness recorded as a signal; archived)
