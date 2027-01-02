---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-109
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-6
  session_id: null

project:
  id: PROJ-007
repo:
  id: irradiance

created_at: 2026-12-31
supersedes: null                   # extends DEC-090 items 1, 2 and 5; DEC-090 stays active
superseded_by: null
status: accepted                   # proposed at SPEC-103's design, 2026-12-31; accepted at its ship, 2027-01-01, with items 3 and 6 corrected
deciders: [claude, jysf]

affected_scope:
  - src/dng/write.rs
  - src/write_types.rs
  - tests/support/dng_write_oracle.rs
  - tests/support/dng_write_fuzz.rs
  - fuzz/fuzz_targets/dng_write.rs
  - decisions/DEC-090-the-writer-takes-a-borrowed-cfa-pattern-and-colormatrix1-and-keeps-the-cfa-phase-across-a-cut.md

tags:
  - writer
  - colour
  - stage-035
---

# DEC-109: The writer takes the full dual-illuminant colour set, checks shape only, and writes no raw digest

## Decision

1. **Ten more colour options.** `WriteOptions` gains these fields, named as the `Sensor`
   fields are. Each defaults to "not given", which writes no tag.

   | Field | Tag | Type | Count with a CFA |
   |---|---|---|---|
   | `color_matrix_2: &[Rational]` | `ColorMatrix2` (50722) | SRATIONAL | 3 × colours |
   | `camera_calibration_1: &[Rational]` | `CameraCalibration1` (50723) | SRATIONAL | colours × colours |
   | `camera_calibration_2: &[Rational]` | `CameraCalibration2` (50724) | SRATIONAL | colours × colours |
   | `analog_balance: &[Rational]` | `AnalogBalance` (50727) | RATIONAL | colours |
   | `calibration_illuminant_1: Option<u16>` | `CalibrationIlluminant1` (50778) | SHORT | 1 |
   | `calibration_illuminant_2: Option<u16>` | `CalibrationIlluminant2` (50779) | SHORT | 1 |
   | `camera_calibration_signature: Option<&str>` | `CameraCalibrationSignature` (50931) | ASCII | length + NUL |
   | `profile_calibration_signature: Option<&str>` | `ProfileCalibrationSignature` (50932) | ASCII | length + NUL |
   | `forward_matrix_1: &[Rational]` | `ForwardMatrix1` (50964) | SRATIONAL | 3 × colours |
   | `forward_matrix_2: &[Rational]` | `ForwardMatrix2` (50965) | SRATIONAL | 3 × colours |

   Values are written exactly as given. `ColorMatrix1` stays the only required colour tag
   (DEC-090 item 6).
2. **Checks.** They join DEC-090's step 4b, still in tag order, and need no new error reason:
   - without a CFA, the first given tag is `ColorTagWithoutCfa { field }`. This covers the
     illuminants and the signatures too;
   - each rational list: its count (`ColorTagCount`), then its values (`RationalInvalid`).
     `AnalogBalance` needs both parts of every value positive, as `AsShotNeutral` does. The
     five matrices refuse only a zero denominator;
   - each signature: printable ASCII of at most 1024 bytes (`InvalidAscii`). An empty
     string writes an empty tag, as DEC-081 §2 has it for the other strings;
   - an illuminant: nothing. Any `u16` is a well-formed `SHORT`.
