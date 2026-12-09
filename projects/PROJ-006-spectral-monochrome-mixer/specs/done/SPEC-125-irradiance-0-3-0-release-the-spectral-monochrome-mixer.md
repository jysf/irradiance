---
# A RELEASE SPEC is the spec for cutting a release — tagging, building the
# artifact, publishing it through each channel, and confirming it actually runs
# on a machine that didn't build it. See AGENTS.md "During ship" and
# docs/decisions/DEC-006.
#
# It uses the same task.* schema as a normal spec (so `just validate`,
# `just cost-audit`, and `just status` treat it as first-class), with
# `task.type: release`. The value it adds over a plain spec is the
# ## Release Pre-Flight checklist below: a generic, portable set of
# runtime/operational categories that every release hits, so each project
# stops re-earning the same gotchas one release at a time. This variant
# delegates the cut to an implementer via handoffs/HANDOFF-*.md.

task:
  id: SPEC-125
  type: release                    # epic | story | task | bug | chore | release
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved
  verify_rounds: [approved]

project:
  id: PROJ-006
  stage: STAGE-044
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-opus-5          # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-08

references:
  decisions: [DEC-006, DEC-028, DEC-083, DEC-084, DEC-096, DEC-100, DEC-101, DEC-102, DEC-103]
  constraints: [library-not-application, no-new-top-level-deps-without-decision, license-policy]
  related_specs: [SPEC-095, SPEC-083, SPEC-090, SPEC-111, SPEC-112, SPEC-118, SPEC-119, SPEC-120, SPEC-123]

value_link: "Puts PROJ-006 on crates.io as 0.3.0, so onyx's Monochrom app can pin irradiance =0.3.0 and develop a colour Leica DNG to mono through the mixer, the developed mix and the five frozen filter presets."

# Metered cycles (build/verify) require a real tokens_total on a shipped
# release — same rule as any spec. See AGENTS.md §4 and docs/cost-tracking.md.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 40000000       # M; design about 8M + build 16M + verify 11M + ship 5M. SPEC-095 (0.2.7, S) ran 21.5M with one stage of notes; this one spans five stages and three patches, so the build's reconciliation and notes roughly double
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 11444146
      estimated_usd: 8.78
      duration_minutes: 22
      recorded_at: 2026-12-08
      notes: "RE-MEASURED WHOLE at the ship (2026-12-08) from the finished transcript ca3aba93-7275-4e2f-b333-396fff11d9fa.jsonl: 62 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 128 + cache-creation 187,215 (all 1-hour) + cache-read 11,204,646 + output 52,157, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x; duration the full transcript span. Replaces the design's own floor of 8,020,082 / 6.73 USD. The design's note follows. FLOOR, measured before the design commit, PR and CI wait. Design in a side session started by the PROJ-006 orchestrator: probes on f7fbe9e (the cached 0.2.7, the offline semver check, the package list against 0.2.7's, pb-guard with and without the local pin file, the PROJ-007 grep, Error's size on both versions, the release-notes seed), this spec, HANDOFF-255 and the build prompt. Transcript ca3aba93-7275-4e2f-b333-396fff11d9fa.jsonl (the session whose scratchpad is s/417454443967), 47 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 94 + cache-creation 172,619 (all 1-hour) + cache-read 7,803,148 + output 44,221, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript span so far. Counted here, so the STAGE-044 orchestration cost must not count this transcript again."
    - cycle: build
      handoff: HANDOFF-255
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 22808656
      estimated_usd: 15.35
      duration_minutes: 31
      recorded_at: 2026-12-08
      notes: "RE-MEASURED WHOLE at the ship (2026-12-08) from the finished transcript 0a30dfe9-596e-4f7f-a5df-159fced95850.jsonl, the PR and CI wait included: 108 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 222 + cache-creation 223,455 (all 1-hour) + cache-read 22,510,499 + output 74,480, same pricing; duration the full transcript span. Replaces the handback's floor of 19,752,673 / 13.45 USD. The handback's note follows. FLOOR, measured before the handback commit, the push, the PR and the CI wait. Transcript 0a30dfe9-596e-4f7f-a5df-159fced95850.jsonl (this session's tool-results directory carries that id; scratchpad s/782560313489), 97 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 198 + cache-creation 211,229 (all 1-hour) + cache-read 19,477,454 + output 63,792, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript span to the measurement."
    - cycle: verify
      handoff: HANDOFF-256
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 19130292
      estimated_usd: 13.13
      duration_minutes: 25
      recorded_at: 2026-12-08
      notes: "RE-MEASURED WHOLE at the ship (2026-12-08) from the finished transcript 9091e484-75c8-47ff-9ec5-dc61620e8cc2.jsonl, the PR and CI wait included: 94 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 192 + cache-creation 209,320 (all 1-hour) + cache-read 18,856,489 + output 64,291, same pricing; duration the full transcript span. Replaces the handback's floor of 16,487,873 / 11.54 USD. The handback's note follows. FLOOR, measured before the handback commit, the push, the PR and the CI wait. Transcript 9091e484-75c8-47ff-9ec5-dc61620e8cc2.jsonl (this session's tool-results directory carries that id; scratchpad s/782970953291), 84 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 170 + cache-creation 199,399 (all 1-hour) + cache-read 16,231,153 + output 57,151, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript span to the measurement. Approved at 27f8347; V-1 (the colour refusal covers any malformed recognised opcode in OpcodeList1) fixed in wording; V-2 to V-7 low or nit."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 7557945
      estimated_usd: 5.81
      duration_minutes: 16
      recorded_at: 2026-12-08
      notes: "FLOOR, measured before the ship commit, the push, the PR and the CI wait. Ship in a side session started by the PROJ-006 orchestrator, anchored on its scratchpad s/169656387981: transcript d875af98-69cd-40dd-9d17-f24e98c19443.jsonl, 47 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 98 + cache-creation 140,787 (all 1-hour) + cache-read 7,388,915 + output 28,145, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Covers the read-only cut checks (the tag, ls-remote, one crates.io metadata GET), handback-sync, the re-measure of the design, build and verify transcripts, the signals, the archive and just test. Duration is the transcript span to the measurement."
  totals:
    tokens_total: 60941039
    estimated_usd: 43.07
    session_count: 4
shipped_at: 2026-12-08
---

# SPEC-125: irradiance 0.3.0 release: the spectral monochrome mixer

## Context

The release spec of STAGE-044, PROJ-006's last stage. irradiance 0.2.7 is the newest on
crates.io (published 2026-11-25; annotated tag `v0.2.7`, tag object `2cc619b`, on
`a360b4f`). There is no `v0.3.0` tag, locally or on origin (probed at design). Since
`v0.2.7`, `main` has shipped, to `f7fbe9e` (the PATCH-008 ship, PR 494):

- **STAGE-031** (SPEC-091, 092, 093): the white-balanced linear-sRGB plane, the mono
  mixer at sensor geometry and the developed mix. SPEC-091 is PR 343, which merged two
  minutes after the 0.2.7 prep and is not in 0.2.7.
- **STAGE-034** (SPEC-097 to 100): the Leica colour opcodes: lossless-JPEG precision below
  `BitsPerSample`, a mandatory `FixBadPixelsConstant`, the CA step at sensor geometry and
  the per-plane `WarpRectilinear` on the developed outputs.
- **STAGE-041** (SPEC-107 to 114, 120 to 122): speed and memory: the threaded develop,
  smaller scratch for the colour entries, the developed mix and the warped mono develop.
- **STAGE-042** (SPEC-115 to 119): decoded-pixel fixes, `DEVELOP_VERSION` 8 to 9, new
  refusals, and the writer's version tags.
- **STAGE-043** (SPEC-123, 124): `color::FilterPreset`, five frozen weight sets
  (`DEC-103`), judged on the CC0 colour Leicas.
- **Patches** PATCH-005 (the package check inspects its archive), PATCH-006 and PATCH-007
  (pre-release hygiene), PATCH-008 (the -PB values out of the tree, `just pb-guard`,
  `just semver-check-offline`).
- **SPEC-096** (PROJ-002, STAGE-033): CI builds the library for `wasm32-unknown-unknown`.
  CI only; no library change. Its CHANGELOG entry is under `[Unreleased]` too.

The task brief named STAGE-034, 041, 042, 043 and PATCH-006 to 008. The design adds
STAGE-031, PATCH-005 and SPEC-096, because all three are on `main` after `v0.2.7` and
their entries are in `[Unreleased]` (probe P4). STAGE-044's own "What This Stage Is"
names STAGE-031 too.

onyx takes only exact-pinned crates.io releases, so none of this reaches its Monochrom app
until it is published. The maintainer's answers recorded in STAGE-044 (2026-12-08) bind
this spec: version 0.3.0; the offline semver check against the cached 0.2.7 with default
and all features, additions only; no seal batch; 0.3.0 ships PROJ-006 only, and PROJ-007's
SPEC-102 build merge is held until the tag. This spec ends prep-complete; a cold verify
reviews the prep PR; the maintainer then tags by SHA and publishes.

## Design probes (2026-12-08, on `f7fbe9e`)

Nothing was downloaded, published or tagged. `cargo` ran offline throughout.

- **P1. The cached baseline is present.** `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/irradiance-0.2.7/`
  (unpacked, with `Cargo.toml`) and `~/.cargo/registry/cache/index.crates.io-1949cf8c6b5b557f/irradiance-0.2.7.crate`
  (416.7 KiB) both exist. `just semver-check-offline` finds the first and refuses with
  exit 1 if it is absent; it never fetches.
