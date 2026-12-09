---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-100
  type: decision
  confidence: 0.85                   # the rule is DNG 1.7.1's text and Adobe's reader's; 11 hand frames probed with dng_validate 1.7.1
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

created_at: 2026-12-03
supersedes: null
superseded_by: null
status: accepted                   # SPEC-119 build, 2026-12-04: the maintainer answered Q1 to Q5 as the design recommends

deciders: [claude, jysf]

affected_scope:
  - src/plane.rs
  - src/lib.rs
  - tests/**
  - fuzz/**

tags:
  - ljpeg
  - compression-7
  - shape-binding
  - sof3
  - correctness
  - stage-042
---

# DEC-100: A lossless-JPEG strip binds its frame's sample count, not its shape, and a reshaped tile frame is refused as unsupported

## Decision

This amends `DEC-047` rule 1, the shape binding. It does not change `DEC-047` rule 2
(the `H = V = 1` sampling check), nor `DEC-056` §3's refusal of a clipped-size edge
tile.

1. **A strip binds the sample count.** For a `Compression = 7` strip, the SOF-3
   frame's sample count `X × Nf × Y` must equal the strip's, `ImageWidth ×
   rows_in_strip` (the final strip's rows are the remainder). The frame's width and
   line count may differ from the strip's. A count mismatch is still
   `Error::LjpegPlaneShapeMismatch` (`Corrupt`), unchanged.
2. **The samples land in TIFF order.** The frame is reconstructed in its own JPEG
   coordinates: predictors, the first-row and first-column rules, restart intervals
   (whole JPEG rows, `DEC-096`) and the `Nf = 2` column interleave all use the
   frame's `X`, `Nf` and `Y`. The decoded samples, in JPEG raster order (each line's
   `X` MCUs of `Nf` interleaved samples), are then the strip's samples in TIFF raster
   order. The strip path already decodes densely into the strip's own contiguous row
   band (`decode_unit`, `Window::dense`), so this is the order it writes. Rule 1 only
   stops refusing the frames for which that order was already right.
3. **A tile keeps the shape binding.** A tile's frame must still be `TileWidth` wide
   (`X × Nf`) and `TileLength` lines (`DEC-047` for tiles, `DEC-056` §3). A tile frame
   with the right sample count but a different shape is a valid DNG layout that
   irradiance does not decode. It is refused with a new
   `Error::LjpegReshapedTileUnsupported` (`ErrorKind::Unsupported`), the 85th
   variant, instead of `LjpegPlaneShapeMismatch` (`Corrupt`). A tile frame whose count
   differs stays `LjpegPlaneShapeMismatch`. *(SPEC-119 Q3, answered 2026-12-04: the
   new variant. Q2: reshaped tiles stay refused; their support is SPEC-119's follow-up
   FU-1.)*
4. **The message names strip or tile.** `LjpegPlaneShapeMismatch`'s `Display` stops
   saying "strip" when the unit is a tile: it says "strip or tile", or the build
   threads the unit kind into the text without changing the variant's fields.

## Context

An external review of `main` at 7f0b584 (STAGE-042 finding 6, the review's [5])
reported that `DEC-047` refuses a frame whose shape differs from its strip's or tile's
even when the sample counts match, which DNG allows.

**The standard.** DNG 1.7.1.0, the `Compression` tag, value 7: "For lossless JPEG,
the internal width/length/components in the JPEG stream are not required to match the
strip or tile's width/length/components. Only the total sample counts need to match.
It is common for CFA images to be encoded with a different width, length or component
count to allow the JPEG compression predictors to work across like colors."

**Adobe's SDK 1.7.1** (read locally, never vendored):

- **The reader.** `dng_read_image.cpp` `ReadLosslessJPEG` (around line 1730) passes
  the tile area's sample count, in bytes, as both the minimum and the maximum decoded
  size. `DecodeLosslessJPEG` (`dng_lossless_jpeg_shared.cpp`, around line 4350)
  throws a bad-format error if the frame's `X × Y × Nf` differs, and checks nothing
  else about the shape. Each decoded JPEG line goes through `PmPutRow` (around line
  1849) to `dng_image_spooler::Spool` (`dng_read_image.cpp`, around line 990), which
  copies the bytes into the tile buffer in raster order, filling TIFF rows as they
  come. So a reshaped frame is placed in flat order, in strips and in tiles alike.
  Restarts count JPEG rows (`restartInRows = restartInterval / imageWidth`, around
  line 1359).
- **The writer.** `dng_image_writer.cpp` (around lines 8229 to 8260, and 5127 to
  5136) "lies about the actual channel count" for a CFA: `fakeChannels` is 2, or 4
  for a 4-wide pattern, capped at four components. It divides the tile's width by
  that count and multiplies the planes by it, keeping the line count. So Adobe's
  writer makes `X × Nf` equal the tile width and `Y` the tile length: never the
  reshaped case.

**The reproduction** (SPEC-119, `main` 9e059ab). Fourteen frames encoded by hand from
T.81 Annex H in a scratch script, independent of the crate's `encode_scan`. Each
strip or tile sample is `1000 + 100 × row + col`. Each frame codes that sequence in
TIFF order, reshaped. The frames were wrapped in tiny LinearRaw DNGs.

- `dng_validate` 1.7.1 stage 1 places all thirteen equal-count frames in flat TIFF
  order. They include `DEC-047`'s own "transpose" example (a 4 × 6 frame in a 6 × 4
  strip), a two-component frame twice as wide and half as tall, the same with a
  restart every JPEG line, a three-strip plane whose final one-row strip is coded
  3 × 2, two reshaped 16 × 16 tiles, and a reshaped edge tile (a 6 × 4 plane in one
  16 × 16 tile coded 32 × 8). It refuses the one count mismatch: "File format is
  invalid".
- `main` decodes the three matching-shape controls to the same flat order, and
  refuses all six reshaped strips and all three reshaped tiles with
  `LjpegPlaneShapeMismatch`.
- A scratch prototype that replaces only the strip call's shape check with the count
  check of rule 1 decodes every reshaped strip to the SDK's order, through both
  `unpack_into` and `unpack_unit_into`, and still refuses the count mismatch and the
  reshaped tiles.
- A second copy with the tile call's check removed too decodes the reshaped edge tile
  to `Ok` with the wrong samples: frame line `r` lands on plane row `r`. So for tiles
  the shape binding still stops silent wrong output, and item 3 keeps it.

So `DEC-047`'s premise, that an equal-area transpose in a strip "decodes to a
silently garbled plane", was wrong for strips. Its order is exactly what DNG and the
SDK specify. The guard turned a correct decode into a refusal.

**The corpus** (`IRRADIANCE_CORPUS_DIR`, 17 files). Nine carry SOF-3 raw planes: the
Pixel 3a, 4a and 7 Pro (256 × 256 tiles, `X` 128, `Nf` 2), and the Leica M Monochrom
Typ 246, M10, M11, Q3, SL3 and the Pentax K-3 III Monochrome DNG (one strip each,
`Nf` 2, `X` half the width). Every frame matches its strip or tile. None is reshaped.

## Alternatives Considered

- **Keep the refusal everywhere and document it** (the review's second option).
  Rejected for strips. It refuses files the standard says are valid and that Adobe's
  reader decodes. For strips, accepting them is a guard change: the decode already
  produces the right order, and the prototype shows no other code moves.
- **Support reshaped tiles too.** Rejected for now. A tile is decoded through a
  window into the plane at the plane's stride, keeping only the visible part. A
  reshaped frame's JPEG neighbours do not map onto that window. An edge tile's padding
  samples, which prediction needs, are never stored. Support would need either a
  scratch buffer per tile, against `DEC-016`'s no-allocation rule and the `*_alloc`
  tests, or a per-sample index map in the decode's inner loop, which STAGE-041 tuned.
  No held file, and no writer we can check, makes a reshaped tile. Adobe's writer
  keeps tiles unreshaped. The refusal is typed and says why.
- **Let a tile with matching count but a different shape decode only when it is
  fully visible.** Rejected: two behaviours for one layout, chosen by where the tile
  sits in the image.
- **Keep `LjpegPlaneShapeMismatch` for the reshaped tile.** It is the cheaper option,
  with no new variant, and it is Q3's alternative. It reports a valid layout as
  `Corrupt`, which tells a caller the file is broken when it is not.

## Consequences

- **Positive:**
  - A reshaped strip, which DNG allows and Adobe's reader decodes, now decodes, in the
    SDK's order.
  - A reshaped tile is reported as unsupported, not as corrupt.
- **Negative:**
  - The fuzz hook's invariant "a non-square frame's transpose is refused" no longer
    holds for strips. It becomes "an equal-count reshape is accepted by the strip
    check and refused by the tile check; a different count is refused by both".
  - `DEC-047`'s strip tests and red-proof, which pinned the refusal, move. SPEC-119
    lists them.
  - `Error` grows to 85 variants, `Unsupported` to 30.
- **Neutral:**
  - No held file changes: all nine SOF-3 planes match their strips and tiles.
    `DEVELOP_VERSION` does not move (it stays 9, SPEC-115's bump for this stage). Only
    inputs that were refused now decode, and no valid input's output changes.
  - No public signature changes.

## Validation

- SPEC-119's tests, with hand-encoded frames committed as literal bytes and expected
  planes written by hand (`1000 + 100 × row + col`), red on `main` and green after.
- The local `dng_validate` cross-check above, recorded in SPEC-119. It is not added to
  any test or CI job.
- The `ljpeg` fuzz hook's new invariant, and the existing corpus bit-exact checks
  (`corpus_comp7_files_still_bit_exact`, the `dnglab` checksums) unchanged.
