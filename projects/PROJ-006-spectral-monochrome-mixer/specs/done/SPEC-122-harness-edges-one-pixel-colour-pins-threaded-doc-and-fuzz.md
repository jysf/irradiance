---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-122
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-006
  stage: STAGE-041
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-opus-5          # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-06

references:
  decisions: [DEC-091, DEC-102, DEC-095, DEC-093, DEC-060]
  constraints: [oracle-must-be-shown-red, test-before-implementation, no-panics-on-untrusted-input]
  related_specs: [SPEC-113, SPEC-114, SPEC-121]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-041's <capability>". Optional; null is acceptable.
value_link: "closes STAGE-041 with its harness answering cleanly (several rows a run, a clear refused row, a bad --against refused up front), the colour path's one-pixel warp pinned, and the threaded develop documented and fuzzed for onyx, every output unchanged"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 40000000       # design 14M + build 11M + verify 10M + ship 5M (S: four small pieces, the prototype lint-clean at design, a 600 s fuzz run and a default perf sweep, no rounds to judge; SPEC-113 S took 34.7M)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 18814786
      estimated_usd: 13.56
      duration_minutes: 25
      recorded_at: 2026-12-06
      notes: "Design in a side session started by the PROJ-006 orchestrator: a prototype of the five items in the design worktree on main add09b7, then reverted; the failing tests written against main (tests/perf_bench.rs not compiling, the two colour guards green on main and red under V6); a two-pair rounds run against SPEC-120's binary; a 301 s fuzz run of the prototype target and the M7 fuzz mutant; this spec, HANDOFF-246 and the build prompt. No repo source edited. The handback reported a floor of 18,237,817 / 13.21 USD. MEASURED AT THE SHIP over the whole transcript b37bb6d0-04f5-4c1e-9fce-e4bf5acef10f.jsonl (91 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 182 + cache-creation 244,444 (all 1-hour) + cache-read 18,495,552 + output 74,608 = 18,814,786, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp. Counted here, so the STAGE-041 orchestration cost must not count this transcript again."
    - cycle: build
      handoff: HANDOFF-246
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 12866214
      estimated_usd: 9.06
      duration_minutes: 44
      recorded_at: 2026-12-06
      notes: "FLOOR measured live before the CI wait over transcript 92d2e413-14df-4ac8-816e-b6e82ff9776e.jsonl (62 unique message.ids): input 124 + cache-creation 154,796 (all 1-hour) + cache-read 9,727,820 + output 35,938 = 9,918,678, so 7.31 USD. RE-SUMMED AT THE SHIP over the whole transcript (76 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 154 + cache-creation 168,359 (all 1-hour) + cache-read 12,655,669 + output 42,032 = 12,866,214, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x, so 9.06 USD; duration is the transcript first-to-last timestamp, the CI wait included."
    - cycle: verify
      handoff: HANDOFF-247
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 17085547
      estimated_usd: 11.41
      duration_minutes: 47
      recorded_at: 2026-12-06
      notes: "Verify in a side session started by the PROJ-006 orchestrator, approved at d95af86 with no source change; F-1 to F-3 follow-ups. A FLOOR measured before the final commit and the CI wait over transcript f74e216b-c063-4e58-b61a-68411fd2eeb4.jsonl (81 unique message.ids): 14,336,517, so 9.79 USD. RE-SUMMED AT THE SHIP over the whole transcript (93 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 200 + cache-creation 174,608 (all 1-hour) + cache-read 16,861,271 + output 49,468 = 17,085,547, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x, so 11.41 USD; duration is the transcript first-to-last timestamp, the commit, the PR and the CI wait included."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4385588
      estimated_usd: 4.01
      duration_minutes: 37
      recorded_at: 2026-12-07
      notes: "Ship in a side session started by the PROJ-006 orchestrator: the design, build and verify transcripts re-summed, the follow-ups table, the reflection, the timeline, archive, the STAGE-041 backlog, count and ordering note, the brief, and signals. No DEC. A FLOOR, measured from transcript 9bf9c6df-bf8c-47ae-bf66-7df2a1c05011.jsonl (28 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents) before the commit, the PR and the CI watch: input 56 + cache-creation 140,384 (all 1-hour) + cache-read 4,225,620 + output 19,528 = 4,385,588, so 4.01 USD, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement."
  totals:
    tokens_total: 53152135
    estimated_usd: 38.04
    session_count: 4
