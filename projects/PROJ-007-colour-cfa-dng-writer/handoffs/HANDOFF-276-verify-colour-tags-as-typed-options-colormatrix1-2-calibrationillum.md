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
  id: HANDOFF-276
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-31
  status: completed                  # pending | accepted | completed | rejected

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
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 9609795               # REAL combined count — what cost-audit reads
  estimated_usd: 5.36              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 19
  branch: verify/spec-103-colour-tags
  pr: https://github.com/jysf/irradiance/pull/555
  completed_at: 2027-01-01               # YYYY-MM-DD
  notes: "Floor: transcript summed while the session was live. Priced per component at the claude-opus-5-6 rates HANDOFF-214 records."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2027-01-01
---

# HANDOFF-276: Verify the remaining colour tags as typed options in the DNG writer

## Delegation Summary

The PROJ-007 orchestrating session (acting as `architect`) hands `SPEC-103` to a cold
session (acting as `verifier`) for the **verify** cycle. The build is PR 553, branch
`feat/spec-103-colour-tags`, head `51a92b5`. It was **open, not merged**, when this was
written, with all 28 CI checks green. Its base is `d6b9fd8` on `main`. The verify is
independent and non-negotiable (`DEC-003`). Re-derive every check from the spec, `DEC-109`
and the code at `51a92b5`. Do not take the builder's report, or this file's, as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-103-colour-tags-as-typed-options-colormatrix1-2-calibrationillum.md`
  (the design, the measurements, AC1 to AC10, the rule-clause map, the pre-approved moved
  assertions)
- **Decision:** `./decisions/DEC-109-*.md` (proposed; the ship accepts it)
- **Build handback:** HANDOFF-274. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/prompts/SPEC-103-verify.md`
- **The sibling's verify:** HANDOFF-271, for the shape of a good one.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".

### Decisions that apply

`DEC-109`, `DEC-090` (the CFA writer these options extend), `DEC-078` §7 (the reader's shape
rules), `DEC-076` (what the develop does with each tag), `DEC-073` (framings), `DEC-075` §9
(no allocation), `DEC-081` §2 (empty strings), `DEC-099` (version tags).

### Constraints that apply

`no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`.

**PATCH-008:** no value read or derived from a `-PB` file goes into anything you commit,
this handoff included. Report those three files by name and pass/fail only.

## Expected Deliverables

