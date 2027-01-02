# Changelog

All notable changes to this app. Newest at top.

Keep an `## [Unreleased]` section on top and add entries under it as you work —
the patch lane files fixes here (`[Unreleased] → Fixed`), and a release spec
(DEC-006) promotes the section to a version heading when it cuts the tag.

## [Unreleased]

### Added

- **`Sensor` reports `BaselineExposure`, `BaselineExposureOffset` and `NoiseProfile`**
  (SPEC-132, PROJ-002, DEC-110; IR-REVIEW-01 R4). Three new fields, as the file writes them:
  `baseline_exposure` and `baseline_exposure_offset` (`Option<Rational>`, from `IFD0`, not
  reduced) and `noise_profile` (`Option<NoiseProfile>`, from the sensor IFD, else `IFD0`, each
  `f64` bit for bit). `NoiseProfile::for_plane` returns a plane's `NoiseFunction`, and
  `Sensor::baseline_exposure_ev()` returns the total in stops, for a caller to pass to
  `tone::ToneMapOptions::exposure` as `2f64.powf(ev)`. New constants `TAG_BASELINE_EXPOSURE`,
  `TAG_BASELINE_EXPOSURE_OFFSET` and `TAG_NOISE_PROFILE`. A malformed tag costs its field and
  is listed in `malformed_tags`; it never fails the file. Nothing in irradiance applies the
  values, so every develop, tone and writer output is unchanged. `irr ifd` prints them.
- **The DNG writer writes a Bayer colour plane** (SPEC-102, PROJ-007, DEC-090; feature
  `write`). `WriteOptions::cfa` takes a borrowed `dng::write::CfaPattern`
  (`CfaPattern::new(repeat_dim, pattern)`, plane colours red, green, blue by default), and
  the file becomes a CFA DNG at any of the three framings. Three more fields:
  `color_matrix_1` (required with a CFA), `as_shot_neutral` (optional), and
  `black_level_exact`, a `RATIONAL` `BlackLevel` that also works for a monochrome plane.
  Values and the pattern are written verbatim, and every photosite keeps its colour across a
  cut. The four 2x2 Bayer phases are accepted; any other valid pattern is the new
  `Error::UnsupportedCfaForWriting` (`Unsupported`). Eight new `WriteInputError` reasons:
  `BlackLevelBothForms`, `CfaRepeatDimInvalid`, `CfaPatternCount`, `CfaPlaneColorInvalid`,
  `CfaPatternColorInvalid`, `MissingColorMatrix`, `ColorTagCount` and `ColorTagWithoutCfa`.
  A CFA write whose active area starts at an odd row or column refuses `OpcodeList1`'s
  `FixBadPixelsConstant` under a framing that cuts, because the cut would shift the Bayer
  phase it names; full-sensor framing writes it. A write with no CFA is byte-identical to
  before.
- **The DNG writer writes every colour tag the develop reads** (SPEC-103, PROJ-007, DEC-109;
  feature `write`). Ten more optional `WriteOptions` fields, all for a CFA plane:
  `color_matrix_2`, `camera_calibration_1`, `camera_calibration_2`, `analog_balance`,
  `calibration_illuminant_1`, `calibration_illuminant_2`, `camera_calibration_signature`,
  `profile_calibration_signature`, `forward_matrix_1` and `forward_matrix_2`. Values are
  written as given. Only their shape is checked, with the existing `WriteInputError`
  reasons, and each tag is refused without a CFA. A colour DNG re-written with all the
  tags it carries now develops through `develop_color_into` to the same bytes as its source.
  There is one exception, when the source stores pixels outside its active area and the
  framing cuts them off (`FullActiveArea` and `StandardCrop`): an output that reaches the
  active area's edge can differ there, in the outermost 3 rows and columns, or a little
  further in with bad-pixel repair or a lens warp. `AsShotWhiteXY` and the raw digests are
  not written. A write that gives none of the ten is byte-identical to before.
- **The DNG writer writes the raw-image tags other converters read** (SPEC-104, PROJ-007,
  DEC-111; feature `write`). Nine more optional `WriteOptions` fields, for a monochrome or a
  CFA plane: `linearization_table`, `default_scale`, `anti_alias_strength`, `shadow_scale`,
  `best_quality_scale`, `raw_data_unique_id`, `noise_profile`, `default_user_crop`, and
  `bayer_green_split`, which needs a CFA. Values are written exactly as given, unreduced and
  bit for bit, and only their shape is checked. The new public type `ifd::NoiseFunction`
  (`scale` and `offset`) is one function of a `NoiseProfile`. Four new `WriteInputError`
  reasons: `LinearizationTableLength`, `NoiseProfileCount`, `NoiseProfileInvalid` and
  `DefaultUserCropInvalid`. `DefaultUserCrop` is written only under `Framing::StandardCrop`.
  irradiance writes a `LinearizationTable` but still refuses to develop a file that carries
  one. Copy a source's `RawDataUniqueID` only when you write all of its raw samples,
  unchanged; a framing that cuts some off does not. A write that gives none of the nine is
  byte-identical to before.
- **Tunable Hable constants** (SPEC-130, PROJ-008, DEC-108). `tone::HableConstants`
  holds Hable's A to F (shoulder strength, linear strength, linear angle, toe strength, toe
  numerator, toe denominator), `#[non_exhaustive]` and built from `Default`, which is the
  2010 post's set. `tone::ToneMapOptions::hable` carries it and is read only under
  `ToneMapCurve::Hable`. A, B, D and F must be finite in `[2^-24, 2^24]`, C in
  `[2^-24, 1]`, E in `[0, 2^24]`, and E below `F*C`, so every accepted curve is strictly
  increasing; otherwise the new `Error::InvalidHableConstant` (`CallerError`) names the
  first failing constant, checked third, after the exposure and the white point. At the
  defaults the output is unchanged, bit for bit; any other set is evaluated in a general
  cancellation-free form with `F*C` computed exactly, within 1 `f32` ulp of the exact
  operator. `TONE_MAP_VERSION` stays `"1"`.
- **Hable as a second tone-map curve** (SPEC-127, PROJ-008, DEC-107).
  `tone::ToneMapCurve::Hable` is John Hable's Uncharted 2 filmic operator ("Filmic
  Tonemapping Operators", 2010; A 0.15, B 0.50, C 0.10, D 0.20, E 0.02, F 0.30),
  normalised at the white point, with a default white point of 11.2. It goes through
  `tone_map_f32_into` with the same options, ranges and refusals as extended Reinhard.
  The library evaluates the operator in an algebraically equal, cancellation-free form,
  `(t * (42t + 5)) / (t * (45t + 150) + 18)`, in `f64` basic operations with one cast;
  the post's exposure bias 2.0, its ×16 input scale and its display gamma are not part
  of the curve. `ToneMapOptions::default()` is still extended Reinhard, every existing
  output is unchanged and `TONE_MAP_VERSION` stays `"1"`.
- **An optional sharper kernel for the lens-correction warp** (SPEC-129, PROJ-002, DEC-106).
  `DevelopOptions::warp_kernel` takes a `warp::WarpKernel`: `Bilinear`, the default, or
  `CatmullRom`, a 4x4 cubic that keeps more fine detail. It also keeps more noise, can
  overshoot next to hard contrast (never by more than 9/32 of the local range; the result is
  clamped to `[0, 65535]`), and is slower. It applies
  to the monochrome develop and the developed mix; the colour develop stays bilinear, and
  without a warp the option has no effect. `warp::apply_warp_with_into` is the same choice
  for a caller that warps a plane itself. Default output is byte-identical, and
  `DEVELOP_VERSION` stays `"9"`.
- **Tests that measure how good the developed picture is** (SPEC-131, PROJ-002).
  `tests/image_quality.rs` develops synthetic pictures whose true values are known and
  checks detail, neutral fringing and noise against two-sided limits, for the demosaic, the
  developed mix, the colour develop and both warp kernels. An improvement fails too, so that
  it is seen and recorded. No library change.

### Changed

- The tone module's source scan for banned calls (transcendentals and `mul_add`) now
  also finds the path-call forms, such as `f64::mul_add(..)` and `map(f64::sqrt)`
  (SPEC-101/FU-3). A non-dyadic extended-Reinhard determinism hash (exposure 1.3, white
  point 11.2) is added (SPEC-101/FU-2). Tests only; no library behaviour changes.
- The Catmull-Rom warp kernel's tests now count worker-thread allocations, pin the order of
  its sums and check its documented overshoot (SPEC-129/FU-1 to FU-3). Tests and docs only.
- Docs corrected, no behaviour change. `Framing::FullActiveArea` no longer claims to return
  "every recorded photosite": most Leica Q2 Monochrom files examined end in up to 18 rows that
  are not image data. The demosaic docs, `DEC-031` and the provenance ledger now say that the kernel is
  a variant of Hamilton-Adams, with half the patent's colour correction in red and blue.

## [0.3.2] - 2026-12-30

### Added

