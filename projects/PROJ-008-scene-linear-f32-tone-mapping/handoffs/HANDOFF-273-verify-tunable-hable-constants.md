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
  id: HANDOFF-273
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-31
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-130

project:
  id: PROJ-008
  stage: STAGE-047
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
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 8747275            # REAL combined count — what cost-audit reads
  estimated_usd: 7.62              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 45
  branch: verify/spec-130-tunable-hable
  pr: https://github.com/jysf/irradiance/pull/549
  completed_at: 2026-12-31         # YYYY-MM-DD
  notes: "A FLOOR measured over transcript 84edd793-8f8e-4923-9bcd-eb5b4550ee07.jsonl (the session id in this session's tasks path) before the handback commit: 51 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 102, cache-creation 180,213 (all 1-hour), cache-read 8,504,464, output 62,496, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commits, sync, push and PR come after. Verdict APPROVED at 80926d4, four follow-ups (FU-1 to FU-4), no ship-blocker."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-31
---

# HANDOFF-273: Verify SPEC-130, tunable Hable constants

## Delegation Summary

The SPEC-130 orchestrating session (acting as `architect`) hands `SPEC-130` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle. The build merged in PR
548 (branch `feat/spec-130-tunable-hable`, squash commit `80926d4` on `main`), and its handback
is in HANDOFF-272. The verify is independent and non-negotiable (`DEC-003`). Re-derive every
check from the spec, `DEC-108` and the code on `main`. Do not take the builder's report, or
the design probe's numbers, as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-130-tunable-hable-constants.md`
  (the rule, the design probe, AC1 to AC12, the oracle and mutants T1 to T8, the rule-clause
  map, the distinguishing fixtures, the moved assertions, the provenance draft)
- **Decision:** `./decisions/DEC-108-hable-constants-are-a-checked-option-in-a-general-form-with-an-exact-f-times-c.md`
  (proposed; the ship accepts it). `DEC-107` is the rule at the default constants.
- **Build handback:** HANDOFF-272. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-130-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".

### Decisions that apply

`DEC-108`, `DEC-107`, `DEC-089` (the entry, options and refusal order, extended by one step),
`DEC-058`, `DEC-051` (the new variant's kind and the table's count), `DEC-033`, `DEC-009`
(negative control), `DEC-021` (the in-process oracle red-proof shape).

### Constraints that apply

`oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`, `library-not-application`.

## Expected Deliverables

