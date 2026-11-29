---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-107
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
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
  to_agent: claude-opus-5           # HANDOFF-215; filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-11-28

references:
  decisions: [DEC-091, DEC-010, DEC-016, DEC-088]
  constraints: [no-new-top-level-deps-without-decision, no-copyleft-dependencies, library-not-application]
  related_specs: [SPEC-069, SPEC-099, SPEC-100]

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
value_link: "infrastructure enabling STAGE-041's measured optimisations: the per-entry, per-body time and peak-memory baseline every later spec pre-registers its target against"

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
  tokens_estimate: 70000000         # design 6M + build 35M + verify 21M + ship 8M
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 9683017
      estimated_usd: 7.58
      duration_minutes: 21
      recorded_at: 2026-11-28
      notes: "Design in a side session started by the PROJ-006 orchestrator: reading, the probe (every entry once under /usr/bin/time on the six bodies), DEC-091, this design, HANDOFF-215 and the build prompt. A FLOOR measured just before the commit over transcript 5f527543-ef43-4943-9a7e-c044ad33a1f4.jsonl (47 unique message.ids, all claude-opus-5-5, no subagents): input 94 + cache-creation 141,647 + cache-read 6,389,120 + output 42,706, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Re-summed at ship (2026-11-29) over the whole transcript (63 unique message.ids, all claude-opus-5-5, no subagents): input 132 + cache-creation 155,663 (all 1-hour) + cache-read 9,475,809 + output 51,413, priced as above; the floor was 6,573,567 / 5.68 USD. Duration is the transcript's first-to-last timestamp (the floor's 40 was an estimate). Counted here, so the STAGE-041 orchestration cost must not count this transcript again."
    - cycle: build
      handoff: HANDOFF-215
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 13615935
      estimated_usd: 10.24
      duration_minutes: 63
      recorded_at: 2026-11-28
      notes: "Build of the perf-bench harness and the STAGE-041 baseline. Sweep 722 s on an M4 Pro. Every pinned digest holds; AC4 is off by 0.39 percent; AC5 is inside the band. The handback's figure, 10,619,029 / 8.51 USD, was a FLOOR taken before the handback commit over transcript c15d5e8b (61 messages). Re-summed at ship (2026-11-29) over the whole transcript c15d5e8b-bb55-48d7-acce-c383cc50ab7a.jsonl (74 unique message.ids, all claude-opus-5-5, no subagents): input 152 + cache-creation 179,954 (all 1-hour) + cache-read 13,365,535 + output 70,294, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript's first-to-last timestamp, including the 12-minute sweep and a 20-minute wait for another session's builds."
    - cycle: verify
      handoff: HANDOFF-216
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 9605356
      estimated_usd: 7.37
      duration_minutes: 38
      recorded_at: 2026-11-28
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured just before the handback commit over transcript 36797786-22b7-4368-a011-8c683a984c29.jsonl (41 unique message.ids, all claude-opus-5-5, no subagents): input 82 + cache-creation 150,774 (all 1-hour) + cache-read 6,636,851 + output 30,275, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Re-summed at ship (2026-11-29) over the whole transcript (54 unique message.ids, all claude-opus-5-5, no subagents): input 110 + cache-creation 165,309 (all 1-hour) + cache-read 9,399,260 + output 40,677, priced as above; the floor was 6,817,982 / 5.58 USD. Duration is the transcript's first-to-last timestamp."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3234234
      estimated_usd: 3.07
      duration_minutes: 3
      recorded_at: 2026-11-29
      notes: "Ship in a side session started by the PROJ-006 orchestrator: re-summing the three earlier transcripts, DEC-091 promotion with the verify's notes, reflection, follow-ups, signal, the STAGE-041 backlog reordered from the baseline, brief, archive, brag. A FLOOR, measured from transcript 6a51ff45-7473-4e6c-9b18-6f79fef5830c.jsonl (25 unique message.ids, all claude-opus-5-5, no subagents) before the commit, the PR and the CI watch: input 52 + cache-creation 112,089 (all 1-hour) + cache-read 3,106,390 + output 15,703; duration is the first-to-last timestamp at measurement, priced as the design."
  totals:
    tokens_total: 36138542
    estimated_usd: 28.26
    session_count: 4
