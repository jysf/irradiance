---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-110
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
  decisions: [DEC-087, DEC-091, DEC-024, DEC-088, DEC-093]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red]
  related_specs: [SPEC-099, SPEC-107, SPEC-108, SPEC-109]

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
value_link: "the sensor-geometry planes onyx's viewport reads cost less time on the warped Leica bodies, every output byte unchanged"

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
  tokens_estimate: 60000000       # design 24M + build 18M + verify 14M + ship 4M (S spec; SPEC-109 ran 1.42x over its estimate)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 26515205
      estimated_usd: 18.51
      duration_minutes: 48
      recorded_at: 2026-11-30
      notes: "Design in a side session started by the PROJ-006 orchestrator: reading, a sample profile and a scratch-copy prototype of the CA step (no repo source edited), the main-versus-prototype corpus sweep, a full perf-bench of the prototype, a threading probe through the public rows forms, this design, HANDOFF-221 and the build prompt. A FLOOR measured just before the commit over transcript c4a45cdc-ea9d-460c-ae77-19c394b3a5fd.jsonl (109 unique message.ids, all claude-opus-5-5, no subagents): input 219 + cache-creation 272,043 (all 1-hour) + cache-read 23,873,445 + output 100,887, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI watch that follow are not counted; the ship re-sums the whole transcript. Counted here, so the STAGE-041 orchestration cost must not count this transcript again. Re-summed at ship (2026-11-30) over the whole transcript (116 unique message.ids, all claude-opus-5-5, no subagents): input 233 + cache-creation 278,322 (all 1-hour) + cache-read 26,130,278 + output 106,372, same pricing; duration first-to-last timestamp."
    - cycle: build
      handoff: HANDOFF-221
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 31773854
      estimated_usd: 21.32
      duration_minutes: 72
      recorded_at: 2026-11-30
      notes: "FLOOR measured live before the PR over transcript 20afa9c5-f83f-407d-af61-38286cdb390f.jsonl (116 unique message.ids, all claude-opus-5-5, no subagents): input 231 + cache-creation 256,074 (all 1-hour) + cache-read 26,493,150 + output 99,680, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI watch are not counted; the ship re-sums. Re-summed at ship (2026-11-30) over the whole transcript (131 unique message.ids, all claude-opus-5-5, no subagents): input 263 + cache-creation 274,780 (all 1-hour) + cache-read 31,383,479 + output 115,332, same pricing; duration first-to-last timestamp."
    - cycle: verify
      handoff: HANDOFF-222
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 29277918
      estimated_usd: 19.65
      duration_minutes: 124
      recorded_at: 2026-11-30
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 99ef0286-b808-46db-aedd-df589cafb3f0.jsonl (113 unique message.ids, all claude-opus-5-5, no subagents): input 242 + cache-creation 267,264 (all 1-hour) + cache-read 24,156,242 + output 87,500, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement. The commit, PR and CI wait come after. Re-summed at ship (2026-11-30) over the whole transcript (128 unique message.ids, all claude-opus-5-5, no subagents): input 274 + cache-creation 278,321 (all 1-hour) + cache-read 28,902,680 + output 96,643, same pricing; duration first-to-last timestamp."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 5361182
      estimated_usd: 4.51
      duration_minutes: 4
      recorded_at: 2026-11-30
      notes: "Ship in a side session started by the PROJ-006 orchestrator: re-summing the three earlier transcripts, the DEC-087 item 4 amendment with the verify's V-1, the perf files, a new process-debt signal and the estimate data point, the reflection, the STAGE-041 backlog and the brief, archive, brag. A FLOOR, measured from transcript a75410c6-27b9-4bdb-87b4-469bd919ddc9.jsonl (35 unique message.ids, all claude-opus-5-5, no subagents) before the commit, the PR and the CI watch: input 71 + cache-creation 139,662 (all 1-hour) + cache-read 5,201,055 + output 20,394, same pricing."
  totals:
    tokens_total: 92928159
    estimated_usd: 63.99
    session_count: 4
shipped_at: 2026-11-30
---

# SPEC-110: Speed up the sensor-geometry CA step, output-identical

## Context

STAGE-041 (PROJ-006) makes the colour, warp and mixer paths cheaper without changing a
single output. This is the fourth line of its backlog: SPEC-099's FU-8, the lateral-CA step
(`DEC-087`) inside the sensor-geometry planes onyx's viewport reads
(`srgb_linear_plane_into`, `srgb_linear_plane_f32_into`, `mono_mix_plane_into` and their
`_rows_` forms).

On the warped Leica bodies those planes cost about 2.4 times the unwarped M11's at the same
pixel count (`reports/perf/stage-041-baseline.toml`, M4 Pro, best of 5, single-threaded):

- Q3 `srgb_plane_u16` 2,352 ms, `srgb_plane_f32` 2,252 ms, `mix_plane` 2,403 ms;
- SL3 2,416, 2,311 and 2,468 ms; Q2 (47 MP) 1,871, 1,783 and 1,905 ms;
- M11 955, 922 and 995 ms.

