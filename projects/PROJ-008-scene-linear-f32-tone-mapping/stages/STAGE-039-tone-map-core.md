---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-039                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-008                      # parent project
repo:
  id: irradiance

created_at: 2026-11-28
shipped_at: 2026-12-31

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
    - tokens_total: 22606987
      estimated_usd: 16.42
      recorded_at: 2026-12-31
      notes: "SPEC-127 orchestration and design: the Hable probe, SPEC-127, DEC-107, HANDOFF-268/270, the build/verify/ship prompts and cycle checks. A FLOOR: the SPEC-127 orchestrating session's transcript 371830e2-6d53-4f44-9e0b-afc447193241.jsonl and its subagents folder, measured on 2026-12-31 during SPEC-127's ship while the session was still running (deduped by message.id, largest output each). Main session: 98 unique message.ids, all claude-opus-5-5, input 216, cache-creation 275,557 (all 1-hour), cache-read 22,213,934, output 96,727, 22,586,434 tokens / 16.28 USD at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. One claude-haiku-5-5 web-fetch subagent: 2 message.ids, 20,553 tokens (input 4, cache-creation 13,649 as 5-minute writes, cache-read 4,723, output 2,177); docs/cost-tracking.md lists no Haiku rates, so it is priced at the Opus rates above with 5-minute writes at 1.25x, 0.14 USD, an upper bound. The prompt's figure before this ship started was 20,699,317 tokens, about 15.10 USD."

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
- [x] SPEC-127 (shipped on 2026-12-31) [S] — Hable as a second `ToneMapCurve`: the post's Uncharted 2 operator in a cancellation-free `f64` form, normalised at the white point (default 11.2, shared `white_point`), no built-in exposure bias; also owns `SPEC-101/FU-2` (a non-dyadic hash; the reorder is unobservable) and `FU-3` (the scan's path forms); `DEC-107`

**Count:** 3 shipped / 0 active / 0 pending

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

*Filled in at the close, 2026-12-31, from the three specs' reflections and cost records.*

- **Did we deliver the outcome in "What This Stage Is"?** Yes. `tone_map_f32_into` maps
  scene-linear `f32` into display-linear `[0, 1]` by extended Reinhard (SPEC-101, `DEC-089`)
  or Hable (SPEC-127, `DEC-107`), per channel in basic-operations `f64`, and
  `encode_srgb16_from_f32_into` / `encode_srgb8_from_f32_into` (SPEC-128, `DEC-105`) quantise
  that `[0, 1]` to the existing tables. `PROJ-008`'s first four success signals hold for both
  curves: each curve is checked within 1 `f32` ulp against an independent `f64` form over
  every non-negative finite `f32` (at the design probe) and on the oracle's input set (in the
  suite), with the oracle shown red; the outputs are hashed and agree on the x86_64 leg under
  `TONE_MAP_VERSION = "1"`; non-finite input is refused before any write, and the 46,080-case
  sweep never panics; no existing output changed and `[dependencies]` is empty. Each spec
  landed in its own PR with its oracle shown red. SPEC-101 and SPEC-128 shipped in 0.3.2;
  Hable waits for a later 0.3.x release.
- **How many specs did it actually take?** Three, as planned: SPEC-101 [M], SPEC-128 [S] and
  SPEC-127 [S], each landing at its expected size.
- **How many outlines survived unchanged?** n/a, not framed with `just frame-stage`. Of the
  three outlines written at framing, all three held their scope to ship. Two were re-minted
  (the "SPEC-102" and "SPEC-103" IDs belonged to PROJ-007, so they became SPEC-128 and
  SPEC-127), and Hable also took two carried follow-ups (`SPEC-101/FU-2` and `FU-3`).
- **What changed between starting and shipping?** The release split (2026-12-30): SPEC-101
  and SPEC-128 went out as 0.3.2 without waiting for Hable, and the maintainer asked for
  tunable Hable constants, framed as STAGE-047 / SPEC-130 at this close.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - None landed. The recurring shape across the three verifies was a doc or probe summary
    claim the measurements already contradicted (SPEC-128/FU-1, SPEC-127/FU-1 and FU-3), each
    fixed at its ship. A candidate design-template line, not added here: a probe's summary
    sentence quotes the measured extremes, and a claim about output values says whether it
    holds before or after the final cast.
- **Signals dispositioned at this close?** All 20 `disposition_at: stage-close` signals with
  status `watch` were walked and stay `watch`; none reached its bar. Two got notes:
  `closed-form-numeric-needs-extreme-magnitude-fixtures` was applied (whole-domain probes at
  2²⁴ and 2⁻²⁴, and Hable's cancellation-free form), and
  `analytic-oracle-premise-must-survive-rounding` has a related, uncounted candidate
  (SPEC-127/FU-3, a doc sentence true before the cast and false after it).
  `token-estimate-undershoots-corpus-probing-specs` records SPEC-128 and SPEC-127 running
  at 1.75 and 2.49 times their 15M estimates (26.2M and 37.3M), neither corpus-probing; SPEC-127's estimate left out the design, which is in the orchestration entry.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - The probe-summary and before-or-after-the-cast candidate above, as a watch item only if
    it recurs outside this stage.