shipped_at: 2026-11-29
---

# SPEC-107: A benchmark harness for the colour, warp and mixer entries with a recorded baseline

## Context

STAGE-041 (PROJ-006) makes the colour, warp and mixer paths cheaper in time and memory with
every output bit-identical. Its Design Notes bind every spec in it to "measure before and
after with the same harness, release build, same machine, best of N, with peak memory from
the OS". This is that harness, the first line of the stage backlog. It sets the baseline the
later specs (SPEC-100 FU-3 the camera ring, FU-4 the threaded warped gather, SPEC-099 FU-8
the CA step) each pre-register a target against, and the stage says the baseline decides
their order.

Today the numbers come from ad-hoc probes: SPEC-100's verify measured the Q3 colour develop
at 4.2 to 4.4 s and 1.06 GB, nothing records the machine or the command, and nothing checks
that a timed run produced the right pixels. The repo already has three single-file timing
examples (`examples/unpack-timing.rs`, `orient-timing.rs`, `ljpeg-timing.rs`, recipes at
`app.just:451-466`). This spec generalises their shape to every entry and every held body,
adds peak memory, and adds a digest gate.

DEC-091 records the measurement contract (what "time" and "peak" mean, the digest gate, the
results file) so the later specs cite one rule, not this spec's prose.

## Goal

`just perf-bench` runs each colour, warp, mixer, develop and unpack entry on each held body in
a release build and writes a table plus a TOML results file with, per entry and body, best
and median time, OS peak memory, the buffers that explain it and an output digest. A run
whose digest differs from the committed baseline exits 1. The baseline from this machine is
committed in `reports/perf/stage-041-baseline.toml` and summarised in the STAGE-041 file.

## Inputs

- **Files to read:** `examples/unpack-timing.rs` (the shape: `#[path]` corpus support, SKIP
  line, machine lines, warm-up then median), `tests/support/corpus.rs` (`Manifest::load`
  :181, `get` :212, `CorpusFile::require` :425), `tests/leica_colour.rs:128` and `:397` (the
  FNV-1a-64 digests, `u16` and `f32` bits, the pins use) and `:672-705` (`DEVELOPED_PINS`), `src/color.rs` and `src/develop.rs` (the entries,
  below), `app.just:448-466` (the timing recipes).
- **External tools:** `/usr/bin/time` (BSD `-l` on macOS, GNU `-v` on Linux), `sysctl`,
  `sw_vers`, `rustc -V`, `git describe`. Run, never linked.
- **Corpus:** `$IRRADIANCE_CORPUS_DIR` (locally
  `~/PSeven/experiments/crustimg_redo_plus/images`), resolved by `CorpusRoot::resolve`.

### The entries (cited from the tree at `d63947d`)

| id | call | output | on |
|---|---|---|---|
| `unpack` | `plane::unpack_into` (`src/plane.rs:582`) | `u16`, w·h | every file |
| `develop` | `develop::develop_into` (`src/develop.rs:1621`), the mono develop | `u16`, out_w·out_h | every file (it also develops a CFA mosaic as mono; probed) |
| `colour_u16` | `color::develop_color_into` (`src/color.rs:463`) | `u16`, out·3 | CFA |
| `colour_f32` | `color::develop_color_f32_into` (`:554`) | `f32`, out·3 | CFA |
| `colour_u16_threaded` | `color::develop_color_into_threaded` (`:2242`), T threads | `u16`, out·3 | CFA |
| `colour_f32_threaded` | `color::develop_color_f32_into_threaded` (`:2279`), T threads | `f32`, out·3 | CFA |
| `srgb_plane_u16` | `color::srgb_linear_plane_into` (`:758`) | `u16`, w·h·3 | CFA |
| `srgb_plane_f32` | `color::srgb_linear_plane_f32_into` (`:793`) | `f32`, w·h·3 | CFA |
| `mix_plane` | `color::mono_mix_plane_into` (`:1053`), `LUMA` | `u16`, w·h | CFA |
| `developed_mix` | `develop::develop_with_into` (`src/develop.rs:1660`), `mono_mix: Some(LUMA)`, other fields `DevelopOptions::default()` (`:420`) | `u16`, `output_dimensions_with` | CFA |
| `developed_mix_scratch` | `develop::develop_with_scratch_into` (`:1759`), scratch of `scratch_len` (`:1712`), same options | `u16` | CFA |

