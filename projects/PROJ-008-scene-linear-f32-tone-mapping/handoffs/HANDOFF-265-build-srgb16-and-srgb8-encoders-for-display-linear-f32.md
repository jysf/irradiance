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
  id: HANDOFF-265
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-29
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-128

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
  tokens_total: 8043727               # REAL combined count — what cost-audit reads
  estimated_usd: 6.49              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 30
  branch: feat/spec-128-srgb-f32-encoders
  pr: 528
  completed_at: 2026-12-29               # YYYY-MM-DD
  notes: "A FLOOR measured over transcript 81eda359-4e3e-48de-b956-55bf7d191d64.jsonl (the session id in this session's tool-results and tasks paths) after the PR was opened, before the handback commit: 49 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 98, cache-creation 157,163 (all 1-hour), cache-read 7,846,672, output 39,794, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit and push come after. Determinism hashes recorded on macOS arm64; the x86_64 CI leg checks them."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-29
---

# HANDOFF-265: Build SPEC-128, sRGB16 and sRGB8 encoders for display-linear f32

## Delegation Summary

`claude-opus-5` (acting as `architect`, the STAGE-039 orchestrating session) hands `SPEC-128`
to `claude-opus-5` (acting as `implementer`, a separate Claude Code session in its own worktree)
for the **build** cycle. The task is to add `tone::encode_srgb16_from_f32_into` and
`tone::encode_srgb8_from_f32_into`, a private quantiser and one `Error` variant, in the shape
`DEC-105` fixes. Nothing that exists today may change.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/brief.md`. The brief
  and the stage call this spec "SPEC-102". Read that as SPEC-128; the stage's "Spec IDs" note
  explains why.
- **Stage:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/stages/STAGE-039-tone-map-core.md`
- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-128-srgb16-and-srgb8-encoders-for-display-linear-f32.md`.
  The contract is its rule, the design probe, AC1 to AC10, the failing tests, the rule-clause
  map, the distinguishing fixtures M1 to M10 and the moved assertions.
- **Decision:** `./decisions/DEC-105-the-display-linear-f32-srgb-encoders-quantise-to-u16-round-half-up-in-f64-clamp-to-0-1-and-refuse-non-finite-input.md`
  (proposed; it is accepted at ship).
- **Build prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-128-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 5's measured
  toolchain table.

### Decisions that apply

- `DEC-105`, the rule itself:
  - length first, then non-finite input at the lowest index, with nothing written before
    both checks pass;
  - `x <= 0 → 0`, `x >= 1 → 65535`, otherwise `(f64::from(x) * 65535.0 + 0.5) as u16`;
  - both encoders look `q` up in the existing tables;
  - one new `CallerError` variant, `NonFiniteSrgbEncodeInput { index }`;
  - `TONE_MAP_VERSION` now names the quantiser too, and stays `"1"`.
- `DEC-089` (the tone map whose output this encodes, and the refusal shape to copy);
  `DEC-018` (`u16` full scale, round half up); `DEC-025` (the committed tables, which do not
  change); `DEC-016` (writes a caller-owned buffer); `DEC-051` (every new `Error` variant gets
  a `kind` row in the wildcard-free match); `DEC-009` (a red-proof needs a negative control);
  `DEC-021` (the in-process oracle red-proof shape).

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: the failing tests land first,
  against stubs, and are seen red. The oracle's red-proof runs the designed mutants in-process.
- `no-panics-on-untrusted-input`: no indexing (`clippy::indexing_slicing` is deny) and no
  `unwrap`. The AC6 sweep is the fuzz substitute.
- `provenance-recorded-per-algorithm`: one ledger row, class 1, our own arithmetic, with no
  implementation read.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty, and no dev-dep is
  needed.
- `one-spec-per-pr`, `library-not-application`.

### Prior related work

- `SPEC-101` (shipped, PR 524): `tone_map_f32_into`, its refusal tests, its oracle and its
  hashes are the shapes to copy. Its build handback notes two things that apply here:
  - `Error` has no `PartialEq`, so assert with `matches!`-style helpers.
  - The `error_kind` row lands with the stub variant, so that test is green at the
    tests-first commit. That is expected; say so in the handback.
- `SPEC-019` (the tables and `tests/tone_oracle.rs`, unchanged here).
- `tests/support/tone_map_sweep.rs`, reused for AC6, AC7 and AC8.

## Expected Deliverables

- Every failing test in SPEC-128's `## Failing Tests` passes. The moved assertions are edited
  as listed there, and no other existing expected value changes (AC9).
