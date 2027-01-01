# SPEC-130 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-130-<cycle>.md`.

## Instructions

- [x] **frame** (2026-12-31, at SPEC-127's ship): minted SPEC-130 in the new STAGE-047 at the maintainer's request of 2026-12-30; Context, Goal, `depends_on` (SPEC-127) and `value_link` only.
- [x] **design** (2026-12-31, the SPEC-130 orchestrating session): on `design/spec-130-tunable-hable`, cut from `main` at `dc18732`; ran a double-double oracle over every non-negative finite `f32` at eleven constant sets and seven option sets; wrote the spec and `DEC-108` (proposed); activated STAGE-047; wrote HANDOFF-272 and `prompts/SPEC-130-build.md`. The design PR is for jysf to review before the build starts.
- [x] **build** (2026-12-31, a separate claude-opus-5-5 session): on `feat/spec-130-tunable-hable`, cut from `origin/main` at `aaa4291`; red-first commit `5c786d3` (stub and tests, twelve red), then `7f8021b` (the checks, `two_product`, the general form and the switch, docs, two tuned hashes recorded on arm64). Every AC4 count matched its pre-registered number; AC10's T2 row kept (603 samples), the FMA and general-form-at-defaults rows dropped at 0 samples and pinned as equalities. `HANDOFF-272` handback filled.
- [x] **verify** (2026-12-31, a cold claude-opus-5-5 session): `prompts/SPEC-130-verify.md`, `HANDOFF-273`, on `verify/spec-130-tunable-hable` cut from `80926d4`. **APPROVED at `80926d4`**: every gate exit 0; AC4's counts reproduced exactly; an independent probe over every non-negative finite `f32` at named, corner and 40 random constant sets found 0 inputs more than 1 ulp from the correctly rounded exact curve, 0 decreasing steps, 0 outputs out of range; T1, T2, T3, T5, T6 and all six T8 mutants red on a scratch copy. Four follow-ups (FU-1 the test oracle's `hi as f32` rounding; FU-2 and FU-3 two rustdoc sentences; FU-4 a DEC-108 §2 sentence), no ship-blocker.
- [x] **ship** (2026-12-31, a separate claude-opus-5-5 session): `prompts/SPEC-130-ship.md`, on `ship/spec-130-tunable-hable` cut from `f56fb15`. Fixed FU-1 (test oracle rounds a midpoint by the sign of `lo`; no AC4 count moved), FU-2 and FU-3 (rustdoc) and FU-4 (`DEC-108` §2 wording); re-summed build and verify costs; accepted `DEC-108`; archived SPEC-130; shipped STAGE-047. PROJ-008 stays open: Hable and its constants are unreleased, held for 0.3.3.
