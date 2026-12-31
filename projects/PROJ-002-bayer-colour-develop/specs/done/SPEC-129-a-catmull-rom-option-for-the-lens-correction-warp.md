---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-129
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
  id: PROJ-002
  stage: STAGE-046
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-106, DEC-024, DEC-058, DEC-059, DEC-084, DEC-087, DEC-095, DEC-101, DEC-102]
  constraints: [no-panics-on-untrusted-input, provenance-recorded-per-algorithm, oracle-must-be-shown-red, test-before-implementation, one-spec-per-pr, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-018, SPEC-064, SPEC-093, SPEC-112, SPEC-120, SPEC-121]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-046's <capability>". Optional; null is acceptable.
value_link: "STAGE-046: the opt-in Catmull-Rom lens correction itself, on the mono develop and the developed mix, with the default output unchanged"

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
  tokens_estimate: 28000000         # [M]; SPEC-064, the last warp option, took 32.2M
  sessions:
    - cycle: design
      agent: claude-opus-5-6
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      recorded_at: 2026-12-30
      notes: "Main-loop design in the session that also wrote the 2026-12-30 engine review; the spend is not split here. The design ran the mutant, pin and cost probes."
    - cycle: build
      handoff: HANDOFF-267
      agent: claude-opus-5-6
      interface: other
      basis: transcript
      tokens_total: 8295092
      estimated_usd: 6.57
      duration_minutes: 36
      recorded_at: 2026-12-30
      notes: "Re-summed after the session ended, 2026-12-31, by the orchestrating session over the whole build transcript e8988de2-23ce-4bd5-b5da-8a3981b9fc5c.jsonl (deduped by message.id, largest output each, all claude-opus-5-6, no subagents). The handback's 7,543,140 tokens and 6.31 USD was a live floor; duration_minutes is the handback's figure. The build is PR 533, squash-merged as 8327ded. The handback's original note follows. Floor: transcript summed while the session was live. Priced at list rates; cache reads at 0.20 per million, 1-hour cache writes at 8."
    - cycle: verify
      handoff: HANDOFF-269
      agent: claude-opus-5-6
      interface: other
      basis: transcript
      tokens_total: 6877819
      estimated_usd: 4.20
      duration_minutes: 29
      recorded_at: 2026-12-30
      notes: "Re-summed after the session ended, 2026-12-31, by the orchestrating session over the whole verify transcript 7abbf6ba-c199-41ad-abf1-5177239691b5.jsonl (deduped by message.id, largest output each, all claude-opus-5-6, no subagents). The handback's 5,407,359 tokens and 3.80 USD was a live floor; duration_minutes is the handback's figure. Approved in one round; the verify is PR 537, squash-merged as c1b00df. The handback's original note follows. A floor, taken before the handback commit. 25 messages, no subagents: input 52, cache writes 236,893 (236,893 of them 1-hour), cache reads 5,126,479, output 43,935. List rates per million, read from the pricing page: 4 in, 8 for 1-hour and 5 for 5-minute cache writes, 0.20 cache reads, 20 out. Verdict approved at 8327ded with FU-1 to FU-3."
    - cycle: ship
      agent: claude-opus-5-6
      interface: claude-code
      basis: transcript
      tokens_total: 1537405
      estimated_usd: 1.02
      recorded_at: 2026-12-31
      notes: "A FLOOR, measured live over the orchestrating session's own transcript e4a7fd28-490d-4bfb-a043-2e00ec990f8a.jsonl from the maintainer's go-ahead to ship, before the archive, commit, PR and brag entry: 7 unique message.ids, largest output each, no subagents. Input 14, cache writes 59,482 (all 1-hour), cache reads 1,465,522, output 12,387, at 4, 8, 0.20 and 20 USD per million. The same session's earlier spend on this spec, the PR 538 fixes included, is in STAGE-046's orchestration_cost."
  totals:
    tokens_total: 16710316
    estimated_usd: 11.79
    session_count: 4
shipped_at: 2026-12-31
---

