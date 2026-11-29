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
  id: HANDOFF-217
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-29
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-108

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
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 10201076           # REAL combined count — what cost-audit reads
  estimated_usd: 7.78              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 34
  branch: feat/spec-108-thread-warped-gather
  pr: 391
  completed_at: 2026-11-29         # YYYY-MM-DD
  notes: "A FLOOR measured before the commit and the PR over transcript be221e7e-c968-4cd6-a46c-23e5a7fabb7c.jsonl (57 unique message.ids, all claude-opus-5-5, no subagents): input 122 + cache-creation 175,621 (all 1-hour) + cache-read 9,984,276 + output 41,057, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript's first-to-last timestamp. The PR and CI watch are not counted."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-11-29
---

# HANDOFF-217: Thread the warped colour gather, bit-identical for any thread count

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-108` to `claude-opus-5` (acting as
implementer) for the **build** cycle: the threaded colour forms run the warped colour
develop in two banded phases (`DEC-092`) instead of falling back to one thread, with every
output unchanged, and the T = 8 sweep measured against the SPEC-107 baseline.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-108-thread-the-warped-colour-gather-bit-identical-for-any-thread.md`
  ("The design", the acceptance criteria and the failing tests are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The prototype the design measured:**
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/spec-108-design-prototype.diff.txt`
  (outside the repo; it applies to `df8a99e`; not lint-clean, see the spec's Notes)

### Decisions that apply

- `DEC-092` (new, proposed) — the two phases, why they are bit-identical, every orientation,
  the memory, and what the ring spec after this one must keep. Accepted at ship.
- `DEC-088` item 2 — the warped colour develop this spec threads; its last bullet (the
  fallback) is what changes.
- `DEC-087` item 4 — the CA delay ring and its rows form, which phase 1 copies.
- `DEC-044` — the threaded forms' banding and its transposing fallback, which stays for the
  unwarped body.
- `DEC-091` — the measurement rule; AC5 and AC6 are ratios against named baseline rows.
- `DEC-009` — the panic-free lints: checked or saturating arithmetic, no indexing.

### Constraints that apply

- `no-panics-on-untrusted-input` — no new panicking path; `run_row_bands` already re-raises
  only a kernel panic, and none of the kernels can panic.
- `no-new-top-level-deps-without-decision` and `no-copyleft-dependencies` — no new
  dependency; `std::thread::scope` only.
- `#![forbid(unsafe_code)]` — the disjoint bands come from `split_at_mut_checked`.

### Prior related work

- SPEC-051 (`develop_color_bands_with`, `run_row_bands`) — the threaded shape to follow.
- SPEC-099 (`srgb_linear_plane_rows_shifted`) — the CA rows form.
- SPEC-100 (PR 377) — the warped body and the tests that compare thread counts.
- SPEC-107 (PR 387, 389) — `just perf-bench` and `reports/perf/stage-041-baseline.toml`.

### Facts the design probe measured (2026-11-29, this machine)

Mac16,8, M4 Pro, 14 logical cores, rustc 1.99.1, release, `just perf-bench`, the prototype
on `df8a99e`. Every digest below equals `DEVELOPED_PINS` and its single-thread form, and
every run exited 0 against the committed baseline.

- At T = 8, best of 5: Q3 `colour_u16_threaded` 586 ms (0.14×), 1,070.6 MB;
  `colour_f32_threaded` 587 ms, 1,433.8 MB. SL3 592 / 596 ms, 1,058.2 / 1,419.7 MB.
  Q2 442 / 445 ms, 853.3 / 1,133.8 MB.
- The Q3 at T = 1 to 33 (13 values) gave `3a822d1812f19464` every time. T = 2 took 0.52×,
  T = 4 0.27×, T = 14 0.11×. The peak grows by about 1 MB per band.
- The tier-A tests `tests/threaded.rs` and `tests/colour_warp.rs` passed unchanged on the
  prototype, so they did not catch anything wrong in it; the spec's mutants say what they
  must catch.
- The Q3, SL3 are orientation 8 and the Q2 orientation 1; the CA halo is 3 rows on all three.
- Body names for `--body` are manifest paths (for example `LEICA-Q3-PB/leica_q3_01.dng`);
  a short name such as `q2` matches nothing and still exits 0.

### Watch-outs found at design

- Keep the single-thread warped body exactly as it is; `threads <= 1` stays a straight
  call to the single-thread entry.
- Run the checks once, on the calling thread, through the same function the single-thread
  entry uses, so the error order cannot drift.
- Phase 1 under the CA step must develop `H` rows each side of its band and keep only its
  own rows; without the halo the output differs at band edges.
- Phase 2 must visit orientations 5 to 8 in tiles (`ORIENT_TILE`, `src/develop.rs:1177`),
  or the transposed reads thrash the cache.
- The full sweep takes about 12 minutes. Run it in the background from a clean commit, on a
  quiet machine, and say in the handback what else was running.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/color.rs` change (and `src/develop.rs` if needed) implementing `DEC-092`, with
  the doc text the spec lists moved.
- The four failing tests in the spec passing, and each of the five pre-registered mutants
  shown red by a temporary patch, with the failing test named in the handback.
- `reports/perf/spec-108.toml`: the full `just perf-bench` sweep at the defaults from a
  clean commit of the build branch, exiting 0 against the committed baseline.
- In the handback: the AC5 and AC6 rows (time and peak as ratios against the baseline), the
  AC7 rows outside the noise band if any, and the sweep's wall time.
- One `CHANGELOG.md` `[Unreleased]` line.
- `just test`, `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
  `just wasm-check` and `just validate` green. A PR against `main` from
  `feat/spec-108-thread-warped-gather`, referencing HANDOFF-217, SPEC-108, STAGE-041,
  PROJ-006 and DEC-092.

## Out of Scope

- The camera-RGB ring (SPEC-100 FU-3), dropping the green plane, and any memory reduction.
- The unwarped colour develop's orientations 5 to 8, the sensor-geometry planes, the mixer,
  the developed mix and the CA step's own speed (SPEC-099 FU-8).
- Any output change, a public API change, a new dependency, `unsafe`, or a CI time gate.
- Replacing `reports/perf/stage-041-baseline.toml`.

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

- **Branch / PR:** `feat/spec-108-thread-warped-gather`, PR: https://github.com/jysf/irradiance/pull/391
- **Completed at:** 2026-11-29
- **All acceptance criteria met?** yes. AC7 had one row outside its band on the
  first sweep (Pixel 7 Pro `colour_f32_threaded` 1.11x time, peak 1.00x); a re-run
  gave 1.07x, inside the band. That row runs the unwarped banded path this spec does
  not change; the machine's load average was 7 to 12 during both runs.

**What landed.** `develop_color_warped` takes a thread count. At `threads >= 2` it
calls `fill_camera_banded` (phase 1: `run_row_bands` over `ActiveArea` rows; each
band runs `develop_rows_banded` over its sensor rows, or, with the CA step, over its
rows plus `H` each side through a band-local `CaDelay` keeping only its rows; each
pixel goes to its `ActiveWindow` slot less the band's first) and then
`gather_warped_banded` (phase 2: `run_row_bands` over output rows; each band walks
`for_each_cropped_active_pixel_in_rows`, the single-thread map and tiles over a row
range, and stores into its own slice at `out - oy0*ow`). `threads <= 1` runs the
unchanged single-thread body. The checks run once, through
`develop_color_into_with_threads` / `develop_color_f32_into_with_threads`, which the
single-thread entries also call with `1`. `src/develop.rs` gains the row-range forms
of `for_each_out_pixel` and `for_each_cropped_active_pixel` (the whole-range forms now
call them); `src/demosaic.rs` gains `band_count`, which `run_row_bands` uses.

**AC1.** `color::tests::threaded_warped_colour_takes_the_banded_path` calls the
threaded entries' private bodies (`develop_color_into_threaded_bands`,
`develop_color_f32_into_threaded_bands`), which return the warped body's two band
counts or `None`. On `main` the test cannot compile (the observation point does not
exist); with the fallback restored (mutant 1) it fails, and it passes on the build.

**Mutants** (temporary patches, each reverted; tier-A tests run on each):

1. Fallback kept (warped sensor routed to `develop_color_into`): red in
   `threaded_warped_colour_takes_the_banded_path` only, as the spec predicted.
2. Phase 1 develops the band without its `H` halo: red in
   `colour_warp::ac8_threads_give_the_same_bytes`,
   `threaded::threaded_colour_develop_with_a_mandatory_warp_equals_single_threaded`
   and the AC1 unit test.
3. Phase 1 writes at the `ActiveArea` slot without the band's `- a0*aw`: red in
   `ac8_threads_give_the_same_bytes`, `ac2_unchanged_cases_are_bit_identical`, the
   threaded test and the AC1 unit test.
4. Phase 2 drops orientation 8's horizontal flip (orientation 5's map): red in
   `ac8_threads_give_the_same_bytes`, the threaded test and the AC1 unit test.
