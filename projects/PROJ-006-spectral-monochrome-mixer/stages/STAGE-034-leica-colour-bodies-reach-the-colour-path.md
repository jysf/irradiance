---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-034                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-006                      # parent project
repo:
  id: irradiance

created_at: 2026-11-26
shipped_at: 2026-11-29

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "the mixer works on the Leica colour bodies onyx targets, not only on the Canon, Nikon and Pixel files it was built on"
  delivers:
    - "A Leica M10 and M11 colour DNG (14-bit lossless JPEG in a 16-bit BitsPerSample) unpacks, bit-identical to dng_validate's stage 1 (SPEC-097, DEC-085)"
    - "A Leica Q2, Q3 and SL3 colour DNG (mandatory FixBadPixelsConstant and a three-plane WarpRectilinear) gives the linear plane and the mixed plane, bad photosites filled on the CFA (SPEC-098, DEC-086)"
    - "Those planes have red and blue resampled to green's geometry, and opcode::sensor_geometry_warp names the one warp the consumer applies (SPEC-099, DEC-087)"
    - "The developed colour output and the developed mix apply the CA step then green's warp on those files (SPEC-100, DEC-088)"
    - "Confirmed at close (2026-11-29): every onyx target body (Leica Q2, Q3, SL3, M10, M11) reaches every colour and mixer entry, developed outputs included, with no output changed for any file that developed before"
  explicitly_does_not:
    - "filter presets (a later PROJ-006 stage)"
    - "spatial highlight reconstruction"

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
# STAGE_ORCH_COST_GRANDFATHERED by name rather than inventing a figure.
orchestration_cost:
  sessions:
    - tokens_total: 43318675
      estimated_usd: 35.51
      recorded_at: 2026-11-29
      notes: "FLOOR. The PROJ-006 orchestrator session, transcript 72d7e11e-3540-4b4a-aa95-e6918d07d862.jsonl, only the messages after 2026-11-27T06:00Z (STAGE-031's entry counted up to then), measured to 2026-11-29T00:35Z while the session was still running (239 unique message.ids, deduped by message.id, claude-opus-5-5, no subagents, priced at 5 / 25 USD per million with cache reads 0.1x and 1-hour writes 2x): input 662 + cache-creation 1,135,694 + cache-read 42,057,381 + output 124,938. Covers SPEC-098's frame (PR 365), dispatching and recording every cycle of SPEC-097 to SPEC-100, relaying onyx's DEC-114 answers, and the start of STAGE-041's framing, which is not split out. STAGE-034's own frame (PR 357, merged 2026-11-26T20:18Z) sits in STAGE-031's entry. The four design transcripts 871eb085, 43876ef9, ddeb3c1e and c67dc3fa are in their specs' costs and are not counted here."
    - tokens_total: 1208504
      estimated_usd: 1.06
      recorded_at: 2026-11-29
      notes: "The 'Find Leica Q3 and M11 sample DNGs' session, transcript 30266aa6-955b-4622-9024-bd7eb495ff3d.jsonl, whole, started 2026-11-26T19:48:59Z from the orchestrator (deduped by message.id). Main loop claude-sonnet-5-5, 9 message.ids at 3 / 15 USD per million with cache reads 0.1x and 1-hour writes 2x: input 20 + cache-creation 65,619 + cache-read 821,242 + output 5,607 = 892,488 tokens, $0.72. Four claude-haiku-5-5 subagents, 11 message.ids at 1 / 5 USD per million with 5-minute writes 1.25x: input 26 + cache-creation 172,155 + cache-read 123,091 + output 20,744 = 316,016 tokens, $0.33. It found the Q3, SL3 and M11 files this stage is pinned to."
    - tokens_total: 4342885
      estimated_usd: 3.85
      recorded_at: 2026-11-29
      notes: "FLOOR. This close, transcript 7d2809e8-cfb0-4d8e-a852-96284ed9dcd7.jsonl, taken before the commit (33 unique message.ids, deduped by message.id, claude-opus-5-5, no subagents, priced at 5 / 25 USD per million with cache reads 0.1x and 1-hour writes 2x): input 66 + cache-creation 111,895 + cache-read 4,205,807 + output 25,117. The commit, push and CI watch come after it."
                                    # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-034: Leica colour bodies reach the colour path

