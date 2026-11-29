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
  id: HANDOFF-219
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-29
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-109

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
  tokens_total: 37867767           # REAL combined count — what cost-audit reads
  estimated_usd: 25.85             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 70
  branch: feat/spec-109-camera-ring
  pr: 398
  completed_at: 2026-11-29         # YYYY-MM-DD
  notes: "FLOOR measured live before the PR over transcript 8585397d-1f19-41f9-b43a-a061ede625a0.jsonl (129 unique message.ids, all claude-opus-5-5, no subagents): input 264 + cache-creation 366,726 (all 1-hour) + cache-read 37,360,753 + output 140,024, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI watch are not counted; the ship re-sums."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-11-29
---

# HANDOFF-219: Stream the warped colour develop through a camera-row ring per band, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-109` to `claude-opus-5` (acting as
implementer) for the **build** cycle: the warped colour develop holds, per band of crop
rows, a ring of the camera rows its gather reads and a four-row green ring instead of the
full camera buffer and green plane (`DEC-093`), one body for every thread count and
orientation, with every output unchanged and the sweep measured against the SPEC-107
baseline and SPEC-108's verify.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-109-stream-the-warped-colour-develop-through-a-camera-row-ring-p.md`
  ("The design", the acceptance criteria, the failing tests and the eight mutants are the
  contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe:**
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/spec-109-design-probe.rs.txt`
  and `spec-109-design-probe-output.txt` (outside the repo; a scratch crate against the
  public API, no source patched; raw arithmetic, a measurement aid only)

### Decisions that apply

- `DEC-093` (new, proposed) — the band driver: row bounds of `W`, crop-row bands with the
  hostile cap, `dst` by segments, the streamed band with a camera ring and a green ring, the
  miss count. Accepted at ship.
- `DEC-092` — the threading invariance, the CA halo `H = ⌈B⌉ + 1` (its `H − 1` mutant is
  equivalent) and the `u128` band edges, all kept; its two phases are what this replaces.
- `DEC-088` item 2 — the warped colour develop; `DEC-087` item 4 — the CA delay and its rows
  form; `DEC-044` — the band traversal equals the whole plane; `DEC-042` — the fused kernel
  whose green storage becomes a parameter.
- `DEC-091` — the measurement rule; AC5 to AC7 are against named rows.
- `DEC-009` — the panic-free lints: checked or saturating arithmetic, no indexing.

### Constraints that apply

- `no-panics-on-untrusted-input` — the bound, the plan and the ring must be total on any `W`
  (non-finite values, a zero-height plane, `threads = usize::MAX`).
- `no-new-top-level-deps-without-decision` and `no-copyleft-dependencies` — no new
  dependency; `std::thread::scope` only.
- `#![forbid(unsafe_code)]` — the segments come from `split_at_mut_checked`.

### Prior related work

- SPEC-108 (PRs 390, 391, 392, 396) and HANDOFF-218 — the banded warped body this replaces,
  the AC1 report it extends, and the narrow two-column strong-CA case this spec carries.
- SPEC-099 (`srgb_linear_plane_rows_shifted`) — the CA rows form the band develop repeats.
- SPEC-093 (`develop_rows_banded_in`, caller-owned work) — the band traversal to give a green
  ring.
- SPEC-107 — `just perf-bench` and `reports/perf/stage-041-baseline.toml`.

### Facts the design probe measured (2026-11-29, this machine)

Mac16,8, M4 Pro, 14 logical cores, release; every pixel of each `ActiveArea`.

- Q2 orientation 1, Q3 and SL3 orientation 8. Reach `max |sy − y|`: 256.7, 290.6, 24.2 rows.
  One row reads at most 193, 218 and 24 rows. The per-row low and high read rows are
  monotone in `y` on all three.
- Ring per band at 16-row tiles: Q2 206 rows (10.4 MB), Q3 230 (13.2 MB), SL3 38 (2.2 MB).
  Over 8 bands: 53.6, 67.4, 12.1 MB. At 64-row tiles: 70.9, 86.7, 33.9 MB.
- Camera rows developed across bands at T = 8: Q2 1.096×, Q3 1.093×, SL3 1.023× the
  `ActiveArea` height; the busiest band 1.165×, 1.161×, 1.029× an even share. At T = 1 the
  Q2 and Q3 develop 0.978×: the warps pull inward, so the edge rows are never read.
- A chunked develop (no kernel change) costs about twice the memory and three times the
  re-developed rows (the spec's Context); that is why the green ring is in scope.

### Watch-outs found at design

- **Pins first.** Compute AC2's tier-A digests on `main` before any change and commit them;
  the old body goes, so nothing else in tier A can say the bytes did not move.
- **Kernel change alone, first.** The green indexing as a type parameter with the plane
  everywhere; gates and the unwarped perf rows unchanged before the ring is built on it.
  The plane form must stay today's code (compute row offsets once per row).
- **The bound is the risk.** It must contain every read row for every radial `W`, including a
  cubic `f` with both critical points inside the crop. `row_bounds_contain_every_read`
  brute-forces it; a non-finite or out-of-argument case takes the whole `ActiveArea`.
- **Row completion.** Gather a tile only after the last `ActiveArea` column of its last
  needed row is in the ring; the CA delay hands a row on pixel by pixel.
- **Hostile cap.** Halve the bands while the rings sum past `A_h`; the cap bounds the rings,
  not the CA halo (SPEC-100 FU-2 stands).
- **Time is tight at T = 8.** The projection is about +8 % against SPEC-108 on the Q2 and Q3
  (ceiling +10 %). If it misses, report it with the band timings; do not widen AC6.
- The full sweep takes about 12 minutes. Run it in the background from a clean commit, on a
  quiet machine, and say in the handback what else was running.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/color.rs`, `src/demosaic.rs` and `src/warp.rs` change implementing `DEC-093`, with
  the doc text the spec lists moved.
- The failing tests in the spec passing (the `main` pins, the AC1 report test, the overlap,
  hostile-cap and bound tests, the green-ring equality, `tests/colour_ring_alloc.rs`), and
  each of the eight pre-registered mutants shown red by a temporary patch (or argued
  equivalent, mutant 2), with the failing test named in the handback.
- `reports/perf/spec-109.toml`: the full `just perf-bench` sweep at the defaults from a clean
  commit of the build branch, exiting 0 against the committed baseline; the main-versus-branch
  corpus sweep's line count.
- In the handback: the AC5 to AC7 rows (peak and time, as ratios and in MB and ms), AC8 rows
  outside the noise band if any, the chosen `K`, and the sweep's wall time.
- One `CHANGELOG.md` `[Unreleased]` line.
- `just test`, `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
  `just wasm-check` and `just validate` green. A PR against `main` from
  `feat/spec-109-camera-ring`, referencing HANDOFF-219, SPEC-109, STAGE-041, PROJ-006 and
  DEC-093.

## Out of Scope

- The green ring for any other colour caller (SPEC-109 FU-1, a stage candidate line).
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

- **Branch / PR:** `feat/spec-109-camera-ring`, PR 398 (https://github.com/jysf/irradiance/pull/398)
- **Completed at:** 2026-11-29
- **All acceptance criteria met?** Yes. AC5 to AC7 are met against every pre-registered bound. AC8's three rows outside the band were re-run and matched main (details below).

**Order of work, as the prompt asked.**
- Commit 40eb85c pinned main's (ed02a01) warped digests before any change: 9 unit fixtures (`MAIN_RING_PINS`), the `threaded.rs` warped test (`WARPED_MAIN_PINS`, 4 Bayer phases) and `colour_warp.rs` AC8 (`AC8_MAIN_PINS`, 12 variant/set cases). Each digest covers orientations 1 to 8, u16 then f32.
- The pins passed on main at every T, run in a scratch worktree of main. `tests/colour_ring_alloc.rs` was red on main: the largest allocation was 98,304 B, the camera buffer.
- New fixtures (tall, tall-n1, tall-identity, overlap, hostile, hostile-huge) were pinned on main the same way.

**Bit-identity.**
- All pins hold at T = 1, 2, 3, 4, 5, 7, 8, 13 and 64, with zero misses in every tier-A test.
- `just test` with the corpus: 1,086 passed, 0 failed, including `ac7_the_opcode_files_develop` (AC3).
- Throwaway main (ed02a01) versus branch (b8f7e8f) sweep: 10 colour DNGs in the corpus, u16 and f32, at T = 1, 2, 3, 4, 5, 7, 8, 13, 16, 20 and 64. 220 lines, identical.
- In `reports/perf/spec-109.toml`, every threaded form equals its single-thread form and every digest equals the baseline.

**Perf, `just perf-bench` at the defaults from b8f7e8f, exit 0, 613 s wall.**
- Machine state: mediaanalysisd at about 1.8 cores, load 7.3 to 6.8, nothing else building.
- Q2 `colour_u16`: 3,424 ms (0.98x), 478.2 MB (0.565x).
- Q2 `colour_f32`: 3,469 ms (1.01x), 758.6 MB (0.674x).
- Q2 `colour_u16_threaded`: 499.4 ms (bound 526), 533.1 MB (0.630x).
- Q2 `colour_f32_threaded`: 506.0 ms (bound 531), 809.4 MB (0.719x).
- Q3 `colour_u16`: 4,298 ms (1.00x), 592.0 MB (0.557x).
- Q3 `colour_f32`: 4,441 ms (1.01x), 954.0 MB (0.670x).
- Q3 `colour_u16_threaded`: 614.1 ms (bound 669; 1.01x SPEC-108), 658.6 MB (0.620x).
- Q3 `colour_f32_threaded`: 631.8 ms (bound 662; 1.05x SPEC-108), 1,021.2 MB (0.717x).
- SL3 `colour_u16`: 4,569 ms (1.06x), 568.7 MB (0.542x).
- SL3 `colour_f32`: 4,722 ms (1.07x), 930.6 MB (0.659x).
- SL3 `colour_u16_threaded`: 592.3 ms (bound 692), 601.4 MB (0.573x).
- SL3 `colour_f32_threaded`: 616.8 ms (bound 682), 964.3 MB (0.683x).
- AC8: every other row is within 10 % time and 2 % peak except three. The M11 `colour_u16_threaded` (1.17x) and `colour_f32_threaded` (1.12x) re-ran back to back at 142 to 148 ms on both main and this branch, so they are noise. The Pixel `colour_f32_threaded` (1.83x) re-ran at 56.8 ms.

**Tile height K = 16.** Measured with K = 16, 32 and 64 on the Q3 and Q2, u16, single and T = 8:
- Time moved by at most 0.6 % (Q3 T = 8: 676.7, 674.9, 674.3 ms on the first gather; Q3 single: 4,806, 4,818, 4,813 ms).
- Peak rose with K: Q3 T = 8 659.3, 665.6, 678.0 MB; Q2 T = 8 529.6, 534.3, 545.3 MB.
- So the smallest K was chosen.

**A first-build regression, fixed in b8f7e8f.**
- The first ring build ran about 12 % slower than main: Q3 single 4,806 against 4,308 ms, Q2 T = 8 532 against 462 ms.
- `sample` profiles put it in the gather's per-read slot lookups and the per-pixel orientation mapping.
- The gather now builds a per-tile table of row offsets, where the checked index is the miss test, and resolves each output row segment once per tile row.
- Bytes unchanged. Q3 single fell to 4.34 s, against main's 4.27 to 4.33 s on the same run.

**Mutants.** Each ran in a scratch copy of the crate with its own target directory, so none could be left applied in `src/`. All were re-run after b8f7e8f.
1. Bound drops the critical-point candidates: red, `row_bounds_contain_every_read`.
2. Bound's one-row widening removed: red only through `the_hostile_cap_halves_the_bands`, which pins exact bounds. It moves no byte and causes no miss anywhere, so it is equivalent in effect, as the spec foresaw. A read row is an integer the candidates already reach.
3. In the spec's literal form (`<` for `≤`, a tile gathered one row late): red, `warped_colour_runs_the_ring_and_never_misses` and the pins. The "one row early" reading survives and is equivalent: the widened `need_hi` row is never read, so a tile gathered one row early already has every row it reads. Two rows early is red (`ring_bands_overlap_when_the_reach_exceeds_a_band`, misses).
4. Ring one row short: red. The allocation form is red in `ring_bands_overlap_...` (a miss). The plan form (`R_b − 1`) is red in the pins, AC1 and the hostile test. Two rows short is red in four tests.
5. Orientation 6 carved as 5: red, `ring_segments_cover_the_output_once` and AC1.
6. Band window without the CA halo: red, `warped_colour_runs_the_ring_and_never_misses` (on the multi-band `tall` fixture; `narrow` runs one band, see below).
7. Green ring at three rows: red, `green_ring_traversal_equals_the_plane`.
8. Hostile cap removed: red, `the_hostile_cap_halves_the_bands`.

**Gates.** `just test` (with the corpus), `just lint-ci`, `just lint-no-allow`, `just fmt-check`, `just doc-check`, `just wasm-check`, `just semver-check` and `just validate` pass. `just lint` was not run separately; `lint-ci` is the pinned equivalent. CI is on PR 398.

### Cost self-report

- **Tokens (total):** 37,867,767 (FLOOR, live, before the PR and CI watch)
- **Estimated USD:** 25.85
- **Duration (minutes):** 70
- **Source of the number:** the session transcript, per docs/cost-tracking.md "Measuring a cycle" (unique message.id, max output, no subagents)

### Drift and new artifacts

- **New decisions emitted:** none; DEC-093 as designed.
- **Deviations from spec:**
  - **The hostile cap collapses small planes to one band.** A band's ring is at least a tile plus its bilinear and widening rows, so on any plane a few tiles tall the rings of two or more bands sum past `A_h`. Every pre-existing tier-A warped fixture (20 to 41 rows) therefore runs one band at every T.
    - The AC1 test asserts the band count is the plan's, computed by `plan_ring_bands` from the bound, not `band_count(crop_h, T)`. It asserts `band_count(160, T)` on the new 160-row fixtures at T = 2 and 4, where every ring is under 40 of 160 rows.
    - Multi-band coverage, including mutant 6, comes from those fixtures and the 400-row overlap fixture.
    - The narrow two-column strong-red case is carried and pinned, but runs one band, so it no longer distinguishes a short halo by itself.
  - **Where the integration pins live.** The pins for the `threaded.rs` and `colour_warp.rs` fixtures are in those files. The spec put `warped_colour_is_main_s_bytes` in `src/color.rs`; that test holds the unit-test fixtures' pins.
  - **The hostile fixtures.** The spec's example `kr = [0, 0, 0, 0]` does not trigger the cap: every row reads the same 2 rows, so the rings are tiny. `f = 1 − 2u` and `kr1 = 1e308` are used instead. On the second, rows within about 18 of the centre have a finite bound (the first or last 2 rows), not the whole-plane fallback; the test says so.
  - **SPEC-108's row-range walk test is removed** with the walkers it tested. `ring_segments_cover_the_output_once` covers the carving instead.
- **Follow-up work identified:** none new. FU-1 (the green ring for other callers) is already in the STAGE-041 backlog after the CA-step line, so no reorder was needed.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The hostile cap's interaction with tier-A plane sizes: as written, it forces one band on every existing fixture, which the AC1 wording (`band_count(crop_h, T)`) did not expect.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The one-row widening makes several pre-registered ±1 mutants (3 early, 4 plan, 2) equivalent in effect. Worth saying in DEC-093 at ship.

3. **If you did this task again, what would you do differently?**
   — Time the single-thread Q3 against main straight after the first green build, before the mutant runs. The gather's per-read overhead was the only real risk to AC6 and AC7.
