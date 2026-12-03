# SPEC-117 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-117-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-02 (open questions Q1 to Q4 await the maintainer before build)
- [x] **build** — completed 2026-12-02, `prompts/SPEC-117-build.md`, HANDOFF-235 (maintainer answered Q1 to Q4 as recommended: decode the pre-1.1 convention, a versionless input follows T.81, ride `DEVELOP_VERSION` `"9"`, trust the label)
- [x] **verify** — completed 2026-12-03 (PR 439, HANDOFF-236; approved at 20c3ae5 with notes N-1 to N-3 for ship)
- [x] **ship** — completed 2026-12-03 (verify notes: N-1 fixed in DEC-098, N-2 fixed by a DNG 1.0 plane fuzz seed, N-3 fixed in part by two hand-worked tests, the two-component case deferred; archived)