- A verdict on the SPEC-130 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-130`.
- A verify PR against `main` from branch `verify/spec-130-tunable-hable`. It holds only this
  handoff, the verify prompt, the spec's verify cost fields and the timeline. Leave the build's
  code and tests unchanged.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The algebra and the acceptance rule.** Derive for yourself that
   `g(t) = t(p·t + q) / (t(A·t + B) + DF)`, with `p = (F − E)A` and `q = (FC − E)B`, is `F`
   times the post's `((t(At+CB)+DE)/(t(At+B)+DF)) − E/F`, so the ratio `g(l)/g(w)` is the
   normalised curve. Derive the derivative's sign condition and check `DEC-108` §2's claim:
   under its ranges the curve is strictly increasing on every `t ≥ 0`, and both `C ≤ 1` and
   `E < F·C` are needed for that. Check the magnitude bound in the spec's probe section (no
   intermediate subnormal, zero or infinite for any accepted set, exposure, white point and
   input). Check that `src/tone.rs` writes the checks, `two_product` and `g` in exactly the
   spec's order, in `f64`.
2. **The probe's claims, independently.** In a scratch release crate outside the worktree,
   evaluate the curve more precisely than `f64` by a method of your own choosing (not a copy of
   the test's oracle), and run the library's rule over every non-negative finite `f32`
   (2,139,095,040 inputs) at several accepted constant sets of your own choosing, including
   range corners and a set with E just below `F·C`, at several exposure and white-point pairs.
   Confirm: 0 decreasing steps, 0 outputs outside `[0, 1]` or equal to `-0.0`, at most 1 ulp
   from your reference. Then check the probe's other claims: that a rounded `F·C` is badly off
   at E 2⁻⁴⁰ below `F·C`; that the general form at the default constants differs from the
   integer form on 1,247 inputs at (1, 11.2); and that `mul_add` contraction of `g` moves
   outputs at the GDC set. Try to find an accepted constant set that breaks any guarantee.
3. **The oracle and its red-proof.** Is `tests/tone_map_oracle.rs`'s double-double oracle
   written from the operator's symbols, not from `src/tone.rs`, and is it as precise as
   claimed? Run the red-proof and confirm AC4's exact counts. Apply T1, T2, T3, T5, T6 and T8
   (at least two of the six skipped fields) to a **scratch copy** of the library (never the
   worktree) and confirm the shipped tests go red there, not only in-process.
4. **The refusals.** Every range end inclusive or exclusive as the rule says; NaN, ±inf,
   `-0.0`; the joint test with the `f64` product; the order (own ranges A to F, then joint;
   after exposure and white point, before length and NaN); `dst` untouched on every refusal;
   no check under Reinhard. Look for a refused set that the rule accepts, or the reverse.
5. **The switch.** The default constants take `DEC-107`'s integer form and the code of that arm
   is unchanged from `main` before the build (`aaa4291`). Confirm AC1's two pinned inputs
   really separate the two forms. A set one `f64` ulp from the defaults takes the general form.
6. **The hashes.** Confirm `HABLE_TUNED_COMMITTED` was recorded once on arm64, that the x86_64
   CI leg passed on `80926d4` (`gh run list --branch main`), and that `HABLE_COMMITTED`,
   `TONE_MAP_COMMITTED`, `TONE_MAP_NON_DYADIC_COMMITTED`, `SRGB_F32_ENCODE_COMMITTED` and every
   other existing constant are unchanged. Run the red-proofs. The build dropped two of AC10's
   conditional rows (FMA, and the general form at the defaults, each changing 0 hash samples)
   and pinned each zero with an equality assert: is that sound, and does anything else pin
   those two clauses?
7. **Nothing else moves, and the contract.** Reinhard's arm, `ToneMapCurve`, the encoders, the
   tables, `TONE_MAP_VERSION` and `[dependencies]` are unchanged; `just semver-check-offline
   0.3.2 patch` passes. Read the `HableConstants`, `ToneMapOptions::hable` and
   `tone_map_f32_into` rustdoc themselves, not only the tests: does any state a number it did
   not measure, or a GPU tolerance? Check the `Error` variant's text and kind, the
   `tests/error_kind.rs` counts and the `DEC-051` sentence, the provenance addition (class 2,
   the Dekker citation) and the CHANGELOG entry.
8. **The build's noted deviations** (in HANDOFF-272, read last): AC4's "moved 2 ulps" row, the
   rustdoc test that skips attribute lines, and the two dropped rows. Are they findings?

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging or publishing; release prep.
- `SPEC-102` (PROJ-007) and `src/dng/`, and the open PRs 544 and 546.

## Handback` section below.** An unfilled handback is an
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

- **Branch / PR:** `verify/spec-130-tunable-hable`, https://github.com/jysf/irradiance/pull/549
- **Completed at:** 2026-12-31
- **All acceptance criteria met?** yes. AC1 to AC12 hold at `80926d4`, re-derived from the
  spec, `DEC-108` and the code, and by an independent probe over every non-negative finite
  `f32`. Four follow-ups, none ship-blocking.
- **For `verify`:** ✅ **APPROVED (at `80926d4`)**, the build's squash merge on `main`. The
  verify branch adds only this handoff, the verify prompt, the timeline and the spec's verify
  cost entry.

#### Gates, run by this session at `d780f40` (code identical to `80926d4`), all exit 0

`just test` with no extra flag (1,411 passed, 0 failed, 1 ignored, 86 binaries);
`just lint-ci`; `just lint-no-allow`; `just fmt-check`; `just doc-check`; stable
`cargo doc --no-deps --all-features` with `RUSTDOCFLAGS=-D warnings` (`rustup run stable`);
`just wasm-check`; `just msrv`; `just validate`; `just cost-audit`;
`just semver-check-offline 0.3.2 patch` (229 pass, 31 skip, on both feature sets);
`just decisions-audit --changed aaa4291` (advisory list only). CI on `80926d4`
(run 53058313584) is green, including `determinism (ubuntu-latest, x86_64)` and
`determinism (macos-latest, arm64)`.

#### The attacks

