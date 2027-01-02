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
  id: HANDOFF-277
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2027-01-01
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-104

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-6           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 5461365            # REAL combined count — what cost-audit reads
  estimated_usd: 5.82              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 34
  branch: feat/spec-104-raw-image-tags
  pr: https://github.com/jysf/irradiance/pull/558
  completed_at: 2027-01-01         # YYYY-MM-DD
  notes: "Floor: transcript summed while the session was live, plus one compaction call. Priced per component at the claude-opus-5-6 rates HANDOFF-214 records."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-277: The raw-image tags the held files carry, as typed options

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `SPEC-104` to a cold session (acting as
implementer) for the **`build`** cycle. The DNG writer gains nine tags that describe the raw
image, as typed options for colour and mono planes. There are four new error reasons and one
shared public type. A write that gives none of the nine stays byte-identical to `main`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-007-colour-cfa-dng-writer/brief.md`.
- **Stage:** `./projects/PROJ-007-colour-cfa-dng-writer/stages/STAGE-035-cfa-plane-core.md`.
- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-104-rendering-and-profile-tags-the-held-files-carry-defaultscale.md`.
  Design, Implementation Context, AC1 to AC10, Failing Tests and the rule-clause map are
  the contract.
- **Decision:** `./decisions/DEC-111-the-writer-takes-nine-raw-image-tags-as-given-and-the-camera-profile-tags-become-their-own-spec.md` (proposed).
- **The shipped siblings:** SPEC-102 and SPEC-103 in `specs/done/`, and SPEC-103's build
  handback in HANDOFF-274.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` §5 and §6.

### Decisions that apply

- `DEC-111`: the fields, the checks, what is not checked, and the two special cases (the user
  crop's framing and the linearisation table).
- `DEC-081` §3 and `DEC-074`: the rule for unsigned hints, and the hints already written.
- `DEC-090` item 6 and `DEC-109` items 2 and 3: the dng_validate bar, step 4b, shape only.
- `DEC-077` §2: why the develop refuses a file with a linearisation table.
- `DEC-073` and `DEC-075` §9: the framing table, and no allocation.
- `DEC-110` item 2 (proposed, on PR 554's branch): `NoiseFunction`.

### Constraints that apply

- `no-panics-on-untrusted-input`: checked or `u64` arithmetic in the user-crop comparison.
- `oracle-must-be-shown-red`: AC7's red-proofs, negative controls first.
- `test-before-implementation`: see each Failing Test fail against `main` first.
- `provenance-recorded-per-algorithm`: one ledger row, class 1.

### Watch-outs found at design

- **`NoiseFunction` may already exist.** SPEC-132 defines the same type. Look at `main` first,
  and add it only if it is missing.
- **E1 passes a user crop that must not be written.** It is a `FullSensor` file. If E1 misses
  by one 12-byte entry and 32 bytes, that is why.
- **dng_validate misses real mistakes here**, such as a wrong noise-function count. The tier A
  refusals carry those.
- **`WriteInputError` derives `Eq`.** Do not put an `f64` in a reason.
- **New enum variants go last,** and run `just semver-check-offline 0.3.2 minor` early.
- **If a pin misses,** dump IFD0 entry by entry against DEC-111 item 2's table and report.
  Never edit a pin.
- **`-PB` files:** nothing read or derived from them goes into the repo (PATCH-008), which
  tags they carry included. Reach them through `Manifest::entry`, and run `just pb-guard`.
- **Long runs.** Keep one test per held file, and run independent test targets side by side,
  no more than four at a time.

## Expected Deliverables

- Code, docs and tests meeting SPEC-104's Acceptance Criteria.
- The rule-clause map's mutants, each with the test that turned red.
- AC7 to AC9 run locally with the corpus, dng_validate and exiftool. The handback gives the
  results per file and framing.
- `CHANGELOG.md` and one `docs/provenance-ledger.md` row.
- A PR against `main` from `feat/spec-104-raw-image-tags`, referencing HANDOFF-277, SPEC-104,
  STAGE-035, PROJ-007, DEC-111, DEC-109, DEC-090, DEC-081, DEC-077, DEC-075, DEC-074 and
  DEC-073.

## Out of Scope

- The camera-profile tags (SPEC-133), and a public from-sensor builder (SPEC-105).
- Reading `NoiseProfile` or any other of these tags into `Sensor`.
- Applying a linearisation table. Any change to the develop or `DEVELOP_VERSION`.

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

- **Branch / PR:** `feat/spec-104-raw-image-tags`, https://github.com/jysf/irradiance/pull/558
- **Completed at:** 2027-01-01
- **All acceptance criteria met?** Yes, on arm64. The x86_64 leg is CI's.

**Pins.** E1, E2 and E3 matched the first time and were not edited: `f96e19ae60246c61dd20c3ff2b8abd39` (1,780 bytes),
`f20526eaf79c93419efb62d00c95c033` (878) and `341df5aca582bb8f7536c24a3b435730` (748). Every older pin still holds.

**`NoiseFunction`.** It was not on `main`, so this build added it as DEC-110 item 2 has it, and nothing else of SPEC-132's.

**Red first.** Against `main` the new tests did not compile, only for the missing fields, type and reasons. On a stub with those and no behaviour, 7 of the 9 tests in
`dng_write_raw_tags` were red, as were `ac2_every_tag_at_once_stays_in_ascending_order` and `ac5_colour_checks_run_in_tag_order`. Two were green on the stub:
`ac6_raw_tags_do_not_change_the_develop` and `ac10_raw_tag_write_is_deterministic`, which pin inherited properties.

**AC7 and AC8.** Fourteen files, none skipped. "Equal" covers the tags read back at all three framings. The dng_validate 1.7.1 columns were judged on output:
"4" is exactly the four padding warnings, "0" is no complaint.

| File | Tags read back | Validate `FullSensor` | Validate `FullActiveArea` | Validate `StandardCrop` |
|---|---|---|---|---|
| `CANON-EOS-5D-MARK-III/5G4A9394.DNG` | equal | 4 | 4 | 0 |
| `NIKON-D300S/_DSC4615.DNG` | equal | 4 | 4 | 0 |
| `GOOGLE-PIXEL-3A/IMG_20190918_164153.dng` | equal | 4 | 4 | 0 |
| `GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng` | equal | 4 | 4 | 0 |
| `GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng` | equal | 4 | 4 | 0 |
| `LEICA-M10/f5381888.dng` | equal | 4 | 4 | 0 |
| `LEICA-Q2/L1000750.DNG` | equal | 4 | 4 | 0 |
| `LEICA-M11-PB/leica_m11_01.dng` | equal | 4 | 4 | 0 |
| `LEICA-Q3-PB/leica_q3_01.dng` | equal | 4 | 4 | 0 |
| `LEICA-SL3-PB/leica_sl3_01.dng` | equal | 4 | 4 | 0 |
| Leica Q2 Monochrom | equal | 0 | 0 | 0 |
| Pentax K-3 III Monochrome | equal | 0 | 0 | 0 |
| Leica M Monochrom | equal | 0 | 0 | 0 |
| Leica M Monochrom (Typ 246) | equal | 0 | 0 | 0 |

The pins: E1 gives 4, E2 gives 0, E3 gives 0. Red-proofs: a changed byte is reported for each of the 16 bytes tried in tag 51041 and in tag 50781, and a zero
`BestQualityScale` fails the bar.

**AC9.** exiftool 13.55 reads the tags back from E1 and E3.

**Mutants.** 50 run on a scratch copy, plus an unmutated control, which stayed green. All 50 were killed. The copy was restored and `src/dng/write.rs` compared byte for byte with it.
The develop's refusal of a linearisation table (item 7) has no writer mutant, as the map says.

| Mutant | Turned red |
|---|---|
| order: DefaultScale after BaselineExposure | `ac5_raw_tag_checks_run_in_tag_order` |
| order: noise values before count | `ac5_raw_tag_checks_run_in_tag_order` |
| order: user crop before noise profile | `ac5_raw_tag_checks_run_in_tag_order` |
| order: table check before the strings | `ac5_raw_tag_checks_run_in_tag_order` |
| order: user crop after the EXIF block | `ac5_raw_tag_checks_run_in_tag_order` |
| BayerGreenSplit written on mono | `ac5_colour_checks_run_in_tag_order`, `ac5_every_raw_tag_refusal_is_typed` |
| BayerGreenSplit Some(0) as not given | `ac5_colour_checks_run_in_tag_order`, `ac5_every_raw_tag_refusal_is_typed` |
| BayerGreenSplit after the illuminants | `ac5_colour_checks_run_in_tag_order` |
| table of 1 accepted | `ac5_every_raw_tag_refusal_is_typed`, `ac5_raw_tag_checks_run_in_tag_order` and 1 more |
| table of 65536 refused | `ac4_raw_tags_round_trip` |
| table of 65537 accepted | `ac5_every_raw_tag_refusal_is_typed` |
| zero denominator accepted (lists) | `ac5_every_raw_tag_refusal_is_typed`, `ac5_raw_tag_checks_run_in_tag_order` and 1 more |
| zero denominator accepted (singles) | `ac5_every_raw_tag_refusal_is_typed`, `ac5_raw_tag_checks_run_in_tag_order` and 2 more |
| negative part accepted (lists) | `ac5_every_raw_tag_refusal_is_typed` and 3 more |
| only the first rational checked | `ac5_every_raw_tag_refusal_is_typed`, `ac5_raw_tag_checks_run_in_tag_order` and 1 more |
| zero numerator refused (lists) | `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_every_raw_tag_refusal_is_typed`, `ac5_shape_only_inputs_still_write` and 3 more |
| zero numerator refused (singles) | `ac3_pre_registered_raw_tag_bytes`, `ac5_shape_only_inputs_still_write` and 2 more |
| 2 functions accepted with a CFA | `ac5_every_raw_tag_refusal_is_typed`, `ac5_raw_tag_checks_run_in_tag_order` and 1 more |
| 3 functions accepted on mono | `ac5_every_raw_tag_refusal_is_typed` |
| 1 function refused with a CFA | `ac2_each_option_adds_only_its_own_tag`, `ac2_every_tag_at_once_stays_in_ascending_order`, `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_every_raw_tag_refusal_is_typed`, `ac5_shape_only_inputs_still_write` and 1 more |
| infinite scale accepted | `ac5_every_raw_tag_refusal_is_typed` |
| infinite offset accepted | `ac5_every_raw_tag_refusal_is_typed` |
| zero offset refused | `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_every_raw_tag_refusal_is_typed`, `ac5_raw_tag_checks_run_in_tag_order`, `ac5_shape_only_inputs_still_write` and 3 more |
| -0.0 offset refused | `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` and 1 more |
| only the first function checked | `ac5_every_raw_tag_refusal_is_typed`, `ac5_raw_tag_checks_run_in_tag_order` and 1 more |
| index counts numbers | `ac5_every_raw_tag_refusal_is_typed`, `ac5_raw_tag_checks_run_in_tag_order` and 1 more |
| numerators compared alone | `ac5_every_raw_tag_refusal_is_typed` and 1 more |
| equal edges accepted | `ac5_every_raw_tag_refusal_is_typed` |
| past 1 accepted | `ac5_every_raw_tag_refusal_is_typed` |
| vertical axis unchecked | `ac5_every_raw_tag_refusal_is_typed` |
| horizontal axis unchecked | `ac5_every_raw_tag_refusal_is_typed` and 1 more |
| products in u32 | `ac5_shape_only_inputs_still_write` |
| user crop written at FullSensor | `ac2_each_option_adds_only_its_own_tag`, `ac2_every_tag_at_once_stays_in_ascending_order`, `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` |
| user crop written at FullActiveArea | `ac2_each_option_adds_only_its_own_tag`, `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` |
| user crop unchecked outside StandardCrop | `ac5_every_raw_tag_refusal_is_typed` |
| table as LONG | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` and 1 more |
| NoiseProfile as FLOAT | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` |
| ID as UNDEFINED | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` |
| BayerGreenSplit as SHORT | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` |
| two-entry table out of line | `ac3_pre_registered_raw_tag_bytes`, `ac5_shape_only_inputs_still_write` and 1 more |
| value left on an odd offset | `ac3_pre_registered_raw_tag_bytes` and 7 more |
| the two scales swapped | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` |
| offset before scale | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` |
| left before top | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` |
| 50712 after 50713 | `ac2_every_tag_at_once_stays_in_ascending_order`, `ac3_pre_registered_raw_tag_bytes` |
| 50738 before 50735 | `ac2_every_tag_at_once_stays_in_ascending_order` |
| 51041 before 51022 | `ac2_every_tag_at_once_stays_in_ascending_order` |
| rationals reduced | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` and 8 more |
| -0.0 written as 0.0 | `ac4_raw_tags_round_trip`, `ac5_shape_only_inputs_still_write` |
| default DefaultScale written | `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_raw_tag_bytes`, `ac5_shape_only_inputs_still_write` and 20 more |

**Gates.** `just test` with the corpus and dng_validate set: 1,491 passed, 0 failed, 1 ignored. The SDK stage and colour cross-checks of SPEC-060, SPEC-085 and SPEC-099 skipped by name,
because their local output folders are not set. These also passed: `just lint-ci`, `just lint-fuzz`, `just fmt-check`, `just doc-check`, `just wasm-check`, `just validate`, `just pb-guard`,
`just cost-audit` and `just semver-check-offline 0.3.2 minor`. `just decisions-audit --changed origin/main` names DEC-103, DEC-109 and DEC-111, as an advisory. The `dng_write` fuzz target ran
1,876,471 inputs in 61 seconds, clean.

### Cost self-report

- **Tokens (total):** 5,461,365 (floor)
- **Estimated USD:** 5.82
- **Duration (minutes):** 34
- **Source of the number:** this session's transcript, one count per message id, plus the one context-compaction call, which is logged in a separate file. Taken while the session was live.
  Priced at the `claude-opus-5-6` rates HANDOFF-214 records: 4 in, 8 for 1-hour cache writes, 0.20 for cache reads, 20 out, per million.

### Drift and new artifacts

- **New decisions emitted:** none. `DEC-111` was proposed at design.
- **Deviations from spec:**
  - `ac2_every_tag_at_once_stays_in_ascending_order` writes at `FullSensor`, where the user crop is not written. It checks eight of the nine there, and a new `StandardCrop` leg checks the ninth.
  - `Expected` gains the nine as one nested `RawTags` struct, not nine fields.
  - AC7 and AC8 share one test per held file, named `ac7_ac8_*`.
  - The existing `BlackLevel` rational check now shares one helper with the new ones. Its behaviour is the same.
- **Follow-up work identified:** none beyond SPEC-132, SPEC-133 and SPEC-105. SPEC-132 should use the `NoiseFunction` added here.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only that the ascending-order test is said to gain all nine tags, which its framing does not allow.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the mutants in the background on the scratch copy while writing the docs, and start the full suite sooner.
