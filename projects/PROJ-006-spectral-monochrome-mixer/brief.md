---
# Maps to ContextCore project.* semantic conventions.
# A project is a bounded wave of work against the repo (the app).

project:
  id: PROJ-006
  status: active
  activity: design
  priority: medium
  target_ship: null

repo:
  id: irradiance

created_at: 2026-11-23
shipped_at: null

closed_reason: null

value:
  thesis: >
    A Leica shooter with a colour body (Q2/Q3, M10/M11, SL2/SL3) wants the same
    true-linear monochrome the Monochrom bodies give. A deterministic, bit-exact,
    clip-aware mixer from a colour Bayer DNG to irradiance's monochrome u16 plane lets
    onyx's Monochrom app open colour files in its mono darkroom with no second RAW
    library and no per-image tuning loop.
  beneficiaries:
    - "onyx (the Monochrom app) — colour Leica files become developable in its mono darkroom, not just inspectable"
    - "The maintainer — mono renders of his colour Leica files with named filter looks"
    - "crates.io users of irradiance — a permissive, spec-derived Bayer-to-mono path no other Rust RAW crate offers"
  success_signals:
    - "onyx develops a colour Leica DNG to mono through the public mixer API"
    - "The mixer output is bit-exact against an analytic oracle and byte-identical across platforms (DEC-002)"
    - "A clipped channel never darkens or tints a highlight: the renormalisation oracle shows a monotone ramp through clipping"
    - "Five filter presets ship as named weight sets, each ledgered as an approximation in docs/provenance-ledger.md"
    - "A crates.io release onyx can pin exactly, with semver-check reporting additions only"
    - "Every existing develop output is unchanged (no DEVELOP_VERSION bump for existing paths)"
  risks_to_thesis:
    - "Clip detection must happen on raw camera channels, but a linear working space mixes after the matrix, where a clipped channel has spread into all three; the clip rule may be harder than renormalisation"
    - "onyx puts PROJ-006 on its later horizon, after its Darkroom v1, so real use may come well after this ships"
    - "Without spectral sensitivity in a DNG, filter presets are approximations; a user who expects a true Wratten 25 response will be disappointed"
    - "The tier-B corpus has no colour Leica DNG (only Canon, Pixel and Nikon colour files); the bodies the thesis names are untested until one is added"
    - "Clip renormalisation can make a visible step where one channel clips and its neighbour does not; a smooth version may be needed and must stay deterministic"

value_realized:
  thesis_held: null
  signals_observed: []
  evidence: null
  notes: null

roadmap: []
---

# PROJ-006: Spectral monochrome mixer (Bayer → mono)

> **PROPOSED. Framed 2026-11-23 (PR 324); re-framed the same day from onyx's answers,
> with STAGE-031 framed.** The ID was reserved for this plan on 2026-11-21 when the DNG
> writer took PROJ-005 (`docs/future-plans.md`). Status stays `proposed` until jysf
> activates it.

## What This Project Is

A scene-linear monochrome formation for **colour** Bayer DNGs. irradiance already
develops a colour DNG to linear sRGB (demosaic, white balance, the colour matrix;
STAGE-007/008) and a Monochrom DNG to a monochrome `u16` plane (PROJ-001). This project
joins the two: a public primitive that takes a colour Bayer DNG to the same monochrome
plane shape the mono develop produces, by a weighted sum of the channels after white
balance, with fixed-point rational weights, deterministic clip-aware renormalisation,
and five named filter presets.

## Why Now

- **Unblocked.** The weights only mean something on white-balanced RGB, so the mixer
  waited on SPEC-033 (white balance + matrix) and SPEC-034 (illuminant interpolation).
  Both shipped. STAGE-027..029 then made the colour path refuse what it cannot honour,
  so a mixer built on it now inherits a hardened input contract.
- **A named consumer.** onyx's Monochrom app is Monochrom-first because the mono path was
  the finished one (its app design doc). Colour files open in its Inspect mode but cannot
  be developed. The mixer is the bridge that lets its darkroom take a colour Leica file.
