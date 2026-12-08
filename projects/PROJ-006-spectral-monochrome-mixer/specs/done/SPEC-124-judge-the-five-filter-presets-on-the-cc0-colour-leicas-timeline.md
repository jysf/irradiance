# SPEC-124 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-124-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-07 (design PR); no new DEC; failing tests in the notes folder (`spec-124-failing-tests.patch`: `tests/preset_sheet.rs` red on `main`, `tests/filter_presets_leica.rs` green on `main` by design and shown red by its in-process red-proof and MT1 to MT3)
- [x] **build** — completed 2026-12-08 (PR 485, be5b0d1), HANDOFF-252: the tier-B checks, the viewer and its tier-A tests, the ledger row and the Judging Record (findings none)
- [x] **verify** — completed 2026-12-08 (PR 486), HANDOFF-253: approved at `b5f9af0`, no punch items; V-1 a process note, V-2 the viewer's guard in a worktree, V-3 the build's floor cost
- [x] **ship** — completed 2026-12-08 (ship PR): the three cycles re-summed from their transcripts; V-2 fixed in the viewer's support and example with a test, nothing in `src/`; follow-ups dispositioned; archived; STAGE-043 two shipped, ready to close
