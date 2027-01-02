---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-112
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
supersedes: null                   # extends DEC-109 and DEC-111; both stay active
superseded_by: null
status: proposed                   # proposed at SPEC-133's design, 2027-01-01
deciders: [claude, jysf]

affected_scope:
  - src/dng/write.rs
  - src/write_types.rs
  - tests/support/dng_write_oracle.rs
  - tests/support/dng_write_fuzz.rs
  - fuzz/fuzz_targets/dng_write.rs

tags:
  - writer
  - metadata
  - stage-035
---

# DEC-112: The writer takes the camera profile as typed tables, and checks what dng_validate does not

## Decision

1. **Eight options, thirteen tags.** `WriteOptions` gains these fields. Each defaults to "not
   given", which writes no tag. All go in IFD0, under every framing.

   | Field | Tag | Type | Count | Mono write |
   |---|---|---|---|---|
   | `profile_name: Option<&str>` | `ProfileName` (50936) | ASCII or BYTE (item 4) | bytes + NUL | yes |
   | `profile_hue_sat_map: Option<ProfileHueSatMap>` | `ProfileHueSatMapDims` (50937) | LONG | 3 | refused |
   | its `data_1` | `ProfileHueSatMapData1` (50938) | FLOAT | 3 × entries | |
   | its `data_2`, unless empty | `ProfileHueSatMapData2` (50939) | FLOAT | 3 × entries | |
   | its `encoding`, when `Some` | `ProfileHueSatMapEncoding` (51107) | LONG | 1 | |
   | `profile_tone_curve: &[[f32; 2]]` | `ProfileToneCurve` (50940), each point x then y | FLOAT | 2 × points | yes |
   | `profile_embed_policy: Option<u32>` | `ProfileEmbedPolicy` (50941) | LONG | 1 | yes |
   | `profile_copyright: Option<&str>` | `ProfileCopyright` (50942) | ASCII or BYTE (item 4) | bytes + NUL | yes |
   | `profile_look_table: Option<ProfileLookTable>` | `ProfileLookTableDims` (50981) | LONG | 3 | refused |
   | its `data` | `ProfileLookTableData` (50982) | FLOAT | 3 × entries | |
   | its `encoding`, when `Some` | `ProfileLookTableEncoding` (51108) | LONG | 1 | |
   | `baseline_exposure_offset: Option<Rational>` | `BaselineExposureOffset` (51109) | SRATIONAL (item 5) | 1 | yes |
   | `default_black_render: Option<u32>` | `DefaultBlackRender` (51110) | LONG | 1 | yes |

   Values are written exactly as given: each `f32` keeps its bits and no rational is reduced.
2. **The tables are types, so most malformed input cannot be written down.**
   - `ProfileHueSatMap<'a> { dims: [u32; 3], data_1: &'a [[f32; 3]], data_2: &'a [[f32; 3]],
     encoding: Option<u32> }` and `ProfileLookTable<'a> { dims: [u32; 3], data: &'a [[f32; 3]],
     encoding: Option<u32> }`. Both are `Copy` and `#[non_exhaustive]`, built by
     `new(dims, data)` as `CfaPattern` is; `data_2` starts empty and `encoding` `None`.
   - `dims` is hue, saturation, value divisions. An entry is hue shift in degrees, saturation
     scale, value scale. Entries run with saturation fastest, then hue, then value, as the tag
     stores them.
   - So a table cannot lack its dimensions, a first table or whole entries, an encoding
     cannot lack its table, and a curve cannot hold half a point. dng_validate says nothing
     about a table without its dimensions or data, or a stray encoding (measured).
3. **Checks.** What is left is checked, because a file that breaks one of these cannot be
   read as the DNG text describes:
   - **a table's dimensions:** hue and value at least 1, saturation at least 2, the DNG
     text's allowed values (`ProfileTableDimsInvalid`);
   - **its length:** hue × saturation × value entries (`ProfileTableCount`);
   - **its values:** finite (`ProfileTableInvalid`);
   - **the tone curve:** at least 2 points (`ProfileToneCurveLength`), every value finite, and
     every x above the one before (`ProfileToneCurveInvalid`). A reader has to interpolate it,
     and a repeated x has no slope;
   - **the two strings:** item 4 (`ProfileTextInvalid`);
   - **`BaselineExposureOffset`:** no zero denominator, any sign (`RationalInvalid`), as
     `BaselineExposure`.

   The two tables need a CFA: without one each is `ColorTagWithoutCfa` in step 4b, in tag
   order, named by its `Dims` tag. A mono plane has no hue or saturation to map. The rest
   join step 6b, which stays in tag order. Six new error reasons go at the end of
   `WriteInputError`.
