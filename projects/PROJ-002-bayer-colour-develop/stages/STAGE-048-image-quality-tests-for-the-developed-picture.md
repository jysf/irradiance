---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-048                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-002                      # parent project
repo:
  id: irradiance

created_at: 2026-12-31
shipped_at: 2027-01-01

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
  sessions:
    - tokens_total: 9477689
      estimated_usd: 6.44
      recorded_at: 2027-01-01
      notes: "STAGE-048 framing, SPEC-131's design and probes, HANDOFF-275, the build and verify briefs and the checks of both. Measured over the orchestrating session's transcript e4a7fd28-490d-4bfb-a043-2e00ec990f8a.jsonl between the request to frame it (2026-12-31) and the go-ahead to ship: 39 unique message.ids, largest output each, claude-opus-5-6, no subagents. The ship itself is SPEC-131's ship session."
                                    # - tokens_total: N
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

- [x] SPEC-131 (shipped on 2027-01-01) [S] — measure sharpness, demosaic detail, neutral fringing and noise on synthetic pictures, with two-sided limits

**Count:** 1 shipped / 0 active / 0 pending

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

- **Did we deliver the outcome in "What This Stage Is"?** Yes, against all three success criteria. The eight tests run in the normal suite with no corpus and pass
  on arm64 and x86_64 with the same bands. All ten deliberate faults turn the file red, in the build's copies and in the verify's own. No library code or output changed.
- **How many specs did it actually take?** One, SPEC-131, as planned. Expected S, actual S: 13.83M tokens against an estimate of 12M.
- **How many outlines survived unchanged?** Not framed with `just frame-stage`.
- **What changed between starting and shipping?** Nothing in the measurements. The failure messages now say what a failure means (FU-1), and the file's header lists what a demosaic fix must add first (FU-2).
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - None codified. A new measurement should be shown to move under a planted fault before its value is recorded; the design's colour warp figure measured nothing until that was done. This is
    `oracle-must-be-shown-red` applied at design time, so no new rule is needed.
- **Signals dispositioned at this close?** All 20 `watch` signals with `disposition_at: stage-close` were walked and all stay `watch`. `verify-handoff-assumes-the-build-pr-is-still-open` gains evidence, with no change to its count.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - No.
- **Cost.** SPEC-131 13.83M / $8.1 (its ship is a floor). Orchestration 9.48M / $6.44. Stage about 23.3M / $14.54.
- **Next.** The demosaic fix (review item R5), in a spec of its own. It is not scheduled.