5. Phase 2 band offset `out` instead of `out - oy0*ow`: red in
   `ac8_threads_give_the_same_bytes`, `ac2_unchanged_cases_are_bit_identical`, the
   threaded test and the AC1 unit test.

**Bit-identity.**

- Tier A: `tests/threaded.rs` (every Bayer phase, orientations 1 to 8, T = 1, 2, 3, 4,
  5, 7, 8, 13, 64) and `tests/colour_warp.rs` AC8 (every variant, three set shapes,
  orientations 1 to 8, T = 2, 3, 4, 5, 7, 8, 13, 64) pass, `u16` and `f32`.
- Tier B: `leica_colour::ac7_the_opcode_files_develop` with the corpus passes: the Q2,
  Q3 and SL3 single-thread forms equal `DEVELOPED_PINS`, and the threaded `u16` and
  `f32` forms equal them at T = 2, 3, 4, 5, 7, 8, 13 and 16.
- The perf sweep: every digest on all six bodies equals the baseline, every threaded
  form equals its partner, the scratch mix equals the mix; exit 0.
- A wider throwaway sweep (not committed), `main` at `02389ea` against this branch,
  over all 16 DNGs in the corpus: the mono develop, `colour_u16`, `colour_f32` and both
  threaded forms at T = 2, 8 and 13, 144 lines of digests or refusals, identical.