- **The queue is clear.** irradiance 0.2.6 is published and STAGE-030 closed. PROJ-002 has
  only the ColorChecker oracle (STAGE-008, SPEC-035) open, which waits on a photograph.
  The writer (PROJ-005) runs in its own session and touches different files.

## Success Criteria

See `value.success_signals`. In short: a public mixer onyx calls, an analytic bit-exact
oracle, monotone highlights through clipping, five ledgered presets, and no change to any
existing output.

## Scope

### In scope
- **The working space, first.** Expected: a **linear working space** after the colour
  matrix, so one weight set means the same on every body (onyx prefers it; jysf leans the
  same way, 2026-11-23). Confirmed at SPEC-091 design as a DEC, with a test run on the
  held colour files (Canon 5D Mark III, Pixel 3a/4a/7 Pro, Nikon D300S; no colour Leica
  yet, see Dependencies). The alternative, white-balanced camera RGB, stays on the table
  only if the test run says so.
- **A public white-balanced linear RGB step** in front of the mixer, at sensor geometry
  (onyx's colour reference view, its own candidate mixes, its quality study).
- **The mixer, in two output shapes.** At sensor geometry (before crop, orientation and
  warp) for onyx's GPU viewport, carrying its own black and white levels; and developed,
  as an opt-in mix option on `develop_with_into` matching `output_dimensions_with`, so the
  mix goes through the existing geometry and onyx's warp parity check carries over.
  Weights-only API with rational fixed-point weights (DEC-018); validate-before-allocate,
  panic-free, fuzzed, threaded variants byte-identical to serial (DEC-002).
- **Clipping detected on the raw camera channels**, before white balance and any matrix
  (onyx's point), with a deterministic per-pixel rule that keeps highlights monotone. No
  spatial reconstruction.
- **Filter presets as named weight sets.** Yellow, Green, Orange, Red and Ortho (blue),
  each recorded in `docs/provenance-ledger.md` as an **approximation**, because a DNG
  carries no spectral sensitivity. onyx stores resolved weights, never preset names, so a
  later table change cannot alter an existing print.
- **A crates.io release**, additions only: no change to the output bits of any existing
  `develop_into`, `develop_with_into`, `develop_color_into`, `demosaic_into` or
  `unpack_into` call (onyx takes only exact-pinned crates.io releases, its DEC-031/072).
- **An oracle that can go red.** Analytic fixtures (known RGB in, exact mono out) plus, if
  the linear-space option wins, an identity: luminance weights must reproduce the Y of
  `to_srgb_linear_into`'s output to within rounding.

### Explicitly out of scope
- Spatial highlight reconstruction (an unbounded tuning loop; PROJ-002 already fences it).
- Per-image interactive editing and tone (`crustyimg-lab`, or the caller's tone layer).
- Spectral sensitivity measurement or per-camera spectral profiles.
- X-Trans or other non-Bayer mosaics (refused as the colour path refuses them today).
- Sony, Fuji and Hasselblad bodies (onyx: later).

### Decided at SPEC-092 design (2026-11-25)
- **No `irr` hook** for now: SPEC-093's developed mix is the natural thing to look at, and
  SPEC-092 pins the plane with golden digests. The fixed-point row, `τ` and the weights
  rule are `DEC-083`.

### Decided at SPEC-093 design (2026-11-26, `DEC-084` proposed)
- **The developed mix** is `DevelopOptions::mono_mix: Option<[Rational; 3]>`: the mono
  develop's warp, framing and orientation applied to SPEC-092's mixed plane, so onyx's
  export equals its viewport by construction. Mixed in 512-row strips into caller
  scratch; no version bump.
- **Open, for onyx and jysf:** the held Q2 Monochrom's `FixBadPixelsConstant` and
  `WarpRectilinear` are both mandatory. If colour Leica DNGs carry the same lists, every
  colour entry refuses them today, the developed mix included (it cannot apply
  `FixBadPixelsConstant` on a Bayer plane). To be measured on the first colour Leica
  file; SPEC-093 lists it as Open question 1.

## Stage Plan

Format: `- [status] STAGE-ID — one-line summary`

- [x] STAGE-031 (shipped on 2026-11-27) — Colour to mono: SPEC-091 the white-balanced linear RGB step + working-space DEC (DEC-079), SPEC-092 the mixer at sensor geometry + the fade near clip (DEC-083), SPEC-093 the developed mix on `develop_with_into` (DEC-084)
- [x] STAGE-034 (shipped on 2026-11-29) — Leica colour bodies reach the colour path: every onyx target body (Q2, Q3, SL3, M10, M11) reaches every colour and mixer entry, developed outputs included; SPEC-097 the M10 and M11 lossless-JPEG precision (DEC-085), SPEC-098 bad pixels on the CFA (DEC-086), SPEC-099 red and blue to green's geometry at sensor geometry (DEC-087), SPEC-100 the developed outputs (DEC-088)
- [x] STAGE-042 (shipped on 2026-12-04) — Decoder correctness from the 7f0b584 review: all six findings fixed or refused typed, no held file's decoded output changed; SPEC-115 restart intervals predict from the interval's first row (DEC-096, bumps `DEVELOP_VERSION` to 9), SPEC-116 packed rows pad per TIFF row (DEC-097), SPEC-117 the pre-1.1 category-16 convention (DEC-098), SPEC-118 the writer's versions cover mandatory opcodes (DEC-099), PATCH-005 the package check inspects its own archive, SPEC-119 reshaped lossless-JPEG strips decode in TIFF order and reshaped tiles are refused (DEC-100); reshaped-tile support is the Q2 follow-up (signal `reshaped-ljpeg-tile-support`, M to L)
- [x] STAGE-041 (shipped on 2026-12-07; framed in PR 385) — Performance and memory: a benchmark harness for time and peak memory per entry, then output-identical optimisations of the colour, warp and mixer paths. Eleven specs, every output identical: SPEC-107 the harness and baseline (DEC-091), SPEC-108 the threaded warped colour gather (DEC-092), SPEC-109 the camera-row and green rings (DEC-093), SPEC-110 the CA step (DEC-087 item 4), SPEC-111 the green ring for every colour caller (DEC-094), SPEC-112 the developed mix (DEC-095), SPEC-113 alternating rounds in the harness (DEC-091 items 7 to 9), SPEC-114 the colour warp's hoist (DEC-095 item 1), SPEC-120 the mono develop's fused warp (DEC-101), SPEC-121 the threaded developed mix and mono develop (DEC-102), SPEC-122 the harness edges, one-pixel colour pins and the threaded rustdoc and fuzz. On the Q3: the warped colour develop's peak 1,062 to 592 MB and its eight-thread time 4.3 s to about 0.5 s; the developed mix 3.4 s and 577 MB to about 2.2 s and 457 MB, 0.30 s at eight threads; the mono develop 944 ms to about 400 ms, 69 ms at eight threads. Stage cost 882.6M tokens / $672.77 (specs 756.6M / $532.71, orchestration 126.0M / $140.06, floors). Left for the maintainer: SPEC-122 F-1 (the rounds start-path window; a padded-link harness patch) with nits F-2 and F-3; the threaded sensor-geometry entries dropped
- [x] STAGE-043 (shipped on 2026-12-08; framed in PR 479) — Filter presets as named weight sets: SPEC-123 `color::FilterPreset`, five frozen non-negative weight sets on linear sRGB (Yellow, Green, Orange, Red, Ortho) from BT.709 luminance times an ideal filter's passed band, ledgered class 1 as approximations, pinned and recomputed by a synthetic oracle (DEC-103); SPEC-124 judged them with committed tier-B checks on the CC0 M10 and Q2 and by eye on the -PB Q3 and M11, with no finding and no weight moved. Every existing output unchanged. Stage cost 110.7M tokens / $83.23 (specs 76.8M / $58.80, orchestration 33.9M / $24.43, floors). Left for the maintainer: whether the Q2's mild Red sky (`DEC-103` item 5, the cost of non-negative weights) is acceptable for 0.3.0; Open Question 5 (the -PB-derived digests in `tests/leica_colour.rs`) goes to the release stage
- [x] STAGE-044 (shipped on 2026-12-08; framed in PR 489) — The 0.3.0 release: PATCH-008 moved every -PB-derived value out of `src/` and `tests/` into a generated local pin file and added `pb-guard` (with the three project-close signals); SPEC-125 prepped 0.3.0 (offline semver check 202 of 202 with default and all features, release notes naming every changed input and shrunk `scratch_len` since 0.2.7 under `DEVELOP_VERSION` 9, the package lanes), a cold verify approved it, and the maintainer tagged `v0.3.0` on `7ccb684` and published it to crates.io on 2026-12-09. Ships PROJ-006 only; the five presets frozen. Stage cost 152.5M tokens / $113.11 (specs and patch 115.0M / $81.82, orchestration 37.4M / $31.29, floors). Left for the maintainer: the clean-host `=0.3.0` build and the docs.rs check
- [ ] STAGE-045 (active; SPEC-126 designed in the design PR, DEC-104, HANDOFF-261) — A malformed optional opcode no longer stops the colour develop: the colour family (colour develop and its threaded and `f32` forms, the sensor-geometry and mixed planes, the developed mix) skips an optional `FixBadPixelsConstant`, `GainMap` or `WarpRectilinear` whose block cannot be read, as 0.2.7 did, and refuses a mandatory one and a broken list as before; the mono develop, `OpcodeList2` and the public parsers stay strict; no public API, no `DEVELOP_VERSION` bump; aimed at 0.3.1

**Count:** 6 shipped / 1 active / 0 pending (STAGE-045 active; irradiance 0.3.0 is on crates.io)

**Next (2026-12-10, at PATCH-010 and PATCH-011's ship):** the PROJ-006 code review ran against 0.3.0 and its six findings are fixed and archived: PATCH-010 (the four library findings: scratch sizing, radial warp planning, lossless-JPEG scan selectors, the `irr ifd` layer-0 line; patch PR 510, re-verify PR 513, and the first verify's HANDOFF-259 restored in the ship PR) and PATCH-011 (the semver gate's default features and the 0.3.0 offline baseline; PR 509, verify PR 511). Next is SPEC-126 (STAGE-045, designed 2026-12-09; DEC-104), which runs **before** the PROJ-006 close: the colour family skips a malformed optional opcode again, as 0.2.7 did (0.3.0 refused it), aimed at a 0.3.1 patch release. Its build, verify and ship are separate sessions, and the maintainer rules on its five Open Questions first (the design PR). The PROJ-006 close follows it and takes `colour-develop-could-skip-a-malformed-optional-opcode`, which SPEC-126 closes at its ship. Candidates after the close, not ranked: the negative-weights stage (Later, below);
PROJ-002's SPEC-035 ColorChecker oracle, waiting on the maintainer's shot of the chart;
reshaped-tile support (signal `reshaped-ljpeg-tile-support`), waiting for a Q2 file that
needs it.

With `v0.3.0` tagged, PROJ-007's SPEC-102 build merge is no longer held (STAGE-044 Open
Question 4 (a)); when it merges is the maintainer's call. SPEC-122/F-1's padded-link harness
patch, with F-2 and F-3, is still the maintainer's call. The maintainer's clean-host `=0.3.0`
build and docs.rs check are open (SPEC-125 Pre-Flight items 3 and 5).

### Later (planned after the release, not framed)

- **Negative weights, then a film-red preset** (the maintainer's answer to STAGE-044's
  Open Question 2, 2026-12-08). Its own stage after 0.3.0, in order:
  - a DEC amending `DEC-083` that relaxes the weight check to admit negative weights,
    with its proofs redone at the wider range;
  - onyx consulted (it said in 2026-11 that v1 does not need negative weights);
  - a film-red style preset as a new `FilterPreset` variant, and a judging pass.

  Additive per `DEC-083`: today's mixer refuses a negative weight, so no accepted call's
  output changes, and the five shipped presets keep their weights (`DEC-103`). No DEC,
  spec or stage is written for it yet.

## onyx's answers (2026-11-23)

The four framing questions went to onyx after PR 324. Its answers set this brief:
1. **Bodies:** Q3 and M11 first, then Q2 and M10, then SL2/SL3; Sony, Fuji and Hasselblad
   later. Confirmed by jysf 2026-11-23. Neither side holds a colour Leica frame yet.
2. **Controls:** both, but the API takes weights only; presets are named weight sets.
   onyx also asked for the white-balanced linear RGB plane as its own public step.
3. **Output shape:** two outputs, sensor geometry (with its own levels) for the viewport
   and developed (a mix option on `develop_with_into`) for export. Detect clipping on raw
   camera channels.
4. **Timing and delivery:** no rush (onyx's later horizon, after its Darkroom v1); must be
   an exact-pinnable crates.io release, additions only, no change to existing output bits.

onyx also prefers a linear working space and asked that the matrix step stay
fixed-point. Today's matrix is f64, rounded per operation and CI-proven byte-identical
across platforms; SPEC-091's design decides the new path's arithmetic, and the existing
colour output may not change. onyx's own request 7 (`docs/upstream/irradiance-requests.md`
in its repo) still describes a camera-RGB path and needs updating on its side.

## onyx's reply to the design (2026-11-25)

onyx accepted DEC-079 (linear sRGB, weights folded into the matrix), which it cites as
`irradiance/DEC-079`. It will use the unclamped f32 plane for candidate mixes and the
quality study; the u16 plane only feeds its colour reference view. Fixed-point in the
mixer only is enough, provided the row is built bit-identically everywhere, pinned per
test file and exposed. It accepted the fade of negative weights near clip in place of
drop-and-renormalise, on three conditions: no parameter, bit-identical to no fade when no
weight is negative, and the clip threshold documented exactly. It does not need a clip
mask; its overlays come from the raw CFA plane. New asks: the f32 plane bit-identical on
aarch64 and x86_64 with a golden digest, and a row-range (band) form for iPad memory
(about 720 MB for a 60 MP f32 plane). SPEC-091 took the plane's asks on 2026-11-25; the
mixer's are recorded in SPEC-092's outline. onyx will look for Q3 and M11 colour DNGs
before STAGE-032. Who supplies them is still open.

## onyx's reply to SPEC-092 (2026-11-26)

onyx accepted SPEC-092's design (the API shape, `τ = 0.875`, the fixed-point row) as
meeting its DEC-100, and `DEC-083` is accepted. One new ask, taken into SPEC-092 Design
§12: a `MONO_MIX_VERSION` constant beside the row, recorded in onyx's `.irr` recipe.
Negative weights stay refused (not needed for v1). Constant levels are enough and stay in
the documented contract. Near clipping (top ~6%), onyx's quality study judges
irradiance's mixer output, not its own f32 candidate mixes; if a candidate outside the
mixer wins, onyx would ask for the pre-white-balance camera plane or a per-pixel fade
factor then. Its clip overlay stays before `GainMap`s on purpose, and onyx documents the
disagreement with the fade on files that carry a `GainMap`.

## onyx's reply to SPEC-093 (2026-11-26)

onyx accepted SPEC-093's design (mixing before geometry, strip scratch), and `DEC-084` is
accepted. `black_levels` is ignored under the mix and documented, with no new error.
Optional warps are applied, and `mono_mix` composes with `warp_alpha` and `Framing`. On the
opcode blocker, onyx set two rules, now in STAGE-034's Design Notes: the sensor-geometry
planes leave a mandatory `WarpRectilinear` to the viewport, and `FixBadPixelsConstant` runs
before demosaic on every entry. Colour Q2, Q3, SL3, M10 and M11 DNGs are held as of
2026-11-26. The Q3, M11 and SL3 come from Photography Blog's review galleries with no
stated licence, so they stay in the local corpus only.

## Open question for onyx, from SPEC-097 (2026-11-27)

Since SPEC-097 the M10 and M11 unpack and reach every colour and mixer entry. An M10 frame
has samples above its `WhiteLevel`: 5.2% of the held frame's samples, up to 16383 against
15000, about 0.13 EV of raw headroom. They clip at white, as the DNG specification, the
SDK and LibRaw do, so that range is discarded in every irradiance output. **Does onyx want
highlight recovery from above `WhiteLevel`?** If it does, it is a later spec, by demand; no
spec is written until onyx asks (SPEC-097/FU-6).

**Answered 2026-11-28 (onyx's DEC-114): no.** Clip at `WhiteLevel`, as the SDK and LibRaw
do: above the declared white the data is not guaranteed linear, and recovery would be
highlight reconstruction, which PROJ-006 excludes. onyx's instruments read the raw plane
and report the margin above white as a measurement. No spec follows.

## Open questions for onyx, from SPEC-098's design (2026-11-27)

The Q2, Q3 and SL3 carry a mandatory `WarpRectilinear` with `N = 3`: one coefficient set
per colour plane, up to 1.3 px apart at the image corner (lateral chromatic aberration).
After SPEC-098 their linear and mixed planes reach the viewport unwarped, as onyx asked.
1. **Which set does the viewport apply?** Each plane with its own set before mixing, or
   one set over the mixed plane, and if so which? DEC-084 makes the developed mix equal the
   viewport, so this answer decides SPEC-099's developed mix.
2. **Does the viewport read the three sets from `OpcodeList3`'s bytes itself,** or does it
   need irradiance to expose them (today `parse_warp_rectilinear` returns the first set)?

**Answered 2026-11-28 (onyx's DEC-114).** (1) Split the warp: the sensor-geometry planes
resample red and blue to green's geometry (each set relative to green's, always, not
following `warp_alpha`), then one warp, green's set, goes over the mixed plane, in the
viewport at the user's alpha and in the developed mix at the same alpha. `N = 1` or
identical sets stay bit-identical to today. This amends onyx's rule 1. (2) Yes to an
accessor: the consumer's warp (green's set) and all `N` sets with their plane colours.
Monochrome files keep `parse_warp_rectilinear`. SPEC-099's outline carries the detail.

**Sent to onyx 2026-12-01, answered in onyx's DEC-129 below (FYI from SPEC-099, shipped
2026-11-28; SPEC-099/FU-10):** beyond green's image (`ρ > f_g(1)`, reached only at `warp_alpha < 1`)
the CA ratio is held at its rim value rather than extrapolated from the DNG polynomial,
which is undefined there (DEC-087 item 3). On the held files the difference is under
0.2 px at the sensor corner. No answer is needed; onyx may say if it prefers
extrapolation.

**Sent to onyx 2026-12-01, answered in onyx's DEC-129 below (FYI from SPEC-100, shipped
2026-11-28, and the STAGE-041 specs after it):**
- Every onyx target body (Q2, Q3, SL3, M10, M11) now reaches every colour and mixer
  entry: the sensor-geometry planes, the developed colour output and the developed mix.
- The developed colour output warps the camera triple before the matrix (DNG's stage
  order, the CA step then green's set) and takes no options: `warp_alpha` 1, the
  `DefaultCrop`, orientation applied; optional warps are still skipped (DEC-088 item 2).
  An options-taking colour entry would be a new, additive one.
- Peak memory on the Q3 (release, single thread): 1.06 GB for the colour develop and
  0.58 GB for the developed mix. Optimisations are recorded for a later stage
  (SPEC-100/FU-3 and FU-4).
- (SPEC-110, shipped 2026-11-30) Until a threaded sensor-geometry entry exists, tiling the
  `_rows_` forms across onyx's own threads gives about 0.13x to 0.15x of the single-thread
  time (Q3 `srgb_linear_plane_into` 2.40 s to 0.32 s at 8 threads), and the output is
  identical to the whole plane's (DEC-087 item 4).
- (SPEC-111, shipped 2026-11-30) The sensor-geometry planes, their `_rows_` forms and the
  unwarped colour develop no longer hold a full-size green plane: on the 60 MP bodies each
  peaks about 121 MB lower (Q3 `mix_plane` 458 to 337 MB, M11 `colour_u16` 710 to 589 MB),
  every output byte unchanged. The developed mix's `scratch_len` is smaller on a file
  without an applied warp (M11 5,025,472 samples to 114,432; DEC-094). Always size the
  scratch from `scratch_len` rather than keep a stored number: an old, larger buffer is
  refused with `DevelopScratchWrongLength`.
- (SPEC-112, shipped 2026-12-01) The warped developed mix, onyx's export path, is faster and
  lighter: the Q3 from about 2.85 s to 2.20 s and 577 to 457 MB (Q2 374 MB, SL3 445 MB,
  Pixel 7 Pro 84 MB, each about 0.79x of the STAGE-041 baseline peak), and the mono
  develop's warped rows run at about 0.65x; every output byte unchanged. `scratch_len` with
  the mix changes again (DEC-095): with an applied warp it is about `A` instead of `2A`
  (Q3 and SL3 120,992,768 samples to 60,877,824, Q2 94,527,488 to 47,600,576), and at
  `warp_alpha` 0 on the Q2, Q3 and SL3 (the bodies with a CA step) it grows by `4·aw`
  (33,568 or 38,144 samples); the M11 is unchanged. Size the scratch from `scratch_len`
  each time. There is still no threaded developed mix; it is a candidate if onyx asks
  (about 0.35 s on the Q3 at eight threads, estimated).

## onyx's reply to the STAGE-041 update (2026-12-01, onyx's DEC-129)

The update above went to onyx on 2026-12-01 with three questions. onyx confirmed that the
split warp and the accessor are what its DEC-114 asked for, and that output staying
identical through STAGE-041 carries its recipes and parity checks over unchanged.

- **Rim hold:** keep holding; do not extrapolate. The DNG polynomial is undefined past the
  rim and can fold over. Under 0.2 px at the corner is fine, and the hold does not touch
  onyx's GPU shader, since the CA step lives in irradiance's planes and the viewport
  applies only green's set. No change; SPEC-099/FU-10 is closed.
- **Developed colour output without options:** fine. onyx's colour reference view reads
  the sensor-geometry `u16` plane, and as-shot colour export is kept only if it is free.
  No options-taking colour entry is wanted.
1. **Threaded developed mix: yes, not urgent.** It should be generic over `DevelopOptions`,
   so `develop_with_into_threaded` covers the mono develop too (`mono_mix: None`); the export
   path is the same for both. Conditions:
   - the caller passes the thread count; no global pool;
   - output bit-identical for every thread count;
   - the scratch length comes from a `scratch_len` that takes the thread count.

   onyx would use it from its Darkroom export onwards, where batch export multiplies the
   2.2 s. This becomes a STAGE-041 spec.
2. **Threaded sensor-geometry entries: not needed.** Tiling the `_rows_` forms itself covers
   the viewport. The contract onyx relies on is that every strip is bit-identical to the
   whole plane (DEC-087 item 4); keep it. The candidate is dropped.
3. **Mono develop scratch change: no objection.** onyx sizes scratch from `scratch_len` on
   every call and never stores a size, so the fused-warp candidate may shrink the released
   mono develop's `scratch_len` (a CHANGELOG "Changed" entry). It remains the maintainer's
   call.

## Dependencies

### Depends on
- PROJ-002 STAGE-007 (demosaic) and STAGE-008's SPEC-033/034 (white balance, matrix,
  illuminant interpolation): shipped.
- PROJ-002 STAGE-027..029: the colour path's refusals, which the mixer inherits.
- **A colour Leica DNG in the tier-B corpus** (Q2/Q3, M10/M11 or SL2/SL3). The corpus has
  none today. STAGE-031 can build and prove the mixer on the Canon/Pixel/Nikon files, but
  STAGE-032's presets should not be judged until a Leica colour file is in.
- External input (not a dependency): onyx's answers, above.

### Enables
- onyx's Monochrom app developing colour Leica files in its mono darkroom.
- crustyimg black-and-white conversion from colour RAW.

## Project-Level Reflection

*Filled in at close.*

- **Did the thesis hold?** <yes | partly | no | too-early>
- **What changed between brief and reality?** <...>
- **What carries to the next project?** <...>
