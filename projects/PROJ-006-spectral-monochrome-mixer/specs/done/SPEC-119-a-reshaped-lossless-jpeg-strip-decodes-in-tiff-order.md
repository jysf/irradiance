---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-119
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
  stage: STAGE-042
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-100, DEC-047, DEC-056, DEC-096, DEC-051, DEC-016, DEC-009]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation, one-spec-per-pr, provenance-recorded-per-algorithm]
  related_specs: [SPEC-053, SPEC-058, SPEC-046, SPEC-074, SPEC-115, SPEC-116, SPEC-117, SPEC-118]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-042's <capability>". Optional; null is acceptable.
value_link: "a lossless-JPEG strip coded with a different width, length or component count, which DNG allows, decodes in TIFF order instead of being refused (STAGE-042 finding 6)"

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
  tokens_estimate: 60000000       # design 20M + build 18M + verify 14M + ship 8M (S: one call-site change and a check function in src/plane.rs, one new Error variant with Display and kind, docs, 9 new tests with hand-encoded literal frames, 7 moved assertions, a fuzz-hook invariant and 2 seeds, 6 mutants; STAGE-042's shipped specs took 48.6M to 68.0M)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 40807013
      estimated_usd: 26.11
      duration_minutes: 20
      recorded_at: 2026-12-03
      notes: "Design in a side session started by the PROJ-006 orchestrator. A hand T.81 lossless-JPEG encoder in a scratch Python script built 14 reshaped and matching frames in tiny LinearRaw DNGs. Adobe dng_validate 1.7.1 stage 1 was the oracle (it caught one encoder bug), read back by a separate script. A scratch probe crate ran them on main, on a one-call-site prototype and on a tile-guard mutant. The SDK reader and writer sources and the DNG 1.7.1 PDF were read for the rule. A 17-file corpus header walk of every SOF-3 frame. The prototype's full suite with the corpus set: 1,156 passed, the 4 pre-approved moves. Then DEC-100, this design, HANDOFF-240 and the build prompt. No repo source edited. A FLOOR measured just before the commit over transcript 8bc93e6f-3195-4a65-a35a-736fd9634e73.jsonl (113 unique message.ids, all claude-opus-5-5, no subagents): input 225 + cache-creation 263,906 (all 1-hour) + cache-read 24,310,686 + output 91,511, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, PR and CI wait come after; the ship re-sums the whole transcript. RE-SUMMED AT SHIP over the whole transcript (160 unique message.ids, all claude-opus-5-5, no subagents): input 333 + cache-creation 311,135 (all 1-hour) + cache-read 40,383,255 + output 112,290, same prices. The 24,666,328 floor above was taken before the commit; the rest is the commit, the PR and folding in the maintainer's Q1 to Q5 answers."
    - cycle: build
      handoff: HANDOFF-240
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 25199563
      estimated_usd: 16.8
      duration_minutes: 75
      recorded_at: 2026-12-04
      notes: "A FLOOR measured just before the handback commit over transcript 61eefdc8-919a-4fea-9545-4eb64e5ccd30.jsonl (93 unique message.ids, all claude-opus-5-5, no subagents): input 193 + cache-creation 235,746 (all 1-hour) + cache-read 20,989,412 + output 68,393, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit, the push and the CI wait come after; the ship re-sums the whole transcript. RE-SUMMED AT SHIP over the whole transcript, the handback commit and PR included (106 unique message.ids, all claude-opus-5-5, no subagents): input 223 + cache-creation 245,145 (all 1-hour) + cache-read 24,877,954 + output 76,241, same prices; HANDOFF-240 keeps the 21,293,744 floor it reported."
    - cycle: verify
      handoff: HANDOFF-241
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 13965168
      estimated_usd: 10.06
      duration_minutes: 55
      recorded_at: 2026-12-04
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 00215345-e358-4392-95a5-7e47cc385378.jsonl plus its one web-fetch subagent (62 unique message.ids, largest output_tokens each; claude-opus-5-5, the subagent claude-haiku-5-5, priced at Opus rates, a slight over-count): input 134 + cache-creation 185,758 (176,915 1-hour, 8,843 5-minute) + cache-read 10,469,875 + output 35,002, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x, 5-minute writes 1.25x. The commit, PR and CI wait come after; the ship re-sums the whole transcript. RE-SUMMED AT SHIP over the whole transcript plus the subagent (76 unique message.ids): input 166 + cache-creation 202,285 (193,442 1-hour, 8,843 5-minute) + cache-read 13,714,290 + output 48,427, same prices; HANDOFF-241 keeps the 10,690,769 floor it reported."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 7888643
      estimated_usd: 5.88
      duration_minutes: 45
      recorded_at: 2026-12-04
      notes: "Ship in a side session started by the PROJ-006 orchestrator: verify note N-2 fixed (the tile message test pins decodes to 32x8 and the 16x16 tile, red under V4 in a scratch copy, green on the real code); N-4 fixed (a reshaped second tile and reshaped partial final tiles, from the verify's probes, all 12 cases red with the tile check removed in a scratch copy, green on the real code); N-1, N-3, N-5 no action; the design, build and verify sessions re-summed over their whole transcripts; the full corpus suite (1,193 passed, 1 ignored, 17 of 17 files); the gates; the archive. A FLOOR measured before the commit over transcript 8048a95b-60b3-4879-b24b-6195f4ddd2f5.jsonl (53 unique message.ids, all claude-opus-5-5, no subagents): input 109 + cache-creation 140,574 (all 1-hour) + cache-read 7,723,382 + output 24,578, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, PR and CI wait come after."
  totals:
    tokens_total: 87860387
    estimated_usd: 58.85
    session_count: 4
