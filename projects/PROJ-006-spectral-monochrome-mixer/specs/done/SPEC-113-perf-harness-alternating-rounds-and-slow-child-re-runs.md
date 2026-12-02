---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-113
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
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-091]
  constraints: [oracle-must-be-shown-red]
  related_specs: [SPEC-107, SPEC-110, SPEC-111, SPEC-112, SPEC-114]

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
value_link: "STAGE-041 judges a thin time ceiling from built-in alternating rounds with slow-mode children flagged and re-run, instead of a hand-written loop"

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
  tokens_estimate: 36000000       # build 18M + verify 14M + ship 4M; the design is one session shared with SPEC-114 and is counted there (an S tooling spec, no library change; SPEC-107, the M harness, took 36.1M)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-01
      notes: "Designed in one side session with SPEC-114 (transcript b0f46dc2-7340-4116-996d-31784d1c0455.jsonl). The whole transcript is counted once, on SPEC-114's design entry: the split between the two specs is not observable, so it is not invented here."
    - cycle: build
      handoff: HANDOFF-227
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 13106068
      estimated_usd: 10.14
      duration_minutes: 47
      recorded_at: 2026-12-01
      notes: "A FLOOR measured over transcript 2d6c7581-d463-43da-a55f-f1e8ed2444fd.jsonl just before the handback commit (52 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 108 + cache-creation 183,088 (all 1-hour) + cache-read 9,322,767 + output 60,772, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is first-to-last transcript timestamp plus the commit. The PR, CI watch and report that follow are not counted. RE-SUMMED AT THE SHIP over the whole transcript (67 unique message.ids, all claude-opus-5-5, no subagents): input 142 + cache-creation 197,410 (all 1-hour) + cache-read 12,838,848 + output 69,668 = 13,106,068, 10.14 USD, same pricing; duration is the transcript first-to-last timestamp. The PR, its CI watch and the report after the floor account for the rise."
    - cycle: verify
      handoff: HANDOFF-229
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 17307996
      estimated_usd: 12.44
      duration_minutes: 133
      recorded_at: 2026-12-01
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 73d7c1e4-810b-4180-bae2-5cb05d0bdfb4.jsonl (73 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 148 + cache-creation 191,678 (all 1-hour) + cache-read 12,962,990 + output 62,619, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp plus the commit. The PR and CI wait come after. RE-SUMMED AT THE SHIP over the whole transcript (89 unique message.ids, all claude-opus-5-5, no subagents): input 182 + cache-creation 209,130 (all 1-hour) + cache-read 17,025,475 + output 73,209 = 17,307,996, 12.44 USD, same pricing; duration is the transcript first-to-last timestamp. The PR, its CI wait and the report after the floor account for the rise."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4255277
      estimated_usd: 3.85
      duration_minutes: 35
      recorded_at: 2026-12-01
      notes: "Ship in a side session started by the PROJ-006 orchestrator: re-summing the build and verify transcripts, DEC-091 items 7 to 9 accepted with an acceptance section, three signal changes (the perf-sweep signal done, a new path-length risk, the estimate note), the follow-ups table and a STAGE-041 candidate line, the reflection, the stage backlog and the brief, archive, brag. A FLOOR, measured from transcript f118210b-6472-4972-9bc1-86ebab023443.jsonl (29 unique message.ids, all claude-opus-5-5, no subagents) before the commit, the PR and the CI watch: input 58 + cache-creation 127,113 (all 1-hour) + cache-read 4,106,966 + output 21,140, same pricing. Duration is approximate wall time; the transcript's own timestamps cover only its last few minutes, as at the SPEC-111 and SPEC-112 ships. The design is not counted here: it was one session with SPEC-114 and is counted on SPEC-114's design entry."
  totals:
    tokens_total: 34669341
    estimated_usd: 26.43
    session_count: 4
shipped_at: 2026-12-01
---

# SPEC-113: Perf harness alternating rounds and slow-child re-runs

## Context

STAGE-041 (PROJ-006) judges every optimisation by `just perf-bench` (`DEC-091`,
SPEC-107): one child process per body and entry, the best of 5 timed runs after one
warm-up, the peak RSS from `/usr/bin/time`, and a digest gate. Time never fails a run.

Two problems showed up after the harness shipped.

1. **Slow-mode children.** At the SPEC-110 verify (HANDOFF-222, 2026-11-30) about one child
   in five ran 25 to 35 % slow for its whole life, with either binary, and did not repeat
   back to back (Q2 `srgb_plane_u16` 1,907 to 1,937 ms against 1,496 to 1,507 a minute
   later, same binary; Safari held 0.5 to 1 core, load 2.8 to 5.4). A child's own five runs
   cannot show it: they are all slow together. So one sweep cannot judge a time ceiling with
   a margin under about 2 % (signal `single-perf-sweep-cannot-judge-a-thin-time-ceiling`).
2. **Rounds by hand.** SPEC-111 and SPEC-112 judged their time ceilings on five alternating
   rounds of `main` and the branch instead, each run by a hand-written shell loop over
   `perf-bench --body .. --entry ..` and a grep of its stderr (the notes folder's
   `spec-111-*-rounds.sh.txt`, `spec-112-*-rounds.sh.txt`), and a hand computation of the
   median of each binary's per-child bests. That worked (design, build and verify agreed to
   within about 0.01 on every row), but every cycle rewrote the loop and the arithmetic.

