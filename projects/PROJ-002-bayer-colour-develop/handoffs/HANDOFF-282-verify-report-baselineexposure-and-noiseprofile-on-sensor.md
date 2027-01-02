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
  id: HANDOFF-282
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2027-01-01
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-132

project:
  id: PROJ-002
  stage: STAGE-049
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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 16240061           # REAL combined count — what cost-audit reads
  estimated_usd: 10.99             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 35
  branch: verify/spec-132-exposure-noise-metadata
  pr: https://github.com/jysf/irradiance/pull/566
  completed_at: 2027-01-02         # YYYY-MM-DD
  notes: "A FLOOR measured over transcript 05929770-8eee-4464-9d9e-53136c3dbf0c.jsonl (the session id in this session's tasks path) before the handback commit: 84 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 168, cache-creation 192,361 (all 1-hour), cache-read 16,004,981, output 42,551, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commits, sync, push and PR come after. Verdict APPROVED at 1cce5f17 (main; SPEC-132's files identical to the build 75ab1848), four follow-ups (FU-1 to FU-4), no ship-blocker."
  synced_at: 2027-01-02
---

# HANDOFF-282: Verify SPEC-132, report `BaselineExposure` and `NoiseProfile` on `Sensor`

## Delegation Summary

The SPEC-132 orchestrating session (acting as `architect`) hands `SPEC-132` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle. The design merged in PR
554 (`6eab8e45`) and the build in PR 564 (branch `feat/spec-132-exposure-noise-metadata`, squash
`75ab1848` on `main`); its handback is in HANDOFF-280. The verify is independent (`DEC-003`):
re-derive every check from the spec, `DEC-110` and the code on `main`, and do not take the
builder's report as evidence.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-002-bayer-colour-develop/brief.md`
- **Stage:** `./projects/PROJ-002-bayer-colour-develop/stages/STAGE-049-report-exposure-and-noise-metadata.md`
- **Spec:** `./projects/PROJ-002-bayer-colour-develop/specs/SPEC-132-report-baselineexposure-and-noiseprofile-on-sensor.md`
- **Verify prompt:** `./projects/PROJ-002-bayer-colour-develop/specs/prompts/SPEC-132-verify.md`
- **Build handback:** HANDOFF-280. Read it last, after forming your own view.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` §15 "During verify".

### Decisions that apply

- `DEC-110` — the governing rule: three fields, where each is read, the malformed and absent
  rules, the stops helper, no multiplier, report only, `Container::doubles` (proposed; the ship
  accepts it).
- `DEC-012` — interpretation-class tags cost their field, never the file.
- `DEC-015` — `malformed_tags` records a lost value, not an errored read.
- `DEC-049` — the sealed, `#[non_exhaustive]` `Sensor`, so new fields are additive.
- `DEC-078` §7.1 — the develop refusal applies only to tags a develop consumes; these are not.
- `DEC-033` — basic IEEE operations only, so the stops helper is identical on every target.

### Constraints that apply

- `no-panics-on-untrusted-input` — every new read is bounds-checked and fuzzed.
- `provenance-recorded-per-algorithm` — the ledger row for the reads and the `DOUBLE` type.
- `oracle-must-be-shown-red` — the exiftool oracle's tier-A red-proof.
- `test-before-implementation` — the stub and red tests came first.
- `library-not-application` — report only; applying the values is the caller's.
- `one-spec-per-pr` — the verify PR is docs-only.

### Prior related work

- `HANDOFF-280` — the build handback (PR 564).
- `PR #554` — the design, with `DEC-110`.
- SPEC-104 (PROJ-007) — the writer's `NoiseProfile` and `NoiseFunction`, which AC15 reads back.

## Expected Deliverables

- A verdict on the SPEC-132 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), in this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-132`.
- A docs-only verify PR against `main` from `verify/spec-132-exposure-noise-metadata`: this
  handoff, the verify prompt, the timeline and the spec's front matter. No library code.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

1. AC1 to AC15 are met and tested; every test in `## Failing Tests` exists and passes.
2. No `DEC-110` drift (`just decisions-audit --changed`): `NoiseProfile` sensor IFD first, then
   `IFD0`; a value recovered from `IFD0` is not recorded (`DEC-015`); exposures from `IFD0` only;
   `baseline_exposure_ev` is two divisions and one add with no `mul_add`; `Container::doubles`
   checks the type before the payload, caps the count, reads bounds-checked, and stays
   `pub(crate)`.