**The sweep** (`reports/perf/spec-108.toml`, built from `bd0b206`, clean; M4 Pro,
best of 5, T = 8; wall time 10 min 13 s; Safari, the desktop app and other sessions
idle but open, load average 5 to 8):

- Q2 `colour_u16_threaded` 461.9 ms (0.13x, bound 0.20x), peak 853.7 MB (1.01x, bound
  1.02x); `colour_f32_threaded` 486.4 ms (0.15x), 1,133.7 MB (1.01x).
- Q3 `colour_u16_threaded` 605.8 ms (0.14x), 1,070.6 MB (1.01x);
  `colour_f32_threaded` 598.6 ms (0.14x), 1,432.9 MB (1.01x).
- SL3 `colour_u16_threaded` 619.0 ms (0.14x), 1,058.6 MB (1.01x);
  `colour_f32_threaded` 609.8 ms (0.14x), 1,421.0 MB (1.01x).
- AC7: every other row within 10 % time and 2 % peak except the Pixel row above
  (1.11x, re-run 1.07x). The highest others: Pixel `colour_u16_threaded` 1.04x, M11
  `develop` 1.09x, SL3 `developed_mix` 1.04x. Every peak is 1.00x.

**Gates.** `just test` (with the corpus; 1,077 passed, 0 failed, 1 ignored), `just lint`, `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`, `just wasm-check`, `just semver-check` (no semver update required) and `just validate` all exit 0 on macOS. Linux is CI's leg.

### Cost self-report

- **Tokens (total):** 10,201,076 (floor)
- **Estimated USD:** 7.78
- **Duration (minutes):** 34
- **Source of the number:** the session transcript, deduplicated by `message.id`
  (docs/cost-tracking.md "Measuring a cycle"); a floor taken before the PR's CI watch.

### Drift and new artifacts

- **New decisions emitted:**
  - none (`DEC-092` stays proposed until ship)
- **Deviations from spec:**
  - AC1's observation point is the threaded entries' private bodies returning the
    warped body's band counts, one of the options the spec allowed.
  - Phase 2's tiles come from a row-range form of the single-thread walk
    (`for_each_out_pixel_in_rows`), so the tile size is `ORIENT_TILE` and orientations
    1 to 4 stay row-major, as the single-thread gather. `crop_source_coords` stays
    private.
  - `develop_color_warped` now has eight parameters and carries
    `allow(clippy::too_many_arguments)`, like its neighbours.
  - Mutant 4's patch drops orientation 8's horizontal flip inside phase 2 rather
    than swapping the whole map; same class.
- **Follow-up work identified:**
  - none new; the ring (SPEC-100 FU-3) is next on the stage backlog, as planned.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. "Corpus sweep, main against the branch" could mean the perf
   sweep's baseline comparison or a whole-corpus diff; I did both.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Write the mutant patches against post-`cargo fmt` text from the start; two of
   them missed their anchors the first time.