## What This Stage Is

The colour DNGs from onyx's Leica bodies get through irradiance's decode and colour
path, so SPEC-091's linear plane, SPEC-092's mixer and SPEC-093's developed mix run on them
instead of refusing. It is driven by real files: each spec fixes one refusal a held Leica
file shows.

## Why Now

On 2026-11-26 the first colour Leica files were probed (raw.pixls.us, CC0):
- **Leica Q2** (`LEICA-Q2/L1000750.DNG`) unpacks. The colour develop and the mixer then
  refuse it with `UnsupportedRequiredOpcode { list: 1, id: 4 }`: its OpcodeList1
  `FixBadPixelsConstant` and OpcodeList3 `WarpRectilinear` are both mandatory, the same as
  the held Q2 Monochrom.
- **Leica M10** (`LEICA-M10/f5381888.dng`) fails at unpack with `LjpegPrecisionMismatch
  { precision: 14, bits_per_sample: 16 }`. Adobe's `dng_validate` accepts it.

The same day three current bodies were probed, using camera-original DNGs from Photography
Blog's review galleries. Their firmware `Software` tags are camera versions, not Adobe's.
They have no stated licence, so they are kept in the local corpus only and never committed:
- **Q3** (`LEICA-Q3-PB/leica_q3_01.dng`, 9536×6344, 14-bit `Compression = 7`) and **SL3**
  (`LEICA-SL3-PB/leica_sl3_01.dng`, same geometry): both unpack, then refuse exactly as
  the Q2 does. Their OpcodeList1 `FixBadPixelsConstant` and OpcodeList3 `WarpRectilinear`
  are both mandatory.
- **M11** (`LEICA-M11-PB/leica_m11_01.dng`, 9536×6336, 60 MP): fails at unpack exactly as
  the M10 does (`precision: 14, bits_per_sample: 16`). It has no opcode lists. Adobe's
  `dng_validate` accepts it, with only string-termination warnings on metadata.

So **every onyx target body is refused today**, and these two refusals are the whole list
on the held files. SPEC-097 covers the M10 and M11; SPEC-098 covers the Q2, Q3 and SL3.
This stage has to ship before the mixer's crates.io release.

## Success Criteria

- The held Q2, Q3, SL3, M10 and M11 colour files produce a linear plane and a mixed plane,
  with no refusal.
- No output changes for any file that develops today.
- Every newly held Leica colour file is probed, and any new refusal gets a spec here.

## Scope

### In scope
- Lossless-JPEG precision below `BitsPerSample` (SPEC-097).
- Mandatory `FixBadPixelsConstant` on the CFA and mandatory `WarpRectilinear` for the
  colour entries. At sensor geometry the warp is the consumer's; the developed mix applies
  it, so design decides what each entry does with it.

### Explicitly out of scope
- Filter presets and their Leica fixtures (a later PROJ-006 stage).
- Patent-encumbered or non-DNG Leica formats.

## Spec Backlog

Format: `- [status] SPEC-ID (cycle) — one-line summary`

