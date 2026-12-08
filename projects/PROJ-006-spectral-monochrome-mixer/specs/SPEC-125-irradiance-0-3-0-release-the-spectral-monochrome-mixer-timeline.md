# SPEC-125 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-125-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-08 (design PR); no new DEC; probes on `f7fbe9e`: the cached 0.2.7 present, `just semver-check-offline` 202 of 202 both ways, the package list equal to 0.2.7's 22 paths, `pb-guard` 0 findings with the local pin file, no PROJ-007 code, `Error` 40 bytes on both; three Open Questions for the maintainer
- [ ] **build** — HANDOFF-255, prompt `prompts/SPEC-125-build.md`: the 0.3.0 prep PR (Phase 1)
- [ ] **verify** — a cold verify of the prep PR, handoff minted at verify
- [ ] **ship** — prep-complete, cut-deferred; the maintainer tags the prep merge by SHA and publishes