3. **Shape only, never colour meaning.** The writer does not check how tags fit together
   or what a matrix does. Four inputs are therefore written although Adobe's dng_validate
   complains, all measured:
   - `ColorMatrix2` with an illuminant missing, or with two equal ones: a Warning ("Invalid
     CalibrationIlluminant pair");
   - `ColorMatrix2` with an illuminant of 0 (unknown): the same Warning. The DNG text rules
     this out;
   - a singular colour matrix or calibration: an Error;
   - a `ForwardMatrix1` that does not map equal camera values to D50 white: an Error. So is
     such a `ForwardMatrix2`, but only beside `ColorMatrix2` and both illuminants.

   The docs list all four. In the first two cases the develop uses the first illuminant
   alone. It does the same for a code it does not know, such as 255 or 9999, and there
   dng_validate says nothing.

   *Corrected at the ship (SPEC-103 FU-2).* The illuminant and `ForwardMatrix` lines were
   broader than what dng_validate does.
4. **`AsShotWhiteXY` is not written.** None of the held colour files carries it, and
   irradiance's reader does not read it. A file with it in place of `AsShotNeutral` would be refused by
   irradiance's own colour develop. It can be added later without breaking anything.
5. **No raw digest is written.** There is no option for `NewRawImageDigest` or
   `RawImageDigest`, and a caller cannot pass one in. Re-writing a file drops its digest.
   A copied one would be wrong as soon as the samples change, and dng_validate reports a
   wrong digest of either kind as an Error (measured).
6. **Develop equality, and where it stops.** A re-wrap with this set develops through
   `develop_color_into` to the same bytes as its source, with one exception: **near the
   active area's edge, under a framing that cuts, when the source has stored pixels outside
   the active area**. The source's develop reads those pixels, and the cut has removed them.
   - `FullSensor` cuts nothing and is always equal.
   - `FullActiveArea`, and `StandardCrop` without a default crop, develop right up to that
     edge. `StandardCrop` with a crop is affected when the crop comes close to it.
   - The demosaic alone reaches the outermost 3 rows and columns of the active area. Bad-pixel
     repair and a lens warp can reach further (5 and 4 were measured), and how far a warp
     reaches depends on its coefficients. So no fixed bound is promised.

   Cutting the source's own plane the same way gives equal bytes, so nothing but the missing
   pixels may cause a difference. Of the ten held files, only the Canon 5D3 and the Nikon
   D300S differ, at `FullActiveArea` only and within 3 rows and columns. **Amends STAGE-035's
   develop criterion.**

   *Corrected at the ship (SPEC-103 FU-1).* This item first said that only `FullActiveArea`
   could differ, and only in the outermost 3 rows and columns. That was measured on the held
   files and does not hold in general. `DEC-075` §5 already records the bad-pixel half.

## Context

SPEC-102 wrote `ColorMatrix1` and `AsShotNeutral`, enough for dng_validate but not for an
equal develop: without the other tags every held re-wrap changes almost every pixel
(measured). The stage outline asked this decision to settle the required set, the refusal
order, `AsShotWhiteXY` and the digest.

## Provenance

Class 1, Adobe DNG Specification 1.7.1.0: the types, counts and placement of the ten tags,
the illuminant-pair rule, and the two digest definitions. Class 4, black box: dng_validate
1.7.1's output. No SDK source was read for this decision.

## Alternatives Considered

- **Compute `NewRawImageDigest`.** The DNG text does not define its algorithm. It says the
  details are in the SDK's source, so this needs a source read and an MD5 in the library,
  plus one more pass over every sample. The tag is optional and dng_validate gives no
  warning without it. Rejected for now; an opt-in later would be additive.
- **Compute the older `RawImageDigest`.** This one is feasible. The DNG text defines it (MD5
  of the samples in row order), and dng_validate accepts a right one and reports a wrong one
  (measured), so it could be tested. It still costs an MD5 in the library and one more pass
  over every sample, for an optional tag that nobody has asked for. Rejected for now; an
  opt-in later would be additive.
- **Refuse a bad illuminant pair.** A source that carries one could then not be re-wrapped
  verbatim, and the reader already accepts it. A missing `AsShotNeutral` sets the
  precedent: legal input, with a Warning from Adobe. Rejected.
- **Refuse singular matrices.** DEC-078 §4 says a singular matrix is not malformed, and the
  develop may never use it. Rejected.
- **Signatures as bytes (`&[u8]`).** DNG also allows UTF-8 in a `BYTE` tag. Every other
  string option is printable ASCII, and every held signature is ASCII. Rejected.

## Consequences

- Ten public fields, all additive. `Error` and `WriteInputError` do not change.
- A write that gives none of the ten is byte-identical to before.
- SPEC-105's builder must decide what to do with a source signature that is not printable
  ASCII. Dropping one signature can change the develop.
- SPEC-104 decides who owns `RawDataUniqueID`. It identifies the capture, so item 5 does
  not cover it.

## Validation

SPEC-103's acceptance criteria.

## References

- SPEC-103 (Implementation Context has the measurements).
- DEC-090, DEC-078 (§4, §7), DEC-076, DEC-081 (§2), DEC-073, DEC-075 (§9).
