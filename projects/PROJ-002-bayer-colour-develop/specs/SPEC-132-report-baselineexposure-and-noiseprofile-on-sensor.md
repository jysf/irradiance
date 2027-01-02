---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-132
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-002
  stage: STAGE-049
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5        # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-opus-5          # HANDOFF-280 (build)
  created_at: 2026-12-31

references:
  decisions: [DEC-110, DEC-012, DEC-015, DEC-033, DEC-049, DEC-078, DEC-089]
  constraints: [no-panics-on-untrusted-input, provenance-recorded-per-algorithm, oracle-must-be-shown-red, test-before-implementation, library-not-application, one-spec-per-pr]
  related_specs: [SPEC-026, SPEC-081, SPEC-089, SPEC-101, SPEC-104]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-XXX's <capability>". Optional; null is acceptable.
value_link: "STAGE-049: the three reported fields and the stops helper themselves, with no output changed"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 16000000         # [S]; this repo's S median is 16.5M (n=11)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      recorded_at: 2026-12-31
      notes: "Main-loop design in the R4 orchestrating session (framing, exiftool and dng_validate probes over the corpus, DEC-110, HANDOFF-280); not separately metered. Its spend is counted once, in STAGE-049's orchestration_cost, at the stage close."
    - cycle: build
      handoff: HANDOFF-280
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 17805245
      estimated_usd: 13.30
      duration_minutes: 40
      recorded_at: 2027-01-01
      notes: "A FLOOR measured over transcript 40e315f0-7051-4a57-a203-5c8eb346730b.jsonl (the session id in this session's tasks path) after the PR was opened, before the handback commit: 83 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 168, cache-creation 250,455 (all 1-hour), cache-read 17,472,485, output 82,137, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit and push come after. Spec deviations: AC9's quoted -1.0 is an arithmetic slip (the test asserts the expression, -0.5); AC3, AC6 and AC10 are red on the stub, not green, and AC12's tool-free control is green on it."
    - cycle: verify
      handoff: HANDOFF-282
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 16240061
      estimated_usd: 10.99
      duration_minutes: 35
      recorded_at: 2027-01-02
      notes: "A FLOOR measured over transcript 05929770-8eee-4464-9d9e-53136c3dbf0c.jsonl (the session id in this session's tasks path) before the handback commit: 84 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 168, cache-creation 192,361 (all 1-hour), cache-read 16,004,981, output 42,551, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commits, sync, push and PR come after. Verdict APPROVED at 1cce5f17 (main; SPEC-132's files identical to the build 75ab1848), four follow-ups (FU-1 to FU-4), no ship-blocker."
  totals:
    tokens_total: 34045306
    estimated_usd: 24.29
    session_count: 3
---

# SPEC-132: Report `BaselineExposure` and `NoiseProfile` on `Sensor`

## Context

IR-REVIEW-01 (`docs/reviews/2026-12-30-ir-review-01/report.md`, §16.2, R4): `Sensor` does not report
`BaselineExposure` or `NoiseProfile`, so a caller can reach them only through raw tag access. The writer
already writes `BaselineExposure` (`src/dng/write.rs:603`, SPEC-081). Onyx and the Leica colour app want to
start a develop from the file's exposure; noise-aware work wants the file's noise model. The review's terms:
report the values, do not apply them; agree exactly with exiftool on all held files; refuse malformed
values; change no pixel.

- Stage: `STAGE-049` (its only spec). Project: `PROJ-002`.
- Governing decision: `DEC-110` (API shape, where the values live, malformed and absent rules, the stops
  helper, and why there is no multiplier). Read it first; this spec does not repeat its reasoning.

## Goal

`Container::sensor()` fills three new `Sensor` fields (`baseline_exposure`, `baseline_exposure_offset`,
`noise_profile`) exactly as the file writes them, and `Sensor::baseline_exposure_ev()` returns their total
in stops. Nothing else in irradiance reads them, so every existing output stays byte-identical.

## Inputs