- [x] SPEC-097 (shipped on 2026-11-27, PR 364; 65.0M / $45.23, est. 18M) — [S] accept a lossless-JPEG precision below `BitsPerSample` (the M10 and M11 files) (DEC-085 accepted; design PR 361, build PR 362, verify PR 363)
- [x] SPEC-098 (shipped on 2026-11-28, PR 370; 119.1M / $81.51, est. 22M) — [M, actual L] mandatory `FixBadPixelsConstant` on the CFA on every colour entry (four nearest same-colour photosites), and `WarpRectilinear` passed through at sensor geometry (the Q2, Q3 and SL3 files; DEC-086 accepted; design PR 366, build PR 367, verify PR 368)
- [x] SPEC-099 (shipped on 2026-11-28, PR 375; 102.2M / $70.79, est. 100M) — [M, actual L] the per-plane `WarpRectilinear` at sensor geometry (`N = 3`): red and blue resampled to green's geometry on the six sensor-geometry entries, and `opcode::sensor_geometry_warp` naming the consumer's warp (green's set) and every set with its colour (DEC-087 accepted; split at design, the developed outputs moved to SPEC-100; design PR 372, build PR 373, verify PR 374)
- [x] SPEC-100 (shipped on 2026-11-28, PR 381; 107.8M / $74.30, est. 125M) — [L, actual L] the per-plane warp on the developed colour output and the developed mix: the CA step then green's warp, on the camera triple before the matrix for the colour develop (a mandatory warp only; optional ones still skipped) and over the CA-corrected mixed plane at `warp_alpha` and `Framing` for the developed mix (whatever the flags); DEC-088 accepted; design PR 376, build PR 377, verify PR 379

**Count:** 4 shipped / 0 active / 0 pending. **Closed 2026-11-29** (this close PR; the maintainer merges it).

## Design Notes

- **onyx's rules for the opcode spec (its SPEC-093 reply, 2026-11-26):**
  - **Warp at sensor geometry is the consumer's job.** SPEC-091's planes and
    `mono_mix_plane_*` are onyx's viewport input, and the viewport applies the warp itself on
    the GPU (its DEC-036, DEC-063), as it does for the unpacked mono plane. So these entries
    must **not** refuse a mandatory `WarpRectilinear`, and must document that the consumer
    applies it. Only the developed outputs (`develop_color_into` and the developed mix)
    apply the warp, or refuse when they cannot.
    **Amended by onyx on 2026-11-28 (its DEC-114, for SPEC-099):** on a per-plane warp
    (`N = 3`) these entries do resample red and blue to green's geometry, always, and only
    green's set is left to the consumer. See SPEC-099's Context.
  - **`FixBadPixelsConstant` runs before demosaic, everywhere.** A bad photosite left in
    the CFA spreads into its neighbours through demosaic. So apply it on the CFA before
    demosaic in the sensor-geometry planes and in the developed mix alike, which keeps
    export equal to the viewport. Fill each bad photosite from neighbours of the same
    colour.
  - These change output only for files that are refused today.

- Each spec is pinned to a held file and checked against `dng_validate` where possible.
- **SPEC-097's design (2026-11-27):** with the precision check relaxed, the M10 and M11
  decode bit-identical to `dng_validate`'s stage 1, dnglab and LibRaw, and reach every
  colour and mixer entry with `Ok`. Neither has opcode lists, so after SPEC-097 the only
  refusals left on held files are the Q2, Q3 and SL3 mandatory opcodes.
- Files that develop today must not change, so `DEVELOP_VERSION` is unchanged unless a
  spec says why.
- **SPEC-097 shipped (2026-11-27).** The M10 and M11 unpack bit-identical to
  `dng_validate`'s stage 1 and dnglab, and reach every colour and mixer entry with `Ok`.
  The only refusals left on held files are the Q2, Q3 and SL3 mandatory opcodes, which the
  next spec takes. onyx is asked in the PROJ-006 brief whether it wants highlight recovery
  above the M10's `WhiteLevel`; that is not a spec here.
- **SPEC-098's design (2026-11-27), split in two.** The three files' warps have `N = 3`
  (one set per colour plane, up to 1.3 px apart at the corner), which the developed
  outputs cannot apply without a camera-RGB intermediate and onyx's answer on the
  developed mix (DEC-084 warps the mixed plane once). So SPEC-098 is the bad-pixel fix
  on every colour entry plus the sensor-geometry pass-through (a new
  `DevelopPath::SensorGeometry`), which meets this stage's success criterion, and
  SPEC-099 is the developed warp. The fix fills each bad photosite from its four nearest
  same-colour photosites, colour from `CFAPattern`; `BayerPhase` is not used, because the
  Adobe SDK reads its parity opposite to the specification (shown on the SL3's 27,651
  bad photosites, all outside the crop). Only the SL3 has bad photosites; the Q2 and Q3
  have none. No file that develops today changes.
- **SPEC-098 shipped (2026-11-28).** The Q2, Q3 and SL3 now give the linear plane and
  the mixed plane (`srgb_linear_plane_*`, `mono_mix_plane_*` and their rows forms) with
  no refusal, so with SPEC-097 every held colour Leica file meets this stage's first
  success criterion; no file that developed before changes output. The developed colour
  and the developed mix still refuse the three files' mandatory `N = 3` warp
  (`UnsupportedRequiredOpcode { list: 3, id: 1 }`). **The stage stays active** for
  SPEC-099, which waits on onyx's two warp questions in the PROJ-006 brief and is not
  designed until they are answered.
- **SPEC-099's design (2026-11-28), split in two.** onyx's DEC-114 splits the three-plane
  warp: at sensor geometry red and blue are resampled to green's geometry (lateral CA, up
  to 1.66 px on the held files), and green's set is the one warp the consumer applies.
  SPEC-099 is that CA step on the six sensor-geometry entries plus the accessor
  (`opcode::sensor_geometry_warp`), DEC-087; SPEC-100 is the developed colour and the
  developed mix. Measured against `dng_validate -3` (camera RGB), the CA step then green's
  warp registers red and blue to the SDK within 0.042 px of a green-only baseline, and
  0.41–2.2 px off without it. The developed outputs keep refusing until SPEC-100.