1. **Algebra and acceptance rule.** Derived by hand: over a common denominator the post's
   operator is `t(p·t + q) / (F·G(t))` with `p = (F − E)A`, `q = (FC − E)B`,
   `G(t) = t(At + B) + DF`, so `g = N/G` is `F·h` and `g(l)/g(w)` is the normalised curve.
   The derivative's numerator is `(pB − qA)t² + 2pDF·t + qDF` with `pB − qA = ABF(1 − C)`.
   Under the ranges every coefficient is non-negative and `qDF > 0`, so the curve is strictly
   increasing on `t ≥ 0`. `C ≤ 1` is necessary (the leading coefficient is negative for
   `C > 1`). `E < F·C` is not strictly necessary for monotonicity (FU-4). Magnitude bound
   checked: the joint test against the rounded `fch`, with round-to-nearest, gives exact
   `F·C − E ≥ ½·ulp_below(fch) ≥ 2⁻¹⁰²` (because `F·C ≥ 2⁻⁴⁸`), so `q ≥ 2⁻¹²⁶`, `l ≥ 2⁻¹⁷³`,
   every numerator and denominator is below `2⁹⁷`, and none is subnormal, zero or infinite.
   `E < fch ≤ F` (since `C ≤ 1`) keeps `p > 0`. `src/tone.rs` writes the checks (A to F,
   then `k.e >= k.f * k.c`), `split`, `two_product`, `p`, `q`, `df` and `g` in exactly the
   spec's order, in `f64`, with no `mul_add`.
2. **The probe, independently.** A scratch release crate outside the worktree called the
   library on all 2,139,095,040 non-negative finite `f32`. My reference is an FMA-based
   double-double of `N(l)·G(w)` and `G(l)·N(w)`, built from the raw constants, with the
   correctly rounded `f32` decided by the sign of `A − mid·B` at `f32` midpoints, with no
   division and a tie flag at `2⁻⁹⁵` relative. It agrees with exact rational arithmetic
   (Python `Fraction`) at 62,013 sampled points and at all 14,631 points where it disagrees
   with the test's oracle.
   - Named sets of my own: GDC; E one `f64` below `fl(F·C)` (0.029999999999999995);
     `F = C = 2⁻²⁴` with E one `f64` below `2⁻⁴⁸` (the smallest `q`); the corner A 2⁻²⁴,
     B 2²⁴, C 1, D 2⁻²⁴, E 0, F 2²⁴; C 1 with E one `f64` below F; an odd set (3.7, 0.011,
     0.77, 123.4, 5.0, 9.1); A one ulp above the default; K6; two flat-topped sets (A 2²⁴,
     C 1, D = F = 2⁻²⁴). The first eight ran at (1, 11.2), (1.3, 4), (2⁻²⁴, 2²⁴),
     (2²⁴, 2⁻²⁴), (1, 2⁻²⁴) and (1, 4); the flat sets at (1, 11.2), (2⁻²⁴, 2²⁴) and
     (2²⁴, 2⁻²⁴). There were also 40 random log-uniform sets (30% with C 1, a third
     with E within a few `f64` of `F·C`), each at three option pairs.
   - Over every one of more than 200 full-range library runs: **0 inputs more than 1 ulp** from the correctly
     rounded exact curve, 0 decreasing steps, 0 outputs outside `[0, 1]`, 0 `-0.0` and 0 near
     ties. At least 629,145,600 outputs were strictly inside `(0, 1)` per run.
   - The probe's other claims reproduce exactly. The rounded `F·C` at K6 is more than 1 ulp
     off on 521,927,978 / 526,160,009 / 526,509,361 inputs at (1, 11.2) / (1, 4) / (1.3, 4),
     by up to 1,024 ulps, inside the stated 518.6M to 792.5M; at GDC it changes nothing. The
     general form at the defaults against the integer form differs on 1,247 at (1, 11.2),
     147,925 at (1, 4), 87,036 at (1.3, 4) and 0 at (1, 2⁻²⁴). `mul_add` contraction of `g`
     moves 1,823 at GDC (1, 11.2), 0 at (1, 4) and (1.3, 4), and 1 / 2 / 0 at K6.
   - No accepted set broke a guarantee.
3. **The oracle and its red-proof.** `tests/tone_map_oracle.rs`'s double-double is written
   from the operator's symbols, not from `src/tone.rs`, and AC4's counts are reproduced
   exactly (T1 16,696; T2 7,961 at K6 and 0 at K1; T3 16,696; T4 11,868; T5 2,684; T6
   16,696; T7 16,696; T8 16,696 for each field; moved 1 ulp 0, moved 2 ulps 16,696). Its
   double-double is precise, but it rounds by `hi as f32` (FU-1). Mutants on a scratch copy
   of the crate (rsync without `.git`, deleted after), each red on the shipped tests:
   - T1 (integer form always), T2, T3, T5 and T6: red on the tuned anchors, the oracle, the
     red-proof and both tuned hashes. T5 is also red on the range and monotonic test, and T6
     on the no-panic sweep.
   - T8 skipping A, B, C, D, E and F (all six): each red on `hable_tuned_anchors_are_exact`
     and the oracle. T8E is also red on the hashes, since K6 differs from the defaults only
     in E.
   - Seven extra mutants were also red: FMA in `g` (the source scan); a non-strict joint
     test, C's range widened to `2²⁴`, and negative E allowed (`hable_constants_are_range_checked`);
     the check moved after the length check (`hable_constant_refusals_come_in_rule_order`);
     the check run under Reinhard too (`reinhard_ignores_the_hable_constants`); and
     `two_product` without `al·bl` (`two_product_is_exact`, the oracle and the hashes).
     Dropping the switch entirely is red only on `hable_default_constants_take_the_integer_form`,
     as AC10 intends.