- **Files to read:** `decisions/DEC-110-…md`; `src/ifd.rs` (the `Rational` type at `:663`, `NoiseFunction` at `:679` (already on `main`,
  added by SPEC-104), `Sensor` at `:780`, `Sensor::test_fixture` at `:1010`, the type constants at `:251`–`:268`, the type-size table at
  `:279`, `MAX_TAG_VALUES` at `:75`, `payload` at `:1438`, `rationals` at `:1583`, `cost_the_field` at
  `:2184`, `ifd0_colour_rationals` at `:2225`, the `Orientation` two-IFD read at `:2500`–`:2520`,
  `color_planes` at `:2648`, the `Sensor` literal at `:2749`); `src/bin/irr.rs:200`–`:238`;
  `fuzz/fuzz_targets/ifd.rs:96`; `tests/support/tiff.rs` (the `Order`, `Entry`, `at_offset` and `tiff`
  builders); `tests/colour_metadata_oracle.rs` (the pattern the new oracle copies: tier A replays a
  committed exiftool sample, tier B shells out and skips loudly); `src/tone.rs:158`–`:170` and `:365`.
- **External:** Adobe DNG Specification 1.7.1.0 — `BaselineExposure` (50730), `BaselineExposureOffset`
  (51109), `NoiseProfile` (51041). `exiftool` 13.55 and `dng_validate` 1.7.1 as black-box binaries only.
- **Corpus:** `$IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`; the 13 DNGs in
  `tests/corpus/manifest.toml` (the PEF is not a DNG).

## Outputs

- **Files modified:**
  - `src/ifd.rs` — three `pub const TAG_*`; `NoiseProfile` (+ `for_plane`), built on the existing `NoiseFunction`; three
    `Sensor` fields with rustdoc; `Sensor::baseline_exposure_ev`; crate-private `Container::doubles`;
    the reads in `sensor()`; the three fields in `test_fixture` as `None`; unit tests for `doubles`.
  - `src/bin/irr.rs` — three `println!` lines after `analog_balance`, same style.
  - `fuzz/fuzz_targets/ifd.rs` — after `sensor()` succeeds, call `baseline_exposure_ev()` and, if a
    profile is present, `for_plane` on indices 0 to 3 (signal `fuzz-ac-does-not-reach-the-new-entries`).
  - `tests/support/tiff.rs` and the `fuzz-seeds` example — builders for the new tags; new seeds.
  - `docs/provenance-ledger.md` (row below), `CHANGELOG.md` (Unreleased, "Added"), the README's metadata
    list if it enumerates `Sensor` fields (check; add nothing if it does not).
- **Files created:**
  - `tests/exposure_noise.rs` — synthetic, tier A, CI.
  - `tests/exposure_noise_oracle.rs` — the exiftool oracle, tier A red-proof plus tier B.
  - `tests/oracle-fixtures/exiftool-exposure-noise.txt` — committed exiftool readings (format below).
  - `fuzz/seeds/ifd/exposure-noise-{ii,mm}.tiff`, `fuzz/seeds/ifd/exposure-noise-malformed.tiff`.
- **New public items** (exact signatures):

  ```rust
  pub const TAG_BASELINE_EXPOSURE: u16 = 50730;
  pub const TAG_BASELINE_EXPOSURE_OFFSET: u16 = 51109;
  pub const TAG_NOISE_PROFILE: u16 = 51041;

  // Already on main (src/ifd.rs:679, SPEC-104 / DEC-111 item 8); reuse it, do not redefine:
  // #[derive(Debug, Clone, Copy, PartialEq)]
  // pub struct NoiseFunction { pub scale: f64, pub offset: f64 }

  #[derive(Debug, Clone, PartialEq)]
  #[non_exhaustive]
  pub struct NoiseProfile { pub functions: Vec<NoiseFunction> }
  impl NoiseProfile { pub fn for_plane(&self, plane: usize) -> Option<NoiseFunction> }

  // on Sensor:
  pub baseline_exposure: Option<Rational>,
  pub baseline_exposure_offset: Option<Rational>,
  pub noise_profile: Option<NoiseProfile>,
  impl Sensor { pub fn baseline_exposure_ev(&self) -> f64 }
  ```

  `NoiseProfile` gets a `#[cfg(feature = "test-fixtures")] #[doc(hidden)] pub fn test_fixture(functions:
  Vec<NoiseFunction>) -> NoiseProfile`, the same shape as `Cfa::test_fixture`, because `tests/` cannot
  build a `#[non_exhaustive]` literal.
