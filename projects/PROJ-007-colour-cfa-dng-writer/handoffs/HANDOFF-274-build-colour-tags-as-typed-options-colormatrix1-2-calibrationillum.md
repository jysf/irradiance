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
  id: HANDOFF-274
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6     # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-31
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-103

project:
  id: PROJ-007
  stage: STAGE-035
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
  tokens_total: 6317790               # REAL combined count — what cost-audit reads
  estimated_usd: 6.11              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 24
  branch: feat/spec-103-colour-tags
  pr: https://github.com/jysf/irradiance/pull/553
  completed_at: 2026-12-31               # YYYY-MM-DD
  notes: "Floor: transcript summed while the session was live, plus one compaction call. Priced per component at the claude-opus-5-6 rates HANDOFF-214 records."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-274: The remaining colour tags as typed options, so that a re-wrapped colour DNG develops like its source

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `SPEC-103` to a cold session (acting as
implementer) for the **`build`** cycle. The DNG writer gains the ten remaining colour tags
as typed options, so that a re-wrapped colour DNG develops like its source. There is no new
error reason, and a write that gives none of the ten stays byte-identical to `main`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-007-colour-cfa-dng-writer/brief.md`.
- **Stage:** `./projects/PROJ-007-colour-cfa-dng-writer/stages/STAGE-035-cfa-plane-core.md`.
- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-103-colour-tags-as-typed-options-colormatrix1-2-calibrationillum.md`.
  Design, Implementation Context, AC1 to AC10, Failing Tests and the rule-clause map are
  the contract.
- **Decision:** `./decisions/DEC-109-the-writer-takes-the-full-dual-illuminant-colour-set-checks-shape-only-and-writes-no-raw-digest.md`
  (proposed).
