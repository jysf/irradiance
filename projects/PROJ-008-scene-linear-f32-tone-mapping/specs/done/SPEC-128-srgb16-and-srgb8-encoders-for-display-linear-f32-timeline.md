# SPEC-128 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-128-<cycle>.md`.

## Instructions

- [x] **design** (2026-12-29, the STAGE-039 orchestrating session): minted SPEC-128 with `just new-spec` on `main` at `18d0a71`; ran the quantiser probe over every `f32` in `[0, 1]`; wrote the spec and `DEC-105` (proposed); wrote HANDOFF-265 and `prompts/SPEC-128-build.md`. The design PR is for jysf to review before the build starts.
- [x] **build** (2026-12-29, a separate Claude Code session): cut `feat/spec-128-srgb-f32-encoders` from `main` at `c0c6ee2`; tests-first commit `78a7a39` (14 red against stubs), implementation `4136c33`, docs `fad28f5`, hashes recorded on macOS arm64 `853ce3f`; every HANDOFF-265 gate green locally; handback in HANDOFF-265.
- [x] **verify** (2026-12-29, a separate, cold Claude Code session): on `verify/spec-128-srgb-f32-encoders`, cut from `22f9f18` (the build merged as PR 528), following `prompts/SPEC-128-verify.md` and HANDOFF-266. Every gate green. The quantiser was re-measured over all 1,065,353,217 `f32` in `[0, 1]` against an independent integer oracle, with 0 differences (`mul_add` also 0). M1 to M3 and M5 to M10 each went red on a scratch crate copy. **APPROVED at `22f9f18`**, with two follow-ups (FU-1 a stale module-doc claim, FU-2 no red-proof for the 8-bit hashes); handback in HANDOFF-266.
- [x] **ship** (2026-12-29, a separate Claude Code session): on `ship/spec-128-srgb-f32-encoders`, cut from `f63c787` (the verify merged as PR 529), following `prompts/SPEC-128-ship.md`. Fixed FU-1 (doc text in `src/tone.rs`) and FU-2 (the 8-bit hashes' red-proof and `hash_u8_reads_its_input` in `tests/determinism.rs`, shown red on a scratch copy), the maintainer's choice on 2026-12-29. Every gate green; costs re-summed and totalled; `DEC-105` accepted; spec archived; STAGE-039 at 2 shipped / 0 active / 1 pending.
