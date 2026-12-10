---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-104
  type: decision
  confidence: 0.8
  audience:
    - developer
    - agent

agent:
  id: claude-sonnet-5-5
  session_id: null

project:
  id: PROJ-006
repo:
  id: irradiance

created_at: 2026-12-09
supersedes: null                   # amends DEC-086 item 7 and DEC-088 item 5; both stay active
superseded_by: null
status: proposed                   # accepted at the SPEC-126 ship; items 4 and 5 and the choice in item 2 await the maintainer's ruling (SPEC-126 Open Questions)
deciders: [claude, jysf]

affected_scope:
  - src/opcode.rs
  - src/color.rs
  - src/develop.rs
  - src/lib.rs
  - decisions/DEC-086-the-colour-entries-fix-bad-pixels-from-the-four-nearest-same-colour-photosites-and-sensor-geometry-passes-the-warp-through.md
  - decisions/DEC-088-the-developed-outputs-apply-the-ca-step-then-green-warp-before-the-matrix-for-colour-over-the-mixed-plane-for-the-mix.md
  - projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-126-the-colour-develop-skips-a-malformed-optional-opcode.md

tags:
  - opcode
  - optional
  - colour
  - regression
  - stage-045
---

# DEC-104: the colour family skips an optional opcode whose parameters cannot be read, and never reads one it does not apply

## Decision

1. **What is skippable.** An opcode is skipped, with no error and no effect, when all
   three hold: its `Flags` bit 0 (optional) is set; its ID is one the library recognises
   (`WarpRectilinear` 1, `FixBadPixelsConstant` 4, `GainMap` 9) at a DNG version it
   reads; and the strict parse of its parameter block returns
   `MalformedOpcodeParams` (a size that does not match, a non-finite coefficient or
   centre, an `N` other than 1 or 3 on a path that needs it). Nothing else is skipped.
   Not skippable, and unchanged: list framing (`Truncated`, a declared size past the end
   or one a `usize` cannot hold); an `OpcodeList` tag that is present but unreadable
   (`UnreadableOpcodeList`); a **mandatory** opcode of any kind (a malformed mandatory
   first instance stays `MalformedOpcodeParams`, a mandatory instance the path does not
   apply stays `UnsupportedRequiredOpcode`, an unknown mandatory ID stays
   `UnsupportedMandatoryOpcode`); and every refusal that comes after a successful parse
   (`UnsupportedWarpTangentialTerms`, `UnsupportedWarpFold`, `UnsupportedCfaPlaneColor`,
   the bounds rule), because those say the opcode was read and the library cannot honour
   it, which is not "cannot be read".
2. **Which instance is "the first".** Position decides, as `check_required_processing`
   already decides: the first opcode in the list with that ID (at a version the library
   reads), whatever its flags and whether or not it parses. A skipped first instance
   applies nothing, and it is still the first, so a later instance of the same ID is
   not applied: an optional one is not read, a mandatory one is refused as
   `UnsupportedRequiredOpcode` exactly as today. A later well-formed instance does not
   take over. (Alternative A, the next well-formed instance takes over, was rejected; see
   Alternatives Considered.)
3. **What is read at all.** On the colour family an optional opcode that the path does
   not apply is not read: no parameter parse, so its parameters cannot refuse the call.
   That is 0.2.7's rule, and it removes 0.3.0's list-wide validation of every
   recognised opcode in `OpcodeList1` and `OpcodeList3`. Concretely, in `OpcodeList1`
   only the first `FixBadPixelsConstant` is read; a `GainMap` or `WarpRectilinear`
   there, a second `FixBadPixelsConstant`, is never read. In `OpcodeList3` only the
   first `WarpRectilinear` is read; a `FixBadPixelsConstant` or `GainMap` there, a second
   warp, is never read. Mandatory opcodes the path does not apply are refused by
   `check_lists` before any parse, as today, so no mandatory opcode becomes unchecked.