- **New options / flags:** none. No default changes.

## Acceptance Criteria

Every criterion maps to a named test in `## Failing Tests`. No numeric tolerance appears anywhere: every
comparison is exact (bits, integers, or the same 15-digit decimal string).

- [ ] **AC1 — exposure read, verbatim.** A well-formed `BaselineExposure` and `BaselineExposureOffset` in
  `IFD0` (`SRATIONAL`, or `RATIONAL`, count 1, non-zero denominator) appear in the fields as the written
  `num`/`den`, not reduced, in both byte orders. Negative denominators and `i32::MIN` numerators are kept.
- [ ] **AC2 — exposure location.** Each exposure tag is read from `IFD0` only. The same tag in the sensor
  sub-IFD alone gives `None` and is not recorded as malformed.
- [ ] **AC3 — exposure malformed.** Each of: count 0, count 2, a zero denominator, type `SHORT`, type
  `DOUBLE`, a payload past end of file → field `None`, its tag in `malformed_tags` exactly once, `sensor()`
  still `Ok`, and the other exposure field unaffected.
- [ ] **AC4 — noise profile read.** A well-formed `NoiseProfile` (`DOUBLE`, count 2 or `2 × ColorPlanes`,
  finite, `scale > 0`, `offset ≥ 0`) appears as `NoiseFunction`s in file order, each `f64` bit-identical to
  the written bits, in both byte orders. `-0.0` offsets and subnormal scales are accepted and kept bit for
  bit.
- [ ] **AC5 — noise profile location and precedence.** Sensor IFD first; if it has no well-formed value,
  `IFD0`. With different well-formed values in both, the sensor IFD's wins. With a malformed sensor-IFD value
  and a well-formed `IFD0` value, the field is `IFD0`'s and `TAG_NOISE_PROFILE` is not in `malformed_tags`
  (`DEC-015`). With both malformed, or the only one malformed, it is `None` and recorded once.
- [ ] **AC6 — noise profile malformed.** Each of: type `RATIONAL`, count 0, count 4 on a 3-plane CFA, count
  6 on a 1-sample `LinearRaw` plane, count 3, a NaN, `+inf`, `-inf`, `scale == 0.0`, `scale < 0`, `offset <
  0`, a count above `MAX_TAG_VALUES`, a payload past end of file → `None`, recorded once, `sensor()` `Ok`.
- [ ] **AC7 — planes.** `ColorPlanes` is the value `sensor()` already computes (`src/ifd.rs:2648`): a CFA
  plane with `CFAPlaneColor` of 4 entries accepts count 8 and rejects count 6; without `CFAPlaneColor`, 6;
  `LinearRaw` with `SamplesPerPixel = 1`, 2 only.
- [ ] **AC8 — `for_plane`.** One function: returns it for planes 0, 1, 2 and 1,000,000. Three functions:
  returns each for 0, 1, 2 and `None` for 3.
- [ ] **AC9 — `baseline_exposure_ev`.** Returns `num as f64 / den as f64` of each present term, summed,
  absent or malformed terms counting 0.0, bit-identical to that expression computed in the test: `0.0` with
  neither; `-0.5062408447265625` for `-33177/65536`; `1.0/3.0`'s bits for `1/3`; `0.0` for `-1/2` with offset
  `1/2`; `-1.0` for `-1/2` with a malformed offset. The rustdoc carries the `2f64.powf(ev)` →
  `ToneMapOptions::exposure` example and states the `2^-24..=2^24` range, compiled as a doctest.
- [ ] **AC10 — no output changes.** A synthetic mono DNG and a synthetic CFA DNG, each developed with and
  without all three tags present (well-formed, then malformed), give byte-identical output through
  `develop_into`, the colour develop and `srgb_linear_plane_f32_into`. Every existing pin and hash in
  `tests/determinism.rs` passes unchanged; `DEVELOP_VERSION` and `TONE_MAP_VERSION` are unchanged.
