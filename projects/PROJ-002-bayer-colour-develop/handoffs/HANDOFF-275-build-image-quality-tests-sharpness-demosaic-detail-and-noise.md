---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-275
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-31
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-131

project:
  id: PROJ-002
  stage: STAGE-048
repo:
  id: irradiance

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-6                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 4203419               # REAL combined count — what cost-audit reads
  estimated_usd: 3.02              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 23
  branch: test/spec-131-image-quality
  pr: https://github.com/jysf/irradiance/pull/559
  completed_at: 2027-01-01               # YYYY-MM-DD
  notes: "Floor: own transcript summed while the session was live, 22 message ids, no subagents; the handback commit and push come after. Input 46, cache creation 191822 (1-hour), cache read 3976970, output 34581, priced at the claude-opus-5-6 rates HANDOFF-214 records."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2027-01-01
---

# HANDOFF-275: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `SPEC-131` to `claude-opus-5` (acting as `implementer`, a separate Claude Code session in
its own worktree) for the **build** cycle. The task is one new test file, `tests/image_quality.rs`, which measures developed synthetic pictures against
their known true values. No library code changes.

**Start only when** the design PR (SPEC-131, STAGE-048, this file) is merged to `main`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-002-bayer-colour-develop/brief.md`
- **Stage:** `./projects/PROJ-002-bayer-colour-develop/stages/STAGE-048-image-quality-tests-for-the-developed-picture.md`
- **Spec:** `./projects/PROJ-002-bayer-colour-develop/specs/SPEC-131-image-quality-tests-sharpness-demosaic-detail-and-noise.md`. The contract is its pictures, figures, tables, AC1 to AC8 and the failing tests.
- **Build prompt:** `./projects/PROJ-002-bayer-colour-develop/specs/prompts/SPEC-131-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-031`: the demosaic, and what it says about the strength of its colour correction.
- `DEC-106` and `DEC-024`: the two warp kernels. `DEC-106` has the cubic weights.
- `DEC-052`: `Sensor` and `Cfa` are `#[non_exhaustive]`, so start from their `test_fixture()`.
- `DEC-084`: the developed mix.

### Constraints that apply

- `oracle-must-be-shown-red`, `test-before-implementation`: see AC5, AC6 and the spec's red-first rule.
- `no-new-top-level-deps-without-decision`: no dependency, in the library or for tests.
- `one-spec-per-pr`.

### Prior related work

- `docs/reviews/2026-12-30-ir-review-01/probe/src/bin/qualitydesign.rs` and `probe/results/qualitydesign.txt`: the design's own measurements. Our own
  code, so it may be read. It is dense; write the test plainly rather than pasting it.
- `tests/warp_kernel.rs` (`SPEC-129`): the same pattern of a rewrite inside the test with faults put into it.

## Expected Deliverables

