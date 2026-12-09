---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-091
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-006
repo:
  id: irradiance

created_at: 2026-11-28
supersedes: null
superseded_by: null
status: accepted                   # item 7 amended by PATCH-006 (padded link folders), 2026-12-07. Items 7 to 9 at the SPEC-113 ship, 2026-12-01 (proposed by its design; verify HANDOFF-229 approved them). Items 1 to 6: at the SPEC-107 ship, 2026-11-29 (verify HANDOFF-216 approved it); jysf accepts by merging the ship PR
deciders: [claude, jysf]

affected_scope:
  - examples/perf-bench.rs
  - tests/support/perf_bench.rs
  - tests/perf_bench.rs
  - reports/perf/stage-041-baseline.toml
  - app.just
  - projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md

tags:
  - performance
  - measurement
  - harness
  - stage-041
---

# DEC-091: STAGE-041 measures an OS peak per child process and the best of five runs, and gates only on digests

## Decision

Every time and memory number in STAGE-041 comes from `just perf-bench`
(`examples/perf-bench.rs`, SPEC-107), measured this way:

1. **One child process per body and entry.** The harness runs itself as a child for each
   (body, entry), one at a time, plus one `load` child per body (read, parse, unpack). The
   numbers never mix entries in one process.
2. **Time** is `Instant` around the entry call alone, in a release build. The headline is
   the **best of 5** timed calls after **1 warm-up**, and the median (index `len / 2` of the
   sorted runs) is also recorded. The threaded forms run at **T = 8**. `runs`, `T`,
   `available_parallelism` and `time_tool` (the `/usr/bin/time` invocation that took the
   peak) are recorded in `[settings]` with every result (`time_tool` added at build,
   recorded at the SPEC-107 ship).
3. **Peak memory** is the child's **maximum resident set size from the OS**, read from
   `/usr/bin/time` (`-l` on macOS, in bytes; `-v` on Linux, in kbytes × 1024). On macOS the
   harness also records `peak memory footprint`, the figure iPadOS's memory limit counts. No
   allocator estimate, no `getrusage` FFI, no `unsafe`, no dependency. A platform without
   the figure omits the field and never writes zero.
4. **Attribution.** Each row records `delta = entry_peak − load_peak`, the output's
   `dst_bytes` and the caller scratch's `scratch_bytes`. `delta − dst − scratch` is the
   entry's internal allocation. That is the number STAGE-041's memory specs target.
   - The absolute peak includes the raw file the child holds for the whole measurement
     (`std::fs::read`, about 90 MB on the Q3); the delta cancels it (noted at the SPEC-107
     ship from the verify, HANDOFF-216).
5. **Digest gate.** Each row's output digest is FNV-1a-64 over its little-endian bytes
   (`u16`, or `f32` bits), the scheme of the pinned tests (`tests/leica_colour.rs:128`,
   `:397`). A run fails (exit 1) when any timed run differs from its warm-up, when a
   partner form differs from its base form (each threaded form against its single-thread
   form, and `developed_mix_scratch` against `developed_mix`), or when a digest differs
   from the baseline. **Time and memory never fail a run.** (The scratch-mix pair was
   named at the SPEC-107 ship; the build gated it from the start, as AC2 requires.)
   - *Informational follow-ups, cosmetic, not scheduled:* SPEC-107 AC6's "six SKIP lines"
     is true of stdout only, because the corpus helper prints six more on stderr; and a
     failure line prints twice, once live during the sweep and once in the closing
     summary.
6. **The baseline** is `reports/perf/stage-041-baseline.toml`: a `[machine]` table, a
   `[settings]` table and one `[[result]]` per body and entry, holding scalars and digests
   only and no pixel data. It is summarised in the STAGE-041 file's `## Baseline`. An
   optimisation spec pre-registers its target as a ratio against a named row of it, then
   measures on the same machine with the same command. When the machine changes, it
   re-runs the baseline at main first and records both.

