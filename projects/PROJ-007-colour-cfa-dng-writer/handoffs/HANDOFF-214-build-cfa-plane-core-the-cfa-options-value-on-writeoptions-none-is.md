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
  id: HANDOFF-214
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-28
  status: completed                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-102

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
  tokens_total: 8872395               # REAL combined count — what cost-audit reads
  estimated_usd: 7.15              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 34
  branch: feat/spec-102-cfa-plane-core
  pr: https://github.com/jysf/irradiance/pull/543
  completed_at: 2026-12-31               # YYYY-MM-DD
  notes: "Floor: transcript summed while the session was live, plus one compaction call. Priced at list rates; cache reads at 0.20 per million, 1-hour cache writes at 8."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-214: CFA plane core: a 2×2 Bayer CFA plane with `ColorMatrix1` and `AsShotNeutral`, written as tags at every framing

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-102` to a cold `claude-opus-5` session
(acting as implementer) for the **`build`** cycle. The public writer learns to write a 2×2
Bayer CFA plane:
- a borrowed `CfaPattern` on `WriteOptions`;
- `ColorMatrix1` (required with a CFA), `AsShotNeutral`, and an exact `RATIONAL`
  `BlackLevel`;
- the phase kept across every cut;
- `FixBadPixelsConstant` refused under an odd-origin CFA cut.

A write with no CFA stays byte-identical to `main` at the build's base.

**Refreshed 2026-12-31** with the spec, for what landed since the design. Read the spec's
"Refreshed" note first.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-007-colour-cfa-dng-writer/brief.md`.
- **Stage:** `./projects/PROJ-007-colour-cfa-dng-writer/stages/STAGE-035-cfa-plane-core.md`.
- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-102-cfa-plane-core-the-cfa-options-value-on-writeoptions-none-is.md`.
  The contract is Design §1 to §7, the Implementation Context, AC1 to AC11, the Failing
  Tests and the rule-clause map.
- **Decision:** `./decisions/DEC-090-the-writer-takes-a-borrowed-cfa-pattern-and-colormatrix1-and-keeps-the-cfa-phase-across-a-cut.md`
  (proposed). Items 1 to 8 are the contract for the code and the docs.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` §5 and §6.

### Decisions that apply

- `DEC-090`: this spec's decision. It covers the API, the tag table, the stage's accepted
  patterns, the phase and the odd-origin list-1 rule, the check order, the dng_validate
  bar, the dropped tags and the camera-name note.
- `DEC-075`:
  - §1 (the layout, unchanged);
  - §3 (versions, amended by `DEC-099`);
  - §5 (list 1 under a cut, amended by DEC-090 item 4; see its dated line);
  - §9 (no allocation).
- `DEC-073`: the framing table; the crop at the whole-area framings is the whole active
  area.
- `DEC-040`: `CFAPattern` and the level repeat are indexed from the `ActiveArea` origin.
- `DEC-078` §7: the reader's shape rules, which the writer mirrors or is stricter than.
- `DEC-080`: the writer's error payload types compile in every build.
- `DEC-086`: the SDK reads `BayerPhase` from the stored plane's origin (why item 4
  exists).
- `DEC-099`: the version tags follow the opcodes, for CFA writes too, and every list is
  walked at every framing. `walk_list` takes list 1's allow-list as an argument, so
  DEC-090 item 4 is one argument at one call site.
- `DEC-069` §6 and `DEC-003`: dng_validate and tier-B files stay local, and tests skip by
  name.

### Constraints that apply

- `no-panics-on-untrusted-input`: `u32::try_from` for every rational written as `RATIONAL`
  and checked arithmetic for rows × cols; the new checks read slices with `.get`.
- `oracle-must-be-shown-red`: AC5's two mutant files, AC9's two patched copies, and the
  negative controls first.
- `test-before-implementation`: write the Failing Tests first and see each fail against
  `main`. The mono pins (AC1) are recorded on `main` in the first commit.
- `provenance-recorded-per-algorithm`: one ledger row (class 1).
- `no-new-top-level-deps-without-decision`: none is needed.

### Prior related work

- SPEC-061 (HANDOFF-175 and HANDOFF-190, the mono writer), SPEC-081 (metadata), SPEC-082 (HANDOFF-193, the preview, and
  the pin-before-edit lesson) and SPEC-094 (follow-ups): `tests/dng_write.rs`,
  `tests/dng_write_corpus.rs`, `tests/support/dng_write_oracle.rs`,
  `tests/support/dng_write_fuzz.rs`.
