---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-041                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-006                      # parent project
repo:
  id: irradiance

created_at: 2026-11-28
shipped_at: 2026-12-07

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "the mixer and the colour path are fast and lean enough for onyx's iPad export on 60 MP Leica files, with output unchanged"
  delivers:
    - "A repeatable benchmark that reports time and peak memory for each colour, warp and mixer entry on each held body"
    - "A lower peak memory and run time for the warped colour develop, the developed mix and the sensor-geometry planes, every output bit-identical"
    - "Confirmed at close (2026-12-07): eleven specs shipped, every output identical (no STAGE-041 spec moved DEVELOP_VERSION or MONO_MIX_VERSION; STAGE-042's SPEC-115 moved DEVELOP_VERSION to 9 between them); on the Q3 the warped colour develop's peak 1,062 to 592 MB, its threaded time 4.3 s to about 0.5 s, the developed mix 3.4 s and 577 MB to 2.2 s and 457 MB single-threaded and about 0.30 s threaded, the mono develop 944 ms to about 400 ms single-threaded and 69 ms threaded"
  explicitly_does_not:
    - "change any output (every pinned digest holds; DEVELOP_VERSION and MONO_MIX_VERSION do not move)"
    - "a streaming or tiled raw decode (its own later stage if wanted)"
    - "GPU paths or SIMD intrinsics beyond what the compiler does"

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# ⚠ GATED since PATCH-002 (DEC-022 amends DEC-013 §5, which said warn-only).
# `just cost-audit` FAILS if a stage with status: shipped has no real entry
# here. "A null here is honest; a guess is not" still stands — if a stage's
# orchestration genuinely has no observable split, add it to
# 126.0M / $140.06, floors_COST_GRANDFATHERED by name rather than inventing a figure.
orchestration_cost:
  sessions:
    - tokens_total: 78650700
      estimated_usd: 96.32
      recorded_at: 2026-12-07
      notes: "FLOOR. The earlier PROJ-006 orchestrator session, transcript 72d7e11e-3540-4b4a-aa95-e6918d07d862.jsonl, from 2026-11-29T01:51:05Z (the maintainer's 'STAGE-041 harness first', right after STAGE-034's close merged) to 2026-12-02T03:20:29Z (the 7f0b584 review pasted, where STAGE-042's entry starts). Deduped by message.id (largest output_tokens), 259 message.ids (258 claude-opus-5-5 and one zero-usage synthetic), no subagents, priced at 5 / 25 USD per million with cache reads 0.1x and 1-hour writes 2x (no 5-minute writes): input 694 + cache-creation 5,655,923 + cache-read 72,860,832 + output 133,251. Covers dispatching and recording every cycle of SPEC-107 to SPEC-113 and SPEC-114's design and build, the onyx update and its DEC-129 reply, and the backlog re-orders. Two context compactions fall in it (2026-12-01T06:12Z and 2026-12-02T02:30Z); their calls are not in the transcript, so this is a floor. Not counted here, because they are not STAGE-041's: 2026-11-29T00:35Z to 01:51Z, the tail of STAGE-034's close after its entry was measured (15 message.ids, 3,706,917 tokens, 2.15 USD), left with that shipped stage and not added anywhere. STAGE-041's frame (PR 385, 2026-11-28) sits inside STAGE-034's orchestrator entry, which says it is not split out; it is not separated here either."
    - tokens_total: 4087909
      estimated_usd: 3.79
      recorded_at: 2026-12-07
      notes: "SPEC-114's verify and ship orchestration, in the same 72d7e11e transcript inside STAGE-042's window: every turn started by a SPEC-114 session event on 2026-12-02 (03:50, 04:05, 04:13, 05:39, 05:55, 05:58 and 06:09Z) and the maintainer's two SPEC-114 go-aheads (04:14 and 05:49Z), 24 message.ids, measured and excluded by STAGE-042's close (PR 454) and assigned to this stage. Re-checked here: the whole STAGE-042 window, 2026-12-02T03:20:29Z to 2026-12-04T15:58:05Z, re-sums to 60,700,295 tokens, which is STAGE-042's 56,612,386 plus these 4,087,909 exactly."
    - tokens_total: 849852
      estimated_usd: 0.50
      recorded_at: 2026-12-07
      notes: "The hand-over from the earlier orchestrator, transcript 72d7e11e, from 2026-12-04T16:49:08Z (the maintainer asking for a new orchestrator session, after STAGE-042's close merged) to its last message at 17:06:37Z: 3 message.ids, claude-opus-5-5, input 12 + cache-creation 1,717 + cache-read 845,782 + output 2,341, priced as above. The window between STAGE-042's cut-off (15:58:05Z) and 16:49:08Z is the tail of STAGE-042's close (12 message.ids, 3,293,871 tokens, 1.94 USD) and is not counted here."
    - tokens_total: 974738
      estimated_usd: 1.22
      recorded_at: 2026-12-07
      notes: "The orchestrator session that 72d7e11e started for 'STAGE-041 to release' (local_641457df), transcript 75a94ea3-932b-40f5-bb58-f7467566da26.jsonl, whole: 9 message.ids on 2026-12-04 from 16:49:03Z to 16:49:49Z, claude-opus-5-5, no subagents, input 18 + cache-creation 66,009 + cache-read 904,222 + output 4,489, priced as above. It checked the live state and asked about the fused warp, then the maintainer moved to a new session (the next entry)."
    - tokens_total: 29426488
      estimated_usd: 29.17
      recorded_at: 2026-12-07
      notes: "FLOOR. The current PROJ-006 orchestrator session, transcript b87a17b3-7c98-4a1e-b918-395a6e50dc13.jsonl, from 2026-12-04T17:05:37Z to 2026-12-07T08:43:03Z, measured while it is still running (it waits on this close). Deduped by message.id (largest output_tokens), 172 message.ids, all claude-opus-5-5, no subagents, priced as above: input 461 + cache-creation 1,295,331 (all 1-hour) + cache-read 28,043,045 + output 87,651. All of it is STAGE-041 orchestration: the fused-warp decision and dispatching and recording every cycle of SPEC-120, SPEC-121 and SPEC-122, and starting this close. Its turns after this measurement (recording this close's merge) are not counted."
    - tokens_total: 12000110
      estimated_usd: 9.06
      recorded_at: 2026-12-07
      notes: "FLOOR. This close, transcript 6c3a5506-b9a9-410f-83a2-4ede85891fd9.jsonl, taken before the commit (61 unique message.ids, deduped by message.id, claude-opus-5-5, no subagents, priced as above): input 126 + cache-creation 208,545 (all 1-hour) + cache-read 11,747,345 + output 44,094. The commit, push and CI watch come after it."
                                    # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-041: Performance and memory

## What This Stage Is

Make the colour, warp and mixer paths that STAGE-031 and STAGE-034 built cheaper in time
and memory without changing a single output value. It starts with a benchmark that
measures each entry on each held body, so every later spec has a baseline and a number to
beat, and the existing digests prove nothing moved.