shipped_at: 2026-12-07
---

# SPEC-122: Harness edges, one-pixel colour pins, threaded doc and fuzz

## Context

STAGE-041 (PROJ-006) makes the colour, warp and mixer paths cheaper without changing an
output. This is its last candidate, the [XS] line of small edges its verifies left, with
SPEC-121's two follow-ups folded in at the maintainer's choice (SPEC-121's shipped line
offered them to "the [XS] line or one small patch"). After it comes the stage close.

Five items, none of which moves a measured number or an output:

1. **SPEC-113 FU-1 (harness).** `check_against` accepts any existing file
   (`tests/support/perf_bench.rs:1063`), so `--against` a file that is not executable
   passes the pre-check (`examples/perf-bench.rs:572`): the run spends this binary's
   first-row children, then every `against` child fails to spawn (status 126) and the run
   exits 1, where a usage error (exit 2, before any child) was meant.
2. **SPEC-113 FU-2 (harness).** In the rounds table, a row where only one binary has
   children prints `| body | entry | no children | | | | | | | |`
   (`examples/perf-bench.rs:535`), which reads as if neither binary ran. It happens
   whenever the `against` binary refuses a row: SPEC-121's build ran its new
   `develop_threaded` rows against `main`'s binary, which had no such entry, and its
   handback recorded exactly this "no children" line.
3. **SPEC-114 F-3 (harness).** One run takes one `--body` and one `--entry` substring
   (`tests/support/perf_bench.rs:1207-1208`, applied at `examples/perf-bench.rs:596` and
   `:660`), so the rows a cycle times (say Q3 `colour_u16` and M11 `mix_plane`) cost one
   invocation each: SPEC-114's build ran nine and its verify eight.
4. **SPEC-114 F-1 (colour fixture).** No colour-path pin has a one-pixel `ActiveArea`, so
   removing `RadialMap::source`'s `m = 0` shortcut (`src/warp.rs:589`, SPEC-114 verify
   mutant V6) leaves every colour pin green; only the `RadialMap` unit tests caught it.
   `m = hypot(mx, my)` is 0 only for a 1 x 1 plane (`src/warp.rs:527-535`: `x1 = y1 = 0`
   makes `cx = cy = mx = my = 0`); the CA step has its own `m = 0` return
   (`src/warp.rs:980`), so on a 1 x 1 area the green `W` is what reaches the map.
5. **SPEC-121 FU-1 and FU-2 (threaded develop).** The developed mix's threaded scratch and
   spawned threads grow with `threads` up to the strip pass's rows (Q3: 122 MB of scratch
   at 1 thread, 884 MB at 1,000, 4.96 GB at `usize::MAX`), and the rustdoc of
   `develop_with_into_threaded`, `develop_with_scratch_into_threaded` and
   `scratch_len_threaded` (`src/develop.rs:1908-2001`) does not tell a caller what to pass.
   And the committed `develop` fuzz target (`fuzz/fuzz_targets/develop.rs`) never calls the
   threaded entries; SPEC-121's verify ran a scratch copy that did (9,330,551 inputs, no
   mismatch), which was not committed.

### The design's probe (`origin/main` `add09b7`, Mac16,8, M4 Pro, 14 cores)

A prototype of all five items in this design's worktree (`spec-122-design-prototype.diff.txt`
in the notes folder), then reverted; mutants in scratch worktrees.

- **Failing tests, on `main`:** `tests/perf_bench.rs` does not compile (37 errors: no
  `RowFilter`, `rounds_row`, `selects`, `selects_body`, `Options::filters`). The two colour
  tests pass on `main` (they guard bytes that must not move) and are **red under V6** (the
  `m = 0` shortcut removed) while `warped_colour_is_main_s_bytes`,
  `warped_colour_runs_the_ring_and_never_misses` and `a_cropped_warped_colour_is_main_s_bytes`
  stay green under it: the gap F-1 named, closed.
- **On the prototype:** `tests/perf_bench.rs` 39 passed; `just lint-ci`, `fmt --check`,
  `lint-no-allow`, `doc-check` and `lint-fuzz` exit 0.