- **SPEC-099 shipped (2026-11-28).** The Q2, Q3 and SL3 planes (`srgb_linear_plane_*`,
  `mono_mix_plane_*` and their rows forms) are chromatic-aberration corrected, and
  `opcode::sensor_geometry_warp` names green's set as the one warp the consumer applies.
  The three pre-registered `u16` digests matched on the build's first run; the verify's
  corpus sweep (16 DNGs, three entries) changed only those three files. The CA step takes
  the Q3's `srgb_linear_plane_into` from 0.96 s to 2.27 s, mostly inherent (SPEC-099/FU-8,
  optional). **The stage stays active** for SPEC-100, the developed colour output and the
  developed mix.
- **SPEC-100's design (2026-11-28), not split (L).** One rule for both developed outputs:
  the CA step at sensor geometry (DEC-087), then green's set `W` (`consumer()`). The
  colour develop warps the camera triple before the matrix (DNG's stage order): warping
  the clamped `u16` sRGB plane instead moves up to 35,260 codes at clipped edges. It
  applies a mandatory first warp only, takes no options and keeps skipping optional warps,
  so the Pixel 3a and 7 Pro are unchanged. The developed mix applies the first warp
  whatever its flags (onyx's binding), the CA ring inside each strip and in caller
  scratch. Against `dng_validate -3` in camera RGB red and blue register within 0.042 px
  of the green-only baseline (at least 0.406 px off without the CA step); the mix within
  0.056 px. No version moves (the developed mix is unreleased). DEC-088 proposed.
- **SPEC-100 shipped (2026-11-28).** The Q2, Q3 and SL3 now give a developed colour output
  and a developed mix. All 21 pre-registered digests matched on the build's first run; the
  verify's sweep (16 DNGs, 14 entries) changed only those three files' pixels (the Q2
  Monochrom's colour-entry refusal is now `NotAColorFilterArray`). On the Q3 the colour
  develop takes 4.2 s at 1.06 GB peak and the mix 3.4 s at 0.58 GB. Two optimisations are
  recorded, not specced (SPEC-100/FU-3 a camera-RGB ring, about 300 MB less on the Q3;
  FU-4 threading the warped colour gather). **SPEC-100 was the stage's last spec: the
  stage is ready to close.**
- **Orchestration cost at this stage's close:** SPEC-097's design transcript
  (`871eb085`) is counted in SPEC-097's own cost, so it must not be counted again here.
  The orchestrator's entry starts after 2026-11-27T06:00Z (STAGE-031 counted up to then),
  and the `leica-dng-search` transcript (`30266aa6`) belongs to this stage. SPEC-098's
  design transcript (`43876ef9`) is likewise counted in SPEC-098's own cost, at its ship,
  SPEC-099's (`ddeb3c1e`) in SPEC-099's, and SPEC-100's (`c67dc3fa`) in SPEC-100's.

## Dependencies

### Depends on
- STAGE-031 (SPEC-091, SPEC-092) for the colour entries these files must reach.
- External: none outstanding. Q3, SL3 and M11 colour DNGs are held locally from Photography
  Blog (2026-11-26), never committed; the Q2 and M10 are CC0 from raw.pixls.us.

### Enables
- The PROJ-006 presets stage (judged on a colour Leica file) and the release.

## Stage-Level Reflection

*Filled in at the close, 2026-11-29, from the four specs' reflections (Prompt 1d).*

- **Did we deliver the outcome in "What This Stage Is"?** Yes. Every onyx target body
  (Leica Q2, Q3, SL3, M10, M11) now reaches every colour and mixer entry, the developed
  outputs included: the M10 and M11 unpack bit-identical to `dng_validate`'s stage 1 and
  dnglab (SPEC-097, DEC-085); the Q2, Q3 and SL3 give the linear and mixed planes with bad
  photosites filled on the CFA (SPEC-098, DEC-086), red and blue resampled to green's
  geometry and the consumer's one warp named by `opcode::sensor_geometry_warp` (SPEC-099,
  DEC-087), and a developed colour output and developed mix that apply the CA step then
  green's warp (SPEC-100, DEC-088). Against the Success Criteria: all five held files
  produce a linear plane and a mixed plane with no refusal; no output changed for any file
  that developed before (SPEC-098 compared 3,377 results, SPEC-099 16 DNGs on three
  entries, SPEC-100 16 DNGs on 14 entries; the only moved refusal is the Q2 Monochrom's,
  now `NotAColorFilterArray`, in the CHANGELOG); every held Leica colour file was probed
  and each refusal got a spec. Against the SDK in camera RGB, red and blue register within
  0.042 px of the green-only baseline and the mix within 0.056 px. Each `value_link`
  delivered what it claimed (SPEC-099's said the developed outputs followed in SPEC-100,
  and they did), and nothing in `explicitly_does_not` shipped.
- **How many specs did it actually take?** 4 against 2 framed. 394.0M tokens and $271.83
  across the four specs' four cycles each (65.0M, 119.1M, 102.2M, 107.8M) against 265M
  estimated (18M, 22M, 100M, 125M), plus the orchestration recorded above (48.9M, $40.42,
  two entries floors), so 442.9M and $312.25 for the stage. The two undershoots were estimates sized like a build alone;
  the two estimates that summed all four cycles landed within 3 and 14 percent.
- **How many outlines survived unchanged?** 1 of 2 (SPEC-097 framed in PR 357, SPEC-098
  in PR 365). SPEC-097's held to ship. SPEC-098's ("mandatory `FixBadPixelsConstant` and
  `WarpRectilinear` on the colour entries") was split at design, because the three files'
  warps carry one set per plane (`N = 3`), and the warp half split again at SPEC-099's
  design after onyx's DEC-114, into the sensor-geometry CA step (SPEC-099) and the
  developed outputs (SPEC-100).
- **What changed between starting and shipping?** The frame read which opcodes were
  mandatory but not that the warp has three planes, so one opcode spec became three, and
  onyx's DEC-114 moved the CA correction for red and blue from the consumer into irradiance.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - No AGENTS.md or constraint change, and no template change landed at this close.
  - Proposed for the maintainer, `projects/_templates/spec.md` Failing Tests: an order
    clause ("refuses X before Y", a check's rank) gets one mutant per earlier rank, not only
    the adjacent one. SPEC-099's verify found four of its five gaps in item 5's order and
    SPEC-100's verify found the per-plane checks moved ahead of the levels and `OpcodeList1`.
    STAGE-031's tightening already names "an order word"; this sharpens it.
  - Proposed for the maintainer, the design template's `tokens_estimate`: the sum of four
    per-cycle guesses, each naming its corpus runs. Not codified: its signal is at N=2.
- **Signals dispositioned at this close?** (Prompt 1d step 7) All 16 open or `watch`
  stage-close lessons were walked, and `last_touched` bumped to 2026-11-29.
  - New instance, stays `watch`: `probe-the-hard-assumption-at-frame-time` (N=1 to N=2;
    the frame did not parse the warp's plane count, and the stage grew from 2 framed specs
    to 4).
  - Stays `watch` at N=2 undershoots, remedy held twice:
    `token-estimate-undershoots-corpus-probing-specs` (SPEC-099 and SPEC-100 are
    counter-instances; the four-cycle sum is proposed above, not codified).
  - Codified, recurrence recorded: `every-rule-clause-maps-to-a-reachable-test` (SPEC-099's
    and SPEC-100's order gaps, the proposal above). `a-designed-mutant-must-be-able-to-fail-on-its-fixture`
    (SPEC-098, and SPEC-100's equal (2, 2) `ActiveArea` offsets) and
    `a-changed-formula-lists-every-assertion-it-moves` (SPEC-097) took their evidence at
    their ships.
  - Still `watch`, no new instance: `a-fix-inherits-the-precondition-of-the-thing-it-fixes`,
    `patent-check-named-algorithms-at-frame`, `saturating-as-cast-masks-explicit-clamp-in-quantize-tests`,
    `unexercised-sof3-paths-garble-silently` (SPEC-097 relaxed the precision check only; the
    Leica frames carry no DRI and no subsampling), `confirm-pr-head-advanced-before-treating-pushed-commit-as-merged`,
    `hostile-fixture-shadowed-by-an-earlier-guard` (N=2), `closed-form-numeric-needs-extreme-magnitude-fixtures`,
    `analytic-oracle-premise-must-survive-rounding` (N=2; SPEC-099's libm-dependent `hypot`
    mutant stays under its FU-5, as its ship ruled), `parallel-tests-share-a-global-counter`,
    `spec-must-carry-what-the-probe-number-depended-on`, `a-faster-test-lane-can-blind-tests-that-measure-the-compiler`,
    `red-first-covers-only-the-integration-suite` (N=2), `preflight-tool-lists-are-hand-written`
    and `fuzz-red-proof-copies-files-a-target-includes`.
  - Project-close signals with new evidence (not decided here): `named-tests-can-pass-vacuously`
    (SPEC-097/FU-3) and `fuzz-targets-without-a-ci-smoke-job` (SPEC-097/FU-4).
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - SPEC-097's "match the Tier-A fixtures to the real files' frame layout" is the codified
    `probe-the-decode-input-not-just-the-container` applied late, not a new lesson.
  - Follow-ups for the project: the performance work (SPEC-099/FU-8, the CA step's cost;
    SPEC-100/FU-3, a camera-RGB ring, about 300 MB less on the Q3; SPEC-100/FU-4, threading
    the warped colour gather) goes to the performance and memory stage being framed
    (STAGE-041 in the brief). The `demosaic` fuzz CI hygiene patch should still land before
    the PROJ-006 release, and onyx's answer on highlight recovery above the M10's
    `WhiteLevel` decides whether that becomes a spec.
