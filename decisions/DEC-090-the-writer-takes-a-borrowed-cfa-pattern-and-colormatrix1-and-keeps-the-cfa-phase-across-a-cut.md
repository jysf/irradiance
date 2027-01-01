---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-090
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-007
repo:
  id: irradiance

created_at: 2026-11-28
supersedes: null                   # amends DEC-075 §5 and extends DEC-071's scope; both stay active
superseded_by: null
status: accepted                   # proposed at SPEC-102's design, 2026-11-28; accepted at its ship, 2026-12-31
deciders: [claude, jysf]

affected_scope:
  - src/dng/write.rs
  - src/write_types.rs
  - src/lib.rs
  - tests/support/dng_write_fuzz.rs
  - fuzz/fuzz_targets/dng_write.rs
  - decisions/DEC-075-the-public-writer-lays-out-one-ifd0-and-one-strip-and-refuses-a-shifting-opcodelist1.md
  - projects/PROJ-007-colour-cfa-dng-writer/specs/done/SPEC-102-cfa-plane-core-the-cfa-options-value-on-writeoptions-none-is.md

tags:
  - writer
  - cfa
  - colour
  - stage-035
---

# DEC-090: The writer takes a borrowed CFA pattern and `ColorMatrix1`, and keeps the CFA phase across a cut

## Decision

The public writer (`irradiance::dng::write`, feature `write`) learns to write a CFA plane.
A `WriteOptions` with no CFA is the existing mono write, byte for byte.

*Refreshed 2026-12-31, before the build, for DEC-099 (SPEC-118): item 2's version tags,
item 4's allow-list and item 5's last bullet. No other rule changed.*

*Extended 2026-12-31 by DEC-109 (SPEC-103, proposed): ten more colour options join items 1
and 2, and their checks join item 5's step 4b in tag order. No rule here changes.*

1. **API shape.** These additions are all additive:
   - `WriteOptions::cfa: Option<CfaPattern<'a>>`. `None` (the default) writes
     `LinearRaw`, as today.
   - A new public type, `#[non_exhaustive]`, `Copy`:
     `CfaPattern<'a> { repeat_dim: [u16; 2], pattern: &'a [u8], plane_color: &'a [u8] }`.
     `repeat_dim` is `[rows, cols]`, as `CFARepeatPatternDim` stores it. `pattern` is
     row-major colour codes. `plane_color` holds TIFF/EP colour codes (0 red, 1 green,
     2 blue, 3 cyan, 4 magenta, 5 yellow, 6 white). `CfaPattern::new(repeat_dim, pattern)`
     sets `plane_color` to `&[0, 1, 2]`. The type is general on purpose. STAGE-036 widens
     what is *accepted*, not the type.
   - `CFALayout` is not a field. The writer always writes 1 (rectangular). STAGE-036 keeps
     it at 1.
   - Three new slice fields on `WriteOptions`. Each defaults to empty, and an empty slice
     writes no tag, as `black_level` already does:
     - `color_matrix_1: &'a [Rational]` (`SRATIONAL`);
     - `as_shot_neutral: &'a [Rational]` (`RATIONAL`);
     - `black_level_exact: &'a [Rational]` (`BlackLevel` as `RATIONAL`, for a source such
       as the Pixel 7 Pro).

     The names are the `Sensor` fields' names, so a re-wrap assigns field to field.
     `black_level_exact` applies to mono writes too.