shipped_at: 2026-12-04
---

# SPEC-119: a reshaped lossless-JPEG strip decodes in TIFF order

## Context

STAGE-042 (PROJ-006) fixes six findings from an external review of `main` at 7f0b584.
This spec is the last line of its backlog: finding 6, the review's item [5].

- **What is wrong.** `DEC-047` rule 1 binds a `Compression = 7` frame's SHAPE to its
  strip: `samples_per_line × components` must equal `ImageWidth`, and `lines` the
  strip's rows (`check_strip_shape`, `src/plane.rs:1970`, called for a strip at
  `:1798` and for a tile at `:1936`). A frame with the right number of samples in a
  different shape is refused with `LjpegPlaneShapeMismatch`. Today that is a typed
  refusal, never wrong output.
- **The standard.** DNG 1.7.1.0, the `Compression` tag, value 7: "For lossless JPEG,
  the internal width/length/components in the JPEG stream are not required to match
  the strip or tile's width/length/components. Only the total sample counts need to
  match. It is common for CFA images to be encoded with a different width, length or
  component count to allow the JPEG compression predictors to work across like
  colors."
- **Adobe's SDK 1.7.1** (read locally, class 4, nothing copied; the details are in
  `DEC-100`'s Context):
  - its reader checks only the sample count, and spools each decoded JPEG line into
    the strip or tile in raster order, so a reshaped frame lands in flat TIFF order;
  - its writer's `fakeChannels` makes `X × Nf` equal the tile width and keeps `Y` at
    the tile length, so Adobe never writes the reshaped case.
- **Why `DEC-047` refused it.** `DEC-047` called an equal-area transpose in a strip
  "a silently garbled plane". The probe below shows that the order irradiance wrote
  before `DEC-047` is the order DNG and the SDK specify. For strips, the guard turned
  a correct decode into a refusal.

### The reproduction (2026-12-03, `main` 9e059ab)

A scratch Python script (`spec-119-design-handframes.py.txt` in the notes folder)
encodes SOF-3 frames by hand from T.81: Annex H predictor 1, the H.1.2.1 boundary
rules, an initial prediction of 2^(P−1), Annex C canonical codes and F.1.2.1
difference coding. It uses one table with every category 5 bits long, P = 16, and
`H = V = 1`. It shares no code with the crate's `encode_scan`. Every strip or tile
sample is `1000 + 100 × row + col`, so any placement other than the flat one is
visible. Each frame codes that sequence in TIFF order, reshaped. The frames were
wrapped as tiny little-endian LinearRaw DNGs, 16-bit, `DNGVersion` 1.4.

A scratch crate (`spec-119-design-probe.rs.txt`) ran each file through the public
`validate`, `unpack_into`, and `units` plus `unpack_unit_into`. Results are in
`spec-119-design-repro-output.txt`.