- **The harness, run for real:** `perf-bench --against Cargo.toml` prints
  `--against Cargo.toml is not executable` and the usage, exit 2, before any child.
  `perf-bench --rounds 2 --runs 2 --against <SPEC-120's perf-bench> --body Q3 --entry
  develop_threaded --body M11 --entry mix_plane` swept exactly those two rows in one run;
  the older binary refused `develop_threaded`, and its row read
  `| …leica_q3_01.dng | develop_threaded | 73.6 | no children | n/a | 73.1-73.6 |  | n/a |  |  |`
  (exit 1 for the refused children, as before) while M11 `mix_plane` read 1.000
  (`spec-122-design-rounds-output.txt`).
- **The fuzz target** (`spec-122-design-fuzz.txt`): the prototype target ran 7,636,141
  inputs in 301 s from the seeds, no crash. In a scratch worktree, mutant M7 (the threaded
  output's first sample flipped at two threads or more) crashed it on
  `develop_with_into_threaded's output differs at 8 threads` while the 38 seeds were still
  loading, so the seeds already reach the new block at two threads or more.

## Goal

Close STAGE-041's last candidate without moving an output or a measured number: the
harness refuses a non-executable `--against` up front, names the binary that has no
children in a rounds row, and takes several `--body` / `--entry` pairs in one run; a 1 x 1
and a one-pixel-wide ring fixture pin the colour path's `m = 0` case; the threaded develop's
rustdoc says to pass about the core count, and the `develop` fuzz target checks the
threaded entries against the single-thread develop.

## Inputs

- **Files to read:** `examples/perf-bench.rs` (`parent`, `print_rounds`);
  `tests/support/perf_bench.rs` (`check_against`, `Options`, `parse_args`, `USAGE`,
  `RowStat`, `disjoint`); `tests/perf_bench.rs`; `src/warp.rs` (`RadialMap`,
  `radial_plan`, `ChromaticShift::new`); `src/color.rs` tests (`RingFixture`,
  `ring_fixtures`, `ring_digest`, `MAIN_RING_PINS`); `src/develop.rs` (the three threaded
  entries' rustdoc); `fuzz/fuzz_targets/develop.rs`.
- **Decisions:** `DEC-091` items 7 to 9 (rounds; the harness is tooling, not a library
  surface), `DEC-102` (the threaded entries; rule 4 the scratch), `DEC-095` item 1 (the
  map), `DEC-093` (the ring), `DEC-060` (exact scratch).
- **Notes folder** (`~/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`):
  `spec-122-design-failing-tests.diff.txt`, `spec-122-design-prototype.diff.txt`,
  `spec-122-design-rounds-output.txt`, `spec-122-design-fuzz.txt`,
  `spec-122-design-findings.md`.

## Outputs

- **Files modified:**
  - `tests/support/perf_bench.rs`: `check_against` adds the execute check; new
    `RowFilter`, `selects`, `selects_body`, `rounds_row`; `Options.body` and
    `Options.entry` become `Options.filters: Vec<RowFilter>`; `parse_args` and `USAGE`.
  - `examples/perf-bench.rs`: the body and entry filters through `selects_body` /
    `selects`; `print_rounds` prints `rounds_row`; the module doc names the pairs.
  - `src/color.rs` (tests module only): the one-pixel fixtures and their two tests (from
    the failing-tests diff).
  - `src/develop.rs`: rustdoc only, on the three threaded entries.
  - `fuzz/fuzz_targets/develop.rs`: the threaded differential and its module-doc paragraph.
  - `tests/perf_bench.rs`: the failing-tests diff (three moved assertions, three new tests).
- **No** `CHANGELOG.md` entry: the harness is a dev example, the fixtures are tests, the
  rustdoc adds no behaviour, and the threaded entries' own entry (SPEC-121, `[Unreleased]`
  "Added") already exists. No new report under `reports/perf/` (nothing to measure).
- **New flags / options (the harness):**
  - `--body S` and `--entry S` may repeat. They form pairs: each flag fills the last
    pair's empty half, else starts a new pair. So one `--body` and one `--entry` are one
    pair in either order (today's behaviour), `--body A --entry x --body B --entry y` is
    two pairs, `--body A --body B` two body-only pairs, and
    `--body A --entry x --entry y` the pairs `(A, x)` and `(any, y)` (to time `x` and `y`
    on `A` only, write `--body A --entry x --body A --entry y`). A row is swept when any
    pair matches it: its body contains the pair's body and its entry contains the pair's
    entry, a missing half matching everything. **Default:** no pair, every row (as
    today). Rows keep table order and are swept once however many pairs match them.
  - `--against PATH`: unchanged, except that on Unix the file must have an execute bit
    (any of owner, group, other), else `--against PATH is not executable`, exit 2, before
    any child. Elsewhere an existing file passes, as today.
  - The rounds table, with `--against`: a binary with no children reads `no children` in
    its median column, the ratio and the disjoint column read `n/a`, its range and slow
    columns are empty, and the other binary's figures are printed as usual. Without
    `--against`: `| body | entry | no children |  | 0 |  |`. Rows where both binaries
    have children are unchanged byte for byte. The file and its keys are unchanged (the
    file never carried the filters).
- **Rustdoc (FU-1):** a `Choosing threads` paragraph on `develop_with_into_threaded`
  (pass about the available core count, `std::thread::available_parallelism`; under the
  developed mix the scratch holds one band region per band and the call spawns one thread
  per band, both growing with `threads` up to the strip pass's rows; the Q3's 122 MB,
  884 MB and 4.96 GB; extra threads add memory and spawn cost and no speed; the mono
  develop's scratch does not grow; nothing is capped), a pointer from
  `develop_with_scratch_into_threaded`, and the growth and the advice in
  `scratch_len_threaded`. No cap, no behaviour, no API change.
- **Fuzz (FU-2):** after the SPEC-066 collapse block, `threads = 1 + (b % 8)` with `b`
  the input's second-to-last byte (`0` for a one-byte input), so 1 to 8 threads;
  `develop_with_into_threaded` into a `0x5A5A`-filled `dst`, its `Result` (by `Debug`)
  equal to `develop_with_into`'s, its output equal on `Ok` and `dst` still all `0x5A5A` on
  `Err`; then, when `scratch_len_threaded` is `Ok` and at most `MAX_PIXELS * 3`,
  `develop_with_scratch_into_threaded` on a `0xA5A5` scratch, same result and same output.
  The second-to-last byte is free: the last is the options byte, and a TIFF parses the
  same with any trailing byte, so the seeds need no change. The seed generator is
  untouched.

## Acceptance Criteria

Every threshold here is pre-registered; a result outside one is reported, not re-bounded.

- [ ] **AC1 (FU-1 harness).** `check_against` returns `Err` containing `not executable` and
  the path for an existing file with no execute bit (modes 644, 600) and `Ok` with any
  (755, 700, 711, 744), and still `Err` for a missing path and a directory.
  `perf-bench --against Cargo.toml` exits 2 with that line and the usage, and spawns no
  child (no `load peak` line). Tests: `spec122_an_against_that_is_not_executable_is_a_usage_error`,
  `rounds_and_against_arguments` (moved assertion); the exit by hand.
- [ ] **AC2 (FU-2 harness).** `rounds_row` gives the exact strings in
  `spec122_a_rounds_row_names_the_binary_without_children` for both, this only, against
  only, neither, and the two no-`--against` cases, with the header's column count (11 or
  7 pipes); `print_rounds` prints it for every row. A real `--against` run where the other
  binary refuses a row shows this binary's median and range on it.
- [ ] **AC3 (F-3 harness).** `parse_args` forms the pairs in
  `spec122_one_run_takes_several_body_entry_pairs` exactly; `selects` and `selects_body`
  match pairs, not the product of bodies and entries; no pair selects every row. One
  `perf-bench --rounds 2 --against <main's binary>` run with two pairs sweeps exactly those
  two rows. Tests: that test, `each_flag_value_reaches_its_own_field` and
  `usage_rejects_zero_and_junk` (moved assertions).
- [ ] **AC4 (harness unchanged otherwise).** A default `just perf-bench --runs 1
  --no-baseline` on the branch gives the same `(body, entry)` rows, in the same order, with
  the same digests, as `main`'s binary run the same way (both files' `[[result]]` keys and
  digests compared; times and peaks not compared). And with exactly one `--body` and one
  `--entry`, any order, the same rows as `main`'s binary.
- [ ] **AC5 (F-1 fixture).** `a_one_pixel_active_area_warps_as_the_identity`: on a 1 x 1
  `ActiveArea` with `N = 3` and `N = 1` sets, at orientations 1 and 6, `develop_color_into`,
  `develop_color_f32_into`, their `_threaded` forms (T = 2, 8) and the developed mix
  (`develop_with_into_threaded`, T = 1, 2, 8) equal the same sensor with `OpcodeList3`
  removed. `one_pixel_ring_fixtures_are_main_s_bytes`: the `one-by-one`, `one-by-one-n1`
  and `one-wide` fixtures give `MAIN_ONE_PIXEL_PINS` (computed on `main` `add09b7`) at
  orientations 1 to 8, single-thread and at T = 2, 3, 8, 64. Both green on `main` and the
  branch.
- [ ] **AC6 (F-1 red-proof).** In a scratch copy, removing `RadialMap::source`'s `m = 0`
  return turns both AC5 tests red (and leaves the three older colour pin tests green, which
  is the gap being closed). Mutants M5 and M6 below red on AC5.
- [ ] **AC7 (FU-1 rustdoc).** The three entries' rustdoc carries the advice and the Q3
  figures as Outputs words it; `just doc-check` exits 0. `git diff main -- src/develop.rs`
  touches doc comments only (every changed line starts with `///`).
- [ ] **AC8 (FU-2 fuzz).** The `develop` fuzz target with the differential runs at least
  600 s from the seeds with no crash, and `just lint-fuzz` exits 0. In a scratch copy, a
  mutant that flips the threaded output's first sample at 2 threads or more crashes the
  target within 120 s on the differential's message (M7).
- [ ] **AC9 (nothing moved).** `DEVELOP_VERSION` stays `"9"`, `MONO_MIX_VERSION` `"1"`; no
  file under `src/` changes outside the `src/color.rs` tests module and `src/develop.rs`
  doc comments; every existing pin passes (`just test`, corpus set).
- [ ] **AC10 (gates).** `just test` (corpus set), `just lint-ci`, `just fmt-check`,
  `just doc-check`, `just lint-no-allow`, `just lint-fuzz`, `just wasm-check`,
  `just validate`, `just cost-audit`, `just decisions-audit` exit 0.

## Failing Tests

`spec-122-design-failing-tests.diff.txt` (rustfmt-clean and clippy-clean under
`just lint-ci` together with the prototype; apply it first with `git apply` on `main`):

- **`tests/perf_bench.rs`** (does not compile on `main`; 39 pass on the prototype)
  - `spec122_an_against_that_is_not_executable_is_a_usage_error` (Unix) — a probe file in
    `CARGO_TARGET_TMPDIR` at modes 644 and 600 is refused with `not executable` and its
    path; at 755, 700, 711 and 744 passes; `Cargo.toml` is refused.
  - `spec122_a_rounds_row_names_the_binary_without_children` — the exact row strings of
    AC2, the slow index in its own column, the pipe counts.
  - `spec122_one_run_takes_several_body_entry_pairs` — the pairing rule, a missing value
    refused, `USAGE` naming both flags; `selects` / `selects_body` over pairs, the
    `pairs, not a product` cases, an empty list, a missing half.
- **`src/color.rs`** tests module (green on `main`; red under V6)
  - `a_one_pixel_active_area_warps_as_the_identity` — AC5's identity.
  - `one_pixel_ring_fixtures_are_main_s_bytes` — AC5's pins.

**Moved assertions** (in the diff, pre-approved; nothing else may move):
- `tests/perf_bench.rs:303` `assert_eq!((o.body, o.entry), (None, None))` becomes
  `assert!(o.filters.is_empty(), …)`.
- `tests/perf_bench.rs:403-404` (`o.body` / `o.entry` are `Q3` / `mix`) becomes
  `assert_eq!(o.filters, vec![filter(Some("Q3"), Some("mix"))])`.
- `tests/perf_bench.rs:998` `check_against(Cargo.toml) == Ok(())` becomes the test
  binary's own path (`std::env::current_exe()`) `== Ok(())`; `Cargo.toml` (mode 644) is now
  refused, asserted in the new test.

**Rule-clause map.**

| Clause | Test | Path it must reach |
|---|---|---|
| not executable refused, before any child | `spec122_an_against…` + the exit by hand | `check_against`'s mode test; `parent`'s first lines |
| any execute bit passes (711, 744) | same | the `& 0o111` mask, not `& 0o100` |
| this-only row | `spec122_a_rounds_row…` | `rounds_row` with `that = None` |
| against-only, neither | same | both `None` arms |
| unchanged rows | same, first and no-`--against` cases | the both-present arm |
| pairs from flags, either order | `spec122_one_run…` | `parse_args` fill-or-push |
| pairs, not a product | same (`q3 mix_plane`, `m11 colour_u16`) | `selects` |
| no pair = every row | same, `usage_rejects_zero_and_junk` | `selects` / `selects_body` on `[]` |
| `m = 0` on the colour path | both AC5 tests | `RadialMap::source` through `sample3` and the mix's framed warp |
| one-pixel-wide ring | `one_pixel_ring_fixtures…` (`one-wide`) | the ring at width 1 (`mx = 0`, `m > 0`) |
| threaded fuzz equality | AC8 run and M7 | the target's new block |

**Pre-registered mutants** (each in a scratch copy, never left in `src/`; the build shows
each red and names the test):

| # | Mutant | Red on |
|---|---|---|
| M1 | `check_against` back to `is_file` only | `spec122_an_against…` |
| M2 | mask `0o100` (owner only) | `spec122_an_against…` (711) |
| M3 | `rounds_row` prints the old whole-row `no children` when either side is missing | `spec122_a_rounds_row…` |
| M4 | `parse_args` pushes a new pair on every flag | `spec122_one_run…` (either order), `each_flag_value…` |
| M5 | `selects` as a product (any body half and any entry half) | `spec122_one_run…` (`pairs, not a product`) |
| M6 | V6: `RadialMap::source` without its `m = 0` return | both AC5 tests (shown red at design) |
| M7 | threaded output's first sample flipped at T >= 2 (fuzz only) | the `develop` fuzz target (AC8; shown at design) |

**Distinguishing fixtures.** M2: mode 711 has execute for group and other but not only
owner, and 744 owner only, so an owner-only or a group-only mask each fails one of them.
M5: the pairs `(Q3, colour_u16)`, `(M11, mix_plane)` and the rows `(Q3, mix_plane)`,
`(M11, colour_u16)`, which a product selects and pairs do not. M6: a 1 x 1 area makes `m`
exactly 0, so without the return `dx = 0/0` is NaN, the taps' `tx`, `ty` are NaN and the
blend's cast gives 0, where the identity gives the pixel (the fixture's mosaic is
3,000 to 52,999, never 0). The `one-wide` fixture has `m > 0` and is not an M6 fixture: it
pins the ring at one column.