4. **Scope across entries.** The rule holds on every entry that resolves the first
   `FixBadPixelsConstant` or the first `WarpRectilinear` through the colour path's
   rules (`DevelopPath::Colour`, `DevelopPath::SensorGeometry`, `DevelopPath::MonoMix`):
   `develop_color_into` and its `f32`, threaded and threaded `f32` forms,
   `srgb_linear_plane*` and their `_rows_` forms, `mono_mix_plane*`, and
   `develop_with_into`, `develop_with_scratch_into`, `develop_with_into_threaded` and
   `scratch_len` with `DevelopOptions::mono_mix` set. A file one of these entries
   accepts, all accept (`SPEC-126` AC10). **Unchanged, strict:** the mono develop
   (`DevelopPath::Mono`, `develop_into` and `develop_with_into` without a mix), which
   refused these files in 0.2.7 and in 0.3.0, so it is not a regression and its
   opcodes are applied for real; `OpcodeList2` on every path (every `GainMap` is applied,
   a malformed one is refused whatever its flags, `DEC-069` §3, and was in 0.2.7); and
   the public parsers `parse_opcode_list`, `parse_warp_rectilinear` and
   `parse_fix_bad_pixels_constant`, which keep their documented contract of returning
   what `parse_opcode_list` returns (`tests/opcode.rs`
   `walkers_equal_parse_opcode_list_then_find_map`).
5. **`opcode::sensor_geometry_warp` follows the entries.** It answers "which warp does
   the consumer apply", the question the sensor-geometry entries leave to the caller
   (`DEC-087` item 1). An optional first `WarpRectilinear` whose parameter block cannot
   be read, including `N` other than 1 or 3 and a non-finite later set, is `Ok(None)`
   there, as it is skipped by the entries; otherwise the entries would develop a file
   whose accessor then refuses it, and an application would still be stopped. A
   mandatory one stays `MalformedOpcodeParams { id: 1, .. }`. Its signature and its
   result for every well-formed list are unchanged, so this is not a semver-visible
   change.
6. **A skip is silent.** No new public type, function or `Error` variant reports what
   was skipped. A caller that wants to know has the public strict parsers:
   `parse_opcode_list` on the list reports the same malformed opcode as an error. A
   reporting API is a semver-visible addition and is deferred until a consumer asks;
   if it is added it is a minor-version addition (a new public item), not part of this
   decision.
7. **Versions and the release note.** `DEVELOP_VERSION` stays `"9"` and
   `MONO_MIX_VERSION` stays `"1"`: the change only admits calls that return an error
   today, and gives every file that develops today the bits it has today (proved by
   `SPEC-126` AC11: every existing output assertion passes unmodified, and only the
   listed refusal assertions move). Against 0.2.7 a file with an optional malformed opcode develops
   with exactly the bits it had in 0.2.7; the one place 0.3.0's colour output differs
   from 0.2.7 for an optional opcode, an optional **well-formed** first
   `FixBadPixelsConstant` now applied (`DEC-086` item 1), is unchanged and is already
   recorded under `DEVELOP_VERSION` `"9"`. The `CHANGELOG` entry, under `[Unreleased]`
   then `Fixed`, reads: "The colour entries (the colour develop, the sensor-geometry and
   mixed planes, the developed mix) skip an optional opcode in OpcodeList1 or
   OpcodeList3 whose parameter block cannot be read, as 0.2.7 did; 0.3.0 refused such a
   file with MalformedOpcodeParams. A mandatory opcode with a bad block, and a list
   with broken framing, are still refused. No file that developed before changes, so
   DEVELOP_VERSION stays 9." It also corrects the 0.3.0 release note that named the
   refusal. A 0.3.1 cut is a patch release: the change adds no public item.
8. **Error order.** Unchanged. A skipped opcode produces no error at its rank; the
   entry then reaches the next check (`DEC-086` item 7's order: the levels, the
   `GainMap`s, `OpcodeList1`, then the CFA), so an optional malformed
   `FixBadPixelsConstant` on a sensor with no CFA is now `NotAColorFilterArray`, where
   a mandatory one stays `MalformedOpcodeParams { id: 4, .. }` ahead of it.

## Context