SPEC-099's verify split the Q3 `u16` entry as the ring alone 1.20 s, then σ, the ratio and
the source with a nearest read 1.66 s, then the bilinear 2.27 s, and closed FU-8 as "mostly
inherent, perhaps 0.3 to 0.5 s recoverable". This design measured it again and found more.

### Where the time goes now (design probe, 2026-11-30)

Same machine as the baseline (Mac16,8, M4 Pro), release, `perf-bench` at `origin/main`
`b236929` (best of 5 unless stated). A scratch copy of `main` with two temporary switches
split the Q3 `srgb_plane_u16` entry (2,330 ms today):

- **The traversal, matrix and store with no CA step** (`resolve_chromatic_shift` forced to
  `None`; digest = SPEC-098's pin `0x5525_7363_2a3f_a8df`): **953 ms** (`mix_plane` 981 ms).
  That is the M11's figure; the Q3's gain maps and bad-pixel fix cost nothing visible.
- **Plus the delay ring, every row passed through unresampled:** **1,104 ms** (+151 ms;
  `mix_plane` 1,061 ms).
- **Plus the resample** (σ, the ratio, the source and two bilinear reads per pixel): 2,330
  ms, **+1,226 ms**. This is the target.

A `sample` profile (1 ms, 8 s, 7,236 samples in the entry) of `main` puts 61 % of the entry
in `CaDelay::finish` and its callees, and 72 % of that in `ChromaticShift::value`, which is
**not inlined**: it is one out-of-line function called twice per pixel, red then blue
(`src/color.rs:2604`, `src/warp.rs:793`). The rest is the demosaic (`green_from_neighbours`,
`diagonal_from_neighbours`, `cache_rgb_interior`, about 39 %). The disassembly of the
finished-row loop shows why the resample costs about 20 ns a pixel rather than the 10 ns its
arithmetic costs in a standalone loop:

- every ring read goes through `CaDelay::read` → `slot` → `checked_rem` (`src/color.rs:2521`,
  `:2574`): eight integer divisions a pixel for the taps, one for the pixel's own triple and
  three in `push` (`:2535`);
- σ, `u`, `j` and `u − j` are recomputed for blue, and `dx = (fx − cx)/m` (an `fdiv`) and
  `dy` are recomputed at every pixel, though `dy` is fixed for the row and `dx` for the
  column;
- the call boundary keeps the geometry in memory, reloaded per call.

### Which changes keep every byte

The rule (`DEC-087` item 3) is a fixed sequence of IEEE-754 double operations, each
correctly rounded. An implementation keeps every byte when it performs **the same operations
on the same operands in the same order**: computing a value once and reusing it, moving it
out of a loop, caching it in a table, or doing the integer indexing another way changes
nothing, because a correctly rounded operation on equal operands gives an equal result.
Anything that changes an operation, an operand or an order can move a rounding, and is out.

The probe built each candidate in the scratch copy and checked the three Q3 plane digests
(`0xc6f6_7381_a8b9_4593`, `0xaf64_a2b4_e74a_ef07`, `0x9732_9ab8_1317_c5ec`, SPEC-099's pins,
`tests/leica_colour.rs:349`) after every step; all held. Q3 `srgb_plane_u16`, best of 3 or 5:

| step (cumulative) | ms | |
|---|---|---|
| `main` | 2,330 | |
| per-row `dy`, `dy·dy`, `fy − cy`; σ, `u`, `j`, `u − j` shared by red and blue; the resample inlined into `finish`; ring rows by offset in the row's window | 2,273 | the bilinear itself still out of line |
| `bilinear_sample_with` inlined | 2,101 | |
| the bilinear split into a taps half and a blend half, both inlined; the modulo fallback moved to a cold function; red and blue unrolled | 2,020 (2,018 / 2,027 on two runs) | `srgb_plane_f32` 1,993, `mix_plane` 1,950 |
| a per-column table of `(fx − cx, dx·dx)` | **1,902** | `mix_plane` 1,888 |

Measured and dropped (no gain, or worse):

- an incremental cursor in `push` instead of its two divisions: 2,162 ms, within noise;
- resampling a row in 256-pixel chunks into a stack buffer before the store (to keep the
  store's writes from aliasing the resample's loads): `u16` 2,096 ms, `mix_plane` 2,671 ms;
- the cold modulo and unrolled planes with the per-plane body left as a closure that did not
  inline: 2,334 ms. **Inlining is most of the win, and it is fragile:** the same arithmetic
  ran at 2,020 or 2,334 ms depending on whether one closure was inlined. The design therefore
  names the shape (helper functions marked `#[inline(always)]`, no closures in the per-pixel
  path) and the build checks the hot loop has no call in it (Notes).

The brief's other candidates:

- **Skipping green:** green is already passed through (`DEC-087` item 3); only red and blue
  are resampled, and only a plane whose set differs (`src/warp.rs:800-806`). Nothing to skip.
- **Fusing the CA read with the matrix and store:** already fused. `finish` hands each
  corrected triple straight to the entry's `store` (`src/color.rs:1660-1664`); there is no
  intermediate plane.
- **A vectorised table interpolation:** the table read is a gather (`t[j]`, `t[j+1]` with
  `j` per pixel) and the taps are gathers from the ring; NEON has no gather and `f64` lanes
  are two wide. A two-pass row (coordinates into arrays, then gathers) measured 11.6 against
  12.9 ns a pixel in a standalone loop (`micro/m.rs` in the probe): about 10 %, for a row of
  scratch per pass that the developed mix's allocation-free scratch form cannot take. Not
  chosen; a later line if wanted.

Rejected because they change rounding (each would move the pins; FU-8 already found the
reciprocal does):

- multiplying by a precomputed `1/m` instead of dividing by `m`;
- any fused multiply-add (`mul_add`, or a compiler contraction; Rust does not contract by
  default and the build adds no flag that would);
- reassociating the blend (`v00 + (v10 − v00)·tx`), the ratio (`t0·(1 − f) + t1·f`) or
  the source (`cx·(1 − k) + k·x`);
- stepping the source incrementally along the row (`sx += Δ`);
- `f32` arithmetic anywhere, a different `T`, or a different table interpolation;
- explicit SIMD intrinsics (out of the stage's scope).

### Threading, a separate question

The sensor-geometry entries are single-threaded. Their `_rows_` forms already tile the plane
bit for bit (`DEC-087` item 4), so a threaded whole-plane form is output-identical by
construction: bands of rows over `std::thread::scope`, each through the rows body. The probe
measured it through the public API (eight `_rows_` strips on eight scoped threads, Q3):
Q3 `srgb_linear_plane_into` 2,396 ms whole against 318 ms in eight strips (0.13×), `mono_mix_plane_into` 2,413 against 340 ms (0.14×); M11 956 against 140 ms (0.15×). Every tiled digest equals the whole plane's. It is cheap to build. It is still out of this spec:

- it is three new public functions (`srgb_linear_plane_into_threaded`,
  `srgb_linear_plane_f32_into_threaded`, `mono_mix_plane_into_threaded`), a new API surface,
  and the stage excludes new caller APIs unless onyx asks;
- onyx's viewport already tiles through the `_rows_` forms and can thread them itself, with
  exactly these bytes;
- it speeds the unwarped bodies as much as the warped ones, so it is not the CA step's spec.

It becomes a candidate line in STAGE-041's backlog (below), to be written if onyx asks.

## Goal

The CA step computes the same operations in the same order with less repeated work: per-row
and per-column geometry, one σ for red and blue, an inlined bilinear over ring rows found
without division. Every output byte is unchanged, and on the Q2, Q3 and SL3 the
`srgb_plane_u16`, `srgb_plane_f32` and `mix_plane` rows take at most 0.88× their baseline
time.

## Inputs

- **Files to read:**
  - `decisions/DEC-087-*.md`: the rule (item 3) this spec keeps, and item 4, the delay ring,
    which it amends (below).
  - `decisions/DEC-091-*.md`: the measurement rule; the targets are against named rows of
    `reports/perf/stage-041-baseline.toml`.
  - `decisions/DEC-024-*.md`: the bilinear kernel (clamp to edge, round half up).
  - `decisions/DEC-088-*.md` item 3: the borrowed ring and the developed mix's
    allocation-free scratch, which the change must keep.
  - `decisions/DEC-093-*.md`: the warped colour band's `CaDelay` use and its stable-root
    lesson (ill-conditioned coefficients).
  - `guidance/signals.yaml` `closed-form-numeric-needs-extreme-magnitude-fixtures` (N = 2).
  - The probe: the notes folder
    `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`,
    files `spec-110-design-findings.md`, `spec-110-design-prototype-warp.diff.txt`,
    `spec-110-design-prototype-color.diff.txt`, `spec-110-design-sweep.rs.txt`,
    `spec-110-design-threads.rs.txt` and `spec-110-design-micro.rs.txt` (outside the repo; the prototype is not lint-clean).
- **Related code paths** (cited from `origin/main` at `b236929`):
  - `src/warp.rs:240` `bilinear_sample_with` (the one kernel the warp and the CA step share;
    its callers `:226` `bilinear_sample` and `:582` `warp_sample3`), `:647` `ratio`, `:661`
    `ChromaticShift` (fields: the `ActiveArea`, `cx`, `cy`, `m`, the two fixed-size
    tables, `halo`), `:690` `ChromaticShift::new`, `:778` `contains`, `:793` `value`.
  - `src/color.rs:2477` `CaDelay` (`slot` `:2521`, `triple` `:2529`, `push` `:2535`, `flush`
    `:2563`, `read` `:2574`, `finish` `:2585`), `:2492` `ca_ring_len`.
  - Its four users: `:1642` `srgb_linear_plane_shifted` (the whole-plane entries, ring
    allocated at `:1658`), `:1681` `srgb_linear_plane_rows_shifted` (the rows forms, `:1705`),
    `:1406` `mix_strips_shifted` (the developed mix, a ring borrowed from the caller's
    scratch, `:1438`), and `:2279` the warped colour band (`stream_ring_band`, SPEC-109).
  - `tests/support/ca_reference.rs`: the test-side reference of item 3, calling no crate
    code; `tests/plane_warp.rs` (tier A: `:336` AC3, `:381`, `:414` AC5 bands, `:886` the
    tall narrow halo); `tests/leica_colour.rs:291` `OPCODE_PINS` and `:486`
    `ac7_the_opcode_files_are_ca_corrected` (tier B); `tests/developed_mix.rs:482`-`:561` and
    `tests/develop_scratch_alloc.rs:748` `ac5_the_ca_mix_allocates_nothing_with_scratch`,
    `:779` `ac5_the_ca_mix_allocates_once_without`; `tests/colour_ring_alloc.rs:133`.
  - `src/lib.rs:204` `DEVELOP_VERSION = "8"`; `src/color.rs:1002` `MONO_MIX_VERSION = "1"`.

## Outputs

- **Files modified:**
  - `src/warp.rs`: `bilinear_sample_with` re-expressed as two crate-private helpers it calls
    (taps, blend; same operations), so the CA step can read its taps directly while the warp
    and the step still share one kernel; `ChromaticShift` gains a per-row geometry
    (`row`), a per-column geometry (a table it fills, or the same values computed per
    pixel), and a per-pixel resample of red and blue that shares σ; `value` stays as the
    per-pixel reference (test-only or `#[cfg(test)]`, see AC6).
  - `src/color.rs`: `CaDelay::finish` resamples through the new helpers and finds ring rows
    by offset within the finished row's window; `CaDelay::new` takes the column table as
    an optional borrow; the two sensor-geometry users allocate and lend it; the developed
    mix and the warped colour band lend none.
  - `decisions/DEC-087-*.md` item 4: the amendment line is written at ship (below).
  - `CHANGELOG.md`: one `[Unreleased]` line: the sensor-geometry planes are about 0.8× the
    time on the Leica Q2, Q3 and SL3; output unchanged.
  - Tests (Failing Tests).
- **Files created:** `reports/perf/spec-110.toml`, the build's full `just perf-bench` sweep
  at the defaults (scalars and digests only, `DEC-091` item 6).
- **No new public items, flags, options or dependencies. No `unsafe`. No output change.**

### The design (an amendment to `DEC-087` item 4)

`CaDelay::finish(row)` for a kept row `y` (plane coordinates) runs, with every value equal to
today's bit for bit:

1. **Per row**, once: `inside_y` (the row is in the `ActiveArea`), `fy = y − top` as `f64`,
   `fyc = fy − cy`, `dy = fyc / m`, `dyy = dy·dy`. Today these are computed per pixel as
   `(fy − cy)/m` and `dy·dy` inside σ (`src/warp.rs:809-811`).
2. **Per column**, `fxc = fx − cx` and `dxx = dx·dx` with `dx = fxc / m`, for each
   `ActiveArea` column `ax` (`fx = ax` as `f64`). From the lent table when there is one
   (`ax` in range), else computed in place by the same expressions. The table is filled
   once per call by `ChromaticShift` with exactly those expressions; it is
   `ActiveArea` width × two `f64` (152.6 KB on the Q3).
3. **Per pixel** inside the `ActiveArea`: `σ = dxx + dyy` (today `dx·dx + dy·dy`, the same
   two products added in the same order), `u = min(σ·T, T)`, `j = min(⌊u⌋, T − 1)` and
   `frac = u − j`, once. Then for red (if resampled) and blue (if resampled), in that order:
   `t0 = t[j]`, `t1 = t[j + 1]`, `k = t0 + (t1 − t0)·frac`, `sx = cx + k·fxc`,
   `sy = cy + k·fyc`, the taps of `DEC-024` at `(sx, sy)` clamped to the `ActiveArea`, four
   ring reads, and the blend rounded half up. Outside the `ActiveArea` the triple passes
   through, as today. Each of these is the expression `ratio` and `value` evaluate today
   (`src/warp.rs:647-655`, `:793-822`), with `fx − cx` and `fy − cy` reused rather than
   recomputed.
4. **Ring rows.** The rows a finished row reads are `y − H ..= y + H` (`DEC-087` item 4). With
   `lo = y − H` (saturating) and `lo_slot = lo mod R` computed once per row
   (`R = 2H + 2`), plane row `r` with `k = r − lo ≤ 2H` is ring row `lo_slot + k`, less `R`
   if that reaches `R`. Any other `r` takes `r mod R` in a `#[cold]` function, exactly what
   `slot` computes today. So the ring index of every read is today's; only the division is
   gone from the common path. (The halo bound puts every read in the window; the cold path
   keeps a hostile or mis-bounded read reading what it reads today, not a new value.)
5. **The kernel stays one.** `bilinear_sample_with` becomes `bilinear_taps` (the clamp, the
   floors, `x1`, `y1`, `tx`, `ty`, the casts) followed by four `at` reads and
   `bilinear_blend` (the three lerps, `+ 0.5`, the floor, the clamp, the cast), the same
   statements in the same order (`src/warp.rs:247-275`). The warp keeps calling
   `bilinear_sample_with`; the CA step calls the two halves with its ring reads between.
   Both halves and the per-pixel resample are `#[inline(always)]` crate-private functions
   (not closures: Notes).
6. **Who lends the column table.** `srgb_linear_plane_shifted` and
   `srgb_linear_plane_rows_shifted` allocate it next to their ring and lend it. The
   developed mix's strips (`mix_strips_shifted`) lend none: its scratch form allocates
   nothing and its plain form allocates once (`tests/develop_scratch_alloc.rs:748`, `:779`),
   and `scratch_len` must not change. The warped colour band lends none, so SPEC-109's
   allocation guard and ring sizes stand. Both still get items 1, 3, 4 and 5.

**What does not change.** The rule (item 3) and every output; the ring's `2H + 2` rows and
`ca_ring_len`; `H`; `push`, `flush`, `keep` and the order pixels arrive and leave; the
errors and their order; `scratch_len`; `DEVELOP_VERSION` `"8"` and `MONO_MIX_VERSION` `"1"`;
every path without a CA step (no table, no new code runs).

**Memory.** One extra allocation of 16 bytes × `ActiveArea` width on the two sensor-geometry
users: 152.6 KB on the Q3 and SL3, 134 KB on the Q2. No other change.

**Time, probed.** The prototype (the design's shape, but with the column table lent to every
caller) through the full `just perf-bench` at the defaults (548 s, exit 0 against the
baseline, every digest unchanged; `mediaanalysisd` idle, load about 4):

- Q2: `srgb_plane_u16` 1,525 ms (0.82×), `srgb_plane_f32` 1,491 ms (0.84×), `mix_plane`
  1,507 ms (0.79×).
- Q3: 1,896 ms (0.81×), 1,859 ms (0.83×), 1,879 ms (0.78×).
- SL3: 1,968 ms (0.81×), 1,913 ms (0.83×), 1,931 ms (0.78×).
- Peaks 1.00× on all nine.
- The warped `developed_mix` rows 0.83× and `colour_*` 0.93× to 0.97× (they share
  `CaDelay`; without the column table, as the design has it, a little less); every M11,
  Pixel and Q2 Monochrom row 0.98× to 1.04×.

**The corpus sweep, probed.** The throwaway binary (Inputs) over the 16 DNGs under the corpus
(17 lines each: the three planes, the three rows forms at three tilings, `colour_u16`,
`colour_f32`, `colour_u16` at T = 8, `developed_mix`, `developed_mix_scratch`): 272 lines on
`main` (240 s) and on the prototype (212 s), identical.

## Acceptance Criteria

Every threshold below is pre-registered against a named row of
`reports/perf/stage-041-baseline.toml` (`DEC-091` item 6), measured on the baseline's machine
with `just perf-bench` at the defaults. A number outside its bound is reported in the
handback with its cause, never fixed by widening the bound.

- [ ] **AC1, the rule's arithmetic, bit for bit (tier A, CI).** A crate unit test compares the
      new per-pixel path with today's `ChromaticShift::value` (kept as the reference) at the
      level of `f64` bits, not just output codes: for every pixel of each geometry in the
      AC1 sweep (Failing Tests), `k`, `sx`, `sy`, the taps, `tx`, `ty` and the unrounded blend
      are equal by `to_bits()`, and the returned `u16` is equal. Byte tests alone cannot see
      an ulp: one ulp of `sx` moves a `u16` code with probability about `10^-8` a sample, so
      a synthetic plane would almost never catch a reordering (signal
      `a-designed-mutant-must-be-able-to-fail-on-its-fixture`). This test can, at any size,
      because it needs no plane.
- [ ] **AC2, the extreme and ill-conditioned coefficients (tier A, CI).** The AC1 comparison
      also runs on the fixtures the signal `closed-form-numeric-needs-extreme-magnitude-fixtures`
      calls for (Failing Tests): a vanishing cubic beside the quadratic (`kr3 = 1e-16`), a red
      set one ulp from green's, a fold margin near zero, the largest `ActiveArea` (65,535 ×
      65,535, sampled rows), the smallest (2 × 1 and 1 × 2), optical centres on every corner
      and edge, σ exactly on a table node and exactly 1, and a capped halo. Every one equal by
      bits.
- [ ] **AC3, the entries against the reference (tier A, CI).** The existing tier-A tests of the
      rule pass unchanged (`tests/plane_warp.rs` AC2 to AC6 and the verify tests,
      `tests/developed_mix.rs` AC4, `tests/colour_warp.rs`, `tests/threaded.rs`). New
      fixtures in `tests/plane_warp.rs` run all six sensor-geometry entries and the rows forms
      against `tests/support/ca_reference.rs` with the AC2 coefficient sets that fit a
      48 × 40 plane, an `ActiveArea` offset from the plane origin, and the window edge (a
      source on row `y ± H`).
- [ ] **AC4, bit-identical on the held warped bodies (tier B, local).**
      `tests/leica_colour.rs` `ac7_the_opcode_files_are_ca_corrected` and
      `ac7_the_opcode_files_develop` pass with every pin unchanged (SPEC-099's plane pins,
      SPEC-100's and SPEC-109's developed pins).
- [ ] **AC5, the corpus sweep is unchanged (local).** A throwaway main-versus-branch binary
      over every DNG under the corpus: the three whole-plane entries, the three `_rows_`
      forms at strips of 37 rows, 1,024 rows and a seeded irregular tiling, `colour_u16`,
      `colour_f32`, `colour_u16` at T = 8, `developed_mix` and `developed_mix_scratch`. Every
      line identical (the design ran this binary against its prototype: Probe). And
      `just perf-bench` at the defaults exits 0 against the baseline (every digest).
- [ ] **AC6, the time ceilings.** In that sweep, each of these nine rows' best time is at most
      **0.88×** its baseline row: Q2, Q3 and SL3 × `srgb_plane_u16`, `srgb_plane_f32`,
      `mix_plane`. That is: Q2 1,646 / 1,569 / 1,676 ms; Q3 2,070 / 1,982 / 2,115 ms; SL3
      2,126 / 2,034 / 2,172 ms. The probe measured 0.78× to 0.84× (Time, probed); 0.88× leaves
      about the run-to-run noise above the worst row (Q2 `srgb_plane_f32`, 0.84×).
- [ ] **AC7, peak memory.** Each of those nine rows' peak RSS is at most **1.02×** its baseline
      row (the column table is 0.15 MB).
- [ ] **AC8, nothing else regresses.** Every other row of the sweep is within **1.10×** time
      and **1.02×** peak of its baseline: the unwarped bodies (M11, Pixel, Q2 Monochrom) run
      no new code; the warped `colour_*`, `*_threaded`, `developed_mix` and
      `developed_mix_scratch` rows share `CaDelay` and may get faster (reported, not
      targeted).
- [ ] **AC9, errors, versions, allocation.** The errors and their order are unchanged (the
      existing refusal tests); `DEVELOP_VERSION` is `"8"` and `MONO_MIX_VERSION` `"1"`;
      `scratch_len` is unchanged on every fixture; the developed mix's allocation tests
      (`develop_scratch_alloc.rs:748`, `:779`) and SPEC-109's
      `colour_ring_alloc.rs:133` pass unchanged.
- [ ] **AC10, the gates.** `just test` (with the corpus), `just lint-ci`, `just fmt-check`,
      `just doc-check`, `just lint-no-allow`, `just wasm-check`, `just validate`,
      `just cost-audit`, and the `warp_opcode` fuzz target for at least 10 minutes with no
      crash.

## Failing Tests

Written during design; the build makes them pass. AC1's and AC2's tests fail to compile on
`main` (the helpers do not exist); AC3's new fixtures pass on `main` (they pin today's bytes
through the reference) and must keep passing.

