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
status: accepted                   # at the SPEC-107 ship, 2026-11-29 (verify HANDOFF-216 approved it); jysf accepts by merging the ship PR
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

## References

- Related specs: SPEC-107 (the harness), SPEC-069 (`examples/unpack-timing.rs`), SPEC-100
  (FU-3, FU-4), SPEC-099 (FU-8)
- Related decisions: DEC-010 (dev-only dependencies), DEC-088 (the warped colour develop
  and its single-thread fallback)
- Stage: `projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