4. **The refusals.** 88 calls of my own, each with a pre-filled `dst`. A, B, D and F at
   `next_down(2⁻²⁴)`, `next_up(2²⁴)`, ±0, −1, NaN, ±inf, `-2⁻²⁴`, `f64::MAX` and the
   smallest subnormal are each refused naming the right letter, value bit-identical. The
   ends `2⁻²⁴` and `2²⁴` are accepted, with F at `2⁻²⁴` accepted only with E 0 (the default
   E gives `'E'`). For C: `next_up(1.0)`, 2.0, ±0, NaN and ±inf are refused; 1.0 is
   accepted; `2⁻²⁴` is accepted with E 0 and refused by the joint test at the default E.
   For E: `-f64::from_bits(1)`, −1, NaN, ±inf and `next_up(2²⁴)` are refused; 0 and `-0.0`
   are accepted, and `-0.0` gives bit-identical output to 0 at the defaults and at a tuned
   set. The joint test: 0.03 is refused with value 0.03, 0.029999999999999995 is accepted,
   and `E = F·C = 2²⁴` (F 2²⁴, C 1) is refused as `'E'`. Order: A and F bad names `'A'`; B
   and E bad names `'B'`; E 1.0 with F NaN names `'F'`; the white point and the exposure come
   first; a bad A comes before a short `dst` and before a NaN input. Reinhard with an all-NaN
   set is `Ok` and bit-identical at three option sets. `dst` was untouched on every refusal.
   The strict `f64` test never accepts a set with `E ≥` the exact `F·C`: an accepted E lies
   below `fch`, and no `f64` lies between the exact product and its nearest `f64`. It
   refuses a few sets with `fch ≤ E <` the exact `F·C`, as the rule says.
