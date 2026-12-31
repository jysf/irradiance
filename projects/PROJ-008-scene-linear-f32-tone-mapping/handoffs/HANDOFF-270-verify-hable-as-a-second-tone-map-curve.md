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
  id: HANDOFF-270
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-30
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-127

project:
  id: PROJ-008
  stage: STAGE-039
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5          # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 6919093            # REAL combined count — what cost-audit reads
  estimated_usd: 5.51              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 60
  branch: verify/spec-127-hable
  pr: PR_PLACEHOLDER
  completed_at: 2026-12-31         # YYYY-MM-DD
  notes: "A FLOOR measured over transcript 6296caf6-af01-41ea-8335-a201a9df7bed.jsonl (the session id in this session's scratchpad tool-results and tasks paths) before the handback commit: 44 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 88, cache-creation 144,431 (all 1-hour), cache-read 6,746,909, output 27,665, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. APPROVED at 55b89cd with three follow-ups (FU-1 to FU-3), none ship-blocking."   # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-270: Verify SPEC-127, Hable as a second tone-map curve

## Delegation Summary

The SPEC-127 orchestrating session (acting as `architect`) hands `SPEC-127` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle. The build merged in PR
536 (branch `feat/spec-127-hable`, squash commit `55b89cd` on `main`), and its handback is in
HANDOFF-268. The verify is independent and non-negotiable (`DEC-003`). Re-derive every check
from the spec, `DEC-107` and the code on `main`. Do not take the builder's report as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-127-hable-as-a-second-tone-map-curve.md`
  (the rule, the design probe, AC1 to AC13, the rule-clause map, mutants H1 to H10, the moved
  assertions, the provenance row)
- **Decision:** `./decisions/DEC-107-hable-is-the-uncharted-2-operator-normalised-at-the-white-point-in-a-cancellation-free-form-with-no-built-in-bias.md`
  (proposed; the ship accepts it)
- **Build handback:** HANDOFF-268. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-127-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".
- **Source, if you want it:** John Hable, "Filmic Tonemapping Operators", filmicworlds.com,
  5 May 2010. Read the formula and constants only.

### Decisions that apply

`DEC-107`, `DEC-089` (the entry, options, refusals, all shared), `DEC-105` (the encoders,
untouched), `DEC-033`, `DEC-009` (negative control), `DEC-021` (the in-process oracle
red-proof shape).

### Constraints that apply

`oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`, `library-not-application`.

## Expected Deliverables

