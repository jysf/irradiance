---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-126
  type: bug                        # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
  verify_rounds: [approved, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.

project:
  id: PROJ-006
  stage: STAGE-045
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-opus-5          # HANDOFF-261 (build)
  created_at: 2026-12-09

references:
  decisions: [DEC-104, DEC-086, DEC-088, DEC-087, DEC-069, DEC-049, DEC-060]   # this repo's /decisions/ namespace
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, library-not-application, provenance-recorded-per-algorithm]
  related_specs: [SPEC-098, SPEC-099, SPEC-100, SPEC-054, SPEC-065, SPEC-125]

# Blocking dependencies: specs that must SHIP before this one can start.
depends_on: []

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
claimed_by: null

value_link: "Restores 0.2.7's answer for a colour file with an optional opcode the library cannot read, so a release onyx pins (0.3.1) develops every file 0.2.7 developed, which 0.3.0 does not."

cost:
  # Optional PREDICTION of the total tokens this spec will take, set at design.
  # M; design about 8M, build about 12M (one lookup pair, five call sites, one new
  # test file of about forty cases, the fuzz hook, the moved assertions), verify
  # about 8M, ship about 3M.
  tokens_estimate: 30000000
  sessions:
    - cycle: design
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 19121056
      estimated_usd: 8.85
      recorded_at: 2026-12-10
      notes: "FLOOR, re-summed at ship. A side session started by the PROJ-006 orchestrator, transcript 2aa79300-7ed4-4640-9160-ba7e19a202b2.jsonl, whole file (73 message.ids deduped, largest output each, all claude-sonnet-5-5, no subagents): input 150 + cache-creation 309,957 (all 1-hour) + cache-read 18,719,254 + output 91,695. The rate is an ASSUMPTION (3 USD in, 15 USD out per Mtok, cache reads 0.1x, 1-hour writes 2x) because this repo records no list price for claude-sonnet-5-5. It ran the 0.2.7-versus-0.3.0 probe twice (79 cases in all) and read the SDK source; the design PR is 516."
    - cycle: build
      handoff: HANDOFF-261
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 24995073
      estimated_usd: 10.92
      duration_minutes: 40
      recorded_at: 2026-12-10
      notes: "FLOOR, re-summed at ship over the whole build transcript f587722a-006e-4148-8a32-58285f4b1370.jsonl, which now includes the fix-up for verify follow-ups FU-1 to FU-3 (commit 8f0d789): 116 message.ids deduped, largest output each, all claude-sonnet-5-5, no subagents: input 234 + cache-creation 353,028 (all 1-hour) + cache-read 24,546,309 + output 95,502, priced as the design session. The handback's 18,328,600 and 7.41 USD were taken before the last commits; duration_minutes is the handback's figure, not re-measured. The build is PR 517 (squash-merged as f8571a6)."
    - cycle: verify
      handoff: HANDOFF-262
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 18484233
      estimated_usd: 7.75
      duration_minutes: 32
      recorded_at: 2026-12-10
      notes: "FLOOR, re-summed at ship over the whole verify transcript 88476958-3608-43e7-861f-9613e49de28d.jsonl, which now includes the re-verify of the fix-up at 8f0d789 (approved, no ship-blocker; first verdict approved at d0c2707 with five follow-ups): 82 message.ids deduped, largest output each, all claude-sonnet-5-5, no subagents: input 164 + cache-creation 238,866 (all 1-hour) + cache-read 18,188,199 + output 57,004, priced as the design session. duration_minutes is the handback's figure for the first verify, not re-measured. The verify is PR 518 (squash-merged as e51409c)."
  totals:
    tokens_total: 62600362
    estimated_usd: 27.52
    session_count: 3
shipped_at: 2026-12-10
---

# SPEC-126: The colour develop skips a malformed optional opcode

## Context

`STAGE-045`, `PROJ-006`. A regression against the last published release before 0.3.0.

0.2.7's colour develop read `OpcodeList1` and `OpcodeList3` for framing and flags only: any
**optional** opcode was skipped unread, any **mandatory** recognised opcode was refused. In
0.3.0 the colour family applies the first `FixBadPixelsConstant` (`SPEC-098`, `DEC-086`) and
the first `WarpRectilinear` (`SPEC-099`, `SPEC-100`, `DEC-087`, `DEC-088`), and it reads them
through the strict first-instance walks, which parse the parameter block of **every**
recognised opcode in the list. So an optional `FixBadPixelsConstant` with a 7-byte block, an
optional `GainMap` or `WarpRectilinear` with a 4-byte block, anywhere in `OpcodeList1` (and,
beside a mandatory warp, in `OpcodeList3`), returns `Error::MalformedOpcodeParams`, where
0.2.7 developed the file with output identical to the file with no list. The `DEVELOP_VERSION`
`"9"` comment (`src/lib.rs:217` to `224`), `DEC-086` item 7 and two tests record the refusal;
the maintainer accepted it for 0.3.0 and the signal
`colour-develop-could-skip-a-malformed-optional-opcode` (`guidance/signals.yaml`, id search)
tracked the idea of undoing it. The maintainer has now chosen to undo it before the PROJ-006
close, as a 0.3.1.