## Why Now

STAGE-034 made every onyx target body develop, and it made the costs visible. On the Leica
Q3 (9536×6344 `ActiveArea`, about 60.5M pixels), single-threaded release builds:

- `develop_color_into`: 4.2–4.4 s, peak memory 1.06 GB. SPEC-100 added a full camera-RGB
  buffer (about 363 MB) and a green plane (about 121 MB) for the warp, and with a warp the
  threaded forms run single-threaded.
- The default developed mix: 3.4 s, peak 0.58 GB.
- `srgb_linear_plane_into`: 0.96 s before SPEC-099's CA step, 2.27 s after.

onyx exports on iPad, where 1 GB for one frame is a real limit. The release stage would
publish these paths as they stand, so whether this stage comes before the release is the
maintainer's call. The filter-presets stage does not depend on it.

## Success Criteria

- A benchmark harness reports time and peak memory per entry for the held Leica colour
  bodies, a Pixel and a monochrome file, and its baseline is recorded in this stage.
- Each optimisation spec lowers a measured number against that baseline, by a target
  pre-registered at its design.
- Every output stays bit-identical: all pinned digests hold, and `DEVELOP_VERSION` and
  `MONO_MIX_VERSION` do not move.
- The scratch forms still allocate nothing.

## Scope

### In scope
- A benchmark harness and its baseline (time and peak memory per entry and body).
- Memory: the warped colour develop's camera buffer and green plane.
- Speed: threading the warped colour gather; the sensor-geometry CA step.
- Any further output-identical win the harness finds, as its own spec.

### Explicitly out of scope
- Any output change.
- A streaming or tiled raw decode, and a new tiled colour-develop API for callers. These
  are possible later work, and the API only if onyx asks.
- GPU paths, explicit SIMD, new dependencies.

## Spec Backlog

Format: `- [status] SPEC-ID (cycle) — one-line summary`

