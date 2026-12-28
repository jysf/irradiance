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
  id: HANDOFF-263
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5         # corrected to the model that ran (message.model)
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-27
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 11246943           # REAL combined count — what cost-audit reads
  estimated_usd: 8.79              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 35
  branch: feat/spec-101-extended-reinhard-tone-map
  pr: 524
  completed_at: 2026-12-27         # YYYY-MM-DD
  notes: "A FLOOR measured over transcript 84e0c442-1113-41b2-964f-c19d89390d24.jsonl (the session id in this session's tool-results and tasks paths) after the PR was opened, before the handback commit: 63 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 126, cache-creation 188,168 (all 1-hour), cache-read 11,002,406, output 56,243, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit and push come after. Determinism hashes recorded on macOS arm64; the x86_64 CI leg checks them." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-27
---

# HANDOFF-263: Build SPEC-101, extended Reinhard tone map on scene-linear f32

## Delegation Summary

`claude-opus-5` (acting as `architect`, the orchestrating session) hands `SPEC-101` to
`claude-opus-5` (acting as `implementer`, a separate Claude Code session in its own worktree) for the **build**
cycle: add `tone::tone_map_f32_into`, its options, its three refusals and extended Reinhard,
in the shape `DEC-089` fixes, with no change to anything that exists today.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/brief.md`
- **Stage:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/stages/STAGE-039-tone-map-core.md`
- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-101-extended-reinhard-tone-map-on-scene-linear-f32.md`
  (the rule, the design probe, the ACs, the failing tests, the rule-clause map, the
  distinguishing fixtures M1 to M13 and the moved assertions are the contract)
- **Decision:** `./decisions/DEC-089-the-scene-linear-tone-map-is-extended-reinhard-per-channel-in-basic-operations-f64-and-refuses-non-finite-input.md`
- **Build prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-101-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 5's measured
  toolchain table.

### Decisions that apply

- `DEC-089` (this repo's `/decisions/`) the rule: extended Reinhard (Eq. 4) per channel, in
  basic-operations `f64` with one final cast, the check order, the closed parameter range
  `[2^-24, 2^24]`, the default white point 4.0 through `white_point: None`, no clamp after the
  formula, `TONE_MAP_VERSION = "1"`.
- `DEC-025` (the sRGB OETF is "the tone curve", which is why the enum is `ToneMapCurve`);
  `DEC-016` (writes a caller-owned buffer); `DEC-051` (every new `Error` variant gets a
  `kind` row in the wildcard-free match; all three are `CallerError`); `DEC-058` (a
  `#[non_exhaustive]` options struct whose `Default` is the documented default); `DEC-079`
  (the unclamped `f32` plane this maps); `DEC-033` (the committed-constant `f64` pipeline
  precedent); `DEC-009` (a red-proof needs a negative control); `DEC-021` (the in-process
  oracle red-proof shape, as in `tests/tone_oracle.rs`).

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: the failing tests land first,
  against stubs, and are seen red; the oracle's red-proof runs the designed faults in-process.
- `no-panics-on-untrusted-input`: no indexing (`clippy::indexing_slicing` is deny), no
  `unwrap`; the AC7 sweep is the fuzz substitute (`DEC-089` section 6: no fuzz target).
- `provenance-recorded-per-algorithm`: one ledger row, class 2 (a published paper, no
  implementation read), recording the per-channel deviation and the 4.0 default.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty; no dev-dep is
  needed.
- `one-spec-per-pr`, `library-not-application`.

### Prior related work

- `SPEC-019` (the `tone` module and its tables), `SPEC-093` (the developed mix, the latest
  `f32` consumer), `tests/tone_oracle.rs` (the oracle shape to copy).

## Expected Deliverables

- Every failing test in SPEC-101's `## Failing Tests` passing, with the moved assertions
  edited as listed there and no other existing expected value changed (AC9).
- The new public items, the three `Error` variants with `Display` and `kind` rows, the
  rustdoc contract (AC11), the widened source scan, the two determinism hashes recorded on
  arm64, the determinism and provenance doc rows, and the CHANGELOG entry.
- A PR against `main` from branch `feat/spec-101-extended-reinhard-tone-map`, whose
  description lists this handoff, the spec, the stage, the project, `DEC-089` and the
  decisions above, "new DEC: none", the provenance row, and the oracle layer and red-proof.
- Gates run and named in the handback: `just test` (never `just test --all-features`; the
  recipe already passes it), `just lint`, `just lint-ci`, `just lint-no-allow`,
  `just fmt-check`, `just doc-check`, `just wasm-check`, `just msrv`, `just validate`, and
  `just semver-check-offline 0.3.1 patch` if that baseline is cached (if it is not, say so;
  do not download).

### If `cycle: verify` — the verify contract