It is a spec, not a patch (`AGENTS.md` §8): it needs a policy choice, it reverses an accepted
decision, and which instance is "the first" once one is skipped could change decoded pixels.
`DEC-104` makes the choices; this spec turns them into failing tests.

## Goal

Every colour-family entry skips an optional opcode whose parameter block cannot be read, never
reads an optional opcode it does not apply, and still refuses a mandatory malformed one, a
broken list and every file the mono develop refuses; no file that develops today changes by a
bit.

## Inputs

- **Files to read:** `decisions/DEC-104-*.md` (the rule, items 1 to 8), `src/opcode.rs`
  (`first_recognised` 966, `parse_fix_bad_pixels_constant` 1043, `first_warp_planes` 1106,
  `first_warp_is_mandatory` 1128, `sensor_geometry_warp` 1304, `check_list` 1741, the shared
  framing reader `read_raw_opcode` 822), `src/color.rs` (`resolve_colour_bad_pixels` 4507,
  `resolve_chromatic_shift` 2150, `mix_ca_halo` 2220, `colour_warp_applies` 2241,
  `resolve_colour_warp` 2260), `src/develop.rs` (`non_identity_warp` 588, `develop_warp` 609,
  `scratch_len`'s mix arm 2098), `tests/colour_bad_pixels.rs`, `tests/colour_warp.rs`,
  `tests/plane_warp.rs`, `tests/developed_mix.rs`, `tests/opcode.rs`.
- **Probe, outside the checkout:** the Adobe DNG SDK source and `dng_validate`
  (`~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/`), read only; never vendored, never
  in CI. The probe sources and the two result tables are in the shared notes folder named in
  `HANDOFF-261`.
- **Related code paths:** `src/lib.rs` (`__fuzz_warp_planes` 380, the `DEVELOP_VERSION` doc),
  `fuzz/fuzz_targets/opcode.rs` and `warp_opcode.rs`, `examples/fuzz-seeds.rs`,
  `tests/support/opcode.rs`, `tests/support/tiff.rs`
  (`dng_16bit_with_opcode_lists`, the real container read).

## Implementation Context

**Measured at design (2026-12-09), not remembered.** One synthetic 24×20 RGGB DNG built by
`tests/support/tiff.rs::dng_16bit_with_opcode_lists`, mosaic
`1000 + 37x + 53y + [0, 9000, 9000, 20000][slot]` with four photosites set to 4000 at
(6,6), (13,10), (12,14), (7,7) so a `Constant` of 4000 changes the output, forward matrix and
as-shot neutral set as `tests/colour_bad_pixels.rs::sensor_for` sets them. 39 lists in
`OpcodeList1`, `2` and `3`, each run through the colour develop (single and threaded), the
sensor-geometry plane, the mixed plane, the developed mix, and (on a `LinearRaw` build of the
same list) the mono develop, on the v0.2.7 tag (colour develop and mono only: the plane, mix
and developed-mix entries do not exist there) and on `main` at ce79dba. `base` is no list;
`=base` means the output hash equals the no-list hash on that entry.

| list | 0.2.7 colour | 0.3.0 colour | 0.3.0 planes / mix / developed mix | mono (both releases) |
|---|---|---|---|---|
| L1 optional FBPC, 7 bytes | `=base` | `Malformed{4}` | `Malformed{4}` | `Malformed{4}` |
| L1 optional FBPC, 0 bytes | (as above) | `Malformed{4}` | `Malformed{4}` | `Malformed{4}` |
| L1 optional `GainMap`, 4 bytes / zero pitch | `=base` | `Malformed{9}` | `Malformed{9}` | `Malformed{9}` |
| L1 optional warp, 4 bytes / NaN | `=base` | `Malformed{1}` | `Malformed{1}` | `Malformed{1}` |
| L1 optional unknown id | `=base` | `=base` | `=base` | `=base` |
| L1 optional bad FBPC then optional good (4000) | `=base` | `Malformed{4}` | `Malformed{4}` | `Malformed{4}` |
| L1 optional good then optional bad | `=base` (0.2.7 applied nothing) | `Malformed{4}` | `Malformed{4}` | `Malformed{4}` |
| L1 mandatory good then optional bad | `UnsupportedRequired{4}` | `Malformed{4}` | `Malformed{4}` | `Malformed{4}` |
| L1 optional good FBPC 4000 | `=base` | applied (differs from base) | applied | applied |
| L1 mandatory FBPC, 7 bytes | `UnsupportedRequired{4}` | `Malformed{4}` | `Malformed{4}` | `Malformed{4}` |
| L1 mandatory `GainMap` / warp | `UnsupportedRequired{9 / 1}` | same | same | same |
| L1 optional bad then mandatory good / bad | `UnsupportedRequired{4}` | same | same | same |
| L1 truncated params, count past entries, size past end, short header | `Truncated` | `Truncated` | `Truncated` | `Truncated` |
| L2 optional `GainMap`, 4 bytes / zero pitch; mandatory 4 bytes | `Malformed{9}` | `Malformed{9}` | `Malformed{9}` | `Malformed{9}` |
| L2 optional FBPC 7 bytes / warp 4 bytes | `=base` | `=base` | `=base` | `=base` |
| L3 optional warp, 4 bytes / NaN | `=base` | `=base` (skipped unread) | `Malformed{1}` | `Malformed{1}` |
| L3 optional warp, N = 2, well sized | `=base` | `=base` | `Malformed{1}` | `=` the mono warp (it reads `K1` only) |
| L3 optional FBPC 7 bytes / `GainMap` 4 bytes | `=base` | `=base` | `Malformed{4 / 9}` | `Malformed{4 / 9}` |
| L3 optional bad warp then optional good warp | `=base` | `=base` | `Malformed{1}` | `Malformed{1}` |
| L3 optional bad warp then mandatory good warp | `UnsupportedRequired{1}` | same | same | same |
| L3 mandatory good warp | `UnsupportedRequired{1}` | applied (colour, developed mix) | planes `=base` (consumer applies it) | applied |
| L3 mandatory good warp then optional FBPC 7 / `GainMap` 4 / warp 4 | `UnsupportedRequired{1}` | `Malformed{4 / 9 / 1}` | same | same |
| L3 mandatory warp, 4 bytes | `UnsupportedRequired{1}` | `Malformed{1}` | `Malformed{1}` | `Malformed{1}` |
| L3 optional good warp with `kt` ≠ 0 | `=base` | `=base` | planes `=base`; developed mix `UnsupportedWarpTangentialTerms` | `UnsupportedWarpTangentialTerms` |
| L1 optional good FBPC then mandatory unknown id | `UnsupportedMandatory{999}` | same | same | same |

The SDK (`dng_opcode_list.cpp` `Parse`, `dng_bad_pixels.cpp` and `dng_gain_map.cpp` stream
constructors, `dng_opcodes.cpp` `AboutToApply` and `dng_opcode_Unknown::Apply`) parses every
opcode's block when the list is read, throws on a wrong size whatever the flags, consults the
optional flag only for an opcode it does not know or one newer than itself, and applies every
opcode in order, not the first of each id. It answers neither design question; `DEC-104`
records the choice as a library one. Its file validity gates are not exercised by the probe's
synthetic DNGs (`dng_validate` reports `Missing DNGVersion`), so no SDK output is used as an
oracle here: every expected value below is the same entry's output on a *different file* made
through the same container read.

## Outputs

- **Files modified:**
  - `src/opcode.rs`: two crate-private lookups that skip (names are the build's; `DEC-104`
    items 1 to 3): `first_fix_bad_pixels_constant_skipping(bytes)` and
    `first_warp_planes_skipping(bytes)`. Each walks the whole list with `read_raw_opcode` (so
    framing errors anywhere stay errors), reads only the first instance of its id at a version
    the library reads, refuses an unknown or newer **mandatory** id as the strict walk does,
    and for the first instance: parses it; on `Err(MalformedOpcodeParams)` with the optional
    bit set, returns `Ok(None)`; on any other error, or when mandatory, returns the error.
    `sensor_geometry_warp` (1304) moves to `first_warp_planes_skipping`. The public parsers,
    `first_recognised`, `first_warp_planes`, `first_warp_is_mandatory`, `check_lists` and
    `check_list` are unchanged.
  - `src/color.rs`: `resolve_colour_bad_pixels` (4507) calls the skipping lookup;
    `resolve_colour_warp` (2260) and `resolve_chromatic_shift` (2150) call
    `first_warp_planes_skipping`; the doc comments that say "a malformed first instance,
    optional or not, is `MalformedOpcodeParams`" (`src/color.rs` 4496 to 4506, 2139 to 2149, 2250 to 2259)
    change to the new rule.
  - `src/develop.rs`: nothing in the mono path changes; `develop_warp`'s mix arm (609) and
    `scratch_len`'s mix arm (2098) already go through `sensor_geometry_warp` and
    `mix_ca_halo`, so they follow. The mono lookups (2104, 2459) and `non_identity_warp`
    (588) stay on the strict parsers.
  - `src/lib.rs`: the `DEVELOP_VERSION` `"9"` doc (`217` to `224`) no longer says a malformed
    optional opcode "is now refused" for the colour family; it says it is skipped, as 0.2.7
    skipped it. The constant stays `"9"`. A new `#[cfg(feature = "fuzzing")]` `#[doc(hidden)]`
    hook `__fuzz_skipping_lookups(list) -> [Result<Option<u32>, Error>; 2]` next to
    `__fuzz_warp_planes` (380), exposing the two lookups' results for the differential.
  - `fuzz/fuzz_targets/opcode.rs`: the differential below; `examples/fuzz-seeds.rs` and
    `tests/support/opcode.rs::fix_bad_pixels_fuzz_seed_corpus`: seeds (AC12).
  - The moved assertions (below); the doc paragraphs on `DevelopPath::Colour`,
    `SensorGeometry` and `MonoMix` (`src/opcode.rs` 1330 to 1389) and `check_required_processing`
    (1517 to 1532): one sentence each that an optional recognised opcode is skipped when its
    block cannot be read.
  - `CHANGELOG.md` `[Unreleased]` `### Fixed` (the wording is `DEC-104` item 7).
  - `decisions/DEC-086` item 7 and `DEC-088` item 5 carry a one-line amendment note (added at
    this design; it takes effect when SPEC-126 ships).
- **Files created:** `tests/colour_optional_opcode.rs` (the whole table, tier A, no corpus).
- **New public API:** none. `opcode::sensor_geometry_warp` changes its result for a list that
  carries an optional first warp whose block cannot be read (`Err` becomes `Ok(None)`); its
  signature and every other result are unchanged. No flag, option or default.
- **Not changed:** `Error` (no new variant), `DEVELOP_VERSION` `"9"`, `MONO_MIX_VERSION` `"1"`.

## Acceptance Criteria

**No numeric tolerance is used anywhere: every comparison is exact equality of output
bits or of the `Debug` form of an error.** (Pre-registered: a measured difference is a
failure, never a bound to widen.)

Fixture for AC1 to AC10: the mosaic above; six reference outputs per entry, from the same
entry on a file with `base` (no lists), `fbpc4000` (`OpcodeList1` = a mandatory
`FixBadPixelsConstant` 4000, flags 0), `warp_mand` (`OpcodeList3` = a mandatory good radial
warp, `N = 1`), `warp_opt` (the same warp, flags 1).

- [ ] **AC1, regression, `OpcodeList1`.** On **every** colour-family entry (the entry list is
  fixed in the Failing Tests) these files develop, with output equal to `base`: an optional
  first `FixBadPixelsConstant` with a 7-byte block, with a 0-byte block; an optional
  `GainMap` with a 4-byte block and with a zero-pitch 76-byte block, and an optional warp with
  a 4-byte block and with a NaN `K1`, each alone in `OpcodeList1`; an optional unknown id; an
  optional `FixBadPixelsConstant` 7 bytes at a DNG version newer than the library reads.
- [ ] **AC2, which instance (`DEC-104` item 2).** `[optional bad FBPC, optional good 4000]`
  develops equal to `base` (the skipped one is still the first; nothing is applied).
  `[optional good 4000, optional bad]` and `[mandatory good 4000, optional bad]` develop equal
  to `fbpc4000` (the later malformed one is never read). `[optional bad, mandatory good]` and
  `[optional bad, mandatory bad]` are `UnsupportedRequiredOpcode { list: 1, id: 4 }`, as at
  0.3.0 and 0.2.7.
- [ ] **AC3, mandatory is never skipped.** A mandatory first `FixBadPixelsConstant` with a
  7-byte block is `MalformedOpcodeParams { id: 4, .. }` on every entry, and that refusal still
  ranks before `NotAColorFilterArray` (the existing assertion, `DEC-086` item 7). A mandatory
  `GainMap` or warp in `OpcodeList1` is `UnsupportedRequiredOpcode { list: 1, id: 9 | 1 }`.
  An optional malformed `FixBadPixelsConstant` on a sensor with no CFA is
  `NotAColorFilterArray` (`DEC-104` item 8).
- [ ] **AC4, broken structure is never skipped.** An optional opcode whose declared `DataSize`
  runs past the list (the 7-byte block cut off), a count larger than the entries, a declared
  size past the end, a 6-byte list: `Truncated` on every entry. A list tag that is present but
  unreadable (`Sensor::malformed_tags`, as `tests/required_processing.rs` builds it):
  `UnreadableOpcodeList { list }`. An unknown **mandatory** id after a good optional first
  `FixBadPixelsConstant`: `UnsupportedMandatoryOpcode { id: 999 }`.
- [ ] **AC5, `OpcodeList2` is unchanged.** An optional or mandatory `GainMap` with a 4-byte
  block or a zero pitch is `MalformedOpcodeParams { id: 9, .. }` on every entry; an optional
  `FixBadPixelsConstant` or warp in `OpcodeList2` develops equal to `base`.
- [ ] **AC6, `OpcodeList3`.** On every colour-family entry, equal to `base`: an optional warp
  with a 4-byte block, with a NaN `K1`, with `N = 2` well sized; `[optional bad warp, optional
  good warp]`; an optional `FixBadPixelsConstant` 7 bytes; an optional `GainMap` 4 bytes.
  Equal to `warp_mand`: `[mandatory good warp, optional FBPC 7 bytes]`, `[.., optional GainMap
  4 bytes]`, `[mandatory good warp, optional bad warp]`. Refused on every entry,
  `MalformedOpcodeParams { id: 1, .. }`: a mandatory warp with a 4-byte block.
  `UnsupportedRequiredOpcode { list: 3, id: 1 }`: `[optional bad warp, mandatory good warp]`.
- [ ] **AC7, a read opcode that cannot be honoured is still refused (`DEC-104` item 1).** The
  optional well-formed warp with `kt` ≠ 0: planes and mixed planes and the colour develop
  equal to `base`, the developed mix `UnsupportedWarpTangentialTerms`, exactly as at 0.3.0.
  The optional well-formed warp (`N = 1` and `N = 3`) is applied on the developed mix and
  equals `warp_opt`'s output; it is not skipped.
- [ ] **AC8, the accessor.** `sensor_geometry_warp` is `Ok(None)` for the optional first warp
  with a 4-byte block, with a NaN `K1`, with `N = 2`, and for `[optional bad, optional good]`;
  `Err(MalformedOpcodeParams { id: 1, .. })` for the same lists mandatory; `Ok(Some(..))`
  identical to 0.3.0 for every well-formed list. The public parsers are unchanged: for every
  list the table calls malformed, `parse_opcode_list`, `parse_warp_rectilinear` and
  `parse_fix_bad_pixels_constant` return the same error as at 0.3.0, and
  `tests/opcode.rs::walkers_equal_parse_opcode_list_then_find_map` passes unmodified.
- [ ] **AC9, mono unchanged.** `develop_into` and `develop_with_into` without a mix, on the
  `LinearRaw` build of every list in the table, return exactly the mono column of the table
  (the error and its id, or the output equal to the mono reference), at the build and at the
  verify.
- [ ] **AC10, one acceptance set.** For every list in the table, all colour-family entries
  agree on accepted or refused, and, when refused, on the `Debug` form of the error; and
  `scratch_len` with a mix agrees with `develop_with_scratch_into` (a skipped optional warp
  sizes as no warp: `scratch_len` equals the `base` file's).
- [ ] **AC11, nothing that developed changes (`DEVELOP_VERSION` stays `"9"`).** Every existing
  test that asserts a colour-family output (by equality, digest or hash) passes with no edit to
  its expected value; the only edits to existing tests are the listed moved assertions, and
  each moves from an `Err` to an `Ok` whose expected value is a reference output. The corpus
  suites run (`just test` with `IRRADIANCE_CORPUS_DIR` set) and are green.
- [ ] **AC12, fuzz and seeds (`AGENTS.md` §12 bar 2).** `fuzz/fuzz_targets/opcode.rs` asserts,
  for every input and via `__fuzz_skipping_lookups`: never panics; if the strict parser returns
  `Ok(x)` then the skipping lookup returns `Ok(x)`; if the skipping lookup returns `Err(e)`
  then the strict one returns an `Err` of the same variant (a `Truncated` or an unsupported
  mandatory is never swallowed); if the strict parser returns `Err` and the skipping lookup
  returns `Ok`, the strict error is `MalformedOpcodeParams`. New committed seeds: optional bad
  then optional good FBPC; optional good then optional bad; mandatory bad; optional bad
  warp in `OpcodeList3` shape; mandatory good warp then optional bad `GainMap`. `just
  fuzz-opcode` runs 60 seconds clean at the build and again at the verify, and `just
  fuzz-warp` and `just fuzz-demosaic` (which develops through the colour family) too.

## Failing Tests

`tests/colour_optional_opcode.rs` (new; `#[path = "support/tiff.rs"]` and
`"support/opcode.rs"` as `tests/colour_bad_pixels.rs` does). On `main` at ce79dba these are red: `ac1`, `ac2`, `ac3_an_optional_malformed_opcode_with_no_cfa_reaches_the_cfa_check`, `ac6` (both), `ac8` (the accessor half), `ac10` (both), and the unit and fuzz differential (the lookups and the hook do not exist). These are green guards that must stay green and are proved by the mutants below: `ac3_a_mandatory_malformed_...`, `ac4`, `ac5`, `ac7`, `ac9`, and AC8's public-parser half. The red ones are shown red at the build before any code change: the build's first commit is the test file alone (without the unit and fuzz parts, which need the lookups) and its failure output is in the handback. `ENTRIES` is the colour family:
`develop_color_into`, `develop_color_f32_into`, `develop_color_into_threaded` (3 threads),
`develop_color_f32_into_threaded`, `srgb_linear_plane_into`, `srgb_linear_plane_f32_into`,
`srgb_linear_plane_rows_into`, `srgb_linear_plane_rows_f32_into`, `mono_mix_plane_into`,
`mono_mix_plane_rows_into`, and with `DevelopOptions::mono_mix` set `develop_with_into`,
`develop_with_scratch_into`, `develop_with_into_threaded`. The build adds any public entry
that resolves `OpcodeList1` or `OpcodeList3` through the colour family and is missing here
(grep the callers of `resolve_colour_bad_pixels`, `resolve_colour_warp`,
`resolve_chromatic_shift`, `mix_ca_halo`).

- **`ac1_an_optional_opcode_that_cannot_be_read_is_skipped_in_list_1`** — the AC1 lists, each
  entry, equal to the `base` reference; red now: `MalformedOpcodeParams`.
- **`ac2_a_skipped_instance_is_still_the_first`** — AC2's five lists. Distinguishing fixtures:
  `[bad optional, good optional 4000]` equal to `base` and **different** from `fbpc4000` on
  every entry (the 4000 scatter makes the two differ at (6,6) and the others), so an
  implementation where the next instance takes over fails; `[mandatory good, optional bad]`
  differs from `base`, so a lookup that skips the whole list fails.
- **`ac3_a_mandatory_malformed_opcode_is_still_refused_and_ranks_before_the_cfa`**,
  **`ac3_an_optional_malformed_opcode_with_no_cfa_reaches_the_cfa_check`**.
- **`ac4_broken_framing_an_unreadable_list_and_an_unknown_mandatory_are_still_refused`** — the
  truncated list's opcode is **optional** and malformed, so a skip-on-any-error mutant is
  distinguished from skip-on-`MalformedOpcodeParams`.
- **`ac5_list_2_gain_maps_are_unchanged`**.
- **`ac6_list_3_skips_what_it_does_not_apply_and_cannot_read`** — the AC6 lists, each entry
  against its reference (`base` or `warp_mand`); **`ac6_a_mandatory_bad_warp_and_a_later_good_one`**.
- **`ac7_a_warp_that_was_read_is_applied_or_refused_not_skipped`** — optional `kt` ≠ 0 (colour
  and planes `base`, developed mix `UnsupportedWarpTangentialTerms`), optional good `N = 1`
  and `N = 3` applied on the developed mix and equal to `warp_opt`.
- **`ac8_the_accessor_follows_the_entries_and_the_public_parsers_do_not`**.
- **`ac9_the_mono_develop_is_unchanged`** — table-driven from the mono column; red-proofs the
  claim by also asserting that the mono outputs for `l1_opt_unknown` and the `base` file are
  identical to the pre-change hashes pinned as literals in the test, taken at design from
  ce79dba (`942c9728ac492c19` base, `a8528cf5cf16d806` FBPC 4000, `b8c3992726c7183f` warp; the
  build re-derives them first and stops if they differ).
- **`ac10_every_colour_entry_gives_the_same_answer_on_every_list_in_the_table`**,
  **`ac10_scratch_len_agrees_with_the_develop_on_a_skipped_warp`**.
- **`src/opcode.rs` `mod tests`:**
  `skipping_lookups_equal_the_strict_walks_when_the_strict_walk_is_ok` (over
  `tests/opcode.rs::walker_fixtures`' bytes, duplicated as a small local table, as that module
  does not share tests), `skipping_lookups_skip_only_an_optional_malformed_first_instance`,
  `skipping_lookups_still_walk_the_whole_list_for_framing`.
- **`fuzz/fuzz_targets/opcode.rs`** — the AC12 differential; seeds committed.

**Rule-clause map (`DEC-104`).** Item 1 (skippable) → AC1, AC6, AC8; (not skippable:
mandatory) → AC3, AC6 mandatory warp; (framing) → AC4; (unreadable list) → AC4; (read but not
honoured) → AC7. Item 2 (first stays first) → AC2, AC6 `[optional bad warp, optional good
warp]` and `[optional bad warp, mandatory good warp]`. Item 3 (unapplied never read) → AC1's
`GainMap` and warp in `OpcodeList1`, AC6's `FBPC` and `GainMap` in `OpcodeList3`, AC2's
`[optional good, optional bad]`. Item 4 (every entry) → AC10, the `ENTRIES` list; (mono
strict) → AC9; (`OpcodeList2`) → AC5; (public parsers) → AC8. Item 5 → AC8. Item 6 (silent) →
no test; `cargo semver-checks` with release type patch (`just semver-check-offline 0.3.0
patch`) reports no addition. Item 7 → AC11. Item 8 → AC3.

**Distinguishing fixture, per planned mutant** (each is applied by the verify and must turn a
named test red):
- M1 skip a mandatory malformed first instance → `ac3_a_mandatory_malformed_...` (7-byte
  mandatory FBPC).
- M2 the next well-formed instance takes over (alternative A) → `ac2_...`
  (`[bad optional, good optional 4000]` hash is `base`, not `fbpc4000`).
- M3 skip on any error, not only `MalformedOpcodeParams` → `ac4_...` (optional opcode whose
  block is cut off by the end of the list).
- M4 keep parsing optional opcodes the path does not apply → `ac1_...` (`GainMap` 4 bytes in
  `OpcodeList1`) and `ac6_...` (optional FBPC 7 bytes in `OpcodeList3`).
- M5 skip only in `OpcodeList1` → `ac6_...` and `ac10_...` (the planes and developed mix on
  an optional bad warp).
- M6 skip every refusal after the parse too → `ac7_...` (optional `kt` ≠ 0 on the developed
  mix must still be refused).
- M7 stop walking at the first match (skip the framing check of the rest) → `ac4_...`
  `count past entries` after a good first FBPC, and the `src/opcode.rs` framing test.
- M8 the accessor skips a mandatory one, or the entries skip and the accessor does not → `ac8_...`.

**Moved assertions** (pre-approved; each becomes the stated `Ok` against a reference output,
or is split by flags so the mandatory half keeps its refusal):
- `tests/colour_bad_pixels.rs:520` to `531`: the `for flags in [MANDATORY, OPTIONAL]` block:
  `MANDATORY` keeps `assert_malformed_fbpc` (with and without a CFA); `OPTIONAL` becomes
  output equal to the no-list file on every entry, and with no CFA `NotAColorFilterArray`.
  The doc comment of `ac3_constant_flags_and_instances` (483 to 485) loses "optional or not".
- `tests/developed_mix.rs:344` to `375` (`ac6_the_mix_refuses_a_malformed_fix_bad_pixels_...`,
  helper `malformed_optional_fix_bad_pixels`): the mono half (`DevelopOptions::default()`)
  keeps its refusals; the mix half becomes `Ok` equal to the no-list mix, and a new mandatory
  helper keeps the mix refusal and the "`scratch_len` does not read it" assertion.
- `tests/developed_mix.rs:736` to `745` (`ac6_the_mix_per_plane_refusals`, `for flags in
  [0, 1]` at `N = 2`): flags 0 keeps the refusal and `scratch_len` error; flags 1 becomes
  `Ok` equal to the no-list mix with `scratch_len` equal to the no-list `scratch_len`.
- `tests/plane_warp.rs`: none expected. Its optional cases (513, 867) are well formed, and the
  malformed ones (775 to 790, 1029 to 1060) are mandatory, so they stay. The build greps
  `OPTIONAL` in the other tests that build a malformed list and moves any it finds to `base`.
- `src/lib.rs:217` to `224`, `src/color.rs:4496` to `4506`: documentation only.
Everything else the build finds red after the change is a new finding, reported, not moved.

**Claims about existing code** (read at design, 2026-12-09, `main` at ce79dba):
`first_recognised` parses every recognised opcode's block (`src/opcode.rs:966` to `1003`) and
is shared by both public parsers (1020, 1043); `first_warp_planes` calls
`parse_warp_rectilinear` first, then re-reads the first warp (1106 to 1119);
`first_warp_is_mandatory` reads framing only (1128 to 1138), so the colour develop already
skips an optional warp unread (`src/color.rs:2260` to `2266`); `check_list` decides "first" by
id and position, whatever the flags (`src/opcode.rs:1741` to `1784`) and never reads a block;
`check_required_processing` runs first in every entry (`src/color.rs:333`, `3515`, `3524`);
`GainMaps::from_list` parses every `GainMap` in list 2 (`src/opcode.rs:630` to `656`);
`develop_warp`'s mix arm calls `sensor_geometry_warp` (`src/develop.rs:617`);
`resolve_colour_bad_pixels` is the only `OpcodeList1` reader on the colour family
(`src/color.rs:4507`); the mono lookups are `src/develop.rs:2104` and `2459`.

## Non-Goals

- The mono develop (`DEC-104` item 4); a skip report or any new public item (item 6);
  `OpcodeList2`; changing the public parsers; tolerating broken framing; cutting 0.3.1 (a
  release spec after this ships, the maintainer tags and publishes); a `DEVELOP_VERSION` bump.
- Reading an opcode's later instances to learn whether the first was "right".

## Open Questions (RESOLVED 2026-12-09: the maintainer approved every recommendation below, relayed to the build by the PROJ-006 orchestrator session)

1. **Which instance is first after a skip (`DEC-104` item 2).** Recommended **B**: position
   decides, a skipped first instance applies nothing and a later well-formed one does not take
   over. **A** (the next well-formed instance takes over) changes items 2 and 3, AC2 and AC6,
   and makes `check_required_processing` read parameter blocks.
2. **The mono develop stays strict (item 4).** Recommended: yes; not a regression, and its
   opcodes are applied. Moving it later is additive.
3. **`OpcodeList3` and the accessor in this spec (items 3 to 5).** Recommended: yes, so the
   colour family has one acceptance set. The minimum that fixes the measured regression is
   `OpcodeList1` only (AC1 to AC4, AC9, AC11, AC12); if wanted, AC6, AC7, AC8's accessor
   half and AC10 drop out and `first_warp_planes_skipping` is not written.
4. **`OpcodeList2` `GainMap` stays strict (item 4).** Recommended: yes; refused in 0.2.7 too.
5. **A skip is silent (item 6).** Recommended: yes; a report is a minor-version addition.

**Resolved (2026-12-09).** The maintainer approved all five recommendations: (1) **B**,
position decides which instance is first, so a skipped malformed first instance applies
nothing and a later well-formed one does not take over; (2) the mono develop stays strict;
(3) `OpcodeList3` and its accessor are in this spec, not `OpcodeList1` only; (4) the
`OpcodeList2` `GainMap` stays strict; (5) the skip is silent, with no new public API, so
this is a patch release and `DEVELOP_VERSION` stays `"9"`. The build proceeded on that.

## Notes for the Implementer

- Provenance: none, no new algorithm; no ledger row. The skip departs from the Adobe SDK
  (which refuses a bad block whatever the flags): `DEC-104` records it.
- Start with the test file alone and watch it fail on `main` (the red-proof of `AGENTS.md` §12
  bar 1 for this spec); commit it as the first commit; then the lookups.
- A lookup must stay allocation-free and panic-free (`no-panics-on-untrusted-input`: no
  indexing, `checked_*`, `.get()`); `just lint-no-allow` and `just lint-ci`.
- Commit messages: plain prose only, no code tokens in the body (a push with `#[..]`, `->` or
  `--flag` is rejected). Run `just test`, not `just test --all-features`. Run
  `just decisions-index` and commit `decisions/INDEX.md` if you add a DEC. Use `/usr/bin/git`,
  not `rtk git`, to establish the branch and HEAD.
- The change adds no public item: run `just semver-check-offline 0.3.0 patch`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Measure a new refusal against the last published release at the spec that adds it. The
   0.3.0 refusal was accepted at SPEC-098 and SPEC-125 as a strictness choice, and the signal
   called skipping it "additive"; the 0.2.7 comparison, run after the 0.3.0 publish, showed it
   was a regression for colour files. A patch session was also started on that signal first and
   stopped at the patch-lane guardrail, which cost a session (about 0.77M tokens) but was the
   right stop.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-086` item 7 and `DEC-088` item 5 are amended by `DEC-104` (accepted at this ship).
   No template change. One candidate, not made here: a line in the spec or release-prep
   checklist that a new refusal is compared with the last published release, so a behaviour
   change is not recorded as "accepted strictness" without a measured before.

3. **Is there a follow-up spec I should write now before I forget?**
   — Two, neither started. The 0.3.1 cut (version, tag, publish) is the maintainer's own
   release spec; the semver gate (`just semver-check-offline 0.3.0 patch`) still has not run
   on a host that has 0.3.0 cached (verify FU-4). A reported skip, and the mono develop moving
   with colour, are additive and left out on purpose (`DEC-104` items 4 and 6); they wait for a
   real file that needs them.

4. **Where was the worst defect caught?** — `design` | `build` | `verify` | `ship` | `escaped` | `none`
   — verify

5. **What can a user do now that they couldn't before?** — one sentence, before → after.
   — A colour DNG whose `OpcodeList1` or `OpcodeList3` carries an optional opcode with an unreadable parameter block develops again, as 0.2.7 developed it; 0.3.0 refused it with `MalformedOpcodeParams`.