- **A scene-linear `f32` tone map** (SPEC-101, PROJ-008, DEC-089).
  `tone::tone_map_f32_into` maps finite `f32` of any sign and magnitude, such as the
  unclamped plane `color::srgb_linear_plane_f32_into` emits, into display-linear
  `[0, 1]` through Reinhard et al.'s extended operator (2002, Eq. 4), per sample, in
  `f64` basic operations with one cast. Values above 1.0 now roll off instead of
  clipping at white. New items: `ToneMapOptions` (`curve`, `exposure` default 1.0,
  `white_point` default `None`, meaning the curve's own white point),
  `ToneMapCurve::ExtendedReinhard` (default white point 4.0, `default_white_point`),
  `TONE_MAP_VERSION` (`"1"`), and `TONE_MAP_PARAM_MIN` / `TONE_MAP_PARAM_MAX`, the
  inclusive range `[2^-24, 2^24]` for exposure and white point. Negatives and `-0.0`
  map to `+0.0`. Three new `Error` variants, all `CallerError`:
  `InvalidToneMapExposure`, `InvalidToneMapWhitePoint` and `NonFiniteToneMapInput`
  (the lowest index holding NaN or an infinity); nothing is written on a refusal.
  `Error` is `#[non_exhaustive]`, so this is additive. No existing function, table,
  `develop_into` output or determinism hash changes.
- **sRGB encoders for display-linear `f32`** (SPEC-128, PROJ-008, DEC-105).
  `tone::encode_srgb16_from_f32_into` and `tone::encode_srgb8_from_f32_into` encode
  `[0, 1]` `f32`, such as `tone_map_f32_into`'s output, to 16-bit and 8-bit sRGB. Each
  sample is quantised to `u16` full scale by round half up in `f64` and looked up in the
  same committed tables `encode_srgb16_into` / `encode_srgb8_into` use, so the output
  equals those encoders applied to the quantised value, bit for bit. Negatives and
  `-0.0` encode as black; values at or above 1.0 clip to white, so call
  `tone_map_f32_into` first to roll highlights off. One new `Error` variant,
  `NonFiniteSrgbEncodeInput` (`CallerError`), naming the lowest index holding NaN or an
  infinity; the length is checked first and nothing is written on a refusal.
  `TONE_MAP_VERSION` now also names the quantiser and stays `"1"`. No existing
  function, table or determinism hash changes.

## [0.3.1] - 2026-12-10

### Fixed

- **The colour entries skip an optional opcode whose parameter block cannot be read**
  (SPEC-126, PROJ-006, DEC-104). The colour develop, the sensor-geometry and mixed planes
  and the developed mix skip an optional opcode in `OpcodeList1` or `OpcodeList3` whose
  parameter block cannot be read, as 0.2.7 did; 0.3.0 refused such a file with
  `MalformedOpcodeParams`. A mandatory opcode with a bad block, a list with broken framing
  and an `OpcodeList2` `GainMap` are still refused, the mono develop stays strict, and the
  public parsers are unchanged. A skipped first instance applies nothing and a later
  well-formed one does not take over. No file that developed before changes, so
  `DEVELOP_VERSION` stays `"9"`; there is no new public item, so this is a patch-level
  change. It corrects the 0.3.0 release note that named the refusal.
- **The 0.3.0 code-review findings in the library** (PATCH-010, PROJ-006). No valid
  file's decoded pixels change, `DEVELOP_VERSION` stays `"9"` and `MONO_MIX_VERSION` `"1"`.
  - `develop::scratch_len`, the caller-scratch check and the allocating develop now agree
    on the largest scratch they accept (a `u16` array that fits `isize::MAX` bytes).
    Before, a sizing request near 2^62 samples passed the sizing API and then panicked
    in the allocating develop; it now returns `DevelopScratchWrongLength` before any
    allocation.
  - A mandatory `WarpRectilinear` with tangential terms under the mono `StandardCrop` is
    refused before the first pass, not after the normalisation workers have written the
    scratch.
  - The lossless-JPEG decoder keeps the frame's component identifiers and validates the
    scan's selectors. An unknown or repeated selector is the new
    `Error::LjpegInvalidScanComponent` (`Corrupt`), and a scan in another order than the
    frame is the new `Error::LjpegUnsupportedScanComponentOrder` (`Unsupported`). Such a
    stream used to decode, silently, and a reordered one with its columns swapped.
    `Error` is `#[non_exhaustive]`, so this is additive; a caller that matches every
    `Error` variant must handle the two.
  - The internal `irr ifd` layer-0 line uses the library's strip arithmetic and reports
    "not applicable" for compressed and tiled planes. It printed "differs" for every
    padded or multi-strip plane that decodes.
- **The semver gate runs the default feature surface** (PATCH-011, PROJ-006). The first
  run of `scripts/semver-checks-guarded.sh` passes `--default-features` explicitly. Before,
  cargo-semver-checks' heuristic also enabled the opt-in `write` feature there, so an API
  moved behind `write` was invisible to both runs. A red-proof shows the default run catching
  it. `just semver-check-offline` defaults to baseline 0.3.0 (it was 0.2.7). Tooling only.

- **Post-0.3.0 tooling and test signals** (PATCH-009, PROJ-006). Tooling, tests and
  documentation; no library behaviour, public API or pixel output changes, and
  `DEVELOP_VERSION` stays `"9"` and `MONO_MIX_VERSION` `"1"`.
  - `just semver-check-offline` and `just semver-check` take a `release_type`
    (default `minor`, or `patch`; `major` and anything else are refused) and pass it
    to cargo-semver-checks. Before, the tool read 0.2.7 to 0.3.0 as a major change,
    ran 0 checks and exited 0. A shared guard script fails any feature set's run that
    does not report a positive number of checks, coloured output included.
  - `just semver-check-offline` refuses up front when there is no `Cargo.lock` (it is
    gitignored, so a fresh worktree has none) and names the main checkout's lock to
    copy in; with a lock, every locked package must already be in the local cache. It
    never resolves, writes a lock or downloads.
  - The release runbook (the release-spec template and AGENTS.md) says to publish
    from a fresh worktree of the tagged commit, or run `cargo update` first, so the
    packaged lock pins no yanked package.
  - `tests/readme_examples.rs` compiles each of the README's Rust examples and fails
    when a README block and its copy differ, or when the README's block count changes.
  - `DEVELOP_VERSION`'s rustdoc for `"9"` names SPEC-098's colour change: an optional
    first `FixBadPixelsConstant` is now applied, and a malformed optional
    `FixBadPixelsConstant`, `GainMap` or `WarpRectilinear` in `OpcodeList1` is refused.
    *Release correction (SPEC-126):* a malformed optional opcode in `OpcodeList1` or
    `OpcodeList3` is skipped by the colour entries from 0.3.1; a malformed optional
    `GainMap` in `OpcodeList2` is still refused.
  - `tests/develop_scratch_alloc.rs` counts the developed mono mix's allocations on
    the CC0 Leica M10 and Q2 colour files (tier B): zero.

## [0.3.0] - 2026-12-08

irradiance can now develop a colour Bayer DNG to monochrome (PROJ-006, STAGE-031 to
STAGE-043, DEC-079, DEC-083 to DEC-103): the mono mixer at sensor geometry, the developed
mix (a `mono_mix` option on the mono develop), five frozen `color::FilterPreset` weight
sets, a threaded develop, and the white-balanced linear-sRGB plane. The colour entries now
apply the Leica colour opcodes (a mandatory `FixBadPixelsConstant` and `WarpRectilinear`,
with lateral chromatic-aberration correction), so the Leica Q2, Q3, SL3, M10 and M11
colour files develop where 0.2.7 refused them. A **minor** release over 0.2.7, because
results change for some inputs, not because the API breaks: the public API is additions
only (`cargo semver-checks` against 0.2.7 requires no update, with and without all
features), but decoded pixels change for three rare lossless-JPEG and packed inputs
(`DEVELOP_VERSION` goes from `"8"` to `"9"`), a colour file with an optional
`FixBadPixelsConstant` now has it applied, some inputs that read or wrote before are now
refused, and the mono develop's `scratch_len` with a lens warp shrinks, so a caller that
stored an old length gets `DevelopScratchWrongLength`. A caller on `irradiance = "0.2"`
does not receive it with `cargo update`. No new dependency; the MSRV stays 1.90.

### Added

- **Filter presets** (SPEC-123, STAGE-043, PROJ-006, DEC-103): `color::FilterPreset`,
  five named, frozen linear-sRGB weight sets for the mono mixer and the developed mix
  (`Yellow`, `Green`, `Orange`, `Red` and `Ortho`), with `weights()`, `name()` and
  `ALL`. Each is an approximation of a filter look, not a real filter's response,
  derived by a stated rule from the BT.709 luminance row and recorded in the
  provenance ledger. A preset's weights never change once published; a correction
  will be a new variant. Additive; no existing output, `MONO_MIX_VERSION` or
  `DEVELOP_VERSION` changes.
- **The threaded develop** (SPEC-121, STAGE-041, PROJ-006, DEC-102):
  `develop::develop_with_into_threaded`, `develop_with_scratch_into_threaded` and
  `scratch_len_threaded`, the thread count last. They run the develop for every
  `DevelopOptions` (the mono develop with `mono_mix: None` and the developed mix
  alike) over bands of rows, on the three conditions onyx set: the caller passes
  the thread count (`0` and `1` are the single-thread develop) and the threads are
  scoped to the call, with no pool; the output is bit-identical to
  `develop_with_into`'s for every thread count; the scratch length comes from
  `scratch_len_threaded`, which takes the thread count and is checked exactly. The
  mono develop's threaded scratch is `scratch_len`'s; the developed mix's is
  `A1 + B·(T + R + C)`, one band region per band, `B = max(1, min(threads, rows))`.
  The bad-pixel fix stays one pass on the calling thread. From two threads both
  forms allocate band bookkeeping (never a buffer of samples). Measured at eight
  threads on an M4 Pro (five rounds, median): the developed mix at 0.133x to
  0.140x of its single-thread time (Leica Q3 2,228 to 296 ms), the mono develop at
  0.167x to 0.174x on the Leicas with the fix and a warp (Q3 414 to 69 ms), 0.144x
  on the M11 and 0.132x on the Pixel 7 Pro. No existing output, entry, scratch
  length or allocation changes, and neither `DEVELOP_VERSION` nor
  `MONO_MIX_VERSION` moves.
- **`opcode::sensor_geometry_warp`** (SPEC-099, STAGE-034, PROJ-006, DEC-087).
  Reads the first `WarpRectilinear` in `OpcodeList3`, whatever its flags, and
  returns a `SensorGeometryWarp`: `consumer()` is the one warp a consumer applies
  to the sensor-geometry planes (green's set for three sets on a colour file, the
  one set for `N = 1`, `K1` with no CFA), `sets()` lists every set as a
  `PlaneWarp { plane, color, warp }` with its `CFAPlaneColor` colour, and
  `is_per_plane()` says whether the planes resample red and blue. A consumer of
  the colour planes should use `consumer()` instead of `parse_warp_rectilinear`,
  which returns `K1` (red's set on a colour file) and is unchanged.
- **`Error::UnsupportedWarpFold { slope_min }`** (SPEC-099, DEC-087,
  `ErrorKind::Unsupported`). A sensor-geometry entry that must resample red and
  blue refuses a green set whose radial map is not strictly increasing on
  `[0, 1]`. No held file reaches it.
- **`opcode::DevelopPath::SensorGeometry`** (SPEC-098, STAGE-034, PROJ-006,
  DEC-086). The path of the sensor-geometry entries (`srgb_linear_plane_*`,
  `mono_mix_plane_*`): the colour path's opcodes, and the first
  `WarpRectilinear` in `OpcodeList3` is accepted without being applied, since
  these planes are at sensor geometry and the consumer applies the file's warp
  itself. `DevelopPath` is `#[non_exhaustive]`, so this is additive.
- **The developed mix** (SPEC-093, STAGE-031, PROJ-006, DEC-084, DEC-083). A
  new `DevelopOptions::mono_mix: Option<[Rational; 3]>` field (default `None`,
  today's develop exactly) makes `develop_with_into`, `develop_with_scratch_into`,
  `output_dimensions_with` and `scratch_len` develop a colour Bayer DNG to a
  monochrome image: the mono develop's warp, framing and orientation run over
  `mono_mix_plane_into`'s mixed plane, bit for bit, so an app that warps, crops and
  rotates the mixed plane on its GPU exports exactly what it shows. The mixer runs
  in 512-row strips into caller scratch (about 10 MB without a warp, the mono
  develop's own warp scratch with one), and `develop_with_scratch_into` still
  allocates nothing. A new `opcode::DevelopPath::MonoMix` names its opcodes: every
  `GainMap`, the first `WarpRectilinear` whatever its flags, nothing from
  `OpcodeList1`. `black_levels` is not read under the mix. No existing output, and
  neither `DEVELOP_VERSION` nor `MONO_MIX_VERSION`, changes.
- **CI builds the library for the browser** (SPEC-096, STAGE-033). New gate
  `just wasm-check` (CI `wasm32`) builds `--lib` for `wasm32-unknown-unknown`
  with default features and with `write`; its red-proof `just
  wasm-check-red-proof` (CI `wasm32-red-proof`) shows it failing on a unix-only
  std API and on a 64-bit `usize` constant, both of which build natively. A build
  gate only: std calls that compile on wasm32 and fail at run time are outside
  it. The README links the live "Anatomy of a RAW" demo, which runs the
  published crate compiled to WebAssembly. No library change.
- **The mono mixer at sensor geometry** (SPEC-092, STAGE-031, PROJ-006,
  DEC-079, DEC-083). Three new functions in `irradiance::color` mix a colour
  Bayer DNG to a monochrome `u16` plane with caller-supplied linear-sRGB weights
  (three non-negative `Rational`s summing to exactly one):
  `mono_mix_plane_into` writes every pixel of the `width × height` plane,
  `mono_mix_plane_rows_into` a row band bit-identical to it, and `mono_mix_row`
  returns the fixed-point row the planes apply (`i32`, 24 fraction bits). Each
  pixel is exact integer arithmetic on the demosaiced camera triple; negative
  row terms fade out between camera level 57343 and white, so highlights stay
  monotone through clipping, and a row with no negative entry is the plain fold
  bit for bit. Six constants: `MONO_MIX_ROW_FRACTION_BITS`,
  `MONO_MIX_FADE_START`, `MONO_MIX_FADE_WIDTH_BITS`, the plane's levels
  `MONO_MIX_BLACK` (0) and `MONO_MIX_WHITE` (65535), and the mixer epoch
  `MONO_MIX_VERSION = "1"`. The rows and planes have committed hashes on both
  CI determinism legs. No existing output changes and `DEVELOP_VERSION` stays
  `"8"`.
- **`Error::InvalidMixWeights { channel }`**, **`Error::MonoBufferWrongLength
  { expected, actual }`** (`CallerError`) and **`Error::MixRowOutOfRange
  { channel }`** (`Unsupported`), SPEC-092.
- **The white-balanced linear-sRGB plane at sensor geometry** (SPEC-091,
  STAGE-031, PROJ-006, DEC-079). Four new functions in `irradiance::color` run
  `develop_color_into`'s pipeline (levels, `OpcodeList2` `GainMap`s,
  Hamilton-Adams, the camera-to-linear-sRGB matrix) but write every pixel of the
  `width × height` plane, masked border included, with no crop, orientation or
  warp: `srgb_linear_plane_into` (`u16`, the existing colour pixel bit for bit,
  clamped), `srgb_linear_plane_f32_into` (the same `f64` sum divided by 65535
  and cast once, **unclamped**: negatives are out-of-gamut colours, values above
  1.0 white-balance overs), and the row-range forms `srgb_linear_plane_rows_into`
  / `srgb_linear_plane_rows_f32_into`, whose strips tile to the whole plane bit
  for bit with scratch proportional to the band. Refusals are
  `develop_color_into`'s, in its order. No existing output changes and
  `DEVELOP_VERSION` stays `"8"`.
- **`Error::InvalidRowRange { start, end, height }`** (`CallerError`, SPEC-091):
  a band form's row range is empty, reversed or ends past the plane's height.
- **The colour path's determinism is measured** (SPEC-091): `tests/determinism.rs`
  gains a dual-illuminant colour fixture whose `u16` and unclamped `f32`
  sensor-geometry planes have committed hashes on the x86_64 and arm64 CI legs.

### Changed

- **The mono develop with a lens warp no longer holds a second full-frame
  buffer, and its `scratch_len` shrinks** (SPEC-120, STAGE-041, PROJ-006,
  DEC-101). `develop_into`, `develop_with_into` and `develop_with_scratch_into`
  without `mono_mix` evaluate the warp straight into the output frame, with no
  separate framing pass, and with `FixBadPixelsConstant` normalise the fixed
  plane copy in place. The output is unchanged, byte for byte. `scratch_len`
  changes for these entries from the lengths released since 0.2.2, where it
  arrived, up to 0.2.7: with `FixBadPixelsConstant` and a warp it is `P` (the
  raw plane) instead of
  `P + A` (Leica Q2 Monochrom: 94,707,712 samples become 47,443,968; Q3:
  120,992,768 become 60,496,384), and with a warp alone it is `A` instead of
  `2A` (Pixel 7 Pro: 22,701,936 become 11,350,968). `develop_with_scratch_into`
  still checks the length exactly, so a caller that stored an old length gets
  `DevelopScratchWrongLength` with the new one; ask `scratch_len` on every call.
- **A reshaped lossless-JPEG tile is refused as unsupported** (SPEC-119, STAGE-042,
  PROJ-006, DEC-100). A `Compression 7` tile whose frame holds the tile's sample
  count in another shape, valid DNG that irradiance does not decode, is refused with
  the new `Error::LjpegReshapedTileUnsupported { tile_width, tile_length,
  decoded_width, decoded_height }` (`ErrorKind::Unsupported`), no longer
  `LjpegPlaneShapeMismatch` (`Corrupt`). A caller that matched the old variant for
  tiles must add the new one. `Error` is `#[non_exhaustive]`, so the variant is
  additive. A tile frame whose sample count differs, including a clipped-size edge
  frame, is still `LjpegPlaneShapeMismatch`.
- **The warped colour develop is faster** (SPEC-114, STAGE-041, PROJ-006,
  DEC-095). The colour develops of a file with a mandatory lens warp
  (`develop_color_into`, `develop_color_f32_into` and their threaded forms)
  compute the warp's per-plane constants once per call instead of at every
  output pixel. On the Leica Q2, Q3 and SL3 this takes about 20 % off the
  single-thread time and 18 % to 20 % off the threaded time. The output is
  unchanged, byte for byte.
- **The developed mix with a warp no longer holds a second full-frame buffer,
  and the mono develop's warp is faster** (SPEC-112, STAGE-041, PROJ-006,
  DEC-095). `develop_with_into` and `develop_with_scratch_into` with `mono_mix`
  evaluate the lens warp straight into the output frame, mix their rows in one
  band and keep the chromatic-aberration step's column geometry in the scratch;
  the warp's per-plane constants are computed once, which also speeds the mono
  develop's warp. Peak memory of the warped developed mix falls by about 121 MB
  on a 60 MP frame. The output is unchanged, byte for byte. `scratch_len` with
  `mono_mix` changes: with an applied warp it is about `A` instead of `2A` (on
  the Leica Q3, 120,992,768 samples become 60,877,824), and without one it grows
  by `4·aw` samples (four per `ActiveArea` column) when the chromatic-aberration
  step runs (on the Leica Q2 at `warp_alpha` 0, 303,264 become 336,832). Size
  the scratch with `scratch_len` rather than keep an old value:
  `develop_with_scratch_into` checks the length exactly. *Release note
  (SPEC-125):* the developed mix is new in 0.3.0, so no released version
  returned these lengths; only a caller built on unreleased `main` held one.

- **No colour entry holds a full-size green plane any more** (SPEC-111,
  STAGE-041, PROJ-006, DEC-094). The unwarped colour develop
  (`develop_color_into`, `develop_color_f32_into` and their threaded forms), the
  sensor-geometry planes (`srgb_linear_plane_into`, `srgb_linear_plane_f32_into`,
  `mono_mix_plane_into`) and their `_rows_` forms, `demosaic_into_threaded` and
  the developed mix keep their finalised green in a four-row ring. Peak memory
  falls by about 121 MB on a 60 MP frame. The output is unchanged, byte for byte.
  `scratch_len` with `mono_mix` now returns a smaller number on a file without an
  applied warp (on the Leica M11, 5,025,472 samples become 114,432), and the same
  or smaller with one. Size the scratch with `scratch_len` rather than keep an
  old value: `develop_with_scratch_into` checks the length exactly. *Release
  note (SPEC-125):* as for SPEC-112, these are lengths of the developed mix,
  which is new in 0.3.0; no released version returned them.

- **The sensor-geometry planes take 0.76× to 0.80× the time on the Leica Q2,
  Q3 and SL3** (SPEC-110, STAGE-041, PROJ-006, DEC-087). The CA step that
  resamples red and blue does the same arithmetic with less repeated work. The
  output is unchanged, byte for byte.

- **The warped colour develop no longer holds a full camera buffer or green
  plane** (SPEC-109, STAGE-041, PROJ-006, DEC-093). With a mandatory first
  `WarpRectilinear`, `develop_color_into`, `develop_color_f32_into` and their
  threaded forms band the crop rows and stream each band's camera rows through
  a ring of their own and a four-row green ring, so peak memory falls to about
  0.6× on the Leica Q3 (`u16`). The output is unchanged, byte for byte, at every
  thread count.

- **The threaded colour develop now threads a mandatory warp** (SPEC-108,
  STAGE-041, PROJ-006, DEC-092). `develop_color_into_threaded` and
  `develop_color_f32_into_threaded` with two or more threads no longer fall back
  to one thread when the first `WarpRectilinear` is mandatory: they fill the
  camera buffer over `ActiveArea` row bands, then gather the warped output over
  output row bands, every orientation included. The output is unchanged, byte
  for byte, at every thread count.

- **The developed outputs apply the per-plane `WarpRectilinear`** (SPEC-100,
  STAGE-034, PROJ-006, DEC-088, amending DEC-084 items 1, 3, 6 and 7 and
  DEC-087 item 6, replacing DEC-086 item 6). The Leica Q2, Q3 and SL3 now
  develop with `develop_color_into`, `develop_color_f32_into`, their threaded
  forms and the developed mix, where they were refused with
  `UnsupportedRequiredOpcode { list: 3, id: 1 }`.
  - **The colour develop** applies a **mandatory** first `WarpRectilinear` in
    DNG's stage order: SPEC-099's chromatic-aberration step on the camera
    triple, then green's set (`sensor_geometry_warp(..).consumer()`, the one
    set for `N = 1`) on each camera plane over the `ActiveArea`, then the
    colour matrix, the `DefaultCrop` and the orientation. It takes no options.
    An optional first warp is still skipped, so the Pixel 3a and 7 Pro keep
    their bytes. With a mandatory warp the entry holds an `ActiveArea`-sized
    camera-RGB buffer (about 363 MB at 60 MP) besides the green plane, and the
    threaded forms run on one thread. A mandatory warp with an `N` other than
    1 or 3 is `MalformedOpcodeParams { id: 1, .. }`, and tangential terms are
    refused (`UnsupportedWarpTangentialTerms`), after the CFA check and before
    the colour calibration.
  - **The developed mix** applies the first `WarpRectilinear` **whatever its
    flags**, with `N` 1 or 3: the mono develop of `mono_mix_plane_into`'s
    CA-corrected plane with green's set at `warp_alpha` and the framing, so
    `warp_alpha` dials back lens distortion only. A mandatory `N = 3` warp is
    applied (it was refused), and **an optional warp with `N` other than 1,
    which was skipped, is now applied (`N = 3`) or refused as malformed
    (`N = 2` or `N ≥ 4`)**; no held file has one. Under `FullActiveArea` the
    bounds rule now reads green's set (it read `K1`, red's set). The
    chromatic-aberration ring runs inside each 512-row strip in the caller's
    scratch, so `develop_with_scratch_into` still allocates nothing;
    `scratch_len` adds the ring when red and blue are resampled (on the held
    files it stays twice the `ActiveArea`) and now reads `CFAPlaneColor` and
    green's fold for a three-set warp.
  - No file that developed before changes output (but see SPEC-098's release
    correction: a colour file with an optional `FixBadPixelsConstant`, of which
    none is held, changes from SPEC-098 on). Neither `DEVELOP_VERSION`
    nor `MONO_MIX_VERSION` moves: the colour develop only stops refusing, and
    the developed mix is unreleased. A monochrome file with a mandatory warp
    (the Leica Q2 Monochrom) is still refused by the colour entries, now at the
    CFA check (`NotAColorFilterArray`) where it was
    `UnsupportedRequiredOpcode { list: 3, id: 1 }`.