- **`src/warp.rs`, `#[cfg(test)] mod tests`** (AC1, AC2):
  - `"ca_fast_path_equals_value_bit_for_bit"`: for each geometry in the sweep below, every
    pixel (or, on the 65,535-wide `ActiveArea`, rows 0, 1, `cy` rounded down and up, the last
    two, and 64 seeded rows, every column), `resample` with and without a column table and
    `value` give equal `k`, `sx`, `sy` (`to_bits`), equal taps and weights, equal unrounded
    blend and equal `u16`, for red and blue. The test exposes the intermediates through a
    crate-private `#[cfg(test)]` trace of the resample (or recomputes them with today's
    statements copied verbatim from `value` at `b236929`, kept in the test as the reference).
  - Geometries (`ActiveArea` w × h, origin, centre, sets): the Q2's, Q3's and SL3's real sets
    and sizes (`tests/leica_colour.rs:291` holds the sets; rows sampled as above);
    `tests/plane_warp.rs`'s `RED`/`GREEN`/`BLUE` on 48 × 40;
  - `"ca_fast_path_extreme_coefficients"` (AC2), each against `value` by bits:
    - **vanishing cubic:** green `[1, -0.05, -0.05, 1e-16]`, red `[1.002, -0.05, -0.05, 0]`
      (the SPEC-109 V-1 shape, `kr3` tiny beside `kr2`);
    - **one ulp:** red = green with `kr0` one ulp up (`f64::from_bits(1.0f64.to_bits() + 1)`),
      so `k − 1` is at the ulp scale and `sx` straddles integers by rounding alone;
    - **near fold:** a green set whose `fold_slope_min` is about `1e-12` (still admitted);
    - **large:** a 65,535 × 65,535 `ActiveArea` (the largest a `u32` `ActiveArea` in this
      crate admits without overflow; `m` about 46,340), centre 0.5 and 0 and 1, red 1 %
      outward; and red `[1 + 1e-9, 0, 0, 0]` on it (sub-pixel shifts at huge radius);
    - **small:** 2 × 1, 1 × 2 and 2 × 2 (`m` 1 or less);
    - **centres:** `(0, 0)`, `(1, 1)`, `(0, 1)`, `(1, 0)`, `(0.5, 0)`, `(0, 0.5)`;
    - **nodes:** a pixel where `σ·T` is an exact integer (`frac = 0`), found by a search the
      build records (for example over small square `ActiveArea`s with centre 0.5), and the
      corner pixel where `σ = 1` (`j = T − 1`, `frac = 1`);
    - **capped halo:** red 40 % outward on 48 × 8, so `H = ah` and every read is in the
      window trivially.
  - `"ca_ring_row_by_window_equals_the_modulo"`: for `H` in 0, 1, 3, 7 and a capped `H`, every
    finished row `y` of a 20-row plane and every `r` in `y − H − 2 ..= y + H + 2`, the
    window's ring row equals `r mod (2H + 2)` (the cold path included).
  - `"bilinear_split_equals_the_kernel"`: `bilinear_taps` + `bilinear_blend` equal today's
    `bilinear_sample_with` body (copied verbatim at `b236929` into the test) by bits on a
    seeded million `(x, y)` over a 7 × 5 plane, including `NaN`, `±∞`, `-0.0`, exact
    integers, `x.5` and the far edges, and on `u16::MAX` samples.
