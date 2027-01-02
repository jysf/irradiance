---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-110
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-002
repo:
  id: irradiance

created_at: 2026-12-31
supersedes: null                   # additive; extends DEC-049's sealed Sensor and DEC-012's interpretation class to three new tags
superseded_by: null
status: proposed                   # proposed at SPEC-132's design, 2026-12-31; accepted at its ship
deciders: [claude]

affected_scope:
  - src/ifd.rs
  - src/bin/irr.rs
  - tests/exposure_noise.rs
  - tests/exposure_noise_oracle.rs
  - fuzz/fuzz_targets/ifd.rs
  - projects/PROJ-002-bayer-colour-develop/specs/SPEC-132-report-baselineexposure-and-noiseprofile-on-sensor.md

tags:
  - metadata
  - sensor
  - baseline-exposure
  - noise-profile
  - api
  - stage-049
---

# DEC-110: `Sensor` reports `BaselineExposure`, `BaselineExposureOffset` and `NoiseProfile` as written, and nothing applies them

## Decision

1. **Where the values live.** Three new public fields on `irradiance::ifd::Sensor`, which is
   already `#[non_exhaustive]` (`DEC-049`), so the change is additive:
   - `baseline_exposure: Option<Rational>` — DNG `BaselineExposure` (tag 50730), from `IFD0`.
   - `baseline_exposure_offset: Option<Rational>` — DNG `BaselineExposureOffset` (tag 51109),
     from `IFD0`.
   - `noise_profile: Option<NoiseProfile>` — DNG `NoiseProfile` (tag 51041), from the sensor
     IFD, falling back to `IFD0`.

   Three public tag constants join the others in `src/ifd.rs`: `TAG_BASELINE_EXPOSURE = 50730`,
   `TAG_BASELINE_EXPOSURE_OFFSET = 51109` and `TAG_NOISE_PROFILE = 51041`.