- **The sensor-geometry planes correct lateral chromatic aberration** (SPEC-099,
  STAGE-034, PROJ-006, DEC-087, amending DEC-086 items 5 and 8, onyx's DEC-114).
  On a first `WarpRectilinear` with three coefficient sets whose red or blue set
  differs from green's, `srgb_linear_plane_into`, `srgb_linear_plane_f32_into`,
  `mono_mix_plane_into` and their `_rows_` forms resample red and blue to green's
  geometry on the demosaiced camera triple, before the colour matrix: the ratio
  of each plane's radial scale to green's, tabulated at 4096 intervals over the
  squared radius, held at its rim value beyond green's image, sampled bilinearly
  inside the `ActiveArea`. Only green's set is left for the consumer to apply
  (`sensor_geometry_warp(..).consumer()`). It runs whatever the opcode's flags.
  The rows forms develop a few more rows each side (three on the held files) and
  still equal the whole plane bit for bit. The Leica Q2, Q3 and SL3 planes change
  (unreleased: they reached these entries in SPEC-098); red and blue register
  within 0.05 px of Adobe `dng_validate -3` on them, against 0.4 to 2.1 px
  without the step. A file with `N = 1`, identical sets or no warp gives output
  bit-identical to before. On these six entries an `N` other than 1 or 3 is now
  `MalformedOpcodeParams { id: 1, .. }` (it was passed through), so is a
  non-finite coefficient in the second or third set (`sensor_geometry_warp`
  refuses it the same way), and non-zero
  tangential terms are refused when the sets differ. A file with an optional
  three-set warp whose sets differ would also change; none is known. The
  developed outputs were unchanged here (SPEC-100 applies the warp there), and
  neither `DEVELOP_VERSION` nor `MONO_MIX_VERSION` moves.
- **The colour entries apply a mandatory `FixBadPixelsConstant`** (SPEC-098,
  STAGE-034, PROJ-006, DEC-086, amending DEC-084 item 3). The colour develop,
  the sensor-geometry planes and the developed mix apply `OpcodeList1`'s first
  `FixBadPixelsConstant`, whatever its flags, on the raw CFA before levels,
  `GainMap`s, white balance and demosaic. Each photosite equal to `Constant`
  inside the `ActiveArea` takes the mean, rounded half up, of its four nearest
  photosites of the same colour (green from its diagonals, red and blue from two
  away on the axes) whose unfixed value is not `Constant`, or stays when none
  is. The colour comes from `CFAPattern`; `BayerPhase` is read and not used.
  This departs from the Adobe DNG SDK, which fills red and blue bad photosites
  from the other colour on files whose `BayerPhase` follows the specification;
  on the held files every such photosite is outside the default crop. A second
  mandatory instance is still `UnsupportedRequiredOpcode { list: 1, id: 4 }`,
  and a malformed first one, optional or not, is now `MalformedOpcodeParams {
  id: 4, .. }` on these paths. *Release correction (SPEC-126):* an optional one
  whose block cannot be read is skipped from 0.3.1; only a mandatory one is
  `MalformedOpcodeParams`. The demosaic and colour-transform primitives
  still refuse a mandatory one. A file with no CFA that carries one (the Leica
  Q2 Monochrom) is still refused by these entries, now at the CFA check
  (`NotAColorFilterArray`) where it was `UnsupportedRequiredOpcode { list: 1,
  id: 4 }`. *Release correction (SPEC-125):* "whatever its flags" reaches
  inputs that `develop_color_into`, `develop_color_f32_into` and their threaded
  forms accepted in 0.2.7, which skipped every optional opcode in `OpcodeList1`
  unparsed. An **optional** first `FixBadPixelsConstant` on a colour file is
  now applied, so that file's colour output changes wherever a photosite inside
  the `ActiveArea` equals `Constant`. The lookup parses the parameters of every
  `FixBadPixelsConstant`, `GainMap` and `WarpRectilinear` in `OpcodeList1`, so a
  **malformed optional** one of any of the three, at any position, which
  developed before, is now `MalformedOpcodeParams` with that opcode's `id` (4, 9
  or 1) (*release correction, SPEC-126:* from 0.3.1 the colour entries skip a
  malformed optional `FixBadPixelsConstant` or `WarpRectilinear` and read no other
  opcode's block; a malformed `GainMap` is still refused); a malformed mandatory first `FixBadPixelsConstant` is now
  `MalformedOpcodeParams` where it was `UnsupportedRequiredOpcode`. No held file
  carries one: SPEC-098's scan of the held corpus found `OpcodeList1` only on
  three Leica colour files and the Q2 Monochrom, each a mandatory instance. `opcode::check_required_processing` with
  `DevelopPath::Colour` now accepts a mandatory first `FixBadPixelsConstant` in
  `OpcodeList1` and, from SPEC-100, a mandatory first `WarpRectilinear` in
  `OpcodeList3`, both of which it refused.
- **The sensor-geometry planes pass a mandatory `WarpRectilinear` through**
  (SPEC-098, DEC-086). `srgb_linear_plane_*` and `mono_mix_plane_*` accept the
  first `WarpRectilinear` in `OpcodeList3`, whatever its `N`, and leave it to the
  consumer; each says so in its docs. The developed colour still refuses a
  mandatory one, and the developed mix now refuses a mandatory first warp whose
  `N` is not 1 (`UnsupportedRequiredOpcode { list: 3, id: 1 }`) and skips an
  optional one, until SPEC-099. The colour Leica Q2, Q3 and SL3 now give the
  linear plane and the mixed plane. No file that developed before changes
  output, and neither `DEVELOP_VERSION` nor `MONO_MIX_VERSION` changes.
- **A lossless-JPEG precision below `BitsPerSample` now decodes** (SPEC-097,
  STAGE-034, PROJ-006, DEC-085, amending DEC-077 §3). A `Compression = 7` strip
  or tile whose SOF-3 precision `P` is narrower than its `BitsPerSample` (at most
  16) unpacks with its samples unchanged, where it was refused with
  `Error::LjpegPrecisionMismatch`. The colour Leica M10 and M11, which store 14-bit
  frames in a 16-bit `BitsPerSample`, now reach the colour develop, the sRGB plane,
  the mixer and the developed mix; both planes match dnglab's checksum. White
  still defaults from `BitsPerSample` when `WhiteLevel` is absent. A precision
  above `BitsPerSample`, or a `BitsPerSample` above 16, is still refused with the
  same error. No file that decoded before changes output, and neither
  `DEVELOP_VERSION` nor `MONO_MIX_VERSION` changes.

### Fixed

- **A lossless-JPEG restart interval's first row now predicts from the left**
  (SPEC-115, STAGE-042, PROJ-006, DEC-096). T.81 H.1.2.1 uses the horizontal
  predictor `Ra` for the first line of the scan and of each restart interval; the
  SOF-3 decoder used it only for the image's first row, so the first row of every
  later interval predicted from the row above. **Decoded pixels change** for a
  `Compression 7` plane with a nonzero restart interval and a predictor from 2 to 7
  (predictor 1 uses `Ra` either way), on the strip, tile and window paths and for
  one and two components. No held corpus file is one: all use predictor 1 and no
  restart interval.
- **A lossless-JPEG restart interval that is not whole rows is refused** (SPEC-115,
  DEC-096). T.81 H.1.1 says a lossless restart interval "shall be an integer
  multiple of the number of MCU in an MCU-row" and defines no prediction otherwise.
  Such a stream, which decoded `Ok` before, now fails at header parse, before any
  write, with the new `Error::LjpegRestartIntervalNotWholeRows { restart_interval,
  mcus_per_row }` (`ErrorKind::Corrupt`). `Error` is `#[non_exhaustive]`, so the
  variant is additive. A zero-width frame (`X = 0`) with a nonzero restart interval
  is refused the same way, with `mcus_per_row: 0`, where it returned an empty `Ok`
  before.
- **`DEVELOP_VERSION` is `"9"`** (DEC-096). This is STAGE-042's one bump, made by
  its first output-changing spec even though no held file's output changes: a
  downstream cache could hold a restart-interval file's old pixels.
- **An uncompressed sub-byte row starts on a byte, as TIFF 6.0 says** (SPEC-116,
  STAGE-042, PROJ-006, DEC-097). TIFF 6.0 Compression 1 leaves unused bits only at
  the end of a row; the strip reader instead read a 12- or 14-bit strip whose rows
  are not whole bytes as one continuous bitstream, padded once at the strip's end.
  **Decoded pixels change** for a 14-bit plane whose width is one more than a
  multiple of 4, in strips of 2 or 3 rows, where both forms have the same size and
  the old reading was silently wrong. Every other such plane of two or more rows a
  strip, which was refused with a false `PackedSizeMismatch`, now decodes. The
  continuous form is never valid: it is refused with `PackedSizeMismatch` when its
  size differs from the padded size, and read by the per-row rule when the sizes
  agree. `PackedSizeMismatch`'s `expected_bits` is now the padded size, `rows ×
  ceil(width × bits / 8) × 8` (unchanged for whole-byte rows), and its message says
  so. `plane::units` yields more units for such planes: every uncompressed strip
  splits into row bands, where these yielded one unit per strip. No held corpus file
  has such rows, so no held output changes. This changes output under
  `DEVELOP_VERSION` `"9"`, which is not bumped again: SPEC-115's `"9"` is
  unreleased.
- **A pre-1.1 DNG's lossless-JPEG category-16 code is read with its 16 extra bits**
  (SPEC-117, STAGE-042, PROJ-006, DEC-098). T.81 H.1.2.2 appends no bits to a
  difference of category 16, but Adobe's encoder before DNG 1.1 appended 16, and
  Adobe's DNG SDK reads them for a file whose `DNGVersion` is below 1.1.0.0. The
  SOF-3 decoder read every stream by T.81, so such a plane lost sync after its first
  category-16 code: silently wrong pixels, or a typed error, depending on its Huffman
  table. **Decoded pixels change** for a `Compression 7` plane, strip or tile, in a
  DNG before 1.1 whose table codes category 16: it now reads `RECEIVE(16)` then
  `EXTEND`, as the SDK does. A T.81 stream labelled DNG 1.0 is now read the same way,
  as the SDK reads it, which usually ends in `LjpegUnexpectedMarker`. A DNG 1.1 or
  later, a file with no or a malformed `DNGVersion`, and a bare stream follow T.81 as
  before. No public item or `Error` variant is added. No held corpus file is one (the
  one pre-1.1 file is uncompressed, and no held table codes category 16), so no held
  output changes. This changes output under `DEVELOP_VERSION` `"9"`, which is not
  bumped again.
- **The DNG writer's version tags now cover every mandatory opcode it writes**
  (SPEC-118, STAGE-042, PROJ-006, DEC-099, amending DEC-075 §3). DNG 1.7.1.0
  Appendix A issue 7 says a writer should not set `DNGBackwardVersion` below the
  version of any opcode not marked optional; `irradiance::dng::write` wrote 1.3.0.0
  with any opcode list, whatever the opcodes declared. It now walks the headers of
  all three opcode lists at every framing and writes `DNGBackwardVersion` as the
  highest of 1.1.0.0, 1.3.0.0 with any list, and every mandatory opcode's version,
  and `DNGVersion` as the higher of 1.4.0.0 and that. Optional opcodes (flags bit 0)
  raise neither. **Written tags change, never pixels**: a held Q2 Monochrom re-write
  now says `DNGBackwardVersion` 1.4.0.0 (its mandatory `WarpRectilinear` declares
  1.4.0.0; the camera wrote 1.3.0.0), one byte, and a mandatory `WarpRectilinear2`
  gives 1.6.0.0 for both tags. Two inputs that were written are now refused, at
  every framing: a malformed `OpcodeList2` or `OpcodeList3` (or `OpcodeList1` at
  full sensor) as `InvalidWriteInput(MalformedOpcodeList { list })`, and a
  mandatory opcode declaring a version newer than 1.7.1.0 as the existing
  `Error::UnsupportedOpcodeVersion { id, version }` (`ErrorKind::Unsupported`), whose
  message now says "irradiance" rather than "this reader". No public item or `Error`
  variant is added, and `DEVELOP_VERSION` is unaffected. **Note for downstream
  consumers (onyx):** DEC-075 promised that full sensor is always available; it is
  now refused for those two inputs, both of which irradiance's own develop also
  refuses.
- **The package check inspects the archive it built** (PATCH-005, STAGE-042
  finding 5, PROJ-006). `scripts/package-targets-check.sh` (`just
  package-targets-check`, DEC-048) read the `cargo package` archive from a
  hard-coded `target/package/`, but cargo writes it under whatever target dir it
  was given. With `CARGO_TARGET_DIR`, `CARGO_BUILD_TARGET_DIR` or a cargo
  config's `build.target-dir` pointed elsewhere, the check reported a missing
  archive on a clean tree, or judged a stale archive of the same version left in
  `target/package/`: a false red, or a false green over a package that cannot
  build. It now packages into a temp dir of its own with `--target-dir` and
  inspects that archive, and a failed build names the step that failed. A
  five-scenario red-proof (`just package-targets-check-red-proof`, CI job
  `package-surface-red-proof`) covers all three target-dir sources. Tooling only:
  no library or pixel change.
- **A lossless-JPEG strip coded in another shape now decodes** (SPEC-119, STAGE-042
  finding 6, PROJ-006, DEC-100, amending DEC-047). DNG 1.7.1 says a lossless-JPEG
  strip's frame need not match the strip's width, length or component count, only
  its total sample count, as Adobe's reader also does. A `Compression 7` strip whose
  frame had the strip's sample count but a different width, line count or component
  count was refused with `LjpegPlaneShapeMismatch`; it now decodes, its samples in
  TIFF raster order. A frame whose sample count differs is still refused with
  `LjpegPlaneShapeMismatch`, whose message now says "strip or tile" and "a different
  number of samples". Only inputs that were refused now decode: no input that
  decoded before decodes differently, and no held corpus file has such a frame, so
  `DEVELOP_VERSION` stays `"9"`.
- **Pre-release hygiene before 0.3.0** (PATCH-006, PROJ-006, DEC-091 item 7
  amended). Tooling, tests, CI and one doc sentence; no library behaviour or pixel
  output changes, and `DEVELOP_VERSION` stays `"9"` and `MONO_MIX_VERSION` `"1"`.
  - `just handback-sync` now takes a patch id as well as a spec id, and finds a
    spec or patch that has already been archived under `done/`. Before, a patch id
    was refused and an archived spec was "not found", so a verify's cost had to be
    copied by hand.
  - `just cost-audit` now reaches every project's patches. A project with no
    `patches/` folder ended its patch loop early, so no PROJ-006 patch had been
    audited. It also checks that each shipped spec's and patch's `cost.totals`
    equal the sum of its sessions, tokens exactly and USD to the cent.
  - `perf-bench --rounds … --against` starts each round's two binaries from a
    link folder padded to a different length (DEC-091 item 7), so one unlucky
    start-path length can no longer bias a whole cross-binary timing.
  - The `develop` and `demosaic` fuzz targets now each have a 60-second CI smoke
    job, and `demosaic` a `just fuzz-demosaic` recipe; every fuzz target has both.
    The `develop` target also checks that a refused scratch-threaded develop leaves
    its destination untouched.
  - The rustdoc of `develop_with_into_threaded` no longer says the developed mix
    spawns one thread per band: it spawns one for every band but one, and the
    calling thread runs a band too.
- **Private doc links and hygiene residuals before 0.3.0** (PATCH-007, PROJ-006).
  Doc comments, tooling, a doc gate and fuzz seeds; no library behaviour or pixel
  output changes, and `DEVELOP_VERSION` stays `"9"` and `MONO_MIX_VERSION` `"1"`.
  - 26 broken intra-doc links on private items are fixed, so the crate's docs now
    build with private items included and warnings denied. 14 came from one outer
    doc comment on the private `ljpeg` module that made rustdoc resolve the module's
    own links from the crate root; the other 12 named test-only items and now name
    the production items that replaced them. `just doc-check` (and the `docs` CI
    job) now also builds both feature surfaces with private items, so a broken
    private link fails the gate.
  - `just handback-sync` refuses an id that is not `SPEC-` or `PATCH-` followed by
    digits, such as a glob or an id with a newline in it, before it looks anything
    up. Before, a glob such as `PATCH-00*` exited 0 with "no handoffs found".
  - `just cost-audit` also checks that each shipped spec's and patch's
    `cost.totals.session_count` equals its number of cost sessions.
  - New synthetic, colour-calibrated fuzz seeds for the `develop` and `demosaic`
    targets reach the developed mono mix. Before, no seed carried a colour matrix,
    so neither 60-second CI fuzz smoke reached it.
- **Values from unlicensed sample files leave the repository** (PATCH-008, PROJ-006).
  Tests, test helpers and tooling; no library behaviour or pixel output changes,
  and `DEVELOP_VERSION` stays `"9"` and `MONO_MIX_VERSION` `"1"`.
  - Every value derived from the Photography Blog Leica sample files (the `-PB`
    corpus paths, which carry no licence) is gone from `src/` and `tests/`: the
    manifest's checksums and digests, the test warp geometries, and the tier-B pins,
    scratch lengths and benchmark figures. Tier-B tests read them from a local pin
    file outside the repository, rebuilt by `just local-pins`, and skip without it.
    The in-tree test geometries are now the CC0 Q2's and synthetic ones.
  - `just pb-guard` fails on a `-PB` name beside a pin-shaped literal (the
    `cost-data` CI job runs this check) and, where the local pin file is present,
    on any literal equal to one of its values, including comma-grouped and exponent
    spellings; `just pb-guard-red-proof` proves both.
  - `just semver-check-offline` runs the semver check against the published
    baseline already in the local cargo registry cache, with no download, and
    refuses if it is missing.
  - New synthetic fuzz seeds for the `develop` and `demosaic` targets reach the
    developed mix's chromatic-aberration correction.
  - `just cost-audit` names a quoted `session_count` as written instead of
    reporting it as 0 sessions.

## [0.2.7] - 2026-11-25

irradiance can now write DNG: the opt-in `write` feature adds `irradiance::dng::write`,
which writes one monochrome `u16` plane as an uncompressed DNG (PROJ-005 STAGE-017,
DEC-055, DEC-071 to DEC-075, DEC-080 to DEC-082). A compatible patch release over 0.2.6:
the feature is off by default and adds no dependency, and every other change is an
addition, two variants on the `#[non_exhaustive]` `Error`. No reader, develop or colour
code changed, so every input reads and develops as in 0.2.6, `DEVELOP_VERSION` stays
`"8"`, and the MSRV stays 1.90. docs.rs documents the writer.

### Added

- **A public monochrome DNG writer behind the new `write` feature** (SPEC-061,
  STAGE-017, PROJ-005, DEC-071 to DEC-075, DEC-080). `irradiance::dng::write`
  writes one mono `u16` plane, unchanged, as an uncompressed little-endian DNG
  (one IFD0, one strip) into a caller buffer: `written_len` (the size query),
  `write_into` (no allocation, every byte written, deterministic) and
  `write_to_vec`. `WriteOptions` carries the framing (`FullSensor`,
  `FullActiveArea`, `StandardCrop`: framing and orientation are tags, samples
  are cut only at the `ActiveArea` edge, DEC-073), the levels, orientation,
  masked areas, the three opcode lists (copied verbatim; under a cutting
  framing `OpcodeList1` may hold only `FixBadPixelsConstant`) and the required
  `UniqueCameraModel`. The feature is off by default and adds no dependency.
- **Two `Error` variants**, present in every build so `Error`'s shape does not
  depend on features: `InvalidWriteInput(WriteInputError)` (`CallerError`,
  22 reasons in this release: five from SPEC-081, two from SPEC-082, one from
  SPEC-094, and fourteen here: `EmptyPlane`, `SampleCountMismatch`,
  `ActiveAreaInvalid`, `DefaultCropInvalid`, `MaskedAreaInvalid`,
  `MaskedAreasNeedFullSensor`, `OrientationInvalid`, `BlackLevelCount`,
  `BlackLevelRepeatDimInvalid`, `MissingUniqueCameraModel`, `InvalidAscii`,
  `MalformedOpcodeList`, `OutputTooLarge` and `OutputBufferWrongLength`) and
  `UnsupportedOpcodeForFraming` (`Unsupported`). Only
  the writer returns them. The writer also returns the existing
  `Error::PlaneTooLarge` when `width × height` exceeds the caller's `max_pixels`,
  checked first.
- A `dng_write` fuzz target and `just fuzz-dng-write`.
- **The writer carries a source's metadata** (SPEC-081, DEC-072, DEC-074,
  DEC-081). New `WriteOptions` fields, all `None` by default: `exif_block` (an
  `ExifBlock` of caller-built bytes plus the in-block offsets of its Exif and
  GPS IFDs, copied verbatim to file offset `EXIF_BLOCK_BASE` (8), right after
  the header, with `ExifIFD` / `GPSInfo` pointing into it; never parsed or
  rebased, and `exif_block_base` names the base to build for), `xmp`
  (`XMLPacket`, verbatim), the eight descriptive ASCII tags `make`, `model`,
  `software`, `date_time`, `artist`, `copyright`, `localized_camera_model`,
  `camera_serial_number` (an empty string writes an empty tag), and the four
  rendering hints `baseline_exposure`, `baseline_noise`, `baseline_sharpness`,
  `linear_response_limit` as `Rational`, written as given. Five new
  `WriteInputError` reasons, all checked by `written_len` too:
  `DateTimeInvalid`, `RationalInvalid`, `ExifBlockWithoutIfd`,
  `ExifIfdOffsetInvalid`, `EmptyXmp`. Carrying `BaselineExposure` makes the
  K-3 III's export render like its source in Adobe's reader.
- **The writer stores an optional caller JPEG preview** (SPEC-082, DEC-071 §5,
  DEC-082). The new `WriteOptions::preview` field (default `None`) takes a
  `JpegPreview`: JPEG bytes the caller already encoded, their width and height,
  and a `JpegPreviewColor` (`YCbCr`, the default, or `Gray`). It is written as
  a reduced-resolution (`NewSubFileType` 1) `SubIFDs` child of the raw IFD0,
  one JPEG-compressed strip between IFD0's values and the raw strip, and is
  never decoded: the writer checks only the `FF D8` start marker and that each
  dimension is 1 to 65535. Two new `WriteInputError` reasons, also checked by
  `written_len`: `PreviewNotJpeg` and `PreviewDimensionsInvalid`. Without a
  preview the output is byte-identical to before. `Container::previews`,
  exiftool and Adobe `dng_validate` read the preview back unchanged, and
  macOS Quick Look shows it (design probe).
- **The writer refuses an empty opcode list** (SPEC-094, DEC-081 follow-up). A
  new `WriteInputError::EmptyOpcodeList { list }` reason, checked by
  `written_len` too, under every framing: `Some(&[])` for any of the three
  lists used to be written as a count-0 tag, which has no count header and
  which irradiance's own reader treats as malformed. Leave the option `None` to
  write no list. A 4-byte list declaring 0 opcodes is still written verbatim.

## [0.2.6] - 2026-11-23

An empty or misshapen interpretation tag now refuses the develop that reads it, where it
used to pass as absent or valid, and the colour code no longer falls back silently from
a present matrix it cannot use (PROJ-002 STAGE-029, DEC-078 §7). A compatible patch
release over 0.2.5: there is no new public item, `Error` variant, dependency or
feature, and the MSRV stays 1.90. `DEVELOP_VERSION` stays `"8"`, and no held file's
output or inspection result changes.

### Fixed