| # | Plane, unit | Frame `X`, `Y`, `Nf` | Adobe `dng_validate` 1.7.1, stage 1 | `main` |
|---|---|---|---|---|
| C1 | 6 × 4, one strip | 6, 4, 1 (matches) | flat order | Ok, flat order |
| C2 | 6 × 4, one strip | 3, 4, 2 (matches) | flat order | Ok, flat order |
| R1 | 6 × 4, one strip | 12, 2, 1 (twice as wide, half as tall) | flat order | **`LjpegPlaneShapeMismatch` 12x2 vs 6x4** |
| R2 | 6 × 4, one strip | 6, 2, 2 (the finding's example: two components, twice as wide, half as tall) | flat order | **refused, 12x2 vs 6x4** |
| R3 | 6 × 4, one strip | 4, 6, 1 (`DEC-047`'s own "transpose") | flat order | **refused, 4x6 vs 6x4** |
| R4 | 6 × 4, one strip | 1, 12, 2 (narrow and tall) | flat order | **refused, 2x12 vs 6x4** |
| R5 | 6 × 4, one strip | 6, 2, 2, restart interval 6 (one JPEG line; a TIFF row is 3 MCUs) | flat order | **refused, 12x2 vs 6x4** |
| R6 | 6 × 5, `RowsPerStrip` 2, three strips | 12, 1, 1; then 6, 1, 2; then 3, 2, 1 (the final strip has 1 row) | flat order | **refused at strip 0, 12x1 vs 6x2** |
| T1 | 16 × 16, one tile | 8, 16, 2 (matches) | flat order | Ok, flat order |
| T2 | 16 × 16, one tile | 32, 8, 1 | flat order | **refused, 32x8 vs 16x16** |
| T3 | 16 × 16, one tile | 16, 8, 2 | flat order | **refused, 32x8 vs 16x16** |
| E1 | 6 × 4, one 16 × 16 tile (an edge tile; tile samples `1000 + 100 × row + col` in tile coordinates) | 32, 8, 1 | flat order | **refused, 32x8 vs 16x16** |
| X1 | 6 × 4, one strip | 5, 4, 1 (20 samples, not 24) | "File format is invalid" | `LjpegPlaneShapeMismatch` 5x4 vs 6x4 |

- `dng_validate`'s stage-1 TIFFs were read back by a separate script
  (`spec-119-design-readstage1.py.txt`; results in `spec-119-design-sdk.txt`). The SDK
  is a differently-built oracle, and it caught a bug in the first draft of the hand
  encoder: R5's first line after a restart was predicted from line 0. Once fixed, all
  fourteen files agree (the table, plus a matching-shape control for E1): the thirteen
  equal-count frames decode in flat TIFF order, and X1 is refused.
- The `display:` text on `main` says "strip frame ... the strip declares" for the
  tiles T2 and T3 too.
- **The test encoder.** `encode_scan` (behind `tests/support/tiff.rs`'s `lj92_strip`
  and `lj92_strip_components`) takes a sample slice, a width and a height. It knows
  nothing of strips, so it can produce a reshaped frame, and `DEC-047`'s own tests
  already do (a 4 × 6 frame in a 6 × 4 strip). But a reshaped frame's expected TIFF
  placement is a DNG fact, which `encode_scan` cannot supply. So the new tests use the
  hand-encoded frames above, committed as literal bytes, with hand-written expected
  planes.

### The prototype

A scratch copy of `main` (`spec-119-design-prototype.diff.txt`) replaced only the strip
call `check_strip_shape(&frame, sensor.width, span.rows)` at `:1798` with a count check
(`X × Nf × Y == ImageWidth × rows`, else the same `LjpegPlaneShapeMismatch`):

- R1 to R6 decode to exactly the SDK's order, through `unpack_into` and through
  `unpack_unit_into` unit by unit;
- C1, C2 and T1 are unchanged, X1 is still refused, and T2 and T3 are still refused
  (the tile call is untouched).
- A second copy with the tile call's check also removed (the mutant AC9 pre-registers)
  decodes E1 to `Ok` with the wrong samples: frame line `r` lands on plane row `r`, so
  plane row 1 holds tile row 2. The tile guard is what stops that.

No decoder code changes. The dense strip decode (`decode_parsed_into` into the strip's
own row band, `Window::dense`) already reconstructs in JPEG coordinates and writes JPEG
raster order, which is the strip's TIFF order. Restart intervals already count JPEG
rows (`DEC-096`).

The prototype's full suite, with the corpus set (`cargo test --profile corpus --all-features --no-fail-fast`, the `just test` profile), 1,156 passed, 4 failed, 1 ignored (`spec-119-design-prototype-suite.txt`). The four failures are exactly the strip refusals this spec moves (items 1 to 4 under "Moved assertions"). Every corpus checksum, tier B included, passed unchanged.

### Why tiles stay refused

A tile is reconstructed straight into the plane through `ljpeg::Window` (`SPEC-058`,
`DEC-056`). The window writes at the plane's stride and keeps only the visible prefix of
each frame row and the visible rows. Neighbours (`Ra`, `Rb`, `Rc`) are read back from
the plane at stride offsets. In a reshaped tile:
- JPEG line `r` is not tile row `r`, so the neighbours are elsewhere in the plane;
- an edge tile's padding samples, which later predictions need, are never stored.

Supporting it means a scratch buffer per tile, against `DEC-016` and the `*_alloc`
tests, or a per-sample index map in the decode's inner loop, which STAGE-041 tuned. No
held file, and no writer we can check, makes one. So the tile keeps `DEC-047`'s shape
binding. It is refused as **unsupported**, a valid layout irradiance does not decode,
and not as corrupt (`DEC-100` item 3, Q3).

### The corpus (`IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`)

A header walk of every IFD, including SubIFDs, in all 17 held files
(`spec-119-design-corpus-scan.py.txt`, output `spec-119-design-corpus.txt`). It reads
each `Compression = 7` strip's or tile's SOF-3 frame against its TIFF geometry. It does
not decode.

- **Nine files carry SOF-3 raw planes. All 582 frames (576 tiles and 6 strips) match their unit's shape, and
  none is reshaped.**
  - Google Pixel 3a, 4a and 7 Pro (HDR+): 192 tiles of 256 × 256 each, every frame
    `X` 128, `Y` 256, `Nf` 2, P 16.
  - Leica M Monochrom Typ 246 (5984 × 4000, `X` 2992, P 12), M10 (5984 × 3992, P 14),
    M11, Q3 and SL3 (9536 wide, P 14), and the Pentax K-3 III Monochrome DNG
    (6304 × 4224, P 14): one strip each, `Nf` 2, `X` half the width, `Y` the height.
- The Canon 5D Mark III (Adobe DNG Converter 9.8), the Nikon D300S (DNGLab 0.7.2), the
  M Monochrom (2012), the Q2 and the three Q2 Monochrom files store uncompressed raw.
  The `.PEF` is Pentax's own compression. Their `Compression = 7` IFDs are baseline
  JPEG previews (`PhotometricInterpretation` 6, no SOF-3).
- `-PB` files were read in place only. Nothing derived from them is committed.

### Real writers

- **Adobe DNG Converter and the SDK writer: no.** It never writes a reshaped frame. It
  keeps the line count and folds a CFA's repeat into components, `Nf` 2 or 4
  (`dng_image_writer.cpp`, around lines 8229 to 8260 and 5127 to 5136). The held Canon
  file, from Adobe DNG Converter 9.8, is uncompressed.
- **In-camera writers held here: no.** Google, Leica and Pentax use the matching shape
  above.
- **Others: not checked.** The SDK's comment shows Adobe's reason for the freedom:
  predictors working across like colours. Other converters or cameras may use it.
  Checking one would need a download (for example a DNG from a third-party converter
  or a camera not held here), which needs the user's OK (Q5). No other writer's
  behaviour is claimed here.

### Decision: support strips, keep tiles refused

- **Correctness risk: low.** The decode already reconstructs in JPEG coordinates. The
  change only stops refusing frames whose order was already right, and the SDK
  confirms that order on six reshaped strips. A count mismatch stays refused. The
  tile path, where support would be risky, is not touched beyond its error.
- **Size: S.** One strip call site and a small count-check function in
  `src/plane.rs`, one `Error` variant, docs, tests, a fuzz invariant.
- **Real files: none held, and no known writer.** The stage allows moving the finding
  out if no real file needs it. The design recommends not doing that for strips, since
  the cost is about one guard and refusing a file the standard calls valid is the
  defect. If the maintainer prefers the full refusal, Q1's second option keeps
  STAGE-042's sixth line as an XS documentation spec (the tile error reclassification
  and messages only), or drops it from the stage.

### `DEVELOP_VERSION` and CHANGELOG

- **No bump.** No held file changes (all nine SOF-3 planes match), and no input that
  decodes on `main` decodes differently. Only inputs that `main` refuses now decode, as
  with `DEC-047`'s own reasoning. `DEVELOP_VERSION` stays 9, SPEC-115's one bump for
  this stage (STAGE-042 Design Notes), still unreleased.
- **CHANGELOG `[Unreleased]`:**
  - "Fixed": a lossless-JPEG strip whose frame has a different width, length or
    component count but the right sample count now decodes, in TIFF order, as DNG
    1.7.1 and Adobe's reader do (`DEC-100`, amending `DEC-047`).
  - "Changed": such a tile frame is refused as `LjpegReshapedTileUnsupported`
    (`Unsupported`), no longer `LjpegPlaneShapeMismatch` (`Corrupt`). A caller that
    matched the old variant for tiles must add the new one.

### Open questions for the maintainer

The design recommends the first option in each. The build follows the answers recorded
here and in the timeline.

- **Q1. Support strips, or refuse everywhere?** Support reshaped strips and keep tiles
  refused (`DEC-100`)? Or keep the refusal everywhere and document it, which makes this
  an XS spec (or moves the finding out of the stage)? The design recommends supporting
  strips:
  - DNG 1.7.1 says only the sample counts need to match;
  - Adobe's reader decodes all six reshaped strips probed, in the order the
    prototype produces;
  - the change is one guard, and no held file changes.
- **Q2. Tiles: refuse, or support too?** Keep reshaped tiles refused? Or support them,
  which needs scratch memory or a new inner-loop index map, an M or L follow-up with
  its own perf check? The design recommends refusing now. If a real file ever shows
  up, it becomes a follow-up spec, not part of this stage.
- **Q3. The reshaped tile's error.** A new `Error::LjpegReshapedTileUnsupported {
  tile_width, tile_length, decoded_width, decoded_height }` (`ErrorKind::Unsupported`,
  the 85th variant, `Unsupported` 30)? Or keep `LjpegPlaneShapeMismatch` (`Corrupt`)
  for it and only reword its message? The design recommends the new variant: the
  layout is valid DNG, and `Corrupt` tells a caller the file is broken.
- **Q4. `LjpegPlaneShapeMismatch`'s message.** Reword its `Display` from "strip frame
  decodes to ..., but the strip declares ..." to name a strip or tile ("frame decodes
  to WxH ... but its strip or tile declares WxH, a different number of samples")?
  The design recommends yes, as the variant now means "the sample counts differ" for
  a strip.
- **Q5. More real files.** Do you want the design checked against files from other
  writers (a third-party converter or a camera not held here)? That needs a download,
  which needs your OK and a named source. The design does not need it: it only accepts
  what the standard and Adobe's reader already accept.

**Answered at design (2026-12-04):** the maintainer answered all five as the design
recommends ("yes to all five, I would consider the tiles support as a follow-up for
q2"). (Q1) Reshaped strips are supported: a strip binds its frame's sample count.
(Q2) Reshaped tiles stay refused in this spec; tile support is follow-up `FU-1` below and
the signal `reshaped-ljpeg-tile-support` in `guidance/signals.yaml`, to be picked up
after STAGE-042. SPEC-119's scope does not widen. (Q3) The reshaped tile is refused with
the new `Error::LjpegReshapedTileUnsupported` (`Unsupported`, the 85th variant).
(Q4) `LjpegPlaneShapeMismatch`'s `Display` is reworded to name a strip or tile. (Q5) No
downloads.

## Goal

A `Compression = 7` strip whose SOF-3 frame has the strip's sample count but a
different width, line count or component count decodes, with its samples in TIFF raster
order, as DNG 1.7.1 and Adobe's reader do. A frame whose count differs is still
refused. A reshaped tile is refused as unsupported, with a message that says so.

## Inputs

- **Files to read:**
  - `src/plane.rs`: `validate`'s docs (`:440-458`), `unpack_into`'s errors
    (`:540-600`), `unpack_unit_into`'s errors (`:1020-1036`), `decode_unit`
    (`:1722-1830`), `decode_tile_row`'s Compression-7 arm (`:1925-1953`),
    `check_strip_shape` (`:1956-1991`), and the unit tests near `:2380-2420`.
  - `src/ljpeg.rs`: `Frame` (`:217`), `Window` (`:1389`), `decode_parsed_window_into`'s
    doc (`:1908-1920`), `decode_parsed_into`.
  - `src/lib.rs`: the `__fuzz_ljpeg` docs and body (`:236-310`), the
    `LjpegPlaneShapeMismatch` variant (`:1145-1165`), its `Display` (`:1876-1888`) and
    `kind` (`:2164`).
  - `tests/ljpeg_shape_binding.rs`, `tests/plane_tiles.rs` (`:600-770`),
    `tests/plane_validate.rs` (`:470-510`, `:690-715`), `tests/error_kind.rs`,
    `tests/support/tiff.rs` (`compression7_dng_with_strip`, the tiled builder),
    `examples/fuzz-seeds.rs` (`:345-365`), `fuzz/fuzz_targets/ljpeg.rs`.
  - `DEC-100`, `DEC-047`, `DEC-056` §3, `DEC-096`, `DEC-051`, `DEC-016`, `DEC-009`.
- **External:** DNG 1.7.1.0, `Compression` value 7. The SDK reading and the
  `dng_validate` cross-check are done; do not repeat them in a test.

## Outputs

- **Files modified:**
  - `src/plane.rs`: S1 to S3 below, and the docs D1.
  - `src/lib.rs`: the new variant, its `Display` and `kind`; `LjpegPlaneShapeMismatch`'s
    docs and `Display` (Q4); the fuzz hook's invariant and docs (D2).
  - `src/ljpeg.rs`: the `decode_parsed_window_into` doc line naming the binding (D3).
  - `decisions/DEC-047-…md`: an amended-by-`DEC-100` line under rule 1.
  - `decisions/DEC-051-…md`: the new variant's row (Q3).
  - `decisions/DEC-100-…md`: `status: accepted` on the answers, `deciders` adding
    jysf; then `just decisions-index`.
  - `docs/provenance-ledger.md`: the SPEC-053 row (`:59`) and the SPEC-058 row (`:75`)
    get an amended-by-SPEC-119 clause; a new row for the strip count binding (class 1,
    DNG 1.7.1 `Compression`; the SDK read for behaviour, class 4, nothing copied).
  - `CHANGELOG.md` (`[Unreleased]`): the two entries above.
  - `tests/ljpeg_shape_binding.rs`, `tests/plane_tiles.rs`, `tests/plane_validate.rs`,
    `tests/error_kind.rs`: the moved assertions below.
  - `examples/fuzz-seeds.rs`: the transposed-frame seed's comment (it now decodes), and
    two new seeds (R2 and T2's bytes) regenerated into `fuzz/seeds/`.
- **Files created:**
  - `tests/ljpeg_reshaped_frames.rs`: the new tests, with the hand-encoded frames as
    literal byte arrays (`spec-119-design-fixtures-hex.txt` has every stream's hex).

### Site map (`main` 9e059ab)

- **S1** `src/plane.rs:1798`, the strip arm of `decode_unit`: call a new
  `check_strip_samples(&frame, sensor.width, span.rows)` in place of
  `check_strip_shape`. The comment above it (`:1786-1797`) is rewritten to say why the
  count is enough (`DEC-100` items 1 and 2).
- **S2** `src/plane.rs`, a new `pub(crate) fn check_strip_samples` beside
  `check_strip_shape`: `u64` products, `X × Nf × Y` against `width × rows`; on a
  difference, `LjpegPlaneShapeMismatch` with the same four fields as today.
- **S3** `src/plane.rs:1936`, the tile arm: keep `check_strip_shape`. When it fails and
  the two counts are equal, return `LjpegReshapedTileUnsupported` (Q3); otherwise the
  existing `LjpegPlaneShapeMismatch`. Order: shape check first, as today, so a
  clipped-size edge frame (`DEC-056` §3, a count mismatch) is unchanged.
- **D1** the docs at `:454`, `:567`, `:582`, `:1031` and `check_strip_shape`'s doc:
  a strip binds the count, a tile the shape.
- **D2** `src/lib.rs:236-285`: the hook runs both checks on every parsed header (see
  AC7).
- **D3** `src/ljpeg.rs:1915`: "The caller binds the frame's shape to the tile first".

## Acceptance Criteria

- **AC1. Reshaped strips decode in TIFF order.** R1 to R6, as hand-encoded literal
  frames in tiny DNGs built with `tests/support/tiff.rs`, decode through
  `unpack_into` to the hand-written plane `1000 + 100 × row + col`. Both container
  byte orders. R6 has three strips and a one-row final strip.
- **AC2. The unit API agrees.** R1 to R6 through `units` and `unpack_unit_into`, unit
  by unit, give the same plane as AC1.
- **AC3. A count mismatch is still refused, as before.** X1 is
  `LjpegPlaneShapeMismatch { expected_width: 6, expected_height: 4, decoded_width: 5,
  decoded_height: 4 }`; the existing `line_count_mismatch_is_a_shape_mismatch` (6 × 3
  in a 6 × 4 strip) and the in-crate `compression7_frame_dimension_mismatch_is_typed_error`
  stay as they are. A strip with the right count but too few bytes is still a
  decode-time typed error.
- **AC4. Matching shapes are unchanged.** C1, C2 and T1 decode to the hand plane; the
  corpus checks `corpus_comp7_files_still_bit_exact` and every tier-B `dnglab`
  checksum stay as pinned.
- **AC5. A reshaped tile is refused as unsupported.** T2 and T3 return
  `LjpegReshapedTileUnsupported { tile_width: 16, tile_length: 16, decoded_width: 32,
  decoded_height: 8 }`, `kind() == ErrorKind::Unsupported`, and the plane `dst` is
  untouched. `validate` still accepts both (it does not decode). A tile frame whose
  count differs (the existing clipped-size edge tests) stays `LjpegPlaneShapeMismatch`.
- **AC6. The messages say what happened.** `LjpegReshapedTileUnsupported`'s `Display`
  names both shapes ("32x8", "16x16") and says the tile is reshaped and unsupported.
  `LjpegPlaneShapeMismatch`'s `Display` names both shapes and no longer says only
  "strip" (Q4).
- **AC7. The fuzz hook's invariant.** On every parsed header: the frame's own shape
  passes both checks; for a non-square frame, its transpose passes the strip check and
  the tile check refuses it with `LjpegReshapedTileUnsupported`; a shape one line
  shorter is refused by both with `LjpegPlaneShapeMismatch`; and a `decode_into` `Ok`
  still returns the parsed frame. Two new seeds: R2's DNG for the plane target and
  T2's DNG for the plane target.
- **AC8. The classification table.** `tests/error_kind.rs` covers the 85th variant as
  `Unsupported`, and `DEC-051` has its row.
- **AC9. The red-proof.** The staged-copy red-proof in `tests/ljpeg_shape_binding.rs`
  (`DEC-009`, control first) proves the tile guard: on the honest tree a reshaped
  EDGE tile (a 6 × 4 plane in one 16 × 16 tile coded 32 × 8) is refused; with the
  tile shape condition forced false, the same input decodes `Ok` with samples in the
  wrong places (frame line `r` written to plane row `r`). That is the silent wrong
  output the tile guard exists to stop.

## Failing Tests

All in the new `tests/ljpeg_reshaped_frames.rs`, except where named. The frames are
literal byte arrays taken from `spec-119-design-fixtures-hex.txt`, with a comment per
array giving `X`, `Y`, `Nf`, the restart interval and "hand-encoded from T.81 Annex H,
not by `encode_scan`". The expected planes are written as the formula `1000 + 100 ×
row + col` in a 3-line helper, with a comment that it is the hand-chosen input, not a
decoder output.

- **`reshaped_strips_decode_in_tiff_order`:** AC1. On `main`, R1 fails with
  `LjpegPlaneShapeMismatch { 6, 4, 12, 2 }`.
- **`reshaped_strips_decode_unit_by_unit`:** AC2. On `main`, the first unit of R1 fails
  the same way.
- **`a_restart_interval_counts_jpeg_lines`:** R5 through both routes (AC1, AC2). On
  `main`, refused.
- **`a_short_final_strip_may_be_reshaped`:** R6 (AC1, AC2). On `main`, refused at
  strip 0.
- **`a_sample_count_mismatch_is_still_refused`:** AC3. Green on `main` (a control).
- **`matching_frames_are_unchanged`:** AC4, C1, C2, T1. Green on `main` (a control).
- **`a_reshaped_tile_is_refused_as_unsupported`:** AC5. On `main`, it fails: the error
  is `LjpegPlaneShapeMismatch`, `Corrupt`.
- **`reshaped_tile_display_says_unsupported`** and the reworded
  `shape_mismatch_display_names_both_shapes`: AC6. On `main`, the first does not
  compile (no variant), so record it red by its failing compile; the second's new
  needle fails.
- **`tile_guard_red_proof`** (in `tests/ljpeg_shape_binding.rs`): AC9. On `main`, the
  honest-tree control fails (the error is not the new variant), so it is red; after the
  fix the control passes and the mutant decodes `Ok`.

Record each on `main` before S1 to S3 land, in the handback.

### Rule-clause map (`DEC-100` → test → where right and wrong differ)

| Clause | Test and the distinguishing point |
|---|---|
| item 1: a strip binds the count | R1 to R4 refused on `main`, decoded after; X1 refused both |
| item 1: the final strip's rows are the remainder | R6's third strip (1 row, frame 3 × 2) |
| item 2: reconstruct in JPEG coordinates | R5: a restart every JPEG line; a TIFF-row restart would desync at MCU 3 |
| item 2: the `Nf = 2` interleave is the frame's | R2, R4, R5 (`Nf` 2, `X × Nf` ≠ width) |
| item 2: TIFF raster order | every R: the hand plane is row-major `1000 + 100 × row + col` |
| item 3: a tile keeps the shape binding | T2, T3 refused; AC9's mutant decodes an edge tile wrong |
| item 3: unsupported, not corrupt | AC5's `kind()` |
| item 3: a tile count mismatch is unchanged | the existing clipped-size edge tests |
| item 4: messages | AC6 |

### Pre-registered mutants (each in a scratch copy, never on the branch)

- **M1** S1 reverted to `check_strip_shape` (the old rule): AC1, AC2 and the R tests go
  red.
- **M2** the count check drops `Nf` (`X × Y` against `width × rows`): R2, R4, R5 red.
- **M3** the count check compares only `X × Nf` to the width: R1 to R6 red.
- **M4** the count check uses the sensor height instead of the strip's rows: R6 red.
- **M5** S3 uses the count check for tiles: AC5 and AC9's honest control red.
- **M6** S3 always returns `LjpegPlaneShapeMismatch`: AC5's variant and kind red.

### Moved assertions

Pre-approved. Items 1 to 4 are the prototype's four failures; 5 to 7 follow from the
new variant and the reworded message (Q3 and Q4, both answered yes). Nothing else may
move.

1. `tests/ljpeg_shape_binding.rs` `equal_area_transposed_frame_is_rejected` (`:83`):
   the 4 × 6 frame in a 6 × 4 strip now decodes. Rename it
   `equal_count_transposed_strip_decodes` and assert `Ok` equal to its input samples,
   both byte orders. Its comment says this is an `encode_scan` round trip, and that the
   independent proof of the placement is `tests/ljpeg_reshaped_frames.rs`.
2. Same file, `nf2_effective_width_is_twice_samples_per_line` (`:180`): its second
   half (an `Nf = 2` frame 4 wide by 6 lines in a 6 × 4 strip) now decodes. Keep the
   first half; the second asserts `Ok` equal to the input, as in item 1.
3. Same file, `shape_red_proof` (`:521`) and `SHAPE_GUARD` (`:366`): the honest-tree
   control fails, because the strip transpose now decodes. It becomes AC9's
   `tile_guard_red_proof`: the needle is the tile guard (S3), the fixture E1, and the
   honest prefix the new variant's `Display`. The `DEC-009` control-first structure
   and `red_proof` helper stay.
4. `tests/plane_validate.rs` `compression7_valid_plane_validates_then_unpacks`, the
   SPEC-053 transpose block (`:697-715`): `validate` is still `Some(24)`; `unpack_into`
   is now `Ok` equal to the input samples. Its comment changes to `DEC-100`.
5. `tests/plane_tiles.rs` `tile_frame_shape_is_bound_to_the_tile` (`:613`): the 8 × 4
   tiles coded 4 × 8 (equal count) now return `LjpegReshapedTileUnsupported` with the
   same four numbers (8, 4, 4, 8). Its comment names `DEC-100` item 3.
6. `tests/error_kind.rs`: a row for `LjpegReshapedTileUnsupported`, `Unsupported`;
   the parsed-variant count `84` (`:546`) becomes `85`, and its message names
   `DEC-100`. The `LjpegPlaneShapeMismatch` row stays `Corrupt`.
7. `tests/ljpeg_shape_binding.rs` `shape_mismatch_display_names_both_shapes`
   (`:135`): keeps its two needles and adds the Q4 wording (for example "strip or
   tile").

The in-crate unit test `compression7_frame_dimension_mismatch_is_typed_error`
(`src/plane.rs:2380`), `line_count_mismatch_is_a_shape_mismatch`,
`clipped_size_edge_frame_is_refused`, `validate_and_unpack_agree_on_mutated_layouts` and
`corpus_comp7_files_still_bit_exact` must NOT move: they are count mismatches or
matching shapes. The fuzz seed `compression7-transposed-frame` keeps its bytes; only its
comment changes (it now decodes).

### Claims about existing code (all at `main` 9e059ab)

- The strip arm decodes into the strip's own contiguous row band with
  `decode_parsed_into` (`src/plane.rs:1808`), the dense window, after `parse_headers`
  once (`SPEC-074`).
- `decode_parsed_into` checks `out.len() == X × Nf × Y` (`LjpegPlaneWrongLength`), so a
  count mismatch could never write out of bounds even without S2. S2 keeps the earlier,
  clearer error.
- The first-row rule counts samples in the interval against the frame's width
  (`reconstruct_window`, `src/ljpeg.rs:1591-1690`), and `parse_headers` accepts only
  whole-JPEG-row intervals (`DEC-096`).
- `validate` never decodes, so it accepts every R, T and X case today and after.
- No other code reads a strip frame's shape: the writer (`src/dng/write.rs`) writes no
  SOF-3 raw, and `irr` decodes through `unpack_into`.

## Non-Goals

- Supporting reshaped tiles (Q2; follow-up `FU-1`).
- Subsampled components (`H` or `V` ≠ 1), `Nf` above 2, or `SubTileBlockSize`. Those
  stay refused as today.
- Any change to a matching frame's decode, or to the decoder's inner loops.
- Any other STAGE-042 finding, the release, or any PROJ-007 or PROJ-008 file.

## Notes for the Implementer

- Order of work:
  1. the new tests, recording each red on `main`;
  2. S1 to S3;
  3. the moved assertions, exactly as listed;
  4. the fuzz invariant and seeds;
  5. the docs, `DEC-047`'s line, `DEC-051`'s row, the ledger and the CHANGELOG.
- Keep the check allocation-free and panic-free: `u64` products, no `as` casts.
- The literal frames are the oracle's input. Do not regenerate them with
  `encode_scan`, and do not compute an expected plane by decoding.
- No `-PB` file, nor any byte derived from one, goes into a fixture.
- The `dng_validate` cross-check is done. Do not add it to any test or CI job.

---

## Follow-ups

Raised at design (`FU-1`) and in HANDOFF-241 (verify), numbered as the verify
numbered them. Nothing in the shipped code is open.

| ID | Finding | Disposition |
|---|---|---|
| `FU-1` | Design (Q2): a reshaped lossless-JPEG tile, valid DNG and decoded by Adobe's reader in flat TIFF order, stays refused as `LjpegReshapedTileUnsupported`. Supporting it means reconstructing each tile in JPEG coordinates and placing the samples through the tile window, including an edge tile's padding, which needs a scratch buffer per tile (against `DEC-016` and the `*_alloc` tests, or a caller-owned scratch API) or a per-sample index map in the decode's inner loop (a STAGE-041 perf check). Expected size M to L. No held file and no checked writer needs it | `deferred` — maintainer, 2026-12-04: a follow-up after STAGE-042, not part of SPEC-119; tracked as the signal `reshaped-ljpeg-tile-support` (`guidance/signals.yaml`). Trigger: a real file with a reshaped tile, or a request from a consumer |
| `N-1` | Approval: the strip change is right against Adobe's SDK reader and the verify's own T.81 decoder; the tile refusal holds for full, edge, partial final and later tiles | `no action` — an approval, not a finding |
| `N-2` | `reshaped_tile_display_says_unsupported` checked that "32x8" and "16x16" both appear, not which is which, so V4 (the two shapes swapped in the message) was caught only by `tile_guard_red_proof`'s message prefix | `fixed` — the fast test's needles are now "decodes to 32x8" and "the 16x16 tile". Under V4 in a scratch copy it fails ("decodes to 32x8" missing from "... decodes to 16x16 ..., the 32x8 tile's ..."; 9 passed, 1 failed); green on the real code |
| `N-3` | The verify could not re-read the DNG 1.7.1.0 PDF (Adobe refuses automated fetches); the `Compression` 7 quote is the design's, and the behaviour was checked in the SDK 1.7.1 reader source | `no action` — the rule rests on two independent checks (the design's PDF quote and the verify's SDK source read), which agree; no local PDF copy is needed to ship |
| `N-4` | No build test put a reshaped tile anywhere but as the only tile | `fixed` — `tests/ljpeg_reshaped_frames.rs` `a_reshaped_second_tile_is_refused` (a 32 x 16 plane, [T1, T2] and [T1, T3]) and `a_reshaped_partial_final_tile_is_refused` (20 x 5 [T1, T2] and [T1, T3]; 20 x 20 with only the bottom-right tile reshaped, and with only the top-right one), both byte orders, both decode paths, expecting `LjpegReshapedTileUnsupported { 16, 16, 32, 8 }`. With the tile check replaced by the strip's sample-count check in a scratch copy, both tests fail and a per-case probe shows all 12 cases red; on the real code all 12 pass |
| `N-5` | The fuzz hook's new invariant was not re-fuzzed by the verify | `no action` — the build's 600 s `fuzz-ljpeg` and `fuzz-plane` runs (13.9M and 15.2M runs, no crash) and CI's fuzz job cover it, and the ship changes no `src/` |

## Reflection

1. **What would I do differently next time?**
   — Write a message test's needles as the phrase around each number, not the
   number alone, whenever a message carries two values of the same form (two
   sizes here). Both sizes appearing proves nothing about which is which, and V4
   lived until the red-proof's prefix caught it. And put a tile-level rule's
   cases in every tile position (later, partial final) from the start, not only
   the only tile; the ship added them in a few lines from the verify's probes.

2. **Does any template, constraint, or decision need updating?**
   — No. DEC-100 (amending DEC-047) holds as accepted. FU-1 stays the open signal
   `reshaped-ljpeg-tile-support` for the STAGE-042 close to dispose of.

3. **Is there a follow-up spec I should write now before I forget?**
   — Not now. Reshaped-tile support (FU-1, size M to L) is wanted after
   STAGE-042, not inside it; the stage close decides where it lands.

4. **Where was the worst defect caught?** — design
   *(R5's hand frame, the oracle's input, was first encoded with its post-restart
   line predicted from line 0; `dng_validate` caught it at design. No code defect
   reached verify; the verify's notes were test gaps, closed here.)*

5. **What can a user do now that they couldn't before?** — Before, a
   `Compression 7` strip whose lossless-JPEG frame held the strip's sample count in
   another shape (DNG 1.7.1 allows it, and Adobe's reader decodes it) was refused
   as corrupt. After, it decodes in TIFF raster order, matching `dng_validate` on
   all 14 hand-encoded frames, and a reshaped tile is refused as unsupported with
   its own error instead of as corrupt; no held corpus file's output changed.