0.2.7 read the colour paths' lists for framing and flags only: any optional opcode was
skipped unread, and any mandatory recognised opcode was refused as unsupported. `SPEC-098`
(`DEC-086`) made the colour develop apply the first `FixBadPixelsConstant`, and
`SPEC-099` and `SPEC-100` (`DEC-087`, `DEC-088`) the first `WarpRectilinear`. To apply
them the entries reuse the strict first-instance walks, and those walks parse the
parameters of **every** recognised opcode in the list (`first_recognised`, `src/opcode.rs`
around 966), so an optional opcode the colour develop never applies could now refuse the
call. `DEC-086` item 7 recorded one case (a malformed first `FixBadPixelsConstant`,
optional or not, "where an optional one was skipped unread before") and the
`DEVELOP_VERSION` `"9"` comment (`src/lib.rs`) the wider one; the maintainer accepted it
for 0.3.0 and the signal `colour-develop-could-skip-a-malformed-optional-opcode` recorded
the idea of undoing it. The maintainer has now chosen to undo it before the PROJ-006
close, as a 0.3.1.

**Measured, not remembered** (`SPEC-126` Implementation Context holds the table). The same
39 opcode-list cases on a synthetic 24×20 Bayer DNG (one-opcode and two-opcode lists in
each of the three lists, optional and mandatory, 4- and 7-byte and NaN blocks, a
zero-pitch `GainMap`, truncated and short-header lists), run against the v0.2.7 tag and
`main` at ce79dba:

- 0.2.7 colour developed every optional case, with output identical to the file with no
  list, and refused every mandatory recognised opcode as `UnsupportedRequiredOpcode`.
- 0.3.0 colour refuses with `MalformedOpcodeParams` an optional malformed
  `FixBadPixelsConstant` (id 4), `GainMap` (id 9) or `WarpRectilinear` (id 1) in
  `OpcodeList1`, and also a **later** malformed optional one behind a good first
  `FixBadPixelsConstant`, and, with a mandatory warp applied, a malformed optional
  `FixBadPixelsConstant`, `GainMap` or second warp in `OpcodeList3`.
- 0.3.0's sensor-geometry planes, mixed planes and developed mix, which have no 0.2.7
  baseline, also refuse an optional malformed first warp in `OpcodeList3` that the colour
  develop skips unread, so the colour family disagrees with itself.
- The mono develop refuses every one of these in both releases. A malformed optional
  `GainMap` in `OpcodeList2` is refused by both releases on every path.

**The Adobe DNG SDK 1.7.1** (`dng_opcodes.cpp`, `dng_bad_pixels.cpp`, `dng_gain_map.cpp`,
`dng_opcode_list.cpp`, read at design) does not skip: each opcode's constructor reads its
parameter block when the list is parsed (`dng_opcode_list::Parse`), a wrong size is
`ThrowBadFormat`, and the optional flag is consulted only for an opcode the SDK does not
know (`dng_opcode_Unknown::Apply`) and for one newer than the SDK
(`dng_opcode::AboutToApply`). It also applies **every** opcode in a list in order, not the
first of each ID. So the SDK answers neither of the two questions the maintainer asked
("which instance is first" has no SDK analogue, and "may a malformed optional block be
skipped" is no). The skip is a library choice, justified by 0.2.7 compatibility and by
the specification's meaning of "optional" (a reader that cannot process an opcode may
skip it), and the departure from the SDK is recorded here and in `SPEC-126`'s Implementation
Context (the provenance ledger takes no row: no algorithm is added).

## Alternatives Considered

- **Item 2, alternative A: the next well-formed instance becomes the first.**
  What it is: a skipped opcode does not count, so `[optional malformed, optional good]`
  applies the good one, and a mandatory good one behind a skipped optional malformed one
  is applied. Why rejected: `check_required_processing` decides "first" by position and
  flags only and never reads parameters, so under A it would refuse a later mandatory
  good instance as "not the first" while the applier applies it; keeping both in step
  would make the check read parameter blocks, a larger change to a gate with its own
  fuzz differential. A also makes which opcode is applied depend on a later opcode's
  bytes, and it moves 0.3.0 pixels for no file that develops today. B (position decides)
  needs no change to the check and keeps the number of places that define "first" at
  one. If the maintainer prefers A, items 2 and 3 change and the check's `Applied::First`
  must learn the parse.
