---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-047                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-008                      # parent project
repo:
  id: irradiance

created_at: 2026-12-31
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "Hable's shoulder and toe as a caller's choice, added after the thesis's fixed-curve core shipped (STAGE-039)"
  delivers:
    - "Hable's A to F as a tone-map option, defaulting to the 2010 post's values, so the default output is unchanged (SPEC-130)"
  explicitly_does_not:
    - "change Hable's or Reinhard's output at their defaults, or any committed hash"
    - "add another curve, a curve editor, AgX or a luminance mode"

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
  sessions: []                      # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-047: Tunable Hable constants

## What This Stage Is

`tone_map_f32_into`'s Hable curve gains its six published constants, A to F, as an option.
At the defaults (the 2010 post's values) the output is bit-identical to what SPEC-127 ships;
other constant sets are range-checked so the curve stays increasing and finite, and are
computed in a cancellation-free form with a stated determinism contract.

## Why Now

The maintainer asked for it on 2026-12-30, while SPEC-127 was in build, and moved the brief's
"Hable's shoulder and toe constants" non-goal here. STAGE-039 shipped at SPEC-127's ship, so
the work gets its own stage. Hable is not yet released, so this can land before or after the
0.3.x release that carries it.

## Success Criteria

- Hable at the default constants matches `HABLE_COMMITTED` exactly.
- Every accepted constant set maps into `[0, 1]`, non-decreasing, checked against an
  independent oracle shown red; every rejected set is refused before any write.

## Scope

### In scope
- Hable's A to F as an option, its range checks, the general form, and its determinism and
  version story (SPEC-130).

### Explicitly out of scope
- Everything `PROJ-008`'s brief keeps out of scope, including any other tuning surface.

## Spec Backlog

Format: `- [status] SPEC-ID (cycle) — one-line summary`

- [ ] SPEC-130 (build) [S] — Tunable Hable constants: `ToneMapOptions::hable` (A to F, default the post's values), checked so the curve is strictly increasing on every `t ≥ 0`, the general cancellation-free form with an exact `F·C` for non-default sets and `DEC-107`'s integer form at the defaults; `DEC-108`

**Count:** 0 shipped / 1 active / 0 pending

## Design Notes

- One spec. Its design (2026-12-31) wrote `DEC-108`, which extends `DEC-107` without amending it.
- The design probe found that `DEC-107`'s rewrite generalises, but only with `F·C` computed
  exactly: with a rounded product, a set with E close to `F·C` is up to 1,024 ulps off. And the
  general form at the default constants differs from the integer form by 1 ulp on 1,247 to
  147,925 inputs per white point, so the defaults keep the integer form.

## Dependencies

### Depends on
- STAGE-039 (shipped): `ToneMapCurve::Hable`, `DEC-107` and the tone-map options (SPEC-127).

### Enables
- The film-look app shaping Hable's shoulder and toe without a custom curve.

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **How many outlines survived unchanged?** <n of m — only if this stage was
  framed with `just frame-stage`. Counts outlines whose scope held from frame to
  ship. A low number means framing ran ahead of what was knowable; a high one
  means it's paying for itself.>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Signals dispositioned at this close?** (Prompt 1d step 7) Every
  `type: lesson` signal in `/guidance/signals.yaml` owned by this stage close
  was walked — codified (at its bar), left `watch`, or dropped. No silent carry.
  - <note what codified / what's still watch + its N>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items — record below-bar ones as `watch` signals; don't codify yet>
