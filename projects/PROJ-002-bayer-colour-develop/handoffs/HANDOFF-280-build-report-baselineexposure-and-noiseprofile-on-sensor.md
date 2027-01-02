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
  id: HANDOFF-280
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-31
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
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 17805245           # REAL combined count — what cost-audit reads
  estimated_usd: 13.30             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 40
  branch: feat/spec-132-exposure-noise-metadata
  pr: 564
  completed_at: 2027-01-01         # YYYY-MM-DD
  notes: "A FLOOR measured over transcript 40e315f0-7051-4a57-a203-5c8eb346730b.jsonl (the session id in this session's tasks path) after the PR was opened, before the handback commit: 83 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 168, cache-creation 250,455 (all 1-hour), cache-read 17,472,485, output 82,137, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit and push come after. Spec deviations: AC9's quoted -1.0 is an arithmetic slip (the test asserts the expression, -0.5); AC3, AC6 and AC10 are red on the stub, not green, and AC12's tool-free control is green on it."   # if unusual; double-quote it — an unquoted " #" starts a YAML comment
---

# HANDOFF-280: Build SPEC-132, report `BaselineExposure` and `NoiseProfile` on `Sensor`

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `SPEC-132` to `claude-opus-5` (acting as `implementer`, a separate
Claude Code session in its own worktree) for the **build** cycle. The task is to add three report-only fields to
`Sensor`, two small types, three tag constants and one stops helper, in the shape `DEC-110` fixes. No existing
output may change by a bit.

**Start only when** the design PR (SPEC-132, DEC-110, STAGE-049, this file) is merged to `main`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-002-bayer-colour-develop/brief.md`
- **Stage:** `./projects/PROJ-002-bayer-colour-develop/stages/STAGE-049-report-exposure-and-noise-metadata.md`
- **Spec:** `./projects/PROJ-002-bayer-colour-develop/specs/SPEC-132-report-baselineexposure-and-noiseprofile-on-sensor.md`.
  The contract is AC1 to AC15, the failing tests, the rule-clause map, mutants M1 to M16 and the probed values in
  `## Implementation Context`.
- **Decision:** `./decisions/DEC-110-sensor-reports-baselineexposure-and-noiseprofile-verbatim-and-never-applies-them.md`
  (proposed; accepted at ship).
- **Build prompt:** `./projects/PROJ-002-bayer-colour-develop/specs/prompts/SPEC-132-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-110`: the fields, types, IFD precedence, malformed classes, the helper's arithmetic, and "report only".
- `DEC-012`, `DEC-015`: interpretation-class tags cost their field alone; record a tag only when its value was lost.
- `DEC-049`: `Sensor` is sealed `#[non_exhaustive]`, so new fields are additive; `test_fixture` is how tests build one.
- `DEC-078` §7.1: count-0 and zero-denominator shapes are malformed. Its develop refusal does **not** apply here.
- `DEC-033`: basic-operations `f64`, no fused multiply-add.
- `DEC-089` §4: the tone exposure range the rustdoc cites.

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: tests land first against a stub and are seen red; the
  oracle ships with its red-proof and control.
- `no-panics-on-untrusted-input`: no indexing, no `unwrap`, no unchecked arithmetic in `src/`; the `DOUBLE` reader
  checks type, caps count and bounds the payload before reading.
- `provenance-recorded-per-algorithm`: one ledger row, class 1. No RAW engine's source may be read.
- `library-not-application`: no I/O in `src/`; exiftool runs only from tests.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `one-spec-per-pr`.

### Prior related work