- The two public functions, the private quantiser, the `Error` variant with its `Display` and
  `kind` rows, the rustdoc contract (AC10), the module-doc and `TONE_MAP_VERSION` doc moves,
  four determinism hashes recorded on arm64, the determinism and provenance doc rows, and the
  CHANGELOG entry.
- A PR against `main` from branch `feat/spec-128-srgb-f32-encoders`. Its description lists
  this handoff, the spec, the stage, the project, `DEC-105` and the decisions above, "new
  DEC: none (DEC-105 was proposed at design)", the provenance row, and the oracle layer with
  its red-proof counts.
- The gates, run and named in the handback:
  - `just test` (never `just test --all-features`; the recipe already passes it);
  - `just lint`, `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
  - `just doc-check`, plus stable 1.101 `cargo doc` with `-D warnings`. CI's rustdoc is
    newer than the local nightly `doc-check` uses: PR 523 went red on CI over an ambiguous
    intra-doc link that `doc-check` passed;
  - `just wasm-check`, `just msrv`, `just validate`;
  - `just semver-check-offline 0.3.1 patch` if that baseline is cached. If it is not, say so
    and do not download it.

## Out of Scope

- Hable (`SPEC-127`) and its follow-ups `SPEC-101/FU-2` and `FU-3`. That includes the source
  scan's path forms: leave the scan's token list alone.
- A public quantiser, or an in-place or fused tone-map-and-encode entry (`DEC-105` open
  questions).
- Any change to an existing `tone` function, the committed tables, `tests/tone_oracle.rs`,
  `tone_map_f32_into`, `develop_into`, any existing determinism hash or `DEC-018`.
- Threading, SIMD or a fuzz target.
- Renaming "SPEC-102" in the brief, the stage or SPEC-101.
- `PROJ-007`'s files and the open review PR 507.

## Watch-outs (read before the first edit)

- Write the tests first, against stubs that compile but are wrong: for example, return
  `Ok(())` and write nothing, and make the quantiser return 0. Run them, keep the red output
  for the handback, and commit them alone before implementing.
- Write rule 2 in exactly the given order. Use `x <= 0.0` and `x >= 1.0`; NaN is refused
  before the loop. Scan with `src.iter().position(|v| !v.is_finite())` before any write, and
  write with a `zip`.
- The red-proof test asserts the exact mutant counts on the boundary sweep: truncation
  98,303, `· 65536` 98,812 and `f32` 32,768, out of 196,605 points. Build the boundary sweep
  exactly as AC4 writes it, or the counts move. If a count still differs, report it as a
  finding. Do not edit the spec's number.
- M4 (negatives not clamped) cannot fail, because Rust's `as` saturates. The spec says so. Do
  not invent a test for it.
- Record the determinism constants once, on this arm64 Mac. The x86_64 CI leg checks them.
  Say so in the handback. A disagreement on CI is a finding, not a re-record.
- Measure any number you write into a doc. The rustdoc states no GPU tolerance
  (`SPEC-101/FU-1`).
- Commit message bodies must be plain prose, with no code tokens such as attribute syntax,
  arrows or double-dash flags, or the push is rejected. Reword rather than retry. Use
  `/usr/bin/git`, not `rtk git`, and stage explicit paths.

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

### Execution notes

- **Branch / PR:** `feat/spec-128-srgb-f32-encoders`, https://github.com/jysf/irradiance/pull/528
- **Completed at:** 2026-12-29
- **All acceptance criteria met?** yes. AC1 to AC10 are covered by the tests the spec lists, and all of them pass locally.
- **Commits:** `78a7a39` has the stubs and every failing test, committed alone. `4136c33` is the implementation and rustdoc. `fad28f5` has the determinism and provenance rows and the CHANGELOG entry. `853ce3f` records the four hashes on macOS arm64. `489716a` advances the cycle to verify. The handback commit follows.
- **Red at the tests-first commit (against the stubs).** 14 tests failed:
  - in the unit tests: `quantise_unit_f32_pins_the_anchors` (`x = 1e0` gave 0, not 65535) and `quantise_unit_f32_matches_the_integer_oracle_on_the_boundary_sweep` (failed at `0x37000081`);
  - in `tests/determinism.rs`: `srgb_f32_encode_hash_matches_committed` and `srgb_f32_encode_determinism_red_proof` (the placeholder constants);
  - in `tests/srgb_f32_encode.rs`: `anchors_encode_through_the_tables`, `to_linear_f32_output_encodes_like_the_u16_encoders`, `out_of_range_finite_input_clamps`, `encoders_match_the_integer_oracle`, `refusals_come_in_rule_order`, `non_finite_input_names_the_lowest_bad_index`, `nothing_is_written_on_any_refusal`, `every_sign_and_exponent_never_panics`, `slices_give_bit_identical_output` and `rustdoc_states_the_contract`.

  Three tests were green by construction at that commit, as SPEC-101's build handback predicted. The `error_kind` row landed with the stub variant. `the_oracle_is_red_on_each_designed_fault` computes its mutants in the test. `empty_buffers_are_ok` matches what a stub returning `Ok` does.
- **Red-proof counts on the 196,605-point boundary sweep.** They match the spec exactly: M1 truncation 98,303, M2 · 65536 98,812, M3 `f32` 32,768. The reference copy of the rule gives 0 (the negative control), and one element moved by 1 gives exactly 1.
- **Determinism hashes, recorded on macOS arm64 (aarch64).** The x86_64 CI leg checks them:
  - (a) 16-bit: `0x1531_b9c0_2adf_7ad1`
  - (a) 8-bit: `0x9f68_f4f5_216f_ba96`
  - (b) 16-bit: `0x283a_3ed0_257d_e5cc`
  - (b) 8-bit: `0xb8bc_314e_4d2a_4b95`

  On the hashed inputs, the truncation mutant differs on 307 samples of input (a) and 462 of input (b).
- **Gates, run locally on arm64, all exit 0:**
  - `just test`: 1,330 passed, 0 failed, 1 ignored, with the Tier-B corpus at `$IRRADIANCE_CORPUS_DIR`;
  - `just lint`, `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
  - `just doc-check`, plus stable 1.101.0 `cargo doc` with `-D warnings`;
  - `just wasm-check`, `just msrv`, `just validate`;
  - `just semver-check-offline 0.3.1 patch`: 229 pass, with the baseline cached.

  `[dependencies]` is unchanged, the source scan's token list was not touched, and no existing hash, table or tone function changed.