- **An empty or misshapen interpretation tag now refuses the develop that reads it**
  (SPEC-089, STAGE-029, PROJ-002, DEC-078 §7). Before, `Sensor::malformed_tags` named
  a tag only when it could not be read, so a tag that read cleanly with the wrong
  shape passed as absent or valid: a `ColorMatrix2` with 8 entries or a zero
  denominator developed byte-identically to `ColorMatrix2` absent. A present
  interpretation tag is now malformed and recorded in `malformed_tags` when its count
  is zero, when a tag with a fixed DNG count has another count (`Orientation`,
  `CFALayout` and `CalibrationIlluminant1/2` are 1; `ColorMatrix1/2` and
  `ForwardMatrix1/2` are 3 × ColorPlanes, `CameraCalibration1/2` ColorPlanes ×
  ColorPlanes and `AnalogBalance` ColorPlanes, where ColorPlanes is the
  `CFAPlaneColor` count on a CFA plane and `SamplesPerPixel` otherwise), or when one
  of those colour rationals has a zero denominator. Its `Sensor` field is left `None`,
  except the two `Cfa` fields, which take their defaults: a malformed `CFAPlaneColor`
  reads as `[0, 1, 2]` and a malformed `CFALayout` as 1. DEC-078's existing check then
  refuses it as `Error::MalformedTag { tag }` on every path that reads it (DEC-077's
  set as `Error::UnsupportedTag { tag }`), before anything is written. An absent tag
  keeps its default, and a count-zero or wrong-count `Orientation` in one IFD is
  recovered from a well-formed one in the other.
  - **One output change:** when IFD0's `Orientation` has more than one value and the
    sensor IFD carries a well-formed `Orientation` of its own, 0.2.5 used IFD0's first
    value and 0.2.6 uses the sensor IFD's. Where the two differ, the file still
    develops, with the sensor IFD's orientation.
  - **New refusals** (0.2.5 developed these): a count-zero `Orientation`,
    `BlackLevel`, `WhiteLevel`, `CFALayout`, `CalibrationIlluminant1/2`,
    `CameraCalibrationSignature`, `ProfileCalibrationSignature`, `BlackLevelDeltaH`
    or `BlackLevelDeltaV`; a wrong-count `Orientation` with no well-formed one in the
    other IFD, and a wrong-count `CFALayout` or `CalibrationIlluminant1/2`; a 9-entry
    colour matrix on a 1-sample `LinearRaw` plane or on a plane whose `CFAPlaneColor`
    has 4 entries, which 0.2.5's `color::to_srgb_linear_into` transformed; and an empty, wrong-length or zero-denominator colour
    matrix, forward matrix or calibration that 0.2.5's colour develop fell back from
    or did not use. That is a `ColorMatrix1` or `ColorMatrix2` that sent the file to
    the single-illuminant path (which then developed from `ForwardMatrix1` when there
    was one), a `ForwardMatrix1` or `ForwardMatrix2` on the dual-illuminant path (which
    then took the ColorMatrix path), a `ForwardMatrix2` off it, and a
    `CameraCalibration1` or `CameraCalibration2` that was not applied (the
    calibration signatures differ, or `CameraCalibration2` off the dual-illuminant
    path).
  - **Changed refusals:** a misshapen `AnalogBalance`, and a misshapen colour matrix,
    forward matrix or calibration that 0.2.5's colour develop did use (for example a
    `ColorMatrix1` with no `ForwardMatrix1`, or an applied `CameraCalibration1`),
    which it refused late as `Error::MissingColorCalibration`, and a count-zero
    `CFAPlaneColor`, which refused as `Error::UnsupportedCfaPlaneColor`, now refuse
    earlier as `Error::MalformedTag { tag }`.
  - **Inspection:** `Sensor::malformed_tags` can be longer for the same file, and a
    misshapen colour field is now `None` where 0.2.5 kept the wrong-length values. On
    a plane that is not CFA, ColorPlanes is `SamplesPerPixel`, so on a 1-sample
    `LinearRaw` plane a 9-entry `ColorMatrix1` is malformed. The monochrome develop
    does not read the colour tags, so it still develops such a file.
  - The colour code no longer falls back silently from a present matrix it cannot
    use (single-illuminant colour for a bad `ColorMatrix1` or `ColorMatrix2`, the
    ColorMatrix path for a bad `ForwardMatrix1` or `ForwardMatrix2`, the identity for
    a bad unused `CameraCalibration1` or `CameraCalibration2`); a hand-built `Sensor`
    that bypasses the reader gets `Error::MissingColorCalibration` there. The
    single-illuminant path still never reads `ForwardMatrix2`, so a hand-built
    `Sensor` with a bad one there develops as before; the reader refuses such a tag
    from a file.
  - No new `Error` variant, no output change for any file that develops apart from
    the two-IFD `Orientation` case above, and
    `DEVELOP_VERSION` stays `"8"`. The public `Container::scalar` is unchanged; its
    documentation now says a count-zero tag is `Ok(None)` there.

## [0.2.5] - 2026-11-22

Colour develops now apply the camera calibration and run the illuminant weight to
convergence, as Adobe's DNG SDK does, and the develop refuses inputs it used to render
wrongly with no error: tags it cannot honour yet, a newer DNG backward version, a
malformed tag it reads, staggered or non-RGB CFAs, non-finite warps and opcodes newer
than DNG 1.7.1.0 (PROJ-002 STAGE-027, and the Codex review fixes of PR 301). A
compatible patch release over 0.2.4: the public additions are all additive (a new
`plane::PlaneDecoder` type, new tag constants, and new `Sensor` fields, eight `Error`
variants and two `DevelopPath` variants on `#[non_exhaustive]` types), there is no new
dependency or feature, and the MSRV stays 1.90. `DEVELOP_VERSION` goes from `"7"` to `"8"`; colour
output changes on every held dual-illuminant file, and mono output does not change.

### Added

- **`DevelopPath::Demosaic` and `DevelopPath::ColourTransform`** (SPEC-087, STAGE-027,
  PROJ-002, DEC-078 §2), so each stage primitive asks
  `opcode::check_required_processing` about only the tags it reads. Both behave as
  `DevelopPath::Colour` for the opcode lists. Additive: `DevelopPath` is
  `#[non_exhaustive]`.
- **`Error::MalformedTag { tag }`** (SPEC-087, DEC-078 §3), appended,
  `ErrorKind::Corrupt`. The enum goes from 75 to 76 variants.
- **`Sensor` reads the tags that change what the samples mean, and the DNG version
  pair** (SPEC-086, STAGE-027, PROJ-002, DEC-077): `dng_version` and
  `dng_backward_version` (IFD0, four bytes), `sample_format`, `linearization_table`,
  `black_level_delta_h`, `black_level_delta_v`, `sub_tile_block_size`,
  `row_interleave_factor` and `column_interleave_factor` (the sensor IFD), each under
  DEC-012's contract, with public tag constants `TAG_SAMPLE_FORMAT`, `TAG_DNG_VERSION`,
  `TAG_DNG_BACKWARD_VERSION`, `TAG_LINEARIZATION_TABLE`, `TAG_BLACK_LEVEL_DELTA_H`,
  `TAG_BLACK_LEVEL_DELTA_V`, `TAG_SUB_TILE_BLOCK_SIZE`, `TAG_ROW_INTERLEAVE_FACTOR` and
  `TAG_COLUMN_INTERLEAVE_FACTOR`. Additive: `Sensor` is `#[non_exhaustive]`.
- **Three `Error` variants** (SPEC-086, DEC-077 §4), appended: `UnsupportedDngVersion`
  and `UnsupportedTag` (`ErrorKind::Unsupported`) and `LjpegPrecisionMismatch`
  (`ErrorKind::Corrupt`). The enum goes from 72 to 75 variants.
- **`Sensor` reads the camera calibration tags** (SPEC-085, STAGE-027, PROJ-002, DEC-076):
  `camera_calibration_1`, `camera_calibration_2` and `analog_balance` (rationals, verbatim)
  and `camera_calibration_signature` / `profile_calibration_signature` (the bytes as
  written, cut at the first NUL), each from IFD0 under DEC-012's contract, with public tag
  constants `TAG_CAMERA_CALIBRATION_1`, `TAG_CAMERA_CALIBRATION_2`, `TAG_ANALOG_BALANCE`,
  `TAG_CAMERA_CALIBRATION_SIGNATURE` and `TAG_PROFILE_CALIBRATION_SIGNATURE`. Additive:
  `Sensor` is `#[non_exhaustive]`.
- **`plane::PlaneDecoder`** (PR 301), for decoding many plane units. `PlaneDecoder::new`
  checks the plane layout once, reporting the same pre-decode errors `plane::units` does;
  `PlaneDecoder::units` yields the units without checking again; and
  `PlaneDecoder::unpack_unit_into` decodes one unit in time proportional to that unit
  alone. Its results, errors included, equal `plane::unpack_unit_into`'s byte for byte.
  It is `Copy`, `Send` and `Sync`, so one decoder serves every band thread. Decoding
  every one-row band of a 900-strip plane fell from about 3 ms to 16 µs. The free
  `unpack_unit_into` is unchanged; it still re-checks the whole layout on each call, and
  its docs point to the decoder.
- **Four `Error` variants** (PR 301), appended: `NonFiniteWarpCoefficients`
  (`ErrorKind::CallerError`), and `UnsupportedOpcodeVersion { id, version }`,
  `UnsupportedCfaLayout { layout }` and `UnsupportedCfaPlaneColor { plane_color }`
  (`ErrorKind::Unsupported`). The enum goes from 68 to 72 variants.

### Changed

- **The new develop checks run first, so an input that was already refused can report a
  different error** (SPEC-086, SPEC-087). DEC-077's and DEC-078's checks run inside
  `opcode::check_required_processing`, which every develop entry calls before its
  buffer, geometry, options, levels, `GainMap`, CFA and colour-matrix checks, and they
  run before its own opcode-list checks. So an input that 0.2.4 refused for one of
  those reasons, and that also carries a refused tag value, a newer DNG backward version
  or a malformed tag on the path's set, now reports `UnsupportedDngVersion`,
  `UnsupportedTag` or `MalformedTag`. For example, a malformed `WhiteLevel` with an
  unreadable `OpcodeList` was `UnreadableOpcodeList` and is now `MalformedTag`, and a
  malformed `CFALayout` on a file with no usable `ColorMatrix` was
  `MissingColorCalibration` on the colour path and is now `MalformedTag`. A malformed
  `CFAPattern` still gives `NotAColorFilterArray`: without a pattern the CFA's other
  tags are not read, so they are never marked malformed. The mono develop's
  `warp_alpha` argument check still comes first.

- **A malformed tag the develop path reads refuses the develop** (SPEC-087, DEC-078).
  Through `opcode::check_required_processing`, after DEC-077's checks and before the
  opcode lists, every develop entry refuses `Error::MalformedTag` naming the lowest tag of
  its path's set found in `Sensor::malformed_tags`, before anything is written. The mono
  path's set is `Orientation`, `BlackLevel`, `WhiteLevel`, `DefaultCropOrigin/Size`,
  `ActiveArea`, and `BlackLevelRepeatDim` when `BlackLevel` has more than one value; the
  demosaic's is `CFAPlaneColor` and `CFALayout`; the colour transform's is
  `ColorMatrix1/2`, `CameraCalibration1/2`, `AnalogBalance`, `CalibrationIlluminant1/2`,
  the two calibration signatures and `ForwardMatrix1/2`; the colour develop refuses all
  three sets. Such a file used to develop as if the tag were absent. Metadata and plane
  reads are unchanged, and the Pentax K-3 III Monochrome (a malformed
  `BlackLevelRepeatDim` with one black value) still develops.
- **`demosaic_into`, `demosaic_into_threaded` and `to_srgb_linear_into` pass their own
  path** (SPEC-087, DEC-078 §2): `DevelopPath::Demosaic` and
  `DevelopPath::ColourTransform` instead of `DevelopPath::Colour`. The opcode-list
  behaviour is the same; the malformed-tag check asks only about the tags each reads.
- **A malformed `DNGVersion` with no `DNGBackwardVersion` is refused** (SPEC-087, DEC-078
  §2) as `Error::UnsupportedTag { tag: 50706 }` on every develop entry, as a malformed
  `DNGBackwardVersion` already was: the file's reader version is then unknown. It used to
  skip DEC-077's version guard. No held file changes, and `DEVELOP_VERSION` stays `"8"`.
- **Every develop entry refuses tags it cannot honour, and a newer DNG backward version**
  (SPEC-086, DEC-077 §2). Through `opcode::check_required_processing`, before anything
  is written: an effective DNG backward version above 1.7.1.0 (`DNGBackwardVersion`, else
  `DNGVersion` with its last two bytes zeroed) is `Error::UnsupportedDngVersion`; a
  `SampleFormat` other than 1, any `LinearizationTable`, a non-zero
  `BlackLevelDeltaH/V`, a `SubTileBlockSize` other than `[1, 1]`, an interleave factor
  other than 1, or any of these tags malformed, is `Error::UnsupportedTag` naming the
  lowest such tag. Such a file used to develop with `Ok` and wrong pixels. Metadata and
  plane reads still succeed. No held file carries a refused value, so no output changes
  and `DEVELOP_VERSION` stays `"8"`.
- **A Compression 7 frame whose precision differs from `BitsPerSample` is refused at
  decode** (SPEC-086, DEC-077 §3): `Error::LjpegPrecisionMismatch` on `unpack_into`,
  `unpack_unit_into`, `PlaneDecoder::unpack_unit_into` and the tile path, after the shape
  check. A P = 16 frame tagged 12-bit used to decode with `Ok` and then clip at 4095 in
  the develop. Every held Compression 7 file has equal values.
- **The colour develop applies `AnalogBalance` and `CameraCalibration1/2`, and runs the
  illuminant weight to convergence** (SPEC-085, DEC-076). On all four colour entries and
  `to_srgb_linear_into`: `AnalogBalance` always, and the calibrations when the camera and
  profile calibration signatures are equal (an absent one counting as empty), folded into
  each `ColorMatrix` before the illuminant lerp and into the ForwardMatrix path through
  the reference neutral, as Adobe's DNG SDK does. The `NeutralToXY` weight now iterates
  from D50 to convergence (at most 30 passes) instead of a fixed 3. An unusable applied
  calibration is `Error::MissingColorCalibration`, before any write. Colour output moves
  on the held Pixel 7 Pro (calibration and loop: 1161 codes off the SDK before, 6 after),
  Pixel 3a (loop only: 39 to 6), Pixel 4a (both: 23 to 1), Canon EOS 5D Mark III (both:
  3 to 2) and Nikon D300S (loop only); mono output does not change. `DEVELOP_VERSION` goes
  from `"7"` to `"8"`.
- **A dual-illuminant file with a singular `ColorMatrix` can now develop, when the scene
  weight never uses it** (SPEC-085, DEC-076 §5). The converged weight loop starts at D50,
  as Adobe's SDK does, and inverts only the matrix at the weight it lands on.
  - A singular `ColorMatrix1` develops when the loop settles fully on illuminant 2: the
    develop uses `ColorMatrix2` alone. Before, the 3-pass loop started at illuminant 1,
    inverted `ColorMatrix1` first, and refused the file.
  - It is still refused with `Error::MissingColorCalibration` whenever the weight needs the
    singular matrix, for example when `ColorMatrix1` is the higher-temperature illuminant
    of the two. So whether such a file develops depends on the scene.
  - The same holds for an applied `CameraCalibration1` or `CameraCalibration2`: a singular
    one develops when its product goes unused at the converged weight, and is refused when
    it is used.
  - SPEC-087 kept this (DEC-078 §4): a well-formed but singular matrix the converged
    weight never uses still develops, as in Adobe's DNG SDK.
- **A non-finite `WarpRectilinear` is refused** (PR 301). The opcode parser now refuses
  a NaN or infinite `kr`, `kt` or optical centre as `Error::MalformedOpcodeParams`, so
  `parse_opcode_list`, `parse_warp_rectilinear` and every other parser walking that list
  refuse it, and so does the mono develop that applies it. Under the default
  `Framing::StandardCrop` such a warp used to resample every pixel to black and
  return `Ok`; under `Framing::FullActiveArea` it was already refused, as
  `Error::UnsupportedWarpedFullActiveArea`, and now gets `MalformedOpcodeParams`.
  `warp::apply_warp_into` refuses a hand-built non-finite warp with the new
  `Error::NonFiniteWarpCoefficients`, before the identity shortcut and before any write.
- **The demosaic refuses a staggered `CFALayout`** (PR 301): a layout other than 1 is
  `Error::UnsupportedCfaLayout`, from `demosaic_into`, `demosaic_into_threaded` and every
  colour develop entry. Layouts 2 to 9 place photosites on staggered positions, and they
  (and any other value) used to be demosaiced as a rectangular grid.
- **`CFAPattern` values are read as colour codes, and a non-RGB `CFAPlaneColor` is
  refused** (PR 301). The demosaic used to remap each `CFAPattern` value through
  `CFAPlaneColor`, which swapped physical colours whenever `CFAPlaneColor` was not the
  identity. It now reads the pattern directly, and a `CFAPlaneColor` other than
  `[0, 1, 2]` is `Error::UnsupportedCfaPlaneColor`, because the colour matrices assume
  R, G, B plane order. An absent `CFAPlaneColor` is still the default `[0, 1, 2]`. The
  CFA checks run in the order pattern, then layout, then plane colour, and all before
  the colour matrix is built, so such a file that 0.2.4 refused with
  `Error::MissingColorCalibration` now reports the CFA error.
- **An opcode newer than DNG 1.7.1.0 is treated as unrecognised** (PR 301), as DNG
  1.7.0.0 asks. The opcode reader now keeps each opcode's declared version. When it is
  above 1.7.1.0, every parser, the `GainMap` reader and
  `opcode::check_required_processing` treat the opcode as an unknown ID whatever its ID:
  an optional one is skipped, its parameters never interpreted, and a mandatory one is
  `Error::UnsupportedOpcodeVersion { id, version }`. A too-new optional opcode never
  takes the applied first-instance slot, so a later supported instance of the same ID
  is the one applied. 0.2.4 ignored the version, so it applied such an optional
  `WarpRectilinear`, `FixBadPixelsConstant` or `GainMap`, or refused it with
  `MalformedOpcodeParams` when its parameters did not parse; and it refused a mandatory
  one as `UnsupportedMandatoryOpcode` (an unknown ID), `UnsupportedRequiredOpcode` (an
  ID the path does not apply) or `MalformedOpcodeParams`, or applied it.

## [0.2.4] - 2026-11-20

Black levels now follow the DNG specification and Adobe's SDK, and a colour file whose
white is at or below its black is refused instead of developing to black (PROJ-004,
STAGE-025 and STAGE-026). A compatible patch release over 0.2.3: no public item was
added, removed or changed, there is no new dependency or feature, and the MSRV stays
1.90. `DEVELOP_VERSION` goes from `"6"` to `"7"`; output changes only for a file whose
black level differs by position, on the colour and mono `PerPosition` paths.

### Changed

- **Black normalisation scales by white minus the maximum black** (SPEC-078, STAGE-025,
  PROJ-004, DEC-070), as the DNG 1.7.1 specification's Rescaling step defines and Adobe's
  SDK implements. On the colour develop (`develop_color_into`, `develop_color_f32_into`
  and both threaded entries) and on mono `BlackLevels::PerPosition`, a sample still
  subtracts its own position's black but now scales by `WhiteLevel` minus the largest
  black the path applies, clipping there, instead of by `WhiteLevel` minus its own black.
  Output changes only for a file whose blacks differ by position: in the held corpus the
  Canon EOS 5D Mark III, Pixel 3a and Pixel 4a on those paths, which now match
  `dng_validate` within one code before the `GainMap`. Every uniform-black file, and every
  mono default (`BlackLevels::FirstValue`) develop, is byte-identical. Under `PerPosition`
  a pattern whose largest black reaches white is `Error::InvalidLevels`, now reporting
  that largest black. `DEVELOP_VERSION` goes from `"6"` to `"7"`.