- `SPEC-026` (the colour metadata on `Sensor` and its exiftool oracle, the pattern to copy).
- `SPEC-089` (the shape rules `ifd0_colour_rationals` implements).
- `SPEC-081` (the writer's `BaselineExposure`; AC15 reads it back).
- `SPEC-104` (PROJ-007, PR 558): writes `NoiseProfile` and added `NoiseFunction` to `src/ifd.rs`. Reuse
  it; do not touch the writer.

## Expected Deliverables

- Every test in SPEC-132's `## Failing Tests` passes; no existing assertion moves.
- The fields, types, constants, helper, `doubles`, `irr ifd` lines, fuzz calls and three seeds, the ledger row, the
  `CHANGELOG.md` entry and the committed exiftool fixture.
- A PR against `main` from `feat/spec-132-exposure-noise-metadata`. Its description lists this handoff, the spec,
  stage, project and decisions, "new DEC: none (DEC-110 was proposed at design)", the provenance row, the red-first
  evidence and the M1 to M16 results.
- The gates, run and named in the handback:
  - `just test` (no extra arguments; it already passes the all-features flag), with `$IRRADIANCE_CORPUS_DIR` set;
  - `just lint`, `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`, `just fmt-check`;
  - `just doc-check`;
  - `just wasm-check`, `just msrv`, `just validate`, `just decisions-index --check`;
  - `just semver-check-offline` against the newest cached released baseline, `minor`. Name it. Do not download one;
  - `just fuzz-seeds`, then the `ifd` target for 60 seconds.

## Out of Scope

- Applying either value, computing `2^ev`, filling in defaults.
- `BaselineNoise`, `BaselineSharpness`, `LinearResponseLimit`, extra profile IFDs.
- `src/dng/` (the writer) and SPEC-104; `tests/` files of SPEC-131 (PR 552).
- Adding the three Leica PB files to the manifest.

## Watch-outs (read before the first edit)

- **Exposure is compared as a rational, not a decimal.** exiftool's `-n` decimal for the K-3 III is rounded; parse
  the `(num/den)` from `-v2`.
- **The corpus cannot separate IFD precedence.** Its two `NoiseProfile` copies are equal; M4 is caught only by the
  synthetic `noise_profile_sensor_ifd_wins`.
- **Stubs that satisfy "None".** AC2, AC3, AC6 and AC10 are green on a stub by design; their teeth are the mutants.
  Record each mutant's red in the handback.
- **`ColorPlanes` is already computed.** Reuse the `color_planes` value in `sensor()`; do not recompute it.
- **Line numbers** were read at `0141b4f9`. If more writer work has merged since, find the code by name.
- **`NoiseFunction` already exists** (`src/ifd.rs:679`). Do not redefine it.
- **Corpus files are read only.** Put no photograph's path or location in the repo beyond the manifest paths
  already committed.
- Commit bodies are plain prose with no code tokens, or the push is rejected. Use `/usr/bin/git` and stage explicit
  paths.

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

- **Branch / PR:** `feat/spec-132-exposure-noise-metadata`, https://github.com/jysf/irradiance/pull/564
- **Completed at:** 2027-01-01
- **All acceptance criteria met?** Yes, AC1 to AC15. There are three notes on the spec's own text under "Deviations".
- **Commits:** `ac34890e` adds the stub and the tests (red). `7f7a819a` adds the reads, `doubles`, `irr ifd`, the fuzz calls and seeds, the ledger row and the changelog. `465faa2d` advances the cycle.
- **Probes:** Every value in the spec's `## Implementation Context` was re-checked against exiftool 13.55 on the 13 manifest DNGs before the fixture was committed. All of them agreed, including the Pixel 3a having its profile in `IFD0` only.
- **Red first:** `tests/exposure_noise.rs` had 17 failing and 1 passing on the stub. The one passing test, `exposure_in_sensor_ifd_only_is_absent`, is green by design. Oracle tier B had 2 failing. The first failure was `L1021223.DNG: baseline_exposure: ours=None, theirs=Some((0, 100))`.
- **Mutants:** each was applied by hand, run against its named test, then reverted. All went red:
  - M1 (exposure from the sensor IFD): `exposure_reads_verbatim_from_ifd0`.
  - M2 (reduce the rational): the same test, where 25/100 read as 1/4.
  - M3 (no zero-denominator check): `exposure_malformed_shapes_cost_the_field`, where 1/0 was kept.
  - M4 (profile from `IFD0` first): `noise_profile_sensor_ifd_wins`.
  - M5 (no `IFD0` fallback): `noise_profile_falls_back_to_ifd0`, and on the corpus `pixel_3a_noise_profile_comes_from_ifd0`.
  - M6 (scale and offset swapped): `noise_profile_reads_bits_exactly`.
  - M7 (always little-endian): the big-endian half of `noise_profile_reads_bits_exactly`.
  - M8 (any even count): `noise_profile_malformed_shapes_cost_the_field`, on count 0. A variant that excludes 0 is red on "count 4 on a 3-plane CFA".
  - M9 (`scale >= 0`): the same test, on `scale == 0.0`.
  - M10 (`offset > 0`): `noise_profile_reads_bits_exactly`, where a -0.0 offset was refused.
  - M11 (no finiteness check): `noise_profile_malformed_shapes_cost_the_field`, on a +inf scale.
  - M12 (record on recovery): `noise_profile_recovered_from_ifd0_is_not_recorded`.
  - M13 (ev ignores the offset): `baseline_exposure_ev_is_exact`, on -1/2 + 1/2.
  - M14 (ev in f32): the same test, on 1/3.
  - M15 (`for_plane` never broadcasts): `for_plane_broadcasts_one_and_indexes_many`, on plane 1.
  - M16 (`srgb_linear_plane_f32_into` scaled by 2^ev): `new_tags_change_no_develop_output`, on the RGGB fixture.
- **Gates:** all pass.
  - `just test` with `IRRADIANCE_CORPUS_DIR` set: 1,541 passed, 0 failed, 1 ignored. Tier B covered all 13 DNGs.
  - `just lint`, `lint-ci`, `lint-no-allow`, `lint-fuzz`, `fmt-check`, `doc-check`, `wasm-check`, `msrv`, `validate` and `decisions-index --check`: all passed.
  - `just semver-check-offline 0.3.2 minor` (cached released baseline 0.3.2): 202 checks pass, "no semver update required".
  - `just fuzz-seeds`: left the tree clean.
  - `just fuzz 60` (the `ifd` target): 2,064,381 runs in 61 s, nothing found.
- **Moved assertions:** none. No determinism pin or hash changed.

### Cost self-report

- **Tokens (total):** 17,805,245. This is a floor, taken before the handback commit.
- **Estimated USD:** 13.30
- **Duration (minutes):** 40
- **Source of the number:** The session transcript `40e315f0-7051-4a57-a203-5c8eb346730b.jsonl`, deduplicated by message.id with the largest output_tokens each (`basis: transcript`).

### Drift and new artifacts

- **New decisions emitted:**
  - None. `DEC-110` was proposed at design.
- **Deviations from spec:**
  - AC9 quotes "`-1.0` for `-1/2` with a malformed offset", but -1/2 + 0 = -0.5. The test asserts the expression the spec fixes, which is -0.5.
  - The spec says AC3, AC6 and AC10 are green on the stub. They were red, because AC3 and AC6 also assert "recorded exactly once", and the AC10 test first checks that its fixture carries the tags. AC12's control was green on the stub, because it is tool-free and built by hand from the probed table, so it cannot depend on the reader. The spec listed it as red.
  - AC6's "NaN, +inf, -inf" is covered by four fixtures: a NaN scale, a +inf scale, a +inf offset and a -inf offset. A +inf offset is the only case that needs the finiteness check.
  - `ac34890e` also broke compilation of the lib unit tests, because the `Sensor` literals in `src/{color,demosaic,develop,plane}.rs` needed the new fields. `7f7a819a` fixed this.
- **Follow-up work identified:**
  - None new.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The stub-colour claims (which tests are green on the stub) didn't match the ACs' own "recorded exactly once" clauses, and the AC9 arithmetic slip. Neither blocked the work.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The in-crate unit-test `Sensor` literals in four other `src/` files. Every new `Sensor` field touches them, even though the spec lists only `src/ifd.rs`.

3. **If you did this task again, what would you do differently?**
   — I would add the new fields to the in-crate test literals in the stub commit, so every commit compiles.