- [x] SPEC-107 (shipped on 2026-11-29, PR 389; 36.1M / $28.26, est. 70M) — [M] A benchmark harness: time and peak memory for each colour, warp and mixer entry on the Leica Q2, Q3, SL3 and M11, a Pixel and a monochrome file; `just perf-bench`, local only (the `-PB` files never reach CI); the baseline recorded in this stage (DEC-091 accepted; design PR 386, build PR 387, verify PR 388)
- [x] SPEC-108 (shipped on 2026-11-29, PR 396; 51.5M / $37.21, est. 43M) — [M] Thread the warped colour gather, bit-identical for any thread count (SPEC-100 FU-4): two banded phases over the shared, read-only camera buffer, every orientation (DEC-092 accepted; design PR 390, build PR 391, verify PR 392). Measured at the verify, T = 8 (`just perf-bench`, exit 0 against the baseline): the Q2, Q3 and SL3 threaded rows at 0.14x to 0.15x their baseline time and 1.01x their baseline peak, against bounds of 0.20x and 1.02x; the Q3 `colour_u16_threaded` 4,273 ms to 608.1 ms, `colour_f32_threaded` to 602.1 ms. Every other row within 1.05x time and 1.01x peak; all 400 lines of a main-versus-PR sweep over 16 DNGs at T = 1 to 64 identical
- [x] SPEC-109 (shipped on 2026-11-29, PR 400; 85.1M / $60.53, est. 60M) — [M] The warped colour develop streams each band of crop rows through its own camera-row ring and a four-row green ring, instead of the full camera buffer and green plane (SPEC-100 FU-3), one body for every thread count and orientation, output-identical (DEC-093 accepted; design PR 397, build PR 398, verify PR 399, which fixed a ship-blocking bound bug: the roots of the warp's derivative now use the stable form). Measured at the verify (`just perf-bench`, exit 0 against the baseline): Q3 `colour_u16` 1,062 MB to 592 MB single-threaded and 660 MB at T = 8 (0.56x and 0.62x), `colour_f32` 954 and 1,022 MB (0.67x and 0.72x); Q2 `u16` 478 and 527 MB, SL3 569 and 603 MB; T = 8 times Q2 501 and 518 ms, Q3 619 and 632 ms, SL3 586 and 605 ms, all under 1.10x SPEC-108's; single-thread 1.01x to 1.05x. A main-versus-branch sweep of 10 colour DNGs at T = 1 to 64 (266 lines) identical
- [x] SPEC-110 (shipped on 2026-11-30, PR 405; 92.9M / $63.99, est. 60M) — [S] Speed up the sensor-geometry CA step, output-identical (SPEC-099 FU-8): the same operations in the same order with per-row and per-column geometry, one σ for red and blue, ring rows by window offset with the modulo on a cold path, the bilinear split shared with the warp, and the verify's tap index without saturation behind a once-per-row check (an amendment to DEC-087 item 4; design PR 401, build PR 402, verify PR 403, whose V-1 closed the `mix_plane` gap the build's saturating tap index left). Measured at the verify head (`reports/perf/spec-110-verify.toml`, `just perf-bench`, exit 0 against the baseline): Q2 `srgb_plane_u16` / `srgb_plane_f32` / `mix_plane` 0.80x / 0.80x / 0.78x, Q3 0.79x / 0.78x / 0.76x (1,853 / 1,751 / 1,831 ms against 2,352 / 2,252 / 2,403), SL3 0.79x / 0.79x / 0.77x, against a 0.88x ceiling; peaks 1.00x; no other row above 1.02x. A main-versus-branch sweep of 547 lines over 16 DNGs identical
- [x] SPEC-111 (shipped on 2026-11-30, PR 410; 74.1M / $51.50, est. 70M) — [S] Move every other colour caller onto the four-row green ring (SPEC-109 FU-1): the unwarped colour develop and its threaded form, the sensor-geometry planes and their `_rows_` forms, `demosaic_into_threaded` and the developed mix's strips keep their finalised green in `DEC-093`'s ring instead of a `w·h` plane or a band's rows (DEC-094 accepted; design PR 406, build PR 407, verify PR 408, whose V-1 tied the ring's row cap to the mix's scratch with `verify_the_mix_on_planes_under_four_rows`). The developed mix's `scratch_len` falls to `w·(min(h, 4) + 8) + R` without a warp (M11 5,025,472 samples to 114,432; a CHANGELOG "Changed" entry; the mix is unreleased). Measured at the verify (`reports/perf/spec-111-verify.toml`, `just perf-bench`, exit 0 against the baseline): about 121 MB off every 60 MP plane, Q3 `mix_plane` 458 to 337 MB (0.737x), M11 `colour_u16` 710 to 589 MB (0.830x); `srgb_plane_u16` 0.824x to 0.833x, `srgb_plane_f32` 0.885x to 0.889x, `mix_plane` 0.729x to 0.749x of the baseline on the Q2, Q3, SL3, M11 and Pixel (ceilings 0.86x, 0.91x, 0.78x); M11 `developed_mix` 0.973x; every other row within 1.003x of SPEC-110. Time on five alternating rounds of main and the branch: the 14 target rows at 0.983x to 1.021x against a 1.04x ceiling. A main-versus-branch sweep of 1,094 lines a side over 16 DNGs: every output line identical, 16 `SCRATCHLEN` lines smaller
- [x] SPEC-112 (shipped on 2026-12-01, PR 415; 102.5M / $69.52, est. 84M) — [M] Cut the developed mix's cost, output-identical: the warp's geometry hoisted out of the pixel loop (the mono develop's `apply_warp_into` too), the mix's warp written straight into `dst` through the crop and orientation map (no `A2` buffer, no gather), one band instead of 512-row strips (`DEC-094` option D), and the CA step's column geometry in the mix's scratch (DEC-095 accepted; design PR 411, build PR 412, verify PR 413, whose V-1 and V-2 closed two test gaps the build's fixtures could not see: the framed warp's guards on size-1 crops and the identity warp, and the CA band's halo at both parities). The developed mix's `scratch_len` becomes `A + T + R + C` with a warp (Q3 120,992,768 samples to 60,877,824) and `T + R + C` without, growing by `C = 4·aw` at `warp_alpha` 0 on the Q2, Q3 and SL3 (a CHANGELOG "Changed" entry; the mix is unreleased). Measured at the verify (`reports/perf/spec-112-verify.toml`, `just perf-bench`, exit 0 against the baseline): `developed_mix` peaks Q2 374 MB (0.800x), Q3 577 to 457 MB (0.792x), SL3 445 MB (0.787x), Pixel 7 Pro 84 MB (0.788x), M11 1.000x of SPEC-111; every other row within 1.0022x. Time on five alternating rounds of main and the branch: `developed_mix` Q3 0.777x (about 2.85 s to 2.20 s; 0.64x of the baseline), Q2 0.782x, SL3 0.783x, Pixel 0.803x, M11 0.982x; the mono `develop` 0.647x to 0.658x on the warped Leicas, Pixel 0.829x; `mix_plane` 0.977x and 1.002x. A main-versus-branch sweep of 2,836 lines a side over 16 DNGs: every digest and refusal identical, 172 `SCRATCHLEN` lines changed by the formula
- [x] SPEC-113 (shipped on 2026-12-01, PR 421; 34.7M / $26.43, est. 36M; its design counted on SPEC-114) — [S] The perf harness runs alternating rounds and re-runs slow-mode children (the SPEC-110 verify follow-up; `DEC-091` items 7 to 9 accepted; design PR 417, build PR 418, verify PR 419, whose V-1 removed a bias of about 5 % on some rows from the two binaries' path lengths: both now start from links of equal length): `--rounds N` runs N children per row and `--against PATH` alternates them with another `perf-bench` binary (say `main`'s), the first binary alternating by round; a child whose best is over 1.20x its row's fastest (same binary) is flagged `SLOW-CHILD`, left out of the median and re-run after the last round (at most two per binary and row); each row reports the ratio of the two medians, both ranges and whether they are disjoint, and every child of both binaries must give the same digest or the run exits 1. A default sweep, its children and its file are unchanged. Design evidence: in the 1,064 children of the SPEC-111, SPEC-112 and SPEC-114 rounds, none was over 1.127x its row's fastest (a threaded row under a load spike); SPEC-110's slow mode ran at 1.25x to 1.35x. Measured: `main` against itself 0.995x to 1.001x at the build, 0.998x to 1.000x after the fix; a forced 2.004x child flagged and re-run with exit 0; a perturbed digest exits 1 with named mismatch lines; a default sweep unchanged (the same 63 children, keys and digests). Tooling only, no library change
- [x] SPEC-114 (shipped on 2026-12-02, PR 426; 50.9M / $37.51, est. 70M; its design also covers SPEC-113) — [S] Hoist the colour warp's geometry, output-identical (SPEC-112 Non-Goals; the `DEC-095` item 1 amendment accepted; design PR 417 with SPEC-113, build PR 423, verify PR 424): the warped colour develop builds `RadialMap` once per call over the `ActiveArea`, before any band, and samples its three planes through `RadialMap::sample3`, instead of `warp_sample3` calling `source_coord` (a tangential check, the plane constants and a `hypot`) at every pixel; `warp_sample3` is now a test oracle, and the gather can no longer fail mid-band. Shipped: the Leica colour rows go from `main` to 0.77x to 0.82x (Q3 `colour_u16` about 4.0 s to 3.2 s), output identical, peak memory unchanged. Measured on `just perf-bench --rounds 5 --against` `main`'s binary at the build and again at the verify: single-thread 0.774x to 0.811x, threaded 0.802x to 0.822x, every Leica range disjoint, against 0.87x and 0.88x; the Pixel 7 Pro and M11 guards 0.993x to 1.011x against 1.04x; peaks within 1.0032x of `reports/perf/spec-112-verify.toml` (`reports/perf/spec-114.toml`, the build's sweep). A main-versus-branch sweep of 256 lines a side over 16 DNGs and the verify's 400 randomised develops: every line identical. The build's single sweep put three untouched M11 rows at 1.17x to 1.20x from load alone (rounds: about 1.00x; signal `single-sweep-sanity-bound-trips-on-load`)
- [x] SPEC-120 (shipped on 2026-12-04, PR 459; 78.4M / $53.80, est. 65M) — [S] Fuse the mono develop's warp into its gather, output-identical (SPEC-112 Non-Goals; the maintainer took it on 2026-12-04, accepting that the released `scratch_len` shrinks; onyx's DEC-129 has no objection; `DEC-101` accepted; design PR 455, build PR 456, verify PR 457, whose V-1 and V-2 added the in-place normalise's edges under a reverse row tiling and the identity arm's short view and overflowing strides, and V-3 corrected the CHANGELOG: the old lengths were released from 0.2.2): the mono develop writes its warp straight into `dst` through `DEC-095`'s framed warp, given a row stride, and with `FixBadPixelsConstant` normalises the fixed plane copy in place and warps from it at stride `W`, so no second `ActiveArea` buffer and no gather. The design's probe found every held warped Leica carries the fix (`P + A`), so fusing alone would have freed nothing on them; in-place normalisation is what does. `scratch_len` becomes `P` with the fix and `A` with a warp alone (Q2 and Q2 Monochrom 94,707,712 to 47,443,968 samples, Q3 and SL3 120,992,768 to 60,496,384, Pixel 7 Pro 22,701,936 to 11,350,968), still checked exactly (`DEC-060` §1 kept, confirmed by the maintainer on 2026-12-04; a CHANGELOG "Changed" entry for 0.3.0). Measured on `just perf-bench --rounds 5` against `main`'s binary at the verify, equal-length links: the mono `develop` 0.642x to 0.672x on the warped Leicas (Q3 about 600 to 400 ms, ranges disjoint) against a 0.72x ceiling, Pixel 7 Pro 0.869x against 0.93x, the unwarped M11 noise at 0.993x to 1.007x around a null of 1.001x, the developed mix 0.988x to 1.028x against 1.04x; peaks 0.786x to 0.798x of `reports/perf/spec-112-verify.toml` on the warped bodies (Q3 577.1 to 456.1 MB; `reports/perf/spec-120.toml`, the build's sweep), M11 1.000x. A main-versus-branch sweep of 1,984 lines a side at the build and again at the verify: every digest (1,004), refusal (324) and mix line identical, 96 `SCRATCHLEN` lines changed, each by the new formula
- [ ] (dropped 2026-12-01: onyx's DEC-129 says not needed; its viewport tiles the `_rows_` forms itself and relies on every strip being bit-identical to the whole plane, DEC-087 item 4) — [S] A threaded form of the sensor-geometry planes (SPEC-110 design): `_threaded` whole-plane entries over the existing `_rows_` bodies, output-identical by DEC-087 item 4 since any tiling gives the plane. The SPEC-110 design probe tiled through the public `_rows_` forms on eight scoped threads: Q3 `srgb_plane_u16` 2,396 to 318 ms (0.13x), `mix_plane` 2,413 to 340 ms (0.14x), M11 0.15x, every digest equal to the whole plane's. A new public API that speeds every body, warped or not, so only if onyx asks; its viewport tiles through the `_rows_` forms today and can thread them itself
- [x] SPEC-121 (shipped on 2026-12-05, PR 464; 97.2M / $65.92, est. 85M) — [M] Thread the developed mix and the mono develop, bit-identical for any thread count (SPEC-112 design candidate (f); asked for by onyx's DEC-129, not urgent; `DEC-102` accepted; design PR 460, build PR 461, verify PR 462, approved with no source change): three additive entries, `develop_with_into_threaded`, `develop_with_scratch_into_threaded` and `scratch_len_threaded`, generic over `DevelopOptions` (the mono develop with `mono_mix: None` and the developed mix), the caller's thread count, scoped threads and no pool, output equal to `develop_with_into`'s at every thread count. Every check on the calling thread first; the bad-pixel fix stays one pass there (it is order-dependent); the normalise in bands of `ActiveArea` rows, joined before the warp (SPEC-120 F-4); the framed warp planned once and walked over bands of output rows (crop columns under orientations 5 to 8, F-4); the unwarped gather by output rows; the mix's strip pass in `B = max(1, min(threads, rows))` bands, each on its own `T + R + C` region, so the mix's threaded scratch is `A1 + B·(T + R + C)` and the mono develop's is unchanged, checked exactly. F-5 tidy taken. The design's prototype at eight threads, threaded over single-thread on five rounds: the mix 0.129x to 0.136x (Q3 2,286 to 303 ms), the mono develop 0.170x to 0.177x on the warped Leicas (the single-threaded fix about 20 ms of the Q3's 69) and 0.131x on the M11 and Pixel 7 Pro; the mix's threaded peak 1.010x to 1.014x of its single-thread peak. Ceilings 0.18x (mix), 0.24x and 0.20x (mono); the single-thread rows held to 1.04x of `main` (the prototype's M11 `develop` read 1.155x; the build kept `main`'s one-band hot loops). Measured at eight threads, threaded over single-thread on five rounds in one binary: the mix 0.133x to 0.140x at the build and 0.134x to 0.138x at the verify (Q3 about 2.2 s to 0.30 s), the mono develop 0.165x to 0.174x on the warped Leicas (Q3 about 415 to 69 ms) and 0.130x to 0.145x on the M11 and Pixel 7 Pro; the single-thread rows 0.979x to 1.026x (build) and 0.982x to 1.022x (verify) of `main`'s binary; peaks: `develop_threaded` within 0.5 MB of `develop`, `developed_mix_threaded` 1.010x to 1.014x of `developed_mix` (Q3 457.4 to 463.1 MB), every row on `main` at most 1.0065x of `reports/perf/spec-120.toml` (`reports/perf/spec-121.toml`). The corpus sweep (672 lines over 16 DNGs, 104 refusals) with zero mismatches at threads 2, 8, 64 (build) and 3, 7, 13 (verify); 11 pre-registered mutants red at the build and 12 more at the verify; a threaded fuzz copy ran 9,330,551 inputs with no mismatch. Neither cycle's rounds ran on a quiet machine (load 4 to 24, FU-3). Follow-ups for the [XS] line or one small patch, the maintainer's call: FU-1, the mix's threaded scratch and threads grow with `threads` up to the rows (Q3 122 MB at one thread, 884 MB at 1,000, 4.96 GB at `usize::MAX`), so the rustdoc should tell callers to pass about the available core count; FU-2, the committed `develop` fuzz target should call the threaded entries
- [x] SPEC-122 (shipped on 2026-12-07, PR 469; 53.2M / $38.04, est. 40M) — [S] Harness edges, one-pixel colour pins, threaded doc and fuzz (the [XS] line: SPEC-113 FU-1, FU-2; SPEC-114 F-1, F-3; with SPEC-121's FU-1 and FU-2 folded in, the maintainer's choice; no DEC; design PR 465, build PR 466, verify PR 467, approved with no source change): `--against` a file with no execute bit is a usage error (exit 2) before any child; a rounds row where one binary has no children prints the other's figures and `no children` in that binary's column, the ratio and disjoint `n/a`; `--body` and `--entry` may repeat as pairs (each fills the last pair's empty half, else starts a pair; a row is swept when any pair matches it; none, every row); a 1 x 1 and a one-pixel-wide `ActiveArea` pinned on the warped colour path (the 1 x 1 equal to the develop without `OpcodeList3`), red under SPEC-114's V6 where every older colour pin stays green; the three threaded entries' rustdoc tells callers to pass about the core count (Q3 122 MB of mix scratch at 1 thread, 884 MB at 1,000, 4.96 GB at `usize::MAX`; documentation only, no cap); the committed `develop` fuzz target checks the threaded entries against the single-thread develop at 1 to 8 threads. Design probe: `tests/perf_bench.rs` red on `main` (does not compile), 39 green on the prototype; a two-pair rounds run against SPEC-120's binary swept exactly its two rows; the fuzz mutant (threaded output flipped) caught while the seeds loaded. Nothing measured moves; no output changes. Measured at the build and again at the cold verify: `--against Cargo.toml`, a 644 copy of `perf-bench` and a symlink to a 644 file exit 2 with `is not executable` and no child; a two-pair rounds run against `main`'s binary swept exactly its two rows, and a one-sided row (against SPEC-120's binary, or `/bin/echo`) printed this binary's median and range with `no children` for the other; the default `--runs 1 --no-baseline` sweep gave 78 `[[result]]` rows whose body, entry and digest match `main`'s in order; both one-pixel colour tests green on `main` and the branch and red under SPEC-114's V6, where the three older colour pins stay green; the rustdoc's Q3 figures recomputed (121.76 MB, 883.87 MB, 4,960.70 MB); the `develop` fuzz target 15,321,823 inputs (build) and 14,615,597 (verify) in 600 s with no crash, and three fuzz mutants (M7, M8, M9) crash it from the seeds; `just test` 1,223 passed with the corpus. Mutants M1 to M7 red at the build (M2 only after the build added modes 610 and 601, the design's 711 claim being wrong) and 20 more hand mutants red at the verify. Every output unchanged; `DEVELOP_VERSION` 9, `MONO_MIX_VERSION` 1. Follow-ups: F-1, rounds timings have a narrow start-path-length window (M11 `mix_plane` about 1.59x in an 8 to 12 character band of absolute path length; the equal-length links do not remove it, since both binaries share the build directory and the PID-derived length), no shipped STAGE-041 ratio in it (every `mix_plane` ratio 0.977 to 1.022), a padded-link harness patch the candidate, the maintainer's call; F-2 and F-3, a rustdoc and a fuzz nit, ride with it

**Count:** 11 shipped / 0 active / 0 pending (the threaded sensor-geometry line dropped). **Closed 2026-12-07** (this close PR; the maintainer merges it).

*Order set at the SPEC-107 ship (2026-11-29) from `reports/perf/stage-041-baseline.toml`, as the build recommended: the largest time win first, then the largest memory win, then the CA step's bounded gain. The developed-mix line is a candidate until a design shows where its time goes.*

*Re-ordered at the SPEC-110 ship (2026-11-30): the green ring for the other colour callers next, then the developed mix. The threaded sensor-geometry entries wait for onyx to ask (a new public API), and the harness line is tooling, taken when a thin ceiling next needs judging.*

*At the SPEC-113 and SPEC-114 design (2026-12-01): the two small lines taken before the threaded developed mix onyx asked for (its DEC-129 reply), in one design PR. The harness spec is built first, so the hoist's time ceilings are judged with its rounds.*

*At the stage close (2026-12-07): shipped. Eleven specs, every output identical; the costs are rolled up in the Stage-Level Reflection. SPEC-108's and SPEC-110's `cost.totals` are corrected to the sum of their four sessions (both had left out the ship session; the backlog lines above already carried the sums). SPEC-122's F-1 (the rounds start-path window), F-2 and F-3 are left for a later harness patch, the maintainer's call. Next for PROJ-006: frame the filter-presets stage, then the release stage.*

*At the SPEC-122 ship (2026-12-07): the harness edges, the one-pixel colour pins and the threaded develop's rustdoc and fuzz are done, every output unchanged. STAGE-041's backlog is drained: eleven specs shipped, none active, none pending (the threaded sensor-geometry line dropped). Next: the stage close, a separate cycle, which decides the open STAGE-041 signals, among them the start-path window (`worktree-path-length-biases-a-cross-binary-timing`, SPEC-122/F-1) and whether its padded-link fix becomes a harness patch. The stage stays active until that close.*

*At the SPEC-122 design (2026-12-06): the last candidate is at design, the [XS] harness line with SPEC-121's FU-1 (the rustdoc) and FU-2 (the threaded fuzz) folded in, the maintainer's choice; no DEC. Next: its build, verify and ship, then the stage close. The stage stays active.*

*At the SPEC-121 ship (2026-12-05): the threaded developed mix and mono develop are done, bit-identical at every thread count, so onyx's export paths can run on its own threads. No spec is active. Next: the [XS] harness line (with SPEC-121's FU-1 rustdoc sentence and FU-2 threaded fuzz equality, unless the maintainer sends those two as a small patch instead), then the stage close. The stage stays active.*

*At the SPEC-121 design (2026-12-04): the threaded developed and mono develop is at design, one spec for both as onyx asked (`DEC-102`). The [XS] harness line and the stage close follow it. The stage stays active.*

*At the SPEC-120 ship (2026-12-04): the mono develop's fused warp is done, so the warped mono develop and the developed mix both warp straight into `dst` through one framed warp, and the mono develop's scratch is `P` or `A`. No spec is active. Next: the threaded developed and mono develop (SPEC-121 candidate, onyx's DEC-129), which tiles the shape SPEC-120 left and carries its verify's two notes (the normalise before any warp band; crop-column bands under orientations 5 to 8); then the [XS] harness line; then the stage close. The stage stays active.*

*At the SPEC-120 design (2026-12-04): the maintainer took the mono develop's fused warp. The design found the held warped Leicas all in the `P + A` case, so the spec normalises the fixed plane copy in place as well; the threaded developed and mono develop (SPEC-121 candidate) comes after it and tiles its shape. The stage stays active.*

*At the SPEC-114 ship (2026-12-02): the colour warp's hoist is done, so every warped path (the mono develop, the developed mix and the colour develop) evaluates its geometry through `RadialMap`. Next: the threaded developed and mono develop (onyx's DEC-129, asked for, not urgent), the mono develop's fused warp if the maintainer agrees (onyx has no objection), and the [XS] line of harness edges, which now also carries SPEC-114's F-1 fixture and F-3 multi-pair runs. STAGE-042 (decoder correctness, framed in PR 422) can start. The stage stays active.*

*At the SPEC-113 ship (2026-12-01): the harness has its rounds mode, and SPEC-114 (at build) is next, judging its ceilings with it (`--rounds 5 --against` `main`'s binary, on a quiet machine). The threaded developed and mono develop (onyx's DEC-129) and the fused warp (the maintainer's call) stay as they were; the harness's two edges are a new [XS] line. The stage stays active.*

*At the SPEC-112 ship (2026-12-01): the developed mix is done. Two candidates wait for onyx to ask (the threaded developed mix and the threaded sensor-geometry entries, both new public API), the mono develop's fused warp waits on the maintainer (it shrinks a released `scratch_len`), and the colour warp's hoist and the harness line are small and can be taken next. The stage stays active.*

*After onyx's DEC-129 (2026-12-01): onyx asked for the threaded developed path, generic over `DevelopOptions` so the mono develop is threaded too, not urgent; the threaded sensor-geometry entries are dropped; onyx has no objection to the mono develop's fused warp, which stays the maintainer's call. Four candidates remain.*

*At the SPEC-111 ship (2026-11-30): the developed mix is next. The threaded sensor-geometry entries still wait for onyx to ask, and the harness line still waits for a thin ceiling; SPEC-111 judged its ceiling on alternating rounds instead.*

## Design Notes

- **Output-identical is the gate.** Each spec runs the corpus sweep (main against the
  branch, every entry) and must show no byte changed. A spec that cannot keep that is not
  an optimisation and leaves this stage.
- **Measure before and after with the same harness,** release build, same machine, best of
  N, with peak memory from the OS (not an allocator estimate). Record the machine.
  Judge a thin time ceiling on `just perf-bench --rounds N --against <main's perf-bench>`
  (SPEC-113, `DEC-091` items 7 to 9): alternating children per row, slow-mode children
  flagged and re-run, and each row's median ratio with its ranges and a digest gate.
  It starts both binaries from links of equal path length; anything timed by hand across
  two worktrees must do the same, since a path's length alone moved some rows about 5 %
  (signal `worktree-path-length-biases-a-cross-binary-timing`).
- **Numbers are local.** The `-PB` files never reach CI, so CI cannot gate time or memory.
  Where a spec needs a CI guard, use allocation counts or buffer sizes on synthetic files.
- **Order by the harness.** The backlog order above was set from the SPEC-107 baseline.
  A line a later measurement shows to be small can be dropped.
- SPEC-100 FU-2 (a hostile halo makes each strip develop the whole plane; bounded, no
  panic) is a candidate only if the harness shows it matters on a real file.

## Baseline

The SPEC-107 build's full run at the defaults (DEC-091), in `reports/perf/stage-041-baseline.toml`. Every later spec in this stage pre-registers its target as a ratio against a named row of that file.

- **Machine:** Mac16,8, Apple M4 Pro, 14 logical cores, 48 GiB, macOS 26.6.2, aarch64; rustc 1.99.1 (58cf8f9c3 2026-10-13) (Homebrew); built from `v0.2.7-40-g854bae6` (clean), release.
- **Command:** `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just perf-bench --out reports/perf/stage-041-baseline.toml --no-baseline`. One warm-up, then the best of 5; the threaded forms run at T = 8; the peak is the max RSS from `/usr/bin/time -l`. The sweep took 722 s on 2026-11-28. macOS's `mediaanalysisd` held about one core during it; nothing else was building or testing.
- **Columns:** best time in ms, peak RSS in MB (10^6 bytes), and for the colour, warp and mix entries the delta over the body's load child (read, parse, unpack). In each, delta minus dst minus scratch is the entry's own internal allocation.
- **Digests:** every `colour_u16`, `colour_f32` and `developed_mix` digest on the Q2, Q3 and SL3 equals `DEVELOPED_PINS`. Every threaded form equals its single-thread form and every scratch mix equals its mix, on all five colour bodies.

**Leica Q2** (`LEICA-Q2/L1000750.DNG`), load peak 185 MB:

- `unpack`: 10 ms, 185 MB
- `develop`: 727 ms, 468 MB
- `colour_u16`: 3,478 ms, 846 MB, delta 661 MB (dst 280)
- `colour_f32`: 3,423 ms, 1,126 MB, delta 941 MB (dst 561)
- `colour_u16_threaded`: 3,522 ms, 846 MB, delta 661 MB (dst 280)
- `colour_f32_threaded`: 3,288 ms, 1,126 MB, delta 941 MB (dst 561)
- `srgb_plane_u16`: 1,871 ms, 566 MB, delta 381 MB (dst 285)
- `srgb_plane_f32`: 1,783 ms, 851 MB, delta 666 MB (dst 569)
- `mix_plane`: 1,905 ms, 376 MB, delta 191 MB (dst 95)
- `developed_mix`: 2,691 ms, 468 MB, delta 283 MB (dst 93)
- `developed_mix_scratch`: 2,685 ms, 468 MB, delta 283 MB (dst 93, scratch 189)

**Leica Q3** (`LEICA-Q3-PB/leica_q3_01.dng`), load peak 214 MB:

- `unpack`: 285 ms, 214 MB
- `develop`: 944 ms, 577 MB
- `colour_u16`: 4,309 ms, 1,062 MB, delta 848 MB (dst 362)
- `colour_f32`: 4,405 ms, 1,424 MB, delta 1,210 MB (dst 724)
- `colour_u16_threaded`: 4,273 ms, 1,062 MB, delta 848 MB (dst 362)
- `colour_f32_threaded`: 4,275 ms, 1,424 MB, delta 1,210 MB (dst 724)
- `srgb_plane_u16`: 2,352 ms, 700 MB, delta 486 MB (dst 363)
- `srgb_plane_f32`: 2,252 ms, 1,063 MB, delta 849 MB (dst 726)
- `mix_plane`: 2,403 ms, 458 MB, delta 244 MB (dst 121)
- `developed_mix`: 3,418 ms, 577 MB, delta 363 MB (dst 121)
- `developed_mix_scratch`: 3,409 ms, 577 MB, delta 363 MB (dst 121, scratch 242)

**Leica SL3** (`LEICA-SL3-PB/leica_sl3_01.dng`), load peak 202 MB:

- `unpack`: 217 ms, 202 MB
- `develop`: 881 ms, 565 MB
- `colour_u16`: 4,305 ms, 1,050 MB, delta 848 MB (dst 362)
- `colour_f32`: 4,404 ms, 1,412 MB, delta 1,210 MB (dst 724)
- `colour_u16_threaded`: 4,308 ms, 1,050 MB, delta 848 MB (dst 362)
- `colour_f32_threaded`: 4,384 ms, 1,412 MB, delta 1,210 MB (dst 724)
- `srgb_plane_u16`: 2,416 ms, 688 MB, delta 486 MB (dst 363)
- `srgb_plane_f32`: 2,311 ms, 1,050 MB, delta 849 MB (dst 726)
- `mix_plane`: 2,468 ms, 446 MB, delta 244 MB (dst 121)
- `developed_mix`: 3,443 ms, 565 MB, delta 363 MB (dst 121)
- `developed_mix_scratch`: 3,433 ms, 565 MB, delta 363 MB (dst 121, scratch 242)

**Leica M11** (`LEICA-M11-PB/leica_m11_01.dng`), load peak 226 MB:

- `unpack`: 295 ms, 226 MB
- `develop`: 85 ms, 347 MB
- `colour_u16`: 1,019 ms, 710 MB, delta 483 MB (dst 362)
- `colour_f32`: 1,028 ms, 1,071 MB, delta 845 MB (dst 724)
- `colour_u16_threaded`: 141 ms, 712 MB, delta 485 MB (dst 362)
- `colour_f32_threaded`: 145 ms, 1,073 MB, delta 847 MB (dst 724)
- `srgb_plane_u16`: 955 ms, 710 MB, delta 484 MB (dst 363)
- `srgb_plane_f32`: 922 ms, 1,073 MB, delta 846 MB (dst 725)
- `mix_plane`: 995 ms, 469 MB, delta 242 MB (dst 121)
- `developed_mix`: 1,088 ms, 357 MB, delta 131 MB (dst 121)
- `developed_mix_scratch`: 1,090 ms, 357 MB, delta 131 MB (dst 121, scratch 10)

**Pixel 7 Pro** (`GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng`), load peak 38 MB:

- `unpack`: 51 ms, 38 MB
- `develop`: 340 ms, 106 MB
- `colour_u16`: 377 ms, 129 MB, delta 91 MB (dst 67)
- `colour_f32`: 382 ms, 196 MB, delta 158 MB (dst 135)
- `colour_u16_threaded`: 54 ms, 130 MB, delta 92 MB (dst 67)
- `colour_f32_threaded`: 55 ms, 197 MB, delta 159 MB (dst 135)
- `srgb_plane_u16`: 373 ms, 129 MB, delta 91 MB (dst 68)
- `srgb_plane_f32`: 366 ms, 197 MB, delta 159 MB (dst 136)
- `mix_plane`: 373 ms, 84 MB, delta 46 MB (dst 23)
- `developed_mix`: 556 ms, 107 MB, delta 68 MB (dst 22)
- `developed_mix_scratch`: 557 ms, 106 MB, delta 68 MB (dst 22, scratch 45)

**Leica Q2 Monochrom** (`LEICA-Q2-MONO/L1021223.DNG`), load peak 184 MB:

- `unpack`: 9 ms, 184 MB
- `develop`: 694 ms, 467 MB
- the other 9 entries are `n/a` (no colour filter array)

**What it shows for the backlog** (the orchestrator decides the order):

- On the warped bodies (Q2, Q3, SL3) the threaded colour forms equal the single-thread times (Q3 4,273 ms against 4,309 ms), because they fall back (DEC-088 item 2). On the unwarped M11 and Pixel, threading gives 7.2x and 6.9x. So FU-4, threading the warped gather, is the largest time win in reach: up to about 3.7 s of the Q3's 4.3 s, if it scaled as the M11 does.
- The Q3 colour delta less dst is 486 MB, within 0.4 % of the camera buffer plus green plane (484 MB). So FU-3, the camera ring, can remove up to about 360 MB of the 1,062 MB peak, and about 480 MB if the green plane goes too. The `f32` forms peak at 1,424 MB on the Q3, the largest figure in the file.
- The CA step (FU-8) sits inside `srgb_plane_*` and `mix_plane`. Those take 2.3 to 2.5 s on the Q3 and SL3, against 0.92 to 1.0 s on the M11, which has the same pixel count and no warp. The gap of about 1.4 s is an upper bound for what FU-8 can win.

## Dependencies

### Depends on
- STAGE-034 (shipped): the warped colour develop, the developed mix and the CA step.
- The held corpus under `IRRADIANCE_CORPUS_DIR`.

### Enables
- The release stage: publishing the mixer with its measured cost, lower where this stage
  wins.
- onyx's iPad export of 60 MP Leica files.

## Stage-Level Reflection

*Filled in at the close, 2026-12-07, from the eleven specs' reflections and the signals
ledger.*

- **Did we deliver the outcome in "What This Stage Is"?** Yes. The colour, warp and mixer
  paths are cheaper in time and memory, and no output value changed.
  - Against the Success Criteria:
    - The harness exists (SPEC-107, `just perf-bench`, DEC-091) and its baseline is recorded
      above. SPEC-113 added alternating rounds against another binary, and SPEC-122 the
      harness edges.
    - Every optimisation spec beat a target pre-registered at its design against a named
      row. From 2026-12-01 the targets were judged on rounds.
    - Every output stayed bit-identical. Each spec ran a main-versus-branch corpus sweep with
      no digest or refusal changed. No STAGE-041 spec moved `DEVELOP_VERSION` or
      `MONO_MIX_VERSION`. STAGE-042's SPEC-115 moved `DEVELOP_VERSION` to 9 between them,
      for its own pixel fix.
    - The single-thread scratch forms still allocate nothing. The threaded scratch form
      allocates band bookkeeping at two or more threads, as DEC-102 and DEC-060 §2 record.
  - Headline numbers on the Q3, against the baseline:
    - The warped colour develop (`colour_u16`): peak 1,062 to 592 MB (SPEC-109).
      Single-threaded about 4.3 s to 3.2 s (SPEC-114). At eight threads, 4.27 s to about
      0.61 s (SPEC-108), then 0.80x to 0.82x of that (SPEC-114).
    - The sensor-geometry planes: `srgb_plane_u16` and `mix_plane` about 2.35 to 2.40 s
      down to about 1.85 s (SPEC-110). `mix_plane` 458 to 337 MB (SPEC-111).
    - The developed mix: 3.4 s and 577 MB to about 2.2 s and 457 MB (SPEC-112). About 0.30 s
      at eight threads (SPEC-121).
    - The mono develop: 944 ms and 577 MB to about 400 ms and 456 MB (SPEC-112, SPEC-120).
      69 ms at eight threads (SPEC-121).
  - What shipped:
    - Additive public API: SPEC-121's three threaded entries.
    - Smaller `scratch_len`s: the developed mix's (SPEC-111, SPEC-112, both unreleased) and
      the mono develop's (SPEC-120, released, a CHANGELOG "Changed" entry for 0.3.0).
  - Nothing in `explicitly_does_not` shipped: no tiled decode, no GPU or SIMD path, no new
    dependency.
- **How many specs did it actually take?** Eleven against the frame's four outlines. One
  more candidate was dropped (the threaded sensor-geometry entries, not needed per onyx's
  DEC-129).
  - Specs: 756,611,268 tokens and $532.71 against 683M estimated (1.11x).
    - SPEC-107 36.1M/$28.26
    - SPEC-108 51.5M/$37.21
    - SPEC-109 85.1M/$60.53
    - SPEC-110 92.9M/$63.99
    - SPEC-111 74.1M/$51.50
    - SPEC-112 102.5M/$69.52
    - SPEC-113 34.7M/$26.43
    - SPEC-114 50.9M/$37.51
    - SPEC-120 78.4M/$53.80
    - SPEC-121 97.2M/$65.92
    - SPEC-122 53.2M/$38.04
  - Orchestration: 125,989,797 tokens and $140.06, from the six entries above:
    - The earlier orchestrator's STAGE-041 window: 78.7M/$96.32, a floor (two compactions).
    - SPEC-114's verify and ship, carried over from STAGE-042's close: 4.1M/$3.79.
    - The hand-over: 0.8M/$0.50 and 1.0M/$1.22.
    - The current orchestrator: 29.4M/$29.17, a floor.
    - This close: 12.0M/$9.06, a floor.
  - Stage total: 882,601,065 tokens and $672.77 (specs 756,611,268 / $532.71 plus
    orchestration 125,989,797 / $140.06; checked to add up).
  - The earlier orchestrator's window is priced high for its size ($96.32 for 78.7M). It
    paid 5.7M of 1-hour cache writes at 2x, much of them rebuilding context after
    compactions and long idle gaps.
  - SPEC-108's and SPEC-110's `cost.totals` read 48.5M/$34.37 and 87.6M/$59.48. Both had
    left out the ship session, though `session_count` said 4. This close corrected both to
    the sum of their four sessions. The backlog lines already carried the sums. This is a
    second and third instance of `spec-cost-totals-not-checked-against-sessions`.
- **How many outlines survived unchanged?** 4 of 4. The frame (PR 385) wrote four prose
  outlines in this file, not with `just frame-stage`.
  - The harness, the warped gather's threading, the camera-RGB ring and the CA step all
    shipped within their framed scope. The ring also took the green plane out, which the
    frame had left to the design.
  - The order changed: the baseline put threading ahead of the ring.
  - The CA step's framed "about 0.3 to 0.5 s" landed at about 0.5 s on the Q3.
  - The seven later specs were not framed ahead. Each came from a measurement or a
    reviewer: a design's Non-Goals, a verify's follow-up, or onyx's DEC-129. That is how
    the Design Notes said the backlog should grow.
- **What changed between starting and shipping?** The stage grew from four planned specs to
  eleven. Once the harness made costs visible, each fix exposed the next largest cost. Its
  last third followed onyx's export path (fused and threaded develop) rather than the
  baseline's list. Timing itself turned out to need engineering: rounds (SPEC-113), then
  equal-length links, and a start-path window remains (SPEC-122/F-1).
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - No AGENTS.md, template or constraint change landed at this close. Proposed for the
    maintainer, for `projects/_templates/spec.md`'s performance acceptance criteria:
    - Judge a time ceiling on `just perf-bench --rounds N --against` main's binary, never
      on one sweep. This is the fix left open when
      `single-perf-sweep-cannot-judge-a-thin-time-ceiling` was closed; seven specs used it
      without a mis-call.
    - Re-run in rounds any row over a single-sweep sanity bound before reporting it, and
      report both readings (`single-sweep-sanity-bound-trips-on-load`).
    - Record the 1-minute load per body instead of promising a quiet machine
      (`perf-rounds-ran-on-a-loaded-machine`, option 1).
    - Name a rounds reading's start-path length, and re-run an outlier from a second path
      length until the padded-link patch lands (`worktree-path-length-biases-a-cross-binary-timing`).
  - Proposed for the maintainer, for the design template's Distinguishing fixture
    paragraph (`a-designed-mutant-must-be-able-to-fail-on-its-fixture`, codified, with
    recurrences at SPEC-112 and SPEC-122):
    - Every guard on a size or step gets a fixture at size 1 and at the identity case.
    - Every quantity that passes through a rounding gets fixtures at each residue.
    - Every cheap pre-registered mutant is run against its fixture at design, or the claim
      is marked unrun.
  - The stage's recurring defect shape: a verify found what the design's fixtures could not
    reach.
    - SPEC-108: the halo at its bound.
    - SPEC-109: ill-conditioned warp coefficients (the textbook root formula), the first
      code bug a verify found in PROJ-006.
    - SPEC-111: the ring cap tied to the scratch.
    - SPEC-112: size-1 guards and halo parity.
    - SPEC-114: a one-pixel area.

    Seven of the eleven reflections say the worst defect was caught at the verify, one at
    the build and one at the design, and two say none. None escaped. The independent cold
    verify paid for itself on this stage.
- **Signals dispositioned at this close?** Every open or `watch` signal with
  `disposition_at: stage-close` was walked, and `last_touched` was bumped to 2026-12-07.
  - Accepted for the pre-release hygiene patch and moved to project-close:
    `spec-cost-totals-not-checked-against-sessions`. It is now at N=3 (SPEC-117, SPEC-108,
    SPEC-110). The cheap fix: `cost-audit` compares totals with the sum of the sessions. It
    joins `handback-sync-does-not-take-a-patch` and `fuzz-targets-without-a-ci-smoke-job`.
  - Moved to project-close, since no STAGE-041 spec follows and the proposals above are
    the maintainer's call:
    - `worktree-path-length-biases-a-cross-binary-timing` (a risk, N=2; the padded-link fix
      is SPEC-122/F-1).
    - `single-sweep-sanity-bound-trips-on-load` (N=1).
    - `perf-rounds-ran-on-a-loaded-machine` (N=1).
  - Stays `watch` at N=2 undershoots: `token-estimate-undershoots-corpus-probing-specs`.
    The eleven specs ran at 0.52x to 1.55x of their four-cycle estimates (1.11x overall),
    none several-fold. The undershoots were perf debugging and mutant work, not corpus
    probing.
  - Stays `watch` at N=1: `design-failing-tests-not-rustfmt-clean` (the fix held at
    SPEC-121 and SPEC-122) and `fuzz-ac-does-not-reach-the-new-entries` (closed in code by
    SPEC-122).
  - Stays `watch` at N=2 (SPEC-109 was the second instance):
    `closed-form-numeric-needs-extreme-magnitude-fixtures`.
  - Still `watch`, no new instance in STAGE-041 (13):
    - `a-fix-inherits-the-precondition-of-the-thing-it-fixes`
    - `probe-the-hard-assumption-at-frame-time`
    - `patent-check-named-algorithms-at-frame`
    - `saturating-as-cast-masks-explicit-clamp-in-quantize-tests`
    - `confirm-pr-head-advanced-before-treating-pushed-commit-as-merged`
    - `hostile-fixture-shadowed-by-an-earlier-guard`
    - `analytic-oracle-premise-must-survive-rounding`
    - `parallel-tests-share-a-global-counter`
    - `spec-must-carry-what-the-probe-number-depended-on`
    - `a-faster-test-lane-can-blind-tests-that-measure-the-compiler`
    - `red-first-covers-only-the-integration-suite`
    - `preflight-tool-lists-are-hand-written`
    - `fuzz-red-proof-copies-files-a-target-includes`
  - Stays `watch`, owned by STAGE-042's reading:
    `dng-validate-does-not-check-backward-version-against-opcodes`.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - SPEC-108, SPEC-109, SPEC-112 and SPEC-114's "name the fixture at the edge the code has"
    is promoted, as the template proposal above.
  - SPEC-110, SPEC-113 and SPEC-122's lessons about timing are promoted, as the perf AC
    proposal above:
    - judge on repeated runs;
    - control a cross-binary timing with a self-versus-copy run;
    - read the start path's length.
  - SPEC-107 and SPEC-109's "price a cycle by its messages, not its wall time" is local to
    estimating. It is recorded on the token-estimate signal and not codified.
  - SPEC-120 and SPEC-121's "write the caller's side of an unbounded parameter" and "say
    what happens to a function left without a caller" are N=1 each, below the bar.
  - Follow-ups left for the maintainer:
    - SPEC-122 F-1 (medium, harness): pad the rounds link folder by a varying amount each
      round. F-2 (rustdoc: one fewer thread than bands) and F-3 (fuzz: dst untouched on a
      refused scratch-threaded call) are nits that ride with it.
    - The pre-release hygiene patch: handback-sync taking PATCH ids, a fuzz smoke job, and
      now the cost-totals check.