`LUMA` is Rec. 709, `[2126, 7152, 722] / 10000`, the weights the pinned mix digests use
(`tests/colour_warp.rs:340`). "CFA" means `sensor.cfa` is present; a non-CFA file records
those entries as `n/a`, never as an error. Out dimensions come from
`develop::output_dimensions` (`:503`) or `output_dimensions_with` (`:526`). With a mandatory
warp the threaded colour forms fall back to the single-thread body (`src/color.rs:2253`,
`:2290`, DEC-088 item 2); the harness measures them anyway, so the Q2/Q3/SL3 rows show it.

### The bodies (manifest paths)

`LEICA-Q2/L1000750.DNG`, `LEICA-Q3-PB/leica_q3_01.dng`, `LEICA-SL3-PB/leica_sl3_01.dng`,
`LEICA-M11-PB/leica_m11_01.dng`, `GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng` (the
Pixel) and `LEICA-Q2-MONO/L1021223.DNG` (the monochrome file). One `const` list; adding the
M10 is one line, not this spec.

## Outputs

- **Files created:**
  - `examples/perf-bench.rs`: the harness (parent and child modes).
  - `tests/support/perf_bench.rs`: the pure logic, shared by `#[path]` with the example and
    the test: parsing `/usr/bin/time` output, best and median, the digest, the results
    file's writer and reader, the baseline comparison, the entry list per sensor kind.
  - `tests/perf_bench.rs`: tier-A tests of that logic (no corpus, CI runs them).
  - `reports/perf/stage-041-baseline.toml`: the committed baseline (numbers and digests
    only, no pixel data).
- **Files modified:**
  - `app.just`: a `perf-bench *ARGS` recipe beside `unpack-timing`.
  - `AGENTS.md` §6: one line for `just perf-bench`.
  - `projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`:
    a `## Baseline` section (the machine, then best time and peak RSS per entry and body).
  - `decisions/DEC-091-*.md`: status `accepted` at ship; `decisions/INDEX.md` regenerated.
- **No library change.** `src/` is untouched, `[dependencies]` stays empty, no new
  dev-dependency (`toml` is already one, DEC-010), no `unsafe`.

### How it works (DEC-091)

1. **Parent and child.** `perf-bench` with no `--child` is the parent. For each body
   present, it runs one child per entry, one at a time, then one `load` child per body.
   A child is the same binary (`std::env::current_exe`) run as
   `/usr/bin/time -l <exe> --child <manifest-path> <entry> <runs> <threads>` on macOS and
   `-v` on Linux. The child reads the file, parses it, unpacks it, allocates the output (and
   the scratch for `developed_mix_scratch`), runs one warm-up call then `runs` timed calls
   into the same buffers, and prints one line: `perf-bench-child entry=<id> best_ns=<n>
   median_ns=<n> digest=<16 hex> dst_bytes=<n> scratch_bytes=<n>`. The parent reads that
   line from stdout and the peak from `/usr/bin/time`'s stderr.
2. **Time** is `Instant` around the entry call alone (file read, parse, unpack and allocation
   excluded; `unpack` times the unpack call). Headline: best of `runs` (default 5) after one
   warm-up; the median is also recorded. `--runs N` overrides (N ≥ 1).