- **P2. The offline semver check passes now.** `just semver-check-offline` with
  `cargo-semver-checks 0.51.0`, before any version bump, exit 0. Verbatim, default
  features:

  ```
  Checking irradiance v0.2.7 -> v0.2.7 (no change; assume minor)
   Checked [   0.013s] 202 checks: 202 pass, 58 skip
   Summary no semver update required
  ```

  and `--all-features`:

  ```
  Checking irradiance v0.2.7 -> v0.2.7 (no change; assume minor)
   Checked [   0.011s] 202 checks: 202 pass, 58 skip
   Summary no semver update required
  ```

  So every public change since 0.2.7 is an addition the tool accepts. After the bump the
  header will read `v0.2.7 -> v0.3.0`; the gate is the summary, not the header.
- **P3. The source diff.** `git diff --stat v0.2.7 f7fbe9e -- src Cargo.toml`: 12 files,
  +14,984 / −2,963, all existing files (`src/bin/irr.rs`, `color.rs`, `demosaic.rs`,
  `develop.rs`, `dng/write.rs`, `ifd.rs`, `lib.rs`, `ljpeg.rs`, `opcode.rs`, `plane.rs`,
  `warp.rs`, `write_types.rs`). **`Cargo.toml` is unchanged since `v0.2.7`**: version
  `0.2.7`, `rust-version = "1.90"`, `[dependencies]` empty, features `fuzzing`, `irr`,
  `test-fixtures`, `write`, and `[package.metadata.docs.rs] features = ["write"]`. Every
  commit touching `src/` since `v0.2.7` (33) is a PROJ-006 build, verify, ship or patch
  commit: SPEC-091 to 093, 097 to 100, 108 to 112, 114 to 123, PATCH-006 to 008. The
  writer's two commits are SPEC-118 (`src/dng/write.rs`, the version tags) and SPEC-116
  (`src/write_types.rs`, one line).
- **P4. No PROJ-007 code.** `git diff v0.2.7 f7fbe9e -- src` and the current `src/`,
  `tests/`, `examples/` and `Cargo.toml` name no `SPEC-102` to `SPEC-106`, `DEC-090` or
  `PROJ-007`, and add no CFA or colour writer: the writer diff is SPEC-118's tags only.
- **P5. The versions.** `DEVELOP_VERSION` is `"9"` (`src/lib.rs`); at `v0.2.7` it was
  `"8"`. `MONO_MIX_VERSION` is `"1"` (`src/color.rs`) and is new: `v0.2.7`'s
  `src/color.rs` has no such constant.
- **P6. The package list.** `cargo package --list --offline` on `f7fbe9e` and on a detached
  worktree of `v0.2.7` give the **same 22 paths**: `.cargo_vcs_info.json`, `Cargo.lock`,
  `Cargo.toml`, `Cargo.toml.orig`, the two licences, `README.md`, and `src/bin/irr.rs`,
  `color.rs`, `demosaic.rs`, `develop.rs`, `dng/mod.rs`, `dng/write.rs`, `ifd.rs`,
  `lib.rs`, `ljpeg.rs`, `opcode.rs`, `plane.rs`, `tone.rs`, `tone_table.rs`, `warp.rs`,
  `write_types.rs`. No new file ships; no `tests/`, `examples/`, `scripts/`, corpus or SDK
  file.
- **P7. -PB content.** `just pb-guard` without the local pin file: check 1 (a pin-shaped
  literal beside a -PB name) over 389 tracked files, 0 findings; check 2 skipped. With
  `IRRADIANCE_CORPUS_DIR` set: check 2 (exact) compared the local pin file's 84 values
  with every tracked file, 0 findings. `pb-guard` lists files with `git ls-files`, so it
  scans the tree, not the `.crate`; step 7 below runs it on the unpacked package too.
- **P8. `size_of::<irradiance::Error>()`.** Two scratch binaries in the design's
  scratchpad, one on the cached 0.2.7 source and one on `f7fbe9e`, both with default
  features: 40 bytes, align 8, on both. `Error` has not grown, although it has new
  variants.
- **P9. The notes seed.** `just release-notes PROJ-006` prints 22 notes from 25 shipped
  specs; 3 had no outcome: **SPEC-118, SPEC-119 and SPEC-123**. All three have
  user-visible effects in the CHANGELOG (the writer's version tags and two refused
  inputs; a reshaped tile refused and other-shape strips now decoding;
  `color::FilterPreset` itself). So the notes are written from the CHANGELOG, as 0.2.6's
  and 0.2.7's were, and these three are not dropped because the seed omits them.
- **P10. The CHANGELOG.** `[Unreleased]` is 449 lines: `### Added` (11 entries), `### Changed`
  (13), `### Fixed` (10, including the three patches and PATCH-005). Entries name
  SPEC-091 to 100, 108 to 112, 114 to 121, 123, PATCH-005 to 008 and SPEC-096.
- **P11. Targets.** `wasm32-unknown-unknown` is installed locally, so the packaged-crate
  wasm lane runs without a download.

## Release Scope

### Decided for 0.3.0 (design, 2026-12-08)

- **Version / tag:** `0.3.0`, annotated tag `v0.3.0`, a **minor over 0.2.7** in Cargo's
  0.x sense: a caller on `irradiance = "0.2"` does not receive it with `cargo update`. That
  is the point (STAGE-044 Open Question 3): decoded pixels change for some inputs
  (`DEVELOP_VERSION` 8 to 9), new refusals reach inputs that were `Ok`, and three
  `scratch_len` values shrink, so a caller holding a stored length gets
  `DevelopScratchWrongLength`. The public API is additions only (P2).
- **The semver gate: additions only, offline.** `just semver-check-offline` (default
  features, then `--all-features`) against the cached 0.2.7 (P1), after the bump. The gate
  is "no semver update required" in both summaries: every check passes. **Any failing
  check stops the build for the maintainer**, even though a minor would permit it:
  0.3.0 uses none of the room a minor allows. Never `just semver-check` (it resolves its
  baseline from crates.io).
- **No seal batch.** `#[non_exhaustive]` on `Compression` and the variant-level seals on
  `Error` (the draft in `docs/rust-ecosystem-and-semver-decisions.md` §2.2) stay out.
- **PROJ-006 only.** No PROJ-007 or PROJ-008 code ships. SPEC-102's build PR is held,
  unmerged, until `v0.3.0` is tagged; the maintainer sequences it, as PR 343 was held for
  `v0.2.7`.
- **`Cargo.toml`: the version line only.** P3 shows no other manifest change since
  `v0.2.7`, and none is needed: the new surface is in the default build, which docs.rs
  documents; `features = ["write"]` stays so the writer stays documented. `[dependencies]`
  stays empty; `rust-version` stays `1.90`.
- **No output bit changes in the prep.** `DEVELOP_VERSION` stays `"9"` and
  `MONO_MIX_VERSION` stays `"1"`. A defect found in prep is reported in the handback, not
  fixed (STAGE-044, explicitly does not).
- **What's included:** `[Unreleased]` promoted to `[0.3.0]`, README wording for the new
  surface, and the spec's Release Notes.
- **Delivery shape:** library plus a crates.io source package; no binary (`irr` stays
  behind its dev feature; `library-not-application`).

### Every input whose result changes since `v0.2.7` (the design's list)

From P3, P9 and the `[Unreleased]` entries. The build re-derives it from
`git diff v0.2.7 <candidate> -- src/` (every new `Err(` path, every changed check order,
every `scratch_len` arm) and reconciles; a difference is a finding, recorded in the
internal record and fixed in the CHANGELOG and notes, never in `src/`.