- SPEC-118 (HANDOFF-238 is its verify): the version rule and its tests in
  `tests/dng_write.rs`, and `dng_write_fuzz::version_rule`.
- SPEC-098 / DEC-086: the `BayerPhase` measurement behind item 4.

### Facts the design probe measured (2026-11-28 at e450c8f, again 2026-12-31 at 95fbf89)

- **All the numbers are in the spec's Implementation Context:**
  - the minimal tag set;
  - the padding rule (an inset of 2 is clean, 1 is not);
  - the ten held files' geometry, patterns and level forms;
  - the dng_validate result per file and framing;
  - the three pre-registered MD5s;
  - the phase oracle with its mutants.
- **The pins come from an independent builder** that reproduces the mono pin
  `fb81830e8abeee795eb1c5ecb660209f` byte for byte. If C1, C2 or C3 misses, dump IFD0 entry
  by entry against DEC-090 item 2's table (type, count, value, out-of-line offset) and
  report. Never edit a pin.
- **dng_validate:** `IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate`.
  It is outside the repo, so never commit it or its outputs.
- **Corpus:** `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`.
  **Never copy any `-PB` file, re-wrap or SDK output into the repo, a fixture, a seed or
  CI.** Since PATCH-008 that covers values too: no MD5, level or count from a `-PB` file
  goes into the code or tests. Reach the files through `Manifest::entry`, and run
  `just pb-guard`.
- **wasm:** `scripts/wasm-check.sh` already builds the library with `--features write`, so
  it needs no change.

### Watch-outs found at design

- `tests/error_kind.rs::every_variant_classified` enumerates `Error`, so it must gain
  `UnsupportedCfaForWriting`. Its counts move from 91 to 92 variants and from 31 to 32
  `Unsupported`; recount if another spec adds a variant first.
- The module docs' first line says "The mono `u16` DNG writer". Reword it, and update the
  checks-order paragraph to DEC-090 item 5's sequence.
- `RATIONAL` values come from `Rational { num: i32, den: i32 }`. Check positivity before
  converting, and never use `as`.
- With `cfa: None` the new code must emit nothing. The new slots stay `None` and
  Photometric stays 34892. AC1's pins are the proof.

## Expected Deliverables

- Code and docs implementing SPEC-102's Acceptance Criteria (Design §1 to §7), including
  the module docs' "Tags not written" and "Camera name" paragraphs (DEC-090 items 7 and 8).
- Every Failing Test written first and seen failing against `main`, then passing.
- The rule-clause map's mutants, each with the test that turned red (the order mutants
  first). The one equivalent mutant is named as such.
- AC9 run locally with `IRRADIANCE_DNG_VALIDATE` set, and AC10 with exiftool and dnglab,
  with the per-file results in the handback.
- `CHANGELOG.md` `[Unreleased]` Added: the CFA writer core, the four fields, `CfaPattern`,
  the new reasons and variant, and the odd-origin list-1 refusal.
- `docs/provenance-ledger.md`: one row.
- A PR against `main` from branch `feat/spec-102-cfa-plane-core`, referencing HANDOFF-214,
  SPEC-102, STAGE-035, PROJ-007, DEC-090, DEC-075, DEC-073, DEC-040, DEC-078, DEC-080 and
  DEC-099.

## Out of Scope

- Non-Bayer patterns, other plane colours, `CFALayout` other than 1 (STAGE-036).
- Every other colour tag, develop equality and the digest (SPEC-103).
- The rendering and profile tags and `LinearizationTable` (SPEC-104).
- A public from-sensor builder (SPEC-105).
- Compression, tiles (STAGE-037).
- Rewriting `CFAPattern`, `BayerPhase` or any opcode list, and insetting the crop.
- Any change to the reader, the develop or `DEVELOP_VERSION`.
- Committing, copying or redistributing any `-PB` file, written re-wrap or dng_validate
  output.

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

- **Branch / PR:** `feat/spec-102-cfa-plane-core`, https://github.com/jysf/irradiance/pull/543
- **Completed at:** 2026-12-31
- **All acceptance criteria met?** Yes, on arm64. The x86_64 leg is CI's.

**Pins.** C1, C2 and C3 matched the first time and were not edited: `91840a53f769dd4e9990ca43a74835e5` (1,064 bytes),
`f8ac9a705dc55defa1fccfd4226afbce` (772) and `fdb344a1b5b48e059837e338a3f1bc18` (716). Every mono pin recorded on `main` in the first commit still holds: 12 synthetic,
18 held re-wraps and the 3 older pins.