3. **Threads.** The threaded forms run at `T = 8` (`--threads T` overrides, T ≥ 1). Every
   other entry is single-threaded by construction. The results record `T` and
   `std::thread::available_parallelism()`.
4. **Peak memory** is the child's maximum resident set size from the OS: BSD
   `maximum resident set size` (bytes) or GNU `Maximum resident set size (kbytes)` (× 1024).
   On macOS it also records `peak memory footprint`, the figure iPadOS's memory limit counts.
   The `load` child (read, parse, unpack, then exit) gives `load_peak`. Each row records
   `entry_peak − load_peak` as `delta`, plus `dst_bytes` and `scratch_bytes`, so
   `delta − dst_bytes − scratch_bytes` is the entry's internal allocation. If
   `/usr/bin/time` is absent or its output has no RSS line, the child runs bare and the
   memory fields are absent (`n/a` in the table); timing still runs.
5. **Digest** is FNV-1a-64 over the output's little-endian bytes (`u16`, or `f32` via
   `to_bits`), the scheme of `tests/leica_colour.rs:128` and `:397`, so a harness digest equals a
   pinned test digest. The child asserts every timed run's digest equals the warm-up's. The
   parent asserts that each threaded form's digest equals its single-thread form's on the
   same body, and compares every digest with the baseline file. Any mismatch prints
   `perf-bench: DIGEST MISMATCH <body> <entry> expected <hex> got <hex>` and the run exits 1
   after finishing the sweep, so one mismatch does not hide another.
6. **Results.** A markdown table on stdout, one row per body and entry, with these columns:
   best ms, median ms, peak MB, footprint MB, delta MB, dst MB, digest. A TOML file goes to
   `--out` (default `target/perf-bench/latest.toml`), with a `[machine]` table (model, CPU,
   arch, logical cores, memory bytes, OS version, `rustc -V`, `git describe --always
   --dirty`, profile `release`), a `[settings]` table (runs, warm-up 1, threads,
   available_parallelism, and `time_tool`, the `/usr/bin/time` invocation that took the
   peak; added at build, listed here at ship) and one `[[result]]` per body and entry: `body`, `entry`,
   `applicable`, `best_ns`, `median_ns`, `peak_rss_bytes`, `peak_footprint_bytes`,
   `load_peak_rss_bytes`, `dst_bytes`, `scratch_bytes`, `digest`. A field the platform cannot
   give is omitted, never written as zero.