- [ ] **AC11 — exiftool oracle, tier B.** For each of the 13 manifest DNGs: `baseline_exposure` equals the
  `(num/den)` exiftool prints for `IFD0` `BaselineExposure` in `-v2` output, integers compared as written
  (the Nikon: both absent); `noise_profile` has the count exiftool's `-n` value has, and each value, formatted
  `{:.14e}`, equals exiftool's token parsed to `f64` and formatted the same way. Expected, probed 2026-12-31:
  see `## Implementation Context`. Skips loudly, naming the tool or file, when either is absent.
- [ ] **AC12 — oracle red-proof, tier A.** The committed sample is parsed by the same function tier B uses,
  and the honest `Sensor` values match it (control). Each mutation — a denominator off by one, a reduced
  rational (`25/100` → `1/4`), one noise value's 15th digit changed, scale and offset swapped, a present value
  made absent and the reverse — produces a mismatch naming the file and field.
- [ ] **AC13 — fuzz.** The `ifd` target calls the new entries; three new seeds (valid little-endian, valid
  big-endian, one with every malformed shape in AC3 and AC6 that fits one file) are committed and
  regenerated by the `fuzz-seeds` example; `cargo fuzz run ifd` for 60 s from the seeds finds nothing.
- [ ] **AC14 — reader shipped.** `irr ifd` prints the three fields. The provenance row is in the ledger.
  `CHANGELOG.md` notes the addition. `just doc-check`, `just lint-ci`, `just lint-no-allow`, `just wasm-check`
  and `just test` pass.
- [ ] **AC15 — the writer's value reads back.** Under the `write` feature, a mono DNG written by
  `irradiance::dng::write` with `baseline_exposure = Some(Rational { num: -33177, den: 65536 })` reads back
  through `Container::sensor()` with that exact `baseline_exposure`, and with `None` when the option is
  `None`. Likewise a CFA DNG written with `noise_profile` of one function and of three (the Canon and Pixel 7
  Pro values) reads back with bit-identical `noise_profile.functions`, and an empty slice reads back `None`.
  The writer's own refusals (`src/dng/write.rs`, `check_noise_profile`) and the reader's malformed rule accept
  the same set, so every value the writer accepts reads back. This closes the review's "the writer writes it but the reader does not report it".

## Failing Tests

Written against the stub first (the fields and `NoiseProfile` present, the reads returning `None`): AC1, AC4, AC5, AC7–AC9,
AC11, AC12's control and AC15 are red on the stub; AC2, AC3, AC6 and AC10 are green on the stub by design (a stub
that reads nothing satisfies "None" and "unchanged"), and each has a mutant below that makes it bite.

- **`tests/exposure_noise.rs`** (synthetic, `test-fixtures`, both `Order`s where marked ×2)
  - `exposure_reads_verbatim_from_ifd0` ×2 — AC1: `25/100`, `0/1000`, `-33177/65536`, `-78/-100`,
    `i32::MIN/1`; asserts exact `Rational`s.
  - `exposure_offset_reads_verbatim_from_ifd0` ×2 — AC1 for tag 51109, `1/2` and `-3/10`.
  - `exposure_rational_type_is_accepted` — AC1: `RATIONAL` `25/100`.
  - `exposure_in_sensor_ifd_only_is_absent` — AC2: tag only in the CFA sub-IFD → `None`, not recorded.
  - `exposure_malformed_shapes_cost_the_field` — AC3: one fixture per shape, each tag.
  - `malformed_exposure_does_not_touch_the_offset` — AC3: malformed 50730 with good 51109, and the reverse.
  - `noise_profile_reads_bits_exactly` ×2 — AC4: 1 pair and 3 pairs with the Canon and Pixel 7 Pro bit
    patterns (below), one subnormal scale, one `-0.0` offset; asserts `to_bits()` equality.
  - `noise_profile_falls_back_to_ifd0` — AC5: `IFD0` only (the Pixel 3a shape).
  - `noise_profile_sensor_ifd_wins` — AC5: different well-formed values in both; sensor IFD's returned.
  - `noise_profile_recovered_from_ifd0_is_not_recorded` — AC5: malformed sensor IFD, good `IFD0`.
  - `noise_profile_both_malformed_recorded_once` — AC5.
  - `noise_profile_malformed_shapes_cost_the_field` — AC6: one fixture per shape.
  - `noise_profile_count_follows_color_planes` — AC7: the four plane cases.
  - `for_plane_broadcasts_one_and_indexes_many` — AC8.
  - `baseline_exposure_ev_is_exact` — AC9: the five cases, `to_bits()` equality.
  - `new_tags_change_no_develop_output` — AC10: mono and CFA, well-formed and malformed, three entries.
  - `written_baseline_exposure_reads_back` (`#[cfg(feature = "write")]`) — AC15.
  - `written_noise_profile_reads_back` (`#[cfg(feature = "write")]`) — AC15, one and three functions, and empty.