**Claims about existing code** are cited inline in Context and Inputs (`file:line` on
`main` `add09b7`).

## Non-Goals

- Capping or clamping `threads` in the library, or changing any threaded entry's
  behaviour, scratch or allocations (FU-1 is documentation only, as the maintainer chose).
- Any output, `DEVELOP_VERSION` or `MONO_MIX_VERSION` change; any new `reports/perf/` file.
- A `--row BODY/ENTRY` flag, globbing or regexes in the filters, or recording the filters
  in the results file.
- Rounds semantics (`DEC-091` items 7 to 9), the slow-child rule, the digest gate, or the
  exit code of a run whose `against` children fail (still 1).
- A new fuzz target or new seeds; a CI fuzz run (fuzz stays local, as today).
- Windows execute semantics (an existing file passes off Unix, as today).
- No DEC: the pairing rule and the table's wording are harness usage recorded here; no
  library rule changes.

## Notes for the Implementer

- Apply the failing-tests diff first and record the reds (37 compile errors in
  `tests/perf_bench.rs`; the two colour tests pass, which is right: they are guards).
- The prototype diff is lint-clean (`lint-ci`, `lint-no-allow`, `lint-fuzz`, `doc-check`
  all exit 0 on it) and may be applied as it stands; read it, it is the shape, not a
  contract. `print_rounds` loses `ms`, `indices` and the `range` closure, and the example's
  imports drop `disjoint` and `RowStat`.
