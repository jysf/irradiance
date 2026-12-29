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
  id: HANDOFF-264
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-28
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-101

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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 7518233               # REAL combined count — what cost-audit reads
  estimated_usd: 5.97              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 10
  branch: verify/spec-101-extended-reinhard-tone-map
  pr: https://github.com/jysf/irradiance/pull/525
  completed_at: 2026-12-28               # YYYY-MM-DD
  notes: "A FLOOR measured over transcript d6d8e1c7-5674-442f-aa12-65d4b011ced0.jsonl (the session id in this session's scratchpad tool-results path) after the PR was opened, before the handback commit: 48 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 98, cache-creation 154,470 (all 1-hour), cache-read 7,333,365, output 30,300, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-28
---

# HANDOFF-264: Verify SPEC-101, extended Reinhard tone map on scene-linear f32

## Delegation Summary

The PROJ-008 orchestrating session (acting as `architect`) hands `SPEC-101` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle of the build merged
in PR 524 (`feat/spec-101-extended-reinhard-tone-map`, merge commit `88a97e2` on `main`;
build handback in HANDOFF-263). The verify is independent and non-negotiable (`DEC-003`).
Re-derive every check from the spec, `DEC-089` and the code on `main`; do not take the
builder's report as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-101-extended-reinhard-tone-map-on-scene-linear-f32.md`
  (rule 1 and rule 2, AC1 to AC12, the rule-clause map, mutants M1 to M13)
- **Decision:** `./decisions/DEC-089-the-scene-linear-tone-map-is-extended-reinhard-per-channel-in-basic-operations-f64-and-refuses-non-finite-input.md`
- **Build handback:** `HANDOFF-263` (read it last, after forming your own view).
- **Verify prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-101-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`; `AGENTS.md` section 15 "During verify".

### Decisions that apply

`DEC-089`, `DEC-009` (negative control), `DEC-021` (the in-process oracle red-proof shape),
`DEC-051` (wildcard-free `kind`), `DEC-058` (non-exhaustive options with a documented
`Default`), `DEC-025`, `DEC-016`, `DEC-079`.

### Constraints that apply

`oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`, `library-not-application`.

## Expected Deliverables

A verdict on the SPEC-101 build with findings labelled `SB-N` (ship-blocking) or `FU-N`
(follow-up), numbered from 1, written into this handoff's `## Handback`; the handback block
filled with a real `tokens_total`; `just handback-sync SPEC-101`; a verify PR against `main`
from branch `verify/spec-101-extended-reinhard-tone-map` holding only this handoff, the spec's
verify cost and verdict fields, and the timeline. No change to the build's code or tests.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Attack, at least:

1. **The oracle.** Run `tests/tone_map_oracle.rs` and watch its red-proof. Then check it
   independently: is the oracle's form really written from Eq. 4 and not copied from
   `src/tone.rs`? Apply each designed fault M1 to M7 to a **scratch copy** of the crate
   (never the worktree) and confirm the oracle or the named test goes red; confirm the
   2-ulp move gives exactly 1 disagreement and the true output gives 0.
2. **The refusal order and dst-untouched rule** (rule 1, AC5): mutants M8 (last bad index),
   M9 (write as you go), M10 (exclusive range ends), an always-validate `None`, and a swap
   of any two checks. Each must go red in `tests/tone_map.rs`.
3. **The no-FMA claim** (rule 3): confirm no `mul_add` or transcendental on the path, that
   the source scan truly reads code (plant a `.mul_add(` in a scratch copy and see the scan
   fail), and that the pinned expression has no `a*b + c` pair a compiler could fuse.
4. **The determinism hashes** (AC8): confirm the constants were recorded once and that the
   x86_64 CI leg passed on `88a97e2` (`gh run list --branch main`); run the red-proof;
   apply the `f32`-arithmetic mutant M11 and the state-carrying mutant M12 to a scratch copy
   and see the hash and the slice test move. Confirm no existing hash constant changed.
