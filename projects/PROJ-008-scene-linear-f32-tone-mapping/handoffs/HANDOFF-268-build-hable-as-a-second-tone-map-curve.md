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
  id: HANDOFF-268
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-30
  status: completed                  # pending | accepted | completed | rejected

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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 11081247               # REAL combined count — what cost-audit reads
  estimated_usd: 8.37              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 55
  branch: feat/spec-127-hable
  pr: 536
  completed_at: 2026-12-30               # YYYY-MM-DD
  notes: "A FLOOR measured over transcript 85f7f1c5-c918-4015-90d0-c83917631aa1.jsonl (the session id in this session's tool-results and tasks paths) after the PR was opened, before the handback commit: 61 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 124, cache-creation 176,099 (all 1-hour), cache-read 10,857,996, output 47,028, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Determinism hashes recorded on macOS arm64; the x86_64 CI leg checks them."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-30
---

# HANDOFF-268: Build SPEC-127, Hable as a second tone-map curve

## Delegation Summary

`claude-opus-5` (acting as `architect`, the SPEC-127 orchestrating session) hands `SPEC-127`
to `claude-opus-5` (acting as `implementer`, a separate Claude Code session in its own
worktree) for the **build** cycle. The task is to add `ToneMapCurve::Hable` to
`tone_map_f32_into` in the exact form `DEC-107` fixes, widen the source scan to the path-call
forms (`SPEC-101/FU-3`) and add a non-dyadic Reinhard hash (`SPEC-101/FU-2`). No existing
output may change.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/brief.md`. The brief
  and the stage call this spec "SPEC-103". Read that as SPEC-127; the stage's "Spec IDs" note
  explains why.
- **Stage:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/stages/STAGE-039-tone-map-core.md`
- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-127-hable-as-a-second-tone-map-curve.md`.
  The contract is its rule, the design probe, AC1 to AC13, the failing tests, the rule-clause
  map, the distinguishing fixtures and the moved assertions.
- **Decision:** `./decisions/DEC-107-hable-is-the-uncharted-2-operator-normalised-at-the-white-point-in-a-cancellation-free-form-with-no-built-in-bias.md`
  (proposed; it is accepted at ship).
- **Build prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-127-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 5's measured
  toolchain table.

### Decisions that apply

- `DEC-107`, the rule itself:
  - `h(t) = (t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)`, the post's operator
    with A–F 0.15, 0.50, 0.10, 0.20, 0.02, 0.30 in a cancellation-free form;
  - `x <= 0 → +0.0`, `l = f64::from(x) * e`, `l >= w → 1.0`, otherwise
    `(h(l) / h(w)) as f32`, in `f64` basic operations;
  - default white point 11.2; no bias 2.0, no ×16, no gamma;
  - `TONE_MAP_VERSION` stays `"1"`.
- `DEC-089` (the entry, options, ranges, refusals and their order, all shared and unchanged);
  `DEC-105` (the encoders, untouched); `DEC-033` (basic-operations `f64` determinism);
  `DEC-009` (a red-proof needs a negative control); `DEC-021` (the in-process oracle
  red-proof shape); `DEC-016` and `DEC-051` (unchanged here, no new `Error` variant).

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: the failing tests land first,
  against a stub, and are seen red. The oracle's red-proof runs the designed mutants
  in-process, with exact counts.
- `no-panics-on-untrusted-input`: no indexing (`clippy::indexing_slicing` is deny), no
  `unwrap` in the library. AC8's sweep is the fuzz substitute.
- `provenance-recorded-per-algorithm`: the spec's draft row, class 2.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty; no dev-dep is
  needed.
- `one-spec-per-pr`, `library-not-application`.

### Prior related work

- `SPEC-101` (shipped, PR 524): `tone_map_f32_into`, its tests, oracle and hashes are the
  shapes to copy. `Error` has no `PartialEq`, so assert refusals with `matches!`-style
  helpers, as `tests/tone_map.rs` does.
- `SPEC-128` (shipped, PR 528): the most recent build in this stage. Its ship found two
  hashes with no red-proof; every new hash here has its own red-proof rows (AC10).
- `SPEC-101/FU-2` and `FU-3` (HANDOFF-264), dispositioned to this spec.

## Expected Deliverables

- Every failing test in SPEC-127's `## Failing Tests` passes, with AC4's exact counts. The
  moved assertions are edited as listed there, and no other existing expected value changes
  (AC12).
- `ToneMapCurve::Hable` with its rustdoc (AC13), the `default_white_point` arm, the private
  curve functions, the `match` arm, the widened scan (AC11), three determinism hashes recorded
  on arm64 with their red-proofs (AC10), the `docs/determinism.md` row and section, the
  provenance row (the spec's draft), and the CHANGELOG entry under Unreleased.
- A PR against `main` from branch `feat/spec-127-hable`. Its description lists this handoff,
  the spec, the stage, the project, `DEC-107` and the decisions above, "new DEC: none (DEC-107
  was proposed at design)", the provenance row, the oracle layer with its red-proof counts,
  and why `TONE_MAP_VERSION` stays `"1"`.