2. **The types.**
   - The two exposures keep the existing `Rational` (`num: i32`, `den: i32`), **verbatim and not
     reduced**: the Leica M Monochrom writes `0/1000` and the Pentax K-3 III `-33177/65536`, and
     those exact pairs are what the oracle compares.
   - `NoiseProfile` is a new `#[non_exhaustive]` struct with one field for now,
     `functions: Vec<NoiseFunction>`, in file order, and one method,
     `for_plane(&self, plane: usize) -> Option<NoiseFunction>`. With one function it returns
     that function for every plane index. With more than one it returns `functions.get(plane)`.
     `#[non_exhaustive]` leaves room for later fields (for example which IFD the profile came
     from, or a profile derived from `BaselineNoise`) without a break.
   - `NoiseFunction` is a plain `Copy` struct with two public fields, `scale: f64` and
     `offset: f64`, named as the DNG specification names them. (SPEC-104 added it to
     `src/ifd.rs` first, in this shape, per `DEC-111` item 8; SPEC-132 reuses it.) It is **not**
     `#[non_exhaustive]`: the DNG noise model is fixed at exactly these two numbers, and callers
     (and the writer's later `NoiseProfile` input, SPEC-104) must be able to build one.
   - Both derive `Debug, Clone, PartialEq`; `NoiseFunction` also derives `Copy`. Neither
     derives `Eq`, since they hold `f64`.

3. **Which IFD.**
   - `BaselineExposure` and `BaselineExposureOffset` are read from `IFD0` only. That is where the
     DNG specification places them, and where all 12 manifest DNGs that carry `BaselineExposure`
     have it (probed 2026-12-31). `BaselineExposureOffset` may also sit in an extra camera
     profile IFD; irradiance reads no extra profiles, and the `IFD0` value belongs to the
     `IFD0` profile whose matrices `Sensor` already reports.
   - `NoiseProfile` is read from the sensor IFD first, because the specification places it in
     the raw IFD. If the sensor IFD has no well-formed value, it is read from `IFD0`. The Pixel
     3a has it in `IFD0` only, and Adobe `dng_validate` 1.7.1 accepts that without a warning.
     When the sensor IFD is `IFD0`, one read is made.

4. **Absent is `None`; there is no refusal.** An absent tag is `None` and is not recorded.
   irradiance does not fill in a default: the DNG defaults (0 EV, and a noise profile derived from
   `BaselineNoise`) are documented for the caller, not invented in the struct.

5. **Malformed is interpretation-class (`DEC-012`, `DEC-015`).** A present tag of the wrong
   shape sets its field to `None`, records its tag number in `malformed_tags`, and never fails
   `Container::sensor()` or any develop. These tags are not consumed by any develop path, so
   `DEC-078`'s develop refusal does not apply to them, and they must not be added to it.
   Malformed means:
   - `BaselineExposure`, `BaselineExposureOffset`: any type other than `SRATIONAL` or `RATIONAL`,
     a count other than exactly 1, a zero denominator, or an unreadable payload. This is the
     existing `ifd0_colour_rationals(tag, Some(1), ..)` rule (`src/ifd.rs:2225`). `RATIONAL` is
     accepted because its value is unambiguous, as for the colour matrices.
   - `NoiseProfile`: any type other than `DOUBLE` (12), a count other than 2 or
     `2 × ColorPlanes`, any value that is not finite, a `scale` that is not greater than 0, an
     `offset` that is less than 0 (so `-0.0` is accepted and kept with its sign bit), or an
     unreadable payload. `ColorPlanes` is the value `sensor()` already computes for the colour
     tags (`src/ifd.rs:2648`): the `CFAPlaneColor` count on a CFA plane, 3 when that did not
     read, and `SamplesPerPixel` otherwise. The count is capped by the existing
     `MAX_TAG_VALUES` before any allocation.
   - For `NoiseProfile`, the `DEC-015` rule applies: if the sensor IFD's value is malformed and
     `IFD0` gives a well-formed one, the field takes `IFD0`'s value and `TAG_NOISE_PROFILE` is
     **not** recorded. It is recorded only when the value was lost.

6. **"Out of range".** The DNG specification bounds neither exposure tag, so any well-formed
   rational is reported as written, including `i32::MIN` numerators and negative denominators.
   The noise model's bounds (`scale > 0`, `offset ≥ 0`, finite) are part of rule 5. The only other
   range is the tone mapper's: see rule 7.

7. **One convenience, and no multiplier.** `Sensor::baseline_exposure_ev(&self) -> f64` returns
   `BaselineExposure + BaselineExposureOffset` in stops, each term `num as f64 / den as f64`, an
   absent or malformed term counting as `0.0` (the DNG default). Two IEEE divisions and one
   addition in `f64`, no fused multiply-add, so the result is the same on every platform
   (`DEC-033`'s basic-operations rule). irradiance does **not** return `2^ev`: `src/tone.rs`
   runs no transcendental (its source scan forbids `exp2` and `powf`), and `exp2` from the
   platform's maths library is not guaranteed identical across targets. The caller does:

   ```rust
   let ev = sensor.baseline_exposure_ev() + user_ev;
   let mut options = irradiance::tone::ToneMapOptions::default();
   options.exposure = 2f64.powf(ev);
   irradiance::tone::tone_map_f32_into(&scene_linear, &mut out, &options)?;
   ```

   `ToneMapOptions::exposure` is a linear multiplier accepted in `TONE_MAP_PARAM_MIN..=
   TONE_MAP_PARAM_MAX`, that is `2^-24..=2^24`. So a total beyond ±24 stops is refused by
   `tone_map_f32_into` with `Error::InvalidToneMapExposure`, not by the metadata read. The
   rustdoc on `baseline_exposure_ev` says this.

8. **Report only.** No develop, tone, mixer or writer path reads the new fields. Every existing
   output, pin and determinism hash is unchanged, and `DEVELOP_VERSION` and `TONE_MAP_VERSION`
   do not move.

9. **Reading `DOUBLE`.** The reader gains a crate-private `Container::doubles(&Entry) ->
   Result<Vec<f64>, Error>`. It checks the type before touching the payload, caps the count,
   reads the payload through the existing bounds-checked `payload()`, and builds each value with
   `f64::from_bits` from 8 bytes in the file's byte order. It does no float arithmetic. It stays
   `pub(crate)` so the public surface grows by the fields and types above only.

## Context

IR-REVIEW-01 (2026-12-30), finding R4: the writer can write `BaselineExposure`, but `Sensor`
does not report it, so a caller can reach it only through raw tag access. The value is non-zero
on the K-3 III Monochrome (-0.51 EV), the M10 (-0.78), and the Pixels (+0.34, +0.58, +0.90).
Onyx (the mono app) and the Leica colour app both want to start a develop from it rather than
guess. `NoiseProfile`, on the Canon and the three Pixels, gives later noise-aware work a real
input. The review's acceptance: exact agreement with exiftool on every held file, malformed
values refused, no pixel changes. Owner: irradiance reports, Onyx applies.

## Alternatives Considered

- **A separate `Container::rendering_hints()` returning its own struct.**
  - Why rejected: it repeats the sensor-IFD selection and the `IFD0` colour reads `sensor()`
    already does, and callers already take every `IFD0` colour tag from `Sensor`. `DEC-049`
    sealed `Sensor` so that fields like these are additive.
- **`f64` fields for the exposures.**
  - Why rejected: lossy. The rational is the file's exact value, and the oracle compares it
    exactly. The `f64` is one call away in `baseline_exposure_ev`.
- **Refuse the file (or the develop) on a malformed tag.**
  - Why rejected: a value nobody in irradiance consumes must not cost a file. The K-3 III
    already ships a malformed tag (`BlackLevelRepeatDim`). The review's "refused" is met by
    never reporting a wrong value: a malformed tag is `None` and listed in `malformed_tags`.
- **Apply `BaselineExposure` in the develop.**
  - Why rejected: out of scope by the review's own terms, and it would move every pin. The
    starting look belongs to the app.
- **Return the multiplier `2^ev`.**
  - Why rejected: it needs a transcendental that is not guaranteed bit-identical across
    platforms, and `tone` deliberately has none. The caller owns that step and its precision.
- **`Vec<[f64; 2]>` or a tuple for the noise profile.**
  - Why rejected: unnamed pairs invite a swapped scale and offset, which differ by about 100×
    on the held files.
- **Fill in the DNG defaults (0 EV; a profile from `BaselineNoise`).**
  - Why rejected: it hides whether the file said anything. The caller can apply a default in
    one line; the reverse is impossible.

## Consequences

- `Sensor::test_fixture()` sets the three fields to `None`.
- `irr ifd` prints the three fields (AGENTS.md §11, "ship the reader with the field").
- SPEC-104 (PROJ-007) writes `NoiseProfile` from `&[NoiseFunction]` (`DEC-111` item 8), with the
  same validity rule as rule 5, so a read profile can be written back unchanged and every written
  profile reads back. This DEC does not change the writer.
- `BaselineNoise`, `BaselineSharpness` and `LinearResponseLimit` stay unreported. Each would be
  one more additive field under this same rule.
- Confidence is 0.85, not higher, because no held file carries `BaselineExposureOffset` or a
  malformed instance of any of the three tags, so those paths rest on synthetic fixtures alone.
