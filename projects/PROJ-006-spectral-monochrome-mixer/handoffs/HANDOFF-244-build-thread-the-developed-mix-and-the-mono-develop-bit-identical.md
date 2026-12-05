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
  id: HANDOFF-244
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-121

project:
  id: PROJ-006
  stage: STAGE-041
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
  tokens_total: 19278612            # REAL combined count — what cost-audit reads
  estimated_usd: 13.41              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 95
  branch: feat/spec-121-threaded-develop
  pr: 461
  completed_at: 2026-12-05         # YYYY-MM-DD
  notes: "FLOOR measured after the PR opened, before the CI wait, over transcript 3407fd5d-90f0-439e-9398-53c7e355e085.jsonl (90 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 190 + cache-creation 228,442 (all 1-hour) + cache-read 18,984,744 + output 65,236, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x). The ship re-sums."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-244: Thread the developed mix and the mono develop, bit-identical for any thread count

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-121` to `claude-opus-5` (acting as
implementer) for the **build** cycle. Three additive public entries
(`develop_with_into_threaded`, `develop_with_scratch_into_threaded`,
`scratch_len_threaded`) run the develop, the mono develop and the developed mix alike,
over caller-passed scoped threads by bands of rows (`DEC-102`), every output byte equal to
`develop_with_into`'s at every thread count; the mix's threaded scratch is one band region
per band, checked exactly.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md` (onyx's
  DEC-129 reply: the three conditions)
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate; judge time on rounds)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-121-thread-the-developed-mix-and-the-mono-develop-bit-identical.md`
  (the prototype's numbers, the acceptance criteria, the failing tests, the rule-clause
  map, the mutants and the moved assertion are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`):
  `spec-121-design-findings.md`; **`spec-121-design-failing-tests.diff.txt` (apply it
  first, `git apply`, against `main` `79477a6`; rustfmt-clean)**;
  `spec-121-design-red-on-main.txt`; `spec-121-design-prototype.diff.txt` (not lint-clean,
  `PROTOTYPE` comments; the shape, not the final code); `spec-121-design-thread-sweep.rs.txt`
  (copy it to `examples/` in a scratch worktree, never commit it);
  `spec-121-design-rounds-output.txt`; `spec-121-design-mutants.txt`.

### Decisions that apply

- `DEC-102` (proposed by this design): the six rules. Accepted at ship, with amendment
  lines in `DEC-060` §2 and `DEC-095` item 3.
- `DEC-101` and its acceptance section: the mono develop's passes, the normalise before
  any warp band, crop-column bands under 5 to 8.
- `DEC-095` items 2 to 4: the framed warp, the mix's one strip (now `B` bands), the CA
  column table.
- `DEC-093` item 3: `run_bands`, `carve_ring_segments` (the transposed segment carve).
- `DEC-092`, `DEC-044`: bit-identity by construction; the band halo.
- `DEC-060` §1 and §2: exact scratch; no allocation in the single-thread scratch form.
- `DEC-091` items 7 to 9: rounds. `DEC-009`: the panic-free lints.

### Constraints that apply

- `no-panics-on-untrusted-input`: every band slice, region and index stays total for any
  geometry and thread count (one-pixel crops, more threads than rows, `usize::MAX`
  threads). `get`, never indexing.
- `oracle-must-be-shown-red`: each pre-registered mutant red, with the failing test named,
  in a scratch copy, never left in `src/`.
