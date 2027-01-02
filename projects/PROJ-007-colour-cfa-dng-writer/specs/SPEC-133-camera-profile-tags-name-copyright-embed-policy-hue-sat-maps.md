---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-133
  type: story                      # epic | story | task | bug | chore
  cycle: frame                     # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: null             # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: []                # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-007
  stage: STAGE-035
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: []                    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: []                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-104]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-035's <capability>". Optional; null is acceptable.
value_link: null

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: null
  sessions: []
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# SPEC-133: Camera-profile tags: name, copyright, embed policy, hue-sat maps, look table and tone curve

> **OUTLINE — `cycle: frame`.** This spec exists so its ID is stable and
> siblings can declare `depends_on: [SPEC-133]`. Capture **scope** (Context /
> Goal / Non-Goals) and **dependencies** only — the *approach* is designed
> just-in-time when this moves to `design`. Do not pre-design it here.

## Context

Split from SPEC-104 at its design (DEC-111 item 1). The held colour files carry a camera
profile beside their colour matrices, and the writer drops it. These tags need shape rules
that a single number does not: dimensions, a data length that follows from them, and pairs
that only make sense together.

*Measured at SPEC-104's design, 2027-01-01, for this spec's design to start from. `-PB` files
are not listed.*

- **Held:** `ProfileName` (5D3, the three Pixels, M10, whose name ends in spaces),
  `ProfileEmbedPolicy` 0 (5D3, Pixels), `ProfileCopyright` and `ProfileHueSatMapDims` with
  `Data1` and `Data2` (5D3, Pixel 4a: 90 × 30 × 1), `ProfileLookTableDims` and `Data` (5D3
  and Pixel 4a 36 × 8 × 16, M10 3 × 2 × 1), `ProfileLookTableEncoding` 0 (M10).
- **Not held:** `ProfileToneCurve` and `ProfileHueSatMapEncoding`.
- **dng_validate 1.7.1** warns about a data length that does not match the dimensions, an odd
  or one-point tone curve, and (with a CFA) a zero-saturation entry whose value scale is not
  1. It says nothing about dimensions without data, data without dimensions, one saturation
  division, NaN or infinite values, an embed policy of 4, an encoding of 7, or a tone curve
  that runs backwards. So it cannot be the only oracle here.

## Goal

The profile tags above are written as typed options, for a CFA write, and read back bit for
bit. Each table's length is checked against its dimensions.

Questions for the design: which of the rules dng_validate ignores the writer should check;
whether a mono write may carry a profile; `&[f32]` or raw bytes for the tables; and whether
`BaselineExposureOffset` and `DefaultBlackRender`, which are also profile tags, belong here. The DNG text gives `BaselineExposureOffset` as `RATIONAL`, but dng_validate
warns about that type and accepts `SRATIONAL`.

## Non-Goals

- Applying a profile, or reading one into `Sensor`.
- Extra camera profiles (`ExtraCameraProfiles`), the third illuminant's tables, and the
  DNG 1.6 and 1.7 profile tags.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer — if yes but not done this session, record it in
   `/guidance/signals.yaml`: `type: lesson` (with its N-count) for a recurring
   coding pattern, `type: process-debt` for tooling/process friction. A close
   then forces the decision. See `docs/signals.md`.>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — <one word>
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — <answer | none>