3. Report only: no develop, tone, mixer or writer path reads the fields; `DEVELOP_VERSION`,
   `TONE_MAP_VERSION` and the `tests/determinism.rs` pins are unchanged.
4. Adversarial mutation on a scratch copy: at least M4, M7, M10, M12, M14 and M16, plus one
   mutant of your own.
5. The oracle: tier B shells out to exiftool over all 13 manifest DNGs; the red-proof fails for
   the reason it claims.
6. Panic-freedom: `just lint-no-allow`, no new `allow`, 60 s of the fuzz `ifd` target.
7. The known spec slips (AC9's `-1.0`; the stub-colour predictions for AC3, AC6, AC10 and AC12's
   control): judge the tests, and say whether the spec text needs a fix at ship.
8. The gates: `just test`, `lint-ci`, `lint-no-allow`, `doc-check`, `wasm-check`, `validate`,
   `decisions-index --check`, `semver-check-offline` against the newest cached baseline.

Output exactly ONE of: ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Fixing anything found: report it, do not change library code or the spec here.
- Merging, tagging or publishing; the ship cycle (accepting `DEC-110`, archiving, closing
  STAGE-049).
- The writer (`src/dng/`), SPEC-133 and HANDOFF-281 (PROJ-007).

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

- **Branch / PR:** `verify/spec-132-exposure-noise-metadata`, https://github.com/jysf/irradiance/pull/566
- **Completed at:** 2027-01-02
- **All acceptance criteria met?** yes. AC1 to AC15 hold on `main` at `1cce5f17`, re-derived
  from the spec, `DEC-110` and the code, and by mutants and live tool runs of my own. Four
  follow-ups, none ship-blocking.
- **For `verify`:** ✅ **APPROVED (at `1cce5f17`)**, `main`'s head, which contains the build
  `75ab1848` (PR 564). Every SPEC-132 file (`src/ifd.rs`, `src/bin/irr.rs`,
  `fuzz/fuzz_targets/ifd.rs`, `tests/exposure_noise*.rs`, `tests/support/tiff.rs`, the seeds, the
  fixture) is byte-identical between the two. The only code between them is the SPEC-104 ship's
  writer change (`src/dng/write.rs` and two writer tests), which AC15's read-back tests ran
  against. The verify branch adds only this handoff, the verify prompt, the timeline and the
  spec's front matter.

#### Gates, run by this session at `1cce5f17`, all exit 0

- `just test`, with no extra argument and `IRRADIANCE_CORPUS_DIR` set: 1,542 passed, 0 failed,
  1 ignored, over 93 test binaries. Every SPEC-132 test, the four `doubles` unit tests and the
  `baseline_exposure_ev` doctest ran and passed.
- `just lint-ci`, `just lint-no-allow`, `just doc-check` (2 feature surfaces, 0 rustdoc warnings)
  and `just wasm-check` (default and `write`).
- `just validate` (144 artifacts) and `just decisions-index --check` (111 decisions, up to date).
- `just semver-check-offline 0.3.2 minor` against the newest cached baseline, 0.3.2: 202 pass,
  58 skip, "no semver update required", on both feature sets. No baseline was downloaded. The
  worktree's freshly resolved (gitignored) `Cargo.lock` named an uncached `wasm-bindgen`
  0.2.132, so the main checkout's lockfile was copied in, as the recipe's own message says.
- `just fuzz 60` (the `ifd` target, from the 34 seed files): 1,922,224 runs in 61 s, nothing found.
- `just fuzz-seeds` regenerates the three new seeds byte-identical (tree clean afterwards).
- `just decisions-audit --changed 6eab8e45`: advisory. `DEC-110` is listed with exactly its
  affected scope; the `DEC-109` and `DEC-111` writer entries come from the SPEC-104 ship commit
  after the build, not from SPEC-132.

#### The checks