7. **Baseline comparison.** `--baseline <path>` (default
   `reports/perf/stage-041-baseline.toml` when it exists; `--no-baseline` turns it off) is
   read with the `toml` dev-dependency. For each row the parent prints the best-time and
   peak ratio against the baseline beside the row, and gates only on the digest. A row
   missing from the baseline is reported `new` and does not fail. Time and memory never fail
   a run (the stage's Design Notes: numbers are local).
8. **Missing files.** A body the manifest resolves as absent prints
   `perf-bench: SKIP <manifest path> absent` and is left out of the results. If no body is
   present the run prints the SKIP lines and exits 0. CI never runs the harness. CI's
   existing `cargo clippy --all-targets --all-features -- -D warnings` and
   `cargo check --all-targets --all-features` (`.github/workflows/ci.yml:111`, `:428`)
   already compile every example, so no CI change is needed.
9. **Filters.** `--body <substring>` and `--entry <substring>` restrict the sweep. `--help`
   prints the flags. An unknown flag or a bad value exits 2 with the usage line.
10. **Exit codes.** 0 for a clean or all-SKIP run, 1 for a digest mismatch or an entry that
    returned `Err` on a held body (named with the error), 2 for usage.

### Flags and defaults

| flag | values | default |
|---|---|---|
| `--runs N` | integer ≥ 1 | 5 |
| `--threads T` | integer ≥ 1 | 8 |
| `--out PATH` | a path | `target/perf-bench/latest.toml` |
| `--baseline PATH` | a path | `reports/perf/stage-041-baseline.toml` if present |
| `--no-baseline` | none | off |
| `--body S`, `--entry S` | substring | all |
| `--child ...` | internal | not for humans |

The recipe is `perf-bench *ARGS: cargo run --release --all-features --example perf-bench --
{{ARGS}}`, release because a debug timing means nothing (`app.just:448`).

### Design probe (2026-11-28, this machine, release, one run each)

A throwaway example (kept in the session notes as `spec-107-design-probe.rs.txt`, never
committed) ran each entry once under `/usr/bin/time -l`. Machine: Apple M4 Pro, 14 cores,
48 GiB, macOS 26.6.2.

| body | entry | time | max RSS | digest |
|---|---|---|---|---|
| Q3 | load (read + unpack) | unpack 0.28 s | 213 MB | – |
| Q3 | `develop_color_into` | 4.59 s | 1,060 MB | `3a822d1812f19464` (= the SPEC-100 pin) |
| Q3 | `develop_color_into_threaded`, 8 | 4.51 s (falls back) | 1,060 MB | the same |
| Q3 | `srgb_linear_plane_into` | 2.63 s | 698 MB | `c6f67381a8b94593` |
| Q3 | `mono_mix_plane_into` | 2.45 s | 456 MB | `97329ab81317c5ec` |
| Q3 | developed mix, `LUMA` | 3.40 s | 576 MB | `e92825ab103f946b` (= the pin) |
| Q2 | `develop_color_into` | 3.56 s | 844 MB | `15fde0a3aad3b45e` (= the pin) |
| Q2 | developed mix | 2.73 s | 467 MB | `0ade89425f876db3` (= the pin) |
| SL3 | `develop_color_into` | 4.78 s | 1,048 MB | `1d8d6442e403cd46` (= the pin) |
| SL3 | developed mix | 3.49 s | 564 MB | `bf5fe5e4fe7a7c6c` (= the pin) |
| M11 | `develop_color_into` | 1.38 s | 708 MB | `fb382cb038df474b` |
| Pixel 7 Pro | `develop_color_into` | 0.44 s | 128 MB | `21dfc243670b020e` |
| Q2 Monochrom | `develop_into` | 0.78 s | 466 MB | `70ee1ab38fe6582a` |
| Q2 Monochrom | `develop_color_into` | `NotAColorFilterArray` | – | so colour entries are `n/a` on it |

What this proves for the design:
- The method reproduces the stage's numbers (Q3 colour 1.06 GB, mix 0.58 GB).
- The FNV digest reproduces the pinned test digests on all three warped bodies.
- The attribution works. The Q3 colour delta is 1,060 − 213 = 847 MB, and the buffers
  account for it: dst 362 MB + the camera buffer 363 MB + the green plane 121 MB = 846 MB.
- On macOS, `peak memory footprint` tracks max RSS within 1 MB.
- A full sweep at 5 runs takes about 10 to 12 minutes, most of it the colour forms on the
  Q3 and the SL3.

## Acceptance Criteria

- [ ] **AC1, entries and bodies.** On this machine, with the corpus set, `just perf-bench`
      produces a row for every entry in the table above on each of the five colour bodies,
      and `unpack` and `develop` rows on the monochrome file, whose colour entries are `n/a`.
      No row errors. That is 5 × 11 + 2 = 57 measured rows, plus 9 `n/a` rows.
- [ ] **AC2, digests equal the pins.** The baseline's `colour_u16` digests for the Q2, Q3
      and SL3, its `colour_f32` digests and its `developed_mix` digests equal the values
      pinned in `DEVELOPED_PINS` (`tests/leica_colour.rs:672-705`: `colour`, `colour_f32`,
      and `mix[0]`, the default-options mix). A threaded form's digest
      equals its single-thread form's on every body, and `developed_mix_scratch` equals
      `developed_mix`.
- [ ] **AC3, the digest gate bites.** With one digest in a temporary copy of the baseline
      changed, `just perf-bench --body Q2 --entry colour_u16 --baseline <copy>` prints the
      `DIGEST MISMATCH` line naming that body and entry, and exits 1. The unmutated copy
      exits 0. This is a red-proof, run locally at build and at verify, never in CI.
- [ ] **AC4, peak memory from the OS.** Every measured row on macOS has `peak_rss_bytes` and
      `peak_footprint_bytes` from `/usr/bin/time -l`, and `load_peak_rss_bytes` from the load
      child. The Q3 `colour_u16` row's `delta − dst_bytes` is within 5 % of 484 MB (the
      camera buffer plus the green plane, 3A + A at A = 60,496,384 u16 samples). Falsifier:
      a peak read from anywhere other than the OS, or a delta that the buffers cannot
      explain.
