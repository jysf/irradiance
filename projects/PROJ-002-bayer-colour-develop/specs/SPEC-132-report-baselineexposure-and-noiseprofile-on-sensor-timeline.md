# SPEC-132 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-132-<cycle>.md`.

## Instructions

- [x] **design** — spec, `DEC-110` (proposed), `STAGE-049` and the exiftool and `dng_validate` probes over the 13 manifest DNGs, 2026-12-31.
- [x] **build** — `prompts/SPEC-132-build.md`, `HANDOFF-280`, branch `feat/spec-132-exposure-noise-metadata`, 2027-01-01. Stub and tests first, then the reads; M1 to M16 each seen red; every gate green.
- [ ] **verify** — a cold review in its own session; its handoff number is minted from fresh `main` at verify time.
- [ ] **ship** — in its own session: costs summed, `DEC-110` accepted, spec archived, `STAGE-049` closed.
