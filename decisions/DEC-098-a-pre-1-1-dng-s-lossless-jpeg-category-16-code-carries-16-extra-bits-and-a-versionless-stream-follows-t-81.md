---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-098
  type: decision
  confidence: 0.9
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

created_at: 2026-12-02
supersedes: null
superseded_by: null
status: accepted                   # proposed by SPEC-117's design (2026-12-02); accepted at the SPEC-117 build, 2026-12-02, on the maintainer's answers to Q1 to Q4 (all as recommended)
deciders: [claude, jysf]

affected_scope:
  - src/ljpeg.rs
  - src/plane.rs
  - src/ifd.rs
  - src/lib.rs
  - tests/**

tags:
  - correctness
  - lossless-jpeg
  - dng-version
  - stage-042
---

# DEC-098: A pre-1.1 DNG's lossless-JPEG category-16 code carries 16 extra bits, and a versionless stream follows T.81

## Decision

A lossless-JPEG (SOF-3) scan codes a difference of category `SSSS` 16 by one of two
conventions, and the decoder picks the one the file was written under:

1. **DNG before 1.1.0.0** (the IFD0 `DNGVersion` is present, well formed and below
   `1.1.0.0`): the Huffman code for 16 is followed by **16 extra bits**, decoded with
   `RECEIVE(16)` then `EXTEND(V, 16)` (ITU-T T.81 F.2.2.1). The difference is the
   extended value, and the sample is `(prediction + difference) mod 2^16`, as for any
   other category. This is the convention Adobe's encoder wrote before DNG 1.1, and the
   one Adobe's DNG SDK still reads for such files.
2. **Everything else** (`DNGVersion` 1.1.0.0 or later, absent, or malformed, and every
   bare lossless-JPEG stream with no container): ITU-T T.81 H.1.2.2. **No** extra bits
   follow, and the difference is 32768. This is today's behaviour, unchanged.

Only the IFD0 `DNGVersion` decides, compared byte by byte as a version. Not
`DNGBackwardVersion`: Adobe's SDK reads `DNGVersion` here.
The choice applies to every SOF-3 strip and tile of the sensor plane, single- and
two-component alike.

**Decoded, not refused.** The legacy convention is implemented, not refused with a typed
error. The plumbing is the same either way (the version must reach both entropy paths to
refuse as well), so the refusal saves nothing, and implementing it decodes the files
Adobe's own reader decodes.

**A versionless input follows T.81.** It is the standard. The legacy convention belongs
to Adobe's DNG 1.0 encoder, and nothing but a DNG version can say a stream used it.
Here irradiance and Adobe's SDK part ways on one shape, by choice: the SDK only warns on
a `DNGVersion` of the wrong type or count and reads its bytes anyway (SDK 1.7.1,
`dng_shared.cpp` around line 2072), so a malformed tag saying 1.0 decodes by the legacy
rule there, while irradiance treats a malformed tag as absent (`DEC-077`, `DEC-012`) and
follows T.81, as the maintainer's SPEC-117 Q2 answer has it; no held file has a
malformed `DNGVersion` (SPEC-117's verify, note N-1).

**How the two decode paths carry it** (constrains the build, not its names):

- The scan reader holds the convention. `decode_into` and `decode_window_into` (bare
  streams, the fuzz entry, the tests) use T.81. `decode_parsed_into` and
  `decode_parsed_window_into` take the convention from their caller, and `plane` passes
  the one `Sensor::dng_version` gives, on the strip path and on the tile path.
- The bit-at-a-time path (`receive_and_extend`) and the lookahead path
  (`decode_buffered`) both honour it. In the lookahead path a legacy category-16 code
  whose 16 extra bits are not all buffered takes the bit-at-a-time path, having consumed
  nothing, as `DEC-065` §2 requires of every code.
- **`SSSS` 16 is never a `fast` entry.** This amends `DEC-065`, which put a
  category-16 code of 11 bits or fewer in the `fast` table with no extra bits. Its
  extra bits now depend on the scan, and a legacy difference (`-65535..=65535`) does not
  fit the table's 16-bit biased field anyway. The `lookup` arm handles 16 in both
  conventions. No held file's table lists `SSSS` 16, so no held file takes a different
  path.

No public item changes and no `Error` variant is added: the legacy path reports the
errors any other category does (`Truncated`, `LjpegUnexpectedMarker`).

`DEVELOP_VERSION` stays `"9"`. SPEC-115 made STAGE-042's one bump, and no release has
been cut since (the last tag, v0.2.7, predates it). The `"9"` paragraph in `src/lib.rs`
gains a sentence for this change.

## Context

An external review of `main` at 7f0b584 reported (STAGE-042 finding 3) that
`receive_and_extend` and the lookahead's category-16 arm read no magnitude bits, while
Adobe's encoder before DNG 1.1 wrote 16 there and Adobe's SDK reads them, so a DNG 1.0
file with a 32768 jump loses sync.

**The standard.** ITU-T T.81 H.1.2.2: in lossless mode the difference is computed modulo
2^16, and for `SSSS` 16 no extra bits are appended (the only such difference is 32768).

**Adobe's SDK 1.7.1** (read locally, never vendored):

- `dng_info.cpp` (around line 2770), in `PostParse`: when `fShared->fDNGVersion <
  dngVersion_1_1_0_0`, the main IFD's `fLosslessJPEGBug16` is set.
- `dng_lossless_jpeg_shared.cpp` (around line 1910): `if (s == 16 && !fBug16) d =
  -32768; else { d = get_bits (s); HuffExtend (d, s); }`. `HuffExtend` at `s` 16 adds
  `-65535` when the value is below `0x8000`.
- The encoder (around line 3400) casts each difference to `int16` and emits extra bits
  only when `nbits & 15`, so it writes T.81 today. A pre-1.1 encoder that emitted all 16
  bits would have written `0x7FFF` (the low 16 bits of `-32769`) for the one difference,
  `-32768`.

**The reproduction** (SPEC-117's design, `main` ad2e467, 2026-12-02). Three streams were
encoded by hand from T.81 and the legacy rule: 16-bit, 4 × 2, predictor 1, samples `0 5
32773 32770 / 32768 100 101 65535`, which carry three category-16 differences.

- **Table B legacy, in a DNG 1.0 file:** `main` returns `Ok` with `0 16383 16388 49156 /
  16383 16380 49148 65531`, the value worked by hand before running it. It reads the 16
  legacy bits as a category-14 code and its extra bits, gains a sample, and drops the
  last. That is silent wrong output.
- **Table A legacy, in a DNG 1.0 file:** `main` returns `LjpegInvalidHuffmanTable`. The
  same misreading meets the reserved all-ones code. Silent or not depends on the table.
- **A payload fixture** (every sample category 16, eight different 16-bit payloads): `main`
  returns `Ok` and wrong.
- **Adobe `dng_validate` 1.7.1** (stage 1) decodes every legacy fixture in a DNG 1.0
  file to the hand values, strips and a single tile alike. Labelled 1.1, it reads the
  same legacy stream exactly as `main` does, and labelled 1.0 it misreads a T.81 stream.
  So the SDK's reading is set by `DNGVersion` alone.
- **A scratch prototype** of this decision decodes every legacy fixture in a DNG 1.0
  file to the hand values, and every T.81 fixture under 1.1 and 1.4 as before. A T.81
  stream labelled 1.0 gives the SDK's first three samples, then a typed
  `LjpegUnexpectedMarker` where the SDK keeps going.

**The corpus.** One held file is DNG before 1.1, the M Monochrom (`DNGVersion`
1.0.0.0), and it is uncompressed, so it has no SOF-3 scan. No held file's Huffman table
lists `SSSS` 16 at all, so no held scan can contain a category-16 code. **No held file's
output changes.**

## Alternatives Considered

- **Option A: refuse a pre-1.1 category-16 code with a typed error.**
  - Why rejected: it needs the same version plumbing into both entropy paths as decoding
    does, plus a new `#[non_exhaustive]` variant and a `DEC-051` row, and it still turns
    away files Adobe's reader decodes. Its one merit, not trusting the legacy rule, is
    answered by the SDK agreeing with the hand values on every fixture.
- **Option B: legacy for a versionless input too.**
  - Why rejected: a bare stream or a non-DNG TIFF has no reason to follow Adobe's DNG
    1.0 encoder. T.81 is the standard, and today's behaviour.
- **Option C: decide by `DNGBackwardVersion`.**
  - Why rejected: the SDK decides by `DNGVersion`. A file whose two versions straddle
    1.1 would decode differently here and in the SDK.
- **Option D: skip the 16 bits and return 32768 regardless of their value.**
  - Why rejected: it is equivalent for Adobe's encoder, which only wrote `0x7FFF`, but it
    is not what the SDK reads for any other payload. Decoding the bits matches the SDK
    on every stream.
- **Option E (chosen): decode by the file's convention, chosen by `DNGVersion`, T.81
  when there is none.**
  - Why selected: it gives the SDK's output for every DNG version and both encodings,
    leaves every T.81 stream and every held file unchanged, and adds no public surface.

## Consequences

- **Positive:**
  - A DNG 1.0 Compression-7 plane with a category-16 code decodes as Adobe's reader
    decodes it, where it was silently wrong or refused.
  - Both entropy paths agree on every category under both conventions.
- **Negative:**
  - A T.81-encoded stream in a file labelled DNG 1.0 is now misread, as the SDK misreads
    it, where it decoded right. Such a file contradicts its own version; the SDK is the
    reader it was written for. Most such streams then fail with a typed error, as the
    prototype's did.
  - A category-16 code of 11 bits or fewer takes the `lookup` arm, not `fast`. No held
    file has one.
- **Neutral:**
  - `DEVELOP_VERSION` stays `"9"`.
  - `Sensor::dng_version`'s doc and the `Container::sensor` comment that the plane read
    is unaffected by the version tags change: `DNGVersion` now selects the convention.

## Validation

- SPEC-117's hand-encoded fixtures are red on `main` (silent wrong output, or a false
  `LjpegInvalidHuffmanTable`) and green after the fix, through `unpack_into`, `units`
  and `unpack_unit_into`, on a strip and on a tile.
- The same streams labelled 1.1, and every T.81 stream, decode as today.
- Each pre-registered mutant in SPEC-117 fails a named test.
- The corpus planes stay byte-identical.

Revisit if a real pre-1.1 file with a category-16 code turns up that the SDK misreads.

## References

- ITU-T T.81 (1992): F.2.2.1 (`RECEIVE`, `EXTEND`), H.1.2.2 (difference coding in
  lossless mode).
- Adobe DNG SDK 1.7.1: `dng_info.cpp` (`fLosslessJPEGBug16`),
  `dng_lossless_jpeg_shared.cpp` (`DecodeImage`, `HuffExtend`, `EncodeOneDiff`).
- `DEC-065` (the lookahead table; amended above), `DEC-077` (the version tags),
  `DEC-051` (the `ErrorKind` table; unchanged), `DEC-096` (STAGE-042's `DEVELOP_VERSION`
  bump).
- SPEC-117, STAGE-042 finding 3.
