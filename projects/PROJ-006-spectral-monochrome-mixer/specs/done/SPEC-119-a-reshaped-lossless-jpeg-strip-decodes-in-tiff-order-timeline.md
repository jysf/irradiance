# SPEC-119 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-119-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-03; the maintainer answered Q1 to Q5 as recommended on 2026-12-04: support reshaped strips, keep reshaped tiles refused (tile support is follow-up FU-1, signal `reshaped-ljpeg-tile-support`), the new `LjpegReshapedTileUnsupported`, the "strip or tile" message, no downloads
- [x] **build** — completed 2026-12-03, `prompts/SPEC-119-build.md`, HANDOFF-240 (built to the answers: reshaped strips decode by sample count, reshaped tiles refused as `LjpegReshapedTileUnsupported`, the "strip or tile" message; `DEC-100` accepted)
- [x] **verify** — completed 2026-12-04, HANDOFF-241: approved at 9e5247b with notes N-1 to N-5 (none blocking)
- [x] **ship** — completed 2026-12-04 (verify notes: N-2 fixed, the tile message test pins "decodes to 32x8", red under V4 in a scratch copy; N-4 fixed, a reshaped second tile and reshaped partial final tiles refused, all 12 cases red with the tile check removed; N-1 no action, an approval; N-3 no action, the design's PDF quote and the verify's SDK source read agree; N-5 no action, the build's 600 s fuzz runs and CI cover the invariant and the ship changes no src; FU-1 stays the open signal `reshaped-ljpeg-tile-support`; archived)