- `CARGO_TARGET_TMPDIR` is set for integration tests only; the new test uses it, not
  `/tmp`.
- AC4 needs `main`'s `perf-bench` built in a scratch worktree (link of equal length is
  only for `--against`; a plain default run of each binary is enough), corpus set.
- The colour pins were computed on `main` `add09b7`; if they disagree on your branch,
  something in `src/` moved: stop and report, never re-pin.
- Mutants only in scratch copies (a second worktree), never in this tree's `src/`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Run every cheap pre-registered mutant at design, not only the ones that need a
   scratch build: M2's fixture claim (mode 711 catches an owner-only mask) was wrong, and
   one run would have shown it (the build added modes 610 and 601). Pick pair entries for
   an "exactly these rows" AC that are not substrings of other entries (`colour_u16` also
   sweeps `colour_u16_threaded`). And for any rounds figure, read the start path's length
   as part of the setup: the build lost a probe to a 1.39x reading on an untouched row.

2. **Does any template, constraint, or decision need updating?**
   — No DEC and no template change now. `DEC-091` item 7's claim that equal-length links
   remove the start-path bias is only half true (they remove the difference, not the
   absolute length's window); that is recorded as evidence on the risk signal
   `worktree-path-length-biases-a-cross-binary-timing` (now N=2) for the STAGE-041 close to
   decide, with the padded-link fix as the candidate. Notes added to
   `a-designed-mutant-must-be-able-to-fail-on-its-fixture` (a fifth recurrence since
   codification, M2), `fuzz-ac-does-not-reach-the-new-entries` (the instance closed in
   code) and `spec-cost-totals-not-checked-against-sessions` (checked here: the totals
   equal the four sessions).

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. F-1 (pad the rounds link directory per round) is a candidate for a later
   harness patch, the maintainer's call at the STAGE-041 close, and F-2 and F-3 (two nits)
   ride with it or with the next patch that touches `src/develop.rs` or the `develop` fuzz
   target. STAGE-041's backlog is drained; the stage close is next.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — build
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)* The designed test for the execute check
   could not fail an owner-only mask (M2 survived); the build added modes 610 and 601. No
   output or library defect was found in any cycle.

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — Before, `perf-bench --against` a non-executable file failed every `against` child
   after spending this binary's children (exit 1), a one-sided rounds row read
   `no children` as if neither binary ran, and each `--body` / `--entry` row cost one
   invocation (SPEC-114's build ran nine); now the bad path is refused up front (exit 2),
   the row shows the binary that ran, and one run sweeps several pairs. The colour path's
   1 x 1 warp is pinned (red under SPEC-114's V6, where every older colour pin stayed
   green), the threaded develop's rustdoc tells onyx to pass about the core count (Q3 mix
   scratch 122 MB at 1 thread, 4.96 GB at `usize::MAX`), and the committed `develop` fuzz
   target checks the threaded entries (15,321,823 and 14,615,597 inputs in 600 s, no
   crash). No output moved.

