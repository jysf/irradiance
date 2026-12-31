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
  id: HANDOFF-271
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-31
  status: completed                  # pending | accepted | completed | rejected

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
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 7144185               # REAL combined count — what cost-audit reads
  estimated_usd: 4.54              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 20
  branch: verify/spec-102-cfa-plane-core
  pr: https://github.com/jysf/irradiance/pull/545
  completed_at: 2026-12-31               # YYYY-MM-DD
  notes: "Floor: transcript summed while the session was live. Priced per component at the claude-opus-5-6 rates HANDOFF-214 records (4 in, 8 for 1-hour cache writes, 0.20 for cache reads, 20 out, per million)."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-31
---

# HANDOFF-271: CFA plane core: a 2×2 Bayer CFA plane with `ColorMatrix1` and `AsShotNeutral`, written as tags at every framing

## Delegation Summary

The PROJ-007 orchestrating session (acting as `architect`) hands `SPEC-102` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle. The build merged in
PR 543 (branch `feat/spec-102-cfa-plane-core`, squash commit `5a9dde3` on `main`), and its
handback is in HANDOFF-214. The verify is independent and non-negotiable (`DEC-003`).
Re-derive every check from the spec, `DEC-090` and the code on `main`. Do not take the
builder's report, or this file's, as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-102-cfa-plane-core-the-cfa-options-value-on-writeoptions-none-is.md`
  (the design, the probe, AC1 to AC11, the rule-clause map, the pre-approved moved
  assertions)
- **Decision:** `./decisions/DEC-090-*.md` (proposed; the ship accepts it)
- **Build handback:** HANDOFF-214. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/prompts/SPEC-102-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".

### Decisions that apply

`DEC-090`, `DEC-075` (layout, §5 and §9), `DEC-073` (framings), `DEC-040` (phase origin),
`DEC-078` §7 (tag shapes), `DEC-080` (error types), `DEC-086` (the SDK's phase origin),
`DEC-099` (version tags, the walk of every opcode list), `DEC-051` (error classification).

### Constraints that apply

`no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`.

**PATCH-008:** no value read or derived from a `-PB` file goes into anything you commit,
this handoff included. Report those three files by name and pass/fail only.

## Expected Deliverables

- A verdict on the SPEC-102 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-102`.
- A verify PR against `main` from branch `verify/spec-102-cfa-plane-core`. It holds only the
  SPEC-102 handoffs, the spec's cost fields, the timeline and the verify prompt. Leave the
  build's code and tests unchanged.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The bytes, independently.** Write your own small TIFF builder or reader in a scratch
   directory, from the spec's tag table and `DEC-075`, not from `src/dng/write.rs`. Confirm
   C1, C2 and C3's MD5s and lengths, and every new tag's type, count, value and order.
   Confirm the three pins on `main` are the spec's, unedited.
2. **Mono is unchanged** (AC1). Check in the PR branch's history that the pins landed before
   any `src/` edit, and that no mono pin moved later. Then compare mono writes from
   `5a9dde3^` and `5a9dde3` yourself, over inputs the pins do not cover.
3. **Phase** (AC5, AC4). Re-run the odd-origin fixture, and try origins odd in one axis only
   and all four Bayer phases, at every framing. Watch the two mutants go red.
4. **Refusals and order** (AC6, AC7). Check each reason's kind, that `written_len` and
   `write_into` agree, and that each order fixture really triggers both faults. Check the
   pairing test covers all 81 patterns and that the writer's rule is restated, not a call
   into develop code. Look for an input that panics, overflows or writes a bad file:
   extreme `repeat_dim`, `i32::MIN` in a rational, empty and very long slices.
5. **Held files and dng_validate** (AC8, AC9). Run all ten files at all three framings with
   the corpus and `IRRADIANCE_DNG_VALIDATE` set. Confirm that nothing was skipped, and the
   bar exactly: `StandardCrop` clean, the two whole-area framings the four padding lines
   only. Watch the red-proofs fail. The build patched bytes instead of using a test writer:
   is that as strong as what AC9 asks? Run dng_validate by hand on at least two re-wraps.
6. **Tools** (AC10). `exiftool` and `dnglab`: confirm they ran and did not skip.
7. **AC11.** No allocation (`tests/dng_write_alloc.rs`, whose counter is now per thread:
   does it still catch an allocation? plant one in a scratch copy), determinism,
   `just semver-check-offline 0.3.2 minor`, the error counts, and the `dng_write` fuzz
   target. **Run the fuzz target yourself** for at least 60 seconds and record how long.
   Check that each new seed reaches its named reason.
8. **Mutants.** Pick at least ten rows of the spec's rule-clause map, covering clauses 1 to
   6, and apply each to a scratch copy of the library. Include an order mutant for 33421 and
   33422 against Copyright, and an odd-origin rule that checks only one axis. Judge for
   yourself whether the one claimed equivalent (`ColorMatrix1` fixed at 9) is equivalent.