- **The colour develop refuses white at or below the maximum black** (SPEC-080, STAGE-026,
  PROJ-004, DEC-070 §3 second amendment). `develop_color_into`, `develop_color_f32_into`
  and both threaded entries now return `Error::InvalidLevels { black_level, white_level }`
  when the colour white (the first `WhiteLevel` value) is at or below the largest black
  the plane applies, for a scalar `BlackLevel`, a 2×2 or smaller pattern and a larger
  pattern alike, as mono `BlackLevels::PerPosition` already did. The input is refused
  before anything is written; it used to develop to an all-zero image. The check runs
  before the `GainMap`, CFA and colour-matrix checks, so such an input that also fails
  one of those now returns `InvalidLevels` where 0.2.3 returned the later error. No file
  that developed before changes output, and `DEVELOP_VERSION` stays `"7"`.

## [0.2.3] - 2026-11-19

Google Pixel DNGs develop, and black levels are read correctly in two more cases
(PROJ-004, STAGE-016, STAGE-022 and STAGE-023). A compatible patch release over 0.2.2:
no public item was removed or changed, every new field and variant is appended to a
`#[non_exhaustive]` type, there is no new dependency or feature, and the MSRV stays
1.90. `DEVELOP_VERSION` goes from `"4"` to `"6"`; output changes only for files 0.2.2
refused or developed with a wrong black or a skipped `GainMap`.

### Added

- **`OpcodeList2` `GainMap` is applied on both develop paths** (SPEC-059, STAGE-016,
  PROJ-004, DEC-069). Every `GainMap` (OpcodeID 9) in `OpcodeList2`, optional or
  mandatory, is applied at stage 2: after the black and white levels, in `ActiveArea`
  coordinates, before `WarpRectilinear` (mono), demosaic (colour), `DefaultCrop` and
  `Orientation`. Each map is sampled at pixel centres with bilinear interpolation in
  `f64`, its indices clamped at the grid edge, and each result is clipped at white and
  rounded to `u16` before the next map. The required-processing check accepts every
  `GainMap` in `OpcodeList2` on both paths, so the Pixel 3a, 4a and 7 Pro, refused
  before with `UnsupportedMandatoryOpcode { id: 9 }`, now develop in colour and mono.
  A `GainMap` in `OpcodeList1` or `OpcodeList3` is now a recognised opcode: mandatory,
  it is `UnsupportedRequiredOpcode`.
- **`develop::apply_gain_maps`** (SPEC-059, DEC-069 §4), a stage primitive that applies
  every `GainMap` in an `OpcodeList2` byte stream to an `ActiveArea`-sized normalised
  image and returns how many it held.