## Follow-ups

Raised in HANDOFF-246 (build) and HANDOFF-247 (verify), which used `F-N` ids; the build's
start-path note is the same finding as the verify's F-1. Nothing in the shipped code is
open: F-1 is a harness reading hazard, F-2 and F-3 are nits.

| id | finding | disposition |
|---|---|---|
| `F-1` | Rounds timings have a narrow start-path-length window: M11 `mix_plane` reads about 1.59x inside an 8 to 12 character band of absolute start-path length, at a different place for each binary. `DEC-091` item 7's equal-length links do not remove it, since both children share the build directory and the PID-derived length (the same branch binary read 1,425.7 ms and 1,031.2 ms in two runs). No shipped STAGE-041 ratio falls in it (every `mix_plane` rounds ratio 0.977 to 1.022). Medium for future single readings. Suggested fix: pad the link directory by a varying amount each round | `signal: worktree-path-length-biases-a-cross-binary-timing` — evidence added (N=2, risk); the padded-link fix is a candidate for a later harness patch, the maintainer's call at the STAGE-041 close |
| `F-2` | `develop_with_into_threaded`'s new rustdoc says the call "spawns one thread per band"; `run_bands` spawns one fewer and the calling thread takes a band ("runs one thread per band" is exact) | `signal: worktree-path-length-biases-a-cross-binary-timing` — rides with F-1's harness patch, or with the next patch that touches `src/develop.rs`; documentation only |
| `F-3` | The `develop` fuzz target does not check that a refused `develop_with_scratch_into_threaded` call leaves `dst` untouched (the allocating form's refusal is checked; the spec asked only for the same result) | `signal: worktree-path-length-biases-a-cross-binary-timing` — rides with F-1's harness patch or the next fuzz change; test-only |
| build note (M2) | The design's claim that mode 711 catches an owner-only execute mask was wrong (711 carries the owner bit); the pre-registered M2 survived the designed test | `fixed` — the build added modes 610 and 601 to `spec122_an_against_that_is_not_executable_is_a_usage_error` (`tests/perf_bench.rs`, PR 466); the class to `signal: a-designed-mutant-must-be-able-to-fail-on-its-fixture` |