9. **Moved and changed tests.** `tests/dng_write_corpus.rs` lost helpers to
   `tests/support/writer_tools.rs`. Confirm no existing assertion was weakened, and that
   only the spec's pre-approved assertions moved.
10. **Docs** (clauses 7 and 8, which no test covers). Read the module docs, the new
    rustdoc, the CHANGELOG entry, the provenance row and `DEC-051`'s changed line. Is every
    statement true, and does each claim only what was measured?

### Already known, for the ship

These are recorded so you need not rediscover them. Confirm each one, and say if it is worse
than stated:

- The spec's held-file table gives the wrong `BlackLevel` type for the Canon 5D Mark III,
  Pixel 3a and Pixel 4a. They are `RATIONAL`, not `LONG`. Its refresh note wrongly says
  everything there was measured again. Check the other seven rows' types too.
- The rule-clause map says AC3 catches a tag-order mutant. It cannot: no registered file
  carries Copyright.
- `README.md` still calls the writer monochrome.

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging, publishing, or starting the ship.
- `ColorMatrix2`, illuminants and develop equality (SPEC-103), rendering tags (SPEC-104),
  a public options builder from a `Sensor` (SPEC-105), non-Bayer patterns (STAGE-036),
  compression and tiles (STAGE-037).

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

### Verdict: ✅ APPROVED (at `5a9dde3`)

No ship-blocking finding. Three follow-ups, all text: no written byte and no check is wrong.

### Findings

- **FU-1. The odd-origin refusal explains itself wrongly.** A colour write that hits DEC-090 item 4 returns
  `UnsupportedOpcodeForFraming { list: 1, opcode_id: 4, .. }`, and its message says "OpcodeList1 opcode 4 names stored-plane positions that a … cut would shift"
  (`src/lib.rs:2134`). Opcode 4 (`FixBadPixelsConstant`) names no position: it names a Bayer phase, and the cut shifts that. Three texts did not follow the new rule:
  - the message;
  - the variant's rustdoc, which still says "only `FixBadPixelsConstant`, id 4, is position-independent" (`src/lib.rs:1395`);
  - the matching bullet under `write_into`'s "Errors" (`src/dng/write.rs`), which speaks only of coordinates.

  The advice in the message (write it at full-sensor framing) is right, the kind is right, and the module docs are right.
- **FU-2. More than `README.md` still calls the writer monochrome.** `src/dng/mod.rs:3`, which is public rustdoc, says the module "holds the mono `u16` writer". In `README.md` it is the
  0.3.x note, the module table, the "Writing a monochrome DNG" section and the PROJ-005 line. `docs/head-to-head.md` also says "mono only", but as a dated comparison.
- **FU-3. The spec's held-file table is wrong on more `BlackLevel` types than the three known.** `NIKON-D300S/_DSC4615.DNG` and `LEICA-Q2/L1000750.DNG` are `SHORT`, not `LONG`. Of the other
  open rows, Pixel 7 Pro and M10 are right. Against the table, `LEICA-M11-PB/leica_m11_01.dng` passes, and `LEICA-Q3-PB/leica_q3_01.dng` and `LEICA-SL3-PB/leica_sl3_01.dng` fail. It has
  no effect on the build: the reader widens `SHORT` and `LONG` alike, and the test helper picks the form from the file.

The three items under "Already known" are confirmed. The first two are worse than stated, as FU-2 and FU-3 say. The clause-map one (AC3 cannot catch a tag-order mutant) is as stated, and
`ac2_every_tag_at_once_stays_in_ascending_order` now catches it.

### Gates (arm64, run here; load average 2 to 15 on 14 cores)

| Gate | Result |
|---|---|
| `just test`, corpus and `IRRADIANCE_DNG_VALIDATE` set | 1,398 passed, 0 failed, 1 ignored, in 86 binaries, 1,010 s |
| `just lint-ci`, `lint-no-allow`, `lint-fuzz`, `fmt-check`, `doc-check` | pass |
| `just wasm-check`, `just msrv` | pass |
| `just semver-check-offline 0.3.2 minor` | pass: 202 checks for each of the two feature sets |
| `just validate`, `cost-audit`, `decisions-index --check` | pass |
| `just pb-guard`, with the local pin file | pass, both checks |
| `just decisions-audit --changed 5a9dde3^` | advisory only; I read the decisions that govern the writer (DEC-040, 073, 075, 080, 086, 090, 099) against the change, no conflict |
| CI on `5a9dde3` (run 53042884197) | success, with the x86_64 test and determinism jobs |

In `just test` the three SDK cross-checks (SPEC-060, SPEC-085, SPEC-099) skipped by name, because their local output folders are not set. They do not cover the writer.

### The ten attacks