- **`Opcode::GainMap`**, **`Error::TooManyGainMaps { count }`** (more than 16 maps in
  one list, `Corrupt`) and **`Error::GainMapImageWrongLength { expected, actual }`**
  (`apply_gain_maps`'s buffer, `CallerError`). A malformed `GainMap` is
  `MalformedOpcodeParams { id: 9, .. }`, reported before any write.

- **`Sensor::black_levels_exact` and `Sensor::masked_areas`** (SPEC-075, STAGE-023,
  PROJ-004, DEC-068). `black_levels_exact` holds a `RATIONAL` `BlackLevel` exactly as
  written, as `Rational`s in file order, and is empty for SHORT or LONG. `masked_areas`
  passes DNG `MaskedAreas` (tag 50830, new `ifd::TAG_MASKED_AREAS`) through verbatim, as
  `ActiveArea` rectangles in file order. It is interpretation-class: a tag of the wrong
  type, a count that is 0 or not a multiple of 4, more than 16 rectangles, an empty
  rectangle or one past the plane leaves it empty and lists 50830 in `malformed_tags`.
  irradiance does not use it. This is monorail-000 / onyx request 5.

### Fixed

- **A fractional `BlackLevel` rounds to the nearest integer instead of becoming 0**
  (SPEC-075, DEC-068 §1). A non-integral `RATIONAL` value was costed as malformed, so
  every path took black 0. Each value now rounds to nearest, an exact half up: the
  Pixel 7 Pro's `262172/256` (1024.109375) reads as 1024. A zero denominator is still
  malformed. Integral rationals (the Canon's `524032/256`) and SHORT or LONG values read
  as before.
- **The colour develop indexes `BlackLevel` by `BlackLevelRepeatDim`** (SPEC-075,
  DEC-068 §2, DEC-061 §3). It took a fixed 2×2 slot and fell back to the last value; it
  now applies `BlackLevel[((y − top) mod R) × C + ((x − left) mod C)]` from the
  `ActiveArea` origin, so `[1, 2]`, `[2, 1]` and larger patterns develop correctly.
  White is the first `WhiteLevel` value for every photosite. Every held file's output is
  byte-identical.

### Changed

- **The colour develop refuses a `BlackLevel` whose count disagrees with
  `BlackLevelRepeatDim`** (SPEC-075, DEC-068 §2). All four colour entry points return
  `Error::InvalidBlackLevelPattern` before writing to `dst`, as the mono `PerPosition`
  develop already did. An absent repeat dim means `[1, 1]`; an empty `BlackLevel` still
  develops with black 0.
- **Every develop refuses an `OpcodeList2` `GainMap` it cannot apply, optional or not**
  (SPEC-059, DEC-069 §3). 0.2.2 skipped an optional `GainMap` unread, so a file whose
  optional `GainMap` has malformed parameters, or whose `OpcodeList2` holds more than 16
  `GainMap`s, developed then; it is now refused with `MalformedOpcodeParams { id: 9, .. }`
  or `TooManyGainMaps` before any write. A malformed mandatory `GainMap` was
  `UnsupportedMandatoryOpcode { id: 9 }` and is now `MalformedOpcodeParams`. No held file
  is affected.
- **`DEVELOP_VERSION` goes from `"4"` to `"6"`** (SPEC-075, DEC-068 §4, then SPEC-059,
  DEC-069 §5). Output changes for a file with a fractional black, for a colour file with
  a `[1, 2]`, `[2, 1]` or larger black pattern, and for a file whose `OpcodeList2` holds
  only optional `GainMap`s, which developed before with them skipped and now develops
  with them applied. No held file's output changes: no held file has a non-2×2 colour
  pattern, and the only held files with a fractional black (the Pixel 7 Pro) or a
  `GainMap` (the Pixel 3a, 4a and 7 Pro) were refused before.

- **Compression 7 strips and tiles parse their lossless-JPEG header once, not twice**
  (SPEC-074, STAGE-022, PROJ-004). The header parsed to bind the frame's shape to its
  strip or tile (DEC-047) is now the one the decode starts from, which halves the
  per-chunk allocations (10 to 5 on a one-table header). Output and errors are unchanged.

## [0.2.2] - 2026-11-16

Develop options, embedded previews, tiled sensor planes, plane units and faster
decodes (PROJ-004, STAGE-015 to STAGE-021). A compatible patch release over 0.2.1:
no public item was removed or changed, every new field and variant is on a
`#[non_exhaustive]` type, there is no new dependency or feature, and the MSRV stays
1.90. Default outputs are unchanged, so `DEVELOP_VERSION` stays `"4"`.

### Added

- **Plane units: decode the sensor plane in independent bands**
  (`irradiance::plane`, SPEC-068, STAGE-020, PROJ-004, DEC-063).
  `units(sensor, file, max_band_rows)` yields `Unit`s, full-width bands of whole rows
  (`row_start`, `row_count`) in plane order, through `Units`, an allocation-free
  `ExactSizeIterator`. `unpack_unit_into(sensor, byte_order, file, &unit, dst)` decodes
  one into its own `row_count × width` band. A band is a contiguous run of the plane, so
  a caller splits its buffer with `split_at_mut` and decodes bands on its own threads, in
  any order, with no `unsafe`; the assembled plane equals `unpack_into` byte for byte.
  The unit kinds: a band of at most `max_band_rows` rows inside one uncompressed strip
  whose rows are whole bytes; otherwise the whole strip; one tile row for a tiled plane;
  and the whole strip for a Compression 7 strip, so a single-scan Compression 7 file (the
  K-3 III, the Typ 246) is one unit. `Unit` is `#[non_exhaustive]` and only `units`
  makes one. irradiance itself stays single-threaded and adds no dependency.
- **`Error::PlaneUnitMismatch { row_start, row_count }`** (additive;
  `ErrorKind::CallerError`). A unit that is not a unit of this sensor's layout (for
  example one from another sensor) is refused before `dst` is judged or written
  (SPEC-068, DEC-063).
- **CFA as mono: per-position black levels, `DevelopOptions::black_levels`**
  (`irradiance::develop`, SPEC-066, STAGE-019, PROJ-004, DEC-061). A converted
  (CFA-removed) camera still declares `CFAPattern`; its plane already develops on the mono
  path, and now it can take its declared per-position black. `black_levels:
  BlackLevels::FirstValue | BlackLevels::PerPosition` (`#[non_exhaustive]`, default
  `FirstValue`). `PerPosition` indexes `BlackLevel` by `BlackLevelRepeatDim` (`[1, 1]` when
  absent or malformed), phased from the `ActiveArea` origin, on raw samples before the
  warp; white stays per sample. No allocation on any entry point. Output is
  **unchanged by default**, and every held `LinearRaw` file declares a 1×1 pattern, so it
  develops byte-identically under both values; `DEVELOP_VERSION` stays `"4"`. On the
  Canon 5D3 (`[2047, 2047, 2047, 2048]`) `PerPosition` changes 5,602,332 of 22,430,520
  active samples, by at most 6.
- **`Error::InvalidBlackLevelPattern { repeat_rows, repeat_cols, count }`** (additive;
  `ErrorKind::Corrupt`). Under `BlackLevels::PerPosition`, a `BlackLevel` count other than
  `BlackLevelRepeatDim`'s `rows × cols` (or a zero or overflowing dimension) is refused,
  where `InvalidLevels` is reported, before any write. Validated only when the option
  uses the pattern (SPEC-066, DEC-061).
- **Develop options: full active area and unrotated output** (`irradiance::develop`,
  SPEC-063, STAGE-019, PROJ-004, DEC-058). `develop_with_into(sensor, src, dst, &options)`
  and `output_dimensions_with(sensor, &options)` take a `DevelopOptions`:
  `framing: Framing::StandardCrop | Framing::FullActiveArea` keeps the `DefaultCrop` or
  the whole `ActiveArea` (every recorded photosite), and `apply_orientation: bool`
  applies `Orientation` or leaves pixels in stored order at the unswapped size. Options
  rewrite the geometry after it is validated, so a malformed `DefaultCrop` or
  `Orientation` is still refused under every option. `DevelopOptions` and `Framing` are
  `#[non_exhaustive]`; build options from `DevelopOptions::default()` and assign fields.
  Mono only; the colour path takes no options. `develop_into` and `output_dimensions`
  now delegate with `DevelopOptions::default()` and their output is **unchanged**
  (MD5-pinned on eight held files), so `DEVELOP_VERSION` stays `"4"`.
- **`Error::UnsupportedWarpedFullActiveArea { active_width, active_height, warp_alpha,
  scale_min, scale_max }`** (additive; `ErrorKind::Unsupported`). `FullActiveArea` on a
  sensor whose `OpcodeList3` carries a `WarpRectilinear` is refused, typed, before any
  write to `dst`, only when the warp (lerped to `warp_alpha`) could sample outside the
  image, where its clamped edge samples would be visible: its radial scale leaves
  `[0, 1]` on `r² ∈ [0, 1]`, its optical centre is outside the image, or a coefficient
  is not finite (SPEC-064, DEC-059). `scale_min` and `scale_max` are the scale's exact
  extrema. Every held Leica Q2 Monochrom frame passes, so `FullActiveArea` develops
  them at every `warp_alpha`; the Pixel 3a's over-unity polynomial is refused.
- **Partial lens correction: `DevelopOptions::warp_alpha`** (`irradiance::develop`,
  SPEC-064, STAGE-019, PROJ-004, DEC-059). A value in `[0, 1]`, default `1.0` (the full
  `WarpRectilinear` correction, today's output). The develop applies
  `warp.lerp(warp_alpha)`: every pixel moves `warp_alpha` times as far as under the
  full warp, and `0.0` applies no warp at all (its tangential terms included). The
  default leaves every existing output unchanged, so `DEVELOP_VERSION` stays `"4"`.
- **`WarpRect::lerp(alpha)`** (`irradiance::opcode`, SPEC-064, DEC-059): the warp whose
  backward radial scale is `(1 − α) + α·f(r)` (`kr0' = (1 − α) + α·kr0`, the other
  coefficients times `α`, centre and plane count unchanged). Bit-identical at `α = 1`,
  the identity at `α = 0`. It does not validate `alpha`.
- **`Error::InvalidWarpAlpha { warp_alpha }`** (additive; `ErrorKind::CallerError`). A
  `warp_alpha` that is NaN, infinite or outside `[0, 1]` (`-0.0` is accepted), reported
  first by `develop_with_into` and `output_dimensions_with`, under every framing and
  whether or not the file carries a warp.

- **Caller-owned develop scratch, allocation-free** (`irradiance::develop`, SPEC-065,
  STAGE-019, PROJ-004, DEC-060). `scratch_len(sensor, &options)` reports how many `u16`
  samples of scratch a mono develop needs (0 when the file carries neither
  `FixBadPixelsConstant` nor a non-identity `WarpRectilinear`), and
  `develop_with_scratch_into(sensor, src, dst, scratch, &options)` develops into that
  caller-owned slice with **no heap allocation at all**, on success and on every error
  path. The slice must be exactly `scratch_len` long; its contents are unspecified on
  entry and return and never affect the output. Output and errors are identical to
  `develop_with_into`. Ask for `scratch_len` rather than hard-coding it: a later version
  may change it without changing the output. On a held Leica Q2 Monochrom frame it is
  94,707,712 samples (47,443,968 at `warp_alpha = 0`).
- **`Error::DevelopScratchWrongLength { expected, actual }`** (additive;
  `ErrorKind::CallerError`). A scratch whose length is not exactly `scratch_len`,
  checked after both opcode lists are parsed and before any write.

- **Embedded preview access, zero-copy** (`irradiance::ifd`, SPEC-062, STAGE-018,
  PROJ-004, DEC-057). `Container::previews()` iterates a DNG's embedded previews: every
  IFD whose `NewSubfileType` is exactly 1 (`PreviewKind::Primary`) or 65537
  (`PreviewKind::Alternate`), in walk order. Each `Preview` carries its IFD index,
  dimensions, `Compression`, `PhotometricInterpretation`, `SamplesPerPixel`,
  `BitsPerSample`, file offset, and `bytes`: one slice borrowed from the caller's
  input, never copied and never decoded. Several strips are joined when each starts
  where the previous one ends. Each item is a `Result`, so one bad preview is an `Err`
  and iteration continues. The accessor allocates nothing. All 21 previews in the 11
  held DNGs match exiftool 13.55. New public items: `ifd::Preview`, `ifd::PreviewKind`,
  `ifd::Previews` (the first two `#[non_exhaustive]`).
- **Two new `Error` variants and `UnsupportedPreview`** (additive; `Error` is
  `#[non_exhaustive]`): `UnsupportedPreviewLayout { ifd_index, layout }` for a tiled,
  `JPEGInterchangeFormat` or non-contiguous-strip preview (`ErrorKind::Unsupported`),
  and `InvalidPreviewLayout { ifd_index, strip_offsets, strip_byte_counts }` for a
  missing, mismatched or empty strip table (`ErrorKind::Corrupt`). `UnsupportedPreview`
  (`Tiled`, `JpegInterchangeFormat`, `NonContiguousStrips`) is `#[non_exhaustive]`.

- **Tiled sensor planes, uncompressed and lossless-JPEG** (`irradiance::plane`,
  SPEC-058, STAGE-015, PROJ-004, DEC-056). `plane::validate` and `plane::unpack_into`
  now read planes stored as TIFF 6.0 §15 tiles instead of strips: uncompressed tiles
  (8/12/14/16-bit, both byte orders) and Compression-7 (SOF-3 lossless JPEG, `Nf = 1`
  or `2`) tiles, including partial right and bottom edge tiles. Edge tiles are coded at
  full size and clipped: a Compression-7 tile is reconstructed in place through a
  clipped, strided window, so `unpack_into` still allocates nothing (DEC-016). The
  three held Google Pixel DNGs (4a, 3a, 7 Pro; 192 tiles of 256×256) unpack bit-exact
  against `dnglab --raw-checksum`; they still refuse to develop
  (`UnsupportedMandatoryOpcode`, their mandatory GainMaps; DEC-049). Every strip file
  decodes byte-identically.
- **`Sensor` gains `tile_width`, `tile_length`, `tile_offsets`, `tile_byte_counts`**, and
  `irradiance::ifd` gains `TAG_TILE_WIDTH`, `TAG_TILE_LENGTH`, `TAG_TILE_OFFSETS`,
  `TAG_TILE_BYTE_COUNTS` (additive; `Sensor` is `#[non_exhaustive]`). The tile tags are
  structural (DEC-012): a malformed one, e.g. a RATIONAL `TileOffsets`, fails the read.
- **Three new `Error` variants** (additive; `Error` is `#[non_exhaustive]`):
  `InvalidTileLayout` (a zero or absent tile dimension, or tile tables that do not match
  the tile grid; `ErrorKind::Corrupt`), `StripsAndTiles` (both layouts on one plane;
  `Corrupt`), and `UnsupportedTileRowBits` (an uncompressed tile row that is not a whole
  number of bytes; `Unsupported`).

### Changed

- **Compression 7 (lossless-JPEG) planes decode about 6.5× faster** (`irradiance::plane`,
  SPEC-070, STAGE-020, PROJ-004, DEC-065). The scan reader buffers whole destuffed bytes
  in a 64-bit word instead of reading one bit at a time, and each Huffman table carries an
  11-bit lookahead (code length and symbol, and total bits and the final difference), so
  most differences decode with one table read. Codes longer than 11 bits, the scan end
  and every error still take the old bit-at-a-time path, reached having consumed
  nothing. `plane::unpack_into` on one thread, Apple M4 Pro, release, medians in ms,
  before → after, run back to back (`just ljpeg-timing`, new):
  - Pentax K-3 III Monochrome (6304 × 4224, one restart-free strip): 692.1 → 103.2;
  - Leica M Monochrom Typ 246 (5984 × 4000, the same shape): 590.8 → 90.7;
  - Google Pixel 4a (4032 × 3024, 192 tiles): 323.7 → 60.8.

  Output and errors are byte-identical: the dnglab `raw_checksum` pins and every develop
  pin are unchanged, and two new tier-A tests compare every value, every error and its
  fields, and the position after each restart against a verbatim copy of the old reader
  on random tables and corrupted streams. No public item changed, the allocation count is
  unchanged, no `unsafe`, no new dependency. Each Huffman table grows by 12 KiB.
- **Packed 12- and 14-bit planes unpack about 25× faster** (`irradiance::plane`,
  SPEC-069, STAGE-020, PROJ-004, DEC-064). The uncompressed MSB-first path now decodes
  whole byte groups — 14-bit as 7 bytes → 4 samples, 12-bit as 3 bytes → 2 — and the
  per-sample bit reader decodes only the tail after the last whole group. Leica Q2
  Monochrom L1021223 (8424 × 5632, 14-bit, one strip), Apple M4 Pro, release, medians in
  ms, before → after, run back to back (`just unpack-timing`, new):
  - `unpack_into`, one thread: 239.0 → 9.7;
  - 8 SPEC-068 units of 704 rows on 8 threads: 31.2 → 1.4.

  Output and errors are byte-identical (the dnglab `raw_checksum` pins and every develop
  pin are unchanged); no public item changed, nothing allocates, no `unsafe`, no new
  dependency. 8- and 16-bit planes and Compression 7 are untouched.
- **Mono develop of Orientations 5–8 is faster** (SPEC-067, STAGE-019, DEC-062). Both
  mono orientation gathers (warp-free and post-warp) now visit the output in 64×64
  tiles for Orientations 5–8, whose source reads run down a column; 1–4 keep the row
  walk. Leica Q2 Monochrom L1021223, Apple M4 Pro, `develop_with_into`, release,
  medians in ms, before → after (`just orient-timing`):
  - warp-free (`warp_alpha` 0): O1 190 → 78, O5 332 → 95, O6 324 → 110, O7 371 → 146,
    O8 371 → 146;
  - post-warp (`warp_alpha` 1, the default for every Q2M frame): O1 574 → 567,
    O5 705 → 581, O6 698 → 576, O7 721 → 609, O8 724 → 621.

  Only the visiting order changed: output is byte-identical (MD5-pinned for all eight
  orientations), so `DEVELOP_VERSION` stays `"4"`. The new `orient-timing` example
  measures it.
- **`develop_into` / `develop_with_into` allocate at most once** (SPEC-065, DEC-060).
  They now run the same core as `develop_with_scratch_into`, feeding it one internal
  allocation of exactly `scratch_len` samples (none when that is 0). The warp output
  reuses the dead fixed-plane copy, so peak working memory on a file with both
  `FixBadPixelsConstant` and a warp drops from P + 2A to P + A samples. On a Leica Q2
  Monochrom frame: **1 allocation of 189,415,424 bytes, down from 6 totalling
  283,943,504**. Output is unchanged (MD5-pinned), so `DEVELOP_VERSION` stays `"4"`.
- **`opcode::parse_fix_bad_pixels_constant` and `opcode::parse_warp_rectilinear` no
  longer allocate** (SPEC-065). They walk the raw opcode framing instead of building
  `parse_opcode_list`'s `Vec`, with identical results and errors: every opcode is still
  read and every recognised one validated. `develop::apply_fix_bad_pixels_constant`
  allocates nothing either.
- `UnsupportedStripLayout`'s message no longer says tiled planes are unsupported; it
  now fires only for a plane with neither valid strip tags nor tile tags.

## [0.2.1] - 2026-11-11

Post-0.2.0 maintenance (STAGE-014, SPEC-056, DEC-053). It closes two of 0.2.0's
Known limitations: the two required-processing gaps. No pixel output changes for any
file that still develops (`DEVELOP_VERSION` unchanged), and the public surface only
grows. The `⚠` entry under **Changed** is the one that can turn a former `Ok` into a
typed `Err`. Tier-B corpus evidence was re-run by the cold verify: every held file
is byte-identical.

### Fixed

- **An `OpcodeList` tag that is present but unreadable now refuses the develop**
  (`irradiance::opcode`, SPEC-056, STAGE-014, PROJ-002; closes a 0.2.0 Known
  limitation) — a list whose payload offset or length does not fit the file was read
  as absent (DEC-012), so a file declaring required processing in a list this library
  could not read developed without it. Parsing stays tolerant (the file reads, the
  field is `None`, the tag is in `Sensor::malformed_tags`), but every `develop_*`
  entry and the colour stage primitives now return the new
  **`Error::UnreadableOpcodeList { list }`** (`ErrorKind::Corrupt`; additive, `Error`
  is `#[non_exhaustive]`). Lists are checked in order 1, 2, 3. No held corpus file
  is affected: every one still develops byte-identically, and `DEVELOP_VERSION` is
  unchanged. `DEC-053`.
- **The Sensor-taking stage primitives now run the required-processing check**
  (SPEC-056; closes a 0.2.0 Known limitation) — see **Changed**.
- **`cargo doc` with warnings denied is clean** (SPEC-056) — 19 public docs linked
  private items (rendered as plain text on docs.rs); they are reworded, not
  silenced. New gate `just doc-check` (CI `docs`) and its mutation red-proof
  `just doc-check-red-proof` (CI `docs-red-proof`).
- **The nested-cargo red-proof tests work with `CARGO_TARGET_DIR` set** (SPEC-056)
  — all 7 staged probe builds now build in their own `target/`, so the probe is
  found and a mutated staged crate never builds into the caller's target dir.

### Added

- **`opcode::check_required_processing(sensor, path)`** and the
  **`opcode::DevelopPath`** enum (`Mono`, `Colour`; `#[non_exhaustive]`)
  (SPEC-056, DEC-053) — the check every develop entry asks first, public so a caller
  composing the primitives itself (in particular the `Sensor`-less opcode appliers
  `warp::apply_warp_into` and `develop::apply_fix_bad_pixels_constant`) can ask the
  same question.

### Changed

- **⚠ `demosaic::demosaic_into`, `demosaic::demosaic_into_threaded` and
  `color::to_srgb_linear_into` now refuse** a `Sensor` that declares processing the
  colour path does not apply — a mandatory opcode (`UnsupportedRequiredOpcode` /
  `UnsupportedMandatoryOpcode`) or an unreadable list (`UnreadableOpcodeList`) —
  before any work, exactly as `develop_color_into` does (SPEC-056, DEC-053). Files
  without opcode lists, or with optional-only lists, are unaffected.

## [0.2.0] - 2026-11-10

The Bayer colour release (SPEC-042, DEC-052): everything since `0.1.1` — the Bayer
mosaic, Hamilton-Adams demosaic and colour develop (PROJ-002), DNG `Compression 7`
lossless-JPEG decode (PROJ-003), and the pre-0.2.0 review hardening (STAGE-010:
SPEC-052/053/054/055/039/040/041). Semver: in `0.x` a minor bump is the
compatibility boundary, so consumers move from `"0.1"` to `"0.2"` deliberately;
the `⚠` entries under **Changed** are the ones that can need a code change. Tier-B
corpus evidence was re-run on the release candidate (every held file bit-exact).
No colour-*accuracy* claim is made yet — see **Known limitations**.

### Security

- **A forged sensor size can no longer drive the caller into an out-of-memory
  abort** (`irradiance::plane`, SPEC-039, PROJ-002, pre-0.2.0 review finding #5) —
  `plane::unpack_into` checks the layout only after the caller has allocated `dst`,
  so a forged `ImageWidth`/`ImageLength` made the caller request gigabytes first,
  and the abort is uncatchable from a host such as a Python worker. The new
  preflight **`plane::validate(sensor, byte_order, file, max_pixels)`** runs before
  any allocation: it checks the caller's own pixel budget **first** (on both the
  uncompressed and the Compression-7 path — for a compressed plane it is the only
  bound available, since a few hundred compressed bytes legitimately expand to a
  multi-megapixel plane), then every pre-decode check `unpack_into` runs, through
  the same shared helpers. `max_pixels` is the caller's number, not a library cap
  (`usize::MAX` = no limit). `DEC-050`.

- **The container parser can no longer be amplified by aliased IFD tables**
  (`irradiance::ifd`, SPEC-052, PROJ-002, pre-0.2.0 review finding #1) — IFD entry
  tables at *distinct* offsets may overlap the same file bytes, so a small hostile
  file could make `Container::parse` read and allocate millions of entries (the
  reviewer measured ~6.3M entries, ~72 MiB, from a ~770 KB file). The walk now keeps
  a running total of every IFD's `count × 12` table bytes and rejects the file, before
  allocating, once that total exceeds the file length — so the entries parsed are
  bounded by `file_len / 12`. New typed error
  **`Error::IfdTableBytesExceedFile { declared, file_len }`** (additive; `Error` is
  `#[non_exhaustive]`). Well-formed files are unaffected: their tables are disjoint
  (the corpus DNGs' tables are ~0.003 % of the file). `MAX_IFDS`, `MAX_IFD_DEPTH`,
  `MAX_TAG_VALUES` and the cycle guard are unchanged. `DEC-046`.
- **The licence gate now checks dev-dependencies** (`deny.toml`, SPEC-055, PROJ-002,
  pre-0.2.0 review finding #4) — the policy says no copyleft dependency of any kind,
  dev-dependencies included, but cargo-deny's licence check skips dev-dependencies
  by default: `just deny` gathered all 48 crates of the root graph and evaluated the
  licence of one (`irradiance`), so a GPL dev-dependency passed both `just deny` and
  `just deny-fuzz`. `deny.toml` now sets `[licenses] include-dev = true`, and the
  real tree still passes on both graphs (`toml`, `ssimulacra2` and their transitives
  are all permissive). New mutation red-proof `scripts/deny-red-proof.sh`
  (`just deny-red-proof`, CI `licenses-red-proof`): a synthetic GPL-3.0-only
  dev-dependency is rejected by name in the root and the fuzz graph, and passes with
  the knob removed. No dependency added. `DEC-048`.

- **A wrong-shape Compression-7 strip is now refused instead of silently
  mis-decoded** (`irradiance::plane`, SPEC-053, PROJ-002, pre-0.2.0 review finding
  #2) — `unpack_into` sized each lossless-JPEG strip's row band to `rows × width`
  and checked only that the SOF-3 frame's *area* matched, so a frame that is an
  equal-area transpose of the strip (say 4 × 6 in a 6 × 4 band) decoded with the
  wrong row stride and returned `Ok` with a garbled plane. The frame's effective
  shape (`samples_per_line × components` by `lines`) is now bound to the strip's
  declared width and rows before any sample is decoded; a mismatch — including an
  unequal-area one, which used to surface as `LjpegPlaneWrongLength` — is
  **`Error::LjpegPlaneShapeMismatch { expected_width, expected_height, decoded_width,
  decoded_height }`**. Separately, a SOF-3 component declaring sampling factors
  other than `H = V = 1` was decoded as if it were `H = V = 1`; it is now
  **`Error::LjpegUnsupportedSampling { factor }`**. Both variants are additive
  (`Error` is `#[non_exhaustive]`). Correctly shaped `H = V = 1` files decode
  byte-identically — both held Compression-7 DNGs still match their pinned `dnglab`
  checksums — so `DEVELOP_VERSION` is unchanged. `DEC-047`.

### Fixed

- **A DNG that requires processing the develop does not perform is now refused,
  not silently mis-developed** (`irradiance::develop`, `irradiance::color`,
  SPEC-054, PROJ-002, pre-0.2.0 review finding #3) — DNG opcodes carry a `Flags`
  word; one without the optional bit is *required* processing. Previously a
  required opcode in `OpcodeList2` (dropped on read), any required opcode on the
  colour path (which applies none), a recognized opcode in a list its applier does
  not read, or a second required instance beyond the one applied, developed to a
  plausible-looking wrong image and `Ok(())`. Every public develop entry —
  `develop_into`, `develop_color_into`, `develop_color_f32_into`,
  `develop_color_into_threaded`, `develop_color_f32_into_threaded` — now checks
  every present opcode list first, before allocating, and returns the new typed
  **`Error::UnsupportedRequiredOpcode { list, id }`** (additive; `Error` is
  `#[non_exhaustive]`). An unrecognized required opcode keeps its existing
  `Error::UnsupportedMandatoryOpcode`; a broken opcode list is `Error::Truncated`.
  Optional opcodes are still skipped. No change to any develop that still succeeds
  (no `DEVELOP_VERSION` bump): the whole tier-B corpus develops byte-identically.
  `DEC-049`.

### Added

- **`Error::kind()` and `ErrorKind { Unsupported, Corrupt, CallerError }`**
  (`irradiance`, SPEC-040, PROJ-002) — a stable three-way classification of every
  `Error`, so a batch consumer can route a failure without matching ~55 variants:
  `Unsupported` (a well-formed file this library does not decode — skip it),
  `Corrupt` (malformed, truncated or hostile bytes — a bad file), `CallerError` (a
  wrong-length buffer or the caller's own `max_pixels` budget — fix the call).
  `ErrorKind` is `#[non_exhaustive]`; only the three kinds are a stability promise,
  and an individual variant may be re-classified later. `kind()` is a wildcard-free
  match, so a new `Error` variant cannot compile until it is classified. Additive:
  no `Error` variant, `Display` text or error-production site changed. `DEC-051`.
- **Cross-arch determinism evidence** (`tests/determinism.rs`, SPEC-041, PROJ-002) —
  committed 64-bit FNV-1a hashes of `plane::unpack_into`, `demosaic::demosaic_into`
  and `tone::to_linear_f32_into` output over four tier-A synthetic Bayer fixtures
  (RGGB/BGGR/GRBG/GBRG at 16/14/12/8-bit, both byte orders), asserted by a new CI
  `determinism` job on `ubuntu-latest` (x86_64) **and** `macos-latest` (arm64), in
  the dev and release profiles. The oracle is shown red (a one-bit sample flip moves
  all three hashes). `docs/determinism.md` names every float path: `to_linear_f32_into`
  is one correctly-rounded IEEE `f32` division; the `f64` colour (`DEC-033`) and warp
  paths are named as **unmeasured**. No library code changed; no new dependency.

- **`plane::validate`** (`irradiance::plane`, SPEC-039) — the allocation-free,
  panic-free validate-before-allocate preflight: returns `Ok(n)` (`n = width ×
  height`, the exact `dst` length `unpack_into` wants) or the same typed error
  `unpack_into` would return, plus the budget refusal. For an uncompressed plane
  `Ok(n)` guarantees the unpack succeeds and `n × bits ≤ 8 × file.len()`; for a
  Compression-7 plane it covers the structural checks, and the SOF-3 frame-shape
  binding (`DEC-047`) and sample decode stay decode-time checks. Reads no strip
  bytes. `DEC-050`.
- **`Error::PlaneTooLarge { pixels, limit }`** and **`Error::StripBytesExceedFile
  { declared, file_len }`** (SPEC-039) — additive (`Error` is `#[non_exhaustive]`).
- **Fuzz smoke jobs for `ifd`, `plane` and `ljpeg`** (CI, SPEC-039) — 60 s each,
  alongside `opcode`/`warp_opcode`; these targets were only compiled before. The
  `plane` target now drives the `validate → allocate(capped) → unpack_into`
  contract both ways, with forged-dimension and aliased-strip seeds.

- **`Sensor::opcode_list_2`** (`irradiance::ifd`, SPEC-054) — `OpcodeList2`'s raw
  bytes, kept on read like `opcode_list_1`/`opcode_list_3` (a malformed tag is
  `None` and listed in `malformed_tags`, `DEC-012`).
- **`test-fixtures` cargo feature** (dev-only, SPEC-054) — compiles in a doc-hidden
  `Sensor::test_fixture()` blank constructor for this crate's own integration
  tests. Off by default; carries no dependency.

- **Opt-in threaded demosaic and colour develop** (`irradiance::demosaic`,
  `irradiance::color`, SPEC-051, PROJ-002) — `demosaic_into_threaded`,
  `develop_color_into_threaded` and `develop_color_f32_into_threaded` take a
  thread count and split the output into row bands (`std::thread::scope`, no new
  dependency, no `unsafe`). On an M4 Pro a 5712×4096 colour develop runs ~1.95×
  faster at 2 threads and ~3.69× at 4; demosaic ~1.83× / ~3.30×. Output is
  byte-identical to the single-thread functions, and `threads = 1` is unchanged.
  `DEC-044`. (Entry added at the 0.2.0 cut; it was missing from `[Unreleased]`.)
- **`develop_color_f32_into`** (`irradiance::color`, SPEC-049, PROJ-002) — a public
  colour-develop entry point that writes scene-linear `f32` directly, equal to
  `to_linear_f32_into(develop_color_into(..))` to the bit (it quantises to `u16`,
  then divides by `65535.0`). Float consumers — the Python bindings, ML dataloaders
  — no longer hold the `u16` result and its `f32` copy at once. Additive, no other
  API change.

### Changed

- **⚠ `Cfa`, `WarpRect` and `Opcode` are now `#[non_exhaustive]`** (`irradiance::ifd`,
  `irradiance::opcode`, SPEC-042, PROJ-002) — completing the parser-output seal
  `Sensor` began (SPEC-054). They are built by the parser and read by consumers, so
  a future field or opcode variant is now additive, not breaking. Action required
  only if you **construct** a `Cfa` or `WarpRect` with a struct literal (use the
  value the parser returns instead) or **match** `Opcode` exhaustively (add a `_`
  arm). Reading fields, assigning them, and `Cfa { pattern, .. }` patterns are
  unchanged; each `Opcode` variant can still be built with a literal. The dev-only
  `test-fixtures` feature gains doc-hidden `Cfa::test_fixture` /
  `WarpRect::test_fixture` constructors for the crate's own tests (not part of the
  published API), and a self dev-dependency enables it so a bare `cargo test`
  compiles. `DEC-052`.
- **`plane::unpack_into` refuses uncompressed strips that alias** (SPEC-039) — it
  now shares `validate`'s checks, including the new rule that an uncompressed
  plane's `StripByteCounts` may not sum to more than the file length
  (`Error::StripBytesExceedFile`). Non-overlapping strips always satisfy it; no
  corpus file trips it. For a Compression-7 plane every strip's layout and in-file
  bounds are now checked before the first strip is decoded (previously strip by
  strip, interleaved with the decode), so a file with both a bad strip table and a
  bad SOF-3 stream reports the layout error. Every other input keeps its error and
  its error precedence — a wrong-length `dst` still wins over a bad layout.
- **A SOF-3 scan with no trailing EOI marker is documented as valid** (SPEC-039,
  `DEC-050` §4) — the scan completes on sample count; truncation before that is
  `Error::Truncated`. Behaviour unchanged, now pinned by a test.
- **README, conformance matrix: Compression-7 is decodable** — the README status
  block and PROJ-003 scope line, and the Leica M Monochrom (Typ 246) and Pentax
  K-3 III Monochrome rows, still described Compression-7 as unwired/pending; both
  held files decode bit-exact since SPEC-043/046/044. Added a tested-DNG-modes
  table to the README.

- **`cargo install irradiance` no longer installs the internal `irr` tool**
  (`Cargo.toml`, SPEC-055, PROJ-002, pre-0.2.0 review finding #6) — `irr` is a
  dev/oracle binary, not a product surface (`library-not-application`), but it was
  declared unconditionally, so a default build, `cargo install` and the published
  package all built it. It now sits behind a new empty `irr` cargo feature
  (`required-features = ["irr"]`); build it with `cargo build --features irr`.
  `cargo test --all-features` still builds it for the demosaic oracle test. The
  library API is unchanged. New check `scripts/package-targets-check.sh`
  (`just package-targets-check`, CI `package-surface`) builds the tree and the
  packaged crate with default features and fails on any executable. `DEC-048`.
- **⚠ `Sensor` is now `#[non_exhaustive]`** (`irradiance::ifd`, SPEC-054,
  `DEC-049`) — `Sensor` is a parser-output view that `Container::sensor` builds and
  callers read. Sealing it makes this release's new field (`opcode_list_2`), and
  every later one, non-breaking. **Breaking for callers that built a `Sensor` with
  a struct literal or `..rest` update**: obtain one from `Container::sensor()`
  instead (its public fields stay readable and assignable). `Cfa`, `WarpRect` and
  `Opcode` are sealed separately before 0.2.0 (SPEC-042).
- **⚠ Colour develop now crops and orients like the mono develop — `dst` is
  smaller** (`irradiance::color`, SPEC-050, PROJ-002) — `develop_color_into` and
  `develop_color_f32_into` now apply `ActiveArea` → `DefaultCrop` → `Orientation`
  exactly as `develop_into` does, so the optical-black masked border is dropped
  and a rotated file comes out rotated. **Breaking for callers:** size `dst` from
  `develop::output_dimensions(&sensor)` × 3, not `width × height × 3` (a
  whole-plane `dst` is now `Error::RgbBufferWrongLength`), and a hostile geometry
  is the same typed `InvalidActiveArea` / `InvalidDefaultCrop` /
  `UnsupportedOrientation` the mono path returns. The kept pixels' colours are
  **unchanged** — byte-identical to the previous whole-plane render at their
  source; only the frame moves. A file with no `ActiveArea`/`DefaultCrop` and
  orientation 1 is byte-identical to before. `DEVELOP_VERSION` 3 → 4; no new
  scratch buffer (peak RSS falls by the smaller `dst`). `irr color` writes the
  cropped image. `DEC-043`.

- **Colour develop uses ~134 MB less peak memory, output unchanged**
  (`irradiance::color`, SPEC-049, PROJ-002) — `develop_color_into` was fused from
  three buffered passes into two: level-normalisation now runs once into a small
  rolling row cache as demosaic reads, and the colour matrix is applied per pixel
  straight into `dst`, so the `normalized` mosaic and the `camera_rgb` intermediate
  are gone (only a `w·h` green plane and a ~91 KB row ring remain). Measured peak
  RSS at 23 MP fell 358.7 → 224.9 MiB (−133.9 MiB) at no speed cost (develop within
  ~4% of baseline). Output is **bit-identical** — same integer ops, same order
  (the goldens and a byte-for-byte equivalence test are the gate). `DEC-042`.

- **Demosaic is about 1.69× faster, output unchanged** (`irradiance::demosaic`,
  SPEC-048, PROJ-002) — `demosaic_into` gained a row-wise **interior fast path**:
  interior pixels read their neighbours by direct index into per-row slices,
  skipping edge reflection and per-read bounds checks, while the 2-pixel border
  keeps the reflecting path. The kernel arithmetic is unchanged, so the output is
  **bit-identical** — the demosaic golden hashes plus a byte-for-byte equivalence
  test against a reflecting reference are the gate. Measured 24 MP median
  `demosaic_into` 533.0 → 316.2 ms (`DEC-041`). No public API, no dependency, no
  `unsafe`; per-row slices keep the interior panic-free by construction.

- **Colour develop now honours the DNG `ActiveArea` origin** (`irradiance::color` /
  `irradiance::demosaic`, SPEC-047, PROJ-002) — `develop_color_into` and `demosaic_into`
  now index each pixel's Bayer colour and its BlackLevel/WhiteLevel 2×2 slot from the
  `ActiveArea` origin (a shared `active_area_origin` helper plus a wrapping offset), not
  the plane's top-left. A DNG whose `ActiveArea` origin is odd previously developed a flat
  grey to **magenta** (`0.589 0.000 0.669`) with no error raised; it now stays grey,
  matching LibRaw (`~0.200` per channel), proven by a grey-stays-grey red-proof across all
  four origin parities and the four Bayer phases. **Even-origin files are byte-identical**
  (no change for the Canon 5D3 / Nikon D300S corpus), and `develop_color_into`'s buffer
  contract is unchanged — the masked-border crop and full `DefaultCrop`/`Orientation`
  parity are a separate STAGE-012 follow-up. `DEVELOP_VERSION` is bumped to `3` (`DEC-040`).
  No new public API, no new dependency. Raised by the pyirradiance rawpy/LibRaw benchmark.

- **DNG `Compression 7` sensor planes now route through the lossless-JPEG decoder**
  (`irradiance::plane`, SPEC-043, PROJ-003) — `plane::unpack_into` dispatches on the
  `Compression` tag: a `Compression 7` (SOF-3 lossless JPEG) plane now decodes each
  strip through the internal `ljpeg` decoder instead of being rejected at the gate
  with `Error::UnsupportedCompression`, while **uncompressed planes take the existing
  path byte-for-byte unchanged** (pinned by a characterization test) and any other
  compression code stays the clean typed `UnsupportedCompression` it always was. **No
  new public API, no new `Error` variant, no new dependency** (`ljpeg` stays
  `pub(crate)`; the only new surface is a `#[cfg(test)]` encoder re-export).
  Single-component SOF-3 decodes **bit-exact** (single- and multi-strip, both container
  byte orders), proven by six tier-A tests (hand-built via the STAGE-009 encoder). The
  two held monochrome files (Leica M Typ 246, Pentax K-3 III) are **two-component
  (`Nf=2`) column-interleave** SOF-3, so they now **reach** the decoder and defer
  cleanly with a typed `LjpegUnsupportedComponentCount`; end-to-end decode of them lands
  with SPEC-046 (the two-component decode, DEC-037) plus SPEC-044's bit-exact `dnglab`
  check. The binding is panic-free under `#![forbid(unsafe_code)]` + the five-lint deny
  policy.

- **Lossless-JPEG header parsing hardened for the public `Compression 7` route**
  (`irradiance::plane` / internal `ljpeg`, SPEC-045, PROJ-003) — the SOF-3 header parser
  now rejects a point transform at or above the sample precision, a non-DC or
  out-of-range Huffman table, and lets a later Huffman table with the same destination
  replace an earlier one — each a **typed `Error`, never a panic** — so a truncated or
  hostile `Compression 7` strip fed through the public `plane::unpack_into` fails cleanly.
  A held `Compression 7` file decodes to a **byte-identical** `u16` plane across two
  independent decodes (plane-level determinism, integer-only by construction); the
  `plane` / `develop` / `demosaic` fuzz targets now exercise the **public** Compression-7
  route continuously; and the DNG `Compression 7` binding gains a provenance-ledger entry.
  No new public API, no new dependency; `ljpeg` stays `pub(crate)`. This is the capstone
  of STAGE-011 — the compressed-plane lossless-JPEG binding (PROJ-003) is complete.

- **Colour matrix is now scene-adaptive — dual-illuminant interpolation**
  (`irradiance::color`, SPEC-034, PROJ-002) — for a DNG carrying **two** colour
  calibrations (`ColorMatrix1/2`, and usually `ForwardMatrix1/2`, at
  `CalibrationIlluminant1/2`), `to_srgb_linear_into` / `develop_color_into` now build the
  camera→XYZ matrix from the calibration **interpolated at the scene colour temperature**
  (the DNG reciprocal-temperature `NeutralToXY` method — `AsShotNeutral` → McCamy CCT →
  mired interpolation weight `g`, **DEC-034**), instead of using the first illuminant
  only. The result is materially more accurate across illuminants (a daylight shot is no
  longer rendered through a tungsten calibration). The **public API is unchanged** (no new
  functions, signatures, or `Error` variants — the weight is an internal, once-per-image
  refinement), and only the decoded pixel values change, **only for dual-calibration
  files**: a **single-calibration** sensor (no `ColorMatrix2`, or a missing/unknown
  `CalibrationIlluminant`) is **byte-identical** to SPEC-033. The weight is committed-constant
  **`f64`**, `+ − × ÷` only (McCamy is a polynomial, no `powf`/transcendental — byte-identical
  across platforms, **DEC-033**/**DEC-034**). Verified **bit-exact** on analytic fixtures
  against an independent `NeutralToXY` re-derivation, with a perturbed-`ColorMatrix2`
  red-proof (**DEC-017**); every divide guarded (no panic, no NaN). The
  `ColorMatrix`-path scene-white→D50 chromatic-adaptation CAT remains deferred to a
  follow-on judged by SPEC-035's ΔE (DEC-034 Non-Goal).

- **Demosaic kernel upgraded to Hamilton-Adams** (`irradiance::demosaic`, SPEC-031,
  PROJ-002) — `demosaic_into` now interpolates with the **Adams-Hamilton** directional
  kernel (directional green on the lower-gradient axis + colour-difference red/blue)
  instead of SPEC-030's bilinear baseline — a real quality step (directional green
  removes most of bilinear's edge zippering / false colour). The public signature, the
  caller-owned zero-alloc buffer contract (DEC-016 / DEC-032 — the two passes share the
  green plane in `dst`'s own green slots) and the `irr demosaic` P6 output are all
  unchanged; only the decoded pixel values change. Per **DEC-031** the algorithm is
  Hamilton-Adams (US 5,629,734, **expired**), **not** Malvar-He-Cutler — MHC is still
  patent-encumbered (US 7,502,505, active to ~2027-01-25) and a patented method in a
  permissive crate defeats the thesis: **clean-room beats copyright, not patents**.
  Verified **bit-exact** on analytic fixtures (interior / edge / corner, a
  directionality fixture, the classifier tie, DC-preservation, BGGR) with a
  perturbed-kernel red-proof (DEC-017). Output stays **uncorrected** camera-space
  linear RGB — colour is STAGE-008.

### Added

- **Both held DNG `Compression 7` files now decode bit-exact against `dnglab`**
  (`irradiance::plane`, SPEC-044, PROJ-003) — the Leica M Monochrom Typ 246 (big-endian,
  P=12) and the Pentax K-3 III Mono (little-endian, P=14) now decode through the public
  `plane::unpack_into` to a `u16` plane whose MD5 **equals** `dnglab analyze --raw-checksum`
  exactly (`c72e7d9579e2adaef9c6247841b8ac1d` and `98bae1339c25eb6e04fbac6b5f643189`), and
  develop end-to-end through the existing pipeline unchanged — a source swap, not a second
  pipeline. To get the Pentax file to decode at all, the lossless-JPEG header parser now
  **skips `APPn` (`0xFFE0..=0xFFEF`) and `COM` (`0xFFFE`) marker segments by their declared
  length** (**DEC-039**): that file carries an `APP0` segment between its Huffman table and
  the start of scan that the parser previously rejected. The skip is bounds-checked (a bad
  length is a typed `Error`, never a panic); the Leica file carries no `APPn`, so its decode
  is byte-for-byte unchanged, as is the single-component path. The real-file oracle also
  **confirms SPEC-046's column de-interleave mapping** on both byte orders — the thing the
  analytic round-trip could not prove (`shared-path-oracle-tautology`) — and is proven red
  by a staged-copy fault injected into the `ljpeg` decode. **No new public API, no new
  `Error` variant, no new dependency.**

- **SOF-3 decoder now decodes two-component (`Nf=2`) column-interleave — internal**
  (`irradiance` `ljpeg`, SPEC-046, PROJ-003) — the `pub(crate)` `src/ljpeg.rs` decoder
  grows to decode the two-component column-interleave SOF-3 frame both held monochrome
  Compression-7 DNGs actually use (Leica M Typ 246 at P=12, Pentax K-3 III at P=14):
  `reconstruct_two_component` decodes the interleaved scan with genuine **per-component**
  predictor state and de-interleaves the two column phases into one `2·X`-wide monochrome
  `u16` plane; DC tables are keyed by `Td` (both held files share `Td=0`), and the length
  check keys on `Nf`. The `Nf=1` path is **byte-for-byte unchanged**; `Nf>2` (Bayer / CFA
  colour) stays a clean typed `LjpegUnsupportedComponentCount` (DEC-037). Proven bit-exact
  at P=12 / P=14 by an analytic two-component round-trip with an `oracle-must-be-shown-red`
  red-proof (an independent reference decoder defeats the shared-helper tautology). **No
  public API, no new `Error` variant, no new dependency** — `ljpeg` stays `pub(crate)`; the
  real-file bit-exact confirmation and the exact de-interleave mapping are SPEC-044
  (`dnglab --raw-checksum`).

- **SOF-3 decoder proven panic-free on hostile input — internal, completes
  STAGE-009** (`irradiance` `ljpeg`, SPEC-038, PROJ-003) — a `ljpeg` libFuzzer
  target now drives the full single-component SOF-3 decoder (SPEC-036 + SPEC-037)
  through a dev-only `fuzzing` cargo feature (an empty `[features] fuzzing = []` +
  a `#[cfg(feature = "fuzzing")] #[doc(hidden)]` entry, **DEC-036** — a feature,
  not `cfg(fuzzing)`, so the plain-`cargo clippy` fuzz-graph CI gate still compiles
  it), and ran **3,098,220+ executions with no crash**. 14 own-work SOF-3 seeds (9
  valid across predictors 1..7 / 8-12-16-bit / point-transform / restart, 5 hostile:
  truncated header, truncated scan, oversized DHT, `Nf≠1`, bad marker) plus two
  in-crate replay unit tests assert every truncated / oversized-table /
  forged-dimension bitstream returns a typed `Ljpeg*` `Error` rather than panicking,
  under `#![forbid(unsafe_code)]` + the five-lint deny policy. **No public API change
  and no new `Error` variant** — `ljpeg` stays `pub(crate)` (STAGE-011 owns the real
  surface) and no new runtime dependency. This is the safety half of STAGE-009; with
  it the single-component SOF-3 lossless-JPEG core decoder is **complete** (bytes →
  u16 plane, bit-exact and panic-free), with the DNG `Compression 7` container
  binding + `dnglab` bit-exact check left to STAGE-011.

- **SOF-3 single-component decoder completed — internal** (`irradiance` `ljpeg`,
  SPEC-037, PROJ-003) — `ljpeg::reconstruct` / `decode_into` turn the SOF-3 entropy
  front-end's per-sample differences into the `u16` sensor plane: predictors 1–7,
  the §H.2.1 boundary rules, the point transform (`out = reconstructed << Pt`), and
  restart reset (T.81 Annex H.1), proven by an in-harness encode→decode round-trip
  oracle with a perturbed-decoder red-proof. Adds one more additive `Error` variant
  (`LjpegPlaneWrongLength`). Still `pub(crate)` and not reachable until STAGE-011
  wires `Compression 7`; SPEC-038 (fuzz) remains.

- **SOF-3 lossless-JPEG entropy front-end — internal** (`irradiance` `ljpeg`,
  SPEC-036, PROJ-003) — a new `pub(crate)` `src/ljpeg.rs` decodes the entropy
  layer of a DNG `Compression 7` (lossless JPEG, ITU-T T.81 Annex H) sensor plane:
  it parses the SOF-3 marker/segment structure into the single-component `Frame`
  (precision, dimensions, point transform, predictor, restart interval) + the DC
  `HuffTable`, then reads the `0xFF`-destuffing MSB-first entropy scan and
  `DECODE`+`RECEIVE`+`EXTEND`s each sample to a signed difference. It adds **seven
  additive `Ljpeg*` variants** to the public `#[non_exhaustive]` `Error` —
  **additive, non-breaking, and not yet producible** (nothing in the crate
  constructs them until STAGE-011 routes `Compression 7`). No public API or
  runtime behaviour is reachable yet; this is the first half of STAGE-009's
  compressed-bytes→`u16` decoder (SPEC-037 adds predictor reconstruction, SPEC-038
  the fuzz target). Implemented **clean-room** from the published T.81 standard
  (**DEC-035** — patent-clean: the lossy-DCT and arithmetic-coding JPEG patents
  expired and never read on SOF-3 Huffman), never from Adobe's DNG SDK; panic-free
  on untrusted input under `#![forbid(unsafe_code)]` + the five-lint deny policy.

- **Colour transform — first display-referred colour render** (`irradiance::color`,
  SPEC-033, PROJ-002) — new `color::to_srgb_linear_into(sensor, &[u16], &mut [u16])`
  turns camera-space linear RGB into **linear-sRGB** by white balance
  (`AsShotNeutral`) + camera→XYZ(D50) (`ForwardMatrix1`, else inverted `ColorMatrix1`;
  single illuminant) + XYZ(D50)→linear-sRGB, folded into one 3×3 matrix built once per
  image; and `color::develop_color_into(sensor, &[u16], &mut [u16])` composes the whole
  mosaic→picture path (per-channel level-normalize → `demosaic_into` → the matrix). The
  arithmetic is committed-constant **`f64`**, `+ − × ÷` only (**DEC-033**): the
  irrational sRGB (IEC 61966-2-1) and Bradford (D50→D65) constants are committed `S`/`B`
  arrays, so the transform is byte-identical across platforms — the same basis `tone`
  relies on. The sRGB **OETF** is **not** applied here (`color` outputs linear-sRGB;
  `tone::encode_srgb16_into` encodes — DEC-025). The apply is scale-free (`65535 ≡ 1.0`,
  DEC-018) and clamps before the round-half-up quantize. New `Error` variants
  `ColorSourceWrongLength` and `MissingColorCalibration` (a zero-denominator required
  rational, absent/ill-shaped `AsShotNeutral`/`ForwardMatrix`/`ColorMatrix`, or a
  singular `ColorMatrix` → typed error, never a panic), and a new **`irr color`**
  subcommand emitting a **P6 PPM** — the first recognisable colour picture. Verified
  **bit-exact** on analytic fixtures against an independent reference with a
  perturbed-`ForwardMatrix` red-proof (DEC-017). Caller-owned buffers, no alloc on the
  matrix path (DEC-016). (Note for the eventual publish — DEC-028.)
- **Bilinear Bayer demosaic** (`irradiance::demosaic`, SPEC-030, PROJ-002) — new
  `demosaic::demosaic_into(sensor, &[u16], &mut [u16])` turns a Bayer **mosaic** into
  a 3-channel **interleaved camera-space linear RGB** image (caller-owned buffer, no
  alloc — DEC-016). Bilinear interpolation, **phase-driven** by `Sensor.color_filter`
  (not hard-coded RGGB), **phase-preserving reflect** border, round-half-up integer
  averages. New `Error` variants for the mono/absent-CFA, unsupported-CFA and
  wrong-length cases, and a new **`irr demosaic`** subcommand emitting a **P6 PPM** —
  the first multi-channel output irradiance produces. Verified **bit-exact** on
  analytic fixtures with a perturbed-kernel red-proof (DEC-017), confirmed genuinely
  red by an independent reviewer. Output is **uncorrected** (no white balance, no
  colour matrix — those are STAGE-008), so it reads greenish/flat; the recognisable
  picture is STAGE-007 + STAGE-008. (Note for the eventual 0.1.0 publish — DEC-028.)
- **Colour metadata parsed** (`irradiance::ifd`, SPEC-026, PROJ-002) — `Sensor` now
  exposes the DNG colour-metadata block: `color_matrix_1`/`_2`,
  `forward_matrix_1`/`_2` and `as_shot_neutral` (a new verbatim `Rational { num, den }`,
  read by `Container::rationals()` — SRATIONAL + fractional RATIONAL, with
  `Error::RationalValueOutOfRange` on the `RATIONAL → i32` narrow), the
  `calibration_illuminant_1`/`_2` light-source codes, and the full per-channel
  `black_levels` / `white_levels`. The matrices/illuminants/`AsShotNeutral` read
  from `IFD0`, the per-channel levels from the sensor IFD; each is an
  interpretation-class field — a malformed tag costs that field, never the file
  (DEC-012). **Parsed and exposed only, not applied to pixels** (demosaic is
  STAGE-007, colour is STAGE-008). Verified **exactly** against `exiftool` +
  `dnglab` on both corpus Bayer DNGs by i128 cross-multiplication, no tolerance
  (DEC-030); `irr ifd` surfaces every field. The monochrome scalar metadata path is
  unchanged. Completes STAGE-006 — the Bayer sensor is now fully read (bit-exact
  plane + truthful colour metadata).
- **Above-WhiteLevel samples accepted** (`irradiance::plane`, SPEC-029, PROJ-002) —
  `plane::unpack_into` no longer rejects a sample above `WhiteLevel` (specular
  highlights are legal); raw values are preserved, not clamped. Amends **DEC-008**
  (via DEC-029) and removes `Error::SampleExceedsWhiteLevel`. With SPEC-028, both
  corpus Bayer DNGs (Canon single-strip, Nikon 12-strip) now decode fully —
  unblocking the bit-exact colour-plane oracle.
- **Multi-strip sensor planes** (`irradiance::plane`, SPEC-028, PROJ-002) —
  `plane::unpack_into` now assembles a plane stored as **N strips** (each strip
  unpacked into its own rows; sub-byte depths padded per-strip), not just a single
  strip — opening the common multi-strip layout (e.g. a Nikon D300S Bayer DNG, 12
  strips). Single-strip planes stay byte-for-byte unchanged; panic-free and fuzzed
  (20M+ runs, 0 crashes).
- **CFA (Bayer) sensor recognition** (`irradiance::ifd`, SPEC-024, PROJ-002) — the
  sensor gate now accepts a colour-mosaic DNG (`PhotometricInterpretation == 32803
  (CFA)`, `SamplesPerPixel == 1`) alongside the monochrome `LinearRaw` plane, and
  `Sensor` exposes a structured `Cfa` model (`CFAPattern` / `CFARepeatPatternDim` /
  `CFAPlaneColor` / `CFALayout`), `None` for a monochrome sensor. Parsed as an
  interpretation-class field — a malformed CFA tag costs that field, never the file
  (DEC-012) — and the mosaic plane still reads bit-exact. No demosaic or colour
  yet; the monochrome path is byte-for-byte unchanged.

### Known limitations

- **No colour-accuracy claim.** The colour develop path ships (white balance,
  dual-illuminant camera→XYZ, Bradford adaptation, sRGB), and it is bit-exact
  against its own independent transcriptions, but it has not yet been measured
  against a physical reference: the ColorChecker ΔE2000 oracle (SPEC-035) is
  blocked on capturing the chart. Treat colour as plausible, not calibrated.
- **The colour develop does not run the `OpcodeList` stages** (`WarpRectilinear`,
  `FixBadPixelsConstant`) that `develop_into` runs. A file that *requires* them is
  refused with `Error::UnsupportedRequiredOpcode` (SPEC-054); optional ones are
  skipped.

## [0.1.1] - 2026-10-29

First crates.io release (DEC-028): the monochrome, uncompressed-DNG develop
pipeline ("monochrome, uncompressed, one camera"), through STAGE-005. Identical
source to the yanked 0.1.0, re-published with a trimmed package (`#33` publish →
`#34` trim → `#35` bump). Everything under `[Unreleased]` above — the Bayer
plane, colour metadata, demosaic and the colour transform — landed *after* this
release and is **not** in it.

### Added

- The crate exists: `irradiance` library + `irr` dev binary, edition 2021,
  measured MSRV 1.90, **zero dependencies**, `MIT OR Apache-2.0` (SPEC-001).
- Panic-free lint policy (`unwrap_used`, `expect_used`, `indexing_slicing`,
  `panic`, `arithmetic_side_effects` at `deny`; `#![forbid(unsafe_code)]`),
  enforced by a **red-proof that is itself proven red** — it injects violations
  into a copy of the real library and requires a clean negative control, so it
  fails if the policy is deleted, weakened to `allow`, downgraded to `warn`, or
  if clippy never ran (DEC-009).
- **The TIFF/IFD container reader** (`irradiance::ifd`, SPEC-003) — the first
  code in this library to read an actual RAW file. Walks IFD0's chain, recurses
  `SubIFDs` (tag 330), and reads entry tags, types, counts and payloads, with
  **every** offset and length bounds-checked into a typed `Error`. Depth-,
  cycle- and count-guarded: a `SubIFD` that points at itself terminates with
  `Error::CyclicIfd` rather than recursing forever.
  - Sensor-IFD selection keys on `NewSubfileType == 0 &&
    PhotometricInterpretation == 34892 && SamplesPerPixel == 1` — **never on
    largest dimensions**, because a Q2M's `SubIFD2` is a full-resolution JPEG
    preview only 56 px narrower than the plane.
  - Verified against `exiftool 13.55` on all **7** corpus files — **6 `II` / 1
    `MM`** by byte order, and **6 DNG / 1 PEF** by container; the two are
    independent axes and the PEF is `II` as well. Four bodies: Leica Q2
    Monochrom ×3, Leica M Monochrom, Leica M Monochrom (Typ 246, the only `MM`),
    Pentax K-3 III Monochrome ×2. Includes the Pentax's malformed
    `BlackLevelRepeatDim`, which costs the tag and not the file.
  - Compressed planes (2 JPEG, 1 Pentax PEF) are **rejected cleanly** with
    `Error::UnsupportedCompression`; their tags stay readable.
- **A fuzz target, shipped in the same change** (`fuzz/fuzz_targets/ifd.rs`,
  AGENTS §12 bar 2) with a committed hand-built seed corpus, and **shown to
  work**: a deliberately unchecked index was caught by libFuzzer in under a
  second (exit 77 + crash artifact), then removed. 13.0 M executions clean on
  the restored code.
- `irr ifd [--entries] <file>` — dumps the container walk and the sensor
  plane's tags, including the free layer-0 packing check
  (`width x height x bits == StripByteCounts x 8`).
- `just fuzz` / `just fuzz-seeds`, which encode the `cargo fuzz` PATH trap so
  nobody rediscovers it.
- CI: `fmt --check`, `clippy -D warnings`, `test`, **two** `cargo deny check
  licenses` jobs — one for the library's graph and one for `fuzz/`'s, which is a
  separate package and a separate graph (DEC-011) — an MSRV check, and the lint
  red-proof.
  ⚠ CI **cannot** verify decode correctness — tier-B corpus files are never
  committed (DEC-003), so a green badge does not mean the decoder is bit-exact.
- **The live metadata oracle** (`tests/metadata_oracle.rs`, `tests/support/tools.rs`,
  SPEC-005) — `Sensor` is now diffed against `exiftool 13.55` and
  `dnglab analyze --meta --json`, shelled out to fresh every run, replacing a
  frozen hand-transcribed table. No new dependency: `exiftool -T` needs no
  parser, and `dnglab`'s JSON is read by asserting the handful of keys this
  oracle needs are unique in the document before trusting a match.
  - `exiftool` cross-checks all eleven tag-level fields on all **7** corpus
    files, absence included (an M Monochrom's missing `ActiveArea`, a Pentax
    PEF's five absent DNG tags).
  - `dnglab` cross-checks six scalars on the **6 DNG** files (excludes the PEF —
    its values come from rawler's camera database, not the file, evidenced by
    a `bitDepth` of 16 against the file's own `BitsPerSample` 14) and asserts,
    rather than ignores, that its `cropArea.p` is sensor-absolute
    (`ActiveArea` origin + `DefaultCropOrigin`) where ours and exiftool's are
    DNG-relative.
  - The Pentax DNG's malformed `BlackLevelRepeatDim` (`DEC-012`) is asserted
    three ways in one test: exiftool reads a bare `1`, dnglab warns on stderr
    and substitutes, and our reader reports `None` with `50713` recorded in
    `malformed_tags`.
  - **Proven red, both directions** (`oracle-must-be-shown-red`): a tier-A
    pair replays a committed `exiftool` line through the real parsing code
    with no tool and no corpus (CI's only reachable half) — clean on an
    honest reading, exactly one named `Mismatch` on one perturbed field. A
    tier-B pair patches `ActiveArea`'s payload bytes in an in-memory copy of a
    real file (mutation asserted to have actually changed the buffer first),
    diffs the patched reader against the tool reading of the *original* file,
    and confirms re-running on the unpatched bytes is clean again.
  - `just oracle-meta` runs this file alone; both tool-absence and
    corpus-absence skip loudly, naming what is missing.
- **Tone curve and the three output modes** (`src/tone.rs`, SPEC-019). The
  scene-linear `u16` develop result is encoded for display through a
  **table-driven sRGB OETF** (IEC 61966-2-1): the library runs no `powf` — the
  curve is two committed, regenerable lookup tables (`just gen-tone-table`),
  byte-identical across platforms by construction. Three caller-owned encoders:
  `to_linear_f32_into` (scene-linear, no curve), `encode_srgb16_into` (16-bit
  sRGB) and `encode_srgb8_into` (8-bit sRGB); `irr develop --format` selects
  among them. `develop_into` is unchanged — `DEC-018`'s scene-linear output
  stands; the encoders are a composable layer on top (`DEC-025`).
  - **Analytic tone oracle, proven red** (`oracle-must-be-shown-red`,
    `tests/tone_oracle.rs`): every table entry is checked against the sRGB
    formula recomputed in `f64` to within ±1 code value — independent of rawler
    — and a deliberately perturbed entry is confirmed to turn the oracle red,
    then reverted byte-identical.
- **The develop warp branch is now pinned to the fixed plane** (`tests/develop.rs`,
  SPEC-022). `develop_into`'s `WarpRectilinear` branch already developed the
  `FixBadPixelsConstant`-repaired plane, but nothing asserted it — SPEC-017's
  coverage reached only the no-warp branch, and every real Q2M frame takes the
  warp branch. A synthetic tier-A fixture (a bad pixel at the warp's
  optical-centre fixed point plus a non-identity warp) now proves the fixed
  value reaches the developed output through the warp branch, **shown red**
  (`oracle-must-be-shown-red`): severing the branch to the raw source turns the
  two new tests red (suite 243/0/3 → 241/2/3) while SPEC-017's no-warp assertion
  stays green. No `src/` change — latent hardening that closes the hole before a
  bad-pixel-bearing frame arrives.

### Known gaps

- No pixel decode or unpack yet — `StripOffsets`/`StripByteCounts` are read as
  **tags** only. The unpacker and DEC-008's two-path (`bits % 8`) rule are
  STAGE-002.
- No typed tag model: `irradiance::ifd` widens `BYTE`/`SHORT`/`LONG` to `u32`
  and returns `Error::UnexpectedFieldType` for `RATIONAL` and the signed types.
  SPEC-004 owns that.
- No multi-strip corpus file. All seven held planes are single-strip, and the
  tests **assert** that (`tests/ifd_reader.rs:352`, `:443`, `:448`) rather than
  merely not exercising the alternative — so the day a multi-strip file arrives
  it fails those assertions loudly instead of silently taking an untested path.
  That is the right way round, but it is a test to update, not a reader bug.

### Changed

### Fixed

- **Gate scripts can no longer report green without their check running**
  (SPEC-023, STAGE-005's capstone — the generalisation of SPEC-016/021/011).
  Every gate here is a `set -euo pipefail` shell script, and in that context an
  unguarded `grep` aborts the whole script on no-match while a process- or
  command-substitution's non-zero exit is invisible to `set -e` — either way a
  gate can print a green verdict (or die) with its check never having run. A new
  `just gate-audit` (`scripts/gate-audit.sh`) + a CI job scan all **8**
  verdict-bearing `scripts/*.sh` for that shape, name each offender and which
  shape, exclude comments, and — because the audit is itself source-matching
  tooling — **assert their own scan count**, so a glob matching nothing is a loud
  failure, not a silent pass. Shipped with a red-proof
  (`oracle-must-be-shown-red`, which covers gates): a shape injected into a
  **copied** gate is caught by name with a clean negative control and isolation,
  the working tree untouched. The three live offenders are fixed and each proven:
  `validate.sh` (a non-`SyntaxError` ruby fault now turns the gate RED instead of
  a green *"0 … parseable"*), `handback-sync.sh` (a `superseded` handoff is
  skipped, not treated as `pending` — closing the
  `handback-sync-trips-on-superseded-handoffs` signal and retiring the manual
  `synced_at` kludge SPEC-016's ship needed for `HANDOFF-038`), and
  `decisions-audit.sh` (a DEC missing its `# DEC-` H1 no longer aborts the lint
  silently). No `src/` change.
- **The fuzz crate is now linted** (SPEC-011). `fuzz/` is a second cargo graph
  DEC-011 keeps outside the library's `[dependencies]`, so `cargo clippy
  --all-targets -- -D warnings` at the repo root mentioned `irradiance-fuzz`
  **zero** times — a clippy regression in a fuzz target would have shipped
  silently. A new `just lint-fuzz` (`cargo clippy --manifest-path fuzz/Cargo.toml
  --all-targets -- -D warnings`) and a CI job close it, exactly as `deny-fuzz`
  did for the licence gate: the gate is now **two invocations, both required**.
  Scope is clippy's default `-D warnings`, **not** the library's five panic-free
  lints (the fuzz harness is dev-only glue, not an attacker-surface — `DEC-027`,
  extending DEC-011). Shipped with a red-proof (`oracle-must-be-shown-red`, which
  covers gates): an injected `unnecessary_cast` is caught only because
  `-D warnings` promotes it, with a clean negative control. No `src/` or
  fuzz-target change — the crate was already clippy-clean.
- **The develop oracle stops claiming warp-bearing pixels it cannot see**
  (SPEC-021). SPEC-020's SSIMULACRA2-vs-`dnglab --srgb` tolerance (≥85) was
  advertised over all pixels, but `dnglab`/`rawler` implement **no** DNG
  OpcodeList processing and `dnglab` ignores EXIF `Orientation`, so for
  warp-bearing and rotated frames the comparison is structurally meaningless (a
  *correct* `WarpRectilinear` scores −60.169 against dnglab's uncorrected
  reference, vs a +83.145 no-warp baseline). The oracle's scope is now formally
  narrowed to **warp-free, Orientation-1 pixels** (new `DEC-026` amending
  DEC-005; a carve-out in `docs/oracle-contract.md`), and SPEC-018's two dead
  `#[ignore]`'d oracle tests are **retired, not hidden**: replaced by a passing
  characterization asserting the blindness is real (−60.169 / −40.281 < +83.145,
  measured) plus an explicit `Orientation ≠ 1` skip — so the oracle's silence on
  warp can't be mistaken for a passing verdict. Warp geometry stays verified
  analytically (`tests/warp.rs` AC4/AC10). No `src/` logic change; repo-wide
  `#[ignore]` drops 3 → 1.
- **`just validate` now PARSES every artifact's front matter** instead of only
  grepping for required keys. The old gate reported *"valid required
  front-matter"* without ever running a YAML parser, so an artifact no parser
  could read was reported valid — one shipped, was archived, and survived three
  later specs. Now it parses every `*.md` under `projects/` + `decisions/`
  (**121** artifacts, a superset of the old specs+patches+spikes scope) with
  `ruby`'s `YAML.parse`, fails loudly naming the file and the parser's own
  message, and — closing the mute-gate class — **refuses to report green if the
  parser itself is missing** rather than silently skipping the check. Proven
  red (`oracle-must-be-shown-red`): the old script passes a parse-broken fixture
  the new one rejects, with the parser's message shown. Fixed the one live
  offender (`HANDOFF-039`) that broadening the scope to `handoffs/` revealed
  (SPEC-016; ships the `validate` half of the
  `handback-sync-truncates-multi-line-scalars` signal).
- **`just cost-audit` no longer scans patch/spec bodies as front matter** and no
  longer requires build+verify totals on patches whose verify handoff has not
  handed back — DEC-013 says `handback-sync` is the ledger, not the audit
  (PATCH-003, closing PATCH-002's two ship-blockers).
- **Both `just lint` and `just lint-ci` now print the clippy version they
  invoked**, with a note that `lint` is unpinned (PATH-resolved Homebrew) and
  `lint-ci` is what CI sees. A gate that does not state what produced its
  result is the defect that cost this repo 17 consecutive red CI runs (PATCH-004).
- **`just cost-audit` now enforces the stage-level `orchestration_cost:` block**
  at ship — a stage template's own `orchestration_cost` slot was rejected
  because nothing summed it, so ~31% of PROJ-001's real spend was
  documented-but-invisible in every rollup (PATCH-002, DEC-022 amending
  DEC-013 §5).

- **The licence gate now actually covers `fuzz/`.** `DEC-011` recorded that
  `cargo deny` could not reach the fuzz package and hand-wrote its licence table
  instead. Both halves were wrong: `cargo deny --manifest-path fuzz/Cargo.toml
  check licenses` runs fine, and it **failed** — `libfuzzer-sys` declares
  `(MIT OR Apache-2.0) AND NCSA` (conjunctive, so NCSA is not optional) where the
  table said `MIT OR Apache-2.0`, and `irradiance-fuzz` itself carried no
  `license` field, which is `unlicensed` and an error. NCSA is permissive
  (OSI-approved, FSF Free/Libre) so nothing copyleft was ever linked — but the
  record was wrong on a `blocking` constraint, in the document standing in for
  the gate. Now: a named per-crate exception in `deny.toml` (not a widened
  `allow`), a `license` field on `fuzz/Cargo.toml`, a corrected and re-measured
  table in DEC-011 covering all ten crates, and `just deny-fuzz` + a CI job so it
  is a gate rather than a paragraph.
- `just msrv` — the MSRV gate was the only one of the ten with no recipe, so it
  was the only one handing out a raw `cargo +1.90.0 …` that fails with
  `no such command` under the default PATH (the third instance of the
  `+toolchain` trap; `guidance/toolchain-brief.md`).
- Corpus facts in `SPEC-003` and this file: the byte-order count (**6 `II` / 1
  `MM`**, not 5 + a PEF — container and byte order are different axes), the
  compression count (**2 JPEG**, code 7; `K3III.PEF` is code **65535**,
  vendor-private, not JPEG), and "the full-resolution SubIFD" (the PEF has none —
  its plane is in `IFD0`).
- `docs/conformance-matrix.md` gained the three bodies that were held, read
  end-to-end and unlisted, against that file's own opening rule.
- The malformed-tag rule is now stated rather than implied (**DEC-012**):
  **strict on structure, tolerant on shape.** A malformedness that changes *what
  exists* — the header, an entry table, the chain's `next`, or `SubIFDs` — is
  fatal to the container; one that changes only what a known-optional fixed-length
  tag *says* costs that tag and is reported in `Sensor::malformed_tags`. No
  behaviour changed; `SPEC-004` widens the type model on top of this boundary and
  should not have had to guess it.
- **`tests/ifd_reader.rs`'s hand-transcribed tag-value table is gone** (SPEC-005).
  `EXPECTED` now carries only this reader's own structure claims — byte order,
  IFD count, sensor-IFD index, opcode-list presence, malformed tags — none of
  which any external tool reports. Every tag *value* (dimensions, levels,
  geometry, orientation) is cross-checked live by `tests/metadata_oracle.rs`
  instead of trusted from a table one past session typed by hand; the layer-0
  packing check now compares against the file's own live `StripByteCounts`
  rather than a second hand-typed copy of it.

## [0.1.0] - 2026-10-29 [YANKED]

Initial crates.io publish (DEC-028), **yanked** ~10 minutes later and superseded
by 0.1.1 — identical source, trimmed published package. It remains on crates.io
only as a yanked version; use 0.1.1.
