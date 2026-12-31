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
  id: HANDOFF-272
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 11472677         # REAL combined count — what cost-audit reads
  estimated_usd: 9.14             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 40
  branch: feat/spec-130-tunable-hable
  pr: https://github.com/jysf/irradiance/pull/548
  completed_at: 2026-12-31         # YYYY-MM-DD
  notes: "A FLOOR measured over transcript c4f603f5-0cf5-4b05-b773-f2e01ec44e19.jsonl (the session id in this session's tasks path) before the handback commit: 59 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 118, cache-creation 203,592 (all 1-hour), cache-read 11,208,964, output 60,003, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit, sync, push and PR come after. Determinism hashes recorded on macOS arm64; the x86_64 CI leg checks them."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-31
---

# HANDOFF-272: Build SPEC-130, tunable Hable constants

## Delegation Summary

`claude-opus-5` (acting as `architect`, the SPEC-130 orchestrating session) hands `SPEC-130`
to `claude-opus-5` (acting as `implementer`, a separate Claude Code session in its own
worktree) for the **build** cycle. The task is to add `HableConstants` and
`ToneMapOptions::hable`, check the constants, and evaluate non-default sets in the general
form with an exact `F·C`, exactly as `DEC-108` fixes, while Hable at the default constants and
every other existing output stay bit-identical.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/brief.md`
- **Stage:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/stages/STAGE-047-tunable-hable-constants.md`
- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-130-tunable-hable-constants.md`.
  The contract is its rule, the design probe, AC1 to AC12, the failing tests (with the oracle
  and mutant definitions), the rule-clause map, the distinguishing fixtures and the moved
  assertions.
- **Decision:** `./decisions/DEC-108-hable-constants-are-a-checked-option-in-a-general-form-with-an-exact-f-times-c.md`
  (proposed; it is accepted at ship).
- **Build prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-130-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 5's measured
  toolchain table.

### Decisions that apply

- `DEC-108`, the rule itself:
  - `ToneMapOptions::hable: HableConstants` (six `f64` fields, `#[non_exhaustive]`, default
    the post's values), read only under `ToneMapCurve::Hable`;
  - checks A, B, D, F in `[2⁻²⁴, 2²⁴]`, C in `[2⁻²⁴, 1]`, E in `[0, 2²⁴]`, then `E < F·C`,
    in that order, third in the refusal order, with `Error::InvalidHableConstant`;
  - at exactly the defaults, `DEC-107`'s integer form; otherwise
    `g(t) = (t * (p * t + q)) / (t * (A * t + B) + df)` with `p = (F - E) * A`,
    `q = ((fch - E) + fcl) * B` from the exact `two_product(F, C)`, and `df = D * F`;
  - `TONE_MAP_VERSION` stays `"1"`.
- `DEC-107` (Hable's default rule, unchanged), `DEC-089` (the entry, options, ranges and
  refusals, extended by one step), `DEC-058` (`#[non_exhaustive]` options built from
  `Default`), `DEC-051` and `DEC-016` (the new variant's kind, and the table's count rule),
  `DEC-033` (basic-operations `f64` determinism), `DEC-009` (a red-proof needs a negative
  control), `DEC-021` (the in-process oracle red-proof shape).

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: the failing tests land first,
  against a stub, and are seen red. The oracle's red-proof runs the designed mutants
  in-process, with exact counts.
- `no-panics-on-untrusted-input`: no indexing (`clippy::indexing_slicing` is deny), no
  `unwrap` in the library. AC8's sweep is the fuzz substitute.
- `provenance-recorded-per-algorithm`: the spec's draft, appended to the existing Hable row.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty; no dev-dep is
  needed (the double-double oracle is a few dozen lines in the test).
- `one-spec-per-pr`, `library-not-application`.

### Prior related work

- `SPEC-127` (shipped, PRs 534, 536, 539, 542): Hable, its tests, oracle and hashes are the
  shapes to copy. Its build stub had the variant already, so a test it expected red started
  green; here every new test's red is stated in the spec.
- `SPEC-101` (shipped): the tone map's refusal tests and the no-panic sweep. `Error` has no
  `PartialEq`, so assert refusals with `matches!`-style helpers, as `tests/tone_map.rs` does.

## Expected Deliverables

- Every failing test in SPEC-130's `## Failing Tests` passes, with AC4's exact counts. The
  moved assertions are edited as listed there, and no other existing expected value changes
  (AC11).