- **Decoded pixels change (`DEVELOP_VERSION` `"8"` to `"9"`, STAGE-042's one bump):**
  - a lossless-JPEG restart interval's first row predicts from the left (SPEC-115, `DEC-096`);
  - an uncompressed sub-byte row starts on a byte, per TIFF 6.0 (SPEC-116);
  - a pre-1.1 DNG's lossless-JPEG category-16 difference reads its 16 extra bits (SPEC-117).
- **The Leica opcode work (STAGE-034) changes no output a 0.2.7 caller got.** Its
  CHANGELOG says no file that developed before changes output: the colour entries stop
  refusing files with a mandatory `FixBadPixelsConstant` or `WarpRectilinear` (SPEC-098,
  SPEC-100) and apply them; the CA step (SPEC-099) and the optional-warp rule (`N = 3`
  applied, `N` 2 or 4 and up refused) act on the sensor-geometry planes and the developed
  mix, both new since 0.2.7; SPEC-108 threads a mandatory warp that was refused. The build
  confirms each against 0.2.7's code, entry by entry: an entry that existed in 0.2.7 and
  now gives a different `Ok` output or a different error is a changed input.
- **Refused before, accepted now:** a lossless-JPEG precision below `BitsPerSample`
  (SPEC-097); the Leica Q2, Q3 and SL3 on the colour entries, and any file with a mandatory
  `FixBadPixelsConstant` or `WarpRectilinear` (SPEC-098, SPEC-100); a lossless-JPEG
  strip whose frame codes the same sample count in another shape (SPEC-119); a sub-byte
  strip refused with a false `PackedSizeMismatch` (SPEC-116).
- **Accepted before, refused now (new refusals):** a restart interval that is not whole
  rows, `LjpegRestartIntervalNotWholeRows`, including `mcus_per_row: 0`, which returned
  an empty `Ok` (SPEC-115); a reshaped lossless-JPEG tile,
  `LjpegReshapedTileUnsupported` (SPEC-119, `DEC-100`), where a 0.2.7 caller got
  `LjpegPlaneShapeMismatch` (`Corrupt`), so a match on the old variant for tiles must add
  the new one; two writer inputs that wrote before, at every framing: a malformed opcode
  list (`InvalidWriteInput(MalformedOpcodeList)`) and a mandatory opcode newer than
  1.7.1.0 (`UnsupportedOpcodeVersion`) (SPEC-118). Warp refusals such as
  `UnsupportedWarpTangentialTerms` and `UnsupportedWarpFold` land on files 0.2.7 already
  refused or on new entries; the build classifies each.
- **Refused before with a different error, or at a different check:** the Q2 Monochrom on
  the colour entries is still refused, now at the CFA check (SPEC-098/099); SPEC-116's
  continuous form keeps `PackedSizeMismatch` with a new message. The build lists every
  such reordering.
- **The writer's output changes:** `DNGBackwardVersion` and `DNGVersion` now cover every
  mandatory opcode written (SPEC-118). No sample changes.
- **Every `scratch_len` that changes, measured against 0.2.7's released surface.** The
  design checked the cached 0.2.7 source: its only `scratch_len` is the mono develop's
  (`develop::scratch_len`, for `develop_with_scratch_into`), and `DevelopOptions` has no
  `mono_mix` there. So:
  - **a break for a 0.2.7 caller (shrinks):** the mono develop with a lens warp, SPEC-120
    (`DEC-101`): with `FixBadPixelsConstant` and a warp it is `P` instead of `P + A`, with
    a warp alone `A` instead of `2A`. A caller that stored a 0.2.x length gets
    `DevelopScratchWrongLength`;
  - **not a break for a 0.2.7 caller:** SPEC-111's and SPEC-112's shrinks, and the
    CA-ring growth SPEC-099/100 added, all change `scratch_len` **with `mono_mix`**, the
    developed mix, which SPEC-093 added after 0.2.7. No published caller can hold one of
    those lengths. STAGE-044's success criteria list SPEC-111 and SPEC-112 as shrinks a
    caller sees; the design corrects that (Open Question 1). The notes say the developed
    mix sizes its scratch with `scratch_len` and is checked exactly; the internal record
    lists SPEC-111, 112 and the ring with why each is not a break;
  - **new:** `scratch_len_threaded` for the threaded forms (SPEC-121, `DEC-102`).
  The build re-checks every `scratch_len` arm on the candidate against 0.2.7's code; any
  other change to a length 0.2.7 returned is a break the notes name.
- **Unchanged and said so:** `Error` stays 40 bytes (P8); `ErrorKind` is checked by the
  build for new variants; output for every held file not named above is unchanged (the
  build proves one with the cross-version consumer, step 6).
- **New API (additions):** the linear-sRGB plane and its row forms; `mono_mix_plane_into`,
  `mono_mix_plane_rows_into`, `mono_mix_row` and the `MONO_MIX_*` constants; the developed
  mix; `opcode::sensor_geometry_warp`, `SensorGeometryWarp`, `PlaneWarp`,
  `DevelopPath::SensorGeometry`; the `_threaded` develops and `scratch_len_threaded`;
  `color::FilterPreset` with `ALL`, `name` and `weights`; the new `Error` variants
  (`InvalidRowRange`, `InvalidMixWeights`, `MonoBufferWrongLength`, `MixRowOutOfRange`,
  `UnsupportedWarpFold`, `LjpegRestartIntervalNotWholeRows`,
  `LjpegReshapedTileUnsupported`, and any the reconciliation adds). The build lists them
  from the diff; the `__fuzz_*` items are `#[doc(hidden)]` behind `fuzzing` and are not
  named.

## Build work (Phase 1: reversible prep, the implementer's cycle)

One CI-gated PR, fully revertible, on branch `release/0.3.0-prep` cut from `origin/main`
after this design merges. The implementer never tags, publishes or downloads, and never
runs `cargo publish` (the dry run contacts crates.io; it moves to Phase 2). A defect found
in prep is reported in the handback, not fixed.

1. **The cut point and the PROJ-007 guard.** On the candidate, re-run P3 and P4:
   - `git diff --stat v0.2.7 <candidate> -- src Cargo.toml`, and
     `git log --format='%h %s' v0.2.7..<candidate> -- src Cargo.toml`: every commit must be
     PROJ-006's (the list in P3, plus nothing else). Any commit from PROJ-007, PROJ-008 or
     another project, or any new `src/` file, **stops the build with `[?]`** for the
     maintainer; do not re-scope.
   - `git diff v0.2.7 <candidate> -- src | grep -nE 'SPEC-10[2-6]|DEC-090|PROJ-007'` is
     empty, and `src/dng/` holds only `mod.rs` and `write.rs`.
2. **The changed-input reconciliation.** Re-derive the list above from the diff and the
   CHANGELOG, class by class; check each `Fixed` and `Changed` entry against the code it
   names (STAGE-044's risk: 0.2.6's cold verify added three). Re-measure
   `size_of::<Error>()` on the cached 0.2.7 and on the candidate, with and without
   `write`. List `ErrorKind`'s variants at both. Record it all in the internal record.
3. **Manifest:** `version = "0.3.0"`. No other line. `git diff v0.2.7 <candidate> --
   Cargo.toml` is then the version line only.
4. **The semver check:** `just semver-check-offline` after the bump; record the tool
   version and both summaries verbatim. Additions only, or stop.
5. **CHANGELOG** (Keep a Changelog): promote `[Unreleased]` to `## [0.3.0] - <date>` with a
   lead paragraph that says what 0.3.0 is and why it is a minor, and add a fresh empty
   `## [Unreleased]`. Correct what step 2 contradicts. Keep the entries' provenance
   (SPEC ids); the notes drop them.
6. **The packaged crate, as a consumer builds it.** In the scratchpad, from a clean detached
   worktree of the bump commit:
   - `cargo package --offline` (packages and verifies by building, no network); unpack the
     `.crate` into its own directory; record `.cargo_vcs_info.json`'s `git.sha1` and the
     packaged manifest's version, `rust-version`, features and docs.rs table;
   - in the unpacked `irradiance-0.3.0`, the **`write` lanes**: `cargo build` (default),
     `cargo build --features write`, `cargo build --no-default-features`, and
     `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --features write` (what docs.rs runs);
   - the **wasm32 lane**: `cargo build --target wasm32-unknown-unknown` and again with
     `--features write`, in the unpacked package, plus `just wasm-check` on the candidate
     tree (SPEC-096's gate);
   - **a consumer crate** on the unpacked path, release build, CC0 files only (the Leica
     M10 `LEICA-M10/f5381888.dng` and Q2 `LEICA-Q2/L1000750.DNG`, as SPEC-124's tier-B tests
     use): for each file, the mono mixer at sensor geometry with every
     `FilterPreset::ALL` entry, the developed mix with one preset, and the threaded
     developed mix at 1 and 4 threads, which must be byte-equal; assert
     `DEVELOP_VERSION == "9"` and `MONO_MIX_VERSION == "1"`; record dimensions and FNV-1a
     digests in the internal record (CC0 files, so recordable). A second run gives the same
     digests;
   - **the cross-version check:** the same consumer's mono develop of the K-3 III
     Monochrome (`K3III.DNG`, an input the list above does not touch), built once against
     the cached 0.2.7 source and once against the unpacked 0.3.0 (two scratch crates; Cargo
     will not link both): equal digests. Record them;
   - the consumer without `features = ["write"]` must fail to compile a use of
     `irradiance::dng`.
7. **The -PB check on what ships.** 
   - `cargo package --list --offline` on the bump commit, diffed with `v0.2.7`'s: P6's 22
     paths, no new path. A new path is a finding.
   - `just pb-guard` on the candidate with `IRRADIANCE_CORPUS_DIR` set (both checks run):
     0 findings.
   - The unpacked package: copy it to a scratch directory, `git init -q && git add -A`
     there, and run `python3 scripts/pb-guard.py --root <that copy>` with the local pin
     file: 0 findings in both checks. Record the counts only; never quote a pin value.
   - `src/warp.rs`'s `leica_geometries()` in the package holds the CC0 Q2's and the
     synthetic set only (PATCH-008).
8. **Release notes:** run `just release-notes PROJ-006` (P9), then write `## Release Notes`
   below from the final CHANGELOG in 0.2.7's shape: Headline, Added, Behaviour changes,
   Breaking / action required, Known limitations, then the internal record. The notes:
   - name every class in the list above, with a line for each changed input, each new
     refusal and **every `scratch_len` that changes against 0.2.7** (SPEC-120's shrink,
     and any the reconciliation adds), with the developed mix's sizing rule, and say "ask
     `scratch_len` on every call". If the maintainer answers Open Question 1 (b), the
     notes also name SPEC-111's and SPEC-112's;
   - say `DEVELOP_VERSION` is `"9"` (it was `"8"` in 0.2.7) and `MONO_MIX_VERSION` is `"1"`
     (new), and what each version string is for;
   - cover STAGE-031, 034, 041, 042, 043 and the patches that a user can see (PATCH-008's
     repository change is internal: one line at most);
   - say the five presets are frozen (`DEC-103`) and that a negative-weight preset is a
     possible later addition, not a change to the five;
   - quote no digest, pin, coefficient, scratch length or other value measured on a -PB
     file. A timing or memory figure uses a CC0 file's or a generic "60 MP frame";
   - carry 0.2.7's known limitations, updated where this release lifts one (the colour
     develop now runs the Leica opcodes, for example), plus the reshaped-tile refusal and
     the mixer's non-negative weights.
9. **README and crate docs:** wording for the new surface (the mixer, the developed mix,
   the threaded develop, `FilterPreset`); no API claims the code does not back.
   `cargo test --doc --all-features` and `just doc-check`.
10. **Evidence on the candidate SHA** with `IRRADIANCE_CORPUS_DIR` set (and
    `IRRADIANCE_DNG_VALIDATE` for the writer lanes): `just test` bare, in the background
    with one blocking wait; every held file present and every pin held (the local pin file
    present). Not re-run by design: the SDK colour and stage-2 lanes and the timing
    examples, whose figures each stage recorded; the notes cite those.
11. **Package guards and gates.** `just package-targets-check`, `just deny`,
    `just deny-fuzz`, `cargo package --offline`. Fill the Release Pre-Flight below
    (`[now]` / `[cut]` / `N/A`) with SPEC-095's filled pre-flight as the model, then every
    gate: `just test`, `lint-ci`, `lint-no-allow`, `lint-fuzz`, `lint-fuzz-red-proof`,
    `fmt-check`, `validate`, `doc-check`, `deny`, `deny-fuzz`, `msrv`, `cost-audit`,
    `gate-audit`, `name-length-check`, `decisions-index --check`,
    `semver-check-offline`, `package-targets-check`, `wasm-check`, `pb-guard`.

## Cold verify (the second delegated cycle)

A fresh session that did not build the prep reviews the prep PR before the maintainer
tags (HANDOFF minted at verify). It re-runs, on the PR head, steps 1, 4, 6 (the write and
wasm lanes and the consumer, from its own `cargo package --offline`), 7 and the
reconciliation's spot checks: at least one changed input per class, read in the code, and
every `scratch_len` line against the code that computes it. It checks the notes against
the CHANGELOG and the reconciled list line by line, and that nothing -PB-derived is quoted.
Verdict: approved, punch list or rejected.

## Release Notes

*Outward-facing, written for whoever uses the crate. `just release-notes PROJ-006` was run
at build: it prints 22 notes from 25 shipped specs, with no outcome for SPEC-118, SPEC-119
and SPEC-123 (as at design, P9). As for 0.2.6 and 0.2.7, these notes are written from the
final CHANGELOG instead, with SPEC ids dropped, and checked line by line against the
reconciled changed-input list in the internal record. No figure here was measured on an
unlicensed sample file. The GitHub release text for `v0.3.0` is this section, down to the
internal record.*

**Headline:** irradiance can now develop a colour Bayer DNG to monochrome. The developed
mix runs the monochrome develop (lens warp, framing, orientation) over a colour file mixed
to one channel with your linear-sRGB weights or one of five frozen filter presets, and the
same mixed plane is available at sensor geometry for an app that warps and crops on its
GPU. The colour entries now apply the Leica colour opcodes, so the Leica Q2, Q3, SL3, M10
and M11 colour files develop where 0.2.7 refused them. A threaded develop runs every
develop over row bands with output bit-identical to the single-thread develop. Same input,
same bytes; `develop_with_scratch_into` still allocates nothing; no new dependency.

**A minor release.** The public API is additions only, but some results change: decoded
pixels change for three rare inputs (`DEVELOP_VERSION` goes from `"8"` to `"9"`), some
inputs that 0.2.7 read, developed or wrote are now refused, and the mono develop's
`scratch_len` with a lens warp shrinks. A caller on `irradiance = "0.2"` does not receive
0.3.0 with `cargo update`; move to `irradiance = "0.3"` (with `features = ["write"]` for
the writer) after reading "Breaking / action required".

**Added**
- **The mono mixer at sensor geometry** (`irradiance::color`). `mono_mix_plane_into`
  mixes a colour Bayer DNG to a monochrome `u16` plane of the full `width × height`, with
  three non-negative `Rational` weights summing to exactly one; `mono_mix_plane_rows_into`
  writes a row band bit-identical to it; `mono_mix_row` returns the fixed-point row the
  planes apply. Each pixel is exact integer arithmetic on the demosaiced camera triple, and
  highlights stay monotone through clipping. Constants: `MONO_MIX_ROW_FRACTION_BITS`,
  `MONO_MIX_FADE_START`, `MONO_MIX_FADE_WIDTH_BITS`, `MONO_MIX_BLACK`, `MONO_MIX_WHITE`
  and `MONO_MIX_VERSION`.
- **The developed mix.** A new `DevelopOptions::mono_mix: Option<[Rational; 3]>` (default
  `None`, the mono develop exactly) makes `develop_with_into`,
  `develop_with_scratch_into`, `output_dimensions_with` and `scratch_len` develop a
  colour Bayer DNG to monochrome: the mono develop's warp, framing and orientation over
  `mono_mix_plane_into`'s plane, bit for bit. It sizes its caller scratch with
  `scratch_len`, which `develop_with_scratch_into` checks exactly; ask for it on every
  call. `warp_alpha` dials back lens distortion only. `opcode::DevelopPath::MonoMix` names its opcodes.
- **Five filter presets,** `color::FilterPreset` (`Yellow`, `Green`, `Orange`, `Red`,
  `Ortho`), with `weights()`, `name()` and `ALL`. Each is an approximation of a filter
  look derived by a stated rule from the BT.709 luminance row, not a real filter's
  response. **Their weights are frozen:** a preset never changes once published, and a
  correction would be a new variant. A preset with negative weights is a possible later
  addition, not a change to these five.
- **The white-balanced linear-sRGB plane at sensor geometry**: `srgb_linear_plane_into`
  (`u16`), `srgb_linear_plane_f32_into` (unclamped `f32`) and their row-range forms
  `srgb_linear_plane_rows_into` and `srgb_linear_plane_rows_f32_into`, the whole plane
  with no crop, orientation or warp.
- **Lateral chromatic-aberration correction.** On a three-plane `WarpRectilinear` whose
  red or blue set differs from green's, the sensor-geometry planes, the colour develop and
  the developed mix resample red and blue to green's geometry before the colour matrix.
  `opcode::sensor_geometry_warp` returns a `SensorGeometryWarp`: `consumer()` is the one
  warp an app applies to the sensor-geometry planes, `sets()` lists each `PlaneWarp`,
  `is_per_plane()` says whether red and blue are resampled.
  `opcode::DevelopPath::SensorGeometry` names those planes' opcodes.
- **The threaded develop**: `develop::develop_with_into_threaded`,
  `develop_with_scratch_into_threaded` and `scratch_len_threaded`, the thread count last,
  for every `DevelopOptions`. You choose the thread count (`0` and `1` run on the calling
  thread); threads are scoped to the call, with no pool; the output is bit-identical to
  `develop_with_into`'s at every count; the scratch length comes from
  `scratch_len_threaded` and is checked exactly.
- **New `Error` variants**, on the `#[non_exhaustive]` enum: `InvalidRowRange`,
  `InvalidMixWeights` and `MonoBufferWrongLength` (`CallerError`); `MixRowOutOfRange`,
  `UnsupportedWarpFold` and `LjpegReshapedTileUnsupported` (`Unsupported`);
  `LjpegRestartIntervalNotWholeRows` (`Corrupt`). `ErrorKind` gains no variant, and
  `Error` stays 40 bytes.
- **The version strings.** `DEVELOP_VERSION` is `"9"` (it was `"8"` in 0.2.7): it names
  the develop's output, so a cache of developed images keyed on it is invalidated across
  this upgrade, which changes pixels for the inputs under "Behaviour changes". `MONO_MIX_VERSION` is
  `"1"` and new: it versions the mixer's output (the mixed plane and the developed mix), so
  a cache of mixed output keys on both strings.
- **CI builds the library for `wasm32-unknown-unknown`**, with default features and with
  `write`, on every change. No library change.

**Behaviour changes**
- **Decoded pixels change** (`DEVELOP_VERSION` `"8"` to `"9"`), for inputs no held file
  is:
  - a lossless-JPEG plane with a nonzero restart interval and a predictor from 2 to 7: the
    first row of each restart interval now predicts from the left, as T.81 says;
  - an uncompressed 12- or 14-bit strip whose rows are not whole bytes: each row now
    starts on a byte, as TIFF 6.0 says (a 14-bit plane whose width is one more than a
    multiple of 4, in strips of 2 or 3 rows, decoded silently wrong before);
  - a lossless-JPEG plane in a DNG older than 1.1 whose Huffman table codes category 16:
    the 16 extra bits Adobe's early encoder wrote are now read, as Adobe's SDK reads them.
- **The colour develop applies `OpcodeList1`'s first `FixBadPixelsConstant`, whatever its
  flags.** On a colour file with an optional one, which 0.2.7 skipped,
  `develop_color_into`, `develop_color_f32_into` and their threaded forms now fix every
  photosite equal to its constant, so their output changes there. No held file carries
  one. Between 0.2.7 and 0.3.0 this sits under the same `DEVELOP_VERSION` change.
- **Refused before, accepted now:**
  - a lossless-JPEG precision below `BitsPerSample` (the Leica M10 and M11 colour files
    reach every colour entry);
  - on the colour entries, a mandatory `FixBadPixelsConstant` and a mandatory first
    `WarpRectilinear` with one or three coefficient sets (the Leica Q2, Q3 and SL3);
  - a lossless-JPEG strip whose frame holds the strip's sample count in another shape; it
    decodes in TIFF raster order;
  - a 12- or 14-bit uncompressed strip of two or more rows that are not whole bytes, which
    was refused with a false `PackedSizeMismatch`;
  - `opcode::check_required_processing` with `DevelopPath::Colour` accepts a mandatory
    first `FixBadPixelsConstant` in `OpcodeList1` and a mandatory first
    `WarpRectilinear` in `OpcodeList3`.
- **Refused with a different error:** on the colour entries, a monochrome file with a
  mandatory `FixBadPixelsConstant` or warp (the Leica Q2 Monochrom) is now
  `NotAColorFilterArray`, at the CFA check, where it was `UnsupportedRequiredOpcode`; a
  mandatory warp with other than one or three sets is `MalformedOpcodeParams`, and one
  with tangential terms `UnsupportedWarpTangentialTerms`, where both were
  `UnsupportedRequiredOpcode`. A packed strip whose size differs from the padded size
  keeps `PackedSizeMismatch`, whose `expected_bits` is now the padded size.
- **The writer's version tags:** `DNGBackwardVersion` and `DNGVersion` now cover every
  mandatory opcode written (a held Q2 Monochrom re-write says `DNGBackwardVersion`
  1.4.0.0). No written sample changes.
- **Faster and smaller, same bytes:** the warped colour develop threads and streams
  through row rings, no colour entry holds a full-size green plane (about 121 MB less
  peak memory on a 60 MP frame), the warp's per-plane constants are computed once per
  call, and the mono develop with a lens warp no longer holds a second full-frame buffer.
- `plane::units` yields row bands for every uncompressed strip, including those whose rows
  are not whole bytes.

**Breaking / action required**
- **The version.** 0.3.0 is a minor over 0.2.7 in Cargo's 0.x sense: change your
  requirement to `"0.3"`. `cargo semver-checks` against 0.2.7 requires no update, with and
  without all features: every public change is an addition.
- **Invalidate caches keyed on `DEVELOP_VERSION`** (`"9"` now): the decoded-pixel
  changes and the colour bad-pixel fix above can change a developed image.
- **`scratch_len` shrinks for the mono develop with a lens warp.** With
  `FixBadPixelsConstant` and a warp it is the raw plane `P` instead of `P + A`
  (`A` = the `ActiveArea`'s samples); with a warp alone it is `A` instead of `2A`.
  `develop_with_scratch_into` checks the length exactly, so a caller that stored a 0.2.x
  length gets `DevelopScratchWrongLength`. **Ask `scratch_len` on every call** (and
  `scratch_len_threaded` for the threaded forms). No other length 0.2.7 returned changes;
  the developed mix's lengths are new.
- **New refusals of inputs 0.2.7 accepted:**
  - a lossless-JPEG restart interval that is not a whole number of rows:
    `LjpegRestartIntervalNotWholeRows` (`Corrupt`), at header parse, including a
    zero-width frame with a restart interval, which returned an empty `Ok`;
  - on the colour develop, a malformed optional `FixBadPixelsConstant`, `GainMap` or
    `WarpRectilinear` anywhere in `OpcodeList1`, which 0.2.7 skipped unparsed:
    `MalformedOpcodeParams` with that opcode's `id` (4, 9 or 1); a malformed mandatory
    first `FixBadPixelsConstant` is now `MalformedOpcodeParams` too, where it was
    `UnsupportedRequiredOpcode`;
  - the writer: a malformed opcode list (`InvalidWriteInput(MalformedOpcodeList)`) and a
    mandatory opcode declaring a version newer than 1.7.1.0 (`UnsupportedOpcodeVersion`),
    at every framing, `FullSensor` included.
- **A reshaped lossless-JPEG tile** (a tile frame with the tile's sample count in another
  shape) is now `LjpegReshapedTileUnsupported` (`Unsupported`), where 0.2.7 gave
  `LjpegPlaneShapeMismatch` (`Corrupt`). A match on the old variant for tiles must add the
  new one.

**Known limitations**
- **The mixer:** weights are three non-negative `Rational`s summing to one; negative
  weights are refused (`InvalidMixWeights`). The presets are approximations of filter
  looks, not measured filter responses.
- **The reader:**
  - no colour-accuracy claim yet: the SDK match is a transform check on probe values, not
    a measured colour error, and the ColorChecker ΔE2000 measurement is blocked on
    capturing the chart;
  - tags that change what the samples mean (`LinearizationTable`, a non-zero
    `BlackLevelDeltaH` or `BlackLevelDeltaV`, a `SampleFormat` other than 1, a
    `SubTileBlockSize` other than `[1, 1]`, an interleave factor other than 1) are
    refused, not applied;
  - a staggered CFA (SuperCCD-style `CFALayout` 2 to 9) or a non-RGB `CFAPlaneColor` is
    refused, not demosaiced;
  - a reshaped lossless-JPEG tile is refused (`LjpegReshapedTileUnsupported`), though
    valid DNG; a reshaped strip decodes;
  - an unknown `CalibrationIlluminant` code sends a dual-illuminant file to
    single-illuminant colour rather than refusing it;
  - the Pixel 7 Pro differs from the SDK by up to 2 codes before the `GainMap`, because
    irradiance rounds its fractional black to the nearest integer;
  - the colour develop now applies `FixBadPixelsConstant`, the `GainMap`s and a mandatory
    first `WarpRectilinear`, but takes no develop options and skips an optional warp;
    its bad-pixel fill uses same-colour neighbours from `CFAPattern`, not `BayerPhase`,
    which departs from Adobe's SDK for red and blue (on the held files every such
    photosite is outside the default crop);
  - the demosaic and colour-transform primitives still refuse a mandatory
    `FixBadPixelsConstant`;
  - a `GainMap` in `OpcodeList1` or `OpcodeList3` is recognised but not applied; a
    mandatory one is refused;
  - a Compression 7 strip is one plane unit, so a single-scan lossless-JPEG file cannot be
    split.
- **The writer** (0.2.7's, unchanged but for the version tags and two refusals):
  monochrome `u16` planes only, uncompressed, one strip, little-endian; the preview and
  the EXIF block are yours to build; under a cutting framing `OpcodeList1` may hold only
  `FixBadPixelsConstant`; Lightroom Classic and Capture One have not been checked.

### Internal release record (not part of the GitHub release text)

- **The candidate (step 1).** Branch `release/0.3.0-prep`, cut from `origin/main` at
  `4cde67d` (the PR 495 design merge), established with `/usr/bin/git`. The version bump
  is `27f8347` (`27f8347b0612aae5d0d13f08b4517e8c76f75bb1`); the commits after it change
  only `CHANGELOG.md`, `README.md` and this project's records, so `src/` is byte-identical
  to `4cde67d` and to `f7fbe9e` (the design's probes). Every piece of evidence below ran on
  `27f8347` or its tree.
  - `git diff --stat v0.2.7 27f8347 -- src Cargo.toml`: 13 files, the design's 12 under
    `src/` (+14,984 / −2,963, all existing files) plus `Cargo.toml`'s version line.
  - `git log v0.2.7..27f8347 -- src Cargo.toml`: 34 commits, the design's 33 (SPEC-091 to
    093, 097 to 100, 108 to 112, 114 to 123, PATCH-006 to 008, every one PROJ-006's) plus
    the bump. No PROJ-007, PROJ-008 or other project's commit.
  - `git diff v0.2.7 27f8347 -- src | grep -nE 'SPEC-10[2-6]|DEC-090|PROJ-007'` is empty
    (exit 1); `src/dng/` holds only `mod.rs` and `write.rs`; no `src/` file is added or
    removed.
- **The changed-input reconciliation (step 2).** Re-derived from `git diff v0.2.7 27f8347
  -- src`, the cached 0.2.7 source and the CHANGELOG, class by class:
  - **`Error`:** 78 variants at 0.2.7, 85 now; the 7 added are exactly the design's
    (`InvalidRowRange`, `InvalidMixWeights`, `MonoBufferWrongLength`, `MixRowOutOfRange`,
    `UnsupportedWarpFold`, `LjpegRestartIntervalNotWholeRows`,
    `LjpegReshapedTileUnsupported`); none removed. `ErrorKind` is `Unsupported`, `Corrupt`,
    `CallerError` at both: no new variant. `size_of::<irradiance::Error>()` is 40 bytes,
    align 8, on the cached 0.2.7 and on the package of `27f8347`, each with default
    features and with `write` (four scratch binaries).
  - **New public items** (a `pub` item diff of the two `src/` trees, `src/bin/` left out):
    `color::{srgb_linear_plane_into, srgb_linear_plane_f32_into,
    srgb_linear_plane_rows_into, srgb_linear_plane_rows_f32_into, mono_mix_plane_into,
    mono_mix_plane_rows_into, mono_mix_row}`, the six `MONO_MIX_*` constants,
    `FilterPreset` with `ALL`, `weights`, `name`; `develop::{develop_with_into_threaded,
    develop_with_scratch_into_threaded, scratch_len_threaded}`;
    `opcode::{sensor_geometry_warp, SensorGeometryWarp (consumer, sets, is_per_plane),
    PlaneWarp}`; the field `DevelopOptions::mono_mix` (the struct is `#[non_exhaustive]`
    at both); `DevelopPath::MonoMix` and `DevelopPath::SensorGeometry` (`#[non_exhaustive]`).
    The design's additions list did not name `DevelopPath::MonoMix`; the notes do. The
    hidden `__fuzz_warp_planes` is behind `fuzzing` and is not named. Nothing removed.
  - **`scratch_len`, against 0.2.7's code.** 0.2.7's only `scratch_len` is the mono
    develop's, `layout_len(plane, active, fix, warp)`: `(false, false)` 0, `(true, false)`
    `P`, `(false, true)` `2A`, `(true, true)` `P + A`. On `27f8347`, with `mono_mix: None`,
    the same function gives 0, `P`, `A`, `P`; `non_identity_warp` and
    `validate_warp_alpha` are byte-identical to 0.2.7's, and the `fix` lookup is the same
    call. So exactly SPEC-120's two arms change against a released length, as designed.
    `scratch_len` with `mono_mix` (SPEC-093, 099/100's ring, 111, 112) and
    `scratch_len_threaded` (SPEC-121) are new surface: per the maintainer's answer to Open
    Question 1, the notes call only SPEC-120's a break and the CHANGELOG's SPEC-111 and
    SPEC-112 entries now say no released version returned those lengths.
  - **Decoded pixels (`DEVELOP_VERSION` `"8"` to `"9"`):** SPEC-115, 116, 117, as
    designed; each entry read against `src/ljpeg.rs` and `src/plane.rs` (the restart
    predictor, the per-row padding, the pre-1.1 category-16 read) and the `"9"` paragraph
    of `DEVELOP_VERSION`'s rustdoc.
  - **Corrected: one changed input the design and the CHANGELOG missed.** 0.2.7's
    `DevelopPath::Colour` applied nothing from `OpcodeList1` (`check_list` skips an
    optional opcode without parsing it), and 0.2.7's `src/color.rs` never calls
    `parse_fix_bad_pixels_constant`. On `27f8347` every colour entry resolves
    `OpcodeList1`'s first `FixBadPixelsConstant` whatever its flags
    (`resolve_colour_bad_pixels`, six call sites). So for `develop_color_into`,
    `develop_color_f32_into` and their threaded forms, which existed in 0.2.7:
    - an **optional** first `FixBadPixelsConstant` is now applied: output changes where a
      photosite inside the `ActiveArea` equals `Constant` (a decoded-output change the
      CHANGELOG's SPEC-098 and SPEC-100 entries said did not happen to any file that
      developed before);
    - a **malformed** optional first one is now `MalformedOpcodeParams { id: 4, .. }`
      where 0.2.7 developed the file (a new refusal). *Widened at the cold verify
      (HANDOFF-256):* `parse_fix_bad_pixels_constant` walks the whole list and parses
      the parameters of every `FixBadPixelsConstant`, `GainMap` and `WarpRectilinear`,
      so a malformed optional one of any of the three, at any position, is now
      `MalformedOpcodeParams` with its own `id` (4, 9 or 1). The verify proved it on the
      Nikon D300S with an injected `OpcodeList1`: 0.2.7 developed every optional case
      (a valid constant; a malformed `FixBadPixelsConstant`, `GainMap` or
      `WarpRectilinear`; a malformed second `FixBadPixelsConstant`) to the unmodified
      output and refused a malformed mandatory `FixBadPixelsConstant` as
      `UnsupportedRequiredOpcode`; 0.3.0 applied the valid constant and returned
      `MalformedOpcodeParams` for every malformed case. The CHANGELOG correction and
      the notes now say so.
    No held file has either (SPEC-098's corpus scan: `OpcodeList1` only on three Leica
    colour files and the Q2 Monochrom, each mandatory), and `just test` is green. Fixed in
    the CHANGELOG (a release correction on SPEC-098's entry and a qualifier on SPEC-100's)
    and in the notes. `src/` is untouched; see the handback for the `DEVELOP_VERSION`
    rustdoc gap this leaves.
  - **Corrected: a public primitive's result.** `opcode::check_required_processing` with
    `DevelopPath::Colour` now returns `Ok` for a mandatory first `FixBadPixelsConstant` in
    `OpcodeList1` (SPEC-098) and a mandatory first `WarpRectilinear` in `OpcodeList3`
    (SPEC-100), both `UnsupportedRequiredOpcode` at 0.2.7 (the `applied()` table's diff).
    Named in the CHANGELOG correction and the notes.
  - **Refused with a different error:** the Q2 Monochrom on the colour entries
    (`NotAColorFilterArray`, at the CFA check); a mandatory colour warp with `N` other than
    1 or 3 (`MalformedOpcodeParams`) or with tangential terms
    (`UnsupportedWarpTangentialTerms`), both `UnsupportedRequiredOpcode` at 0.2.7;
    SPEC-116's `PackedSizeMismatch` keeps its variant with the padded `expected_bits` and a
    new message; SPEC-119's tile, `LjpegReshapedTileUnsupported` where it was
    `LjpegPlaneShapeMismatch`. `UnsupportedWarpFold` and the six sensor-geometry entries'
    new `MalformedOpcodeParams` cases land on entries new since 0.2.7 or on a colour file
    0.2.7 refused at its mandatory warp.
  - **Changes on entries new since 0.2.7 are not changed inputs.** SPEC-099's and
    SPEC-100's changes to the sensor-geometry planes and the developed mix, and SPEC-111
    and SPEC-112's, act on `srgb_linear_plane_*`, `mono_mix_plane_*` and `mono_mix`, none
    in 0.2.7. They are described as new surface.
  - **Unchanged and confirmed:** `src/ifd.rs`, `src/write_types.rs` and `src/bin/irr.rs`
    change only comments and docs; the K-3 III Monochrome's mono develop is equal across
    versions (step 6).
- **Semver (step 4).** `cargo-semver-checks 0.51.0`. `just semver-check-offline` on
  `27f8347` (baseline: the cached 0.2.7) exits 0, verbatim both times:

  ```
  Checking irradiance v0.2.7 -> v0.3.0 (major change)
   Checked [   0.000s] 0 checks: 0 pass, 260 skip
   Summary no semver update required
  ```

  **That is vacuous:** the tool reads 0.2.7 to 0.3.0 as a major bump in Cargo's 0.x sense
  and skips every check. So the same command was run with the tool's own
  `--release-type minor` (still offline, `CARGO_NET_OFFLINE=true`, the same
  `--baseline-root`), default features and then `--all-features`, verbatim:

  ```
  Checking irradiance v0.2.7 -> v0.3.0 (assume minor change)
   Checked [   0.013s] 202 checks: 202 pass, 58 skip
   Summary no semver update required
  ```

  ```
  Checking irradiance v0.2.7 -> v0.3.0 (assume minor change)
   Checked [   0.009s] 202 checks: 202 pass, 58 skip
   Summary no semver update required
  ```

  Additions only: P2's result holds after the bump. The recipe gap is a handback finding.
- **The packaged crate, as a consumer builds it (step 6).** In the build's scratchpad, from
  a clean detached worktree of `27f8347` (`git status --short` empty):
  - `cargo package --offline` (no `--allow-dirty`): `Packaged 22 files, 2.4MiB (541.6KiB
    compressed)`, verified, exit 0; 75 "ignoring example/test … not included" warnings and
    no other. The unpacked `.cargo_vcs_info.json` carries `git.sha1`
    `27f8347b0612aae5d0d13f08b4517e8c76f75bb1`; the packaged manifest has `version =
    "0.3.0"`, `rust-version = "1.90"`, features `fuzzing`, `irr`, `test-fixtures`, `write`
    (all empty), an empty `[dependencies]`, dev-dependencies `ssimulacra2` and `toml` only,
    and `[package.metadata.docs.rs] features = ["write"]`.
  - In the unpacked `irradiance-0.3.0` (Homebrew cargo 1.99.1): `cargo build`, `cargo
    build --features write`, `cargo build --no-default-features` and
    `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --features write` each exit 0 with no
    warning; the docs include `irradiance/color/enum.FilterPreset.html` and
    `irradiance/dng/write/`.
  - wasm32 (rustup nightly cargo 1.99.0, which carries the target; Homebrew's has no
    wasm32 std): `cargo build --target wasm32-unknown-unknown` and again with `--features
    write` in the unpacked package, both exit 0; `just wasm-check` on the tree: "2 feature
    surfaces (default, write) built for wasm32-unknown-unknown".
  - A scratch consumer crate on `irradiance = { path = <unpacked>, features = ["write"] }`,
    release build, CC0 files only. It asserts `DEVELOP_VERSION == "9"` and
    `MONO_MIX_VERSION == "1"`; for each file it runs `mono_mix_plane_into` with every
    `FilterPreset::ALL` entry, then the developed mix with `Red` through
    `develop_with_into` and `develop_with_into_threaded` at 1 and 4 threads, and asserts
    all three byte-equal. FNV-1a 64 over the `u16` samples, little-endian:
    - Leica M10 `LEICA-M10/f5381888.dng`, plane 5984×3992: Yellow `6efb197d0068edb5`,
      Green `e48afc7852cf4f0c`, Orange `e3180c2f0d975f77`, Red `45c826f36e104011`, Ortho
      `7e2ae1904f3b5cb1`; developed mix (Red) 5976×3984 `fcd44254cc95827d`, threaded 1 =
      threaded 4 = single-thread.
    - Leica Q2 `LEICA-Q2/L1000750.DNG`, plane 8424×5632: Yellow `cad695aa8a2dbe9a`, Green
      `2e071109b3b2750e`, Orange `afe307d7c2b13e1a`, Red `fb1854bada1d76db`, Ortho
      `cd272af33fea835c`; developed mix (Red) 8368×5584 `1c4ac62065402c6c`, threaded 1 =
      threaded 4 = single-thread.

    A second run of the same binary printed byte-identical output.
  - **Cross-version:** the K-3 III Monochrome `PENTAX-K3III-MONO/K3III.DNG` through
    `develop_into`, in two scratch crates (one on the cached 0.2.7 source, one on the
    unpacked 0.3.0): 6192×4128, FNV-1a `ab4b018e2b8cc1cd` on both (`DEVELOP_VERSION` `8`
    and `9`). It is also the digest 0.2.7's cut record measured on crates.io 0.2.6 and
    0.2.7.
  - The same kind of consumer without `features = ["write"]`, naming
    `irradiance::dng::write::EXIF_BLOCK_BASE`, fails: `error[E0433]: cannot find `dng` in
    `irradiance``, "the item is gated behind the `write` feature".
- **The -PB check on what ships (step 7).**
  - `cargo package --list --offline` on clean detached worktrees of `v0.2.7` and
    `27f8347`: 22 paths each, none added or removed (P6's list).
  - `just pb-guard` on the tree with `IRRADIANCE_CORPUS_DIR` set: check 1 over 389 tracked
    files, 0 findings; check 2 compared the local pin file's 84 values, 0 findings.
  - The unpacked package copied to a scratch directory, `git init -q && git add -A`, then
    `python3 scripts/pb-guard.py --root <copy>` with the pin file: check 1 over 16 tracked
    files, 0 findings; check 2, 84 values, 0 findings; "pb-guard: clean".
  - The packaged `src/warp.rs`'s `leica_geometries()` holds two sets, "Q2" (the CC0 Q2's)
    and "synthetic 60 MP": no Q3 or SL3 set.
- **Release notes against the reconciled list (step 8).** `just release-notes PROJ-006`:
  22 notes from 25 shipped specs, none for SPEC-118, 119, 123 (P9); the notes are written
  from the CHANGELOG. Each class above has a line: the three decoded-pixel changes, the
  colour bad-pixel fix, every refused-now-accepted input, every new refusal (the restart
  interval, the colour bad-pixel malformed case, the two writer inputs), every reordered
  error, the reshaped tile, the writer's tags, SPEC-120's `scratch_len` shrink with "ask
  `scratch_len` on every call", the developed mix's sizing rule, both version strings, the
  frozen presets and the negative-weight note. The notes quote no value measured on a -PB
  file: their only figures are the CHANGELOG's generic "60 MP frame" memory figure and
  dimensions-free version numbers. The CHANGELOG keeps its -PB prose figures, per the
  answer to Open Question 2.
- **Not re-run, by design (step 10):** the SDK colour, stage-2 and stage-3 lanes (each
  printed SKIP in `just test`) and the timing examples; their figures are the stages'.

## Release cut is two-phase

A release session **cannot finish in one pass** — the irreversible tag/publish is
gated by a human/coordinator. Structure it so the reversible work lands first:
- **Phase 1 — reversible prep (CI-gated PR):** CHANGELOG entry, version bump
  (`just next-version`), stage-backlog tick. Fully revertable — land it as a
  normal PR.
- **Phase 2 — irreversible cut (human/coordinator-gated):** create the tag and
  publish to each channel, only after Phase 1 merges. The spec ships
  **"prep-complete, cut-deferred."** Before tagging, confirm the checked-out tree
  is the merged Phase-1 commit: the version in the manifest is the new one. A tag
  cut on the commit before the merge points at the old version (irradiance 0.2.4's
  first attempt).
  Make the tag annotated (`git tag -a`), then confirm `git cat-file -t <tag>` prints
  `tag` and, after the push, that `git ls-remote --tags origin '<tag>*'` shows a `^{}`
  line. A lightweight tag (irradiance 0.2.5's) still publishes, but `git describe`
  skips it.
  Tag and publish the Phase-1 merge commit **by its SHA**, not `main`'s tip: another
  PR can merge between the prep and the cut, and tagging the tip would ship it
  (irradiance 0.2.7, where PR 343 merged two minutes after the prep). For the same
  reason, any open PR that adds CHANGELOG entries must rebase them into the fresh
  `[Unreleased]` after the prep merges; otherwise git merges them cleanly under the
  released version's heading.


## Release Pre-Flight

**Delivery shape: library plus a crates.io source package; no binary.** Filled 2026-12-08
by the Phase-1 build (HANDOFF-255) on candidate `27f8347`
(`27f8347b0612aae5d0d13f08b4517e8c76f75bb1`, the version bump). The commits after it change
only `CHANGELOG.md`, `README.md` and project records; `src/` is byte-identical throughout.
- `[now]`: verified on the candidate in the build session.
- `[cut]`: verified by the maintainer at Phase 2.
- `N/A`: does not apply.

- [x] **1. Version / tag integrity & build provenance** — `[now]` done, `[cut]` done.
  - `[now]` ✔:
    - `Cargo.toml` says `version = "0.3.0"`; `git diff v0.2.7 27f8347 -- Cargo.toml` is
      that one line. `cargo package --offline` ran in a clean detached worktree of
      `27f8347` with no `--allow-dirty`: `Packaged 22 files, 2.4MiB (541.6KiB
      compressed)`, verified.
    - The packaged `.cargo_vcs_info.json` carries `git.sha1`
      `27f8347b0612aae5d0d13f08b4517e8c76f75bb1`, the candidate; the packaged manifest
      shows `rust-version = "1.90"` and the docs.rs table `features = ["write"]`.
    - `git ls-remote origin 'refs/tags/v0.3*'` is empty and no local `v0.3.0` tag exists;
      `v0.2.7` is annotated (tag object `2cc619b` on `a360b4f`).
    - `cargo publish --dry-run` was not run: per the maintainer's answer to Open
      Question 3 it is Phase 2 step 2.
  - `[cut]`: `cargo publish --dry-run` with no `--allow-dirty` on the prep's merge
    commit; `git tag -a v0.3.0 -m "irradiance 0.3.0" <merge SHA>`; `git cat-file -t
    v0.3.0` prints `tag`; `ls-remote` shows `refs/tags/v0.3.0` and its `^{}` line; the
    published `.crate`'s `.cargo_vcs_info.json` sha1 equals `git rev-parse
    v0.3.0^{commit}` (the merge commit, not `27f8347`, if the PR is squash-merged).
  - `[cut]` ✔ (2026-12-08, the ship session, read-only, after the maintainer's cut):
    `git cat-file -t v0.3.0` prints `tag`: annotated, tag object `cb46928`, message
    "irradiance 0.3.0", tagged 18:54:05 −08:00 (02:54:05Z on 2026-12-09), on `7ccb684`.
    `git ls-remote --tags origin 'v0.3.0*'` shows `refs/tags/v0.3.0` (`cb46928`) and its
    `^{}` line (`7ccb684`). `Cargo.toml` at the tag says `version = "0.3.0"`.
  - **Why `7ccb684` and not the prep merge `99e08b7`.** The runbook said to tag the prep
    merge. The cold verify's PR 497 landed on `main` after the prep, as `7ccb684`, the only
    commit in `99e08b7..7ccb684`; it carries V-1's CHANGELOG correction (the colour
    refusal's real width). `git diff 99e08b7 7ccb684` touches `CHANGELOG.md` (8 lines) and
    three SPEC-125 records only; `src/`, `Cargo.toml` and `README.md` are identical. The
    maintainer tagged `7ccb684`, by SHA, so the tag's CHANGELOG says what the code does.
    No other PR merged in between, so the 0.2.7 hazard (a parallel PR riding the tip) did
    not arise.
  - The maintainer published from a fresh detached worktree of `7ccb684`, so the packaged
    `Cargo.lock` was resolved fresh (V-3's yanked serde pins were not carried in). Not
    checked by this ship: the published `.crate`'s `.cargo_vcs_info.json` sha1 (the ship
    was not to download the `.crate`), and the `cargo publish --dry-run` output, which was
    the maintainer's.
- [x] **2. Artifact trust on a clean host** — `N/A`: a source crate, no signed binary.
- [ ] **3. Distribution-channel trust** — `[now]` done, `[cut]` registry half done; the clean-host build and docs.rs left to the maintainer.
  - `[now]` ✔:
    - In the unpacked package: `cargo build`, `cargo build --features write`, `cargo
      build --no-default-features`, `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps
      --features write` (docs include `color::FilterPreset` and `dng::write`), and `cargo
      build --target wasm32-unknown-unknown` with and without `write`: all exit 0, no
      warning. `just wasm-check` green on the tree.
    - The package list is P6's 22 paths, the same as `v0.2.7`'s; pb-guard on the unpacked
      package: 0 findings in both checks (16 files; 84 pin values).
    - `just package-targets-check`: no executable in the default build or in
      `irradiance-0.3.0`. `just deny` and `just deny-fuzz`: `licenses ok`.
      `[dependencies]` is empty in the packaged manifest.
  - `[cut]`: crates.io lists 0.3.0; a clean-host crate on `irradiance = "=0.3.0"`
    resolves and builds, with and without `write`; docs.rs is green and documents
    `color::FilterPreset` and `irradiance::dng::write`.
  - `[cut]` partly ✔ (one read-only GET of crates.io's crate metadata, 2026-12-08):
    `max_version` 0.3.0; 0.3.0 created 2026-12-09T02:54:27Z (22 s after the tag), not
    yanked, checksum `291031a21caac679…`, 555,515 bytes, `rust_version` 1.90, features
    `fuzzing`, `irr`, `test-fixtures`, `write`. 0.2.7 stays live and not yanked. Not run
    by this ship (no downloads): the clean-host `=0.3.0` build with and without `write`,
    and the docs.rs check.
- [x] **4. Data isolation** — `N/A`: a library with no I/O and no data store.
- [ ] **5. Runtime smoke on a clean host** — `[now]` done, `[cut]` open (needs a registry download, left to the maintainer).
  - `[now]` ✔:
    - `just test` on `27f8347` with `IRRADIANCE_CORPUS_DIR` and
      `IRRADIANCE_DNG_VALIDATE` set: "corpus: 17/17 present", exiftool and dnglab present,
      "local-pins: present", "dng-validate: present". 76 test results, doctests included:
      1,253 passed, 0 failed, 1 ignored (the long-standing SPEC-017 Q2 Monochrom
      measurement), exit 0. The SDK stage-2, stage-3 and colour lanes printed SKIP, by
      design.
    - `cargo test --doc --all-features`: 7 passed. `just doc-check`: 2 feature surfaces,
      0 rustdoc warnings.
    - The step-6 consumer on the unpacked package: the CC0 M10 and Q2 through
      `mono_mix_plane_into` with every preset and through the developed mix, threaded at
      1 and 4 threads equal to single-thread, reproducible across two runs; the K-3 III
      Monochrome's develop equal to 0.2.7's (`ab4b018e2b8cc1cd`). Digests in the internal
      record.
  - `[cut]`: the same consumer re-pointed at crates.io `=0.3.0` reproduces the package's
    digests (internal record); `DEVELOP_VERSION == "9"`, `MONO_MIX_VERSION == "1"`.
  - Not run by this ship: it needs the published crate downloaded. The published `src/` is
    the verified `27f8347`'s (`src/` is identical from `27f8347` through `7ccb684`), so
    the `[now]` consumer results stand for the code; this half confirms only the registry
    copy.
- [x] **6. Rollback / uninstall** — `[cut]`, documented, not exercised (0.3.0 is live and not yanked):
  `cargo yank --version 0.3.0` (callers on `"0.3"` then have nothing to resolve until a
  0.3.1; callers on `"0.2"` are unaffected), `cargo yank --undo --version 0.3.0`; git
  rollback is reverting the prep PR.

**Gates on the candidate, all green** (2026-12-08, `IRRADIANCE_CORPUS_DIR` and
`IRRADIANCE_DNG_VALIDATE` set; `src/` as `27f8347`):
- `just test` (above)
- `lint-ci`
- `lint-no-allow`
- `lint-fuzz`
- `lint-fuzz-red-proof`
- `fmt-check`
- `validate`
- `doc-check`
- `deny`, plus `deny-fuzz`
- `msrv` (`cargo +1.90.0 check --all-targets --all-features`)
- `cost-audit`
- `gate-audit`
- `name-length-check`
- `decisions-index --check` (103 decisions)
- `semver-check-offline` (exit 0, but vacuous after the bump: 0 checks run; the
  `--release-type minor` run passes 202 of 202 both ways; internal record)
- `package-targets-check`
- `wasm-check`
- `pb-guard` (0 findings, both checks)
- `cargo package --offline`

## Notes for the Implementer

- Environment: `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`
  (the local pin file sits there); `IRRADIANCE_DNG_VALIDATE` set to the local build under
  `~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate` for the
  writer's acceptance tests. Neither is committed, packaged or put in CI. Run `just test`
  bare: the recipe already passes `--all-features`.
- **No network.** Every `cargo` command offline (`--offline` or `CARGO_NET_OFFLINE=true`);
  `just semver-check-offline`, never `just semver-check`; no `cargo publish`, not even the
  dry run. If something needs a download, stop and report.
- **The -PB rule.** Never commit, fixture, digest or quote a value derived from a -PB file
  (the Leica Q3, SL3 and M11 from Photography Blog). The consumer check uses the CC0 M10
  and Q2 and the K-3 III only. pb-guard results are counts.
- Do the scratch crates and the unpacked package in the session's scratchpad, not in the
  repository.
- Use `/usr/bin/git` to establish branch and HEAD (`rtk git` has served stale state).
- Commit-message bodies are plain prose (the ruleset rejects code tokens such as `->`,
  `#[...]` or `--flag`); reword a rejected push, do not retry it.
- **Phase 2 runbook (the maintainer, after the prep PR merges and the cold verify
  approves):**
  1. Note the prep PR's merge commit SHA. `git fetch && git checkout <that SHA>`, clean
     tree; confirm `Cargo.toml` says `0.3.0` and `git log --oneline v0.2.7..<SHA> -- src`
     holds no PROJ-007 commit (SPEC-102's build not merged).
  2. `cargo publish --dry-run`, without `--allow-dirty`.
  3. `git tag -a v0.3.0 -m "irradiance 0.3.0" <SHA>`, then `git push origin v0.3.0`.
     Tag the SHA, never `main`'s tip.
  4. `cargo publish` from that checkout, with the maintainer's token.
  5. The `[cut]` halves of items 1, 3 and 5, reported back for the Cut Record. Then
     SPEC-102's build can merge.
  6. Any PR open across the prep that adds CHANGELOG entries rebases them into the fresh
     `[Unreleased]` after the prep merges (signal
     `parallel-pr-changelog-entries-land-under-the-promoted-version`).
  7. Optional: a GitHub release on `v0.3.0` with the `## Release Notes` text.

## Open Questions (for the maintainer)

1. **Answered 2026-12-08 by the maintainer: (a).** The release notes name only SPEC-120's
   `scratch_len` shrink as a break; the developed mix's length changes (SPEC-111, SPEC-112)
   are described as part of the new surface, not as breaks.
   **Which `scratch_len` changes do the notes call breaks?** STAGE-044's success criteria
   list SPEC-111 and SPEC-112 (the developed mix) beside SPEC-120 (the mono develop with a
   warp). The design found that 0.2.7 has no `mono_mix` and no `scratch_len` for it, so
   only SPEC-120's shrink can break a published caller's stored length; SPEC-111's and
   SPEC-112's changed a length that only unreleased `main` returned.
   - (a) The notes name SPEC-120's as the break, and say the developed mix (new) sizes
     its scratch with `scratch_len`; SPEC-111 and SPEC-112 go in the internal record with
     the reason. **Recommended**: the notes then say only what a 0.2.7 caller can see.
   - (b) The notes also name SPEC-111's and SPEC-112's, for anyone who built on `main`.
2. **Answered 2026-12-08 by the maintainer: (a).** Keep the -PB figures `[Unreleased]`
   already quotes, as prose, when it is promoted to `[0.3.0]`; the release notes quote none.
   **The -PB figures in the promoted CHANGELOG.** `[Unreleased]` quotes, as prose, scratch
   lengths and memory figures measured on the Q3, SL3 and M11 (SPEC-111, 112, 120's
   entries, for example). STAGE-044's answer to Open Question 1 keeps prose measurements,
   and the CHANGELOG is not in the package (P6). The build keeps them as written unless
   you say otherwise; the release notes (the GitHub text) quote none.
   - (a) Keep them (**recommended**, as answered for Question 1).
   - (b) Replace them in the `[0.3.0]` section with the CC0 Q2's or generic figures.
3. **Answered 2026-12-08 by the maintainer: confirmed.** `cargo publish --dry-run` moves to
   the maintainer's Phase 2 step 2; the build runs `cargo package --offline` instead.
   **The `cargo publish --dry-run`.** It contacts crates.io, so this design moves it from
   the build (where SPEC-095 ran it) to Phase 2 step 2. The build's `cargo package
   --offline` packages and verifies the same archive. Confirm, or allow the build one
   dry run.

## Cut Record

v0.2.7 → **v0.3.0 published 2026-12-09T02:54:27Z** (crates.io, by the maintainer; not
yanked; checksum `291031a21caac679…`). Tag `v0.3.0` is **annotated** (`cb46928`;
`ls-remote` shows the `^{}` line) on `7ccb684`, `main`'s tip and the verify's merge, not
the prep merge `99e08b7`: the two differ only in the CHANGELOG's V-1 correction and
records, and `src/`, `Cargo.toml` and `README.md` are identical, so the tag carries the
corrected CHANGELOG. Published from a fresh detached worktree (fresh `Cargo.lock`). Checked
by the ship, read-only: the tag object and its remote lines, and crates.io's metadata; the
clean-host `=0.3.0` build, docs.rs and the registry-copy consumer run are the maintainer's.
**onyx can now pin `irradiance = "=0.3.0"` and develop a colour Leica DNG to mono through
the mixer, the developed mix and the five frozen filter presets.**

## Follow-ups (after the tag, not done in 0.3.0)

Recorded in `guidance/signals.yaml` (all `open`, owned by the PROJ-006 close); none is
fixed here.

- **V-2** `semver-check-release-type-on-a-0x-minor-bump`: `just semver-check-offline` runs
  0 checks on a 0.x minor bump (the tool assumes major) and still exits 0; the recipe
  should take the release type.
- **V-3** `packaged-lock-pins-yanked-serde`: the local `Cargo.lock` pins `serde`,
  `serde_core` and `serde_derive` 1.0.229, now yanked (dev-dependencies only). The
  maintainer's fresh-worktree publish avoided carrying it into 0.3.0.
- **V-4** `ignored-cargo-lock-breaks-a-fresh-offline-semver-check`: `Cargo.lock` is
  gitignored, so a fresh offline tree resolves an uncached `serde_derive` and the offline
  semver check fails; worth a line in the recipe's comment.
- **V-5** `readme-examples-compiled-nowhere`: no CI job compiles the README's eight `rust`
  blocks (carried from 0.2.7's verify).
- **V-6** `develop-version-9-doc-omits-colour-bad-pixel-change`: `DEVELOP_VERSION`'s `"9"`
  rustdoc does not mention the colour develop's optional `FixBadPixelsConstant`.
- **V-7** `no-alloc-test-for-the-developed-mix-scratch-develop`: no test pins
  `develop_with_scratch_into`'s zero allocations with `mono_mix` set.
- **Lenient optional opcodes** `colour-develop-could-skip-a-malformed-optional-opcode`
  (product): the colour develop refuses a malformed optional `FixBadPixelsConstant`,
  `GainMap` or `WarpRectilinear` it does not apply; skipping it would be additive. The
  maintainer accepted the strict behaviour for 0.3.0.

---

## Reflection

*Appended during **ship**. Four questions, short answers.*

1. **What would I do differently next release?**
   — Merge the cold verify's wording fixes into the prep branch before the prep merges,
   so one commit carries both and the runbook's "tag the prep merge" is right as
   written. Here the prep merged first and the verify landed after it; the maintainer
   rightly tagged the later commit, which worked only because nothing else merged
   between. And fix the offline semver recipe (V-2) before the next minor: its summary
   read green with 0 checks, and only the build's second look caught it.

2. **Does any template, constraint, or decision need updating?** (e.g. a new
   pre-flight category to add to this template)
   — Recorded, not changed: seven new `open` signals (the follow-ups above), and a note
   on `parallel-pr-changelog-entries-land-under-the-promoted-version`: Phase 2 should
   name the commit that carries the verify's fixes, which can be later than the prep
   merge. No DEC changes.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. V-2, V-4, V-5, V-6 and V-7 fit one hygiene patch after the tag; V-3 is
   a lock refresh; the lenient optional opcode is a small additive spec if a real file
   needs it. The stage's "Later" (negative weights, then a film-red preset) is its own
   stage.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