- **Skip every optional opcode unread, as 0.2.7 did.** Why rejected: 0.3.0 deliberately
  applies an optional well-formed first `FixBadPixelsConstant` and first warp
  (`DEC-086` item 1, `DEC-088` item 3), so the first instance has to be read; only a
  block that cannot be read can be skipped.
- **Item 4, move the mono develop with the colour family.** What it is: the same rule on
  `DevelopPath::Mono`. Why rejected for this spec: the mono develop refused these files
  in 0.2.7, so it is not a regression; a skipped mono opcode changes pixels the mono
  develop really applies (the 3×3 median fix, the warp); and `tests/opcode.rs`,
  `tests/required_processing.rs` and the mono fuzz seeds pin the strictness. It is
  additive and can follow as its own spec if a mono consumer asks. It does leave one
  visible seam: `develop_with_into` is strict without `mono_mix` and lenient with it.
- **Item 4, make `GainMap` in `OpcodeList2` skippable.** Why rejected: every `GainMap`
  is applied (`DEC-069` §2), a skipped map is a missing lens-shading correction, both
  releases and every path refuse it today, and no case in the measured table is a
  regression.
- **Item 5, leave `sensor_geometry_warp` strict.** Why rejected: the sensor-geometry
  entries would accept a file whose consumer-side call then refuses it, which stops the
  application the fix is for.
- **Item 6, report the skip** (an `Option<SkippedOpcode>` out value, a new function, or a
  new `Error`-free warning list). Why deferred: every form is a new public item, which
  needs the minor-release type in the semver check and a consumer asking for it; the
  strict public parsers already let a caller discover it.
- **Item 3, keep 0.3.0's list-wide validation.** Why rejected: it is the regression.

## Consequences

- **Positive:** the 0.2.7 file set develops again on every colour-family entry; the
  colour family has one acceptance set; the lists are read less, not more (a skipped or
  unapplied optional opcode is not parsed).
- **Negative:** a file whose optional opcode is malformed develops without it, silently
  (item 6), so a corrupt `GainMap`-shaped `OpcodeList1` entry or a corrupt optional warp
  yields an uncorrected image rather than an error. The SDK would have refused such a
  file. `DEC-088`'s per-plane warp checks no longer run on a skipped optional warp.
- **Neutral:** the public strict parsers disagree with the entries on such a file by
  design; the mono develop stays strict; `sensor_geometry_warp` and `parse_warp_rectilinear`
  now differ on an optional malformed warp (the first returns `Ok(None)`, the second the
  error).
- **Needs the maintainer** (`SPEC-126` Open Questions): item 2's A or B; item 4's mono
  scope; item 5's accessor; whether item 4's list 3 half is in this spec or a second.

## Validation

`SPEC-126`'s failing tests: the measured 39 cases as a table with an expected answer per
entry (equal to the same file with the opcode removed, or the named error); the mandatory
malformed, the truncated and bad-size lists, the unreadable list and the mono develop
unchanged; one acceptance set across all entries; a differential fuzz of the lenient
lookups against the strict parser (the lenient answer equals the strict one whenever the
strict one is `Ok`, and differs only by a skipped optional `MalformedOpcodeParams`); and the
unmodified existing output assertions, which are the bit comparison behind
`DEVELOP_VERSION`. A planted mutant that skips a mandatory opcode must fail.

## References

- `SPEC-126` and `STAGE-045`; signal `colour-develop-could-skip-a-malformed-optional-opcode`.
- `DEC-086` item 7 (amended: an optional malformed first `FixBadPixelsConstant` is
  skipped, a mandatory one is still refused), `DEC-088` items 3 and 5 (amended: an
  optional first warp whose block cannot be read is skipped on every colour-family
  entry), `DEC-087` item 1, `DEC-069` §2 and §3, `DEC-049` (the required-processing
  check).
- Adobe DNG SDK 1.7.1 source, outside the checkout (`dng_opcodes.cpp`,
  `dng_bad_pixels.cpp`, `dng_gain_map.cpp`, `dng_opcode_list.cpp`), read, not vendored.