- **`tests/exposure_noise_oracle.rs`**
  - `exposure_noise_fixture_control_matches` — AC12 control: parse the committed sample and compare it with
    `Sensor` values rebuilt from the same fixture's numbers (tier A, no tool).
  - `exposure_noise_comparator_goes_red` — AC12: the six mutations, each a named mismatch.
  - `exposure_and_noise_match_exiftool_on_every_manifest_dng` — AC11 (tier B).
  - `pixel_3a_noise_profile_comes_from_ifd0` — AC11 + AC5 on the real file: exiftool shows `IFD0` only, and
    the field is present and equal.
- **`src/ifd.rs` unit tests**
  - `doubles_reads_both_byte_orders`, `doubles_rejects_other_types_before_the_payload`,
    `doubles_caps_the_count`, `doubles_rejects_a_short_payload` — rule 9 of `DEC-110`.
- **Doctest** on `Sensor::baseline_exposure_ev` — AC9 (compiles; `no_run` is not needed: build a `Sensor`
  only if `test-fixtures` is on, otherwise write the example as a function taking `&Sensor`).

**Rule-clause map (DEC-110).**

| Clause | Test | Path it must reach |
|---|---|---|
| §1 fields + constants | every test names the constants; `exposure_reads_verbatim_from_ifd0` | `sensor()` literal |
| §2 verbatim rational | `exposure_reads_verbatim_from_ifd0` (`0/1000`, `-78/-100`) | `ifd0_colour_rationals` result unreduced |
| §2 `for_plane` | `for_plane_broadcasts_one_and_indexes_many` | both branches |
| §3 exposure IFD0 only | `exposure_in_sensor_ifd_only_is_absent` | sensor-IFD tag ignored |
| §3 noise sensor-first, IFD0 fallback | `noise_profile_sensor_ifd_wins`, `noise_profile_falls_back_to_ifd0` | both reads, precedence order |
| §3 one read when the plane is IFD0 | `noise_profile_reads_bits_exactly` on a fixture whose plane is IFD0 with a malformed tag: recorded once | the `ifd_index == 0` guard |
| §4 absent = `None`, unrecorded | `exposure_in_sensor_ifd_only_is_absent`, every corpus file without the tag | no `malformed_tags` push |
| §5 each malformed class | `*_malformed_shapes_cost_the_field` (one fixture per class) | `cost_the_field` |
| §5 DEC-015 recovery | `noise_profile_recovered_from_ifd0_is_not_recorded` | the "value lost" condition |
| §6 no exposure range | `i32::MIN/1`, `-78/-100` in `exposure_reads_verbatim_from_ifd0` | no bound check |
| §7 ev formula | `baseline_exposure_ev_is_exact` (`1/3`, offset sum, malformed offset) | the helper |
| §8 report only | `new_tags_change_no_develop_output`; `tests/determinism.rs` unchanged | every develop entry |
| §9 `doubles` order, type-first, cap | the four unit tests | `Container::doubles` |

**Pre-registered mutants and the fixture that separates each.** The build applies each by hand, confirms the
named test goes red, reverts, and lists the result in the handback.