**Red first.** All six test binaries failed to compile against `main`, only for the missing API. To see the tests fail one by one, I then ran them on a stub with the new API and
no behaviour. Red there: 9 of the 11 tests `dng_write_cfa` had then, all 4 in `dng_write_cfa_corpus`, `ac11_cfa_write_allocates_nothing`,
`checks_run_in_the_documented_order` and `fuzz_seeds_reach_their_named_outcome`. Two were green on the stub: `ac7_older_opcode_checks_win_at_an_odd_origin` and
`ac2_cfa_write_follows_the_version_rule`. They pin rules the CFA path inherits. The second then gained a Photometric 32803 assertion; both kill mutants below.

**AC8.** All ten held colour files round-trip at all three framings. At `FullSensor`, seven demosaic equal to their source. The other three (Q2, Q3-PB, SL3-PB) are refused by the
demosaic exactly as their source is: `UnsupportedRequiredOpcode { list: 1, id: 4 }`.

**AC9, dng_validate 1.7.1.** "4" is exactly the four padding warnings of DEC-090 item 6; "0" is no complaint.

| File | `FullSensor` | `FullActiveArea` | `StandardCrop` |
|---|---|---|---|
| `CANON-EOS-5D-MARK-III/5G4A9394.DNG` | 4 | 4 | 0 |
| `NIKON-D300S/_DSC4615.DNG` | 4 | 4 | 0 |
| `GOOGLE-PIXEL-3A/IMG_20190918_164153.dng` | 4 | 4 | 0 |
| `GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng` | 4 | 4 | 0 |
| `GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng` | 4 | 4 | 0 |
| `LEICA-M10/f5381888.dng` | 4 | 4 | 0 |
| `LEICA-Q2/L1000750.DNG` | 4 | 4 | 0 |
| `LEICA-M11-PB/leica_m11_01.dng` | 4 | 4 | 0 |
| `LEICA-Q3-PB/leica_q3_01.dng` | 4 | 4 | 0 |
| `LEICA-SL3-PB/leica_sl3_01.dng` | 4 | 4 | 0 |

The synthetic files: C1 gives 4, C2 gives 0, C3 gives 4. The red-proofs fail the bar as they should: C2 without `ColorMatrix1` is an Error and a nonzero exit, C2 with a whole-area crop
gives the four warnings, and C1 without `AsShotNeutral` gives a fifth.

**AC10.** exiftool reads back the CFA and colour tags, and dnglab's raw checksum equals the source's for all ten files, with no skips.

**Mutants.** 56 run, 55 killed, 1 equivalent (`ColorMatrix1` count fixed at 9, which the spec predicted). Two survived the first run and each got a test: `CFARepeatPatternDim` and
`CFAPattern` placed after Copyright, and a harness that lets any warning through at the whole-area framings. The mutants ran before the merge of `main` and before the enum reorder below;
neither changes a check or an emitted byte.

| Clause | Mutant | Turned red |
|---|---|---|
| 5 (order) | both level forms after the count; CFA and colour before the levels; colour tags after the orientation | `ac6_new_checks_run_in_order`, `checks_run_in_the_documented_order` |
| 5 (order) | level values before the count; plane colour before the pattern count; matrix or neutral values before their count | `ac6_new_checks_run_in_order` |
| 5 (order) | pattern colour before plane colour; support before shape or before pattern colour; colour count before missing; colour tags before the CFA | `ac6_new_checks_run_in_order`, `ac6_every_new_refusal_is_typed` |
| 4 (order) | odd-origin refusal before the walk, or before the version ceiling | `ac7_older_opcode_checks_win_at_an_odd_origin` |
| 1 | Photometric 32803 or `CFALayout` for a mono write | `ac1_mono_outputs_are_byte_identical_to_the_base`, `ac2_cfa_tags_match_the_table` |
| 1 | `new()` with an empty or wrong plane colour | `ac2_cfa_tags_match_the_table`, `ac3_pre_registered_cfa_bytes` and 9 more |
| 2 | wrong type for `CFAPattern` (two), `ColorMatrix1`, `AsShotNeutral` or exact `BlackLevel`; `CFAPlaneColor` or `CFALayout` left out | `ac2_cfa_tags_match_the_table`, `ac3_pre_registered_cfa_bytes` |
| 2 | 33421 and 33422 after 33432 | `ac2_every_tag_at_once_stays_in_ascending_order` (added) |
| 2 | backward version fixed at 1.1 or 1.3; `DNGVersion` fixed at 1.4 | `ac2_cfa_write_follows_the_version_rule` |
| 3 | greens in a column, `[0,0,1,2]`, or plane colours `[2,1,0]` accepted | `ac6_writer_accepts_what_demosaic_accepts`, `ac6_every_new_refusal_is_typed` |
| 3 | one phase dropped | `ac4_round_trip_every_phase_framing_and_level_form`, `ac6_writer_accepts_what_demosaic_accepts` |
| 3 | `repeat_dim` not checked | `ac6_every_new_refusal_is_typed` |
| 4 | pattern re-phased by the origin's parity | `ac5_phase_survives_an_odd_origin_cut` |
| 4 | `ActiveArea` dropped at `FullSensor` | `ac2_cfa_tags_match_the_table`, `ac3`, `ac4`, `ac5`, `ac7` |
| 4 | odd-origin rule ignored, applied to mono, at even origins or at `FullSensor`; only top or only left checked | `ac7_fix_bad_pixels_under_an_odd_origin_cut` |
| 5 | exact level: negative numerator, negative or zero denominator accepted, zero numerator refused | `ac6_every_new_refusal_is_typed` |
| 5 | matrix: zero denominator accepted, negative denominator refused; neutral: zero numerator or denominator accepted | `ac6_every_new_refusal_is_typed` |
| 5 | colour tags written on a mono file; plane colour 6 refused or 7 accepted; a check in `write_into` only | `ac6_every_new_refusal_is_typed` |
| 5 | `ColorMatrix1` count fixed at 9 | none: equivalent |
| 6 | the harness ignores warnings, or lets any warning through at the whole-area framings | `ac9_dng_validate_accepts_cfa_outputs_at_the_bar` (extended) |

