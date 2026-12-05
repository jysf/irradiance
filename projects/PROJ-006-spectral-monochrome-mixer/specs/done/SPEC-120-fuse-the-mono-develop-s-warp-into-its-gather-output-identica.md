---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-120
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
  decisions: [DEC-101, DEC-095, DEC-060, DEC-043, DEC-061, DEC-069, DEC-091]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation]
  related_specs: [SPEC-112, SPEC-065, SPEC-113, SPEC-114, SPEC-107]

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
value_link: "the warped mono develop, onyx's Monochrom export path, holds one ActiveArea-sized buffer less (about 95 MB on a Q2 Monochrom frame, 121 MB on a 60 MP Leica) and skips one full-frame pass, every output byte unchanged"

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
  tokens_estimate: 65000000       # design 20M + build 25M + verify 16M + ship 4M (S: one pass fused, one loop added, a scratch formula moved; the failing tests and mutants are written; rounds in build and verify, as SPEC-114's 50.9M)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 42006916
      estimated_usd: 27.27
      duration_minutes: 72
      recorded_at: 2026-12-04
      notes: "Design in a side session started by the PROJ-006 orchestrator. A probe of every corpus DNG's opcode lists and scratch_len found every held warped Leica in the P + A case, so fusing alone would free no memory there; the design added in-place normalisation at stride W. A prototype in a scratch worktree of main 426aa93 (main's suite: 1,164 passed and the six pre-approved moves), the failing tests written against main (eight red, the lib's unit tests not compiling, the pins guard green) and green on the prototype, three mutants shown red, SPEC-112's corpus sweep main against the prototype (1,984 lines a side, every digest and refusal identical, 96 SCRATCHLEN lines changed), and five alternating perf-bench rounds per body against main's binary. Then DEC-101, this design, HANDOFF-242 and the build prompt. No repo source edited. Recorded null at the design; MEASURED AT THE SHIP over the whole transcript c1bb56a5-c8e7-4ae1-ac52-b189c7d81d39.jsonl, as SPEC-112 and SPEC-114 recorded their designs (146 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 297 + cache-creation 360,429 (all 1-hour) + cache-read 41,530,201 + output 115,989 = 42,006,916, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp, the PR and its CI wait included. Counted here, so the STAGE-041 orchestration cost must not count this transcript again."
    - cycle: build
      handoff: HANDOFF-242
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 14560820
      estimated_usd: 10.35
      duration_minutes: 85
      recorded_at: 2026-12-04
      notes: "FLOOR measured live after the PR opened, before the CI wait, over transcript 8be6110c-1620-4859-b52e-f3867444a9e9.jsonl (75 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 150 + cache-creation 172,687 (all 1-hour) + cache-read 12,331,577 + output 49,590. estimated_usd is at list rate with no cache discount (5 and 25 USD per million), as the build brief asked; per component under docs/cost-tracking.md Pricing (cache reads 0.1x, 1-hour writes 2x) it is 9.13. The ship re-sums. RE-SUMMED AT THE SHIP over the whole transcript (84 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 170 + cache-creation 182,299 (all 1-hour) + cache-read 14,323,696 + output 54,655 = 14,560,820, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x, so 10.35 USD; duration is the transcript first-to-last timestamp, the CI wait included. CORRECTED AT THE SHIP: the handback's estimated_usd of 63.76 was list rate with no cache discount because the orchestrator's build brief asked for it in error; docs/cost-tracking.md Pricing withdraws that rule and every STAGE-041 spec since SPEC-110 records the per-component figure, so this entry does too (the floor's per-component figure was 9.13)."
    - cycle: verify
      handoff: HANDOFF-243
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 16098616
      estimated_usd: 11.28
      duration_minutes: 94
      recorded_at: 2026-12-04
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the final commit and the CI wait over transcript 24d28d28-7741-4119-8f47-a30d70483dbf.jsonl (79 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 157 + cache-creation 179,751 (all 1-hour) + cache-read 13,676,972 + output 51,934, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x); 70.58 at list rate with no cache discount. Verdict approved with no source change: V-1 and V-2 tests, V-3 CHANGELOG wording. RE-SUMMED AT THE SHIP over the whole transcript (88 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 177 + cache-creation 191,067 (all 1-hour) + cache-read 15,849,503 + output 57,869 = 16,098,616, same pricing, so 11.28 USD; duration is the transcript first-to-last timestamp, the commit, the PR and the CI wait included."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 5758948
      estimated_usd: 4.90
      duration_minutes: 35
      recorded_at: 2026-12-04
      notes: "Ship in a side session started by the PROJ-006 orchestrator: the design, build and verify transcripts re-summed (the build's USD corrected from list rate to per component), DEC-101 accepted with an acceptance section and amendment lines in DEC-060 sections 3 and 4 and DEC-095 item 2, the decisions index, a new signal and two signal notes, the follow-ups table, the reflection, the timeline, archive, the STAGE-041 backlog and the brief. A FLOOR, measured from transcript a9824ea0-26fd-4ef0-92dd-9eff9c887d79.jsonl (40 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents) before the commit, the PR and the CI watch: input 79 + cache-creation 141459 (all 1-hour) + cache-read 5589910 + output 27500, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is approximate wall time."
  totals:
    tokens_total: 78425300
    estimated_usd: 53.80
    session_count: 4
shipped_at: 2026-12-04
---

# SPEC-120: Fuse the mono develop's warp into its gather, output-identical

## Context

STAGE-041 (PROJ-006) makes the colour, warp and mixer paths cheaper without changing a
single output. This spec takes the stage's candidate line "fuse the mono develop's warp
into its gather" (SPEC-112's Non-Goals; `DEC-095` Alternatives). The maintainer decided on
2026-12-04 to take it, accepting that the released `scratch_len` of the mono develop
shrinks (a `CHANGELOG` "Changed" entry, shipped in 0.3.0). onyx has no objection: its
DEC-129 sizes scratch from `scratch_len` on every call and never stores a size. After this
spec comes a threaded `develop_with_into_threaded` (SPEC-121 candidate) that will tile this
spec's single-thread shape by rows, so the shape must tile.

### What the mono develop does today (`origin/main` `426aa93`)

With a non-identity warp, `run_passes` (`src/develop.rs:2174`) has two cases
(`:2204`, `:2222`), laid out as `DEC-060` §3 records:

- **A warp alone** (`scratch_len` `2A`): normalise the `ActiveArea` into `[0, A)`
  (`normalize_active_area_for`, `:1383`), `apply_warp_into` (`src/warp.rs:413`) into
  `[A, 2A)`, then `crop_and_orient_from_active_into` (`:1458`) into `dst`.
- **`FixBadPixelsConstant` and a warp** (`P + A`): copy the raw plane into `[0, P)` and fix
  it (`copy_and_fix_bad_pixels`, `:2128`), normalise its `ActiveArea` into `[P, P + A)`,
  warp into `[0, A)` over the now-dead plane copy, then gather into `dst`.

`scratch_len` (`:1696`) reads `layout_len` (`:1764`). `develop_with_scratch_into` (`:1743`)
refuses any length but exactly `scratch_len` (`:2073`, `DEC-060` §1).

### The probe: the held warped Leicas all carry the fix

The candidate line expected "about 121 MB and the gather's 185 to 212 ms on a 60 MP frame".
The design read every DNG under the corpus (a scratch example over the public API):

| file | `OpcodeList1` | `OpcodeList3` | `P` | `A` | `scratch_len` today |
|---|---|---|---|---|---|
| Leica Q2 `L1000750` | yes | yes | 47,443,968 | 47,263,744 | 94,707,712 (`P + A`) |
| Leica Q2 Monochrom (3 files) | yes | yes | 47,443,968 | 47,263,744 | 94,707,712 (`P + A`) |
| Leica Q3, SL3 (`-PB`) | yes | yes | 60,496,384 | 60,496,384 | 120,992,768 (`P + A`) |
| Pixel 7 Pro | no | yes | 11,350,968 | 11,350,968 | 22,701,936 (`2A`) |
| Pixel 3a | no | yes | 12,192,768 | 12,192,768 | 24,385,536 (`2A`) |
| M11, M10, M Monochrom, Typ 246, K-3 III Mono, Canon, Nikon, Pixel 4a | no | no / identity | | | 0 |

**Every held warped Leica is in the `P + A` case**, where the warp output already reuses
the dead plane copy. Fusing the warp into the gather alone removes the gather pass but frees
no memory on any Leica; only the Pixels (`2A`) would shrink. To remove the `A`-sized buffer
on the Leicas the normalised `ActiveArea` must live in the plane copy itself. `DEC-101`
rule 3 does that **in place**: each `ActiveArea` sample is normalised at its own raw index
(same call, same operands), and the framed warp reads the plane at stride `W` from the
`ActiveArea`'s top-left. `RadialMap` already carries a `stride` field
(`src/warp.rs:521`, set to `width` at `:552`), and its taps are clamped into the plane
(`bilinear_taps`, `:281`), so the change is the stride's value.

A compaction into the copy's first `A` samples would also reach `P`, but it is only safe in
row order (a later row's write can land on an earlier row's unread samples), which a
threaded develop cannot keep. In-place normalisation reads and writes one index per sample,
so any row tiling gives the same plane.

### The prototype, measured

A scratch worktree of `main` `426aa93` (`spec-120-design-prototype.diff.txt` in the notes
folder; not lint-clean): `RadialMap::with_stride`, `warp_framed_into` with a stride
argument (the identity arm copying from the strided view), an in-place normalise beside
`normalize_active_area_for`, `run_passes`' two warp arms on them, and `layout_len` at
`A` / `P`.

- **`main`'s own suite on the prototype** (`cargo test --all-features --profile corpus
  --no-fail-fast`, corpus set): 1,164 passed, 6 failed, exactly the six moved assertions
  listed below. With the failing-tests diff applied: every test passes (lib 295,
  `develop_scratch` 14, `develop_scratch_alloc` 14, `developed_mix` 26,
  `mono_fused_warp` 4).
- **Three of the mutants below, on the prototype** (a scratch copy, restored after): M5
  (the identity arm through the `aw` gather) red on AC3's unit test; M1 (the fix arm at
  stride `aw`) and M3 (`ActiveArea` coordinates to the level closure) red on AC1's pins.
  The prototype's own first identity arm was M5; AC3 caught it.
- **The corpus sweep** (SPEC-112's sweep binary, unchanged; 16 DNGs; the mono develop and
  the developed mix over both framings, `warp_alpha` 1, 0.5, 0.37 and 0, orientation on and
  off, both entries, the scratch form on `0xA5A5` scratch of its own binary's length):
  1,984 lines a side, **every digest (1,004) and refusal (324) identical**; 96
  `SCRATCHLEN` lines differ, all `mono_luma_*` at `warp_alpha` 1, 0.5 and 0.37 on the
  eight warped files (2 framings × 3 alphas × 2 orientation settings × 8), none of the mix.
- **Time, five alternating rounds** (`just perf-bench --rounds 5 --against` `main`'s binary,
  `--entry develop`, which also runs both mix rows; 2026-12-04 12:46 to 13:09; load 5.8 at
  the start, 13 to 18 during the SL3, Q2 Monochrom and Pixel bodies from another session's
  app holding a core; the ratio is the median-of-bests, prototype over `main`):
  - mono `develop`: Q3 625.1 to 407.4 ms, **0.652** [ranges 624.2 to 626.2; 401.3 to
    416.2, disjoint]; Q2 478.4 to 309.2, **0.646**; SL3 615.5 to 390.5, **0.634** (one
    slow `main` child, re-run); Q2 Monochrom 478.3 to 313.0, **0.654**; Pixel 7 Pro 294.9
    to 257.8, **0.874**; all disjoint. M11 (no warp) **1.011** [87.6 to 92.0; 87.0 to 88.9].
  - `developed_mix` / `developed_mix_scratch` (the stride argument is the only change on
    their path): Q3 1.008 / 0.984, Q2 1.007 / 1.004, SL3 1.005 / 1.038 (one slow `main`
    child; the highest load), Pixel 1.005 / 1.000, M11 1.004 / 0.994; no range disjoint.
- **Peak RSS** in the same rounds (the prototype's children), against
  `reports/perf/spec-112-verify.toml`: mono `develop` Q2 468.2 to 373.7 MB (**0.798**), Q3
  577.1 to 456.0 (**0.790**), SL3 564.6 to 443.7 (**0.786**), Q2 Monochrom 466.8 to 372.3
  (**0.798**), Pixel 7 Pro 106.3 to 83.6 (**0.786**), M11 1.000; every mix row 1.000.
  The mono develop's peak now equals the developed mix's on every warped body.
- Every child's digest equals `main`'s and the baseline's (the harness gates it).

## Goal

The mono develop with a non-identity warp evaluates its warp straight into `dst` through
the crop and orientation map, reading the normalised `ActiveArea` from the fixed plane copy
in place when `FixBadPixelsConstant` runs, so it holds no second `ActiveArea`-sized buffer
and runs no gather pass. Every output byte is unchanged, and `scratch_len` is `P` with the
fix and `A` with a warp alone, still checked exactly.

## Inputs

- **Files to read:**
  - `decisions/DEC-101-the-mono-develop-warps-straight-into-its-frame-from-a-plane-normalised-in-place-and-its-scratch-stays-exact.md`
    (proposed by this design): the four rules and the exact-length scratch contract, confirmed by the maintainer on 2026-12-04 ("Keep exact length").
  - `DEC-095` items 1 and 2 (the hoisted `RadialMap`, the mix's framed warp this reuses),
    `DEC-060` §1 to §4 (exact scratch, no allocation, the layout this amends), `DEC-043`
    (the crop scatter's affine map), `DEC-061` §4 and `DEC-069` §1 (black and `GainMap` on
    raw coordinates before the warp), `DEC-091` items 7 to 9 (rounds).
  - The design probe in the notes folder
    `~/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`:
    `spec-120-design-findings.md`, `spec-120-design-prototype.diff.txt`,
    `spec-120-design-failing-tests.diff.txt` (the failing tests below, against `main`
    `426aa93`), `spec-120-design-red-on-main.txt`, `spec-120-design-sweep.rs.txt` (SPEC-112's
    sweep, unchanged), `spec-120-design-rounds-output.txt`.
- **Related code paths** (cited from `origin/main` `426aa93`):
  - `src/develop.rs`: module doc "Working memory" `:63-80`, `output_coords_from_crop` `:656`,
    `normalize_active_area_for` `:1383`, `normalize_active_area_into` `:1420`,
    `crop_and_orient_from_active_into` `:1458`, `develop_into`'s allocation doc `:1556-1566`,
    `scratch_len` `:1652-1714`, `develop_with_scratch_into` `:1716-1751`, `layout_len`
    `:1764`, `needed_scratch` `:1777`, `develop_core`'s scratch check `:2069-2088`,
    `split_scratch` `:2115`, `copy_and_fix_bad_pixels` `:2128`, `run_passes` `:2161-2246`
    (its layout table `:2164-2172`), `run_mix_passes`' call `:2351`, `warp_framed_into`
    `:2356-2425` (identity arm `:2382`), the unit tests `framed_warp_equals_the_warp_then_the_gather`
    `:3126`, `framed_warp_refuses_as_the_warp_does` `:3212`,
    `verify_framed_warp_on_tiny_areas_every_crop_and_extreme_warps` `:3254`.
  - `src/warp.rs`: `bilinear_taps` `:281`, `apply_warp_into` `:413` (unchanged),
    `radial_plan` `:488`, `RadialMap` `:513` (`stride` `:521`), `RadialMap::new` `:535`,
    `RadialMap::sample` `:593`.
  - Tests: `tests/develop_scratch.rs` (`scratch_len_per_case_and_alpha` `:185`,
    `scratch_len_overflow_is_typed` `:223`, `scratch_len_on_held_files` `:244`,
    `wrong_length_scratch_is_refused_before_any_write` `:404`), `tests/develop_scratch_alloc.rs`
    (`develop_with_into_allocates_once` `:504`), `tests/developed_mix.rs:1238-1248`.
  - `src/lib.rs:220` `DEVELOP_VERSION = "9"`; `src/color.rs:1002` `MONO_MIX_VERSION = "1"`.

## Outputs

- **Files modified:**
  - `src/warp.rs`: a crate-private way to give a `RadialMap` a row stride other than its
    width (the prototype's `with_stride(self, stride) -> RadialMap`; the build may pass the
    stride to `new` instead). `apply_warp_into` and the colour warp are unchanged.
  - `src/develop.rs`:
    - `warp_framed_into` takes `(warp, geometry, out_width, out_height, active: &[u16],
      stride: usize, dst)`: `active` starts at the `ActiveArea`'s top-left sample and row
      `y` of the `ActiveArea` is `active[y·stride ..]`. The mix passes `aw`. The identity
      arm (unreachable from the develop) copies each crop pixel from the same view, not
      through `crop_and_orient_from_active_into`, which assumes stride `aw`.
    - An in-place normalise for the `ActiveArea` of a plane-shaped buffer, beside
      `normalize_active_area_for`, dispatching the same four `(Blacks, gains)` closures to
      a loop that reads and writes `plane[(top + y)·W + left + x]`.
    - `run_passes`' warp arms: a warp alone normalises into `[0, A)` and calls
      `warp_framed_into(.., stride aw, dst)`; the fix and a warp copy and fix the plane in
      `[0, P)`, normalise in place, and call `warp_framed_into` on
      `&plane[top·W + left ..]` with stride `W`. Neither calls `apply_warp_into` or
      `crop_and_orient_from_active_into`.
    - `layout_len`: `(false, true)` is `A`, `(true, true)` is `P`.
    - Doc text: the module doc "Working memory" (`:63-80`), `develop_into`'s "Allocation"
      (`:1556-1566`, "P + A samples at most", "189,415,424 bytes"), `scratch_len`'s
      ("active-area-sized buffers the warp reads and writes"), `run_passes`' layout table,
      `warp_framed_into`'s (the stride; "the mono develop and the developed mix"), and the
      module doc's "about half the mono develop's own `2A`" (`:94`).
  - The tests listed under Failing Tests and Moved assertions.
  - `CHANGELOG.md` `[Unreleased]`: one "Changed" entry (below).
  - At ship: `DEC-101` to `accepted`; amendment lines into `DEC-060` §3 and §4 and
    `DEC-095` item 2; `just decisions-index`.
- **Files created:** `tests/mono_fused_warp.rs` (from the failing-tests diff);
  `reports/perf/spec-120.toml`, the build's full `just perf-bench` at the defaults
  (scalars and digests only, `DEC-091` item 6).
- **The `CHANGELOG` entry** says: the mono develop with a lens warp
  (`develop_into`, `develop_with_into`, `develop_with_scratch_into` without `mono_mix`)
  no longer holds a second full-frame buffer and no longer runs a separate framing pass;
  output unchanged, byte for byte. `scratch_len` changes for these entries, which were
  released in 0.2.7: with `FixBadPixelsConstant` and a warp it is `P` (the raw plane)
  instead of `P + A` (Leica Q2 Monochrom 94,707,712 samples become 47,443,968; Q3
  120,992,768 become 60,496,384), with a warp alone `A` instead of `2A` (Pixel 7 Pro
  22,701,936 become 11,350,968). `develop_with_scratch_into` still checks the length
  exactly, so a caller that stored an old length gets `DevelopScratchWrongLength` with the
  new one; ask `scratch_len` on every call.
- **No new public items, flags, options, errors or dependencies. No `unsafe`. No output
  change.** `scratch_len`'s value changes for the warped mono develop (AC2); its signature
  does not. `apply_warp_into` is unchanged and stays public.

## Acceptance Criteria

Every threshold is pre-registered here. A number outside its bound is reported in the
handback with its cause, never fixed by widening the bound.

- [ ] **AC1, bit-identical on synthetic fixtures (tier A, CI).**
      `tests/mono_fused_warp.rs::the_fused_mono_warp_holds_mains_pins` passes with the 24
      pins taken on `main` `426aa93` unchanged: four fixtures (an `ActiveArea` inset on
      every side of a 10 × 8 and a 37 × 29 plane with odd crops, a one-column and a
      one-pixel `ActiveArea`), a warp alone and the fix with a warp, uniform levels, a 2 × 2
      `BlackLevel` pattern under `PerPosition`, and a `GainMap`; each pin folds 128 options
      values (two warps, eight orientations, both framings, `warp_alpha` 1 and 0.5,
      orientation applied or not) through both entries, refusals included, and at least 64
      of them develop.
- [ ] **AC2, the scratch (tier A, CI; tier B locally).** `scratch_len` for the mono develop
      is `0` with neither opcode, `P` with the fix (warp or not), `A` with a warp alone
      (`DEC-101` item 4). Pinned by `mono_scratch_len_is_p_with_the_fix_and_a_with_the_warp_alone`,
      the moved `scratch_len_per_case_and_alpha`, and on the held files by
      `scratch_len_on_held_files`: Q2, Q2 Monochrom 47,443,968; Q3, SL3 60,496,384; Pixel 7
      Pro 11,350,968; Pixel 3a 12,192,768; each at `warp_alpha` 0 `P` or 0 as today. On a
      `u32::MAX` × `u32::MAX` header it is that length on a 64-bit target
      (`scratch_len_on_a_hostile_header_is_checked`; `2A` and `P + A` overflowed before).
      `develop_with_into` makes one allocation of exactly `scratch_len` samples (Q2
      Monochrom 94,887,936 bytes, was 189,415,424) and `develop_with_scratch_into` none
      (`tests/develop_scratch_alloc.rs` passes, its moved literal included).
- [ ] **AC3, the framed warp at a stride (tier A, CI).**
      `framed_warp_reads_the_active_area_in_place_at_the_plane_stride` in `src/develop.rs`:
      five planes (an inset 23 × 17 in 31 × 22; a 1 × 4, a 6 × 1 and a 1 × 1 inset in
      9 × 8 or 5 × 5; the 23 × 17 with no border), four warps with the identity, two crops,
      eight orientations, both framings, orientation applied or not (1,280 cases): equal to
      `apply_warp_into` on the compacted `ActiveArea` then `crop_and_orient_from_active_into`
      (the existing `warp_then_gather` oracle), every `dst` sample written, no border value
      read. The three existing framed-warp unit tests pass with the stride argument `aw`.
- [ ] **AC4, the contract (tier A, CI).** With the exact-length rule (`DEC-101` item 4,
      confirmed by the maintainer on 2026-12-04): `a_scratch_of_the_released_length_is_refused_with_the_new_one`: `2A`
      (a warp alone) and `P + A` (the fix and a warp) are refused with
      `DevelopScratchWrongLength { expected: the new length, actual: the old }`, nothing
      written to `dst` or the scratch, and a re-asked length develops to
      `develop_with_into`'s bytes. `wrong_length_scratch_is_refused_before_any_write`
      passes with `n = P`.
- [ ] **AC5, every pin (tier A in CI, tier B locally).** Every existing test passes
      unchanged except the moved assertions listed below; among them the mono develop's
      pins (`tests/warp.rs`, `tests/warp_alpha.rs`, `tests/develop_scratch.rs`'s `PINNED`
      MD5s, `tests/develop_options.rs`, `tests/black_levels.rs`, `tests/gain_map.rs`, the
      corpus tests), the developed mix's (`tests/developed_mix.rs`, `tests/leica_colour.rs`
      `DEVELOPED_PINS`), and every colour, plane and threaded pin. `just test` runs with
      the corpus. `DEVELOP_VERSION` stays `"9"`, `MONO_MIX_VERSION` `"1"`.
- [ ] **AC6, the corpus sweep (local).** SPEC-112's sweep (`spec-120-design-sweep.rs.txt`),
      main against the branch, over every DNG under the corpus: every digest and refusal
      line identical, the scratch form run on its own binary's `scratch_len` of `0xA5A5`
      garbage. `SCRATCHLEN` lines differ exactly where the mono develop has a warp at
      `warp_alpha` > 0: the design's run had 96 such lines (eight files × two framings × `warp_alpha` 1, 0.5 and 0.37 × orientation on and off), each `P` or `A` by AC2's rule, and no mix line. And `just perf-bench` at the defaults exits 0
      against the baseline (every digest).
- [ ] **AC7, peak memory (local, the build's full `just perf-bench`).** Each row's peak RSS
      against `reports/perf/spec-112-verify.toml` (the last full sweep; SPEC-114's
      `spec-114.toml` covers only its rows):
      - mono `develop` on the Q2, Q3, SL3, Q2 Monochrom and Pixel 7 Pro ≤ **0.84x** its
        row (prototype 0.786 to 0.798; the scratch the spec removes is 22 to 24 % of each
        peak);
      - mono `develop` on the M11 and every other row (the mix rows included) ≤ **1.02x**
        its row (prototype 1.000).

      Peak RSS repeats to within about 1 MB, so one sweep judges these.
- [ ] **AC8, time (local, rounds).** `just perf-bench --rounds 5 --against` `main`'s
      `perf-bench` binary (built from the `origin/main` commit the branch is cut from, in a
      scratch worktree with its own `target/`), one `--body` / `--entry develop` pair per
      run (the substring also runs `developed_mix` and `developed_mix_scratch`), on a quiet
      machine with the load recorded. The statistic per row is the median-of-bests ratio,
      branch over `main` (`DEC-091` item 9). Ceilings (the design's measurement in
      brackets):
      - mono `develop` on the Q2, Q3, SL3 and Q2 Monochrom ≤ **0.72x** [0.634 to 0.654];
      - mono `develop` on the Pixel 7 Pro ≤ **0.93x** [0.874];
      - mono `develop` on the M11 ≤ **1.04x** [1.011] (no warp; untouched code);
      - `developed_mix` and `developed_mix_scratch` on the Q2, Q3, SL3, Pixel 7 Pro and M11
        ≤ **1.04x** [0.984 to 1.038; the 1.038 was the SL3 scratch row under load 13 to 18]
        (a guard: only the stride argument changes on their path).

      In the build's single full sweep, no row may be above **1.10x** its
      `spec-112-verify.toml` row (a sanity bound, not the ceiling).
      A row over its ceiling is re-run for five more rounds before it is reported, and both
      sets are reported.
- [ ] **AC9, the gates.** `just test` (with the corpus), `just lint-ci`, `just fmt-check`,
      `just doc-check`, `just lint-no-allow`, `just wasm-check`, `just validate`,
      `just cost-audit`, `just decisions-audit`. The `develop` fuzz target runs for at least
      10 minutes with no crash.

## Failing Tests

Written during design against `main` `426aa93`: `spec-120-design-failing-tests.diff.txt` in
the notes folder (713 lines; apply it with `git apply` on the build branch first). On `main`
the eight integration tests marked red fail and the `src/develop.rs` unit tests do not
compile (the new stride argument); the pins test passes on `main` by construction (it
pins `main`) and is the guard (`spec-120-design-red-on-main.txt`). On the prototype every
one passes.

- **`tests/mono_fused_warp.rs`** (new):
  - `the_fused_mono_warp_holds_mains_pins` (AC1, guard: green on `main`).
  - `mono_scratch_len_is_p_with_the_fix_and_a_with_the_warp_alone` (AC2, red).
- **`tests/develop_scratch.rs`:**
  - `scratch_len_per_case_and_alpha` (moved: `A`, `P`; red).
  - `scratch_len_on_a_hostile_header_is_checked` (replaces `scratch_len_overflow_is_typed`;
    red).
  - `scratch_len_on_held_files` (moved and extended to the colour files; red, tier B).
  - `wrong_length_scratch_is_refused_before_any_write` (moved: `n = P`; red).
  - `a_scratch_of_the_released_length_is_refused_with_the_new_one` (AC4, new; red).
- **`tests/develop_scratch_alloc.rs`:** `develop_with_into_allocates_once` (moved: Q2
  Monochrom 94,887,936 bytes, the fixture's `P = 80`, a warp-alone case of `A = 42`
  samples; red).
- **`tests/developed_mix.rs`:** `ac4_held_files_match_the_oracle_and_the_digests` (moved:
  the Pixels' mix scratch is the mono develop's `A + T`, was `2A / 2 + T`; red, tier B).
- **`src/develop.rs`, `mod tests`:**
  `framed_warp_reads_the_active_area_in_place_at_the_plane_stride` (AC3, new), and the three
  existing framed-warp tests with the stride argument (do not compile on `main`).

**Rule-clause map (`DEC-101`).**

| clause | test | path that must reach it |
|---|---|---|
| item 1, the framed write for the mono develop | AC1 pins (both framings, every orientation, odd crops); AC5's corpus pins; AC6 | `run_passes`' two warp arms, both entries |
| item 2, the stride | AC3 (inset planes, border values); AC1's inset fixtures under the fix | `warp_framed_into` with stride `W` (the fix arm) and `aw` (the warp-alone arm, the mix) |
| item 2, the identity from the view | AC3's identity warp | `warp_framed_into`'s identity arm with stride `W` |
| item 3, normalise in place | AC1 `FixAndWarp` × uniform, pattern and `GainMap`; `scratch_output_equals_develop_with_into` (garbage scratch) | the in-place loop, all four `(Blacks, gains)` closures |
| item 3, the border keeps the fix's neighbourhood | AC1's fixtures (fix marker every seventh sample, borders on every side) | `copy_and_fix_bad_pixels` unchanged before the in-place loop |
| item 4, `scratch_len` | AC2's tests | `layout_len` through `scratch_len` and `develop_core`'s check |
| item 4, exact length | AC4 | `develop_core`'s check (`:2073`) |
| order: no write before a refusal | `wrong_length_scratch_is_refused_before_any_write`, AC4; `framed_warp_refuses_as_the_warp_does` | the scratch check, then `radial_plan` before the framed write |

**Distinguishing fixtures for the pre-registered mutants.** The build shows each red with a
temporary patch, in a scratch copy or reverted in the same command (never left in `src/`),
and names the failing test.
1. The fix arm passes stride `aw` instead of `W`: AC3 (border read) and AC1's `FixAndWarp`
   pins on the inset fixtures.
2. The view starts at `left` only, or at `top·W` only: AC3 (the 31 × 22 plane's `ActiveArea`
   starts at (3, 2)) and AC1.
3. The in-place loop passes `(ax, ay)` instead of `(raw_x, raw_y)` to the level closure:
   AC1's `Pattern` and `Gain` pins (the pattern's phase and the map's position move; with
   the 10 × 8 fixture's `left = 2` the 2 × 2 pattern's column phase is the same, so the
   37 × 29 fixture, `left = 3`, is the one that separates it).
4. The in-place loop normalises the whole plane, not the `ActiveArea`: no output change
   (the border is never read); not a mutant the tests can see, and harmless. The build
   records it as equivalent if it tries it.
5. The identity arm calls `crop_and_orient_from_active_into` on the strided view: AC3's
   identity cases.
6. `layout_len` keeps `P + A` or `2A`: AC2.
7. The fix arm normalises into a separate `[P, P + A)` region and warps from there (stride
   `aw`): AC2 (the length) only; output equal.
8. The scratch check becomes `<`: AC4.

**Moved assertions and text (pre-approved).** All are in the failing-tests diff.
- `tests/develop_scratch.rs:185` `scratch_len_per_case_and_alpha`: `(WarpOnly, 2·A, 0)`
  becomes `(WarpOnly, A, 0)`; `(Both, P + A, P)` becomes `(Both, P, P)`.
- `tests/develop_scratch.rs:223` `scratch_len_overflow_is_typed`: replaced by
  `scratch_len_on_a_hostile_header_is_checked` (the length, or
  `DevelopScratchWrongLength { expected: the length, actual: 0 }` where `usize` cannot hold
  it).
- `tests/develop_scratch.rs:244` `scratch_len_on_held_files`: Q2 Monochrom 94,707,712 becomes
  47,443,968; the colour files' mono develop joins.
- `tests/develop_scratch.rs:404` `wrong_length_scratch_is_refused_before_any_write`:
  `assert_eq!(n, P + A)` becomes `P`.
- `tests/develop_scratch_alloc.rs:504` `develop_with_into_allocates_once`: 189,415,424 bytes
  becomes 94,887,936; a warp-alone case joins.
- `tests/developed_mix.rs:1238-1248`: the Pixels' `mono / 2 + T` becomes `mono + T`.
- `src/develop.rs` unit tests `:3193`, `:3264`, `:3269`, `:3338`: the stride argument.
- Doc text listed under Outputs. `CHANGELOG.md:117`'s SPEC-112 line "about `A` instead of
  `2A`" is about the mix and stays.

**Claims about existing code** are cited from `origin/main` `426aa93` above.

## Non-Goals

- Any output change, a `DEVELOP_VERSION` or `MONO_MIX_VERSION` bump, a new `Error`.
- A threaded develop (`develop_with_into_threaded`, the SPEC-121 candidate); this spec only
  keeps its two passes tileable by rows.
- The fix's own scratch: a copy of the whole plane (`P`) stays; copying only the
  `ActiveArea` would change the fix at its edge (`DEC-101` Alternatives).
- The unwarped cases (`0`, `P`), the developed mix's scratch, the colour develop.
- `apply_warp_into`'s behaviour or signature (public; no longer called by the develop).
- `unsafe`, SIMD, FMA, new dependencies, a CI time gate.

## Notes for the Implementer

- **Apply the failing-tests diff first** and watch it go red on your branch before any
  source change (the lib's unit tests will not compile until `warp_framed_into` takes the
  stride).
- **Same statements, same order.** The in-place loop calls the same `level` closures as
  `normalize_active_area_for` with the same `(sample, raw_x, raw_y)`. The framed warp is
  `DEC-095`'s; only the stride changes.
- **Bounds.** Keep every read a `get` with a fallback, as `RadialMap::sample` does; the
  view is `plane.get(origin..)` (an empty slice cannot happen after the geometry checks, and
  falls back to writing nothing rather than panicking).
- **Tileable.** Write the in-place normalise and the framed warp as loops over rows with no
  state carried between rows beyond `RadialMap::row(y)`, so SPEC-121 can band them.
- **Pins first, measure second.** Run the tier-B tests and the sweep before the perf runs.
  Time only on a quiet machine, none of your own jobs running.
- The `-PB` bodies have no licence: commit only the TOML of scalars and digests.

---


## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Say in the design what happens to a function the change leaves without a caller (the
   gather became test-only at the build, unasked), and commit the design's failing tests
   rustfmt-clean so the build need not format them in a commit of its own. And write
   "tileable by rows" as crop rows: under orientations 5 to 8 a band of crop rows is a band
   of output columns, which the verify had to work out for SPEC-121.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-101` is accepted, with an "Accepted at the SPEC-120 ship" section; amendment lines
   go into `DEC-060` §3 (the new layout table, exact length reaffirmed) and §4 (the one
   allocation is `P` or `A`), and `DEC-095` item 2 (the mono develop runs the framed warp
   too). No template change now. Signals: `design-failing-tests-not-rustfmt-clean` is new
   (process debt, watch, N=1); `worktree-path-length-biases-a-cross-binary-timing` gets the
   verify's reading of the build's M11 1.029x; `token-estimate-undershoots-corpus-probing-specs`
   records this spec's overshoot. The cost totals were checked against the four sessions
   (`spec-cost-totals-not-checked-against-sessions`): they add up.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. The verify's two notes for the threaded develop (the normalise finishes
   before any warp band; under orientations 5 to 8 a band of output rows is a band of crop
   columns) and the optional `out_height` tidy join the STAGE-041 threaded developed and
   mono develop candidate line (SPEC-121 candidate), which is next.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — none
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
   — Before, the warped mono develop (onyx's Monochrom export path) normalised the
   `ActiveArea` into one buffer, warped it into a second and gathered the crop from it, with
   `scratch_len` `P + A` on every held warped Leica (Q3 120,992,768 samples) and `2A` on the
   Pixels; now it normalises the fixed plane in place and warps straight into `dst`, so
   `scratch_len` is `P` or `A` (Q3 60,496,384), the peak is 0.786x to 0.798x (Q3 577 to
   456 MB) and the time 0.642x to 0.672x of `main` on the warped Leicas (Q3 about 600 to
   400 ms) and 0.869x on the Pixel 7 Pro, every output byte unchanged.

## Follow-ups

Raised in HANDOFF-242 (build) and HANDOFF-243 (verify), which did not number them;
numbered here in the order raised. Nothing in the shipped code is open.

| id | finding | disposition |
|---|---|---|
| `F-1` | The spec did not say what becomes of `crop_and_orient_from_active_into` once the develop stops calling it; the build made it test-only (the framed warp's oracle) | `closed` — accepted at the verify and recorded in `DEC-101`'s acceptance section; keeping it in the library would trip `dead_code` |
| `F-2` | The design's failing tests were not rustfmt-clean, so the build formatted them in a commit of its own (`c8622b8`, whitespace only) | `signal: design-failing-tests-not-rustfmt-clean` |
| `F-3` | The spec listed M1's distinguishing test as "AC3 and AC1", but AC3 calls `warp_framed_into` directly and cannot see the stride chosen in `run_passes` | `closed` — the build showed M1 red on AC1 and three other develop pins; a wording slip in a shipped spec, no test missing |
| `F-4` | For the threaded develop: the warp's taps can reach any `ActiveArea` row, so the in-place normalise must finish before any warp band; under orientations 5 to 8 a band of output rows is a band of crop columns | `spec: STAGE-041 candidate line` — carried on the threaded developed and mono develop line (SPEC-121 candidate) |
| `F-5` | `warp_framed_into` keeps an unused `out_height` (as `_out_height`) | `spec: STAGE-041 candidate line` — an optional tidy on the same threaded develop line, which touches `warp_framed_into` anyway |
| `F-6` | The build's rounds started its own binary and `main`'s from paths of different length; its M11 row read 1.029x where the verify's equal-length links read 0.993x to 1.007x around a null of 1.001x | `signal: worktree-path-length-biases-a-cross-binary-timing` — evidence added |
| `F-7` | `develop_into`'s "Errors" still names `apply_warp_into`, which the develop no longer calls | `closed` — the framed warp returns the same refusals in the same order (`radial_plan`), so the listed set is right; the verify left it as is |
| `F-8` | HANDOFF-242 recorded `estimated_usd` at list rate with no cache discount (63.76), because the build brief asked for it in error | `fixed` — this spec's build entry is the per-component figure, re-summed at the ship |