- **`tests/plane_warp.rs`** (AC3, new fixtures through public entries and
  `ca_reference`, all six entries and the rows forms at strips 1, 3 and 7): the vanishing
  cubic, the one-ulp red, a red/blue pair with an `ActiveArea` offset by `(3, 2)` from the
  origin, and the window-edge case (centre on the top row, red 1 % outward, so sources sit on
  row `y + H`; SPEC-109's `edge-centre-ca` shape).
- **`tests/leica_colour.rs`** (AC4, tier B): unchanged.

**Rule-clause map (the `DEC-087` item 4 amendment).**

| clause | test | path that must reach it |
|---|---|---|
| per-row `dy`, `dyy`, `fyc` | `ca_fast_path_equals_value_bit_for_bit` | every row of the 48 × 40 and sampled large geometries; a mutant computing `dy` from `y + 1` fails on the first row |
| per-column table, and its fallback | same, run with and without the table; `ca_fast_path_extreme_coefficients` | the table built by `ChromaticShift`; the developed mix's path with none (AC3's `developed_mix` fixtures and AC5) |
| σ shared, red then blue | same | a geometry where red and blue both differ (every one above), and one where only blue does (red = green) |
| ring row by window, cold modulo | `ca_ring_row_by_window_equals_the_modulo` | every `r` inside and outside the window |
| the kernel's split | `bilinear_split_equals_the_kernel` | non-finite and edge inputs |
| who lends the table | AC9's allocation tests; AC5's `developed_mix_scratch` line | the scratch form allocates nothing |