- A verdict on the SPEC-127 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-127`.
- A verify PR against `main` from branch `verify/spec-127-hable`. It holds only this handoff,
  the spec's verify cost fields and the timeline. Leave the build's code and tests unchanged.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The algebra and the constants.** Derive for yourself that the post's
   `((t(At+CB)+DE)/(t(At+B)+DF)) − E/F`, with A 0.15, B 0.50, C 0.10, D 0.20, E 0.02, F 0.30,
   equals `t(42t+5)/(t(45t+150)+18)` exactly (not up to a scale), and that it is strictly
   increasing for `t ≥ 0`. Check `src/tone.rs` writes `h` and the rule in exactly `DEC-107`'s
   order, in `f64`, with `h(w)` computed once and the same `f64` as per sample.
2. **The probe's claims, independently.** In a scratch release crate outside the worktree, run
   the rule over every non-negative finite `f32` (2,139,095,040 inputs; about 30 s at nine
   option sets on 16 threads) against your own independent form. Confirm: 0 decreasing steps,
   0 outputs outside `[0, 1]`, at most 1 ulp from your form, and 0 differences when every
   `a·b + c` is contracted to `mul_add`, at least at (1, 11.2), (1, 4), (1, 2⁻²⁴), (1, 2²⁴) and
   (2²⁴, 11.2). Confirm the AC1 and AC3 anchor bits. Confirm the literal form's claimed
   failure below about 6.0e-10 (the build did not re-measure it).
3. **The oracle and its red-proof.** Is `tests/tone_map_oracle.rs`'s Hable form written from
   the post's symbols and not copied from `src/tone.rs`? Run the red-proof and confirm AC4's
   eleven exact counts. Apply H1, H2, H4, H5, H6, H8 and H9 to a **scratch copy** of the
   library (never the worktree) and confirm the shipped tests go red there, not only
   in-process.
4. **The source scan (`SPEC-101/FU-3`).** Read the new `banned_calls_in` and `has_path_call`.
   In a scratch copy, plant `f64::mul_add(`, `f64::powf(` and `.map(f64::sqrt)` in the
   shipped part of `src/tone.rs` and confirm `no_transcendental_on_the_encode_path` goes red
   for each. Look for a form it still misses that a plausible edit could use, and for a false
   positive on code `src/tone.rs` could reasonably contain.
5. **The hashes and FU-2's closure** (AC10). Confirm the three constants were recorded once on
   arm64, that the x86_64 CI leg passed on `55b89cd` (`gh run list --branch main`), and that
   `TONE_MAP_COMMITTED`, `SRGB_F32_ENCODE_COMMITTED` and every other existing constant are
   unchanged. Run the red-proofs. Is FU-2's `assert_eq!` (the `l / w / w` reorder reproduces
   the non-dyadic hash) a sound closure, or does it hide something?
6. **Nothing else moves** (AC12) and the contract (AC13). Reinhard's arm, `Default`, the
   encoders, the tables, `TONE_MAP_VERSION` and `[dependencies]` are unchanged. Read the
   `Hable` rustdoc and `tone_map_f32_into`'s rustdoc themselves, not only the tests: does
   either state a number it did not measure, or a GPU tolerance? Check the provenance row's
   class and wording (class 2, published description) and the CHANGELOG entry.
7. **The build's noted deviations.** `hable_default_white_point_is_11_2` was green against the
   stub (the design's stub already had the variant): does anything else in the suite really
   pin the 11.2 default? The rustdoc gives the `1e-30` example but not the 6.0e-10
   threshold. The build branch also merged `main` (a `CHANGELOG.md` conflict with SPEC-129):
   check the CHANGELOG reads correctly.

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging or publishing.
- `SPEC-129` (lens correction warp) and its files, and the open PRs 535 and 537.
- Tunable Hable constants: jysf has asked for that to be framed as a new spec at SPEC-127's
  ship. It is not a finding against this build.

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

- **Branch / PR:** `verify/spec-127-hable`, PR_PLACEHOLDER
- **Completed at:** 2026-12-31
- **All acceptance criteria met?** yes. AC1 to AC13 hold on `55b89cd`, each re-derived or
  re-measured below. Three follow-ups, none ship-blocking.
- **For `verify`:** ✅ **APPROVED at `55b89cd`** (the build's squash merge of PR 536; the
  verify branch adds only this handoff, the prompt and the timeline).

#### Gates (all run by this session, on `f6761eb` = `55b89cd` plus docs)

| Gate | Result |
|---|---|
| `just test` (no extra flag, tier-B corpus present) | green: 1,361 passed, 0 failed, 1 ignored, 84 result lines |
| `just lint-ci`, `just lint-no-allow`, `just fmt-check` | green |
| `just doc-check`; stable `cargo doc --all-features --no-deps` with `-D warnings` | green |
| `just wasm-check`, `just msrv`, `just validate`, `just cost-audit` | green |
| `just decisions-audit --changed 136f9d3` | advisory only: DEC-107 governs the touched tone files (consistent, below); DEC-106 lists SPEC-129's files, out of scope |
| CI on `55b89cd` (`main`, run 52924033165) | success, including `determinism (ubuntu-latest, x86_64)`; PR 536's own run also green on both determinism legs |

#### Attack 1: the algebra and the constants

Derived by hand. With A 0.15, B 0.50, C 0.10, D 0.20, E 0.02, F 0.30: numerator
`t(At + CB) + DE = 0.15t² + 0.05t + 0.004`, denominator `0.15t² + 0.5t + 0.06`. Over the
common denominator `F·den`: `F·num − E·den = 0.042t² + 0.005t` (the `0.0012` terms, DE·F
and E·DF, cancel exactly) and `F·den = 0.045t² + 0.15t + 0.018`. Times 1000:
`t(42t + 5) / (t(45t + 150) + 18)`, the same function, not a rescaling. The derivative's
numerator is `(84t + 5)(45t² + 150t + 18) − (42t² + 5t)(90t + 150) = 6075t² + 1512t + 90 > 0`,
so `h` is strictly increasing for `t ≥ 0`. `src/tone.rs` writes `hable_h` and `hable` in
exactly DEC-107 §3's order, in `f64`, and computes `hw = hable_h(w)` once before the loop,
passed into every sample: the same `f64`. Reinhard's arm is byte-for-byte unchanged.

#### Attack 2: the probe's claims, independently

A scratch release crate outside the worktree, linking the library by path, ran
`tone_map_f32_into` over all 2,139,095,040 non-negative finite `f32` at all nine probe option
sets, against my own arrangement of the post's A–F
(`t(A(F−E)t + B(CF−E)) / (F(At² + Bt + DF))`, not the spec's oracle and not the integers):

| Measured | Result |
|---|---|
| Decreasing steps (chunk seams included) | 0 at all nine sets |
| Outputs outside `[0, 1]` or `-0.0` | 0 at all nine sets |
| More than 1 ulp from my form | 0 at all nine sets (max 1 ulp; 0 at w = 2⁻²⁴) |
| Every `a·b + c` in `h` contracted to `mul_add` | 0 outputs differ, all nine sets |
| AC1 anchors (12 values) and AC3 (3 values) | all bits as pre-registered, from the library and my form |
| The literal form at (1, 11.2) | 787,882,244 inputs more than 1 ulp off, exactly as claimed; largest failing input 6.077954e-10; `1e-30 → 0`. But **not every input below 6.0e-10 fails**: 19,849,071 of them are within 1 ulp (FU-1) |

#### Attack 3: the oracle and its red-proof

`tests/tone_map_oracle.rs`'s `hs` is written from the post's symbols with the decimal A–F and
restates `W = 11.2` itself; it is the spec's prescribed form, not a copy of `hable_h`. Run
with `--nocapture`: green at all nine sets (at least 13,183 outputs inside `(0, 1)`), and all
eleven AC4 counts exact (16,696 / 16,696 / 16,696 / 16,515 / 0 / 15,950 / 16,696 / 16,696 /
329 / 12,028 / 5), with the 1- and 2-ulp rows 0 and 1.

**Library mutants, each on a scratch copy of the crate** (never the worktree; copy deleted
after), running `tests/tone_map.rs`, `tests/tone_map_oracle.rs`, the lib's tone tests and the
tone/Hable tests of `tests/determinism.rs`. Unmutated baseline: green, 46 tests. Every one
of H1 to H10 went **red** (H3, H7 and H10 run as well as the seven the contract named):

| Mutant | Red tests (count) | Among them |
|---|---|---|
| H1 GDC constants | 10 | oracle, anchors, the Hable hash test, `hable_h_is_the_posts_operator` |
| H2 bias 2.0 | 10 | oracle, anchors, AC5, hash, the no-panic sweep (outputs above 1) |
| H3 no normalisation | 8 | oracle, anchors, hash |
| H4 `h(11.2)` normaliser | 8 | oracle, the Hable hash test, the no-panic sweep (w = 2²⁴) |
| H5 no saturation | 7 | oracle, anchors, the no-panic sweep |
| H6 Reinhard in the arm | 8 | oracle, anchors, hash |
| H7 exposure ignored | 5 | oracle, AC5, hash |
| H8 rule in `f32` | 10 | oracle, anchors, the Hable hash test, the no-panic sweep |
| H9 literal form | 6 | oracle, hash, AC3, the range-and-order sweep |
| H10 negatives through | 6 | oracle, AC6, hash, the no-panic sweep |

#### Attack 4: the source scan (`SPEC-101/FU-3`)

`banned_calls_in` and `has_path_call` read correctly: `.name(` or `::name` not followed by
an ASCII identifier character. Planted in the shipped part of a scratch `src/tone.rs`:
`f64::mul_add(a, a, a)`, `f64::powf(a, 2.0)`, `.map(f64::sqrt)` and an aliased
`use core::primitive::f64 as flt; flt::sqrt(a)` each turned
`no_transcendental_on_the_encode_path` **red**. A plausible miss: stable transcendentals
not in the 22-name list. `a.sin_cos().0` and `a.asin()` stayed green (FU-2; the list is
SPEC-101's, carried by AC11). No false positive found on plausible tone code: `consts::LN_2`,
`*_table` paths and `.tangent(` are clean by the unit test, and a false hit would need a
module or function named exactly like a banned name.

#### Attack 5: the hashes and FU-2's closure

The three constants were written once, in build commit `8b8839a`, replacing the stub's
zeros; no later commit touched them. `TONE_MAP_COMMITTED`, `SRGB_F32_ENCODE_COMMITTED` and
every other constant are unchanged: the build's diff to `tests/determinism.rs` is one import
plus an appended section. The x86_64 leg passed on `55b89cd`. Red-proofs observed green
(the `f32` mutants differ on 991 and 1,569 Hable samples and on 1,286 Reinhard samples). The
FU-2 `assert_eq!` is a sound closure: it pins what the probe found without claiming a
catch, and the library-level mutant agrees with it. Reordering Reinhard to `l / w / w` in
a scratch copy kept the whole suite **green**, as the probe predicts. It hides nothing: the
committed non-dyadic hash still pins the output, and any arithmetic that changes an output
moves it.

#### Attack 6: nothing else moves, and the contract

The build's diff (`8327ded..55b89cd`) touches only `src/tone.rs`, the three tone test files,
`docs/determinism.md`, `docs/provenance-ledger.md`, `CHANGELOG.md` and the SPEC-127 docs.
Reinhard's arm, `Default` (`ExtendedReinhard`), the encoders, `tone_table.rs`,
`TONE_MAP_VERSION` (`"1"`) and `Cargo.toml` are unchanged. The `Hable` rustdoc cites the
post, lists A–F and W, gives both forms and why, excludes the ×16, bias and `pow`, and states
no GPU number. Its only figure, `1e-30 → about 3.8e-31`, I re-derived
(`(5/18)·1e-30 / h(11.2) = 3.83e-31`). `tone_map_f32_into`'s rustdoc gives the rule
exactly. Its sentence "Below `w` the ratio stays below 1.0" is true of the real ratio, but
the `f32` output rounds to 1.0 just below `w`, as the AC1 anchor `11.2f32 → 1.0` shows
(FU-3). Provenance row: class 2, published description, and an honest description. The
CHANGELOG reads correctly after the SPEC-129 merge: both entries under Added, the scan and
hash note under Changed.

#### Attack 7: the build's noted deviations

The 11.2 default is pinned beyond `hable_default_white_point_is_11_2`:
`hable_none_uses_white_point_11_2` compares `None` with `Some(11.2)` on the sweep and with
`Some(4.0)` at `x = 1.0`. The oracle's green run uses `None` against a restated 11.2, and
`HABLE_COMMITTED[0]` hashes `None`. The rustdoc's omission of the 6.0e-10 threshold was the
right call (FU-1). The CHANGELOG merge is fine.

#### AGENTS.md section 15, checks 9 to 12

9. The oracle went red: observed in-process (eleven counts) and on scratch library copies
   (ten mutants). 10. No parser is touched, so no fuzz target. The AC8 sweep runs under both
   curves, 46,080 cases. 11. Provenance row present, class 2, the source a published
   description, only the formula and constants taken. 12. No new dependency.

### Findings

- **FU-1, DEC-107 overstates the literal form's failure region.** DEC-107 Option A and the
  spec's probe table say the literal form is more than 1 ulp off on "every input below
  about 6.0e-10". At (1, 11.2) the total (787,882,244) and the largest failing input
  (6.077954e-10) reproduce, but 19,849,071 inputs below 6.0e-10 are within 1 ulp. Fix the
  wording before DEC-107 is accepted at ship, for example "every failing input is below
  about 6.1e-10". No shipped rustdoc carries the claim.
- **FU-2, the banned-name list misses some stable transcendentals.** `sin_cos`, `asin`,
  `acos`, `asinh`, `acosh` and `atanh` are not among AC11's 22 names. Planted `a.sin_cos()`
  and `a.asin()` pass the scan. The list predates this spec, and the hashes would still
  catch a changed output. Widen the list in a later tone spec.
- **FU-3, "below `w`" is not "below 1.0" after the cast.** `tone_map_f32_into`'s Hable
  paragraph says "Below `w` the ratio stays below 1.0". The `f32` output can be exactly 1.0
  for an input below `w` (the AC1 anchor `11.2f32`). Reinhard's older sentence ("below `w` it
  stays below 1.0") has the same gap. A one-line doc touch: say the output reaches 1.0 at or
  just below `w`.

### Cost self-report

- **Tokens (total):** 6,919,093 (a floor, taken before the handback commit)
- **Estimated USD:** 5.51
- **Duration (minutes):** about 60
- **Source of the number:** the session transcript `6296caf6-….jsonl`, deduplicated by
  `message.id` per `docs/cost-tracking.md` (basis: transcript)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none in the build. The verify ran library mutants on a scratch crate copy as the
    contract asks, and also ran H3, H7 and H10 and a FU-2 reorder.
- **Follow-up work identified:**
  - FU-1 (a DEC-107 wording fix at ship), FU-2 (widen the banned-name list), FU-3 (a doc
    line in `tone_map_f32_into`).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. `verify/spec-127-hable` was already checked out in the orchestrator's
   worktree, so I worked on a local branch tracking it and pushed to it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start the scratch mutants after `just test` finishes. Running both at once made each
   mutant rebuild slow.
