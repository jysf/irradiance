# SPEC-116 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-116-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-02 (open questions Q1 to Q4 await the maintainer before build)
- [x] **build** — completed 2026-12-02 (maintainer answered Q1 to Q4 YES, each the design's recommendation: reuse `PackedSizeMismatch` with the padded size, accept the behaviour change, ride `DEVELOP_VERSION` `"9"`, keep the tile and test-writer refusals)
- [x] **verify** — completed 2026-12-02 (PR 434, HANDOFF-234; approved at c91df45 with notes N-1 to N-3 for ship)
- [x] **ship** — completed 2026-12-02 (DEC-097 accepted; verify notes N-1 to N-3 fixed, N-3 red on mutant V6; archived)