- A verdict on the SPEC-103 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-103`.
- A verify PR from `verify/spec-103-colour-tags`, opened as the verify prompt's step 4 says.
  It holds only the SPEC-103 handoffs, the spec's cost fields, the timeline and the verify
  prompt. Leave the build's code and tests unchanged.

### The verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The bytes, independently** (AC2, AC3). Write your own small TIFF builder or reader in a
   scratch directory, from `DEC-109` item 1's table, the spec's constants and `DEC-075`, not
   from `src/dng/write.rs`. Confirm D1, D2 and D3's MD5s and lengths, and every new tag's
   type, count, value and order. Confirm the pins in the tests are the spec's. Then compare
   your builder with the writer on random files that give random subsets of the ten options.
2. **Nothing else moves** (AC1). Compare writes from `d6b9fd8` and `51a92b5` over inputs the
   pins do not cover, mono and CFA, none of the ten given: same bytes or same error. Include
   the existing strings, because their checks now go through a helper shared with the
   signatures.
3. **Refusals and order** (AC5). Check each new refusal's kind, and that `written_len` and
   `write_into` agree. Check that each chain fixture really holds every fault at once and
   ends at the orientation check. Look for an input that panics, overflows or writes a bad
   file: `i32::MIN` in a matrix, `u32::MAX` in `AnalogBalance`, empty
   and very long slices, a 1024-byte signature, control characters and NUL in a signature.
   Confirm that no error reason was added or renumbered.
4. **Each field reaches its own tag** (AC2, AC4, AC6). Confirm `Expected` in
   `tests/support/dng_write_oracle.rs` is built from the inputs and never from the writer.
   Check that AC6's hand-built sensor is written out from constants, not parsed from the
   file under test, and that each red-proof fails for the reason it names.
5. **Held files and develop equality** (AC7). Run all ten at all three framings with the
   corpus set, and confirm nothing was skipped. Confirm the two `FullActiveArea` exceptions
   are confined to the outermost 3 rows and columns, **with a comparison you write
   yourself**, and that both vanish when the source's plane is cut. Read the edge comparison:
   could it pass on a file it should fail? Is it applied only at `FullActiveArea`, and only
   where the plane was cut?
6. **dng_validate and exiftool** (AC8, AC9). Run with `IRRADIANCE_DNG_VALIDATE` set. The bar
   is exact: `StandardCrop` clean, the two whole-area framings the four padding lines only.
   Run dng_validate by hand on D1 to D3 and at least two re-wraps. Confirm the exiftool test
   ran and did not skip. Judge dng_validate by its output: its exit code is not reliable.
7. **The four written-anyway inputs** (`DEC-109` item 3). Write each, and confirm that
   dng_validate says what the docs say it does. Confirm `AsShotWhiteXY` (50729),
   `RawImageDigest` (50972) and `NewRawImageDigest` (51111) can never appear.
8. **AC10.** No allocation: plant one on the new path in a scratch copy and see the test
   fail. Determinism, `just semver-check-offline 0.3.2 minor`, and the `dng_write` fuzz
   target. **Run the fuzz target yourself** for at least 60 seconds and record how long.
   Confirm every seed older than this PR decodes to the same case as on `d6b9fd8`, that no
   old seed has flag bit 7 set, and that each new seed reaches its named outcome.
9. **Mutants.** Pick at least twelve rows of the spec's rule-clause map, covering clauses 1,
   2, 3, 5 and 6, order mutants first. Add at least three of your own that the map does not
   list. Judge for yourself whether the one claimed equivalent (`ColorTagCount` with the
   counts fixed at 9 and 3) is equivalent.
10. **Moved and changed tests.** `tests/dng_write_cfa_corpus.rs` lost helpers to
    `tests/support/held_colour.rs`. Confirm no existing assertion was weakened, and that only
    the spec's pre-approved assertions moved. `cfa_options_from_sensor` now gives SPEC-102's
    corpus tests the full set: do they still test what SPEC-102 needs?
11. **Docs.** Read the module docs, the new rustdoc, `Framing::FullActiveArea`'s docs, the
    README example, the CHANGELOG entry and the provenance row. Is every statement true, and
    does each claim only what was measured?

### Already known

These are recorded so you need not rediscover them. Confirm each one, and say if it is worse
than stated:

- The spec says dng_validate's exit code is 0 on an Error line. That was measured for the
  digests only. The build saw a nonzero one for a missing `ColorMatrix1`.
- Two lint fixes in the new test files came after the build's full run, which then reran only
  those two files. CI ran everything at `51a92b5`, but without the corpus or dng_validate, so
  your own full run is the first one at the final commit with both.
- The Q2 stores 32 columns outside its active area and is still equal at `FullActiveArea`.
  The reason was never traced. Trace it if it is cheap, because `DEC-109` item 6's rule
  should explain it.
- `docs/future-plans.md` still mentions only SPEC-102. The ship does that.
- Changing `HANDOFF-274`'s placeholder title is part of this branch.

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging, publishing, pushing to `feat/spec-103-colour-tags`, or starting the ship.
- Rendering and profile tags and `RawDataUniqueID` (SPEC-104), a public options builder from a
  `Sensor` (SPEC-105), non-Bayer patterns (STAGE-036), compression and tiles (STAGE-037).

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

### Verdict: ✅ APPROVED (at `51a92b5`)

No ship-blocking finding. The written bytes, the checks and their order are right. There are three follow-ups: two are wrong statements in text, one is a gap in the tests.
**FU-1 should be settled before the ship accepts `DEC-109`, because its item 6 is untrue as written.**

### Findings

- **FU-1. The develop exception is wider than `DEC-109` item 6 and the docs say.** They say a re-wrap can differ from its source only at `FullActiveArea`, and only in the outermost 3 rows and
  columns. "Nothing else may differ" holds for the ten held files but not in general. Measured on a synthetic 96×80 source with an 8-pixel margin all round, developed against its own re-wrap:

  | Source | Framing and crop | Outermost rows and columns that differ |
  |---|---|---|
  | no opcodes | `FullActiveArea` | 3, as documented |
  | no opcodes | `StandardCrop`, no default crop given | **3** |
  | no opcodes | `StandardCrop`, crop inset by 1 | **2** |
  | no opcodes | `StandardCrop`, crop inset by 3 or more | 0 |
  | `FixBadPixelsConstant`, with bad pixels near the edge | `FullActiveArea` | **5** |
  | the same | `StandardCrop`, crop inset by 3 | **2** |
  | `WarpRectilinear` with a scale of 1.02 | `FullActiveArea` | **4** |
  | the same | `StandardCrop`, crop inset by 3 | **1** |

  - The cause is the one item 6 names: the cut removes stored pixels that the source's develop reads. It applies to both cutting framings whenever the crop comes near the active area's edge. A
    repaired bad pixel reads two further out, and a warp can carry the edge inwards. A crop inset by 6 was equal in every case I ran.
  - `StandardCrop` is the default framing, and without a default crop its crop is the whole active area. So the most common call is affected when the source has a margin.
  - `DEC-075` §5 already records the bad-pixel half as an accepted limit of the format. Only the claim needs changing, not the code.
  - Places: `DEC-109` item 6, STAGE-035's develop criterion, the "Colour tags" section of `src/dng/write.rs`, `Framing::FullActiveArea`'s rustdoc in `src/write_types.rs`, the CHANGELOG entry
    and the README paragraph.
- **FU-2. Three statements about dng_validate are broader than what it does** (`DEC-109` item 3 and the "Colour tags" docs). Each was written and run through dng_validate 1.7.1:
  - both illuminants given and one of them 0 draws the warning only when `ColorMatrix2` is there too. Without it the file is clean;
  - `ColorMatrix2` with illuminant 255 or 9999 is clean, although the docs say it needs two "known" illuminants. The develop does fall back to the first illuminant, so nothing warns the caller;
  - a `ForwardMatrix2` that does not map to D50 is an error only with a full second set. Without `ColorMatrix2` and its illuminants it is clean.
- **FU-3. Two signature mutants survive.** The code is right in both cases, and my random comparison covers both, but the committed tests would not notice:
  - checking `ProfileCalibrationSignature` only when `CameraCalibrationSignature` is given: every refusal test sets both;
  - trimming spaces from a signature: no test signature has a leading or trailing space. Trimming one of a source's signatures can change whether the two match, and so the develop.

**Already known, confirmed.** dng_validate exited with 106, not 0, on every Error line I produced (singular matrices, a `ForwardMatrix` off D50). My full run is at the final commit with the corpus and
dng_validate. `docs/future-plans.md` still needs the ship.
**The Q2, traced:** its `WarpRectilinear` has a scale of about 0.94 at the middle of the right edge and 0.91 at the corners. Each output edge pixel is therefore read from well inside the active area,
about 260 columns in on the right, and the missing columns are never reached. That agrees with FU-1: whether the edge differs depends on the warp.

### Gates (arm64, 14 cores; one-minute load 6 to 36, with brief peaks up to 172 while a threading test ran)

| Gate | Result |
|---|---|
| `just test`, corpus and `IRRADIANCE_DNG_VALIDATE` set | 1,450 passed, 0 failed, 1 ignored, in 88 test runs, doctests and the debug allocation tests included, 1,089 s |
| `just lint-ci`, `lint-no-allow`, `lint-fuzz`, `fmt-check`, `doc-check` | pass |
| `just wasm-check`, `just msrv` | pass |
| `just semver-check-offline 0.3.2 minor` | pass: 202 checks, no update required |
| `just validate`, `cost-audit`, `decisions-index --check` | pass |
| `just pb-guard`, with the local pin file | pass, both checks |
| `just decisions-audit --changed d6b9fd8` | advisory. I read `DEC-109` and `DEC-075` against the change; the only conflict is FU-1 |
| CI on `51a92b5` | all 28 checks pass, with the x86_64 determinism leg |

The three SDK cross-checks (SPEC-060, SPEC-085, SPEC-099) skipped by name, because their local output folders are not set. They do not cover the writer.

### The eleven attacks

1. **Bytes.** I wrote a builder in a scratch crate from `DEC-109`'s table, `DEC-075` and TIFF 6.0. D1, D2 and D3 came out with the registered MD5s and lengths on its first run, and the pins in the
   tests are the spec's. **20,000 random files equal the writer's output byte for byte.** They cover all 1,024 subsets of the ten options, every phase and framing, and extreme rationals.
2. **Nothing else moves.** 40,000 random inputs without the ten options, mono and CFA, went through `d6b9fd8` and `51a92b5`: 20,792 files (7,356 mono) with identical bytes, the rest refused with
   the same error, text and kind. The strings in them include 1,024 and 1,025 bytes, non-ASCII, NUL and control characters.
3. **Refusals.** 200,000 random inputs with faults in many tags at once, in a build with overflow checks. Every one gave exactly the error I predicted from Design §3, from `written_len` and `write_into`
   alike, and nothing panicked. They include `i32::MIN`, slices of a million values, 1,024-byte and 100,000-byte signatures, and NUL. `u32::MAX` cannot be expressed: `Rational` holds `i32`. Both chain
   fixtures hold every later fault at once and end at the orientation check. `src/write_types.rs` changed only in rustdoc.
4. **Own tag.** `Expected` is built from the options. AC6's sensor is written out from constants; only its red-proof starts from the parsed file, which the test first shows equal to the hand-built one.
5. **Held files.** All ten ran at all three framings, with no skip (30 file lines and the red-proof for AC7). My own comparison, written separately, agrees: equal everywhere except at `FullActiveArea`
   on the 5D Mark III (33,402 pixels) and the D300S (7,201), both within 3 rows and columns. Both are equal once the source's plane is cut. The three `-PB` files pass. The edge comparison on its own would pass any
   damage inside the 3-pixel rim, but the same test also requires every sample to equal the cut source there, which closes that. It is applied only at `FullActiveArea` and only when something was cut.
6. **Tools.** AC8 ran 30 held re-wraps at the bar. By hand, D1 and D3 give the four padding lines only and D2 is clean. So do the 5D Mark III and the Q2 at the three framings: 4, 4 and 0. The exiftool test
   ran and passed, and exiftool by hand reads D1's ten tags.
7. **Written anyway.** All four inputs are written and read back with no malformed tag. dng_validate complains about each as the docs say, apart from the wider wording in FU-2. Tags 50729, 50972 and 51111
   cannot appear: no code path names them, and a planted 50972 turned five tests red.
8. **AC10.** A planted allocation turned the allocation test red. **I ran the `dng_write` fuzz target for 91 seconds: 2,700,654 inputs, no crash.** All 53 older seeds decode to the same case on both commits and
   carry no colour tag, and the four new ones reach their named outcomes.
9. **Mutants.** 31 on scratch copies, with a green unmutated control: 24 from the clause map (all killed), the claimed equivalent, and six of my own, of which four were killed and two are FU-3. The claimed equivalent
   is equivalent: `check_cfa` runs first and lets through only the plane colours 0, 1, 2. My first control was red because my copies lacked `tests/corpus/`. I restored it and reran the control and the three
   survivors. Each of the other 28 is counted as killed only by tests that do not need that folder.
10. **Moved tests.** The helpers in `held_colour.rs` are the old ones, line for line, apart from `pub`. Only the pre-approved assertions moved, plus the seed count (53 to 57). SPEC-102's corpus tests still
    compare the same things, now over a larger set of tags, and pass.
11. **Docs.** Read in full. True and no wider than measured, except for FU-1 and FU-2. The provenance class (1) is honest and no dependency was added.

**Not run:** an x86_64 build here (CI's only), and the builder's full set of 76 mutants.

### Execution notes

- **Branch / PR:** `verify/spec-103-colour-tags`, https://github.com/jysf/irradiance/pull/555
- **Completed at:** 2027-01-01
- **All acceptance criteria met?** Yes, AC1 to AC10.
- **For `verify`:** ✅ APPROVED (at `51a92b5`)

### Cost self-report

- **Tokens (total):** 9,609,795 (floor)
- **Estimated USD:** 5.36
- **Duration (minutes):** 19
- **Source of the number:** this session's own transcript, one count per message id, taken while the session was live. Priced per component at the `claude-opus-5-6` rates HANDOFF-214 records.

### Drift and new artifacts

- **New decisions emitted:** none. FU-1 asks for an amendment to `DEC-109` item 6, which is still proposed.
- **Deviations from spec:** none beyond those the build reports.
- **Follow-up work identified:** FU-1 and FU-2 are text edits that fit the ship. FU-3 is two small tests, for the ship or SPEC-106.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the contract. The long single-core tail of `just test` set the pace.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — `DEC-075` §5's known limit on `FixBadPixelsConstant` at a cut edge. It already contradicts "nothing else may differ".

3. **If you did this task again, what would you do differently?**
   — Run the unmutated control alone before starting any mutant.