| # | Mutant | Red on |
|---|---|---|
| M1 | read exposure from the sensor IFD | `exposure_reads_verbatim_from_ifd0` (tag only in `IFD0`) |
| M2 | reduce the rational | `0/1000` and `-78/-100` cases |
| M3 | drop the zero-denominator check | AC3's `1/0` fixture |
| M4 | noise profile: `IFD0` first | `noise_profile_sensor_ifd_wins` (the corpus cannot: its two copies are equal) |
| M5 | no `IFD0` fallback | `noise_profile_falls_back_to_ifd0`; `pixel_3a_noise_profile_comes_from_ifd0` |
| M6 | swap scale and offset | `noise_profile_reads_bits_exactly` (values differ ~100×) |
| M7 | always little-endian doubles | the big-endian half of `noise_profile_reads_bits_exactly` |
| M8 | accept any even count | count 4 on a 3-plane CFA |
| M9 | `scale >= 0` | `scale == 0.0` fixture |
| M10 | `offset > 0` | `-0.0` and `0.0` offset fixtures (must be accepted) |
| M11 | no finiteness check | NaN, `±inf` fixtures |
| M12 | record on recovery | `noise_profile_recovered_from_ifd0_is_not_recorded` |
| M13 | ev ignores the offset | `-1/2` + `1/2` case |
| M14 | ev in `f32` | the `1/3` case (f32 and f64 results differ in bits) |
| M15 | `for_plane` never broadcasts | planes 1, 2 on the one-function profile |
| M16 | the tone path reads `baseline_exposure` | `new_tags_change_no_develop_output` — apply by multiplying the f32 plane by `2^ev` in `srgb_linear_plane_f32_into` for the test only; `-0.5062408447265625` EV changes output |

**Moved assertions.** None. No existing behaviour changes. A grep for `malformed_tags` equality asserts in
`tests/malformed_tags.rs` and `tests/misshapen_tags.rs` should find no fixture carrying tags 50730, 51041 or
51109 (probed: outside the writer, none in `src/` or `tests/`). The writer's tests (`tests/dng_write.rs:883`,
`:1011`, `:1069`, `:1847`) set `WriteOptions::baseline_exposure` and keep passing unchanged: they now also
produce files whose `Sensor` reports it, and nothing there asserts its absence. If the build finds an assertion
that does, list it in the handback.

**Claims about existing code.** Every `file:line` above was read on `main` at `0141b4f9`. In `src/`, the
three tags appear only in the writer (`src/dng/write.rs:799` and `:811`, its private constants, plus its
`noise_profile` option, SPEC-104), which this spec does not touch. No develop path refuses or reads any of
them. `NoiseFunction` (`src/ifd.rs:679`) was added by SPEC-104 in exactly DEC-110 item 2's shape.

## Implementation Context

Probed 2026-12-31 on the held corpus with exiftool 13.55 and dng_validate 1.7.1.

**`BaselineExposure`** (all `SRATIONAL`, count 1, in `IFD0`; `exiftool -v2`):

