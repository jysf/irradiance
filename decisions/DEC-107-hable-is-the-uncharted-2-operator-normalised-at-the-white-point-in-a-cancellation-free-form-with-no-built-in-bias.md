---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-107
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

created_at: 2026-12-30
supersedes: null                   # additive; DEC-089 stays active and unamended, this fills its open questions 4 and 5
superseded_by: null
status: proposed                   # proposed at SPEC-127's design, 2026-12-30; accepted at its ship
deciders: [claude, jysf]

affected_scope:
  - src/tone.rs
  - tests/tone_map.rs
  - tests/tone_map_oracle.rs
  - tests/determinism.rs
  - projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-127-hable-as-a-second-tone-map-curve.md

tags:
  - tone
  - tone-map
  - hable
  - determinism
  - f32
  - stage-039
---

# DEC-107: Hable is the Uncharted 2 operator normalised at the white point, in a cancellation-free form, with no built-in bias

## Decision

1. **A second curve, `ToneMapCurve::Hable`.** It is added to the `#[non_exhaustive]` enum
   (`DEC-089` §1). Its default white point is 11.2, returned by
   `ToneMapCurve::default_white_point`. `ToneMapOptions::default()` stays extended Reinhard,
   so no existing call changes. Hable uses `DEC-089`'s options, ranges, refusals and refusal
   order unchanged. It is per channel, with the same recorded deviation (`DEC-089` §6).

2. **The operator and its constants.** The curve is John Hable's Uncharted 2 operator, as
   printed in "Filmic Tonemapping Operators" (filmicworlds.com, 5 May 2010):
   `h(x) = ((x(Ax + CB) + DE) / (x(Ax + B) + DF)) − E/F`, with A 0.15, B 0.50, C 0.10,
   D 0.20, E 0.02, F 0.30 and W 11.2. It is normalised by its value at the white point, as the
   post's `whiteScale = 1/h(W)` does. W is `DEC-089`'s shared `white_point` field.

3. **The arithmetic: a cancellation-free form with integer coefficients.**
   - Over a common denominator, the post's `DE·F` and `E·DF` terms cancel exactly, so the
     operator equals `t((F − E)A·t + (FC − E)B) / (F(t(At + B) + DF))`. With the post's
     constants, multiplied through by 1000, that is

     ```text
     h(t) = (t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)
     ```

     This is the same function as the post's, not a rescaling of it. Every coefficient is an
     integer, exact in `f64`.
   - Per sample `x`, with `e` the exposure and `w` the white point, in this order, in `f64`
     basic operations with one final cast to `f32`:

     ```text
     if x <= 0.0 -> +0.0
     l = f64::from(x) * e
     if l >= w   -> 1.0
     out = (h(l) / h(w)) as f32
     ```

   - `h(w)` may be computed once per call. It is the same `f64` either way, so the output is
     unchanged.
   - The ratio is a division, not a multiply by `1/h(w)` as in the post's shader. The two
     differ by at most 1 ulp, on 303 to 297,861 inputs per option set in the probe; the divide is the plainer statement of
     the rule, and the hashes pin it.
   - This is `DEC-033`'s basis, as for Reinhard: `+ − × ÷` only, no transcendental, no
     `mul_add`. The form has `a·b + c` pairs, but contracting every one of them to an FMA
     changes no output in the design probe (0 differences over every non-negative finite `f32`
     at nine option sets). Rust never contracts on its own; the source scan's `mul_add` ban,
     in both call forms (`SPEC-101/FU-3`), is the pin.

4. **No exposure bias, no ×16, no gamma.** The post's shader multiplies the input by a
   hardcoded 16 and then an `ExposureBias` of 2.0 before the operator, and applies
   `pow(1/2.2)` after it. None of the three is part of this curve. `exposure` is the only
   multiplier (`DEC-089` open question 5), and encoding to sRGB is the job of the `f32`
   encoders (`DEC-105`).

5. **Saturation at the white point.** Inputs whose exposed level is at or above `w` map to
   exactly 1.0, as for Reinhard (`DEC-089` open question 4). The post's shader evaluates the
   operator past W and lets the display clip. Because `h` is strictly increasing, the
   saturation branch gives the same output as clamping `h(l)/h(w)` to 1.0. The branch is
   written out so the rule reads as documented, and so `h` is never evaluated beyond `w`.

6. **`TONE_MAP_VERSION` stays `"1"`.** Adding a variant changes no existing output: the
   Reinhard arm, its hashes and the encoders are untouched. A later change to Hable's form,
   constants or default white point bumps it, as for any curve.

## Context

