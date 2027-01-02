# SPEC-131 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-131-<cycle>.md`.

## Instructions

- [x] **design** — spec and probe, 2026-12-31. The maintainer asked for the build to be prepared the same day.
- [x] **build** — `prompts/SPEC-131-build.md`, `HANDOFF-275`, 2027-01-01, on `test/spec-131-image-quality`. All eight tests red first, then green with the spec's values. All ten library faults red in a scratch copy.
- [x] **verify** — `prompts/SPEC-131-verify.md`, `HANDOFF-279`, 2027-01-01, on `verify/spec-131-image-quality`. Approved at `61e3168c`, with FU-1 and FU-2.
- [x] **ship** — 2027-01-01, in the orchestrating session. FU-1 fixed, FU-2 closed with its list in the test file's header. Costs re-summed, spec archived, `STAGE-048` closed.