- `test-before-implementation`: apply the failing tests first and watch them fail.
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]`: none.

### Prior related work

- SPEC-120 (PRs 455 to 459): the mono develop's framed warp and in-place normalise this
  tiles; its verify's F-4 and F-5.
- SPEC-108 / SPEC-109 (PRs 390 to 400): the threaded colour develop, `run_bands`, the
  segment carve, how its ceilings were judged.
- SPEC-051 (`DEC-044`): `run_row_bands`, the scoped-thread entries.
- SPEC-113: `perf-bench --rounds --against`.

### The design's probe, in brief

Mac16,8, M4 Pro, 14 cores, release, scratch worktrees of `main` `79477a6`.

- The failing tests pass on the prototype (13); `main`'s suite on it: 1,189 passed, 2
  failed (the two source-text tests listed as moves). Red on `main`: the two new binaries
  do not compile; `entries_for_cfa_and_mono` fails.
- Seven mutants red (1, 2, 5, 6, 7, 8, 10), each on the tests the spec names.
- Corpus sweep: 672 lines over 17 DNGs (568 develops, 104 refusals), each at threads 2, 8 and 64 through both threaded entries (4,032 threaded calls against `develop_with_into`): zero mismatches, 12 min 50 s (`spec-121-design-thread-sweep-output.txt`).
- Five rounds, T = 8, threaded over single-thread in one binary: mix 0.129 to 0.136 (Q3
  2,286 to 303 ms); mono develop 0.170 to 0.177 on the warped Leicas (Q3 404 to 69 ms; the
  single-threaded fix is about 20 ms of it), 0.131 on the M11 and Pixel 7 Pro. Peaks:
  `develop_threaded` +0.5 MB, `developed_mix_threaded` 1.010x to 1.014x.
- **The prototype's single-thread rows against `main`: M11 `develop` 1.155 (disjoint)**,
  the mix rows 1.007 to 1.035, the warped `develop` rows 0.986 to 1.028. Its per-pixel
  band offset (a `checked_sub` in the unwarped gather; the mix sink's `first`) costs the
  one-band path; keep the single-thread hot loops as `main` has them.

### Watch-outs

- **The fix is order-dependent.** A bad pixel's median includes neighbours the raster
  walk already fixed; do not band `copy_and_fix_bad_pixels` (mutant 5 shows why).
- **Two scopes, not one.** The normalise's bands must be joined before the warp's start;
  the warp's taps reach any `ActiveArea` row.
- **Orientation maps.** Output row `oy` is crop row `oy` (1, 2), `ch − 1 − oy` (3, 4),
  crop column `oy` (5, 6), `cw − 1 − oy` (7, 8) (`output_coords_from_crop`,
  `src/develop.rs` near `:656`). At one thread every range is the whole crop, so only
  threads ≥ 2 can show a wrong map; the failing tests run 2, 3, 4, 7, 8 and 64.
- **`perf-bench --against` and the new rows.** `main`'s binary has no `develop_threaded`
  or `developed_mix_threaded`; with `--entry develop` those rows print "no children" and
  the run exits 1 for that alone. Judge the threaded rows within the branch's binary
  (`--rounds 5` without `--against`), the single-thread rows against `main`.
- **The alloc binary counts every thread** and serialises its tests with a lock; add it to
  `app.just:60`'s debug re-run with the other `*_alloc` binaries.

## Expected Deliverables

- Code changes implementing SPEC-121's acceptance criteria; the failing-tests diff applied
  and passing; the moved assertion; the rustdoc and module doc; the `CHANGELOG` "Added"
  entry; the two `perf-bench` rows.
- `reports/perf/spec-121.toml` (the full sweep at the defaults) and the rounds output in the
  handback.
- A PR against `main` from `feat/spec-121-threaded-develop`, its description per
  AGENTS.md §13: this handoff, SPEC-121, STAGE-041, PROJ-006, `DEC-102`, `DEC-101`,
  `DEC-095`, `DEC-093`, `DEC-060`; any new `DEC-*`; provenance "none — no new algorithm";
  oracle: the single-thread develop as the oracle, the red-proof mutants.

## Out of Scope

- Threading the bad-pixel fix; any single-thread entry's behaviour, scratch or allocations.
- A threaded colour develop with options, a threaded `develop_into`, the threaded
  sensor-geometry entries.
- The harness's [XS] edges (an exact-match `--entry` included).
- Any output change or version bump; a dependency; `unsafe`.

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

- **Branch / PR:** `feat/spec-121-threaded-develop`, https://github.com/jysf/irradiance/pull/461
- **Completed at:** 2026-12-05
- **All acceptance criteria met?** yes. Every measured number is inside its
  pre-registered bound on the first set of rounds; nothing was re-run.

**Red before the change (on `41ac9f4`, the failing-tests diff applied
unchanged).** `develop_threaded` and `develop_threaded_alloc` do not compile
(E0432, the three entries are unresolved); `perf_bench`
`entries_for_cfa_and_mono` fails (35 passed, 1 failed).

**The change.** As the spec's Outputs. Where it departs from the prototype:

- The one-band hot loops are main's. The unwarped gather keeps its loop in
  `crop_orient_normalize_into`, now over output rows `rows`, its band offset
  taken off `out_y` (a `u32` subtraction the compiler hoists out of the inner
  loop) rather than a `checked_sub` on every pixel's index. The mix's
  single-thread strip pass writes through `SlotSink`, main's slot write with no
  offset; only the banded sinks (`OffsetSink`, `SegmentSink`) carry one.
- `for_each_out_pixel` takes the row range (its `_in_rows` twin is merged into
  it), so `both_gathers_walk_through_the_traversal_helper` is unchanged; its
  order test passes `0..H`.
- `warp_framed_into` takes the thread count and no `out_height` (rule 6); the
  banded walk gets its rows from the orientation. `Plan.out_height` went with
  it (unused).
- `scratch_len` and `scratch_len_threaded` share one body (`scratch_len_for`),
  so the refusal order is the same by construction.

**Moved assertion.** `tests/develop_oracle.rs` `inject_orientation_identity_fault`:
rustfmt put the gather's `for_each_out_pixel` call on one line (the row range is
a shorter argument than `out_height`), so the closure body sits four columns to
the left. The needle has the new indentation, the same text, the same count
(one) and the fault is still shown red (`the_oracle_is_red_on_an_orientation_fault`
passes). The lib tests calling `warp_framed_into`, `mix_strips_with`,
`mix_strips_shifted` and `mix_needed_scratch` take one band, values unchanged.
Four `.clone()` calls on the `Copy` options in the design's two test files were
dropped for CI's clippy (`clone_on_copy`); no assertion changed.

**Mutants (AC1 to AC3, all eleven red, in a scratch copy of the tree, never in
`src/`; `spec-121-build-mutants.txt` in the notes folder).**

1. 3 and 4 unflipped in the output-row range map: `threaded_mono_develop_equals_the_single_thread_develop`, `threaded_developed_mix_equals_the_single_thread_mix`, `threaded_develop_equals_the_single_thread_develop_on_held_files`.
2. 7 and 8 as 5 and 6: the same three.
3. The framed band's first index 0: the same three.
4. The in-place normalise's offset from the `ActiveArea` row: `threaded_mono_develop_equals_the_single_thread_develop`.
5. The fix banded (band-local slices): `threaded_mono_develop_equals_the_single_thread_develop`.
6. `B` uncapped: `scratch_len_threaded_is_one_band_region_per_band`.
7. `B = 1` in `scratch_len_threaded`: `scratch_len_threaded_is_one_band_region_per_band`, `the_threaded_scratch_form_checks_its_own_length_before_any_write`, `threaded_developed_mix_equals_the_single_thread_mix`, the held files.
8. The transposed mix's segment start unflipped: `threaded_developed_mix_equals_the_single_thread_mix`.
9. The unwarped mix's output-row bands unflipped for 3 and 4: `threaded_developed_mix_equals_the_single_thread_mix`.
10. The threaded scratch checked against the single length: `the_threaded_scratch_form_checks_its_own_length_before_any_write`, `threaded_developed_mix_equals_the_single_thread_mix`, the held files.
11. The unwarped mono gather's first index 0: `threaded_mono_develop_equals_the_single_thread_develop`, the held files.

**AC5, AC10, the gates.** `IRRADIANCE_CORPUS_DIR=… just test`: 1,218 passed, 0
failed, 1 ignored (74 binaries, the `*_alloc` debug re-run with
`develop_threaded_alloc` included). `just lint-ci`, `fmt-check`, `doc-check`,
`lint-no-allow`, `wasm-check`, `validate`, `decisions-audit`, `cost-audit`: all
exit 0. `just fuzz-develop 600`: 13,879,129 runs in 601 s, no crash.
`DEVELOP_VERSION` stays `"9"`, `MONO_MIX_VERSION` `"1"`.

**AC7, the corpus sweep** (the design's example, copied into a scratch worktree
of the branch, never committed; `THREADS=2,8,64`): 672 lines (104 refusals) over
the same 16 files as the design's run, zero mismatches, 894 s (alongside the
fuzz run). The design's "17 DNGs" counts the same 16 files: its output lists 16.
Output in the notes folder, `spec-121-build-thread-sweep-output.txt`.

**AC9, peak memory** (one full `just perf-bench` from `10b2629`, 2026-12-04
23:21 to 23:29, load 8.2 to 4.3, `reports/perf/spec-121.toml`, exit 0, every
digest equal): every row on `main` at most 1.0065x its `spec-120.toml` row
(ceiling 1.02); `develop_threaded` 1.0009x to 1.0057x its `develop` (1.01);
`developed_mix_threaded` 1.0102x to 1.0140x its `developed_mix` (1.03); worst
best time 1.038x (Q3 `develop`; sanity bound 1.10).

**AC8, time** (2026-12-04 23:29 to 2026-12-05 00:03, T = 8, median-of-bests;
`spec-121-build-rounds-output.txt` in the notes folder). Threaded rows, branch
binary alone (load 4.6 to 11.7, Safari and WindowServer):

- mono `develop_threaded` (ceiling 0.24): Q3 414.2 to 69.1 ms **0.167**, Q2
  316.7 to 53.6 **0.169**, SL3 388.5 to 67.6 **0.174**, Q2 Monochrom 310.5 to
  53.1 **0.171**.
- mono `develop_threaded` (ceiling 0.20): M11 87.6 to 12.6 **0.144**, Pixel 7
  Pro 256.2 to 33.8 **0.132**.
- `developed_mix_threaded` (ceiling 0.18): Q3 2,227.6 to 296.3 **0.133**, Q2
  1,756.8 to 235.5 **0.134**, SL3 2,242.5 to 298.4 **0.133**, M11 1,093.8 to
  145.9 **0.133**, Pixel 7 Pro 454.9 to 63.6 **0.140**.

Single-thread guard, `--against` `main`'s binary (`41ac9f4`, built in a scratch
worktree with its own target; load 4.6 to 24.4 with two spikes, every slow child
replaced by the harness), ceiling 1.04: `develop` Q3 1.012, Q2 1.011, SL3 1.000,
M11 **1.023** (the prototype's 1.155 is gone), Pixel 7 Pro 1.026, Q2 Monochrom
1.017; `developed_mix` Q3 0.979, Q2 0.982, SL3 0.985, M11 1.017, Pixel 7 Pro
1.013; `developed_mix_scratch` Q3 0.984, Q2 0.989, SL3 0.991, M11 1.019, Pixel 7
Pro 1.021. The threaded rows print "no children" there and each run exits 1 for
that alone, as the handoff predicted.

### Cost self-report

- **Tokens (total):** 19,278,612 (a floor: before the CI wait; the ship re-sums)
- **Estimated USD:** 13.41 (input 190, cache-creation 228,442 at 2x, cache-read 18,984,744 at 0.1x, output 65,236; 5 and 25 USD per million)
- **Duration (minutes):** about 95 (81 to the PR, plus the CI wait)
- **Source of the number:** this session's transcript (`3407fd5d-…jsonl`),
  deduplicated by `message.id`, largest `output_tokens` each, per
  `docs/cost-tracking.md` "Measuring a cycle"; priced per component per its
  "Pricing".

### Drift and new artifacts

- **New decisions emitted:** none (`DEC-102` stays proposed; accepted at ship).
- **Deviations from spec:**
  - The moved oracle needle and the four dropped `.clone()` calls above.
  - `for_each_out_pixel` takes a row range instead of a height (its twin merged).
  - The sweep covers 16 files, not 17 (the design's count; its own output lists 16).
- **Follow-up work identified:**
  - None new. The fix and its copy remain the single-threaded part of the Leica
    mono develop (about 20 ms of 69), as `DEC-102`'s Alternatives record.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The moved-assertion note named the source-text tests but not that
   rustfmt would re-indent the oracle's needle once the call got a shorter
   argument; it cost one suite run.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — `lint-no-allow`'s forbid-level `arithmetic_side_effects` and
   `indexing_slicing` decide how the band carve is written; the prototype broke
   both. Worth one line in a build handoff that starts from a prototype.

3. **If you did this task again, what would you do differently?**
   — Run `just lint-ci` on the design's test files before the first suite run:
   two of its clippy findings were in them.
