---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-048                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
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
  advances: "a developed picture whose sharpness, colour detail and noise are measured on every change, not assumed"
  delivers:
    - "tests that fail when the picture gets softer, noisier or more fringed, or better without a decision (SPEC-131)"
  explicitly_does_not:
    - "change any output: this stage measures the picture and does not improve it"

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

# STAGE-048: Image-quality tests for the developed picture

## What This Stage Is

The test suite can say how good a developed picture is. Today it proves that the output is the same as before, or the same as a
second copy of the same formula. After this stage it also measures how much fine detail survives, how far the colours drift on fine neutral
detail, and how much noise comes through, against a known true picture.

## Why Now

The 2026-12-30 review (`docs/reviews/2026-12-30-ir-review-01/`) found two quality faults that every existing test passed: the
soft lens correction, since answered by SPEC-129, and a demosaic colour correction at half the patent's strength. The second is still there.
It cannot be fixed safely without these measurements, because the obvious fix makes ordinary daylight pictures worse (see Design Notes).

## Success Criteria

- The measurements run in the normal test suite, on synthetic pictures, with no corpus file, on arm64 and x86_64.
- Ten deliberate faults in the demosaic and the warp each turn at least one measurement red.
- No library code and no output changes.

## Scope

### In scope
- One test file measuring the mono warp, the demosaic, the developed mix and the colour develop (SPEC-131).

### Explicitly out of scope
- Fixing the demosaic. That is the next piece of work and needs its own spec and decision.
- Judging real photographs, or comparing with other RAW engines.
- Colour accuracy against a chart. That is SPEC-035, which waits for the ColorChecker photograph.

## Spec Backlog

Format: `- [status] SPEC-ID (cycle) — one-line summary`

- [ ] SPEC-131 (design) [S] — measure sharpness, demosaic detail, neutral fringing and noise on synthetic pictures, with two-sided limits

**Count:** 0 shipped / 1 active / 0 pending

## Design Notes

- **What the demosaic does today.** On straight neutral lines, the error in red or blue is `K · |g − 1/2| / g`, where `g` is that channel's
  `AsShotNeutral` value (green is 1) and `K` depends only on how fine the lines are. The probe matches this to 0.0002 wherever nothing is clamped.
  The error is zero at `g = 1/2`. Daylight red is near that on several held cameras: 0.49 on a Leica Q2, 0.48 on an M10, 0.45 on a Pixel 3a. That is
  why nobody saw it.
- **What that means for a fix.** The right strength is `g` itself: half for daylight red, full only when the channels are balanced. Using the
  patent's divisors alone takes the red error on the finest daylight lines tested from 0.00 to 0.85. Balancing the channels before the demosaic and then using the patent's
  divisors gives zero error on straight lines. This is evidence for a later spec, not a decision.

## Dependencies

### Depends on
- Shipped work only: the demosaic (SPEC-031), the colour develop (SPEC-033), the developed mix (SPEC-093) and the warp kernels (SPEC-129).

### Enables
- A demosaic fix that can show it helps (review item R5).
- Options on the colour develop, such as a sharper warp, with a measured effect.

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