| File | `(num/den)` |
|---|---|
| LEICA-Q2-MONO/L1021223.DNG, L1026016.DNG, L1026192.DNG | `0/100` |
| LEICA-M-MONOCHROM/L1000622.DNG | `0/1000` |
| LEICA-M-MONOCHROM-TYP246/M2462362.DNG | `0/1` |
| PENTAX-K3III-MONO/K3III.DNG | `-33177/65536` (exiftool's decimal `-0.5062408447` is rounded, so a decimal cross-multiply would fail: compare the rational) |
| CANON-EOS-5D-MARK-III/5G4A9394.DNG | `25/100` |
| NIKON-D300S/_DSC4615.DNG | absent |
| GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng | `90/100` |
| GOOGLE-PIXEL-3A/IMG_20190918_164153.dng | `34/100` |
| GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng | `58/100` |
| LEICA-M10/f5381888.dng | `-78/100` |
| LEICA-Q2/L1000750.DNG | `0/100` |

No held file carries `BaselineExposureOffset`; it is synthetic only.

**`NoiseProfile`** (`DOUBLE`; `exiftool -n`, 15 significant digits):

| File | Where | Count | Values |
|---|---|---|---|
| Canon 5D III | sensor SubIFD and `IFD0`, equal | 2 | `2.81300068665599e-05 2.74918515664704e-07` |
| Pixel 3a | `IFD0` only | 6 | `4.77774046885315e-05 1.07678658878285e-07 4.54248693131376e-05 2.29002992568894e-07 4.77774046885315e-05 1.07678658878285e-07` |
| Pixel 4a | SubIFD and `IFD0`, equal | 6 | `6.57497075735591e-05 1.48181896975075e-07 3.10137511405628e-05 1.56352157887341e-07 6.57497075735591e-05 1.48181896975075e-07` |
| Pixel 7 Pro | SubIFD and `IFD0`, equal | 6 | `0.000172284315340221 4.84670295008982e-07 9.16690405574627e-05 2.48301915917182e-07 0.000155754649313167 4.26198596414906e-07` |

All other manifest DNGs: absent. The Canon is a 3-plane CFA with one pair (count 2 is valid). The Canon's
first value's little-endian bytes are `1f 2b 3a 5a 17 7f fd 3e` (exiftool `-v3`); use them as a bit pattern in
`noise_profile_reads_bits_exactly`. `dng_validate -v` prints the same profile under both IFDs, and for the
Pixel 3a under `IFD0` only, with no warning.

**exiftool output to parse.** For the rational, the `IFD0` line in `exiftool -v2 <file>` is
`  | NN) BaselineExposure = <decimal> (<num>/<den>)` (one `|`: nested IFDs have two or more). For the profile,
`exiftool -n -s3 -IFD0:NoiseProfile -SubIFD:NoiseProfile <file>`; compare against the group the reader used.

**Committed fixture format** (`tests/oracle-fixtures/exiftool-exposure-noise.txt`): one line per manifest
DNG, tab-separated: manifest path, the `num/den` or `-`, the `IFD0` profile tokens space-separated or `-`, the
sensor-IFD profile tokens or `-`. Generated once from the live tools by the build; the red-proof mutates a
copy in memory.

**Arithmetic.** `baseline_exposure_ev` is `f64::from(num) / f64::from(den)` per term and one `+`. Do not use
`mul_add`, and do not reorder.

**Fuzz.** Seeds are written by `cargo run --example fuzz-seeds` (`fuzz/fuzz_targets/ifd.rs:20`); 32 seeds
exist in `fuzz/seeds/ifd/`.

**Provenance row** (draft, `docs/provenance-ledger.md`):
`src/ifd.rs` — reading `BaselineExposure`, `BaselineExposureOffset` and `NoiseProfile`, and the `DOUBLE`
field type | Adobe DNG Specification 1.7.1.0 (tags 50730, 51109, 51041; the noise model and its bounds);
TIFF 6.0 §2 (`DOUBLE`, type 12, in file byte order); `DEC-110` | public specifications (Adobe, royalty-free
patent licence) | 1 — specification | SPEC-132. No reader implementation was read. `exiftool` 13.55 and
`dng_validate` 1.7.1 were run as black-box binaries to find where the held files put the tags and to check
the values.

## Non-Goals

- Applying `BaselineExposure` or `NoiseProfile` anywhere in irradiance; computing `2^ev`.
- Filling in DNG defaults, or deriving a profile from `BaselineNoise`.
- `BaselineNoise`, `BaselineSharpness`, `LinearResponseLimit`; extra camera-profile IFDs.
- The writer (`src/dng/`), including its `NoiseProfile` (SPEC-104).
- The three Leica "PB" files outside the manifest (`LEICA-M11-PB`, `LEICA-Q3-PB`, `LEICA-SL3-PB`). They carry
  `BaselineExposure` `0`; adding them to the manifest is a separate change.

## Notes for the Implementer

- `NoiseFunction` already exists; keep its rustdoc and add a line pointing to `Sensor::noise_profile`.
- `ifd0_colour_rationals(TAG, Some(1), &mut malformed)` already implements the exposure rule; use it, then
  take the single element.
- Copy the `Orientation` two-read shape for the profile, but with the sensor IFD first.
- Tags 50730/51109/51041 are not in any develop refusal list and must not be added (`DEC-078` applies to
  tags a develop consumes).
- `Sensor` is not `PartialEq`; compare fields.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?**
   — <one word>

5. **What can a user do now that they couldn't before?**
   — <answer | none>