1. **Acceptance criteria and tests.** Every test in `## Failing Tests` exists under its spec name,
   plus one extra (`v2_parse_takes_the_ifd0_line_only`, which checks that the `-v2` parse takes
   only the single-`|` `IFD0` line). Read against the ACs, the fixtures cover every listed shape:
   AC1's five rationals in both orders, including `0/1000`, `-78/-100` and `i32::MIN/1`; AC3's six
   malformed shapes for each tag in both orders; AC4's Canon bytes `1f 2b 3a 5a 17 7f fd 3e`, the
   Pixel 7 Pro triple, a subnormal scale and a `-0.0` offset, compared by `to_bits`; AC5's four
   precedence cases; AC6's fourteen shapes in both orders; AC7's four plane cases (the
   no-`CFAPlaneColor` case built from the raw TIFF builder, since the DNG writer always writes
   the tag); AC8; AC9's cases by `to_bits`; AC10 through `develop_into`, `develop_color_into` and
   `srgb_linear_plane_f32_into` on mono and RGGB; AC15 through the public writer. `irr ifd`
   prints the three fields (run on the K-3 III, Pixel 3a and Nikon files). The ledger row and the
   CHANGELOG entry are present. **Red first, checked independently:** the build's stub commit
   `ac34890e`, exported to a scratch folder with its own target directory, gives 17 failing and
   1 passing in `tests/exposure_noise.rs` (only `exposure_in_sensor_ifd_only_is_absent` is
   green) and 2 failing in the oracle (tier B and the Pixel 3a test). That is the handback's
   count exactly. The new test files are identical between the stub and the build.
2. **No `DEC-110` drift.** Read in `src/ifd.rs`:
   - The exposures go through the existing `ifd0_colour_rationals(tag, Some(1), ..)`, which
     reads `IFD0` only, accepts `SRATIONAL` and `RATIONAL`, and costs a count other than 1 or a
     zero denominator. It does not reduce the rational. A tag in the sensor IFD alone is never
     looked at, so it is neither read nor recorded.
   - `noise_profile_in` checks the count (2 or `2 × color_planes`, via `checked_mul`) before
     the payload, then `doubles`, then requires every function to be finite with scale above 0
     and offset at least 0. `color_planes` is the value `sensor()` already computed for the
     colour tags, and the read comes after it.
   - Precedence: the sensor IFD's `Ok(Some)` wins; otherwise `IFD0`'s result is taken. The tag
     is pushed once, and only when the final value is `None` and some read erred. So a value
     recovered from `IFD0` is not recorded (`DEC-015`), and a lost one is recorded once. When
     the plane is `IFD0`, one read is made.
   - `baseline_exposure_ev` is `f64::from(num) / f64::from(den)` per term and one `+`. There is
     no `mul_add`, and the terms are in the specified order.
   - `Container::doubles` returns `UnexpectedFieldType` before touching the payload, converts
     the count with `try_from`, caps it at `MAX_TAG_VALUES`, reads through the bounds-checked
     `payload()`, and builds each value with `f64::from_bits` of 8 bytes in the file's byte
     order. It does no float arithmetic and is `pub(crate)`.
   - The writer's `check_noise_profile` (1 or `planes` functions, the same finiteness and sign
     rule) and its `BaselineExposure` refusal (a zero denominator) accept exactly what the
     reader accepts, so AC15's "every value the writer accepts reads back" holds.
3. **Report only.** Outside `src/ifd.rs` and `src/bin/irr.rs`, the new fields appear only as
   `None` in the in-crate unit-test `Sensor` literals of `src/color.rs`, `src/demosaic.rs`,
   `src/develop.rs` and `src/plane.rs`. No develop, tone, mixer or writer path reads them.
   `src/tone.rs`, `src/dng/` and `tests/determinism.rs` are untouched by the build.
   `DEVELOP_VERSION` is `"9"` and `TONE_MAP_VERSION` is `"1"`, both unchanged. The build adds
   no `allow` attribute.