- [ ] **AC5, timing.** Each row records best and median of `runs` timed calls after one
      warm-up, at `T` threads, with `T`, `runs` and `available_parallelism` in `[settings]`.
      Pre-registered sanity band, which is not a gate: the Q3 `colour_u16` best is in 3.5 to
      5.5 s and its peak in 0.95 to 1.15 GB. A baseline outside the band is reported in the
      handback with the cause, never by widening the band.
- [ ] **AC6, missing corpus.** With `IRRADIANCE_CORPUS_DIR` set to an empty temp directory,
      `just perf-bench` prints six `SKIP` lines and exits 0.
- [ ] **AC7, usage.** `--runs 0`, `--threads 0`, `--runs x` and an unknown flag each exit 2
      with the usage line. `--help` exits 0.
- [ ] **AC8, results file.** The TOML written to `--out` parses with the `toml` crate, has
      `[machine]`, `[settings]` and one `[[result]]` per row, and contains no pixel data
      (every value is a scalar listed in item 6 above).
- [ ] **AC9, baseline committed.** `reports/perf/stage-041-baseline.toml` is the build's
      full run at the defaults. The STAGE-041 file gains a `## Baseline` section with the
      machine line and, per body, best time and peak RSS for each entry. The built-from
      `git describe` is the build branch's commit, clean.
- [ ] **AC10, no library change.** `git diff origin/main -- src/ Cargo.toml` is empty after
      the build. CI is green, including clippy over all targets, so the example compiles
      warning-free, and the tier-A tests in `tests/perf_bench.rs` pass.

## Failing Tests

Written now; the build makes them pass. All tier A: no corpus and no `/usr/bin/time` needed,
so CI runs them.

