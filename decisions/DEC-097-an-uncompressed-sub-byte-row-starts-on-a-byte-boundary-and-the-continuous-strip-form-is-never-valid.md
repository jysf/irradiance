---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-097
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
status: accepted                   # proposed by SPEC-116's design (2026-12-02); accepted at the SPEC-116 ship, 2026-12-02 (verify HANDOFF-234 approved it); jysf accepts by merging the ship PR
deciders: [claude, jysf]

affected_scope:
  - src/plane.rs
  - src/lib.rs
  - src/ifd.rs
  - src/bin/irr.rs
  - examples/fuzz-seeds.rs
  - fuzz/seeds/plane/
  - tests/**

tags:
  - correctness
  - uncompressed
  - unpack
  - stage-042
---

# DEC-097: An uncompressed sub-byte row starts on a byte boundary, and the continuous strip form is never valid

## Decision

In an uncompressed (`Compression = 1`) strip, **every row starts on a byte boundary**.
A row of `width` samples at `bits` per sample occupies `row_bytes = ceil(width × bits /
8)` bytes, MSB-first, and its last byte carries `8 × row_bytes − width × bits` zero
(ignored) bits. A strip of `rows_i` rows is exactly `rows_i × row_bytes` bytes.

This **amends**, and does not contradict, the packing choice `SPEC-028` made and
`DEC-008`, `DEC-063` §1 and `DEC-064` §1 repeat:

- `SPEC-028` was right that each strip is independent and starts on a byte. It was
  wrong that the bits inside a strip run on across rows. The rule moves from "pad once
  per strip" to "pad once per row", and a strip is then whole rows.
- `DEC-008`'s two paths stand (byte-aligned integers for 8 and 16, an MSB-first stream
  for 12 and 14). The MSB-first stream is now one row long, not one strip long.
- `DEC-063` §1: every uncompressed strip now splits into row bands, at a row stride of
  `row_bytes`. The "rows not whole bytes, so the whole strip is one unit" case no longer
  exists for uncompressed strips. Compression-7 strips are unchanged.
- `DEC-064` §1: a byte group never spans two rows when a row is not whole bytes, because
  each row is decoded on its own. For whole-byte rows (every held file) nothing changes.

**The old continuous form is never valid.** No TIFF or DNG writer is known to produce
it, and TIFF 6.0 does not allow it. It is not supported behind a flag. When its byte
count differs from the padded count, it is refused with the existing
`Error::PackedSizeMismatch`. When the two counts happen to be equal, the bytes are read
by TIFF's rule, as Adobe's DNG SDK reads them, and nothing can tell the two apart.

`Error::PackedSizeMismatch` keeps its name and its two fields. Its `expected_bits`
becomes the padded size in bits (`rows × row_bytes × 8`), so it differs from
`strip_bits` whenever the error fires. For whole-byte rows that equals
`width × rows × bits`, today's value, so no held file's error text changes. No new
variant is added. (Open question Q1 in SPEC-116 asks the maintainer to confirm this.)

Tiles are unchanged. TIFF 6.0 §15 requires `TileWidth` to be a multiple of 16, so a
conforming tile row (`16k × bits`) is always whole bytes. `DEC-056` §1's refusal of a
tile row that is not whole bytes (`UnsupportedTileRowBits`) stays, as the refusal of a
non-conforming `TileWidth`.

`DEVELOP_VERSION` stays `"9"`. SPEC-115 made STAGE-042's one bump, and no release has
been cut since (the last tag, v0.2.7, predates it). The `"9"` paragraph in `src/lib.rs`
gains a sentence for this change.

## Context

An external review of `main` at 7f0b584 reported (STAGE-042 finding 2) that the strip
validator rounds a strip's bit count up to a byte once per strip and that the strip
unpack reads one continuous bitstream. TIFF 6.0 (Section 3, Compression = 1) packs
uncompressed data as tightly as possible but leaves the unused bits at the end of each
row, so every row starts on a byte. `SPEC-057`'s design (2026-11-11) had already noted
the disagreement and left it unsettled, because no held file has such rows and dnglab
0.7.2 matched neither form. Its test-only writer refuses those rows.

SPEC-116's design reproduced the finding on `main` e7d8fbd on 2026-12-02, with four
fixtures packed by hand from bit strings, with no crate code:

- **P:** 14-bit, 5 × 2, one strip. Its rows are 70 bits and pad to 9 bytes. The padded
  strip is 18 bytes, and so is the continuous one (`ceil(140 / 8)`), so `main` accepts
  the TIFF-correct file and reads row 1 two bits early. It returns `Ok` with row 1 as
  `4095 14336 1365 4778 8256` instead of `16383 8192 5461 2730 256`. That is silent
  wrong output.
- **P4:** the same width, 4 rows, `RowsPerStrip` 2. Both strips are silently wrong, and
  so are the units.
- **Q:** 12-bit, 3 × 4, one strip of 20 bytes. `main` refuses it with
  `PackedSizeMismatch { expected_bits: 144, strip_bits: 160 }`.
- **R:** 12-bit, 3 × 5, `RowsPerStrip` 2, so strips of 10, 10 and a final 5 bytes.
  `main` refuses strip 0.

Adobe `dng_validate` 1.7.1 (stage 1) decodes every padded fixture to the hand-worked
samples. It reads the continuous P, P4 and R by the row-padded rule, so it gets their
values wrong. It reported the continuous Q as "File format is invalid", but only because
that strip was the file's last bytes: the SDK ignores `StripByteCounts` and reads padded
rows from each strip's offset, so its reading ran past the end of the file (corrected at
the ship, from the verify's N-2). A scratch
prototype of this decision decodes all four padded fixtures to the hand values, and the
seven uncompressed corpus files to byte-identical planes.

The equal-size case, where the error is silent, is narrow but real. It needs
`ceil(rows × width × bits / 8) = rows × row_bytes`, which for 12 and 14 bits happens only
for 14-bit planes with `width ≡ 1 (mod 4)` (two pad bits per row) in a strip of 2 or 3
rows. Every other strip of two or more rows whose row is not whole bytes is falsely
refused today.

The corpus has 17 files. Seven are uncompressed: the Canon 5D Mark III, the M Monochrom
and the Nikon D300S at 16 bits, and the Q2 and the three Q2 Monochroms at 14 bits ×
8424. Every one has whole-byte rows (`8424 × 14 = 117936` bits = 14742 bytes). The other
ten are Compression 7 or PEF. **No held file's output changes.**

## Alternatives Considered

- **Option A: keep the continuous form and document it.**
  - Why rejected: it is not TIFF, Adobe's reader disagrees with it, and it gives silent
    wrong pixels on conforming files. Keeping it is the failure this crate exists to
    avoid.
- **Option B: accept both forms, choosing by the strip's byte count.**
  - Why rejected: the counts are equal exactly in the silent case, so the choice cannot
    be made there. Outside that case it would bless a form no writer is known to
    produce, with no oracle to test it against.
- **Option C: a new error variant for "this strip looks continuous".**
  - Why rejected for now: the byte count cannot tell a continuous strip from any other
    wrong count, so the variant would claim more than it knows. `PackedSizeMismatch`
    already means "this strip's byte count is not its packed size", which stays true.
    Q1 in SPEC-116 lets the maintainer overrule this.
- **Option D (chosen): TIFF's per-row padding everywhere, the continuous form never
  valid, and the existing error with a padded `expected_bits`.**
  - Why selected: it is the standard, the SDK agrees with it on every fixture, it
    changes no held file, and it adds no public surface.

## Consequences

- **Positive:**
  - A conforming 12- or 14-bit uncompressed plane of any width decodes as TIFF says,
    through `unpack_into`, `units` and `unpack_unit_into` alike.
  - Every uncompressed strip now splits into row bands, so planes whose rows are not
    whole bytes gain the banded, threadable units the others had.
  - `SPEC-057`'s "unsettled" note in `docs/oracle-contract.md` is settled for strips.
- **Negative:**
  - A file written in the continuous form is now refused, or, in the equal-size case,
    read differently. No such writer is known, and no held file is one.
  - `units()` yields more units for those planes (one band per row at band 1, where it
    yielded one per strip). That changes the count, not the pixels.
  - `PackedSizeMismatch`'s `Display` text and field docs change for rows that are not
    whole bytes.
- **Neutral:**
  - `DEVELOP_VERSION` stays `"9"` (SPEC-115's bump, unreleased).
  - Tiles, Compression 7, and 8- and 16-bit planes are untouched.
  - The test-only DNG writer's refusal (`WriteError::RowNotWholeBytes`) may stay. It is
    honest, and lifting it is not needed to test this rule.

## Validation

- SPEC-116's hand-packed fixtures are red on `main` (P and P4 as wrong pixels, Q and R
  as a false `PackedSizeMismatch`) and green after the fix, through `validate`,
  `unpack_into`, `units` and `unpack_unit_into`.
- The continuous forms of Q and R are refused, with `expected_bits` the padded size.
- Each pre-registered mutant in SPEC-116 fails a named test.
- The corpus planes stay byte-identical.

Revisit if a real file in the continuous form turns up. It would need its own spec, and
dnglab or the SDK would have to agree with it first.

## Accepted at the SPEC-116 ship (2026-12-02)

Design PR 432, build PR 433 (merged as `7e62c72`), verify PR 434 (approved with notes,
merged as `45ce10a`).

- **The SDK does not refuse the continuous form.** Adobe `dng_validate` 1.7.1 ignores
  `StripByteCounts` and reads each strip's rows padded from its `StripOffset`. On 40 of 40
  sampled continuous planes it returned that per-row reading, overrunning the declared
  count into the following bytes; its "File format is invalid" on the design's continuous
  Q was an end-of-file overrun. irradiance's refusal of a continuous strip whose count
  differs from the padded size is this decision's choice, stricter than the SDK.
- **Measured.** The verify's own packer wrote 2,795 random planes (bits 8, 12, 14 and 16,
  widths 1 to 399, heights 1 to 13, `RowsPerStrip` 1 to height + 3, both byte orders,
  837 of them in the continuous form and 58 undershoots). The build matches a TIFF-rule
  model on all 2,795 through `validate`, `unpack_into`, `units` at bands 1, 2, 3 and
  `u32::MAX` and `PlaneDecoder`, unit lists and errors included. The silent set is
  exactly the equal-size predicate: 14-bit, `width ≡ 1 (mod 4)`, strips of 2 or 3 rows.
  `dng_validate` agrees on 36 of 36 sampled padded or equal-size planes. The 17 corpus
  files' unpack, unit and develop digests are identical on `main` and the build.
- **The band's upper bound is pinned.** `Plan::yields` refuses a band that runs past its
  strip; a foreign unit from a 4-row strip handed to a 3-row-strip plane is
  `PlaneUnitMismatch` (`foreign_unit_is_a_typed_mismatch_before_any_write`, the verify's
  N-3, red on its mutant V6).

## References

- Related specs: SPEC-116; SPEC-012 (the unpacker), SPEC-028 (multi-strip), SPEC-057
  (the test-only writer and its probe), SPEC-068 (units), SPEC-069 (byte groups)
- Related decisions: DEC-008 (two paths), DEC-056 (tiles), DEC-063 (units), DEC-064
  (byte groups), DEC-096 (STAGE-042's `DEVELOP_VERSION` bump)
- External docs: TIFF 6.0 (1992) Section 3 (Compression = 1), Section 15 (TileWidth a
  multiple of 16); Adobe DNG SDK 1.7.1 `dng_validate` as a local cross-check only
- Stage: STAGE-042 finding 2