- **The shipped sibling:** SPEC-102 in `specs/done/`, and its handback in HANDOFF-214.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` §5 and §6.

### Decisions that apply

- `DEC-109`: the fields, the checks, what is deliberately not checked, and the one place
  where develops may differ.
- `DEC-090`: the CFA writer these options extend (items 2, 5 and 6).
- `DEC-078` §7: the reader's shape rules, which the writer mirrors or is stricter than.
- `DEC-076`: what the develop does with each tag, including the signature rule.
- `DEC-073` and `DEC-075` §9: the framing table, and no allocation.
- `DEC-081` §2: an empty string writes an empty tag.
- `DEC-099`: the version tags, unchanged here.

### Constraints that apply

- `no-panics-on-untrusted-input`: checked arithmetic for colours × colours and × 3.
- `oracle-must-be-shown-red`: the red-proofs of AC6 and AC7, negative controls first.
- `test-before-implementation`: see each Failing Test fail against `main` first.
- `provenance-recorded-per-algorithm`: one ledger row, class 1.

### Watch-outs found at design

- **The develop cannot see everything.** It is unchanged when both signatures are missing,
  and `AnalogBalance` is 1, 1, 1 wherever a held file has it. Only the round trip and the
  synthetic D1 cover those.
- **`FullActiveArea` is not equal on two files.** The 5D3 and the D300S differ from their
  source in the outermost 3 rows and columns. That is expected (DEC-109 item 6). A
  difference anywhere else is a bug: report it, do not widen the bound.
- **If a pin misses,** dump IFD0 entry by entry against DEC-109 item 1's table and report.
  Never edit a pin.
- **New enum variants go last.** None is planned. If one is needed, put it at the end of
  `WriteInputError`, and run `just semver-check-offline 0.3.2 minor` early.
- **`-PB` files:** nothing read or derived from them goes into the repo (PATCH-008). Reach
  them through `Manifest::entry`, and run `just pb-guard`.
- **Long runs.** The develop tests read ten large files at three framings. Keep one test
  per file, and run independent test targets side by side, no more than four at a time.

## Expected Deliverables

- Code, docs and tests meeting SPEC-103's Acceptance Criteria.
- The rule-clause map's mutants, each with the test that turned red.
- AC7 per file and framing, and AC8 and AC9, run locally with the corpus, dng_validate and
  exiftool. The handback gives the results.
- `CHANGELOG.md` and one `docs/provenance-ledger.md` row.
- A PR against `main` from `feat/spec-103-colour-tags`, referencing HANDOFF-274, SPEC-103,
  STAGE-035, PROJ-007, DEC-109, DEC-090, DEC-078, DEC-076, DEC-073, DEC-075, DEC-081 and
  DEC-099.

## Out of Scope

- `AsShotWhiteXY`, any raw digest, and `RawDataUniqueID`.
- Checking illuminant pairs, matrix inverses or the D50 rule.
- The rendering and profile tags (SPEC-104), and a public from-sensor builder (SPEC-105).
- Any change to the reader, the develop or `DEVELOP_VERSION`.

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

- **Branch / PR:** `feat/spec-103-colour-tags`, https://github.com/jysf/irradiance/pull/553
- **Completed at:** 2026-12-31
- **All acceptance criteria met?** Yes, on arm64. The x86_64 leg is CI's.

**Pins.** D1, D2 and D3 matched the first time and were not edited: `c56b68593fe41b6a9c0eb660c0959aaf` (1,592 bytes),
`c5a4771dc0b1a4b1fa93ce5525bfc686` (904) and `2b9e5549293d80a4dd3e0b83a43acd0a` (932). Every older pin still holds.

**Red first.** Against `main`, `dng_write_colour` failed to compile, only for the missing fields. On a stub with the fields and no behaviour, 8 of its 9 tests were red, as were
`ac2_every_tag_at_once_stays_in_ascending_order`, `fuzz_seeds_reach_their_named_outcome`, `ac10_full_colour_write_allocates_nothing`, the ten per-file AC7 tests, the AC7
`ColorMatrix2` red-proof, AC8 and AC9. Three were green on the stub: `ac10_colour_write_is_deterministic`, which pins an inherited property, and two tests of test-only logic
(`ac7_edge_comparison_red_proof` and `ac7_every_held_file_has_a_test`).

**AC6 red-proof.** Leaving one tag out of D1 changes 265 to 277 of its 420 samples, for each of the ten tags. Swapping a pair changes 268 to 274. Dropping both signatures changes
none, as the spec says.

**AC7 and AC8.** Ten files, none skipped. The develop columns compare with the source (plane cut the same way). The dng_validate 1.7.1 columns were judged on output:
"4" is exactly the four padding warnings, "0" is no complaint.

| File | Develop `FullSensor` | Develop `FullActiveArea` | Develop `StandardCrop` | Validate `FullSensor` | Validate `FullActiveArea` | Validate `StandardCrop` |
|---|---|---|---|---|---|---|
| `CANON-EOS-5D-MARK-III/5G4A9394.DNG` | equal | edge only: 33,402 of 22,430,520 pixels | equal | 4 | 4 | 0 |
| `NIKON-D300S/_DSC4615.DNG` | equal | edge only: 7,201 of 12,389,760 pixels | equal | 4 | 4 | 0 |
| `GOOGLE-PIXEL-3A/IMG_20190918_164153.dng` | equal | equal | equal | 4 | 4 | 0 |
| `GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng` | equal | equal | equal | 4 | 4 | 0 |
| `GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng` | equal | equal | equal | 4 | 4 | 0 |
| `LEICA-M10/f5381888.dng` | equal | equal | equal | 4 | 4 | 0 |
| `LEICA-Q2/L1000750.DNG` | equal | equal | equal | 4 | 4 | 0 |
| `LEICA-M11-PB/leica_m11_01.dng` | equal | equal | equal | 4 | 4 | 0 |
| `LEICA-Q3-PB/leica_q3_01.dng` | equal | equal | equal | 4 | 4 | 0 |
| `LEICA-SL3-PB/leica_sl3_01.dng` | equal | equal | equal | 4 | 4 | 0 |

The two edge differences lie at most 2 pixels in from an edge, so within the outermost 3 rows and columns that DEC-109 item 6 allows. Both files equal their source when its plane is
cut. The round trip and every colour field are equal for all ten. Without `ColorMatrix2`, the 5D Mark III differs in 22,117,688 of 22,118,400 pixels.
The synthetic files: D1 gives 4, D2 gives 0, D3 gives 4. D2 without its second illuminant draws the illuminant-pair warning and fails both bars.

**AC9.** exiftool reads all ten tags back.

**Mutants.** 76 run plus an unmutated control, which stayed green. 75 killed, 1 survived: the equivalent one the spec predicted. The eleven "tag dropped" mutants
did not compile at first; I corrected them and ran them again. "Most" means at least eight tests, among them the ones named.

| Mutant | Turned red |
|---|---|
| Order: seven single moves or swaps among the new checks (forward matrices before signatures, `AnalogBalance` late, `ColorMatrix2` late, calibrations or signatures swapped, signatures early, `ForwardMatrix2` after the orientation), and mono illuminants before `AsShotNeutral` | `ac5_colour_checks_run_in_tag_order` |
| Order: values before the count | the same, `ac6_new_checks_run_in_order` |
| Order: mono refusal after the orientation | the same two, `checks_run_in_the_documented_order` |
| Without a CFA: each of the ten tags not refused; `Some(0)` or an empty string treated as not given | `ac5_colour_checks_run_in_tag_order`, `ac5_every_colour_refusal_is_typed`, `ac10_full_colour_write_allocates_nothing` |
| Count: calibrations 3, forward matrices 3, `AnalogBalance` 1 | most, with `ac2_colour_tags_match_the_table` and `ac5_every_colour_refusal_is_typed` |
| Count: no check | `ac5_colour_checks_run_in_tag_order`, `ac5_every_colour_refusal_is_typed`, `ac10_full_colour_write_allocates_nothing`, `fuzz_seeds_reach_their_named_outcome`, three SPEC-102 tests |
| Count: fixed at 9 and 3 | none: equivalent |
| `AnalogBalance`: zero numerator, negative over negative, or anything but a zero denominator accepted | `ac5_every_colour_refusal_is_typed` and others |
| Matrix: negative denominator or zero numerator refused | `ac5_shape_only_inputs_still_write` and others |
| Matrix: zero denominator accepted | `ac5_colour_checks_run_in_tag_order`, `ac5_every_colour_refusal_is_typed` and others |
| Signature: non-ASCII or 1,025 bytes accepted | `ac5_every_colour_refusal_is_typed`, `ac10_full_colour_write_allocates_nothing` (non-ASCII: two more) |
| Signature: empty refused | `ac3_pre_registered_colour_bytes`, `ac4_full_set_round_trips`, `ac5_shape_only_inputs_still_write`, `fuzz_seeds_reach_their_named_outcome` |
| Type: wrong for any matrix, `AnalogBalance` or illuminant; signature without its NUL | `ac2_colour_tags_match_the_table`, `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_colour_bytes` |
| Place: 50778 after 50829, 50931 before 50829, 50964 after 51008 | `ac2_every_tag_at_once_stays_in_ascending_order`, `ac2_colour_tags_match_the_table`, `ac3_pre_registered_colour_bytes` |
| Own tag: any pair swapped, or `ForwardMatrix2` written from the first | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_colour_bytes`, `ac4_full_set_round_trips`, `ac5_shape_only_inputs_still_write`; all but the signature swap also `ac6_synthetic_develop_equals_a_hand_built_sensor` |
| Tag dropped: each of the ten, and both signatures | all three AC2 tests, `ac3_pre_registered_colour_bytes`, `ac4_full_set_round_trips`, `ac5_shape_only_inputs_still_write`, `ac6_synthetic_develop_equals_a_hand_built_sensor` |
| `AnalogBalance` 1, 1, 1 written by default | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_colour_bytes`, `ac5_shape_only_inputs_still_write`, five SPEC-102 tests |
| Shape only: equal illuminants, illuminant 0, `ColorMatrix2` without illuminants, or an all-zero matrix refused | `ac5_shape_only_inputs_still_write` |
| Digest 50972 or 51111 written | `ac2_colour_tags_match_the_table`, `ac2_every_tag_at_once_stays_in_ascending_order`, `ac3_pre_registered_colour_bytes`, two SPEC-102 tests |
| Edge comparison: ignored at every framing, ignored when nothing was cut, 2 rows, 4 rows | `ac7_edge_comparison_red_proof` |

**Gates.** All of `just test`'s binaries with the corpus set, split over three workers: 1,412 passed, 0 failed, 1 ignored, plus 8 doctests and the allocation tests in a debug build. The SDK stage
and colour cross-checks of earlier specs skipped by name, because their local output folders are not set. These also passed: `just fmt-check`, `just lint-ci`, `just lint-fuzz`, `just doc-check`,
`just wasm-check`, `just msrv`, `just validate`, `just pb-guard`, `just cost-audit`, `just gate-audit`, `just name-length-check`, `just decisions-index`, `just lint-no-allow` and
`just semver-check-offline 0.3.2 minor`. The `dng_write` fuzz target ran 1,887,157 inputs in 61 seconds, clean.
`just lint-ci` failed twice after the full run, on two style lints in the two new test files. I fixed both and ran those two files again, in full; the library did not change.

### Cost self-report

- **Tokens (total):** 6,317,790 (floor)
- **Estimated USD:** 6.11
- **Duration (minutes):** 24
- **Source of the number:** this session's transcript, one count per message id, plus the one context-compaction call, which is logged in a separate file. Taken while the session was live.
  Priced at the `claude-opus-5-6` rates HANDOFF-214 records: 4 in, 8 for 1-hour cache writes, 0.20 for cache reads, 20 out, per million.

### Drift and new artifacts

- **New decisions emitted:** none. `DEC-109` was proposed at design.
- **Deviations from spec:**
  - The held-file and dng_validate helpers moved from `tests/dng_write_cfa_corpus.rs` to `tests/support/held_colour.rs`, so that both corpus tests share them. No test body or assertion
    there changed.
  - The README's Bayer example and its compiled copy in `tests/readme_examples.rs` now show the new fields.
  - The two existing string checks in the writer now share one helper with the signatures. Their behaviour is the same.
- **Follow-up work identified:** `docs/future-plans.md` still mentions only SPEC-102. I left it for the ship cycle.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocked. The spec says dng_validate exits 0 on an Error line, but SPEC-102's test sees a nonzero exit for C2 without `ColorMatrix1`, so the exit code depends on the error.
   Judging on output, as the spec asks, avoids the question.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run `just lint-ci` before the full suite. CI's clippy is newer than the local one and found two lints late.
