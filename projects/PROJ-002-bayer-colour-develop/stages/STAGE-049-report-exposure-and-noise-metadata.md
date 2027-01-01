---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-049                     # stable, zero-padded, continuous across the repo
  status: proposed                  # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-002                      # parent project
repo:
  id: irradiance

created_at: 2026-12-31
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "a caller can start a develop at the brightness the file asks for, and can see the file's own noise model, from irradiance alone"
  delivers:
    - "Sensor::baseline_exposure and Sensor::baseline_exposure_offset: DNG BaselineExposure and BaselineExposureOffset, exact rationals (SPEC-132)"
    - "Sensor::noise_profile: DNG NoiseProfile as scale and offset pairs, per plane or shared (SPEC-132)"
    - "Sensor::baseline_exposure_ev: the total in stops, ready for a caller to turn into tone::ToneMapOptions::exposure (SPEC-132)"
  explicitly_does_not:
    - "apply either value: every develop, tone and writer output stays byte-identical"
    - "compute 2^EV, invent a default, or derive a noise profile from BaselineNoise"

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# ⚠ GATED since PATCH-002 (DEC-022 amends DEC-013 §5, which said warn-only).
# `just cost-audit` FAILS if a stage with status: shipped has no real entry
# here. "A null here is honest; a guess is not" still stands — if a stage's
# orchestration genuinely has no observable split, add it to
# STAGE_ORCH_COST_GRANDFATHERED by name rather than inventing a figure.
orchestration_cost:
  sessions: []
                                    # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-049: Report exposure and noise metadata

## What This Stage Is

`Sensor` reports three DNG tags it reads past today: `BaselineExposure`, `BaselineExposureOffset` and
`NoiseProfile`. A caller gets them as exact values and decides what to do with them. irradiance applies
neither, so no output changes.

## Why Now

IR-REVIEW-01 (2026-12-30) ranked this R4, "improve now": small, additive, high confidence. The writer can
already write `BaselineExposure`, but the reader does not report it. On the held files it is -0.51 EV on the
K-3 III Monochrome, -0.78 on the M10 and +0.34 to +0.90 on the Pixels, so a caller that ignores it starts
those files at the wrong brightness. Onyx (the mono app) and the Leica colour app both asked to take exposure
from the file rather than guess. `NoiseProfile`, on the Canon and the three Pixels, is the input later
noise-aware work needs.

**Why this project.** It is a parser and metadata item on `Sensor`, like the colour metadata of STAGE-008
(SPEC-026). PROJ-002 is active and holds the other IR-REVIEW-01 stages (STAGE-046 for R2, STAGE-048 for R1).

## Success Criteria

- On every DNG in the corpus manifest (13 files), the three fields agree exactly with exiftool: the
  `BaselineExposure` rational as written, the `NoiseProfile` count and every value to exiftool's 15
  significant digits, and absence where exiftool shows none.
- Every malformed shape of each tag is `None` with its tag in `malformed_tags`, never a panic and never a
  failed `sensor()`, and the fuzz target reaches the new reads.
- Every existing output pin and determinism hash is unchanged; `DEVELOP_VERSION` and `TONE_MAP_VERSION` do
  not move.

## Scope

### In scope
- The three fields, the two types, the tag constants, `baseline_exposure_ev`, the `DOUBLE` reader, tests,
  the oracle and its red-proof, fuzz seeds, `irr ifd`, docs and the provenance row (SPEC-132).

### Explicitly out of scope
- Applying either value anywhere in irradiance.
- `BaselineNoise`, `BaselineSharpness`, `LinearResponseLimit` and extra camera-profile IFDs.
- The writer's `NoiseProfile` (SPEC-104, PROJ-007).
- Onyx's and the colour app's use of the values. They own it.
- Cutting a release. This rides in the next 0.3.x after SPEC-103.

## Spec Backlog

Format: `- [status] SPEC-ID (cycle) — one-line summary`

- [ ] SPEC-132 (design) [S] — `BaselineExposure`, `BaselineExposureOffset` and `NoiseProfile` on `Sensor`, report only; `DEC-110`

**Count:** 0 shipped / 1 active / 0 pending

## Design Notes

- **Order.** No code overlap with the writer (`src/dng/`) or SPEC-131 (new tests only). SPEC-104 already added
  `NoiseFunction` in DEC-110's shape. The build can start once the design PR merges.
- **Textual overlap.** `CHANGELOG.md` and `docs/provenance-ledger.md` may conflict with other writer builds.
  Rebase, do not reword the other spec's lines.

## Dependencies

### Depends on
- Shipped work only: the sealed `Sensor` (`DEC-049`), the interpretation class (`DEC-012`, `DEC-015`) and the
  colour-tag shape rules (`DEC-078` §7.1).

### Enables
- Onyx and the colour app starting a develop at the file's baseline exposure.
- Noise-aware quality work (IR-REVIEW-01 R7, R8) with a real per-file input.
- Writing back, through SPEC-104's writer, a `NoiseProfile` read from a source file.

## Stage-Level Reflection

*Filled in when the stage ships.*