### What the rounds data says about slow mode (this design, 2026-12-01)

The six rounds outputs in the notes folder (SPEC-111 design, build and verify; SPEC-112
design and verify; SPEC-114 design) hold **1,064 children**. For each (binary, body, entry)
the design divided every child's best by the fastest child's best
(`spec-113-design-slow-analysis.py.txt`):

- above 1.02x: 211; above 1.04x: 34; above 1.06x: 14; above 1.08x: 8; above 1.10x: 5;
  above **1.15x: 0**. The largest is **1.127x**: a threaded row (SL3
  `colour_u16_threaded`, `main`) in SPEC-114's fifth round, which started at load 11.9 from
  another session's jobs; the M11 threaded row in the same round reached 1.121x. Before that
  round the largest of 884 children was 1.105x.

So slow mode is rare in ordinary use (none in 1,064 children over two days), and when it
came (SPEC-110's verify) it sat at 1.25x to 1.35x. Threaded rows under a load spike reach
about 1.13x. A rule that flags a child more than **1.20x** its row's fastest separates the
two with room on both sides. And it needs a second child of the same row to compare
against: a single sweep has no such evidence, which is why the rule lives in the repeated
mode.

## Goal

`just perf-bench` gains a built-in repeated mode: `--rounds N` runs N children per row,
and `--against PATH` alternates them with another `perf-bench` binary (say `main`'s),
reporting each row's median ratio, ranges and a digest check. In that mode a child more
than 1.20x its row's fastest is flagged as slow-mode, left out of the statistic and
re-run; a default sweep is unchanged.

## Inputs

- **Files to read:**
  - `decisions/DEC-091-stage-041-measures-an-os-peak-per-child-process-best-of-five-and-gates-only-on-digests.md`
    and its proposed amendment (items 7 to 9, this design): the rules this spec builds.
  - `guidance/signals.yaml` `single-perf-sweep-cannot-judge-a-thin-time-ceiling`.
  - The notes folder
    `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`:
    `spec-112-verify-rounds.sh.txt` and `spec-112-verify-rounds-output.txt` (the by-hand
    loop this replaces), `spec-110-verify-findings.md` (the slow mode).
- **Related code paths** (cited from `origin/main` `bf1a8c1`):
  - `examples/perf-bench.rs`: `spawn_child` `:315`, `parent` `:445` (the row loop
    `:519`, the table `:584`, the results `:624`, the exit `:663`).
  - `tests/support/perf_bench.rs` (shared by the example and the tests): `ChildLine` `:180`,
    `Record` `:238`, `Settings` `:268`, `write_results` `:305`, `parse_results` `:372`
    (it ignores unknown keys and tables), `partner_mismatches` `:532`, `USAGE` `:563`,
    `Options` `:581`, `parse_args` `:629`.
  - `tests/perf_bench.rs`: the tier-A tests of the pure helpers.
  - `app.just:468` (`perf-bench *ARGS`, unchanged).
  - `reports/perf/*.toml`: the six committed reports, which must still parse.

## Outputs

- **Files modified:**
  - `tests/support/perf_bench.rs`: `Options` gains `rounds: u32` and
    `against: Option<PathBuf>`; `parse_args` reads `--rounds N` and `--against PATH`;
    `USAGE` names them. New pure helpers (names are the build's choice, the behaviour is
    not): the round plan, the slow-child rule, the row statistic, the versus row, and the
    writer and reader of the new fields and tables.
  - `examples/perf-bench.rs`: the parent runs the plan, spawns the `--against` binary's
    children with the same `--child` arguments, applies the rule, runs the replacements,
    checks the digests, prints the versus table and writes the new fields.
  - `tests/perf_bench.rs`: the tests below.
  - `decisions/DEC-091-*.md`: the amendment, accepted at ship.
  - The STAGE-041 file's Design Notes: "Measure before and after" names the mode.
- **New flags** (both on `just perf-bench`):
  - `--rounds N`: an integer ≥ 1. Default **1** without `--against`, **5** with it. N
    children per applicable row per binary.
  - `--against PATH`: the path of another `perf-bench` executable (for example
    `../main-wt/target/release/examples/perf-bench`). Default: none. It must be an existing
    file, checked before any child runs, or the run is a usage error (exit 2). Its children
    run with this run's `--runs` and `--threads`.
- **No library source change** (`src/` untouched), no dependency, no `unsafe`, no CI time
  gate, no change to the child protocol (an `--against` binary built from any commit since
  SPEC-107 works).

## Acceptance Criteria

Every threshold is pre-registered here. A number outside its bound is reported, never
fixed by widening the bound.

- [ ] **AC1, a default sweep is unchanged (tier A, CI; local).** With neither new flag the
      harness spawns the same children in the same order and writes the same TOML: no new
      key in `[settings]` or `[[result]]`. A test writes a `Results` with no rounds data
      and compares it with the text today's `write_results` gives (a literal in the test).
      Every committed `reports/perf/*.toml` parses with the new reader to the same records
      as with today's. Locally, `just perf-bench` at the defaults exits 0 against the
      baseline.
- [ ] **AC2, the round plan (tier A, CI).** A pure function gives the spawn order.
      Rounds are outermost; within a round each applicable row runs one child of each
      binary, back to back; in round r (1-based) the `--against` binary goes first when r
      is odd and second when r is even. Without `--against`, each round runs one child of
      this binary per row. Tested on 3 rows × 4 rounds, with and without `--against`, by
      the full sequence. The load children run once per body, before its first row, as
      today.
- [ ] **AC3, the slow-child rule (tier A, CI).** Within one (binary, body, entry), a child
      is **slow** when `best · 100 > fastest · 120` in integer arithmetic (`u128`, no
      overflow), where `fastest` is the smallest best among that row's children of that
      binary. A row with one child has no slow child. Fixtures, each asserting the exact
      flags: `[1000, 1127]` none (the largest ratio in the 1,064 children, 1.127x);
      `[1000, 1200]` none (the boundary is not slow); `[1000, 1201]` the second;
      `[1300, 1000, 1010, 1250, 1020]` the first and fourth (SPEC-110's slow mode);
      `[1000, 1000]` none; `[1000, 1160]` none; `[u64::MAX, u64::MAX − 1]` none;
      `[36028797018963968, 43234556422756762]` the second (2^55 and a best just over 1.2x of
      it, where a floating-point form says no); `[1000, 1100, 1110, 1120, 1210]` the last.
- [ ] **AC4, re-runs and the statistic (tier A, CI).** After the last round, each slow child
      gets one replacement child of the same binary, at most **2** per (binary, row), run in
      the order the slow children were found. The rule is then applied again over all that
      row's children (originals and replacements). The row's statistic for a binary is the
      **median of its non-slow children's bests**, index `len / 2` of the sorted list
      (`DEC-091` item 2's median), with their minimum and maximum. Tests: the replacement
      count for 0, 1, 2 and 3 slow children (0, 1, 2, 2); a row whose replacement is itself
      slow keeps both excluded; the median with 5 children of which 1 slow is the median of
      4 (index 2 of 4).
- [ ] **AC5, the versus row (tier A, CI).** With `--against`, each row records the ratio
      `self median / against median`, both ranges, and `disjoint`: true when the two
      non-slow ranges do not overlap (one's maximum below the other's minimum). Tests:
      overlapping, disjoint each way, touching (equal max and min: not disjoint).
- [ ] **AC6, the digest gate in rounds (tier A, CI; local).** Every child of a row, of both
      binaries and including replacements, must give the same digest; one that differs is a
      mismatch line naming the body, entry, binary (`self` or `against`) and round, and the
      run exits 1. A timed run that differs from its warm-up still fails in the child, as
      today. The partner and baseline checks run on the `[[result]]` rows as today. Test:
      the mismatch finder on a row with one differing `against` child names it.
- [ ] **AC7, the report (tier A, CI).** With `--rounds` above 1 or `--against`:
      - `[settings]` gains `rounds = N`, and `against = "<path>"` when given;
      - each `[[result]]` (this binary) gains `children` (count, replacements included),
        `child_best_ns` (every child's best in spawn order) and `slow_children` (their
        indices, omitted when none); `best_ns` is the smallest best of all its children
        (the best of `children × runs` timed runs), `median_ns` that child's median,
        `peak_rss_bytes` and `peak_footprint_bytes` the **largest** over its children,
        `digest` the common digest;
      - each row with `--against` adds a `[[versus]]` table: `body`, `entry`,
        `self_child_best_ns`, `against_child_best_ns`, `self_slow_children`,
        `against_slow_children`, `self_median_ns`, `against_median_ns`, `ratio` (a float),
        `disjoint`.

      Today's `parse_results` reads such a file to the same `[[result]]` records (it
      ignores the new keys and tables), and a new reader round-trips the `[[versus]]`
      tables. The table on stdout gets a second section, one line per row: body, entry,
      both medians in ms, the ratio to 3 decimals, both ranges, `disjoint`, and the slow
      children; each slow child also prints a `perf-bench: SLOW-CHILD` line on stderr with
      its body, entry, binary, round and ratio to the fastest. A slow child never fails a
      run (`DEC-091` item 5: time never fails).
- [ ] **AC8, the arguments (tier A, CI).** `--rounds 0`, `--rounds x` and `--rounds` with
      no value are usage errors; `--against` with no value is one; `--rounds` defaults to 1
      without `--against` and 5 with it, and an explicit `--rounds` wins. In the example, an
      `--against` path that is not an existing file exits 2 before any child runs (a test
      that runs the built example with a missing path, if the build can do so without the
      corpus; otherwise a pure check function and a local run).
- [ ] **AC9, the live check (local).** In two scratch worktrees (this branch and `main`),
      run `just perf-bench --rounds 5 --against <main's perf-bench> --no-baseline` over
      `--body LEICA-Q2/ --entry develop` and `--body PIXEL --entry colour_u16`: exit 0,
      every digest equal, and every row's ratio within **[0.97, 1.03]** (the same library
      code on both sides). Report the versus table, the load, and any slow child. Then show
      the digest gate red: a copy of this branch's binary whose child digest is perturbed
      (a temporary one-line patch in a scratch copy, never committed) used as `--against`
      exits 1 with the mismatch line.
- [ ] **AC10, the gates.** `just test` (with the corpus), `just lint-ci`, `just fmt-check`,
      `just doc-check`, `just lint-no-allow`, `just validate`, `just cost-audit`,
      `just decisions-audit`. `git diff --stat origin/main -- src/` is empty.

## Failing Tests

Written during design; the build makes them pass. On `main` none compiles (no rounds
helpers, no new fields).

- **`tests/perf_bench.rs`:**
  - `"a_default_sweep_writes_todays_toml"` (AC1).
  - `"every_committed_report_still_parses"` (AC1; reads `reports/perf/*.toml`).
  - `"the_round_plan_alternates_the_first_binary"` (AC2).
  - `"a_child_over_1_20x_the_fastest_is_slow"` (AC3, every fixture).
  - `"slow_children_get_at_most_two_replacements"` (AC4).
  - `"the_statistic_is_the_median_of_the_non_slow_children"` (AC4, including
    `[1000, 1040, 1400, 1420, 1440]`: 1,040).
  - `"versus_ratio_ranges_and_disjoint"` (AC5).
  - `"a_differing_child_digest_is_a_named_mismatch"` (AC6).
  - `"rounds_fields_and_versus_tables_round_trip"` (AC7, including today's reader on the
    new file).
  - `"rounds_and_against_arguments"` (AC8).

**Rule-clause map (the `DEC-091` amendment).**

| clause | test | path that must reach it |
|---|---|---|
| item 7, the plan and its alternation | `the_round_plan_alternates_the_first_binary`; AC9 | the parent's spawn loop calls the planner |
| item 7, the defaults of `--rounds` | `rounds_and_against_arguments` | `parse_args` |
| item 8, the 1.20x rule, strictly greater | `a_child_over_1_20x_the_fastest_is_slow` (`[1000, 1200]` and `[1000, 1201]`) | the parent applies it per binary per row |
| item 8, two replacements, rule re-applied | `slow_children_get_at_most_two_replacements` | the parent's replacement pass |
| item 8, the median of the non-slow | `the_statistic_is_the_median_of_the_non_slow_children` | the versus row |
| item 9, the digest gate across binaries | `a_differing_child_digest_is_a_named_mismatch`; AC9's red proof | the parent's exit code |
| item 9, a default sweep unchanged | `a_default_sweep_writes_todays_toml`; `every_committed_report_still_parses` | `write_results`, `parse_results` |

**Distinguishing fixtures for the pre-registered mutants.** The build shows each red with a
temporary patch and names the failing test.
1. The threshold at 1.15x: `[1000, 1160]` flags the second (1.16x; none at 1.20x).
2. `>=` for `>`: `[1000, 1200]` flags the second.
3. The ratio taken against the row's median instead of its fastest:
   `[1000, 1100, 1110, 1120, 1210]`: against the fastest, 1,210 is slow (1.21x); against
   the median 1,110 it is not (1.09x).
4. Floating-point `best as f64 > fastest as f64 * 1.2`:
   `[36028797018963968, 43234556422756762]`. In `f64` the product rounds up past the
   second value, so the float form does not flag it; the integer rule does. (At ordinary
   magnitudes the two forms agree, so the fixture has to be this large.)
5. No cap on replacements: three slow children get three.
6. The statistic over all children instead of the non-slow: `[1000, 1040, 1400, 1420,
   1440]` (three slow): index 2 of all is 1,400, index 1 of the two non-slow is 1,040.
7. The first binary not alternating: `the_round_plan_alternates_the_first_binary`.
8. Digest compared only within a binary: the `against` mismatch fixture.
9. Peak as the fastest child's instead of the largest: a fixture where they differ in
   `rounds_fields_and_versus_tables_round_trip`'s writer test (the record's builder).

**Moved assertions.** None. Every existing test in `tests/perf_bench.rs` holds: the
default path does not change.

## Non-Goals

- Any library change, any change to a measured number or the default sweep's report.
- A CI time gate (the `-PB` bodies never reach CI; `DEC-091`).
- Statistics beyond the median, range and disjointness (no confidence intervals, no
  criterion; `DEC-091` option C).
- Detecting slow mode in a single sweep. One child per row has no second child to compare
  with; the stage judges thin ceilings on rounds instead.
- Diagnosing the cause of slow mode (core placement, thermal state, another process).
- Building the `--against` binary for the caller: the caller builds `main` in its own
  worktree, as the by-hand rounds did.
- Changing earlier specs' recorded numbers or the baseline.

## Notes for the Implementer

- **Pure first.** Put the plan, the rule, the statistic, the versus row and the TOML pieces
  in `tests/support/perf_bench.rs` as functions over plain data, test them there, and keep
  the example's new code to spawning and printing.
- **The child protocol does not change.** The `--against` binary gets exactly the
  `--child <body> <entry> <runs> <threads>` arguments `spawn_child` passes today, under the
  same `/usr/bin/time` wrapper, and its line is parsed by the same `parse_child_line`. So
  `main`'s binary at any commit since SPEC-107 works.
- **Integer rule.** `u128::from(best) * 100 > u128::from(fastest) * 120`.
- **Writing the default report.** Gate every new key on `rounds > 1 || against.is_some()`,
  so AC1's literal comparison holds byte for byte.
- **Time only on a quiet machine** for AC9, none of your own jobs running, the load
  recorded.
- The `-PB` bodies have no licence: commit no report from them in this spec (AC9's output
  goes in the handback as text).

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Put a self-versus-copy control into any acceptance criterion that times two binaries.
   AC9 compared this branch with `main`, both the same library code, and its rows came in
   at 0.995 to 1.001, so it passed; but those rows were not the ones the path length moves,
   and the binaries happened to sit at paths of similar length. The verify found the bias
   only because it timed a byte-identical copy of the binary against itself and got 0.954x,
   disjoint. A design that names every input of the measurement (here, where each binary is
   started from) would have listed the path and asked for that control.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-091` items 7 to 9 are accepted, with the verify's sentence in item 7 (both binaries
   start from links of equal path length) and a section recording the build's and verify's
   measurements and the two open edges. No template change now. Signals:
   `single-perf-sweep-cannot-judge-a-thin-time-ceiling` is done (the harness has rounds
   mode; whether the spec template's perf AC names it is left to the STAGE-041 close);
   `worktree-path-length-biases-a-cross-binary-timing` is new (a risk, watch), naming the
   earlier STAGE-041 time judgements the bias could reach; `token-estimate-undershoots-corpus-probing-specs`
   records that this estimate held.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. The verify's two XS edges (FU-1, FU-2 below) share one STAGE-041
   candidate line, to be taken with the next harness change. SPEC-114 is next and judges
   its ceilings with this mode.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — Before, a thin time ceiling was judged by a hand-written shell loop over `perf-bench`
   and hand-computed medians in every cycle, and one sweep could not tell a slow-mode child
   (25 to 35 % slow for its whole life) from a real cost; now
   `just perf-bench --rounds 5 --against <main's perf-bench>` alternates the two binaries,
   flags and re-runs any child over 1.20x its row's fastest, checks every child's digest
   across both, and prints each row's median ratio, ranges and whether they are disjoint,
   with `main` against itself reading 0.995x to 1.001x.

## Follow-ups

Raised in HANDOFF-227 (build) and HANDOFF-229 (verify), numbered here. The verify's fix
and tests are in PR 419, merged as `e6502ac`.

| id | finding | disposition |
|---|---|---|
| `FU-1` | `check_against` accepts an existing file that is not executable: the run then spends this binary's children of the first row and every `against` child fails (exit status 126), exit 1 instead of the usage error (exit 2) up front | `spec: STAGE-041 candidate line` — the harness's two edges, [XS] |
| `FU-2` | A row with `self` children but no `against` ones (the `against` binary refuses the row) prints `no children` in the rounds table, which reads as if neither binary ran | `spec: STAGE-041 candidate line` — the same line as FU-1 |
| `FU-3` | `--entry` is a substring match, so `--entry develop` also selects the `developed_mix` rows and `--entry colour_u16` the threaded form (as before SPEC-113) | `closed` — existing behaviour, noted for SPEC-114's runs in HANDOFF-227 and HANDOFF-229 |
| `FU-4` | With `--against`, the ratio carried a bias of about 5 % on some rows from the binaries' path lengths (verify V-1) | `fixed` — PR 419, equal-length links, `DEC-091` item 7; the by-hand hazard is `signal: worktree-path-length-biases-a-cross-binary-timing` |
