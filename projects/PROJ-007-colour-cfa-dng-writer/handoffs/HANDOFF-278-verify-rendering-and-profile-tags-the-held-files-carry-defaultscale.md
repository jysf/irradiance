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
  id: HANDOFF-278
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-6                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 8062286               # REAL combined count — what cost-audit reads
  estimated_usd: 4.49              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 20
  branch: verify/spec-104-raw-image-tags
  pr: https://github.com/jysf/irradiance/pull/560
  completed_at: 2027-01-01               # YYYY-MM-DD
  notes: "Floor: transcript summed while the session was live; no compaction. Priced per component at the claude-opus-5-6 rates HANDOFF-277 records."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2027-01-01
---

# HANDOFF-278: Verify the raw-image tags as typed options in the DNG writer

## Delegation Summary

The PROJ-007 orchestrating session (acting as `architect`) hands `SPEC-104` to a cold
session (acting as `verifier`) for the **verify** cycle. The build is PR 558, branch
`feat/spec-104-raw-image-tags`, head `f3a94c29`. It was **open, not merged**, when this was
written. Its base is `7d72d06` on `main`. The verify is independent and non-negotiable
(`DEC-003`). Re-derive every check from the spec, `DEC-111` and the code at `f3a94c29`. Do
not take the builder's report, or this file's, as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-104-rendering-and-profile-tags-the-held-files-carry-defaultscale.md`
  (the design, the measurements, AC1 to AC10, the rule-clause map, the pre-approved moved
  assertions)
- **Decision:** `./decisions/DEC-111-*.md` (proposed; the ship accepts it)
- **Build handback:** HANDOFF-277. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/prompts/SPEC-104-verify.md`
- **The sibling's verify:** HANDOFF-276, for the shape of a good one.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".

### Decisions that apply

`DEC-111`, `DEC-109` items 2 and 3 (step 4b, shape only), `DEC-090` item 6 (the dng_validate
bar), `DEC-081` §3 and `DEC-074` (the hints already written), `DEC-077` §2 (the develop
refuses a linearisation table), `DEC-073` (framings), `DEC-075` §9 (no allocation), and
`DEC-110` item 2 (`NoiseFunction`; proposed, on the branch
`origin/design/spec-132-exposure-noise-metadata`).

### Constraints that apply

`no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`.

**PATCH-008:** no value read or derived from a `-PB` file goes into anything you commit, this
handoff included, and neither does which of the nine tags such a file carries. Report those
three files by name and pass/fail only.

## Expected Deliverables