### Cost self-report

- **Tokens (total):** 8,043,727. This is a floor, measured before the handback commit.
- **Estimated USD:** 6.49
- **Duration (minutes):** about 30
- **Source of the number:** the session transcript `81eda359-4e3e-48de-b956-55bf7d191d64.jsonl` (`basis: transcript`). Each `message.id` was counted once, at its largest `output_tokens`. There were no subagents.

### Drift and new artifacts

- **New decisions emitted:** none. DEC-105 was proposed at design and stays proposed until ship.
- **Deviations from spec:**
  - AC8 says "AC7's input (a)", but `tone_map_input()` is built in `tests/determinism.rs`, which `tests/srgb_f32_encode.rs` cannot reach without copying the colour fixture.
    - `slices_give_bit_identical_output` in `tests/srgb_f32_encode.rs` therefore uses the SPEC-101 sweep's finite values (the second half of input (a)), reversed and appended, plus a ramp across `[-0.5, 1.5]`. It also keeps the relative-index refusal check.
    - One extra test, `srgb_f32_encode_is_slice_invariant_on_the_hash_input` in `tests/determinism.rs`, checks AC8 on input (a) exactly, with splits at every 4,096th index and every index of the first 64, for both encoders.
  - One test fix landed after the tests-first commit, in `4136c33`. `every_sign_and_exponent_never_panics` called the integer oracle before its finite check, and the oracle underflowed on NaN, whose exponent field is 255. The call now sits inside the finite branch. The stubs had failed that test earlier, on its first finite assertion, so it was red for the right reason either way.
  - The `error_kind` count assertion moved from 90 to 91, and the `CallerError` bucket from 24 to 25. This is the moved assertion the spec lists.
- **Follow-up work identified:** none new.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only AC8's "input (a)", because it lives in a different test binary from the test that is meant to check it. The spec could have placed that check in `tests/determinism.rs`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. One small note: `cargo +1.101` does not work here, because `cargo` is not the rustup proxy. `rustup run stable cargo doc` is the working form, and stable is 1.101.0.

3. **If you did this task again, what would you do differently?**
   — I would write the oracle helpers to return `Option` on non-finite input, so the sweep test cannot misuse them, and I would start the long `just test` run in the background earlier.