- `HableConstants`, `ToneMapOptions::hable`, `Error::InvalidHableConstant` with its `Display`
  and kind, the checks, the private `two_product` and general form, the switch in the Hable
  arm, the rustdoc (AC12), two determinism hashes recorded on arm64 with their red-proofs
  (AC10), the `docs/determinism.md` row and section, the provenance row's addition, the
  `DEC-051` sentence, and the CHANGELOG entry under Unreleased.
- A PR against `main` from branch `feat/spec-130-tunable-hable`. Its description lists this
  handoff, the spec, the stage, the project, `DEC-108` and the decisions above, "new DEC: none
  (DEC-108 was proposed at design)", the provenance addition, the oracle layer with its
  red-proof counts, the conditional rows of AC10 with the counts the build measured, and why
  `TONE_MAP_VERSION` stays `"1"`.
- The gates, run and named in the handback:
  - `just test` (never `just test --all-features`; the recipe already passes it);
  - `just lint`, `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
  - `just doc-check`, plus stable `cargo doc` with `-D warnings` (CI's rustdoc is newer than
    the local nightly `doc-check` uses);
  - `just wasm-check`, `just msrv`, `just validate`, `just decisions-index` (no diff expected);
  - `just semver-check-offline 0.3.2 patch` (the 0.3.2 baseline is in the local cache; the
    design ran it on a stub of this API: 229 pass on both feature sets).

## Out of Scope

- Any change to the Reinhard arm, `ToneMapCurve`, the default output of either curve, the
  `f32` encoders, the committed tables, `develop_into` or any existing determinism hash.
- Presets, a constructor, a curve editor, other constants, AgX, a luminance mode.
- A numeric GPU tolerance in the docs, threading, SIMD or a fuzz target.
- Release prep (version bump, tag, publish), and the brief.
- `SPEC-102` (PROJ-007, the Bayer CFA writer) and `src/dng/`, in flight on another workstream.
  It may also touch `CHANGELOG.md` and `docs/provenance-ledger.md`; rebase rather than
  resolve its hunks by hand, and keep to this spec's lines.

## Watch-outs (read before the first edit)

- Write the tests first, against a stub that compiles but is wrong: `HableConstants` with its
  default and the `hable` field exist, `InvalidHableConstant` exists, but no constant is
  checked and the Hable arm ignores the constants (that is T1), and `two_product` returns
  `(a * b, 0.0)`. Run the tests, keep the red output for the handback, and commit them alone
  before implementing. Name which new tests pass against that stub and why; the spec says some
  will (AC1's pinned inputs are the defaults' own output).
- Keep the default arm SPEC-127's code, byte for byte. `HABLE_COMMITTED` must not move.
- Write the general form and `two_product` in exactly the given order. Do not use `mul_add`:
  unlike the integer form, contracting this form moves outputs (the spec's probe: 1,823 at
  K1 (1, 11.2)).
- AC4's counts were measured with the oracle and mutants written as the spec gives them, on the
  oracle's existing `inputs()`. If a count differs, report it as a finding. Do not edit the
  spec's number or add inputs.
- AC10 has three conditional rows (T2 on `[1]`, FMA, and the general form at the defaults
  against `HABLE_COMMITTED`). Report each count; a row whose mutant changes no hash sample is a
  finding and is dropped, never made to fail by adding inputs.
- K6's E is `0.03 * (1.0 - 1.0 / 1_099_511_627_776.0)`. Build it that way in every test.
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

- **Branch / PR:** `feat/spec-130-tunable-hable`, https://github.com/jysf/irradiance/pull/548
- **Completed at:** 2026-12-31
- **All acceptance criteria met?** yes, with the AC10 rows decided as below and one
  wording note on AC4's last row.
- **Red-first commit:** `5c786d3` (stub and tests alone), then `7f8021b` (the rule, docs and
  hashes). Against the stub, twelve tests were red:
  `tone::tests::two_product_is_exact` (the stub's `lo` is 0); `hable_tuned_anchors_are_exact`
  (K1 at 1.0 gave the default's `0x3e9bcd48`); `hable_constants_are_range_checked`,
  `hable_constant_refusals_come_in_rule_order` and `nothing_is_written_on_any_refusal` (no
  constant was checked, so the calls were `Ok`); `hable_constants_rustdoc_states_the_contract`
  and `rustdoc_states_the_contract` (the phrases were not written yet);
  `hable_tuned_matches_the_double_double_oracle` and
  `the_tuned_hable_oracle_is_red_on_each_designed_fault` (the library at K1 is the integer
  form, 16,696 points more than 1 ulp off, so the negative control fails);
  `hable_tuned_hash_matches_committed` and `hable_tuned_determinism_red_proof` (placeholder
  hashes; the stub's two tuned hashes equalled `HABLE_COMMITTED` exactly, since the tuned
  option sets share its exposures and white points and the stub ignored the constants).
  Green against the stub, as expected: `hable_default_constants_take_the_integer_form` (the
  defaults' own output), `hable_tuned_output_is_in_range_and_monotonic`,
  `reinhard_ignores_the_hable_constants`, `every_sign_and_exponent_never_panics` (115,200),
  `slices_give_bit_identical_output` (the stub's integer form is also in range, monotonic and
  slice-invariant), `hable_constants_default_is_the_posts`, the moved defaults unit test and
  `tests/error_kind.rs` (the stub already had the variant and its kind).
- **AC4, every count as measured** (all equal to the pre-registered numbers): T1 16,696;
  T2 at K6 7,961; T2 at K1 0; T3 16,696; T4 11,868; T5 2,684; T6 16,696; T7 16,696; T8 for
  A, B, C, D, E and F 16,696 each; moved 1 ulp 0; moved 2 ulps 16,696. The green run is 0
  disagreements at all 62 combinations (seven sets at eight option sets, six single-field
  sets), each with more than 10,000 outputs strictly inside `(0, 1)`.
- **AC10, the conditional rows:** T2 on `[1]` changes 603 of the 5,742 hash samples, so the
  row is kept (the hash moves). The fused-multiply-add form changes 0 samples at both tuned
  hashes, and the general form at the default constants changes 0 samples at both of
  `HABLE_COMMITTED`'s option sets: both rows are dropped as findings, no input added, and
  the test pins each zero as an equality (as SPEC-127 pinned SPEC-101/FU-2), so the source
  scan and AC1's two pinned inputs are their gates. The f32 mutant differs on 1,501 and
  1,278 samples. Hashes: `HABLE_TUNED_COMMITTED = [0x0ec1_de1a_ad9a_bfe9,
  0x0aa6_4e5f_4aa5_eabf]`, recorded on macOS arm64, release and debug agreeing.
- **Gates, all exit 0:** `just test` (1,410 tests across 86 binaries, 0 failed),
  `just lint`, `just lint-ci`, `just lint-no-allow`, `just fmt-check`, `just doc-check`,
  stable `cargo doc` with `-D warnings` on both feature sets, `just wasm-check`,
  `just msrv`, `just validate`, `just decisions-index` (no diff), and
  `just semver-check-offline 0.3.2 patch` (229 pass, 31 skip, on both feature sets).

### Cost self-report

- **Tokens (total):** 11,472,677 (a floor, before the handback commit)
- **Estimated USD:** 9.14
- **Duration (minutes):** about 40
- **Source of the number:** this session's own transcript, deduplicated by `message.id`
  per `docs/cost-tracking.md` "Measuring a cycle" (basis: transcript)

### Drift and new artifacts

- **New decisions emitted:**
  - none (`DEC-108` was proposed at design)
- **Deviations from spec:**
  - AC4's row "one true output moved 2 ulps | 16,696" reads as one output, which gives 1
    disagreement. 16,696 is what moving every output strictly inside `(0, 1)` by 2 ulps
    gives, so the probe evidently moved every such output. The test asserts both: one
    output moved gives 0 and 1, every inside output moved gives 0 and 16,696. The spec's
    number is unedited.
  - AC10's FMA row and the general-form-at-the-defaults row are dropped (0 samples each, as
    above) and pinned as equalities rather than deleted outright, so a later change that
    makes either visible fails with a message to add the row.
  - The constants' rustdoc test skips the attribute lines between the doc comment and
    `pub struct HableConstants` (the derive and `non_exhaustive`), since "directly above"
    otherwise reads no doc at all.
- **Follow-up work identified:**
  - none new. The handoff template's duplicated "## Handback" fragment in Return Criteria
    (the known anchor issue) is still in this file; left as found.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only AC4's "one true output moved 2 ulps" row, whose count fits every inside output
   moved, not one. Everything else, including the oracle's operation list, was exact enough
   to reproduce every count first time.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The note that the attribute lines sit between the struct's doc and its declaration
   would have saved one helper tweak.

3. **If you did this task again, what would you do differently?**
   — Run the full red suite in release mode; the debug `--no-fail-fast` run took about six
   minutes for a result the targeted binaries gave in seconds.