1. **Bytes.** I wrote a Python TIFF builder from DEC-075 and DEC-090's table before reading the build's report. It gives C1, C2 and C3's registered MD5s and lengths on its first run. The pins
   on `main` are the spec's. It then built 3,000 random files (all phases and framings, any origin, both level forms, extreme rationals, descriptive tags, EXIF block, XMP, preview,
   opcode lists), 85% of them colour: **3,000 of 3,000 equal the writer's output byte for byte**, and each reads back with no malformed tag.
2. **Mono.** On the PR branch the pins are the first commit (`38272a7`), which touches only `tests/`, and no pin line changed after it. Over 200,000 random mono inputs, `5a9dde3^` and
   `5a9dde3` gave 10,082 identical files and 189,918 refusals with the same error value. In 1,658 of those refusals the text differs: `RationalInvalid`'s message was reworded for the new
   fields.
3. **Phase.** Four phases, sixteen origins, four area sizes and three framings, 768 writes: `demosaic_into` gives the right triple at every active pixel. The list-1 rule is right in the same
   768 cases (384 refused, 384 written). Adobe's own demosaic (`dng_validate -3`) agrees at origins (1, 1), (2, 3) and (3, 2) at every framing. Both AC5 mutants went red.
4. **Refusals.** 520 hostile inputs in a debug build, with `i32::MIN`, 65535 × 65535 repeats and slices of up to 3 million values: no panic or overflow, and `written_len` and `write_into`
   always agreed. Each step of the order test holds every later fault too. The pairing test covers the 81 patterns over three plane colours, and the writer restates the rule: it calls no
   develop code.
5. **Held files and dng_validate.** AC8 and AC9 ran for all ten files at all three framings with no skip (30 `RAN` lines each), at the bar exactly. By hand I re-wrapped the 5D Mark III,
   D300S and Pixel 7 Pro at each framing: the four padding warnings at the whole-area framings, clean at `StandardCrop`. For the D300S and Pixel 7 Pro, Adobe's stage 3 image of the
   `FullSensor` and `StandardCrop` re-wraps is identical to the source's. The byte-patched red-proofs are as strong as what AC9 asks: the same files built whole by my builder draw the same
   error and the same warnings.
6. **Tools.** The exiftool test ran and passed. dnglab's raw checksum equals the source's for all ten files, with no skip.
7. **AC11.** The per-thread counter still catches an allocation: I planted one in the CFA check and one on a refusal path, and both went red. The error counts are 25, 32 and 35, 92 in all.
   **I ran the `dng_write` fuzz target for 76 seconds: 2,164,069 inputs, no crash.** With a re-phased pattern planted, its own seeds make it fail. The new seeds reach their named reasons.
8. **Mutants.** 37 on scratch copies, over clauses 1 to 5, each with a clean control: 36 killed, and the survivor is the `ColorMatrix1` count fixed at 9. It is equivalent: `check_cfa` runs
   first and lets only three plane colours through. The 33421/33422 order mutant and the top-only and left-only mutants all died. For clause 6, a harness that ignores warnings and one that
   allows any warning at the whole-area framings both turn AC9 red, as does a writer that omits `ColorMatrix1`.
9. **Moved tests.** The helpers in `writer_tools.rs` are the old ones; `run_validate` still asserts a clean exit. No assertion was weakened. Besides the pre-approved moves, only the fuzz seed
   count changed (37 to 53), which AC11's new seeds need.
10. **Docs.** I read the module docs, the new rustdoc, the CHANGELOG entry, the provenance row and DEC-051's line. They are true and claim what was measured, except for FU-1 and FU-2. The
    provenance class (1, published specifications) is honest, and no dependency was added.

**Not run:** an x86_64 build here (CI's only), and the full mutant set the build reports (56; I ran my own 37 and 3).

### Execution notes

- **Branch / PR:** `verify/spec-102-cfa-plane-core`, https://github.com/jysf/irradiance/pull/545
- **Completed at:** 2026-12-31
- **All acceptance criteria met?** Yes, AC1 to AC11.
- **For `verify`:** ✅ APPROVED (at `5a9dde3`)

### Cost self-report

- **Tokens (total):** 7,144,185 (floor)
- **Estimated USD:** 4.54
- **Duration (minutes):** 20
- **Source of the number:** this session's own transcript, one count per message id, taken while the session was live. Priced per component at the `claude-opus-5-6` rates HANDOFF-214 records.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none beyond the four the build reports, which I confirmed.
- **Follow-up work identified:** FU-1 to FU-3. FU-1 and FU-2 are text edits that could go in the ship or SPEC-106. FU-3 is a correction to this spec's table.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the contract. The order "mutants after `just test`" cost time: the suite's last binaries use one core, so the mutants could have started much earlier.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The build named the one that matters: new `WriteInputError` reasons go at the end of the enum.

3. **If you did this task again, what would you do differently?**
   — Grep every text that describes a rule the spec changes, first. FU-1 is a message that no test reads.
