---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-105
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-008
repo:
  id: irradiance

created_at: 2026-12-29
supersedes: null                   # additive; DEC-018, DEC-025 and DEC-089 stay active and unamended
superseded_by: null
status: accepted                   # proposed at SPEC-128's design, 2026-12-29; accepted at its ship
deciders: [claude, jysf]

affected_scope:
  - src/tone.rs
  - src/lib.rs
  - tests/srgb_f32_encode.rs
  - tests/determinism.rs
  - projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-128-srgb16-and-srgb8-encoders-for-display-linear-f32.md

tags:
  - tone
  - srgb
  - quantise
  - determinism
  - f32
  - stage-039
---

# DEC-105: the display-linear `f32` sRGB encoders quantise to `u16` by round half up in `f64`, clamp to `[0, 1]`, refuse non-finite input, then look up the committed tables

## Decision

`tone::encode_srgb16_from_f32_into` and `tone::encode_srgb8_from_f32_into` take display-linear
`f32` (the output of `tone_map_f32_into`, `DEC-089`). Each first checks the length, then
refuses NaN and ±inf naming the lowest bad index, and writes nothing unless both checks pass.
Each sample is then quantised to `u16` full scale (`DEC-018`) and looked up in the existing
`SRGB_ENCODE_16` or `SRGB_ENCODE_8` table (`DEC-025`). The quantiser works in this order:

```text
if x <= 0.0 -> q = 0
if x >= 1.0 -> q = 65535
q = (f64::from(x) * 65535.0 + 0.5) as u16
```

The 8-bit encoder uses the same 16-bit `q` and does not quantise to 8 bits directly.

## Context

`STAGE-039` needs a way from `tone_map_f32_into`'s `[0, 1]` `f32` to a displayable 8- or
16-bit sRGB image. `PROJ-008`'s brief fixes the shape: quantise to `u16` with `DEC-018`'s
round to nearest, then use the committed tables, so the sRGB OETF stays on `DEC-025`'s
committed-table basis and the library runs no transcendental. The film-look app's author
accepted the 16-bit quantise before the tables on 2026-11-28. This record fixes what the brief
left open: the arithmetic, the tie rule, what happens outside `[0, 1]`, and non-finite input.

### Why the rule is exact (`SPEC-128` design probe, 2026-12-29)

- `f64::from(x) * 65535.0` is exact. `x` has at most 24 significant bits and 65535 has 16,
  so the product needs at most 40, and `f64` holds 53.
- The `+ 0.5` is the only rounding. A rounding there could, in principle, carry a value just
  below a half-integer up to the next integer. The probe ran the rule over all 1,065,353,217
  `f32` bit patterns in `[0, 1]` against an integer oracle computed from the bits
  (`m · 65535`, rounded half up by a shift in `u128`). There were **0** disagreements.
- Because the product is exact, a fused multiply-add of the same expression rounds once,
  to the same value. So an FMA cannot change the output either. The rule still uses
  separate operations and the source scan's `.mul_add(` ban still applies.
- `x = 0.5` is the only exact tie in `(0, 1)`: `x · 65535 = N + ½` needs
  `x = (2N + 1) / 131070`, and a dyadic `x ≤ 1` of that form must be `½`. Round half up gives
  32768. Round half to even agrees there (32768 is even), so over this domain the two tie
  rules give the same results. The probe measured 0 differences. Truncation gives 32767.
- For every `v` in `0..=65535`, quantising `tone::to_linear_f32_into`'s `v / 65535.0` gives
  back `v` (0 failures), so the new encoders agree with the existing `u16` ones on that
  output.

| Mutant over `[0, 1]` | Inputs that differ from the exact rule |
|---|---|
| the same rule in `f32` (`x * 65535.0 + 0.5`) | 32,768 |
| truncation (`(x · 65535) as u16`) | 75,496,896 |
| scale by 65536 (clamped) | 12,615,551 |
| round half to even | 0 (the only tie agrees) |

## Alternatives Considered

