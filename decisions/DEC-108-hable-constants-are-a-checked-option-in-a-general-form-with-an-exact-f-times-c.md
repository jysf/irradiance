---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-108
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

created_at: 2026-12-31
supersedes: null                   # additive; DEC-107 stays active and unamended: it is the rule at the default constants
superseded_by: null
status: accepted                   # proposed at SPEC-130's design, 2026-12-31; accepted at its ship
deciders: [claude, jysf]

affected_scope:
  - src/tone.rs
  - src/lib.rs
  - tests/tone_map.rs
  - tests/tone_map_oracle.rs
  - tests/determinism.rs
  - projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-130-tunable-hable-constants.md

tags:
  - tone
  - tone-map
  - hable
  - determinism
  - f32
  - stage-047
---

# DEC-108: Hable's constants are a checked option, in a general cancellation-free form with an exact F·C

## Decision

1. **An option, not a new curve.** `ToneMapOptions` gains a field `hable: HableConstants`, a
   `#[non_exhaustive]` struct of six `f64` fields `a`, `b`, `c`, `d`, `e`, `f`. Its
   `Default` is the 2010 post's values (A 0.15, B 0.50, C 0.10, D 0.20, E 0.02, F 0.30,
   `DEC-107` §2), so `ToneMapOptions::default()` and every existing call keep their output. A
   caller builds one from `Default` and sets fields, as for `ToneMapOptions` (`DEC-058`).
   `ToneMapCurve` does not change: a `Hable(HableConstants)` variant would change the variant's
   shape and drop the enum's `Eq` (an `f64` is not `Eq`), which breaks 0.3.2 callers. The
   field is read only when `curve` is `Hable`.