5. AC9 (nothing else moves), AC11 (rustdoc states the contract; read it, not only the
   test), AC12, the provenance row's class and the CHANGELOG entry.
6. The builder's three deviations: `tests/support/tone_map_sweep.rs`, the extra oracle
   negatives, and M4/M5 checked at exposure 2, white point 4.

Mutants are crash-safe: copy the crate to a scratch directory, mutate there, run there,
delete it. Never leave a mutant in the worktree; `git status` must be clean of `src/` and
`tests/` changes at the end.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

Fixing anything found (a finding, not a fix); merging, tagging, publishing; touching
PROJ-007 files or PR 507; the encoder and Hable specs.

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

*Filled in by the receiving agent (cold verifier, 2026-12-28).*

### Execution notes

- **Branch / PR:** `verify/spec-101-extended-reinhard-tone-map`, https://github.com/jysf/irradiance/pull/525
- **Completed at:** 2026-12-28
- **All acceptance criteria met?** yes. AC1 to AC12 each re-derived from the spec, `DEC-089` and
  the code on `main`, and each has a test that a mutant turns red (below). Three follow-ups, no
  ship-blocker.
- **For `verify`:** ✅ **APPROVED at `88a97e2`** (the build merge; `src/` and `tests/` are
  identical to PR 524's head `251e0cc`).

#### Gates (run by me, macOS arm64, `--offline` with the main checkout's `Cargo.lock`)

All exit 0: `just test` (81 binaries `test result: ok`, no FAILED; tier-B corpus not set),
`just lint-ci`, `just lint-no-allow`, `just fmt-check`, `just doc-check`, stable 1.101
`RUSTDOCFLAGS="-D warnings" cargo +stable doc --offline --no-deps --lib --all-features`,
`just wasm-check`, `just msrv`, `just validate`, `just cost-audit`,
`just decisions-audit --changed bdb2200` (advisory list only, exit 0).

**CI, x86_64 (AC8):** run 52253534948 on `88a97e2`: `rust / determinism (ubuntu-latest, x86_64)`
success, arm64 leg success (the run's `rust / test` job was still in progress when I looked). The
completed run 52251453489 on PR 524's head `251e0cc` (same `src/` and `tests/`) shows, in the
x86_64 job's log, `tone_map_hash_matches_committed ... ok` and `tone_map_determinism_red_proof ... ok`
in both the debug and the release step. `TONE_MAP_COMMITTED` was added once; the diff
`bdb2200..88a97e2` of `tests/determinism.rs` only adds lines, so no existing hash constant
changed (AC9).

#### Mutants (each on a scratch copy of the crate outside the worktree, then deleted)

The suite was `tests/tone_map.rs`, `tests/tone_map_oracle.rs`, `tests/determinism.rs` filtered to
`tone_map`, and the `tone::` unit tests. The unmutated control was green (28 tests). Cargo stops
at the first failing test binary, so for M1 to M7 and M11 I re-ran the oracle binary alone to see
the oracle itself go red.

| Mutant | Result | Red tests (abridged) |
|---|---|---|
| M1 simple Reinhard | red | oracle (both tests), anchors, identity, exposure, default white, both hash tests |
| M2 `w` not squared | red | oracle, anchors, range/monotonic, sweep, both hash tests |
| M3 no saturation | red | oracle, anchors, identity, range, sweep, hashes |
| M4 exposure ignored | red | oracle, `exposure_scales_before_the_curve`, hashes |
| M5 exposure scales the output | red | oracle, exposure, range, sweep, hashes |
| M6 negatives through the formula | red | oracle, negatives, sweep, hashes |
| M7 `-0.0` kept | red | oracle, negatives, sweep, hashes |
| M8 last bad index (`rposition`) | red | `non_finite_input_names_the_lowest_bad_index` only |
| M9 write as you go | red | `nothing_is_written_on_any_refusal` only |
| M10 exclusive range ends | red | both refusal tests, sweep, negatives, range |
| always-validate `None` | red | 12 tests, including `refusals_come_in_rule_order` |
| swap exposure and white-point checks | red | `refusals_come_in_rule_order` |
| length check moved first | red | `refusals_come_in_rule_order` |
| input scan before the length check | red | `refusals_come_in_rule_order` |
| length error with expected and actual swapped | red | `refusals_come_in_rule_order` |
| M11 `f32` arithmetic in the library | red | both hash tests, identity at `w = 1`, **and the oracle** (115 points over 1 ulp at `(1, 4)`; see FU-1) |
| M12 running maximum as the white point | red | `slices_give_bit_identical_output`, sweep, both hash tests |
| M13 `None` read as 2.0 | red | anchors, exposure, `no_white_point_uses_the_curve_default`, hashes |
| `.mul_add(` planted on the path | red | `no_transcendental_on_the_encode_path` |
| `.powf(` planted on the path | red | `no_transcendental_on_the_encode_path` |
| `.mul_add(` in a trailing comment | green, as it should be | (comments are stripped) |
| `f64::mul_add(l, ..)` call form on the path | **green: survives** | none (FU-3) |
| `l / w / w` in place of `l / (w * w)` | **green: survives** | none (FU-2) |

In-test red-proofs, watched: the oracle's negative control gives 0, a 2-ulp move gives exactly 1 and
a 1-ulp move gives 0; the hash red-proof moves both hashes on the in-test `f32` mutant and on a
one-bit flip.

#### Independent checks

- **The oracle is independent.** Its form `(l*w*w + l*l) / (w*w + w*w*l)` is Eq. 4 multiplied
  through by `w²`, a different operation order from `src/tone.rs`; it reads the default 4.0 from
  its own literal, not from the library. Its `x <= 0` and `l >= w` branches mirror rule 2 by
  design (they are the spec's rule, not a copy of the code's arithmetic).
- **Full-domain probe (mine, release build):** every one of the 2,139,095,040 non-negative finite
  `f32` inputs through the shipped `tone_map_f32_into`, under the seven probe configurations plus
  `(2, 4)`, against a third algebraic form I wrote, `l*(w*w + l) / (w*w*(1 + l))`: 0 outputs outside
  `[0, 1]`, 0 decreasing steps, 0 bit differences (not even 1 ulp) in every configuration, and 0
  identity failures on `[0, 1]` at `w = 1`.
- **No FMA:** the shipped path has no `mul_add` and no transcendental. The pinned expression
  `(l * (1.0 + l / (w * w))) / (1.0 + l)` has no `a*b + c` pair: `w*w` feeds a divide, `l/(w*w)` is
  added to a constant, and `l*(..)` feeds the final divide.
- **AC11:** read the rustdoc of `tone_map_f32_into` and of `ToneMapCurve::ExtendedReinhard`, not
  only the test. Both state rule 2 in order, with the constants, `f64` with one cast, the `w = 1`
  identity, the `+0.0` clamp as the only gamut handling, the NaN and ±inf refusal, the diffuse-white
  scale convention and how `srgb_linear_plane_f32_into` differs, alpha, and slice invariance with a
  slice-relative index. One sentence is wrong (FU-1).
- **AC12:** `default_white_point()` is 4.0 by bits; `None` equals `Some(4.0)` on the sweep; M13 red.
- **AC9:** `src/tone_table.rs`, `Cargo.toml` and every existing hash constant untouched; the widened
  scan passes on both files.
- **Check 10 (fuzz):** not a parser; `DEC-089` §7 replaces the target with the 23,040-case sweep,
  which ran (asserted count).
- **Check 11 (provenance):** the ledger row is class 2, a published paper (UUCS-02-01, Eq. 4), no
  implementation read, both deviations recorded (per channel; default white 4.0). Honest.
- **Check 12 (dependencies):** none added.
- **CHANGELOG:** an Unreleased "Added" entry naming every new item and the three variants.
- **The builder's deviations** are all sound: `tests/support/tone_map_sweep.rs` makes the AC7 sweep
  and the hash input one generator; the extra oracle negatives make the oracle itself catch M6 and
  M7; M4 and M5 at `(2, 4)` is the spec's own fixture-table point.

#### Findings

- **FU-1 (follow-up): the `f32` claim is wrong.** `ToneMapCurve::ExtendedReinhard`'s rustdoc
  (`src/tone.rs`, the paragraph after the formula block) says "the same formula in f32 differs by up
  to 1 ulp on some inputs". Measured over every non-negative finite `f32`: up to **3 ulps**, on
  8,325,378 inputs at the default `(1, 4)`, 6,820,764 at `(1, 11.2)` and 8,325,378 at `(2, 4)`
  (1 ulp at most at `w = 1`, `2^24` and `2^-24`). The same "within 1 ulp" claim is in
  `docs/determinism.md` ("The f32 mutant stays within 1 ulp of the curve"), the M11 comment in
  `tests/determinism.rs`, and the spec's M11 row; M11 applied in the library turns the oracle red
  (115 points). Nothing is unprotected (the hash is M11's gate and it moved), but the sentence is
  guidance a GPU porter would use to set a tolerance. Fix: say "up to 3 ulps" (or drop the number).
  Doc-only.
- **FU-2 (follow-up): the hashes do not pin the white-point arithmetic.** Both hash option sets use
  dyadic values (`w` 4 and 1, `e` 1 and 2), where `l / (w * w)` and `l / w / w` are exact and equal.
  That reorder survives every test (the oracle allows 1 ulp), so a later change of how `w` enters
  the formula could change output at a non-dyadic `w` (11.2, say) with no hash moving and no
  `TONE_MAP_VERSION` bump. Fix: a third hash over an option set with non-dyadic `w` and `e`
  (for example `exposure 1.3, white_point Some(11.2)`), recorded on arm64 and checked on x86_64, with
  the reorder as its red-proof row.
- **FU-3 (follow-up): the source scan matches only the method-call form.** `banned_calls_in` looks
  for `.mul_add(` and friends, so `f64::mul_add(l, a, b)` (or `f64::powf(x, y)`) on the shipped path
  passes the scan (mutant survived). Fix: also ban the `::mul_add(` path forms, with a planted-string
  row each. Applies to the existing `.powf(` ban too.

### Cost self-report

- **Tokens (total):** 7,518,233 (a floor: measured after the PR opened, before the handback commit)
- **Estimated USD:** 5.97
- **Duration (minutes):** about 10 (transcript timestamps 08:08 to 08:17 UTC, plus the handback)
- **Source of the number:** the session transcript, measured per `docs/cost-tracking.md` "Measuring a cycle": A FLOOR measured over transcript d6d8e1c7-5674-442f-aa12-65d4b011ced0.jsonl (the session id in this session's scratchpad tool-results path) after the PR was opened, before the handback commit: 48 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 98, cache-creation 154,470 (all 1-hour), cache-read 7,333,365, output 30,300, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the verify. The build's three are reviewed above.
- **Follow-up work identified:** FU-1 (doc sentence), FU-2 (a non-dyadic hash), FU-3 (scan path
  forms). All three fit one small patch; the ship dispositions them.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff said to check out the verify branch, but it was already checked out in the
   orchestrator's worktree, so I worked on my worktree branch at the same commit and pushed to the
   remote branch by refspec. The spec's M11 row ("within 1 ulp, so the oracle is not its gate")
   was stated as a probe result; it is true only of the in-test mutant on the dyadic hash
   configurations.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The hash-input design (which option sets) carries an implicit claim that the hash pins the
   operation order; with dyadic parameters it pins less than it looks (FU-2).

3. **If you did this task again, what would you do differently?**
   — Run the mutant suite with `--no-fail-fast` from the start: cargo stopped at the first failing
   binary and hid the oracle's own red until a second pass.
