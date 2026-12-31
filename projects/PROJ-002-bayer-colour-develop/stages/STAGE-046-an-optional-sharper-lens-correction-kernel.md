---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-046                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-002                      # parent project
repo:
  id: irradiance

created_at: 2026-12-30
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "a developed image that keeps more of what the sensor recorded, by the caller's choice"
  delivers:
    - "DevelopOptions::warp_kernel: a sharper lens correction for the mono develop and the developed mix (SPEC-129)"
    - "warp::apply_warp_with_into: the same choice for a caller that applies the warp itself (SPEC-129)"
  explicitly_does_not:
    - "change any existing output: the default stays bilinear, bit for bit"
    - "add options to the colour develop, or change Onyx"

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

# STAGE-046: An optional sharper lens-correction kernel

## What This Stage Is

A caller of `irradiance` can choose how the lens correction resamples the image. Today's bilinear result
stays the default and does not change by a single bit. The new choice, Catmull-Rom, keeps more fine detail and
more grain. An app can offer it to its user under names such as "Smooth" and "Crisp".

## Why Now

Every Q2 Monochrom frame carries a lens correction, and bilinear resampling softens it. A review on
2026-12-30 measured the loss: bilinear keeps about half of the finest contrast in flat areas at every ISO from 200
to 6400, where Catmull-Rom keeps about 0.68. The maintainer asked for the sharper version on the same day,
on condition that it is optional.

**Why this project.** The develop options shipped in PROJ-004, which is closed. PROJ-002 is active and already holds
the stages added after framing (STAGE-014, 027 to 030 and 033), so this one sits with them.

## Success Criteria

- With default options, every existing output pin and determinism hash is unchanged, and
  `DEVELOP_VERSION` stays `"9"`.
- With `CatmullRom`, both the mono develop and the developed mix produce the sharper result, identical at
  every thread count and on arm64 and x86_64.
- A Q2 Monochrom develop with `CatmullRom` takes at most 2.0 times the default's time.

## Scope

### In scope
- The kernel, the option, `apply_warp_with_into`, tests, fuzzing, a benchmark entry and docs (SPEC-129).

### Explicitly out of scope
- Lanczos3 or any other kernel, and a strength control.
- Options on the colour develop. That is a project of its own.
- The chromatic-aberration step, which stays bilinear.
- Onyx's shader, parity test and control. Onyx owns those.
- Cutting a release. The option ships in the next one after 0.3.2.

## Spec Backlog

Format: `- [status] SPEC-ID (cycle) — one-line summary`

- [ ] SPEC-129 (build) [M] — `WarpKernel` and `DevelopOptions::warp_kernel`, `apply_warp_with_into`, on the mono develop and the developed mix; `DEC-106` (proposed)

**Count:** 0 shipped / 1 active / 0 pending

## Design Notes

- **Onyx goes second.** Its viewport draws the warp in Metal, bilinearly. Until its shader has the same
  kernel, it should not offer the sharper export, because the preview would no longer match the file.
- **Order.** Start the build after 0.3.2 lands, so that release does not pick up a half-reviewed option.

## Dependencies

### Depends on
- Shipped work only: the options (`DEC-058`), the framed warp (`DEC-095`, `DEC-101`) and the threads (`DEC-102`).

### Enables
- A "Crisp" lens-correction setting in Onyx.
- The same choice on the colour develop, once the colour develop takes options.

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