- The gates, run and named in the handback:
  - `just test` (never `just test --all-features`; the recipe already passes it);
  - `just lint`, `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
  - `just doc-check`, plus stable `cargo doc` with `-D warnings` (CI's rustdoc is newer than
    the local nightly `doc-check` uses; PR 523 went red on CI over an intra-doc link that
    `doc-check` passed);
  - `just wasm-check`, `just msrv`, `just validate`;
  - `just semver-check-offline 0.3.2 patch` if that baseline is cached. If it is not, say so
    and do not download it.

## Out of Scope

- Any change to the Reinhard arm, its constants, `ToneMapOptions::default()`, the `f32`
  encoders, the committed tables, `develop_into` or any existing determinism hash.
- Hable's piecewise power curve, exposed shoulder or toe constants, AgX or a luminance mode.
- A numeric GPU tolerance in the docs, threading, SIMD or a fuzz target.
- Release prep (version bump, tag, publish).
- Renaming "SPEC-103" in the brief, the stage or SPEC-101.
- `SPEC-129` (lens correction, DEC-106, HANDOFF-267) and its files, in flight on another
  workstream.

## Watch-outs (read before the first edit)

- Write the tests first, against a stub that compiles but is wrong: the `Hable` variant and
  its 11.2 default exist, but its arm runs Reinhard's formula (that is H6), and `hable_h`
  returns 0. Run them, keep the red output for the handback, and commit them alone before
  implementing. The scan test goes red against today's scan; widen the scan in the
  implementation commit.
- Write `h` and the rule in exactly the given order. Do not "simplify" to the post's literal
  form: H9 is that form, and it must stay red.
- AC4's counts were measured on the oracle's existing `inputs()` with `hs` written exactly as
  the spec gives it. If a count differs, report it as a finding. Do not edit the spec's number
  or add inputs.
- The non-dyadic hash's `f32` row (AC10) is conditional: report how many samples the mutant
  changes. If 0, report that and drop the row; do not add inputs.
- FU-2's closure is an `assert_eq!`: Reinhard with `l / w / w` must reproduce the non-dyadic
  hash. That is the probe's finding, pinned. If it moves, report it.
- Record the determinism constants once, on this arm64 Mac. The x86_64 CI leg checks them. A
  disagreement on CI is a finding, not a re-record.
- Measure any number you write into a doc.
- Commit message bodies must be plain prose, with no code tokens such as attribute syntax,
  arrows, `::` paths or double-dash flags, or the push is rejected. Reword rather than retry.
  Use `/usr/bin/git`, not `rtk git`, and stage explicit paths.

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

- **Branch / PR:** `feat/spec-127-hable`, https://github.com/jysf/irradiance/pull/536
- **Completed at:** 2026-12-30
- **All acceptance criteria met?** yes. AC1 to AC13 all pass locally. AC4's eleven mutant counts match the pre-registered table exactly (16,696 / 16,696 / 16,696 / 16,515 / 0 / 15,950 / 16,696 / 16,696 / 329 / 12,028 / 5), and the 1-ulp and 2-ulp rows give 0 and 1. The fewest outputs strictly inside (0, 1) at any of the nine option sets is 13,183, as the probe said. The three hashes recorded on arm64 are `HABLE_COMMITTED = [0x339a_e6b9_88f9_3c69, 0xa2bf_7e42_9921_890c]` and `TONE_MAP_NON_DYADIC_COMMITTED = 0x8a44_eeb2_3d3e_527d`. The Reinhard `f32` mutant differs on 1,286 of 5,742 samples at the non-dyadic set, so that red-proof row is kept. FU-2's `l / w / w` reorder reproduces the non-dyadic hash exactly.
- **Red first:** commit `1e6ba82` (stub and tests alone). Against the stub, 14 tests fail: `hable_h_is_the_posts_operator` and `the_source_scan_catches_every_banned_call` (it misses `f64::powf(sample)`); in `tone_map`, `hable_anchors_are_exact`, `hable_exposure_scales_before_the_curve`, `hable_tiny_inputs_do_not_cancel`, `hable_none_uses_white_point_11_2`, `hable_rustdoc_states_the_source` and `rustdoc_states_the_contract`; in the oracle, `hable_matches_the_independent_form` and `the_hable_oracle_is_red_on_each_designed_fault` (16,696 disagreements, H6's count); in determinism, the four new hash tests (placeholder constants). Tests that check behaviour Hable shares with Reinhard (range and order, clamp and refusals, slices, the no-panic sweep, the 11.2 default) pass against the stub by construction.
- **Gates:** `just test` (1,346 passed, 0 failed, 1 ignored), `just lint`, `lint-ci`, `lint-no-allow`, `fmt-check`, `doc-check`, stable 1.101 `cargo doc` with `-D warnings`, `wasm-check`, `msrv`, `validate` and `semver-check-offline 0.3.2 patch` (baseline cached; 229 pass, no semver update required). All green.

### Cost self-report

- **Tokens (total):** 11,081,247 (a floor, taken before the handback commit)
- **Estimated USD:** 8.37
- **Duration (minutes):** about 55
- **Source of the number:** the session transcript, deduplicated by `message.id` per `docs/cost-tracking.md` (basis: transcript)

### Drift and new artifacts

- **New decisions emitted:**
  - none (DEC-107 was proposed at design)
- **Deviations from spec:**
  - The stub had the `Hable` variant, so `hable_default_white_point_is_11_2` and the shared-behaviour tests passed against it. The spec expected that test to be red because no variant existed. The stub the handoff prescribes makes it green.
  - The Hable rustdoc gives the literal form's failure at `1e-30` (gives 0; the curve gives about 3.8e-31, checked) but not the probe's "about 6.0e-10" threshold, which this build did not re-measure.
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Almost nothing. Two things took a moment: whether the mutants should be built on the library's integer `h` or on the oracle's `hs`, and whether "red against today's scan" meant keeping the old method-only matcher behind the new bare-name list. I used the library form and kept the old matcher. Every count came out as pre-registered.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. One environment note: the shell hook here breaks `VAR=...; cmd $VAR` lines, so use literal paths.

3. **If you did this task again, what would you do differently?**
   — Keep doc-comment phrases that a test greps for on a single line from the start. The source title wrapped across two lines and failed the rustdoc test once.
