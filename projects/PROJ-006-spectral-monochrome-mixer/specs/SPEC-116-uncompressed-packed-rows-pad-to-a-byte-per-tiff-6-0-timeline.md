# SPEC-116 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-116-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-02 (open questions Q1 to Q4 await the maintainer before build)
- [x] **build** — completed 2026-12-02 (maintainer answered Q1 to Q4 YES, each the design's recommendation: reuse `PackedSizeMismatch` with the padded size, accept the behaviour change, ride `DEVELOP_VERSION` `"9"`, keep the tile and test-writer refusals)
- [ ] **verify** — prompt: pending (waiting on build)
- [ ] **ship** — prompt: pending (waiting on verify)