**Distinguishing fixtures for the pre-registered mutants.** The build shows each red with a
temporary patch (in a scratch copy, or reverted in the same command) and names the failing
test. Each changes one ulp or less, so each is caught by AC1's bit comparison, not by bytes:

1. `dx = fxc * (1.0 / m)` (the reciprocal): `ca_fast_path_equals_value_bit_for_bit` on the
   Q3 geometry (the reciprocal rounds differently at most columns).
2. `k = t0.mul_add(1.0 - frac, t1 * frac)`, or `(t1 - t0).mul_add(frac, t0)` (fused): same.
3. `sx = k.mul_add(fxc, cx)`: same.
4. blend as `v00 + (v10 - v00) * tx`: `bilinear_split_equals_the_kernel`.
5. σ as `dyy + dxx` with `dxx` from the *next* column (`ax + 1`): AC1, any geometry.
6. the table built with `fx = ax + left` (plane, not `ActiveArea`, coordinates): AC1 on the
   offset geometry and AC3's offset fixture (bytes differ there too).
7. the window test `k < 2H` instead of `k <= 2H`, with the cold path removed (reads row
   `y + H` from the wrong ring row): `ca_ring_row_by_window_equals_the_modulo`, and AC3's
   window-edge fixture.
8. blue reusing red's `k` (sharing one step too far): AC1 on every geometry where red and blue
   differ.