- `tests/image_quality.rs` with the eight tests the spec names, all passing.
- A PR against `main` from `test/spec-131-image-quality`. Its description lists this handoff, the spec, stage and project, "new DEC: none", and the AC6 table.
- **The AC6 table:** for each of the ten faults put into a scratch copy of the library, which tests went red, and the unchanged copy's result.
- The debug-build running time of the file.
- The gates, run and named in the handback: `just test` (it already passes the all-features flag); `just lint`, `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
  `just doc-check`; `just msrv`; `just validate`; `just cost-audit`; `just decisions-index --check`.

## Out of Scope

- Any edit under `src/`, including a fix to the demosaic.
- Coloured pictures, real photographs and comparisons with other engines.
- Editing or removing an existing test.

## Watch-outs (read before the first edit)

- **Two-sided.** A figure that improves must fail too. Do not write the limits as ceilings.
- **Values come from the spec.** If a figure lands outside its band, here or on the x86_64 CI leg, stop and report it. Do not re-record it or widen the band.
- **The colour warp must be mandatory** (`flags = 0`). An optional one is skipped, and the test then measures no warp at all.
- **Zero the black levels together:** `black_level`, `black_levels` with four entries, and `black_levels_exact`. A single entry is refused.
- **All four Bayer phases.** The design's rewrite handles RGGB only, which is all AC5 needs. AC2 needs the library on all four.
- **Faults go into a scratch copy**, never this worktree. Each replacement must be checked to have matched the source, or the fault was not planted.
- **G1 and G2** change the choice of axis in the green step only. D1 changes the diagonal step only.
- **Shared fixtures.** `tests/support/developed_mix.rs` needs its sibling modules declared in the crate root; see how `tests/developed_mix.rs` does it.
- Do not open the source of any RAW engine.
- Commit bodies are plain prose with no code tokens, or the push is rejected. Use `/usr/bin/git` and stage explicit paths.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `test/spec-131-image-quality`, https://github.com/jysf/irradiance/pull/559
- **Completed at:** 2027-01-01
- **All acceptance criteria met?** Yes on arm64. The x86_64 half of AC8 is CI's, and its result was not known when this was written. AC6 is to be run again by verify.

**Red first.** With every expected value at 0, all eight tests failed (commit `58e46cb1`). Figures outside their band:

| Test | Outside, of those checked |
|---|---|
| `the_warp_keeps_what_its_weights_say` | 30 of 32 |
| `neutral_detail_through_the_demosaic` | 336 of 540 |
| `noise_through_the_demosaic` | 9 of 9 |
| `neutral_detail_through_the_developed_mix` | 68 of 72 |
| `neutral_detail_stays_neutral_in_colour` | 36 of 36 |
| `the_colour_develop_warp_keeps_its_detail` | 6 of 6 |
| `the_demosaic_rewrite_is_the_library_and_its_faults_are_red` | 84 of 216, in its unfaulted control |
| `the_warp_faults_are_red` | 30 of 32, in its unfaulted control |

The rest are figures whose true value is within a band of 0. The 540 are 432 errors (4 phases, 108 figures) and 108 spreads over the phases.

**Green.** With the spec's values and bands all eight pass. No value was re-recorded and no band changed.

**AC5.** The demosaic rewrite equals the library on all 1,769,472 samples, and the sampler rewrite on all 1,048,576. Figures each fault puts outside AC2's or AC1's band:

| P | P1 | C0 | G0 | G1 | G2 | D1 | W1 | W2 | W3 |
|---|---|---|---|---|---|---|---|---|---|
| 72 of 216 | 56 of 216 | 72 of 216 | 50 of 216 | 54 of 216 | 50 of 216 | 34 of 216 | 16 of 16 | 4 of 16 | 16 of 16 |

**AC6, the real library.** Each fault was put into a scratch copy outside the worktree, and every replacement was checked to match the source exactly once. The unchanged copy is green. Each cell is the figures
outside their band, of those checked; "-" is a green test. The last two tests also went red where marked, because their rewrite no longer equals the library.

| Fault | Demosaic (540) | Noise (9) | Mix (72) | Fringe (36) | Colour warp (6) | Warp (32) | Demosaic rewrite | Warp rewrite |
|---|---|---|---|---|---|---|---|---|
| none | - | - | - | - | - | - | - | - |
| P | 294 | 6 | 66 | 36 | 5 | - | red | - |
| P1 | 228 | 6 | 46 | 28 | 2 | - | red | - |
| C0 | 290 | 6 | 70 | 36 | 3 | - | red | - |
| G0 | 206 | 9 | 36 | 16 | - | - | red | - |
| G1 | 218 | 9 | 36 | 16 | 6 | - | red | - |
| G2 | 202 | 9 | 34 | 16 | 4 | - | red | - |
| D1 | 138 | 6 | 30 | 12 | - | - | red | - |
| W1 | - | - | - | - | 6 | 16 | - | red |
| W2 | - | - | - | - | 3 | 4 | - | red |
| W3 | - | - | - | - | - | 16 | - | red |

P turns the mix and the fringe tests red, and W1 the colour warp test, as the spec requires.

**AC7.** Nothing under `src/` and no existing test changed. `Cargo.toml` is unchanged, so `[dependencies]` is still empty.

**AC8.** In a debug build the file runs in 2.5 s on 14 cores, and in 7.8 s on one test thread. The limit is 15 s.

**Gates.** `just test` with the corpus set: 1,460 passed, 0 failed, 1 ignored. Four cross-checks against Adobe SDK output skipped by name, because their local folders or tool are not set. These also passed: `just lint`, `just lint-ci` (clippy 0.1.101), `just lint-no-allow`, `just fmt-check`, `just doc-check`, `just msrv`, `just validate`, `just cost-audit` and
`just decisions-index --check`. `just lint` and `just lint-ci` failed once, on one iterator call in the new file. I fixed it and ran both again, with the format and MSRV gates and the file's own tests. That change came after the library
faults were run, and it changes no figure.

### Cost self-report

- **Tokens (total):** 4,203,419 (floor)
- **Estimated USD:** 3.02
- **Duration (minutes):** 23
- **Source of the number:** this session's own transcript, one count per message id with its largest output, taken while the session was live. No subagents.
  Priced at the `claude-opus-5-6` rates HANDOFF-214 records: 4 in, 8 for 1-hour cache writes, 0.20 for cache reads, 20 out, per million.

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - W2 shifts the source position along x only. The spec does not give the axis, and x alone reproduces the design's count of 4 figures.
- **Follow-up work identified:** none beyond what the spec already leaves to the demosaic fix (coloured pictures).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only the axis of W2's shift, above.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run `just lint-ci` before starting the full suite. The newer clippy found one line late.