4. **The two strings may be UTF-8.** The DNG text makes both tags "ASCII or BYTE" holding
   UTF-8, and a copyright line with a © is ordinary. So any `&str` of at most 1024 bytes
   without a NUL is written: as `ASCII` when every byte is 7-bit, else as `BYTE`, with the
   closing NUL counted in both cases. Control characters are kept, because the DNG text asks
   for the copyright to be preserved. An empty string writes an empty tag (DEC-081 §2). The
   writer's other strings stay printable ASCII.
5. **`BaselineExposureOffset` is an SRATIONAL.** The tag's entry in the DNG text says
   RATIONAL, but its own example is −0.7, which a RATIONAL cannot hold. dng_validate warns
   about the RATIONAL type and accepts SRATIONAL (measured), and irradiance's reader takes
   both. It belongs here because `Sensor::baseline_exposure_ev` adds it to `BaselineExposure`
   (DEC-110): a re-wrap that kept one without the other would report another exposure.
6. **Shape only, as before** (DEC-109 item 3, DEC-111 item 4). These are written although the
   DNG text rules them out:
   - a zero-saturation entry whose value scale is not 1. dng_validate warns, for a CFA write;
   - a tone curve that does not start at (0, 0), or does not end at (1, 1);
   - an embed policy above 3, or an encoding or a black render above 1;
   - `data_2` without `ColorMatrix2`, and an encoding for a table with one value division.

   dng_validate says nothing about the last three groups (measured).
7. **What the docs must tell a caller.**
   - **Permission.** A profile belongs to whoever made it. `ProfileEmbedPolicy` says whether it
     may be copied: 0 and 3 allow copying into another DNG; 1 and 2 allow it only for the image
     it came with. Copy the policy and the copyright along with the tables. The writer
     enforces nothing.
   - **HDR.** A tone curve from a profile that carries `ProfileDynamicRange` (52551) means
     something else without that tag, which this writer does not write. Do not copy such a
     curve.
8. **Left out.** `AsShotProfileName`, `ExtraCameraProfiles`, the third illuminant's tables,
   `ProfileDynamicRange`, `ProfileGroupName`, the gain-table maps and `RGBTables`. No held file
   outside the `-PB` set carries one.

## Context

DEC-111 item 1 split these tags from SPEC-104, because a table needs rules that one number does
not. SPEC-104's design showed that dng_validate misses most mistakes here, so the writer's own
checks and types have to carry them.

The writer applies none of these tags, and neither does irradiance's develop.

## Provenance

Class 1, Adobe DNG Specification 1.7.1.0: the thirteen tags' types, counts, entry order and
value rules, and the embed policies. Class 4, black box: dng_validate 1.7.1's output. No SDK
source was read.

## Alternatives Considered

- **Flat fields: dimensions, data and encoding apart.** Needs a pairing rule and a reason for
  each way they can disagree. Rejected.
- **`&[f32]` or raw bytes.** `&[f32]` admits a length that is not whole entries. Raw bytes skip
  the finite check and the byte order. A caller with a flat `&[f32]` has `as_chunks`. Rejected.
- **An enum for the embed policy.** It could not carry a value a later DNG version adds, and
  the illuminants already take any code. Rejected.
- **Refuse a zero-saturation entry whose value scale is not 1.** It is a rule about colour, not
  shape, and the file can still be read. Rejected.
- **Check the curve's end points.** An HDR curve does not end at (1, 1), and the writer cannot
  tell which kind it holds. Rejected.
- **Printable ASCII only, like the other strings.** Refuses a ©. Rejected.
- **Refuse every profile tag on a mono write.** A tone curve, a name and an exposure offset
  mean the same there, and dng_validate accepts them. Rejected.

## Consequences

- Eight public fields, two public types and six error reasons, all additive.
- A write that gives none of them is byte-identical to before.
- `Sensor` carries none of the profile tags but `BaselineExposureOffset`, and few of
  SPEC-104's. SPEC-105 must read them from the `Container`, and apply item 7 when it does.

## Validation

SPEC-133's acceptance criteria.

## References

- SPEC-133 (Implementation Context has the measurements), SPEC-104, SPEC-105, SPEC-132.
- DEC-075 (§9), DEC-081 (§2, §3), DEC-090, DEC-109, DEC-110, DEC-111.