4. **Adversarial mutation.** Each mutant was applied to a scratch copy of the crate outside the
   worktree (rsync without `.git` or `target`), run, and reverted. First an unmutated control
   run: 18 and 17 passed.
   - M4 (profile from `IFD0` first): red on `noise_profile_sensor_ifd_wins` (the Pixel 3a triple
     returned in place of the Canon function).
   - M7 (always little-endian doubles): red on `doubles_reads_both_byte_orders` ("big-endian:
     true"). Re-run on `tests/exposure_noise.rs` alone, it is also red on
     `noise_profile_reads_bits_exactly`, `noise_profile_falls_back_to_ifd0` and
     `noise_profile_malformed_shapes_cost_the_field`.
   - M10 (`offset > 0`): red on `noise_profile_reads_bits_exactly` (the `-0.0` offset case read
     as `None`).
   - M12 (record on recovery): red on `noise_profile_recovered_from_ifd0_is_not_recorded`
     (recorded 1, expected 0).
   - M14 (ev in `f32`): red on `baseline_exposure_ev_is_exact`, on "1/3 in f64". The K-3 III
     value is exact in `f32`, as expected, so only `1/3` separates.
   - M16 (`srgb_linear_plane_f32_into` scaled by `2^ev`): red on
     `new_tags_change_no_develop_output`, "RGGB: well-formed tags changed an output".
   - M5 on the live oracle: with no `IFD0` fallback, tier B goes red on the real corpus, naming
     "GOOGLE-PIXEL-3A/IMG_20190918_164153.dng: noise_profile presence: ours=false,
     theirs=true", and so does `pixel_3a_noise_profile_comes_from_ifd0`.
   - **OWN-A, my own mutant (validate only the first function):**
     `functions.first().map_or(true, valid)` in place of `functions.iter().all(valid)`. It
     **survives** every shipped test, because every AC6 fixture puts its bad value in function
     0. A probe test added to the scratch copy only (three functions, with a NaN scale in
     function 3, a negative offset in function 2, or `+inf` scale in function 2, in both byte
     orders) passes on the honest code and fails under OWN-A. The library is right; the suite
     does not pin it. FU-1.
   - **OWN-B (drop the `plane_is_ifd0` guard, so `IFD0` is read twice when it is the plane):**
     survives. It is an equivalent mutant: both reads give the same result, and the tag is
     pushed once at most whatever the reads return. The guard saves a read and changes nothing
     observable. FU-2.
5. **The oracle.** Tier B really shells out. An `exiftool` shim on `PATH` that logs each call
   and then runs the real binary (`/opt/homebrew/bin/exiftool`, 13.55) saw 30 calls: 2 `-ver`,
   14 `-v2` and 14 `-T -n` (the 13 manifest DNGs once each, plus the Pixel 3a test). The
   `--nocapture` line reads "13/13 DNGs present", and both tier-B tests pass. The committed
   sample has one line per manifest DNG in manifest order, and its values match the spec's
   probed table. The comparator compares rationals as integers and profiles by count, then each
   value formatted `{:.14e}`. The red-proof's eight mutations each produce a mismatch naming the
   file and the field, as claimed: the off-by-one denominator, `25/100` as `1/4`, the 15th-digit
   change, the swap, and presence both ways for each field. The control is tool-free and, by
   construction, reader-free: it compares the sample with `Sensor`s built by hand from the
   probed table. So it proves the parse and the comparator, not the reader. The reader against
   exiftool is checked only by tier B, which is local-only, as in `colour_metadata_oracle.rs`.
6. **Panic-freedom.** `just lint-no-allow` passes (`unwrap_used`, `expect_used`,
   `indexing_slicing`, `panic` and `arithmetic_side_effects` forbidden on the lib), and no
   `allow` is added. `doubles` and `noise_profile_in` use `as_chunks`, `try_from` and
   `checked_mul`, with no indexing. The fuzz target calls `baseline_exposure_ev()` and
   `for_plane(0..4)` after `sensor()` succeeds; 60 s found nothing. The malformed seed carries a
   `1/0` exposure, a `SHORT` offset, a count-3 `IFD0` profile and a NaN sensor-IFD profile: one
   malformed shape per tag position, which is what fits in one file.
7. **The known spec slips.** The tests are right in both cases, and the spec text needs a fix at
   ship (FU-3).
   - AC9: `-1/2` with a malformed offset is `-1/2 + 0.0 = -0.5`. The test asserts
     `term(r(-1, 2))`, computed in the test, which is `-0.5`. The spec's "`-1.0`" is an
     arithmetic slip.
   - Stub colours: the spec says AC2, AC3, AC6 and AC10 are green on the stub and AC12's control
     is red. In fact AC3 and AC6 are red on the stub, because they also assert "recorded exactly
     once", which a reader that reads nothing cannot meet. AC10 is red because it first asserts
     that its fixture carries the tags. Both are stronger than the spec predicted. Only AC2 is
     green by design. AC12's control is green on the stub because it never calls the reader (5
     above). The reported counts match my own run of `ac34890e`.