2. **Accepted constants: the curve is strictly increasing on every `t ≥ 0`, whatever the
   exposure and white point.** Each constant is checked against its own range, in the order
   A, B, C, D, E, F, then one joint condition:

   | Constant | Accepted |
   |---|---|
   | A, B, D, F | finite, in `[2⁻²⁴, 2²⁴]` (`TONE_MAP_PARAM_MIN..=TONE_MAP_PARAM_MAX`) |
   | C | finite, in `[2⁻²⁴, 1]` |
   | E | finite, in `[0, 2²⁴]` (`-0.0` is accepted and acts as `0.0`) |
   | joint | `E < F·C`, with `F·C` the `f64` product |

   Why these and not wider. Over a common denominator the operator is
   `N(t) / (F·G(t))` with `N(t) = t(p·t + q)`, `G(t) = t(A·t + B) + DF`, `p = (F − E)A` and
   `q = (FC − E)B` (`DEC-107` §3). With A, B, D, F positive, `G > 0` on `t ≥ 0`, and the sign
   of the derivative is the sign of `(pB − qA)·t² + 2pDF·t + qDF`. Its constant term is
   positive exactly when `E < FC`, and its leading coefficient `ABF(1 − C)` is non-negative
   exactly when `C ≤ 1`; then `p > 0` too, so every coefficient is non-negative and the curve
   is strictly increasing from `h(0) = 0` on all of `t ≥ 0`. What monotonicity itself needs
   is `C ≤ 1` and `E ≤ FC`, not both with equality: with `C > 1` the curve turns down beyond
   some `t`, and with `E > FC` it starts negative. At `E = FC` exactly, `q = 0` and the
   numerator is `pB·t² + 2pDF·t`, still positive for `t > 0` while `p > 0` (that is, unless
   `C = 1` as well, when `p = q = 0` and the curve is zero). The rule keeps the strict
   `E < FC` because it also gives a positive slope at 0 and the magnitude bound below, which
   needs `q > 0`. (Reworded at SPEC-130's ship, verify FU-4; the rule is unchanged.) The rule does not depend on `w` or `e`, so a constant set that is accepted is
   accepted at every white point and exposure. The magnitude bounds keep every intermediate a
   normal finite `f64` for every accepted set, exposure, white point and input (the smallest
   is above `2⁻⁴⁰⁰`, the largest below `2⁹⁷`), so `h(w)` is never zero or infinite.

3. **Refusal.** A constant outside its range, or a set failing the joint condition, gives the
   new `Error::InvalidHableConstant { constant, value }`, naming the first failing constant
   in the order above (`'A'` to `'F'`) and its value as given; the joint condition names
   `'E'`. `ErrorKind::CallerError` (`DEC-051`). It is checked third, after the exposure and
   the white point and before the buffer length and the input scan (`DEC-089` §2's order,
   extended), so on any refusal `dst` is not written. With `curve` not `Hable` the constants
   are not checked.

4. **The arithmetic.** At exactly the default constants (all six equal to the post's values)
   the curve is `DEC-107`'s rule, unchanged: the integer form
   `(t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)`. For any other accepted set,
   once per call, in `f64` basic operations:

   ```text
   p           = (F - E) * A
   (fch, fcl)  = two_product(F, C)          F*C = fch + fcl exactly
   q           = ((fch - E) + fcl) * B
   df          = D * F
   g(t)        = (t * (p * t + q)) / (t * (A * t + B) + df)
   ```

   and per sample, exactly as `DEC-107` §3:

   ```text
   if x <= 0.0 -> +0.0
   l = f64::from(x) * e
   if l >= w   -> 1.0
   out = (g(l) / g(w)) as f32
   ```

   - `g` is `F` times the operator. `F` cancels in the ratio, so it is dropped: one rounding
     fewer, the same function.
   - `two_product` is Dekker's exact product (1971) with Veltkamp's split, in basic operations
     only, no fused multiply-add:

     ```text
     split(a)          = (h, a - h) where c = 134217729.0 * a, h = c - (c - a)
     two_product(a, b) = (a * b, ((ah * bh - a * b) + ah * bl + al * bh) + al * bl)
     ```

     It is exact for every accepted F and C (no product overflows or underflows in that
     range).
   - Why the exact product. Without it, `F·C − E` cancels when E is close to `F·C`: the
     rounding of `F·C` becomes most of `q`. With E 2⁻⁴⁰ below `F·C` (the other constants the
     post's), the rounded product is more than 1 ulp from the exact curve on 518,601,861 to
     792,488,809 inputs per option set, by up to 1,024 ulps; at 2⁻²⁰ below it is still within
     1 ulp. The exact product is within 1 ulp everywhere, at every constant set tried. The subtraction `fch − E` is then
     exact whenever cancellation could matter (Sterbenz), and adding `fcl` back rounds once.
   - The near-zero cancellation of the post's literal form (`DEC-107` option A) does not come
     back: `g(t) ≈ t·q/df` near zero, a product, not a difference.
   - `DEC-033`'s basis: `+ − × ÷` only, no transcendental, no `mul_add`. Unlike the integer
     form, this one is not FMA-blind: contracting every `a·b + c` in `g` moves 1,823 outputs by
     1 ulp at the GDC set at white point 11.2 (over every non-negative finite `f32`). Rust never
     contracts on its own; the source scan's `mul_add` ban is the pin, and the new hashes catch
     a contraction that reaches their input.

5. **Why the integer form stays at the defaults.** The general form at the default constants
   is not bit-identical to the integer form: over every non-negative finite `f32` it differs by
   1 ulp on 1,247 inputs at the default white point and on 147,925 at white point 4 (never more
   than 1 ulp, and both are within 1 ulp of the exact curve). Using it for the defaults would
   move Hable's default output, which SPEC-127 ships and `HABLE_COMMITTED` pins. So the
   defaults keep `DEC-107`'s rule, and every other set takes the general form. The switch is a
   six-field equality test, once per call. A set one `f64` ulp away from the defaults takes the
   general form and may differ from the default output by 1 `f32` ulp on a few inputs; that is
   the documented boundary.

6. **Determinism and `TONE_MAP_VERSION`.** `TONE_MAP_VERSION` stays `"1"`: no existing output
   changes (Hable's defaults keep their bits, Reinhard is untouched), which `HABLE_COMMITTED`,
   `TONE_MAP_COMMITTED` and the non-dyadic hash prove. The general form's operation order,
   including `two_product`, is part of the versioned arithmetic from this release on: new
   hashes at two non-default sets pin it, and a later change to it bumps the version, as for
   any curve. A caller may rely on the same bits for the same constants, exposure, white point
   and input across arches and across releases with the same `TONE_MAP_VERSION`.

## Context

`DEC-107` fixed Hable's six constants to the 2010 post's values and evaluated them in an exact
integer form. The maintainer asked on 2026-12-30 for the constants to be tunable, and `PROJ-008`'s
brief moved that non-goal into `STAGE-047` (SPEC-130). Three questions needed answers: which
constant sets keep the curve well defined, whether `DEC-107`'s cancellation-free rewrite
generalises without losing precision, and how to keep today's default output.

The design probe (SPEC-130, "Design probe") compared the rule with a double-double evaluation
of the exact operator (about 106 significant bits, basic operations only) over every one of the
2,139,095,040 non-negative finite `f32` inputs, at eleven constant sets (the post's, the GDC
slide set, E 0, C 1, E close to F with C 1, E close to F·C, and the range corners) and seven
exposure and white-point pairs each.

## Alternatives Considered

- **Option A: a `Hable(HableConstants)` variant, or a second variant `HableTuned(..)`.**
  - Why rejected: `ToneMapCurve` derives `Eq`, and an `f64` payload cannot be `Eq`. Dropping
    `Eq` breaks 0.3.2 callers; a second Hable variant splits one curve into two names.
- **Option B: check the curve on `[0, w]` only, so C above 1 is allowed for small W.**
  - Why rejected: the check would depend on `w` and `e`, and the bound has a square root in it.
    The post's C is 0.10; C above 1 is outside any published Hable set. A `w`-free rule is
    simpler to state and to test.
- **Option C: the general form with a rounded `F·C`.**
  - Why rejected: more than 1 ulp off on degenerate sets (7,961 of the oracle's 32,653 points at
    E 2⁻⁴⁰ below `F·C`). The exact product costs seven multiplies and ten additions or subtractions, once per call.
- **Option D: the general form everywhere, the defaults included.**
  - Why rejected: it moves Hable's default output by 1 ulp on 1,247 to 147,925 inputs per white
    point, and with it `HABLE_COMMITTED` and `TONE_MAP_VERSION`. Hable is unreleased, but the
    stage's success criterion is that the default bits do not move.
- **Option E: refuse sets with E close to `F·C`, instead of the exact product.**
  - Why rejected: an arbitrary closeness bound, and the post's own set has E at two thirds of
    `F·C`.
- **Option F: always check the constants, whatever the curve.**
  - Why rejected: extended Reinhard never reads them, and a Reinhard call should not fail on a
    field it ignores.
- **Option G (chosen):** items 1–6.

## Consequences

- **Positive:**
  - A caller can shape Hable's shoulder and toe through the same entry and options, and the
    default output is the one SPEC-127 ships.
  - Every accepted set gives a strictly increasing curve into `[0, 1]`, within 1 ulp of the
    exact operator, by the probe over every input.
- **Negative:**
  - Two evaluation paths for one curve; the switch between them is a public, tested boundary.
  - A new `Error` variant (additive; `Error` is `#[non_exhaustive]`).
- **Neutral:**
  - The default constants' rule is still `DEC-107`'s, word for word.

## Validation

- SPEC-130's oracle (a double-double evaluation of the exact operator) agrees within 1 `f32`
  ulp at every tested set and is shown red on each designed fault with pre-registered counts.
- `HABLE_COMMITTED`, `TONE_MAP_COMMITTED` and every other existing hash are unchanged.
- The new hashes agree between the arm64 recording and the x86_64 CI leg.

Revisit:
- if a consumer needs C above 1 or E at or above `F·C`, which would be a `w`-dependent rule;
- if the new hashes disagree across arches.

## Open questions

None for the build. The maintainer reviews item 1 (the option's shape) and item 2 (the
accepted ranges) in the design PR.

## References

- Related specs: SPEC-130 (this), SPEC-127, SPEC-101
- Related decisions: DEC-107, DEC-089, DEC-058, DEC-051, DEC-033, DEC-009, DEC-021
- Sources: John Hable, "Filmic Tonemapping Operators", filmicworlds.com, 5 May 2010 (the
  operator and its six constants, as `DEC-107`); T. J. Dekker, "A floating-point technique for
  extending the available precision", Numerische Mathematik 18 (1971), 224–242 (the exact
  product and the split by `2²⁷ + 1`, attributed there to Veltkamp). Both are published
  descriptions; no implementation was read.
