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
  cycle: design                    # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.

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
      tokens_total: 8020082
      estimated_usd: 6.73
      duration_minutes: 7
      recorded_at: 2026-12-08
      notes: "FLOOR, measured before the design commit, PR and CI wait. Design in a side session started by the PROJ-006 orchestrator: probes on f7fbe9e (the cached 0.2.7, the offline semver check, the package list against 0.2.7's, pb-guard with and without the local pin file, the PROJ-007 grep, Error's size on both versions, the release-notes seed), this spec, HANDOFF-255 and the build prompt. Transcript ca3aba93-7275-4e2f-b333-396fff11d9fa.jsonl (the session whose scratchpad is s/417454443967), 47 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 94 + cache-creation 172,619 (all 1-hour) + cache-read 7,803,148 + output 44,221, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript span so far. Re-sum at the ship; counted here, so the STAGE-044 orchestration cost must not count this transcript again."
  totals:
    tokens_total: 8020082
    estimated_usd: 6.73
    session_count: 1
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

*Written by the build (step 8). Outward-facing; the GitHub release text for `v0.3.0` is
this section, down to the internal record.*

**Headline:** <the build writes it>

**Breaking / action required:** <the build writes it: the version, `DEVELOP_VERSION`, the
`scratch_len` changes and the new refusals>

### Internal release record (not part of the GitHub release text)

*The build records here: the candidate and cut point (step 1), the reconciliation and
`size_of::<Error>()` (step 2), the semver output (step 4), the packaged-crate lanes and
consumer digests (step 6), the package list and pb-guard counts (step 7).*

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

**Delivery shape: library plus a crates.io source package; no binary.** The design names
the command for each category; the build fills the evidence on its candidate
(`[now]`), and the maintainer's cut fills `[cut]`. SPEC-095's filled pre-flight is the
model.

- [ ] **1. Version / tag integrity & build provenance**
  - `[now]`: `Cargo.toml` says `0.3.0`; `cargo package --offline` on a clean detached
    worktree (no `--allow-dirty`); the packaged `.cargo_vcs_info.json` `git.sha1` equals
    the candidate; `git tag -l 'v0.3.0'` empty locally and `git ls-remote --tags origin
    'v0.3.0*'` empty; `git diff v0.2.7 <candidate> -- Cargo.toml` is the version line only.
  - `[cut]`: `git tag -a v0.3.0 -m "irradiance 0.3.0"` on the prep's **merge commit by
    SHA**; `git cat-file -t v0.3.0` prints `tag`; `ls-remote` shows `refs/tags/v0.3.0` and
    its `^{}` line; the published `.crate`'s `.cargo_vcs_info.json` sha1 equals
    `git rev-parse v0.3.0^{commit}`.
- [ ] **2. Artifact trust on a clean host** — `N/A`: a source crate, no signed binary.
- [ ] **3. Distribution-channel trust**
  - `[now]`: `cargo package --offline` verifies; the `write`-on, `write`-off,
    no-default-features, docs (`-D warnings`, `write`) and wasm32 lanes in the unpacked
    package; `just package-targets-check`, `just deny`, `just deny-fuzz`; the package list
    is P6's 22 paths; pb-guard on the unpacked package, 0 findings.
  - `[cut]`: `cargo publish --dry-run` (the maintainer's, Phase 2 step 2); crates.io lists
    0.3.0; a clean-host crate on `irradiance = "=0.3.0"` resolves and builds, with and
    without `write`; docs.rs is green and documents `color::FilterPreset` and
    `irradiance::dng::write`.
- [ ] **4. Data isolation** — `N/A`: a library with no I/O and no data store.
- [ ] **5. Runtime smoke on a clean host**
  - `[now]`: `just test` with the corpus; the step-6 consumer on the unpacked package (CC0
    M10 and Q2 through the mixer, every preset, the developed mix, threaded equal to
    single-thread; the K-3 III Monochrome equal to 0.2.7's).
  - `[cut]`: the same consumer re-pointed at crates.io `=0.3.0` reproduces the package's
    digests; `DEVELOP_VERSION == "9"`, `MONO_MIX_VERSION == "1"`.
- [ ] **6. Rollback / uninstall** — `[cut]`, documented, not exercised:
  `cargo yank --version 0.3.0` (callers on `"0.3"` then have nothing to resolve until a
  0.3.1; callers on `"0.2"` are unaffected), `cargo yank --undo --version 0.3.0`; git
  rollback is reverting the prep PR.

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

1. **Which `scratch_len` changes do the notes call breaks?** STAGE-044's success criteria
   list SPEC-111 and SPEC-112 (the developed mix) beside SPEC-120 (the mono develop with a
   warp). The design found that 0.2.7 has no `mono_mix` and no `scratch_len` for it, so
   only SPEC-120's shrink can break a published caller's stored length; SPEC-111's and
   SPEC-112's changed a length that only unreleased `main` returned.
   - (a) The notes name SPEC-120's as the break, and say the developed mix (new) sizes
     its scratch with `scratch_len`; SPEC-111 and SPEC-112 go in the internal record with
     the reason. **Recommended**: the notes then say only what a 0.2.7 caller can see.
   - (b) The notes also name SPEC-111's and SPEC-112's, for anyone who built on `main`.
2. **The -PB figures in the promoted CHANGELOG.** `[Unreleased]` quotes, as prose, scratch
   lengths and memory figures measured on the Q3, SL3 and M11 (SPEC-111, 112, 120's
   entries, for example). STAGE-044's answer to Open Question 1 keeps prose measurements,
   and the CHANGELOG is not in the package (P6). The build keeps them as written unless
   you say otherwise; the release notes (the GitHub text) quote none.
   - (a) Keep them (**recommended**, as answered for Question 1).
   - (b) Replace them in the `[0.3.0]` section with the CC0 Q2's or generic figures.
3. **The `cargo publish --dry-run`.** It contacts crates.io, so this design moves it from
   the build (where SPEC-095 ran it) to Phase 2 step 2. The build's `cargo package
   --offline` packages and verifies the same archive. Confirm, or allow the build one
   dry run.

## Cut Record

*One line, appended after Phase 2 by whoever runs the cut.* The user-facing
outcome now live, plus the upgrade/clean-install check that confirms the
publish landed — the one line a review or work-log would quote. E.g.
*"v0.4.0→v0.5.0 `brew upgrade` clean; MCP-install now first-class; prod DB
opened, 189 entries intact."* If the release is pure infra with no user-facing
change, say so — a real, greppable outcome, not a blank.

---

## Reflection

*Appended during **ship**. Four questions, short answers.*

1. **What would I do differently next release?**
   — <answer>

2. **Does any template, constraint, or decision need updating?** (e.g. a new
   pre-flight category to add to this template)
   — <answer — if yes but not done this session, record it in
   `/guidance/signals.yaml`. See `docs/signals.md`.>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — <one word>
   *(A release-phase `escaped` defect means a pre-flight category above was
   missing or skipped — grow the checklist.)*