`SPEC-101` shipped extended Reinhard and left Hable to this spec, with two points already
answered by the film-look app's author (`DEC-089` open questions 4 and 5): W comes through the
shared `white_point` field with a default of 11.2, and the 2.0 bias is left out. This record
fixes the rest: which published constants, which arithmetic form, and what saturates.

The design probe (`SPEC-127`, "Design probe") ran the rule over every one of the
2,139,095,040 non-negative finite `f32` inputs at nine option sets, including the range
corners. Every output was in `[0, 1]` and the outputs were exactly monotonic. An independent
form written with the post's A–F symbols agreed within 1 ulp everywhere. The post's literal
form did not: near zero it loses every significant bit to cancellation.

## Alternatives Considered

- **Option A: the post's literal form, `((t(At + CB) + DE) / (t(At + B) + DF)) − E/F`.**
  - What it is: the operator exactly as printed, in `f64`.
  - Why rejected: `DE/DF − E/F` cancels near zero. At the defaults the literal form is more
    than 1 ulp from the true curve on 787,882,244 inputs, and on every input below about
    6.0e-10 (for example at `x = 1e-30` the literal form gives exactly 0, where the true output
    is about 3.8e-31). Its largest absolute error over all inputs and nine option sets is 6.0e-8, far
    below one `u16` step (1.5e-5), so a GPU port of the literal form looks the same on
    screen. But a library whose output is pinned by hash and checked by a 1-ulp oracle should
    compute the function, not the function plus rounding noise.
- **Option B: the GDC 2010 slide constants** (as commonly quoted: A 0.22, B 0.30, E 0.01).
  - Why rejected: not checked against the slides themselves. The 2010 post is the primary
    source that prints the operator, its constants, W and the shader around it, and it says
    its A and B differ from the talk's defaults. The post's set is the one cited.
- **Option C: keep the 2.0 exposure bias.**
  - Why rejected: `DEC-089` open question 5. It would make Hable's `exposure = 1.0` mean two
    stops brighter than Reinhard's.
- **Option D: multiply by `1/h(w)`, as the shader does.**
  - Why rejected: it differs from the divide by at most 1 ulp, on 303 to 297,861 inputs per
    option set in the design probe, which no display sees. Either would do. The divide is
    the plainer rule, and the oracle uses it too.
- **Option E: `f32` arithmetic.**
  - Why rejected: as for Reinhard (`DEC-089` option B). The `f32` form differs from the
    `f64` form by up to 5 or 6 ulps at ordinary option sets, and by 16,777,216 ulps at
    `w = 2⁻²⁴`, where it breaks down.
- **Option F: Hable's later piecewise power curve (2017), or exposed shoulder and toe
  constants.**
  - Why rejected: out of PROJ-008's scope (the brief's non-goals). The 2010 operator is the
    one the app asked for.
- **Option G (chosen):** items 1–6.

## Consequences

- **Positive:**
  - A caller can choose a filmic roll-off with a toe, through the same entry and options.
  - The output is byte-identical across arches by `DEC-033`'s argument, and new hashes check
    it.
  - No existing output moves, so no existing hash, test or caller changes.
- **Negative:**
  - The documented form is not the one usually copied. The rustdoc gives both and says why,
    so a GPU port written from the post still matches to within its own tolerance.
  - Unlike Reinhard at `w = 1.0`, Hable has no identity setting.
- **Neutral:**
  - Hable at its defaults is darker than Reinhard at its defaults (1.0 maps to about 0.304
    against 0.531). That is the published curve, with no bias; `exposure` moves it.

## Validation

- `SPEC-127`'s oracle agrees within 1 `f32` ulp and is shown red on each designed fault.
- The new hashes agree between the arm64 recording and the x86_64 CI leg.
- `TONE_MAP_COMMITTED` and every other existing hash are unchanged.

Revisit:
- if the new hashes disagree across arches;
- if a consumer wants the bias or the slide constants back, which would be a new curve or a
  version bump, not a silent change.

## Open questions

None for the build. The maintainer reviews items 2 and 4 (the post's constants, and leaving
out the bias, ×16 and gamma) in the design PR.

## References

- Related specs: SPEC-127 (this), SPEC-101, SPEC-128
- Related decisions: DEC-089, DEC-105, DEC-033, DEC-009, DEC-021
- Source: John Hable, "Filmic Tonemapping Operators", filmicworlds.com, 5 May 2010,
  http://filmicworlds.com/blog/filmic-tonemapping-operators/ (read 2026-12-30). The page
  prints the operator as a one-line shader expression with its constants and states no
  licence for the code; this library takes the formula and constants only and evaluates its
  own algebraically equal form.
