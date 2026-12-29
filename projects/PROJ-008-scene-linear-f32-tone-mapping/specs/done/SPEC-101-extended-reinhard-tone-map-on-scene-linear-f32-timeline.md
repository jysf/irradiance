# SPEC-101 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-101-<cycle>.md`.

## Instructions

- [x] design: DEC-089, this spec (2026-11-28)
- [x] build: `prompts/SPEC-101-build.md`, HANDOFF-263 (run as its own Claude Code session, started by the orchestrating session, 2026-12-27; done 2026-12-27, branch `feat/spec-101-extended-reinhard-tone-map`)
- [x] verify: `prompts/SPEC-101-verify.md`, HANDOFF-264 (its own cold Claude Code session, 2026-12-28; APPROVED at `88a97e2` with FU-1 to FU-3, branch `verify/spec-101-extended-reinhard-tone-map`)
- [x] ship: `prompts/SPEC-101-ship.md` (its own Claude Code session, 2026-12-28; FU-1 fixed, FU-2 and FU-3 to SPEC-127, DEC-089 accepted, branch `ship/spec-101-extended-reinhard-tone-map`)