7. **Repeated rounds** (*proposed by SPEC-113's design, 2026-12-01; accepted at its ship, 2026-12-01*).
   `--rounds N` runs N children per applicable row; `--against PATH` names another
   `perf-bench` executable (say `main`'s, built in its own worktree) whose children run
   with the same `--child` arguments. Rounds are outermost; within a round each row runs
   one child of each binary back to back, the `--against` binary first in odd rounds and
   second in even ones. `--rounds` defaults to 1, or 5 with `--against`. This is the
   by-hand protocol SPEC-111 and SPEC-112 judged their time ceilings on, built in.
   With `--against`, both binaries' children start from symlinks of equal path length in
   one directory (SPEC-113's verify): a child's start path sits on its initial stack, and
   its length alone moved Pixel `colour_f32` about 5 % between byte-identical copies
   (0.942x to 0.958x, disjoint, on every repeat; 0.997x to 1.008x through the links), a
   bias that follows the binary, so alternation cannot cancel it.
8. **Slow-mode children** (*same amendment*). Within one binary's children of one row, a
   child is slow when its best exceeds 1.20 times the fastest child's best
   (`best · 100 > fastest · 120`, integers). Each slow child prints a `SLOW-CHILD` line and
   gets one replacement child after the last round, at most two per binary and row, and the
   rule is applied again over all of them. A row's statistic for a binary is the median of
   its non-slow children's bests, with their range; with `--against` the row records the
   ratio of the two medians and whether the ranges are disjoint. A single child per row
   has no second child to compare with, so one sweep cannot detect slow mode; thin time
   ceilings are judged on rounds. A slow child never fails a run (item 5).
   - Why 1.20x: in 1,064 children of the SPEC-111, SPEC-112 and SPEC-114 rounds no child
     was more than 1.15x its row's fastest (the largest 1.127x, a threaded row in a round
     that started at load 11.9), and the slow mode SPEC-110's verify saw ran at 1.25x to
     1.35x.
9. **What rounds add to the report** (*same amendment*). Every child of a row, of both
   binaries, must give the same digest, or the run exits 1 (the item 5 gate across
   binaries). With more than one round or with `--against`, `[settings]` gains `rounds`
   and `against`, each `[[result]]` gains `children`, `child_best_ns` and
   `slow_children` (its `best_ns` the smallest best over its children, its peaks the
   largest), and each row a `[[versus]]` table. Without them the sweep, its children and
   its file are exactly as before, and every earlier report still reads.

## Context

STAGE-041's Design Notes require "the same harness, release build, same machine, best of
N, with peak memory from the OS", and they make output-identical the gate. Before SPEC-107
the numbers came from one-off probes with no recorded machine and no check on the output.
SPEC-107's design probe (2026-11-28, Apple M4 Pro) showed the following:

- `/usr/bin/time -l` reproduces the stage's figures: the Q3 colour develop at 1,060 MB,
  the developed mix at 576 MB.
- The load child (213 MB on the Q3) plus the known buffers accounts for the colour
  develop's delta within 1 MB.
- The FNV digest reproduces every `DEVELOPED_PINS` value it was compared against.

## Alternatives Considered

- **Option A: an in-process counting allocator.**
  - What it is: a `#[global_allocator]` wrapper in the example that counts the live-bytes
    high-water mark.
  - Why rejected: it is an allocator estimate, which the stage rules out. It misses page
    rounding and allocator retention, which is what iPadOS counts. And it needs `unsafe`
    (`GlobalAlloc`).
- **Option B: `getrusage(RUSAGE_SELF)` in the child through an `extern "C"` block.**
  - What it is: the same OS number, read in-process.
  - Why rejected: `unsafe` and a hand-written `rusage` layout per platform, for a number
    `/usr/bin/time` already prints. `RUSAGE_CHILDREN` in the parent cannot work either,
    because it is a high-water mark over all children and never resets.
- **Option C: criterion or another bench crate.**
  - What it is: `benches/` with a statistics framework.
  - Why rejected: a new dev-dependency graph to licence-check (DEC-010, DEC-023), and still
    no peak memory. Statistics beyond best and median buy nothing at 1 to 5 s per call.
- **Option D (chosen): a child per measurement under `/usr/bin/time`, with a digest
  gate.**
  - What it is: the items above.
  - Why selected: the peak comes from the OS as the stage requires, it needs no dependency
    or `unsafe`, and the attribution comes for free. The repo already has the shape of a
    timing example and a release recipe (`examples/unpack-timing.rs`, `app.just:448-466`).

## Consequences

- **Positive:** Every later STAGE-041 spec has a named number to beat and a mechanical
  proof that it produced the same bytes. A wrong-output run cannot pass as a fast run.
- **Negative:** The numbers are per machine and local only. The `-PB` bodies never reach
  CI, so CI cannot gate time or memory, as the stage already says. A full sweep takes about
  12 minutes. Linux needs GNU `time` installed for memory.
- **Neutral:** Max RSS on macOS counts pages touched, so a buffer the code allocates but
  never writes does not show. Every entry writes its whole output.

## Validation

- SPEC-107's acceptance criteria: the Q3 colour delta is explained by its buffers within
  5 %, every warped-body digest equals `DEVELOPED_PINS`, and the red-proof shows that a
  mutated baseline digest exits 1.
- Revisit if two runs of the same commit on the same machine differ by more than 10 % in
  best time. That would mean best of 5 is too noisy and N should rise. Revisit also if an
  optimisation's win shows in footprint but not in RSS, or the other way round.

## Accepted at the SPEC-113 ship (2026-12-01)

Items 7 to 9: design PR 417 (shared with SPEC-114), build PR 418 (merged as `3f10925`),
verify PR 419 (approved, merged as `e6502ac`).

- **The equal-length start paths are part of item 7.** The verify found that, with
  `--against`, a binary's start path length alone moved some rows by about 5 %:
  byte-identical copies at path lengths 198 and 202 read Pixel `colour_f32` at 0.942x to
  0.953x, disjoint on every repeat, while lengths 206 to 262 read 0.993x to 1.006x. The path
  sits on the child's initial stack (`argv[0]` and the executable path), so it shifts stack
  alignment, and the bias follows the binary, which alternation cannot cancel. Both binaries
  now start from links of equal length in one temporary directory, removed after the run; a
  link of this binary's path length to the copy that read 0.946x read 0.998x to 1.001x. The
  same hazard applies to any by-hand main-versus-branch timing run from worktrees whose
  paths differ in length (signal `worktree-path-length-biases-a-cross-binary-timing`).
- **Measured.** At the build, main against main on the Q2 `develop` rows and Pixel
  `colour_u16` (five rounds, load 3.1 to 4.0): every ratio 0.995 to 1.001, ranges
  overlapping, no slow child. A forced slow child (2.004x) was flagged and re-run with exit
  0; a perturbed digest gave four named mismatch lines and exit 1. At the verify, after the
  fix: AC9 rows 0.998 to 1.000, and Q3 and Pixel rows 0.973 to 1.011 at load 4.6 to 6.7. A
  default sweep spawns the same 63 children in the same order and writes the same keys and
  digests as before; every committed report still reads.
- **Two small edges left open** (SPEC-113 FU-1, FU-2): an `--against` path that is an
  existing but non-executable file passes the pre-check, so every `against` child fails
  (exit 1) after this binary's children have run, where exit 2 up front was meant; and a row
  where only this binary has children prints `no children` in the versus section. Neither
  changes a measured number.

## Amended by PATCH-006 (2026-12-07): the rounds' link folder is padded per round

Item 7's equal-length links remove the difference between the two binaries' start paths,
but not their shared absolute length, and SPEC-122's verify (HANDOFF-247, F-1) found a
narrow slow window in that length: one binary copied into folders whose names differed
only in length ran M11 `mix_plane` at 1,034 to 1,041 ms except at absolute start paths of
99, 103 and 107 characters (1,639 to 1,656 ms, 1.59x); main's binary except at 95 and 99.
The window sits at a different place for each binary, and the parent's folder name holds
its PID, so one rounds run could read the same bytes at 1,425.7 ms and the next at
1,031.2 ms.

With `--against`, each child now starts from a sub-folder of the run's link folder whose
name is padded by `(17 · i) mod 64` characters, where `i` is the child's index (round `r`
is `r − 1`, replacement `k` is `rounds + k − 1`); both binaries of a round share it. So a
row's rounds start from different absolute lengths spread over 64 characters, a window
under 17 characters wide holds fewer than half of them from 3 rounds, and a replacement
never re-runs from a length a round of that run used. A child that does land in a window
reads slow and is left out of the median by item 8. Nothing else changes: the children,
their order, the digest gate and the report's fields are as before; the link folder is
removed after the run as before. `tests/perf_bench.rs`
`patch006_each_round_starts_from_a_differently_padded_folder` pins the spread.

The 17-character bound is about one window, and windows recur: PATCH-006's verify swept one
binary over absolute start paths of 57 to 177 characters, one at a time, and M11 `mix_plane`
ran slow at 72 to 81 (1.60x), 152 to 161 (1.40x) and from 174 (1.88x), up to 22 % of any
64-character span; LEICA-Q2 `develop` had no window. What keeps a row's median out of them
is the spread and item 8 together: a child in a window reads above 1.2x the fastest and is
left out. Replayed over that sweep from every base, the padded median stayed within 1.1 % of
the fast reading at 3, 5 and 7 rounds, where one unpadded length in five read 1.4x to 1.9x.
A window milder than item 8's 1.2x, or a span mostly inside windows, is not covered.

## References

- Related specs: SPEC-107 (the harness), SPEC-069 (`examples/unpack-timing.rs`), SPEC-100
  (FU-3, FU-4), SPEC-099 (FU-8)
- Related decisions: DEC-010 (dev-only dependencies), DEC-088 (the warped colour develop
  and its single-thread fallback)
- Stage: `projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