#### Findings

No ship-blocker.

- **FU-1 (test gap: a bad value in a later noise function).** OWN-A survives: no shipped test
  puts a non-finite value, a zero or negative scale, or a negative offset in any function but the
  first. `DEC-110` rule 5 says "any value that is not finite", and the code checks every
  function (verified by the probe above), so the behaviour is right. A one-fixture addition to
  `noise_profile_malformed_shapes_cost_the_field` would pin it: a three-function profile on the
  RGGB plane with the bad value in function 2 or 3. Test-only; the ship can add it, or carry it.
- **FU-2 (rule-clause map overclaims on the `plane_is_ifd0` guard).** The spec's map row for
  `DEC-110` §3 "one read when the plane is IFD0" says the test reaches "the `ifd_index == 0`
  guard". The test asserts "recorded once", which holds with or without the guard (OWN-B is
  equivalent), because `sensor()` pushes the tag at most once. The guard is an efficiency, not a
  behaviour. Nothing to fix in code. The ship could reword the row, or note in the reflection
  that the guard is not separately testable.
- **FU-3 (spec text, at ship).** AC9's "`-1.0` for `-1/2` with a malformed offset" should read
  `-0.5`. In `## Failing Tests`, the stub-colour paragraph should read: AC2 green on the stub by
  design; AC3, AC6 and AC10 red on the stub; AC12's control green on the stub (tool-free and
  reader-free). These are the build's own deviations 1 and 2, confirmed.
- **FU-4 (tier B tolerance, minor).** Tier B `continue`s past an absent corpus file after the
  loud skip, and prints "N/13" without asserting 13, the same shape as
  `colour_metadata_oracle.rs`. It also checks `malformed_tags` only on the Pixel 3a, not on all
  13 files. On this machine all 13 are present and the K-3 III's only malformed tag is the known
  `BlackLevelRepeatDim` (50713), as `DEC-110` says. No change needed for ship; worth knowing if
  the corpus is ever partial.

### Cost self-report

- **Tokens (total):** 16,240,061 (a floor, before the handback commit)
- **Estimated USD:** 10.99
- **Duration (minutes):** about 35 of session time (wall clock longer: `just test` with the corpus
  runs for about 20 minutes)
- **Source of the number:** this session's own transcript
  (`05929770-8eee-4464-9d9e-53136c3dbf0c.jsonl`), deduplicated by `message.id` with the largest
  `output_tokens` per message, per `docs/cost-tracking.md` "Measuring a cycle" (basis:
  transcript). No subagents.

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none in the build beyond the three it reported, all confirmed as spec-text slips (FU-3).
  - Process: this verify ran `just advance-cycle SPEC-132 ship` itself, as its brief said. The
    SPEC-130 verify it was modelled on left that to the ship.
- **Follow-up work identified:**
  - FU-1 (one test fixture) and FU-3 (spec wording) for the ship; FU-2 and FU-4 are notes.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The stub-colour paragraph contradicts the ACs' own "recorded exactly once" clauses, so a
   cold reader has to work out which is right before trusting the red-first claim. Running the
   stub commit settled it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. One note for later verifies: never share a `CARGO_TARGET_DIR` between two checkouts of
   the same package version. My first stub run did that and served the build's artifacts, so it
   showed the stub mostly green. A private target directory gave the true 17/1.

3. **If you did this task again, what would you do differently?**
   — Design the own-mutant first, from the rule's quantifiers ("any value", "every function"),
   before reading the fixtures: that is where OWN-A came from, and it is the one that found
   something.