- A verdict on the SPEC-104 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-104`.
- A verify PR from `verify/spec-104-raw-image-tags`, opened as the verify prompt's step 4
  says. It holds only the SPEC-104 handoffs, the spec's cost fields, the timeline and the
  verify prompt. Leave the build's code and tests unchanged.

### The verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The bytes, independently** (AC2, AC3). Write your own small TIFF builder or reader in a
   scratch directory, from `DEC-111` item 2's table, the spec's pin table and `DEC-075`, not
   from `src/dng/write.rs`. Confirm E1, E2 and E3's MD5s and lengths, and every new tag's
   type, count, value and order. Confirm the pins in the tests are the spec's. Then compare
   your builder with the writer on random files that give random subsets of the nine options,
   mono and CFA, at all three framings.
2. **Nothing else moves** (AC1). Compare writes from `7d72d06` and `f3a94c29` over inputs the
   pins do not cover, mono and CFA, none of the nine given: same bytes or same error. Include
   exact `BlackLevel` values, good and bad, because that check now goes through a helper
   shared with the new ones.
3. **Refusals and order** (AC5). Check each new refusal's kind, and that `written_len` and
   `write_into` agree. Check that each chain fixture really holds every fault at once. Look
   for an input that panics, overflows or writes a bad file: `i32::MIN` and `i32::MAX` in
   every rational, subnormal and largest-finite `f64`s, a table of 65,536 and 65,537 entries,
   and a CFA with an invalid or empty `plane_color` beside a noise profile. Confirm that the
   four reasons are last in the enum and that nothing was renumbered.
4. **The user-crop bounds.** Compare the writer's answer with exact fractions of your own over
   many random and adversarial values, near-equal ones and the largest parts included. The
   rule is 0 <= low < high <= 1 in each axis.
5. **The user-crop framing** (`DEC-111` item 5). It must be written only at `StandardCrop`,
   and refused when invalid at all three. Ask whether `StandardCrop` without a caller crop is
   handled as the decision means it.
6. **Bit-exact values** (AC4). Confirm `Expected` in `tests/support/dng_write_oracle.rs` is
   built from the inputs and never from the writer, and that it compares `f64`s by their bits
   and rationals by both parts. The raw-tag reader and the comparison are new test code: could
   either pass on a file it should fail, for example on a wrong type, a wrong count, or a tag
   that is missing on both sides?
7. **Held files** (AC7). Run all ten colour and four mono files at all three framings with the
   corpus set, and confirm nothing was skipped. Read the source tags of at least four non-`PB`
   files **with a reader you write yourself** or exiftool, and compare them with the written
   files. One must be the Pixel 3a, whose noise profile is in IFD0 only, and one a mono file.
8. **dng_validate and exiftool** (AC8, AC9). Run with `IRRADIANCE_DNG_VALIDATE` set. The bar
   is exact: `StandardCrop` and mono clean, the two whole-area framings of a colour file the
   four padding lines only. Run dng_validate by hand on E1 to E3 and at least two re-wraps.
   Confirm the exiftool test ran and did not skip. Judge dng_validate by its output.
9. **The written-anyway inputs** (`DEC-111` item 4). Write each, and confirm that dng_validate
   says what the docs say it does.
10. **The develop** (AC6). Confirm E1 develops to D1's bytes, and that every develop entry
    point refuses a written file with a `LinearizationTable`, colour and mono.
11. **AC10.** No allocation: plant one on the new path in a scratch copy and see the test
    fail. Determinism, `just semver-check-offline 0.3.2 minor`, and the `dng_write` fuzz
    target. **Run the fuzz target yourself** for at least 60 seconds and record how long.
    Confirm every seed older than this PR decodes to the same case as on `7d72d06`, that no
    old seed has bit 10 of the colour flags word set, and that each new seed reaches its named
    outcome.
12. **Mutants.** Pick at least twelve rows of the spec's rule-clause map, covering clauses 2,
    3 and 5, order mutants first. Add at least three of your own that the map does not list.
13. **Moved and changed tests.** Confirm no existing assertion was weakened, and that only the
    spec's pre-approved assertions moved. The build changed more of
    `tests/support/dng_write_fuzz.rs` than new rows.
14. **Docs.** Read the module docs, the new rustdoc, `NoiseFunction`'s docs, the CHANGELOG
    entry and the provenance row. Is every statement true, and does each claim only what was
    measured or what the DNG text says?

### Already known

These are recorded so you need not rediscover them. Confirm each one, and say if it is worse
than stated:

- The spec says the ascending-order test gains all nine tags. Its framing never writes a user
  crop, so the build checks eight there and the ninth in a new `StandardCrop` leg.
- The seed test's count of seeds also changed, which the spec's "gains rows" covers loosely.
- `raw_data_unique_id`'s docs say that a cut to the active area still counts as the source's
  raw data. `DEC-111` item 6 does not settle that case in words. Judge whether the sentence
  is fair to the DNG text.
- The module docs say irradiance's develops ignore the other tags. Check that against the
  code, `BaselineExposure` included.
- The build ran on arm64 only. CI's x86_64 leg is the other half.
- HANDOFF-277's token count is a floor, taken while its session was live.
- `docs/future-plans.md` and the README's writer text are the ship's to update.

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging, publishing, pushing to `feat/spec-104-raw-image-tags`, or starting the
  ship.
- The camera-profile tags (SPEC-133), a public options builder from a `Sensor` (SPEC-105),
  reading `NoiseProfile` into `Sensor` (SPEC-132), non-Bayer patterns (STAGE-036),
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

### Verdict: ✅ APPROVED (at `f3a94c29`)

No ship-blocking finding. The bytes, the checks, their order and the framing rule are what `DEC-111` and the spec ask for. There are three follow-ups: two in text, one in a test helper.

### Findings

- **FU-1. `raw_data_unique_id`'s docs state as fact that a cut to the active area keeps the samples the source's raw data.** The sentence is "a cut to the active area keeps them so", in `src/dng/write.rs`.
  - As I know the DNG text, the tag identifies the raw image data in the file. A cut file holds other image data: the masked margin is gone. I had no copy of the specification to hand, so check the wording.
  - `DEC-111` item 6 says only "the source's raw data" and does not settle a cut. Two of the three framings cut, the default one included, so this is the common case.
  - Settle it in item 6 before the ship accepts `DEC-111`. Either say there that a cut keeps the ID, as this project's reading, or drop the clause. No code changes.
- **FU-2. The test reader drops half a noise function.** `read_raw_tags` in `tests/support/dng_write_oracle.rs` pairs the `DOUBLE`s and discards an odd one left over.
  - I changed E3's `NoiseProfile` count from 2 to 3. The helper still reports the file equal to the original. It noticed each of the seven other wrong counts I tried, across six of the nine tags.
  - Nothing passes wrongly today: AC2 compares the count itself for one function, and E1's MD5 fixes it for three. But AC4 and AC7 rest on this helper, and a source with an odd count would be read as well formed.
- **FU-3. Two sentences in the "Raw-image tags" module docs are loose.**
  - "Each is written ... for a monochrome or a CFA plane" is untrue of `BayerGreenSplit`. The table under it has it right.
  - The list of values dng_validate complains about is true but reads as complete. Any `AntiAliasStrength` above 1 that I tried warns (3/2, and 2147483647/2147483646), not only 2. A `DefaultScale` or `BestQualityScale` of 2147483647 is an Error ("Overflow in Floor_uint32").

**Already known, confirmed, none worse than stated.** The ascending-order test checks eight tags at `FullSensor` and the ninth in its `StandardCrop` leg. The seed count moved from 57 to 62. The develops ignore the other tags:
`BaselineExposure` and the eight are named nowhere in `src/` outside the writer and one doc comment. The `raw_data_unique_id` sentence is FU-1.

### Gates (arm64, 14 cores)

| Gate | Result |
|---|---|
| `just test`, corpus and `IRRADIANCE_DNG_VALIDATE` set | 1,491 passed, 0 failed, 1 ignored, in 90 test runs, doctests and the debug allocation tests included, 1,128 s |
| `just lint-ci`, `lint-no-allow`, `lint-fuzz`, `fmt-check`, `doc-check` | pass |
| `just wasm-check`, `just msrv` | pass |
| `just semver-check-offline 0.3.2 minor` | pass: 202 checks, no update required |
| `just validate`, `cost-audit`, `decisions-index --check` | pass |
| `just pb-guard`, with the local pin file | pass, both checks |
| `just decisions-audit --changed 7d72d06` | advisory. I checked the change against `DEC-111` and `DEC-075`: no conflict |
| CI on `f3a94c29` | all 28 checks pass, with the x86_64 determinism leg |

The SDK cross-checks of SPEC-060, SPEC-085 and SPEC-099 skipped by name, because their local output folders are not set. They do not cover the writer. Cargo gates other than `just test` ran in target directories of their own.

### The fourteen attacks

1. **Bytes.** I wrote a builder in Python from `DEC-111`'s table, `DEC-075` and the module docs' tag tables. E1, E2 and E3 came out with the registered MD5s and lengths on its first run, as did C1, C2 and D1, and the writer's files equal
   the builder's. The tests' pins are the spec's. Then 12,000 random cases with random subsets of the nine, mono and CFA, at all three framings: every written file equals the builder's by length and 64-bit hash, every refusal is the one I predicted.
2. **Nothing else moves.** 12,000 random inputs with none of the nine went through `7d72d06` and `f3a94c29`: the same length and hash (64-bit FNV) or the same error, every time. 284 of them are bad exact `BlackLevel`s.
3. **Refusals.** `written_len` and `write_into` agreed on every case above, in a build with overflow checks, and nothing panicked. So did 1,728 writes that put each pair from `i32::MIN`, `MIN + 1`, -1, 0, 1 and `i32::MAX` in all the
   values of each of eight rational options. Subnormal and largest-finite scales, signalling NaNs, and tables of 65,536 and 65,537 entries behave as documented. An empty or invalid `plane_color` beside a noise profile is refused by
   the CFA check, or as an unsupported CFA, before the noise check. Read by eye, the chain fixture holds every fault at once. The four reasons are last in the enum and nothing was renumbered.
4. **User-crop bounds.** 400,000 more crops against Python's exact fractions, near-equal and largest parts included: 250,555 written, 125,933 refused on bounds, 23,512 refused on a value, no disagreement.
5. **Framing.** Written only at `StandardCrop`, checked at all three. `StandardCrop` without a caller crop writes the tag beside a default crop of the whole active area, which matches `DEC-111` item 5 as worded.
   A source that has a default crop the caller leaves out would get the wrong pixels; SPEC-105's builder should pass both.
6. **Own expectation.** `Expected` is built from the options only, and compares `f64` bits and both parts of a rational. A wrong type is an error. A wrong count is noticed except in FU-2's case. A tag missing on both sides is caught for the
   eleven non-`PB` files by the pinned tag lists, and by construction not for the three `-PB` files.
7. **Held files.** I reran the corpus test with its output shown: 42 of 42 writes equal, no skip. The three `-PB` files pass. My own Python reader finds the spec's table exactly in all eleven non-`PB` files. I compared six of them
   with their re-wraps at `FullSensor` and `StandardCrop`, all equal by type, count and value: the 5D Mark III, the Pixel 3a (noise profile from IFD0), the M10, the Q2, the Q2 Monochrom and the Typ 246.
8. **Tools.** AC8 met the bar on all 42: 20 with the four padding lines, 22 clean. By hand, E1 gives the four lines only, E2 and E3 are clean, and so are the 5D Mark III and Typ 246 at `StandardCrop`; the Pixel 3a at `FullSensor`
   gives the four lines. The exiftool test ran on E1 and E3, and exiftool by hand reads the same three tags from the Pixel 3a and its re-wrap.
9. **Written anyway.** A zero `DefaultScale` and a `BestQualityScale` of 0 or 1/2 are Errors; a zero `ShadowScale` and an `AntiAliasStrength` of 2 are Warnings, on CFA and mono. As documented; see FU-3.
10. **Develop.** E1 and D1 give the same output from all four colour develops, the four linear-plane functions, both demosaics and three of the five mono entries. Every one of the fifteen entry points I called refuses E2 with
    `UnsupportedTag` 50712, and all five mono ones refuse E3. The two caller-scratch mono entries refused my scratch length on E1 and D1, so they were compared only for the refusal.
11. **AC10.** A planted allocation turned the allocation test red. **I ran the `dng_write` fuzz target for 76 seconds: 2,294,471 inputs, no crash.** All 57 older seeds are unchanged and decode to the same case on both commits, with none of
    the nine options. The five new ones reach their named outcomes, and the generator reproduces all 62 byte for byte.
12. **Mutants.** 37 on scratch copies, after a green unmutated control, all killed: 6 on order, 15 on the checks, 3 on framing, 5 on type, placement and value order, and 8 of my own. They ran without the corpus and the tools.
13. **Moved tests.** No assertion was weakened. Only the pre-approved ones moved, plus the seed count. In `dng_write_fuzz.rs` the rest is refactoring: shared helpers, and a flags word that is also written when only raw tags are set.
14. **Docs.** Read in full. True, except for FU-1 and FU-3. The provenance class (1) is honest and no dependency was added.

**Not run:** an x86_64 build here (CI's only), and the builder's full set of 50 mutants.

### Execution notes

- **Branch / PR:** `verify/spec-104-raw-image-tags`, https://github.com/jysf/irradiance/pull/560
- **Completed at:** 2027-01-01
- **All acceptance criteria met?** Yes, AC1 to AC10.
- **For `verify`:** ✅ APPROVED (at `f3a94c29`). PR 558 was still open at that head.

### Cost self-report

- **Tokens (total):** 8,062,286 (floor)
- **Estimated USD:** 4.49
- **Duration (minutes):** 20
- **Source of the number:** this session's own transcript, one count per message id, taken while the session was live. No compaction was logged. Priced per component at the `claude-opus-5-6` rates HANDOFF-277 records.

### Drift and new artifacts

- **New decisions emitted:** none. FU-1 asks for a clause in `DEC-111` item 6, which is still proposed.
- **Deviations from spec:** none beyond those the build reports.
- **Follow-up work identified:** FU-1 and FU-3 are text edits that fit the ship. FU-2 is a small test change, for the ship or SPEC-106.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the contract. The long tail of `just test` set the pace.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the corpus test with its output shown from the start: `just test` hides a skip inside a passing test.
