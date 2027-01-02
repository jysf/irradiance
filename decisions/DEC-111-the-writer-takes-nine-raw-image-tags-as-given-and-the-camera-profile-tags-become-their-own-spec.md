---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-111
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

created_at: 2027-01-01
supersedes: null                   # extends DEC-074 (three tags it left out) and DEC-109; both stay active
superseded_by: null
status: proposed                   # proposed at SPEC-104's design, 2027-01-01
deciders: [claude, jysf]

affected_scope:
  - src/dng/write.rs
  - src/write_types.rs
  - src/ifd.rs
  - tests/support/dng_write_oracle.rs
  - tests/support/dng_write_fuzz.rs
  - fuzz/fuzz_targets/dng_write.rs

tags:
  - writer
  - metadata
  - stage-035
---

# DEC-111: The writer takes nine raw-image tags as given, and the camera-profile tags become their own spec

## Decision

1. **Split.** The outline's tag list holds two groups. Nine tags describe the raw image and
   need one simple rule each: they are SPEC-104. The camera-profile tags (name, copyright,
   embed policy, hue/saturation maps, look table, tone curve) need dimension, pairing and
   length rules of their own: they move to SPEC-133. SPEC-105 then waits for both.
2. **Nine options.** `WriteOptions` gains these fields. Each defaults to "not given", which
   writes no tag.

   | Field | Tag | Type | Count | Mono write |
   |---|---|---|---|---|
   | `linearization_table: &[u16]` | `LinearizationTable` (50712) | SHORT | N | yes |
   | `default_scale: Option<[Rational; 2]>` | `DefaultScale` (50718), horizontal then vertical | RATIONAL | 2 | yes |
   | `bayer_green_split: Option<u32>` | `BayerGreenSplit` (50733) | LONG | 1 | refused |
   | `anti_alias_strength: Option<Rational>` | `AntiAliasStrength` (50738) | RATIONAL | 1 | yes |
   | `shadow_scale: Option<Rational>` | `ShadowScale` (50739) | RATIONAL | 1 | yes |
   | `best_quality_scale: Option<Rational>` | `BestQualityScale` (50780) | RATIONAL | 1 | yes |
   | `raw_data_unique_id: Option<[u8; 16]>` | `RawDataUniqueID` (50781) | BYTE | 16 | yes |
   | `noise_profile: &[NoiseFunction]` | `NoiseProfile` (51041), scale then offset | DOUBLE | 2 × functions | yes |
   | `default_user_crop: Option<[Rational; 4]>` | `DefaultUserCrop` (51125): top, left, bottom, right | RATIONAL | 4 | yes |

   Values are written exactly as given: rationals are not reduced, and each `f64` keeps its
   bits.
3. **Checks.**
   - Rationals follow DEC-081 §3's rule for the unsigned hints: no zero denominator and no
     negative part (`RationalInvalid`).
   - `BayerGreenSplit` takes any value, but only with a CFA. Without one it is
     `ColorTagWithoutCfa`, in tag order with the colour tags. The DNG text limits it to
     Bayer images, and dng_validate warns otherwise (measured).
   - `LinearizationTable` has 2 to 65536 entries. dng_validate rejects one entry (measured),
     and a 16-bit sample cannot reach an entry past 65535.
   - `NoiseProfile` has one function, or one per colour plane: the CFA's plane colours, or 1
     for mono. Every value is finite, every scale is above 0 and every offset is at least 0,
     so `-0.0` is a legal offset. This is the DNG text's rule and DEC-110's reader rule.
   - `DefaultUserCrop` satisfies 0 ≤ top < bottom ≤ 1 and 0 ≤ left < right ≤ 1, compared
     exactly, in integers. The DNG text requires it and dng_validate rejects a file that
     breaks it (measured).
   - `RawDataUniqueID` is not checked.

   Apart from `BayerGreenSplit`'s, the checks join step 6b, and that whole step stays in tag
   order. Four new error reasons go at the end of `WriteInputError`.
4. **Shape only.** As in DEC-109 item 3, a well-formed value is written even where
   dng_validate complains. Measured: a zero `DefaultScale`, or a `BestQualityScale` below 1,
   is an Error; a zero `ShadowScale`, or an `AntiAliasStrength` of 2, is a Warning. The docs
   list them.
5. **`DefaultUserCrop` follows `DefaultCrop`.** Its values are fractions of the default crop.
   The two whole-area framings write a different default crop, so there it would name other
   pixels. It is written only under `StandardCrop`, and always checked, like
   `WriteOptions::default_crop`.
6. **`RawDataUniqueID` is the caller's.** It names the capture, not the bytes, so the writer
   neither computes nor defaults it. The docs say when to copy it: only when the written
   samples are the source's raw data. A caller who changed the samples gives a new one, or
   none.
7. **`LinearizationTable` is written, but irradiance will not develop the file.** DEC-077 §2
   refuses any file that carries one. The docs say so beside the field. The levels are then
   in linearised units, as the DNG text has it. The writer never applies the table.
8. **`NoiseFunction` is shared with the reader.** It is `irradiance::ifd::NoiseFunction`, as
   DEC-110 (SPEC-132, proposed in PR 554) defines it: a `Copy` struct with public
   `scale: f64` and `offset: f64`. Whichever of SPEC-104 and SPEC-132 is built first adds it,
   and the other uses it. SPEC-104 adds nothing else of SPEC-132's.
9. **Left out.** `LensInfo`, `MakerNoteSafety` and `NoiseReductionApplied` are not in the
   outline. The first is descriptive, the second is about a MakerNote the writer drops, and
   nobody has asked for the third. Each can be added later without a break.

## Context

DEC-074 added four rendering hints for mono exports. It left out `AntiAliasStrength`,
`BestQualityScale` and `DefaultUserCrop`, because onyx did not need them. A faithful re-wrap
of a colour file does, and the held mono files carry them too. Items 2 and 5 reverse that
exclusion for the writer. Nothing changes for a caller who does not set them.

## Provenance

Class 1, Adobe DNG Specification 1.7.1.0: the nine tags' types, counts, placement and value
rules. Class 4, black box: dng_validate 1.7.1's output. No SDK source was read.

## Alternatives Considered

- **One [M] spec.** The outline asks for a split if the tables need shape rules, and they do.
  Rejected.
- **Refuse what dng_validate rejects** (a zero scale, a best-quality scale below 1). That
  adds a rule per tag, and DEC-109 already chose shape only. Rejected.
- **Write `DefaultUserCrop` under every framing, rescaled.** The writer would be computing a
  value the caller did not give. Rejected.
- **Drop an invalid `NoiseProfile` silently.** Every other invalid option is refused.
  Rejected.
- **`NoiseProfile` as pairs of `f64`.** This avoids sharing a type with SPEC-132, but a caller
  can swap scale and offset without noticing. Rejected.

## Consequences

- Nine public fields, one public type and four error reasons, all additive.
- A write that gives none of the nine is byte-identical to before.
- SPEC-105 decides whether its builder copies `RawDataUniqueID`, and what it does with a
  source `LinearizationTable`.
- A caller can write a file irradiance itself will not develop (item 7).

## Validation

SPEC-104's acceptance criteria.

## References

- SPEC-104 (Implementation Context has the measurements), SPEC-133, SPEC-132.
- DEC-074, DEC-077 (§2), DEC-081 (§3), DEC-090, DEC-109, DEC-110 (proposed), DEC-075 (§9).
