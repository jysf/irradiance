---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-047                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-008                      # parent project
repo:
  id: irradiance

created_at: 2026-12-31
shipped_at: 2026-12-31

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
  sessions:                         # - tokens_total: N
    - tokens_total: 29219740
      estimated_usd: 22.07
      recorded_at: 2026-12-31
      notes: "SPEC-130 orchestration and design: the tunable-Hable probe, SPEC-130, DEC-108, HANDOFF-272/273, the build/verify/ship prompts and cycle checks. A FLOOR: the SPEC-130 orchestrating session's transcript 35fea371-e5d0-42e0-9030-4948a64f686a.jsonl (its subagents folder is empty), measured on 2026-12-31 during SPEC-130's ship while the session was still running (deduped by message.id, largest output each). 119 unique message.ids, all claude-opus-5-5, input 258, cache-creation 426,004 (all 1-hour), cache-read 28,654,278, output 139,200, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The prompt's figure before this ship started was 27,673,239 tokens, 20.83 USD."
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

- [x] SPEC-130 (shipped on 2026-12-31) [S] — Tunable Hable constants: `ToneMapOptions::hable` (A to F, default the post's values), checked so the curve is strictly increasing on every `t ≥ 0`, the general cancellation-free form with an exact `F·C` for non-default sets and `DEC-107`'s integer form at the defaults; `DEC-108`

**Count:** 1 shipped / 0 active / 0 pending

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

*Filled in at the close, 2026-12-31, from SPEC-130's reflection and cost records.*

- **Did we deliver the outcome in "What This Stage Is"?** Yes. `ToneMapOptions::hable`
  carries A to F, defaulting to the 2010 post's values, and at the defaults the output is
  `DEC-107`'s integer form, bit-identical to SPEC-127's (`HABLE_COMMITTED` unchanged). Every
  other set is checked by `DEC-108`'s ranges and joint test, refused before any write with
  `InvalidHableConstant`, and computed in the general form with an exact `F·C`. Both success
  criteria hold: the default hash matches exactly, and every accepted set maps into `[0, 1]`,
  non-decreasing, against a double-double oracle shown red on fourteen designed mutants with
  pre-registered counts. The verify's independent probe found 0 inputs more than 1 ulp from
  the correctly rounded exact curve over every non-negative finite `f32` at more than 200
  constant-and-option runs. Hable and its constants are unreleased, held for 0.3.3.
- **How many specs did it actually take?** One, as planned: SPEC-130 [S], landing at [S]
  (37.9M tokens recorded on the spec against a 35M estimate, the ship a floor, plus 29.2M of orchestration and
  design in the entry above, a floor).
- **How many outlines survived unchanged?** n/a, not framed with `just frame-stage`. The one
  outline written at SPEC-127's ship held its scope to ship: A to F as a checked option, the
  general form, the integer form at the defaults, and a determinism story.
- **What changed between starting and shipping?** The design probe found the general form
  needs `F·C` computed exactly (a rounded product is up to 1,024 ulps off near `E = F·C`),
  which added Dekker's two-product to the library and to the provenance ledger.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - None landed. FU-2 repeats SPEC-127/FU-3's shape (a tone-map rustdoc claim about reaching
    1.0 that held only at the defaults or only before the cast), two instances in two stages,
    both doc-only and caught at verify. The candidate template line STAGE-039 recorded stands
    as a candidate: when a doc generalises a rule, re-check each claim it inherits against the
    new inputs.
- **Signals dispositioned at this close?** All 20 `disposition_at: stage-close` signals with
  status `watch` were walked and stay `watch`; none reached its bar.
  `red-first-covers-only-the-integration-suite` was applied, not violated: the build's
  red-first commit included the unit test `two_product_is_exact`.
  `token-estimate-undershoots-corpus-probing-specs` records SPEC-130 at 1.08 times its 35M
  estimate, which was sized from SPEC-127's actual. A process note, not a new signal: the
  verify and this ship both found their prompt's branch checked out in the orchestrator's
  worktree, so each worked on its own worktree branch at the same commit and pushed to the
  named branch.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - No. SPEC-130's oracle-rounding lesson (round a double-double correctly, not by
    `hi as f32`) is one instance, recorded in its reflection.