**Moved assertions and text.** None of the existing assertions change (no behaviour
changes). Doc text that moves: `CaDelay::finish`'s and `ChromaticShift::value`'s doc
comments (they describe the per-pixel computation), `bilinear_sample_with`'s doc (it now
names its two halves), and `CaDelay::new`'s (the column-table borrow). `DEC-087` item 4 gets
its amendment line at ship.

**Claims about existing code** are cited from `origin/main` `b236929` above (Inputs).

## Non-Goals

- Any output change, `DEVELOP_VERSION` or `MONO_MIX_VERSION` bump, or new `Error`.
- A threaded form of the sensor-geometry planes (a candidate line; Context).
- The green ring for these entries (SPEC-109's FU-1, its own candidate line).
- A two-pass or vectorised row (about 10 % more in the standalone loop; it needs per-row
  scratch the developed mix's scratch form cannot take).
- Changing the ring's `2H + 2` rows (FU-9 of SPEC-099; harmless, and `ca_ring_len` feeds
  `scratch_len`).
- The column table in the developed mix or the warped colour band.
- `unsafe`, SIMD intrinsics, new dependencies.

## Notes for the Implementer

- **Inlining is the win.** The probe's `u16` time was 2,020 ms with the per-plane resample
  as an `#[inline(always)]` method, and 2,334 ms with the same code as a closure the compiler
  left out of line. Write the per-pixel path as `#[inline(always)]` functions or methods
  taking plain arguments, not closures, and check the result: `objdump -d` the
  `CaDelay::finish` instance for `srgb_linear_plane_shifted` with `store_u16` (the symbol
  contains `CaDelay6finish` and `25srgb_linear_plane_shifted`) and confirm the per-pixel loop
  has no `bl` and no `udiv`. The probe's final form has neither in the loop.
- **Copy the statements, do not rewrite them.** Each expression must be today's, operand for
  operand: `dx = (fx − cx) / m` stays a division of the difference by `m`; `σ = dx·dx +
  dy·dy` keeps the column term on the left. Computing `fx − cx` once and using it for both
  `dx` and `sx` is the same value; that is the only kind of change allowed.
- **No new compiler flags.** `-C target-cpu=native` or a fast-math flag would change what is
  measured and could contract to FMA; the harness builds with the crate's defaults.
- `ChromaticShift::value` and `ratio` may become test-only; keep `value`'s body verbatim as
  the AC1 reference rather than rewriting it.
- The developed mix computes the column values per pixel, so it gains less; that is expected
  (AC8 reports it).
- Run long jobs in the background (the full sweep is about 12 minutes; the main-versus-branch
  corpus sweep about 4 minutes a side).

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Pre-register a time ceiling only with a margin wider than this laptop's run-to-run
   spread, and judge it on repeated runs, not one sweep. The build's 0.87× to 0.88×
   `mix_plane` rows passed a 0.88× ceiling once; the verify re-ran them seven to twelve
   times and found SL3 over its ceiling in 5 of 12 runs, so the pass was luck. In the
   design, carry every shape of the prototype into the spec's text, not only the
   operations: the prototype indexed the ring with plain arithmetic, the build used a
   saturating chain per tap (the house style for untrusted sizes), and that alone cost the
   mixed plane about a tenth of its time.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-087` item 4 takes its amendment line at this ship: per-row `dy` terms, the
   per-column table on the two sensor-geometry users, σ shared by red and blue, ring rows
   by window offset with the modulo on a cold path, the bilinear split shared with the
   warp, and the verify's V-1 tap index (a once-per-row `handles_fit` check, then a `u64`
   index without saturation, else the saturating reader; both read the same sample), with
   the operations and their order unchanged. No template change. A new process-debt
   signal, `single-perf-sweep-cannot-judge-a-thin-time-ceiling` (N=1): a ceiling with a
   margin under about 2 % cannot be judged from one `perf-bench` sweep on this laptop,
   where about one child in five ran 25 to 35 % slow and did not reproduce. Signal
   `token-estimate-undershoots-corpus-probing-specs` takes this spec as an undershoot of
   about 1.5 times, not the several-fold kind.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. Two candidate lines are on STAGE-041's backlog: the threaded
   sensor-geometry entries (the design's probe, 0.13× to 0.15× at T = 8 through the
   `_rows_` forms, a new public API, only if onyx asks) and the harness flagging or
   re-running slow-mode children (the verify's follow-up).

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — Before, onyx's sensor-geometry planes on the warped Leica bodies took about 2.35 to
   2.40 s on the Q3 single-threaded (`srgb_plane_u16` 2,352 ms, `mix_plane` 2,403 ms in the
   baseline); now they take about 1.85 s (1,853 and 1,831 ms, 0.79× and 0.76×; the nine Q2,
   Q3 and SL3 rows at 0.76× to 0.80×), peaks unchanged and every output byte unchanged.