**Gates.** `just test` with the corpus set: 1,398 passed, 0 failed, 1 ignored, in one run, with all 17 corpus files, exiftool and dnglab present. The three SDK cross-checks (SPEC-060, SPEC-085, SPEC-099) skipped by
name because their local output folders are not set. These also passed: `just fmt-check`, `just lint-ci`, `just lint-fuzz`, `just doc-check`, `just wasm-check`, `just validate`, `just pb-guard` (both checks, with the
local pin file), `just cost-audit`, `just gate-audit`, `just name-length-check`, `just decisions-index`, the no-allow lint, the package-targets check and `cargo check` on Rust 1.90.
The `dng_write` fuzz target ran 1,975,043 inputs in 61 seconds, clean.

`just semver-check-offline 0.3.2 minor` failed on its first run and then passed. My eight new `WriteInputError` reasons sat in the middle of the enum and renumbered 13 published variants. They
now follow the 0.3.2 ones, with a comment saying why.

### Cost self-report

- **Tokens (total):** 8,872,395 (floor)
- **Estimated USD:** 7.15
- **Duration (minutes):** 34
- **Source of the number:** this session's transcript, one count per message id, plus the one context-compaction call, which is logged in a separate file. Taken while the session was live.
  Priced at the list rates for `claude-opus-5-6`, read on 2026-12-31: 4 in, 8 for 1-hour cache writes, 0.20 for cache reads, 20 out, per million.

### Drift and new artifacts

- **New decisions emitted:** none. `DEC-090` was proposed at design.
- **Deviations from spec:**
  - The spec's level table is wrong for three files. `BlackLevel` in the Canon 5D Mark III, Pixel 3a and Pixel 4a files is `RATIONAL` with whole values, not `LONG`. The test helper picks
    the form from the file, so nothing else changed.
  - The rule-clause map says AC3 catches a tag-order mutant. It cannot, because no registered file carries Copyright. A new test does.
  - AC9's red-proofs patch the bytes of C2 and C1 and do not use the test writer.
  - `RATIONAL` values are written with `i32::to_le_bytes` after the sign check, not through `u32::try_from`. The bytes are the same, and there is no cast.
- **Changed outside the new tests:** the dng_validate and dnglab helpers moved from `tests/dng_write_corpus.rs` to `tests/support/writer_tools.rs`, and the counter in
  `tests/dng_write_alloc.rs` is now per thread so that two tests can share the binary. No existing assertion was weakened. The `Error` count went from 91 to 92, and `DEC-051` says so.
- **Follow-up work identified:** `README.md` still calls the writer monochrome. I left it for the ship cycle.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The level table's wrong types cost a comment I had to correct.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Yes: new reasons must go at the end of `WriteInputError`. The enum has no explicit discriminants, so a variant added in the middle is a breaking change even under `#[non_exhaustive]`.

3. **If you did this task again, what would you do differently?**
   — Run the semver gate right after the API stub compiles, not at the end.
