# SPEC-103 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-103-<cycle>.md`.

## Instructions

- [x] **design**: 2026-12-31, in the PROJ-007 orchestrator session, from `main` at `f56fb15`; not split (S), DEC-109 proposed, HANDOFF-274
- [x] **build**: prompt `prompts/SPEC-103-build.md` (HANDOFF-274), 2026-12-31, PR 553. Every pin matched; all ten held files develop as DEC-109 says and meet the dng_validate bar.
- [x] **verify**: prompt `prompts/SPEC-103-verify.md` (HANDOFF-276), cold, on PR 553 at `51a92b5`, PR 555. Approved, three follow-ups; FU-1 (the develop exception is wider than DEC-109 item 6 says) is to be settled before the ship accepts DEC-109.
- [x] **ship**: 2027-01-01, in the PROJ-007 orchestrator session, on `ship/spec-103-colour-tags` cut from `e18d999`. Fixed FU-1 to FU-3, recorded the re-summed costs, accepted DEC-109 with items 3 and 6 corrected, archived the spec.