5. **The switch.** The `Hable` default arm's body is byte-identical to `aaa4291`; only the
   guard `if options.hable == HableConstants::default()` is added, and every other removed
   line in `src/tone.rs` is documentation. AC1's two inputs give `0x0036_daa0` and
   `0x0044_c2a0` at the defaults, and the general form gives `…daa1` and `…c2a1` there (my
   probe's general-at-defaults run). With A, B, C or F one `f64` ulp above the default, the
   first input gives the general-form `0x0036_daa1`. With D or E one ulp up it gives
   `…daa0` at that input, but T8D and T8E show both fields enter the switch. With A one ulp
   up, the output differs from the default output on 1,245 / 192,028 / 54,166 inputs at
   (1, 11.2) / (1, 4) / (1.3, 4), each by 1 ulp.
6. **The hashes.** `HABLE_TUNED_COMMITTED` went from a `[0, 0]` placeholder in `5c786d3` to
   its value once, in `7f8021b`. The diff of `tests/determinism.rs` removes no line but one
   import, so `HABLE_COMMITTED`, `TONE_MAP_COMMITTED`, `TONE_MAP_NON_DYADIC_COMMITTED`,
   `SRGB_F32_ENCODE_COMMITTED` and every other constant are unchanged. The x86_64 leg passed
   on `80926d4`. The red-proofs pass; the `f32` mutant differs on 1,501 and 1,278 tuned
   samples. The two dropped AC10 rows are sound: the FMA mutant is caught by the source
   scan, and dropping the switch is caught by AC1's pinned-input test. The added equality
   asserts are a useful tripwire, not a red-proof.
7. **Nothing else moves.** `Cargo.toml`, `src/tone_table.rs`, the Reinhard arm,
   `ToneMapCurve`, the encoders and `TONE_MAP_VERSION` (`"1"`) are untouched; semver passes.
   `InvalidHableConstant` is `CallerError`, and its `Display` names the letter, the value
   and the ranges. The counts are 93 and 26, DEC-051 gains its one sentence, and the
   provenance row (class 2, Dekker 1971) and the CHANGELOG entry are present. No numeric GPU
   tolerance is stated. Two rustdoc sentences are inexact (FU-2, FU-3).
8. **The build's deviations.** None is a finding. AC4's "one true output moved 2 ulps"
   count (16,696) is what moving every inside output by 2 ulps gives, and the test asserts
   both readings. The rustdoc test skips only lines starting `#[`, which is sound. The two
   dropped rows are as in 6.

#### Findings

No ship-blocker.

- **FU-1 (test oracle rounding).** `tests/tone_map_oracle.rs` rounds the double-double by
  `hi as f32`, so when `hi` is exactly an `f32` midpoint and `lo ≠ 0` the tie goes to even,
  the wrong way. Near zero the curve is linear, so the same mantissas repeat in every tiny
  binade and the error is structural, not rare. Over every input it is 1 ulp wrong on
  1,528 inputs at GDC (1, 11.2), 274,731 at C1 with E one ulp below F at (1, 4), and 19,527
  at the smallest-`q` set at (2⁻²⁴, 2²⁴); it is 0 at K6 (1, 11.2). Each case was confirmed
  in exact rationals. It is never more than 1 ulp, the spec states the `hi as f32` choice,
  and the library itself is within 1 ulp of the correctly rounded value everywhere. The
  effect is that the test's tolerance is up to 2 ulps from the exact curve at those points.
  A later test-only change could break a midpoint `hi` by the sign of `lo`; the pre-registered
  counts would need re-measuring.
- **FU-2 (rustdoc, `tone_map_f32_into`).** "Below `w` the `f64` ratio stays below 1.0,
  since `h` is strictly increasing", and "reaches it at or just below `w`", now follow the
  general form's paragraph but hold only at the defaults. At the accepted flat-topped set
  (A 2²⁴, B 2⁻²⁴, C 1, D 2⁻²⁴, E 0, F 2⁻²⁴) the `f64` ratio is exactly 1.0 below `w` on
  106,478,227 inputs at (1, 11.2) and 279,283,551 at (2⁻²⁴, 2²⁴). It is also 1.0 on 258,111
  at the corner set and 103,886 at C1 with E one ulp below F, both at (2⁻²⁴, 2²⁴), and
  226,373,185 outputs are 1.0 below `w` at the flat set (1, 11.2). The ratio never exceeded
  1.0 in any run, and those 1.0s are the correctly rounded exact curve, so no output is
  wrong: the wording is.
- **FU-3 (rustdoc, `HableConstants`).** "may differ from the default output by 1 ulp on a few
  inputs": with A one ulp from the default it is 1,245 / 192,028 / 54,166 inputs at
  (1, 11.2) / (1, 4) / (1.3, 4), by 1 ulp each. "A few" understates it; "on some inputs"
  would be exact.
- **FU-4 (`DEC-108` §2 wording).** "Both conditions are needed for that … with `E ≥ FC` it
  starts flat or negative": at `E = F·C` exactly, `q = 0` and the derivative's numerator is
  `pB·t² + 2pDF·t > 0` for `t > 0`, so the curve is still strictly increasing. `E < F·C` is
  what gives a positive slope at 0 and the `q > 0` magnitude bound. The strict rule is right
  and conservative; the sentence overstates necessity. The ship could reword it when it
  accepts `DEC-108`.

### Cost self-report

- **Tokens (total):** 8,747,275 (a floor, before the handback commit)
- **Estimated USD:** 7.62
- **Duration (minutes):** about 45
- **Source of the number:** this session's own transcript
  (`84edd793-8f8e-4923-9bcd-eb5b4550ee07.jsonl`), deduplicated by `message.id` with the
  largest `output_tokens` per message, per `docs/cost-tracking.md` "Measuring a cycle"
  (basis: transcript)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none. The verify prompt names `verify/spec-130-tunable-hable`, which was checked out in
    the orchestrator's worktree, so this session worked on its own worktree branch at the
    same commit (`d780f40`) and pushed to that branch name.
- **Follow-up work identified:**
  - FU-1 to FU-4 above: one test-only rounding fix, and three wording fixes the ship can
    make or carry.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the rule. The probe section's "differs only at near-ties" for `hi as f32`
   reads as rare, and that sent me checking 14,631 points in exact arithmetic to learn the
   near-ties are structural.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. One note for later verifies: a branch the prompt says to check out may already be
   checked out in the orchestrator's worktree.

3. **If you did this task again, what would you do differently?**
   — Build the exact-rational spot check first, before trusting either double-double.
   Check mutation scripts on one mutant before the batch: a case bug silently made T8 a
   no-op on the first pass.