2. **What a CFA write adds** (ascending tag order; the other tags are the mono writer's):

   | Tag | Type | Count | Value |
   |---|---|---|---|
   | `PhotometricInterpretation` (262) | SHORT | 1 | 32803 (in place of 34892) |
   | `CFARepeatPatternDim` (33421) | SHORT | 2 | `repeat_dim` |
   | `CFAPattern` (33422) | BYTE | rows × cols | `pattern`, verbatim |
   | `CFAPlaneColor` (50710) | BYTE | colours | `plane_color`, always written |
   | `CFALayout` (50711) | SHORT | 1 | 1, always written |
   | `BlackLevel` (50714) | RATIONAL | as today | `black_level_exact`, when given |
   | `ColorMatrix1` (50721) | SRATIONAL | 3 × colours | verbatim |
   | `AsShotNeutral` (50728) | RATIONAL | colours | verbatim, when given |

   `SamplesPerPixel` stays 1, and `DNGVersion` and `DNGBackwardVersion` follow
   DEC-099 (which amends DEC-075 §3), as for mono. The layout is DEC-075 §1's, unchanged. The IFD's fixed array grows from 41
   to 47 slots.
3. **What STAGE-035 accepts.** Exactly the patterns irradiance's develop accepts
   (`BayerPhase::from_cfa`): `repeat_dim` `[2, 2]`, `plane_color` `[0, 1, 2]`, and a
   pattern with one red, one blue and two diagonal greens. Those are the four phases RGGB,
   BGGR, GRBG and GBRG. A file the writer accepts is then never one the develop calls
   unsupported. Anything else that is well-formed DNG is
   `Error::UnsupportedCfaForWriting { repeat_dim, colors }` (`ErrorKind::Unsupported`), the
   refusal STAGE-036 relaxes. Input that is not well-formed DNG is a `CallerError`
   (item 5).
4. **The phase across a cut.** `CFAPattern` is always the caller's, never rewritten.
   `CFAPattern` and the `BlackLevel` repeat are indexed from the `ActiveArea` origin
   (DEC-040). The framings that cut, cut at that origin, and `FullSensor` keeps the
   `ActiveArea` tag. So the colour of every photosite is unchanged at every framing, odd
   origins included. **Amends DEC-075 §5:** `FixBadPixelsConstant`'s `BayerPhase` is read
   by Adobe's SDK from the *stored plane's* origin (DEC-086, measured). On a CFA write
   under a cutting framing whose `ActiveArea` top or left is odd, a cut would change what
   that phase means to Adobe readers. In that case the allow-list passed
   to list 1's walk (DEC-099 item 5) is empty, and the opcode
   is `UnsupportedOpcodeForFraming { list: 1, opcode_id: 4, framing }`. For even origins
   (every held file), for `FullSensor`, and for every mono write, DEC-075 §5 is unchanged.
5. **Checks and order.** These are added to DEC-075's sequence. `written_len` and
   `write_into` still run the same checks and return the same error:
   - **4, the levels:** `BlackLevelRepeatDim`, then
     `BlackLevelBothForms` (`black_level` and `black_level_exact` both non-empty), then
     the count rule for whichever form is given, then
     `RationalInvalid { field: "BlackLevel" }` for an exact value with a zero
     denominator, a negative numerator or a negative denominator.
   - **4a, the CFA** (when `Some`):
     1. `CfaRepeatDimInvalid` for a zero dimension.
     2. `CfaPatternCount { expected, actual }` when the pattern length is not
        rows × cols.
     3. `CfaPlaneColorInvalid` for an empty plane-colour list, a code above 6, or a
        repeated code.
     4. `CfaPatternColorInvalid { index }` for the first pattern value not in
        `plane_color`. dng_validate fails such a file with an Error, measured.
     5. Then item 3's `UnsupportedCfaForWriting`.
   - **4b, the colour tags, in tag order:**
     - Without a CFA, the first non-empty one is
       `ColorTagWithoutCfa { field }`.
     - With a CFA:
       1. `MissingColorMatrix` when `color_matrix_1` is empty.
       2. `ColorTagCount { field: "ColorMatrix1", expected: 3 × colours, actual }`.
       3. `RationalInvalid { field: "ColorMatrix1" }` for a zero denominator.
       4. `ColorTagCount { field: "AsShotNeutral", expected: colours, actual }`.
       5. `RationalInvalid { field: "AsShotNeutral" }` unless each numerator and
          denominator is positive.
   - **5 onward:** the orientation and everything after it, unchanged. Item 4's
     refusal keeps DEC-099 item 5's place: after every list is walked and after the version
     ceiling.

   These shapes mirror DEC-078 §7 (counts by ColorPlanes, no zero denominators) or are
   stricter, so the develop never reads a written tag as malformed. Every new payload is
   `Copy` (no allocation on refusal, DEC-075 §9), and the reasons are compiled in every
   build (DEC-080).
6. **The required set and the dng_validate bar.** A CFA write requires `ColorMatrix1`.
   Without it, dng_validate 1.7.1 fails the file with an Error, measured. `AsShotNeutral`
   is optional: without it the file is "legal but not recommended", a Warning. With both,
   every held colour DNG re-wrapped at `StandardCrop` validates with no Warning. At
   `FullSensor` and `FullActiveArea` the default crop is the whole active area
   (DEC-073's table). For a CFA plane, dng_validate then gives exactly four warnings,
   "Too little padding" on each edge. Its demosaic wants two photosites of margin,
   measured. These are the framing's meaning, not a defect. The writer does not inset the
   crop, and the oracle asserts exactly those four lines and nothing else. **Amends
   STAGE-035's acceptance criterion**: "no warnings" becomes "no warnings at
   `StandardCrop`, and only the four padding warnings at the two whole-area framings".
7. **Tags outside the typed set are not written.** The writer has no pass-through for
   unknown tags. Among the dropped tags are `DNGPrivateData`, MakerNote,
   `OriginalRawFileData` and `OriginalRawFileName`. The module docs name them. Adobe's
   converter keeps MakerNotes, and this writer does not.
8. **The camera name is the caller's policy.** Lightroom looks up its own profile by
   `UniqueCameraModel`. A file that names a real camera can therefore render with Adobe's
   profile, not the caller's matrices. The module docs say so. The writer neither checks
   the name nor marks a file synthetic.

## Context

PROJ-007 STAGE-035 begins the colour writer, and SPEC-102 is its core. The outline (PR 360,
amended in PR 369) left three things for this design: the API shape, where the new checks
rank, and the smallest tag set dng_validate accepts. The probe settled the third. It also
found two facts the outline did not know. dng_validate wants two photosites of crop
padding on a CFA plane. And under an odd-origin cut, `FixBadPixelsConstant`'s
`BayerPhase` would change its meaning, because the SDK reads the phase from the stored
plane's origin.

## Provenance

The DNG Specification 1.7.1.0 defines `PhotometricInterpretation` 32803, the four CFA
tags, `ColorMatrix1` (count ColorPlanes × 3), `AsShotNeutral` and `BlackLevel`'s
`RATIONAL` form. TIFF/EP defines `CFARepeatPatternDim`, `CFAPattern` and the colour codes.
DEC-040 sets the phase origin, DEC-078 §7 the tag shapes, and DEC-086 the SDK's
`BayerPhase` origin, measured. No writer implementation was read.

## Alternatives Considered

- **Reuse `ifd::Cfa` as the option.** It owns `Vec`s, and its `repeat_dim` is
  `[u32; 2]` with a `layout` field. Borrowing keeps `written_len` and `write_into`
  allocation-free, and the caller keeps ownership. Rejected.
- **A `CfaPattern` fixed to 2×2 (`[u8; 4]`).** That is simpler for STAGE-035, but
  STAGE-036 would then need a second type or a breaking change. Rejected.
- **Colour tags inside `CfaPattern`.** DNG lets `ColorMatrix1` sit on a non-CFA image,
  and SPEC-103 adds ten more colour fields. Keeping them on `WriteOptions` beside the
  other tags, under the `Sensor` names, is flatter. Rejected.
- **Change `black_level` to an enum.** That breaks the 0.2.7 field. A second field plus
  a both-given refusal is additive. Rejected.
- **Inset the crop by two at the whole-area framings for CFA.** That would silence the
  warnings, but it changes what DEC-073 promises those framings mean, and mono would
  differ from colour. Rejected (item 6).
- **Rewrite `BayerPhase` (or `CFAPattern`) for an odd-origin cut.** The writer never
  edits an opcode list or the pattern (DEC-075 §5, the outline's non-goal). Refusing is
  the honest result, and no held file has an odd origin. Rejected.
- **Make `AsShotNeutral` required.** dng_validate accepts a file without it, and a caller
  inventing a sensor may have no neutral. It stays optional, and its absence is a Warning
  the caller can see. Rejected.
- **Refuse non-Bayer patterns as `CallerError`.** They are valid DNG. A later stage will
  write them, so `Unsupported` is the honest kind. Rejected.

## Consequences

- One public type and four public fields are added (`cfa`, `color_matrix_1`,
  `as_shot_neutral`, `black_level_exact`). `WriteInputError` gains eight reasons and
  `Error` gains one variant, all additive under `#[non_exhaustive]`.
- SPEC-103 no longer owns `ColorMatrix1` or `AsShotNeutral`. It adds the rest of the
  colour set and the develop-equality oracle.
- Mono output is unchanged for every input the writer accepted before this decision. An input that sets
  only the new fields is new.
- The odd-origin `FixBadPixelsConstant` refusal affects no held file.

## Validation

SPEC-102's acceptance criteria cover:
- the tag table and three pre-registered CFA MD5s, from an independent builder that
  reproduces the existing mono pin;
- the round trip at every phase and framing;
- the odd-origin phase oracle and its two red-proof mutants;
- every refusal in rank;
- the odd-origin `FixBadPixelsConstant` rule;
- the ten held colour files at three framings, with dng_validate at item 6's bar;
- no allocation;
- the fuzz target.

## References

- SPEC-102 (design, Implementation Context).
- DEC-040, DEC-071, DEC-073, DEC-075 (§1, §3, §5, §9), DEC-078 §7, DEC-080, DEC-086, DEC-099.
- The PROJ-007 brief, its considerations 1 and 4 (dropped tags, camera name).