# SPEC-129: A Catmull-Rom option for the lens-correction warp

## Context

`STAGE-046` (`PROJ-002`) gives the caller a choice of lens-correction resampler. This is its only spec.

The warp resamples the image bilinearly (`DEC-024`). That is soft: on 18 Q2 Monochrom frames it kept 0.50 to 0.51
of the finest contrast in flat areas, where Catmull-Rom kept 0.68 to 0.69 with no visible halos. The review
that measured this is `docs/reviews/2026-12-30-ir-review-01/`. The maintainer asked for the sharper version as an
option under the user's control.

`DEC-106` (proposed with this design) holds the rule. This spec is how to build and check it.

## Goal

Add `DevelopOptions::warp_kernel` with `Bilinear` (the default, today's output bit for bit) and
`CatmullRom`. Honour it in the mono develop and the developed mix, at every option and thread count.

## Design

### 1. Public API

```rust
// src/warp.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum WarpKernel {
    #[default]
    Bilinear,
    CatmullRom,
}

pub fn apply_warp_with_into(
    warp: &WarpRect,
    kernel: WarpKernel,
    width: u32,
    height: u32,
    src: &[u16],
    dst: &mut [u16],
) -> Result<(), Error>;

// src/develop.rs, a new field on DevelopOptions; Default sets WarpKernel::Bilinear
pub warp_kernel: WarpKernel,
```

`apply_warp_into` keeps its signature and becomes `apply_warp_with_into` with `Bilinear`. There is no new
`Error` variant: every kernel value is valid, so nothing can be refused.

### 2. The arithmetic

`DEC-106` item 3, exactly, including the order of the sums. `f64`, no `mul_add`.

An interior fast path is allowed: when all sixteen taps are inside the plane, read four 4-sample slices with `.get()`.
It must run the same operations on the same operands. The border path clamps each tap.

### 3. Where the kernel travels

- `Plan` (`src/develop.rs:2307`) carries the kernel from the options.
- `warp_framed_planned` (`src/develop.rs:2897`) takes it, and chooses the sampler **outside** the pixel loop: one
  `framed_bands` call per kernel, so bilinear's loop is not slowed by a branch. Its three callers are the
  mono develop without the bad-pixel fix (`:2681`), the mono develop with it (`:2704`) and the developed mix (`:2833`).
- `RadialMap::sample` (`src/warp.rs`) stays as it is. The cubic sampler goes beside it and uses the same
  `RadialMap::source`, extent and `stride`.
- The taps are clamped into the `ActiveArea`, never into the wider plane that `stride` walks (`:2704`'s path). Reading
  past it would pull masked pixels into the image.

### 4. What does not change

- The scratch size, the allocations, the check order and every error.
- `sample3` (the colour develop), `ChromaticShift::resample_plane` (the per-plane step) and the `FullActiveArea` bounds rule.
- `DEVELOP_VERSION` (`"9"`) and `MONO_MIX_VERSION`.

### 5. Fuzz

Bit 7 of the `develop` target's option byte is unused (`fuzz/fuzz_targets/develop.rs:45`). It selects `CatmullRom`.
The target's existing threaded and scratch comparisons then cover the new kernel. Update the header's bit
table. In `examples/fuzz-seeds.rs`, add two seeds: the warped seed ending in option bytes `0x80` and `0x81`.

### 6. Benchmark

Two entries: `develop_catmull` and `develop_catmull_threaded`. Both run on any sensor. Add the pair to
`PARTNERS`, so their digests must agree.

### 7. Docs

- Rustdoc on the enum, the field and the function: what each kernel does, that `CatmullRom` can overshoot at
  hard edges and keeps more noise, when the option has no effect, and that the colour develop ignores it.
- `src/warp.rs` module docs: the "Kernel" section names both, and the `FullActiveArea` paragraph (`:64`) says that
  the source position is never clamped, though the cubic's outer taps can be.
- `src/develop.rs` module docs, the README's options example, `CHANGELOG.md` under Unreleased.
- `docs/provenance-ledger.md`: one row, class 1. The weights are the cubic Hermite interpolant whose tangents are the
  central differences `(p[i+1] − p[i−1]) / 2`. Keys, "Cubic convolution interpolation for digital image processing",
  IEEE TASSP 29(6), 1981, is the usual reference, at a = −0.5. **It was not opened at design:** confirm the
  citation before adding it, or leave it out. No implementation was read, and none may be.

## Design Probe

Run on 2026-12-30 on an arm64 Mac, with `docs/reviews/2026-12-30-ir-review-01/probe/src/bin/kerneldesign.rs`. Results:
`probe/results/kerneldesign.txt` in the same folder. The prototype is outside the library. Its bilinear half equals `apply_warp_into`
on all seven fixtures, so its geometry is the library's.

**Fixtures.** All centred (`cx = cy = 0.5`), no tangential terms.

| Name | Plane | `kr` |
|---|---|---|
| F1 | 61x47, `(7919x + 104729y + 31xy) mod 65536` | `[0.999251106, -0.06137651287726358, -0.09391554139336016, 0.05588200921529175]` |
| F2 | F1's plane | `[1.05, 0, 0, 0]` (samples outside the image) |
| F3 | 17x9, column 8 is 60000, the rest 6000 | `[0.25, 0, 0, 0]` |
| F4 | 17x9, column 8 is 65535, the rest 0 | `[0.25, 0, 0, 0]` |
| F5 | 256x9, 20000 for x < 128, else 40000 | `[0.01, 0, 0, 0]` |
| F6 | 256x256, 40000 where x ≥ 128 and y ≥ 128, else 20000 | `[0.01, 0, 0, 0]` |

**Expected output**, FNV-1a-64 over the little-endian samples:

| Fixture | `Bilinear` (library today) | `CatmullRom` (prototype) |
|---|---|---|
| F1 | `0xe02bf862f5335bfc` | `0x194465933278a19c` |
| F2 | `0x53a51663625a43cf` | `0x2165a19e57c53af1` |

Every row of F3 under `CatmullRom`:
`6000 4734 2625 2203 6000 18234 36375 52828 60000 52828 36375 18234 6000 2203 2625 4734 6000`. These follow by hand
from the weights at 1/4, 1/2 and 3/4. For example, 36375 is `6000 + 54000 · 9/16`, and 2625 is `6000 − 54000 / 16`.

Every row of F4: `0 0 0 0 0 14848 36863 56831 65535 56831 36863 14848 0 0 0 0 0`.

**Measured properties.** Overshoot is 1481 of 20000 on F5 (7.4%) and 3073 on F6 (15.4%). White noise kept is 0.819,
against 0.673 for bilinear.

**Cost**, one 8368x5584 Q2 Monochrom plane, median of 5, two runs, on a machine that was not idle:

| Threads | Develop today | Warp pass, bilinear | Warp pass, `CatmullRom` | Predicted develop |
|---|---|---|---|---|
| 1 | 323 to 329 ms | 287 ms | 516 to 526 ms | 552 to 568 ms (1.71x to 1.73x) |
| 8 | 64 to 69 ms | 43 to 49 ms | 78 to 81 ms | 98 to 101 ms (1.45x to 1.55x) |

The review's plan had guessed a limit of 1.5x. The probe shows that is not realistic, so AC9 sets 2.0x here, before any build.

## Inputs

- **Read:** `DEC-106`; `src/warp.rs`; `src/develop.rs` from `Plan` (`:2307`) to `framed_bands`; `tests/develop_threaded.rs`,
  `tests/mono_fused_warp.rs` and `tests/developed_mix.rs` for fixtures to reuse.
- **External APIs:** none.

## Outputs

- **Created:** `tests/warp_kernel.rs`.
- **Modified:** `src/warp.rs`, `src/develop.rs`, `fuzz/fuzz_targets/develop.rs`, `examples/fuzz-seeds.rs`,
  `examples/perf-bench.rs`, `tests/support/perf_bench.rs`, the tests under "Moved assertions", and the docs in §7.
- **New option and default:** `warp_kernel`, `Bilinear` or `CatmullRom`, default `Bilinear`.

## Acceptance Criteria

The thresholds are set here. A measured value outside one is reported, never fixed by widening the bound.

- [ ] **AC1, the default is untouched.** `DevelopOptions::default().warp_kernel == WarpKernel::Bilinear`. Every existing
  output pin and determinism hash passes unedited. F1 and F2 give the `Bilinear` digests above through both
  `apply_warp_into` and `apply_warp_with_into`. `DEVELOP_VERSION == "9"`.
- [ ] **AC2, exact values.** `CatmullRom` gives F3's and F4's rows and F1's and F2's digests exactly, on arm64 and on the
  x86_64 CI leg.
- [ ] **AC3, an independent reference.** A second implementation in the test, written from `DEC-106` with every tap
  clamped and no fast path, equals `apply_warp_with_into` on every sample of F1 and F2 and of every small plane from
  1x1 to 6x6. It is shown red on each mutant below that says so.
- [ ] **AC4, flat stays flat, and whole pixels stay exact.** A constant plane is unchanged for every value from 0 to 65535. The
  sampler returns the source sample at every integer position of F1's plane.
- [ ] **AC5, overshoot.** On F5 the largest output is above 40000 by 1400 to 1500. On F6 it is above by at most 3100. Bilinear gives 0 on both.
- [ ] **AC6, noise.** On a 1024x1024 plane of uniform white noise with `kr = [0.999251106, -0.107, 0, 0]`, away from the outer 32 pixels,
  the standard deviation kept is 0.82 ± 0.02 for `CatmullRom` and 0.67 ± 0.02 for `Bilinear`.
- [ ] **AC7, it reaches every path.** With `CatmullRom`, the mono develop equals normalise, then `apply_warp_with_into`, then crop
  and orient. This holds with and without the bad-pixel fix, for both framings, for orientations 1 to 8, and at `warp_alpha` 0.5 and 1.
  The developed mix equals the mono develop of the mixed plane under the same kernel (`DEC-106` item 6). In each case the output differs from `Bilinear`'s.
- [ ] **AC8, threads, scratch and no effect.** At 1, 2, 3 and 8 threads the output is identical, through both the allocating and scratch
  entries. The scratch length and allocation count equal `Bilinear`'s. With no warp, an identity warp, or `warp_alpha = 0`, the two kernels give
  identical output.
- [ ] **AC9, cost.** On one held Q2 Monochrom frame, the median develop with `CatmullRom` is at most **2.0 times** the default's, at 1 thread and at 8, in the
  same benchmark run. The default itself, alternated with a `main` build through `perf-bench --against`, is at most 1.05 times `main`'s. If either fails, stop and report the figures.
- [ ] **AC10, gates.** The semver check reports additions only, `[dependencies]` stays empty, and the fuzz target runs clean for 60 seconds from the seeds.

## Failing Tests

Written first, against a stub in which `CatmullRom` runs bilinear, and seen red.

- **`tests/warp_kernel.rs`**
  - `"default_kernel_is_bilinear_and_unchanged"`: AC1. It is green against the stub; it guards the change.
  - `"catmull_rom_matches_the_design_pins"`: AC2.
  - `"catmull_rom_equals_the_reference"`: AC3, with the count of samples compared asserted.
  - `"the_reference_is_red_on_each_mutant"`: M1 to M7, M9 and M10 are built in the test. Each must differ on its fixture; the unmutated reference is the
    negative control.
  - `"constant_planes_are_unchanged"`: AC4, first half. Use one 4x4 plane per value, with `kr = [0.7, 0, 0, 0]`.
  - `"overshoot_is_inside_its_bounds"`: AC5.
  - `"noise_kept_is_inside_its_bounds"`: AC6, with an integer generator and a fixed seed.
  - `"mono_develop_honours_the_kernel"`: AC7, first half. The raw plane outside the `ActiveArea` is 65535, the crop reaches the `ActiveArea`'s edge, and one warp is `kr = [0.99, 0, 0, 0]`, which keeps the outer taps at the border (M8).
  - `"developed_mix_honours_the_kernel"`: AC7, second half, on a CFA fixture from `tests/developed_mix.rs`.
  - `"threads_and_scratch_agree"`: AC8, first two sentences.
  - `"kernel_has_no_effect_without_a_warp"`: AC8, last sentence.
- **`src/warp.rs` (unit tests)**
  - `"catmull_rom_weights_are_exact"`: at 0 `[0, 1, 0, 0]`; at 1/2 `[−1/16, 9/16, 9/16, −1/16]`; at 1/4 `[−9/128, 111/128, 29/128, −3/128]`. Exact `f64` equality.
  - `"catmull_rom_at_integers_is_the_source"`: AC4, second half.
- **`src/develop.rs` (unit test)**: `framed_warp_equals_the_warp_then_the_gather` also runs with `CatmullRom`.

**Rule-clause map** (`DEC-106`):

| Clause | Test | Where it changes the output |
|---|---|---|
| 1, default is bilinear | `default_kernel_is_bilinear_and_unchanged` | F1, F2 and every existing pin |
| 3, weights | `catmull_rom_weights_are_exact`, `catmull_rom_matches_the_design_pins` | F3's row |
| 3, taps clamped to the edge | `catmull_rom_equals_the_reference` | F2: 205 samples differ if outside taps read 0 |
| 3, round half up | `catmull_rom_matches_the_design_pins` | F1: 1,411 samples differ under truncation |
| 3, clamp to `[0, 65535]` | same | F4 and F1 |
| 3, columns first, no fused multiply-add | none; see below | not observable on F1 or F2 |
| 4, mono develop, both raw paths | `mono_develop_honours_the_kernel` | with and without the bad-pixel fix |
| 4, developed mix | `developed_mix_honours_the_kernel` | output differs from `Bilinear` |
| 4, no warp means no effect | `kernel_has_no_effect_without_a_warp` | equality of the two kernels |
| 5, per-plane step and colour stay bilinear | existing colour and developed-mix hashes, unedited | any change moves a hash |
| 6, parity per kernel | `developed_mix_honours_the_kernel` | equality with the mono develop of the mixed plane |

**Distinguishing fixtures.** The counts are from the probe, out of 2,867 samples.

| Mutant | Fixture | Samples that differ |
|---|---|---|
| M1 bilinear returned | F1 | 2,816 |
| M2 a = −0.75 | F1 | 2,835 |
| M3 outer weights swapped | F1 | 2,852 |
| M4 cubic across, bilinear down | F1 | 2,789 |
| M5 truncation, no half added | F1 | 1,411, each by 1 |
| M6 an outside tap reads 0 | F2 | 205 |
| M7 an outside tap is mirrored | F2 | 209 |
| M8 taps clamped to the raw plane, not the `ActiveArea` | `mono_develop_honours_the_kernel` with the bad-pixel fix, `kr = [0.99, 0, 0, 0]` | 136 of 1,200, on a 40x30 `ActiveArea` with a 65535 border |
| M9 result wrapped, not clamped | F1 | 30 |
| M10 negative weights dropped | F1 | 2,866 |
| M11 option ignored in the developed mix | `developed_mix_honours_the_kernel` | output equals `Bilinear` |

**Not observable.** Three changes moved no sample on F1 or F2: rows before columns, a fused multiply-add, and the weights in Horner form.
No test can claim to catch them there. `DEC-106` fixes the form, and verify checks it by reading the code. Dropping the final
clamp is also invisible in Rust, because a cast from `f64` to `u16` saturates; M9 therefore uses a wrapping cast.

**Moved assertions.** Pre-approved; nothing else may move.
- `tests/perf_bench.rs:252-274`: the entry list gains the two entries, the total becomes 15, and the mono list gains both. The count of 10 inapplicable entries stays.
- `tests/support/perf_bench.rs`: `ENTRIES` becomes 15, `ANY_SENSOR` 5 and `PARTNERS` 6.

**Claims about existing code**, read at `a43449e`:
- `DevelopOptions` is `#[non_exhaustive]` (`src/develop.rs:316`). The in-crate literals at `src/develop.rs:3604` and `:3972` and `src/color.rs:7027`, `:7122`, `:7170` and `:8375` all end in `..DevelopOptions::default()`, so none needs an edit. Only `Default` itself does (`:445`).
- `RadialMap::sample` has two production callers: `apply_warp_into` (`src/warp.rs:464`) and `warp_framed_planned` (`src/develop.rs:2922`).
- `bilinear_round` already rounds half up and clamps (`src/warp.rs`), so the cubic reuses it.
- `check_every_thread_count` in `tests/develop_threaded.rs:80` compares every entry across thread counts for any options.

## Non-Goals

- Lanczos3, a strength control, or a change of default.
- Options on the colour develop.
- Any change to the per-plane chromatic-aberration step.
- Work in Onyx. It adds the kernel to its shader before offering the option.
- A release.

## Notes for the Implementer

- **Clean room.** Do not read another RAW engine or image library for this kernel. `DEC-106` has everything needed.
- Clippy denies indexing and unchecked arithmetic in `src/`. Use `.get()`, and convert coordinates only after the clamp.
- AC9 is the main risk. Keep the kernel choice out of the pixel loop, and check that the default is not slower.
- `tests/warp_kernel.rs` holds its own copy of the reference. Do not import the library's sampler into it.
- If a digest differs on x86_64, that is a finding. Do not re-record it.
- Every fixture is synthetic. AC9's frame is a corpus frame and is only read.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Ask, for each clause marked "not observable", whether some other input makes it observable. The
   design found that the order of the sums moved no sample on F1 or F2 and wrote "none" in the clause map. Positions whose
   exact result is a rounding tie do show it, and a short search finds them (FU-3). The overshoot figures had the
   same gap: they were measured on two shapes and written as if they were the limit (FU-2).

2. **Does any template, constraint, or decision need updating?**
   — `DEC-106` is accepted at this ship. Its overshoot figures and its note on the order of the sums were
   corrected in PR 538; the rule itself is unchanged. The signal `parallel-tests-share-a-global-counter` gains a caveat: a
   per-thread allocation counter cannot see worker threads (FU-1). No template or constraint change.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. All three follow-ups are fixed. The option goes out in the next release, which is a spec of its own.

4. **Where was the worst defect caught?**
   — verify
   *(FU-1, an allocation test that could not see worker threads. No defect was found in the library code.)*

5. **What can a user do now that they couldn't before?**
   — Before, every lens-corrected develop was resampled bilinearly, which keeps about half of the finest contrast in flat
   areas. After, a caller can set `DevelopOptions::warp_kernel` to `CatmullRom` and keep about 0.68 of it, for 1.81
   times the develop time on one thread and 1.60 times on eight, with the default output byte-identical to 0.3.2.

## Follow-ups

| id | finding | disposition |
|---|---|---|
| `FU-1` | No committed test saw an allocation made on a worker thread by the Catmull-Rom path | `fixed` — PR 538, `tests/develop_threaded_alloc.rs:205`: every case also runs under `CatmullRom`. Both of the verify's regressions fail both tests on a scratch copy |
| `FU-2` | The docs gave the overshoot at an edge and a corner, and small details exceed both | `fixed` — PR 538, `src/warp.rs:154` and `DEC-106`: 12.5% on a two-pixel line, 26.6% on a two-by-two dot, at most 9/32 of the range read for any image. Checked by `tests/warp_kernel.rs:486` |
| `FU-3` | Nothing pinned the order of the sums, which `DEC-106` item 3 fixes | `fixed` — PR 538, `src/warp.rs:1712`: four rounding ties, two on each path. Seven wrong orders each fail it on a scratch copy |