- **`tests/perf_bench.rs`** (`#[path = "support/perf_bench.rs"] mod perf_bench;`)
  - `parses_bsd_time_l_peak_and_footprint` asserts that a captured macOS `time -l` stderr
    (the probe's Q3 colour text, as a fixture string) gives
    `rss = Some(1_060_208_640)` and `footprint = Some(1_059_800_120)`.
  - `parses_gnu_time_v_kbytes_times_1024` asserts that a GNU `-v` block with
    `Maximum resident set size (kbytes): 1035360` gives `rss = Some(1_060_208_640)` and
    `footprint = None`.
  - `no_rss_line_is_none_not_zero` asserts that text with no RSS line gives `None` for both.
  - `best_and_median_odd_and_even` asserts that `[5,1,3]` gives best 1 and median 3, and
    that `[4,1,3,2]` gives best 1 and median 3. The median is index `len / 2` of the
    sorted list, the rule `examples/unpack-timing.rs` uses (`times[RUNS / 2]`).
  - `digest_is_the_pinned_tests_fnv1a` asserts that the digest of `[]` is
    `0xcbf29ce484222325` and that the digest of `[0x0102u16]` equals
    `fnv1a([0x02, 0x01])`, computed in the test from the FNV constants, so the byte order is
    pinned.
  - `f32_digest_hashes_the_bits` asserts that `-0.0` and `0.0` hash differently.
  - `child_line_round_trips` asserts that formatting then parsing a child line returns the
    same fields, and that a line missing `digest=` is an error naming the field.
  - `results_toml_round_trips_and_omits_absent_fields` asserts that two records, one with
    footprint `None`, written then parsed with `toml` give the same values, and that the
    `None` record has no `peak_footprint_bytes` key.
  - `baseline_mismatch_names_body_and_entry` asserts that comparing a run against a
    baseline with one changed digest returns exactly one mismatch, with that body, entry,
    expected and got.
  - `row_absent_from_baseline_is_new_not_a_mismatch` asserts that the result is `New` and
    that there are no mismatches.
  - `entries_for_cfa_and_mono` asserts that the CFA list is the 11 ids in table order, and
    that the mono list is `unpack, develop` with the other 9 `n/a`.
  - `usage_rejects_zero_and_junk` asserts that the argument parser returns a usage error
    for `--runs 0`, `--threads 0`, `--runs x` and `--frobnicate`, and returns the defaults
    of the flag table for no arguments.

**Rule-clause map (DEC-091).**

| clause | test or check | path reached |
|---|---|---|
| 1 parent and child | AC1 run; `child_line_round_trips` | the parent spawning `--child` |
| 2 best and median | `best_and_median_odd_and_even`; AC5 | the child's timing loop |
| 3 threads fixed and recorded | AC5 (`[settings]`); `usage_rejects_zero_and_junk` | the parsed T reaches the threaded call |
| 4 OS peak and attribution | `parses_bsd_*`, `parses_gnu_*`, `no_rss_line_*`; AC4 | the stderr parse, and the load child |
| 5 digest scheme and gate | `digest_is_*`, `f32_digest_*`, `baseline_mismatch_*`; AC2; AC3 red-proof | the parent's comparison and exit 1 |
| 6 results, no zero for absent | `results_toml_*`; AC8 | the writer |
| 7 time never gates | AC3's unmutated control, at a different machine load | the comparison returns only digest mismatches |
| 8 missing corpus | AC6 | `require` returns `None` |

**Distinguishing fixtures.** The median test uses an even-length list, so index `len / 2`
and `(len − 1) / 2` give different answers. The GNU test's kbytes value is not a multiple of
the BSD bytes value, so a missing `× 1024` fails it. The `[0x0102]` digest separates
little-endian from big-endian. `-0.0` against `0.0` separates hashing the bits from hashing
the value.

**Moved assertions.** None. No behaviour changes.

## Non-Goals

- Any change under `src/`, any optimisation, or any change to `DEVELOP_VERSION` or
  `MONO_MIX_VERSION`.
- Gating time or memory anywhere, locally or in CI. Running the harness in CI.
- A dependency (criterion, a `libc` binding), `unsafe`, or a `getrusage` FFI. The OS peak
  comes from `/usr/bin/time`.
- Allocation counting (the stage's CI-side guard is each optimisation spec's job, on
  synthetic files).
- Bodies beyond the six (the M10 and the Pixel 3a and 4a are one-line additions later).
- Committing any `-PB` file or derived pixels. Digests and sizes are not pixels, as the
  tests already pin `-PB` digests.

## Notes for the Implementer

- Start from `examples/unpack-timing.rs`. Reuse its `command_line` helper and machine lines,
  and its `#[path = "../tests/support/corpus.rs"] mod corpus;`.
- Keep everything testable in `tests/support/perf_bench.rs`. The example is wiring:
  spawning, the calls and printing.
- `vec![0u16; n]` is lazily mapped; every entry writes its whole output, so the peak is
  honest. Do not pre-touch the buffers. That would move the peak off the entry's own
  behaviour.
- Run children strictly one after another; parallel children would distort both numbers.
- The child must not print anything but its one line to stdout. `/usr/bin/time` writes to
  stderr.
- Panics and `expect` are fine in an example (the panic-free lint covers `--lib` only,
  `guidance/constraints.yaml` line 33), but an entry's `Err` on a held body is a reported
  failure with exit 1, not a panic.
- The full sweep takes about 12 minutes; run it in the background.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*


1. **What would I do differently next time?**
   — List the harness's wiring in the Failing Tests from the start, not only its pure
   logic. The build's 14 tests pinned the parsers, the digest and the results file, but
   the verify's hand mutants found 12 survivors, all in the routing: a flag setting the
   wrong field, `--child` with runs and threads swapped, partners compared across bodies,
   the delta and the ratios reversed, a short digest or a foreign line prefix accepted.
   And price a sweep by its messages, not its wall time: two 12-minute sweeps cost few
   tokens.

2. **Does any template, constraint, or decision need updating?**
   — DEC-091 is promoted to accepted at this ship. Item 5 now names the scratch-mix pair
   alongside the threaded pairs, item 2 records `time_tool` in `[settings]`, item 4 notes
   that the absolute peak includes the raw file the child holds (about 90 MB on the Q3)
   while the delta cancels it, and item 5 carries the two cosmetic notes as informational
   follow-ups. Item 6 of this spec lists `time_tool`. No template change. Signal
   `token-estimate-undershoots-corpus-probing-specs` takes this spec as a data point the
   other way: the 70M four-cycle estimate covered a spec that took 36.1M (an overshoot),
   so it stays at N=2 undershoots.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. STAGE-041's backlog is reordered from the committed baseline: threading the
   warped colour gather (SPEC-100 FU-4) first, then the camera-RGB ring (SPEC-100 FU-3),
   then the CA step (SPEC-099 FU-8), plus a new candidate line for the developed mix's
   cost (3.4 s on the Q3 against 0.94 s for the mono develop). Each is written when the
   stage reaches it.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — Before, STAGE-041's numbers came from one-off probes with no recorded machine or
   command and no check that a timed run produced the right pixels. Now `just perf-bench`
   measures every colour, warp, mixer, develop and unpack entry on six held bodies (57
   measured rows) in about 12 minutes, with the OS peak and a digest gate against the
   committed baseline: on the Q3 the colour develop takes 4.31 s at 1,062 MB and the
   developed mix 3.42 s at 577 MB, and the verify's independent sweep matched all 66
   digests, every peak within 0.12 percent and the median time ratio 1.002.

## Follow-ups

Raised in HANDOFF-215 (build) and HANDOFF-216 (verify), numbered here. The verify's tests
are in PR 388, merged into PR 387 and squashed into `9e10494`.

| id | finding | disposition |
|---|---|---|
| `FU-1` | DEC-091 item 5 names only the threaded pairs as gated partners; the build also gates `developed_mix_scratch` against `developed_mix` (AC2 requires it) | `fixed` — at ship, item 5 names the scratch-mix pair |
| `FU-2` | The build added `time_tool` to `[settings]`; spec item 6 and DEC-091 did not list it | `fixed` — at ship, in spec item 6 and DEC-091 item 2 |
| `FU-3` | Every child holds the whole raw file (`std::fs::read`, about 90 MB on the Q3) for the measurement, so the absolute peak includes it; the delta cancels it | `fixed` — at ship, one line in DEC-091 item 4 |
| `FU-4` | AC6's "six SKIP lines" is true of stdout only: the corpus helper prints six more `SKIP ... MISSING` lines on stderr | `closed` — informational, cosmetic; noted in DEC-091 item 5 |
| `FU-5` | A failure line prints twice: once live during the sweep and once in the closing summary | `closed` — informational, cosmetic; noted in DEC-091 item 5 |
| `FU-6` | 12 hand mutants of `tests/support/perf_bench.rs` survived the build's 14 tests (flag routing, partner and baseline comparison wiring) | `fixed` — verify, five tests in `tests/perf_bench.rs` (PR 388); all 24 mutants now fail a test |
