# SPEC-104 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-104-<cycle>.md`.

## Instructions

- [x] **design**: 2027-01-01, in the PROJ-007 orchestrator session, from `main` at `98b8590`; split, the camera-profile tags are SPEC-133; DEC-111 proposed, HANDOFF-277
- [x] **build**: prompt `prompts/SPEC-104-build.md` (HANDOFF-277), 2027-01-01, PR 558. Every pin matched; all fourteen held files read back equal and meet the dng_validate bar.
- [x] **verify**: prompt `prompts/SPEC-104-verify.md` (HANDOFF-278), on `verify/spec-104-raw-image-tags` cut from `f3a94c29`; a cold session, 2027-01-01. APPROVED at `f3a94c29`, three follow-ups (FU-1 to FU-3).
- [x] **ship**: 2027-01-01, in the PROJ-007 orchestrator session, on `ship/spec-104-raw-image-tags` cut from `0141b4f`. Carried over the verify's three commits (PR 560 was merged into the build branch after that branch had been merged), fixed FU-1 to FU-3, recorded the re-summed costs, accepted DEC-111 with items 4 and 6 corrected, archived the spec.
