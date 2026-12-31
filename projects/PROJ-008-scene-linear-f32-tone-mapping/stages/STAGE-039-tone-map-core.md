---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-039                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-008                      # parent project
repo:
  id: irradiance

created_at: 2026-11-28
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "the scene-linear f32 entry, its curves and its sRGB encoders: the whole of PROJ-008's thesis except the release"
  delivers:
    - "tone::tone_map_f32_into: scene-linear f32 at or above 0, values above 1.0 included, mapped into [0, 1] by extended Reinhard (SPEC-101) or Hable (SPEC-103)"
    - "[0, 1] f32 encoded to 16- and 8-bit sRGB through the existing SRGB_ENCODE_* tables (SPEC-102)"
  explicitly_does_not:
    - "change develop_into, DEC-018's u16 output, the existing tone encoders or the committed tables"
    - "AgX, a luminance mode, auto-exposure, or any I/O"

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
  sessions:                         # - tokens_total: N
    - tokens_total: 15637789
      estimated_usd: 12.37
      recorded_at: 2026-12-28
      notes: "SPEC-101 orchestration: activation, build and verify prompts and handoffs, the rustdoc 1.101 CI fix in PR 523, cycle checks. A FLOOR measured live on 2026-12-28 over the orchestrating session's transcript 1ca9c408-059b-411f-bf83-f77669c0f8ce.jsonl while it was still running (deduped by message.id, largest output each, all claude-opus-5-5, priced per docs/cost-tracking.md Pricing with 1-hour cache writes at 2x)."
    - tokens_total: 16902531
      estimated_usd: 16.41
      recorded_at: 2026-12-29
      notes: "SPEC-128 orchestration and design: the quantiser probe, SPEC-128, DEC-105, HANDOFF-265/266, the build/verify/ship prompts and cycle checks. A FLOOR: the orchestrating session 1ca9c408-059b-411f-bf83-f77669c0f8ce measured live on 2026-12-29 at 32,540,320 tokens / 28.78 USD, minus its SPEC-101 entry above (15,637,789 / 12.37), so the two entries do not double-count."

                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-039: Tone-map core

## What This Stage Is

`tone` gains a scene-linear `f32` path. `tone_map_f32_into` maps samples at or above 0,
values above 1.0 included, into display-linear `[0, 1]` through a fixed published curve,
per channel, in basic-operations `f64` (`DEC-089`). Two encoders then quantise that `[0, 1]`
`f32` to `u16` and look it up in the existing `SRGB_ENCODE_16` / `SRGB_ENCODE_8` tables. When
the three specs ship, a caller holding `srgb_linear_plane_f32_into`'s unclamped plane
(`DEC-079`) gets an 8- or 16-bit sRGB image whose highlights roll off instead of clipping.

## Why Now

See `PROJ-008`'s brief. This is the project's only build stage; STAGE-040 is the release.

## Success Criteria

- `PROJ-008`'s first four success signals hold for both curves.
- Each spec lands in its own PR (`one-spec-per-pr`) with its oracle shown red.

## Scope

### In scope
- The options struct, the `f32` entry, its refusals and extended Reinhard (SPEC-101).
- The `[0, 1]` `f32` to sRGB16/sRGB8 encoders (SPEC-102).
- Hable (SPEC-103).

### Explicitly out of scope
- Everything `PROJ-008`'s brief puts out of scope.

## Spec Backlog

Format: `- [status] SPEC-ID (cycle) — one-line summary`

- [x] SPEC-101 (shipped on 2026-12-28) [M] — `ToneMapOptions`, `tone_map_f32_into`, its refusals and extended Reinhard, with the oracle, red-proof, sweep test and hashes; `DEC-089`
- [x] SPEC-128 (shipped on 2026-12-29) [S] — `encode_srgb16_from_f32_into` / `encode_srgb8_from_f32_into`: the `[0, 1]` `f32` to sRGB16/sRGB8 encoders, quantising round half up in `f64` to `u16` and looking up the existing tables; `DEC-105`
- [ ] SPEC-127 (build) [S] — Hable as a second `ToneMapCurve`: the post's Uncharted 2 operator in a cancellation-free `f64` form, normalised at the white point (default 11.2, shared `white_point`), no built-in exposure bias; also owns `SPEC-101/FU-2` (a non-dyadic hash; the reorder is unobservable) and `FU-3` (the scan's path forms); `DEC-107`

**Count:** 2 shipped / 1 active / 0 pending

## Design Notes

- **Order.** SPEC-102 depends on nothing in SPEC-101 but its `[0, 1]` contract, so it can
  design in parallel; SPEC-103 depends on SPEC-101's options struct.
- **Naming.** The new enum is `ToneMapCurve`, not `ToneCurve`: `DEC-025` and `src/tone.rs`
  already call the sRGB OETF "the tone curve".

- **Spec IDs (noted 2026-12-27).** This file and SPEC-101 call the encoder spec "SPEC-102"
  and Hable "SPEC-103", but those IDs were minted before PROJ-007 took SPEC-102 to SPEC-106.
  The encoder and Hable specs must mint their real IDs with `just new-spec` at design. SPEC-101
  is left as written; read its "SPEC-102" and "SPEC-103" as "the encoder spec" and "the Hable
  spec". The encoder spec minted SPEC-128 on 2026-12-29 and Hable minted SPEC-127 at SPEC-101's
  ship.
- **Release split (2026-12-30).** The maintainer chose to release SPEC-101 and SPEC-128 as 0.3.2
  (STAGE-040) without waiting for Hable. SPEC-127 moves to a later release, and this stage
  stays active for it; it does not gate STAGE-040. `ToneMapCurve` is `#[non_exhaustive]`, so
  Hable is additive whenever it ships.

## Dependencies

### Depends on
- PROJ-001's `tone` module and tables (`DEC-025`); PROJ-006's unclamped `f32` plane (`DEC-079`).

### Enables
- STAGE-040, the 0.3.2 release of SPEC-101 and SPEC-128 (written "0.2.x" before 0.3.0
  shipped). Since 2026-12-30 it no longer waits for this stage; Hable ships in a later release.

## Stage-Level Reflection

*Filled in when status moves to shipped.*
