# SPEC-127 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-127-<cycle>.md`.

## Instructions

- [x] **frame** (2026-12-28, at SPEC-101's ship): minted SPEC-127 to own Hable and `SPEC-101/FU-2` and `FU-3`.
- [x] **design** (2026-12-30, the SPEC-127 orchestrating session): on `design/spec-127-hable`, cut from `main` at `cbbe881`; re-ran the Hable probe over every non-negative finite `f32` at nine option sets; wrote the spec and `DEC-107` (proposed); wrote HANDOFF-268 and `prompts/SPEC-127-build.md`. The design PR is for jysf to review before the build starts.
- [x] **build** (2026-12-30, a separate implementer session): on `feat/spec-127-hable`, cut from `main` at `136f9d3`; stub and failing tests committed red first, then `DEC-107`'s rule and the widened scan, docs, and three determinism hashes recorded on arm64. Every AC4 count matched the pre-registered table. `prompts/SPEC-127-build.md`, `HANDOFF-268`.
- [x] **verify** — `prompts/SPEC-127-verify.md`, `HANDOFF-270`, on `verify/spec-127-hable` cut from `55b89cd`; a cold session. APPROVED at `55b89cd`, FU-1 to FU-3.
- [x] **ship** (2026-12-31) — `prompts/SPEC-127-ship.md`, on `ship/spec-127-hable` cut from `f4abf7a`. Fixed FU-1 and FU-3 (doc text) and FU-2 (test code, shown red on a scratch copy); recorded the re-summed costs; accepted `DEC-107`; archived SPEC-127; shipped STAGE-039; framed SPEC-130 (tunable Hable constants) in the new proposed STAGE-047.