(Not this handoff; the verify handoff is written at the build's end.)

## Out of Scope

- The sRGB encoders for `[0, 1]` `f32` and Hable (the stage's later specs).
- Any change to an existing `tone` function, the committed tables, `develop_into`, any
  existing determinism hash or `DEC-018`.
- An in-place form, threading, SIMD, a fuzz target, auto-exposure, a luminance mode.
- Renaming anything in SPEC-101 or the stage, including its "SPEC-102" wording (see the
  stage's ID note).

## Watch-outs (read before the first edit)

- Write the tests first against stubs that compile but return wrong values (for example
  `Ok(())` writing nothing, and constants set to wrong values where a test pins them); run
  them and keep the red output for the handback; commit them alone before implementing.
- Write rule 2 in exactly the given operation order. The hashes pin it; reordering
  `(l * (1.0 + l / (w * w))) / (1.0 + l)` changes bits.
- Use `x <= 0.0`, not `!(x > 0.0)`. Scan with `src.iter().position(|v| !v.is_finite())`
  before any write; write with a `zip`.
- The determinism constants are recorded once, on this arm64 Mac; the x86_64 CI leg checks
  them. Say so in the handback. A disagreement on CI is a finding, not a re-record.
- Commit message bodies: plain prose, no code tokens such as attribute syntax, arrows or
  double-dash flags, or the push is rejected; reword rather than retry. Use `/usr/bin/git`,
  not `rtk git`. Stage explicit paths.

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

- **Branch / PR:** `feat/spec-101-extended-reinhard-tone-map`, https://github.com/jysf/irradiance/pull/524
- **Completed at:** 2026-12-27
- **All acceptance criteria met?** yes, locally on arm64. AC8's x86_64 half is the CI `determinism` leg.
- **Commits:** `ee96f1e` holds the stubs plus every failing test and was committed alone. `097d2b5` is the implementation, docs and hashes. The last commit is the cycle advance, timeline and this handback.
- **Tests first, seen red** (against the stubs at `ee96f1e`): 21 tests failed.
  - `src/tone.rs` unit tests: `tone_map_defaults_are_extended_reinhard_exposure_1_white_none` (left 0 against right 1.0's bits) and `tone_map_param_bounds_are_2_pow_minus_24_and_2_pow_24` (left 0 against `2^-24`'s bits).
  - `tests/tone_map.rs`: 15 of 16 failed. Examples: the anchors gave the sentinel bits `0x7fc0dead` for every output, the sweep reported "0x7f800000: expected NonFiniteToneMapInput { index: 0 }, got Ok(())", the refusal tests hit an overflow at the stubbed bound 0.0, and the rustdoc test failed on the missing formula.
  - `tests/tone_map_oracle.rs`: both tests failed.
  - `tests/determinism.rs`: both failed. The version was "0" against "1", and the control did not reproduce the placeholder constants.
  - Green on the stubs, by design: `empty_buffers_are_ok`, the widened scan, its planted-string test (which is the scan's own red run) and `error_kind`. The error rows landed with the stub variants, because the spec puts the three variants, with their Display and kind rows, in the stub step.
- **Determinism constants:** `TONE_MAP_COMMITTED = [0xdf02_0f30_26ab_2fb7, 0xd1e3_6667_e25c_ce30]` (Default; exposure 2 with white point 1). They were **recorded on macOS arm64** (`uname -m` = arm64), and the x86_64 CI leg checks them. A disagreement there is a finding to report, not a constant to re-record.
- **Red-proofs:**
  - The oracle against M1 to M7 gave 2700, 2901, 16130, 16515, 19330, 5 and 6 disagreements. The control gives 0. A 2-ulp move gives exactly 1 and a 1-ulp move gives 0.
  - The hash: the f32 mutant (M11) differs on 641 of the 5,742 samples under Default and on 39 under the second set. It moves both hashes, and so does a one-bit output flip.
  - M8, M9, M10 and M13 were each applied to `src/tone.rs` locally, seen red in `tests/tone_map.rs` and reverted. They failed respectively `non_finite_input_names_the_lowest_bad_index`, `nothing_is_written_on_any_refusal`, the two refusal tests plus three sweeps, and the anchors, the exposure test and `no_white_point_uses_the_curve_default`.
- **Gates (all pass, arm64):** `just test` (exit 0, with `IRRADIANCE_CORPUS_DIR` set), `just lint`, `just lint-ci`, `just lint-no-allow`, `just fmt-check`, `just doc-check`, stable 1.101 `cargo doc` with `-D warnings` (with and without `--document-private-items`), `just wasm-check`, `just msrv`, `just validate`, and `just semver-check-offline 0.3.1 patch` (the 0.3.1 baseline was cached; "no semver update required", in both feature sets).

### Cost self-report

- **Tokens (total):** 11,246,943 (a floor: measured after the PR opened, before the handback commit)
- **Estimated USD:** 8.79
- **Duration (minutes):** about 35 (transcript timestamps 07:22 to 07:51 UTC, plus the handback)
- **Source of the number:** the session transcript `84e0c442-1113-41b2-964f-c19d89390d24.jsonl`, measured per `docs/cost-tracking.md` "Measuring a cycle". Each message.id is counted once at its largest output_tokens. All messages are claude-opus-5-5 and there are no subagents.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - New file `tests/support/tone_map_sweep.rs`, which the spec's file list does not name. It holds the AC7 sweep generator (the seed `0x5101_0089` and the nine mantissas), so `tests/tone_map.rs` and `tests/determinism.rs` use the same values.
  - The oracle's input set adds six negatives and `-0.0` to the strided sweep and anchors, so M6 and M7 are caught by the oracle itself.
  - The M4 and M5 red-proofs run under `(exposure 2, white 4)`, the spec's fixture for them, which is not one of the seven probe configurations.
  - `tests/error_kind.rs`: the stale bucket-size comment ("17 / 26 / 33") now reads the asserted 24 / 31 / 35.
- **Follow-up work identified:** none new. SPEC-102 (the sRGB encoders for `[0, 1]` `f32`) and SPEC-103 (Hable) remain the stage's backlog.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Very little. One small gap: the spec's red for `every_variant_classified` assumes the variants exist before the table rows do, while the build order puts the variants and their kind rows in the stub step, so `error_kind` is green at the tests-first commit. Also, `Error` has no `PartialEq`, so the spec's `== Err(..)` phrasing became `matches!`-style helpers.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. Clippy's `useless_vec` (all-targets lint) caught one test line. It is covered by `just lint`, not a missing constraint.

3. **If you did this task again, what would you do differently?**
   — I would run `just lint` on the test files before the tests-first commit, so that commit is lint-clean as well as red.