- **Refuse finite input outside `[0, 1]`.**
  - Rejected. `tone_map_f32_into` never produces such input. A caller who encodes the
    unclamped colour plane (`DEC-079`) directly wants the clipped image, the comparison
    `PROJ-008` exists to beat, and the browser demo shows it beside the rolled-off one.
    Refusing would force a separate clamp pass for that. The clamp is the same clip the `u16`
    colour path applies at quantise (`DEC-018`).
- **Map NaN to 0 and ±inf to the ends instead of refusing.**
  - Rejected for consistency with `DEC-089`. The tone map refuses non-finite input with a
    typed error naming the index. An encoder that quietly mapped NaN to black would hide the
    same bug one step later. The cost is one scan before the write.
- **Reuse `Error::NonFiniteToneMapInput`.**
  - Rejected. Its name and `Display` text say "tone map", and a caller who never tone maps
    (the clip path) would get a misleading message. One new `CallerError` variant,
    `NonFiniteSrgbEncodeInput { index }`, costs one row in `Error::kind` (`DEC-051`).
- **The frac form: `p = x · 65535`, `q = p as u16`, add 1 if `p − q ≥ ½`.**
  - Not chosen. It is exact by construction, with no rounding at all. The probe showed the
    one-line form is exact too, over the whole domain, so the shorter form wins on
    readability. Both give the same output everywhere in `[0, 1]`, so this is not a
    determinism choice.
- **Quantise directly to 8 bits for the 8-bit encoder (`x · 255`, then the OETF).**
  - Rejected. There is no 8-bit table indexed by an 8-bit linear value, and building one is a
    new committed table and a new oracle. Going through the 16-bit `q` reuses `SRGB_ENCODE_8`,
    whose oracle already exists, and makes the 8-bit output exactly the existing
    `encode_srgb8_into` of `q`.
- **Make the quantiser public (`f32` to `u16` full scale).**
  - Deferred, open question 1. No consumer asked for it.

## Consequences

- Two public functions and one `Error` variant are added. Nothing existing changes: the
  tables, the three `u16` encoders, `tone_map_f32_into`, `develop_into` and every committed
  hash stay as they are.
- The encoders' output is a pure function of `q` and the tables. `q` is exact integer
  arithmetic in effect, so the output is the same on every IEEE-754 platform. The new hashes
  are a check on that, not the source of it.
- `TONE_MAP_VERSION` also names the quantiser: a change to this rule is a version bump. The
  constant stays `"1"`, because `tone_map_f32_into` has not been released yet.
- A value above 1.0 clips to 65535. A caller who wants roll-off must call
  `tone_map_f32_into` first; the rustdoc says so.

## Validation

`SPEC-128`'s tests, the ones that check this record:
- the exact anchors (`0`, `0.5`, `1`, the two `f32` values either side of `½ / 65535`);
- the round trip through `to_linear_f32_into` for all 65,536 codes;
- the integer oracle on a boundary sweep, with its red-proof against the mutants above;
- the refusal order and the dst-untouched rule;
- the no-panic sweep over every sign and exponent;
- the determinism hashes on arm64 and x86_64.

## Open questions

1. A public quantiser, `f32` in `[0, 1]` to `u16` full scale. It would let a caller feed
   tone-mapped output to code that takes `DEC-018`'s `u16`, such as the DNG writer. It is
   additive if a consumer asks.
2. An in-place or fused tone-map-and-encode entry, which would save one `f32` buffer. Not
   needed for correctness; it is additive later, like `DEC-089` open question 2.

## References

- `DEC-018` (`u16` full scale, round half up), `DEC-025` (the committed sRGB tables),
  `DEC-089` (the tone map and its refusals), `DEC-051` (`ErrorKind`), `DEC-016`
  (caller-owned `dst`), `DEC-021` (the in-process red-proof shape), `DEC-079` (the unclamped
  colour plane).
- `SPEC-128` (this record's spec), `SPEC-101` (the tone map), `SPEC-019` (the tables).
