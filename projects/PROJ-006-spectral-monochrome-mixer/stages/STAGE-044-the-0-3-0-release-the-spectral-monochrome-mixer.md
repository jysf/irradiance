---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-044                     # stable, zero-padded, continuous across the repo
  status: proposed                  # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-006                      # parent project
repo:
  id: irradiance

created_at: 2026-12-08
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "the thesis's last success signal: a crates.io release onyx can pin exactly, with semver-check reporting additions only, so the mixer, the developed mix and the five filter presets reach onyx's Monochrom app from a published irradiance"  # one sentence; which part of project.value.thesis
  delivers: ["irradiance 0.3.0 on crates.io (version per Open Question 3) with the linear-sRGB plane, the mixer at sensor geometry, the developed mix, the threaded develop and color::FilterPreset", "docs.rs documentation of all of it", "release notes that name every input whose result changes since 0.2.7 (STAGE-042's fixes under DEVELOP_VERSION 9, the new refusals) and every scratch_len that shrinks (SPEC-111, SPEC-112, SPEC-120)", "a published crate and a repository tree that carry nothing derived from the -PB files (Open Question 1 (c), answered 2026-12-08)"]  # user-visible capabilities this stage delivers
  explicitly_does_not: ["change library behaviour or any output bit (a defect found in prep is reported, not fixed)", "commit, fixture, digest or test anything from or derived from the -PB files", "publish, tag or download anything (the maintainer tags and publishes)", "move a filter preset's weights (Open Question 2 answered (a): the five ship as frozen)", "negative weights or a film-red preset (planned after the release as their own stage; see Later)", "ship PROJ-007's colour writer or touch PROJ-007 or PROJ-008 files", "take the 0.3.0 seal batch from docs/rust-ecosystem-and-semver-decisions.md unless the maintainer asks (Open Question 3)"]  # what this stage is NOT trying to do

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# ⚠ GATED since PATCH-002 (DEC-022 amends DEC-013 §5, which said warn-only).
# `just cost-audit` FAILS if a stage with status: shipped has no real entry
# here. "A null here is honest; a guess is not" still stands — if a stage's
# orchestration genuinely has no observable split, add it to
# STAGE_ORCH_COST_GRANDFATHERED by name rather than inventing a figure.
orchestration_cost:
  sessions: []                      # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-044: the 0.3.0 release: the spectral monochrome mixer

## What This Stage Is

PROJ-006's last stage: the release that takes STAGE-031, 034, 041, 042 and 043 to
crates.io. When it ships, irradiance 0.3.0 (Open Question 3, answered 2026-12-08) is
published with:
- the white-balanced linear-sRGB plane;
- the mixer at sensor geometry and the developed mix;
- the threaded develop;
- the five frozen filter presets, `color::FilterPreset`.

docs.rs documents all of it. A crate on `irradiance = "=0.3.0"`, which is how onyx
pins, develops a colour Leica DNG to mono through the public API. The release notes name
every input whose result changed since 0.2.7.

## Why Now

- Every feature stage of PROJ-006 has shipped. STAGE-043 closed on 2026-12-08 (PR 488),
  and nothing else is open in the project.
- onyx takes only exact-pinned crates.io releases (its DEC-031/072). The mixer is no use
  to its Monochrom app until it is published. The latest published irradiance is still
  0.2.7 (2026-11-25).
- `main` holds about three weeks of unreleased work. `git diff --stat v0.2.7 main -- src`
  shows 12 files, +15,003 and -2,963 lines.
- The presets are frozen once published (`DEC-103`). The maintainer accepted the five
  as they are (Open Question 2 (a)).

## Success Criteria

- An offline `cargo semver-checks` against the published 0.2.7 reports additions only.
  It runs with default features and with `--all-features`. The version is 0.3.0 (Open
  Question 3).
- No existing output bit changes in the prep. `DEVELOP_VERSION` stays `"9"` and
  `MONO_MIX_VERSION` stays `"1"`. The release notes say `"9"` is new since 0.2.7, where
  it was `"8"`.
- The release notes name every input whose result changes since 0.2.7. This follows the
  codified signal `release-notes-diff-every-changed-refusal-and-what-it-preempts`.
  At least these:
  - STAGE-042's decoded-pixel fixes (SPEC-115, SPEC-116, SPEC-117) and the new refusals
    (a restart interval that is not whole rows, a reshaped lossless-JPEG tile);
  - SPEC-118's writer version tags;
  - every `scratch_len` that shrinks: SPEC-111 and SPEC-112 for the developed mix, and
    SPEC-120 for the mono develop with a warp. A caller holding a stored length now gets
    `DevelopScratchWrongLength`.
- The packaged crate builds and runs as a consumer would:
  - with `write` on and with it off (the SPEC-095 lane);
  - for `wasm32-unknown-unknown` (SPEC-096's gate);
  - `just package-targets-check` passes (PATCH-005).
- Neither the published package (`include = src/**/*.rs`, the manifest, the README and
  the two licences) nor the repository tree carries a value derived from the -PB files
  (Open Question 1 (c)). PATCH-008 moves them to a local pin file before the release spec
  builds.
- A cold verify reviews the prep before the maintainer tags. The maintainer tags the
  prep's merge commit by SHA with an annotated tag and publishes.

## Scope

### In scope
- One release spec, minted with `just new-release-spec` at design, two-phase as 0.2.6 and
  0.2.7 were. It covers:
  - the version bump and the CHANGELOG promotion of `[Unreleased]`;
  - README wording for the new surface;
  - the offline semver check;
  - the packaged-crate lanes;
  - the release notes, drafted from `just release-notes PROJ-006` and each spec's
    Reflection Q5, then checked against `git diff v0.2.7`.
- PATCH-008, the pre-release hygiene patch (Open Questions 1 and 5, both answered (a) or
  (c) on 2026-12-08). It runs as its own patch before the release spec, never inside it.

### Explicitly out of scope
- Any library behaviour change. A defect found in prep is reported, not fixed.
- PROJ-007's colour writer (STAGE-035 to 038) and PROJ-008. Both are read-only here (Open
  Question 4).
- SPEC-122 F-1 to F-3 (the padded-link harness patch). The maintainer did not fold them
  into PATCH-008.
- Reshaped-tile support (signal `reshaped-ljpeg-tile-support`). It waits for a Q2 file
  that needs it.
- The draft "0.3.0 seal batch" (Open Question 3, part c: left out).
- Negative weights and a film-red preset (Open Question 2): a planned stage after the
  release; see Later.

## Spec Backlog

Specs are minted at design, as STAGE-042's and STAGE-043's were. `just frame-stage` was
not run. Order: 1, then 2. The release spec builds on `main` after PATCH-008 merges, so its
package check sees the cleaned tree.

- [x] PATCH-008 [S] — pre-release hygiene (shipped on 2026-12-08; patch PR 490, verify PR 491, fix-up PR 493, ship PR 494) (Open Questions 1 (c) and 5 (a)). No output bit changes; nothing is downloaded and no -PB file's pixels are read beyond what the moved tier-B tests already read locally.
  - Every -PB-derived value moves out of `src/` and `tests/` into a local pin file outside the repository, which tier-B tests read when it is present and skip without otherwise:
    - the Q3 and SL3 `WarpRectilinear` sets and active areas in `src/warp.rs`'s `leica_geometries()` test helper, replaced in the tree with the CC0 Q2's and a synthetic set;
    - `tests/leica_colour.rs`: the M11 row of `PINS`, the Q3 and SL3 rows of `OPCODE_PINS` and `DEVELOPED_PINS`;
    - `tests/develop_scratch.rs`: the Q3 and SL3 `scratch_len` values;
    - whatever its own value-by-value audit finds in `tests/metadata_oracle.rs`, `tests/ifd_reader.rs`, `tests/plane_oracle.rs`, `tests/colour_sdk_stage3.rs`, `tests/develop_threaded.rs`, `tests/perf_bench.rs` and `examples/perf-bench.rs`.
  - Prose measurements stay (rustdoc, the CHANGELOG, the specs). History is not rewritten.
  - The three project-close signals: the semver recipe names the offline baseline (`semver-check-recipe-does-not-name-the-offline-baseline`); a committed fuzz seed reaches `mix_strips_shifted` (`no-fuzz-seed-reaches-the-mix-ca-arm`); the cost-audit message reports a quoted `session_count` truthfully (`cost-audit-misreports-a-quoted-session-count`).
  - The local pin file's shape and location are fixed at its design. A guard that fails on a -PB name beside a literal value in a committed file is a design candidate.

  Estimate 20M to 30M, from PATCH-006 and PATCH-007, raised for the audit and the pin-file reader.
- [x] SPEC-125 [M] — irradiance 0.3.0 release: the spectral monochrome mixer and the five filter presets (shipped on 2026-12-08; design PR 495, build PR 496, verify PR 497, ship PR pending; 60.9M / $43.07 over four sessions, the ship a floor, est. 40M; `v0.3.0` annotated on `7ccb684`, published 2026-12-09T02:54:27Z). Two-phase, minted with `just new-release-spec`; designed 2026-12-08, build handoff HANDOFF-255, verify HANDOFF-256, three Open Questions for the maintainer answered in the spec.
  - The version is 0.3.0.
  - The offline semver check, with default features and with `--all-features`, against the cached 0.2.7; the gate is additions only. The seal batch is left out.
  - The release notes name every changed input and every shrunk `scratch_len` since 0.2.7, with `DEVELOP_VERSION` 9.
  - The packaged-crate lanes: `write` on and off, wasm32, and `just package-targets-check`.
  - The package list is checked for -PB-derived content (after PATCH-008, none is expected).
  - The prep checks `git diff v0.2.7..<prep> -- src/` for PROJ-007 code; 0.3.0 ships PROJ-006 only, and SPEC-102's build merge is held until the tag.
  - A cold verify.
  - The maintainer tags by SHA and publishes. Parallel PRs rebase their CHANGELOG entries after the prep merges.

  Sized M, not S: the notes span five stages and the most new surface since 0.2.0. Estimate 30M to 40M for the spec, from SPEC-095's 21.5M and SPEC-090's notes work.

**Count:** 2 shipped / 0 active / 0 pending

*At the frame (2026-12-08): proposed, with no spec written. crates.io's newest irradiance
is 0.2.7, and the remote has tags up to `v0.2.7` (annotated, on `a360b4f`), with no
`v0.3.0`. The frame session's cost is recorded at the close, as STAGE-043's frame was.*

*Open Questions answered by the maintainer (2026-12-08, before the frame merged): Q1 (c),
Q2 (a), Q3 0.3.0 with the offline check and no seal batch, Q4 (a), Q5 (a). The
conditional preset-change spec is dropped and PATCH-008 is definite. Next: PATCH-008, then
the release spec's design.*

*At PATCH-008's ship (2026-12-08): PATCH-008 shipped and is archived, 54,078,802 tokens and
$38.75 over four sessions with the ship (a floor); the -PB values are out of `src/` and `tests/`.
Next: the [M] 0.3.0 release spec, minted at its design with `just new-release-spec`.*

*At SPEC-125's design (2026-12-08): the release spec is minted and designed on `f7fbe9e`. The
offline semver check passes 202 of 202 with default and all features, the package list is
0.2.7's 22 paths, and `pb-guard` finds nothing. The design found that only SPEC-120's
`scratch_len` shrink touches a length 0.2.7 returned (SPEC-111's and SPEC-112's change the
developed mix's, new since 0.2.7); its Open Question 1 asks how the notes say it. Next: the
build (HANDOFF-255), then a cold verify.*

*At SPEC-125's ship (2026-12-08): the backlog is done, 2 shipped, and the stage is ready to
close. The maintainer tagged `v0.3.0` (annotated, tag object `cb46928`) on `7ccb684`,
`main`'s tip after the verify's PR 497, not the prep merge `99e08b7`: `src/`, `Cargo.toml`
and `README.md` are identical between them, and the later commit carries the verify's
CHANGELOG correction. crates.io shows 0.3.0 published at 2026-12-09T02:54:27Z, not yanked.
SPEC-125 is archived with its cost re-measured whole; the verify's V-2 to V-7 and the
lenient-optional-opcode idea are open project-close signals. Left for the close: the
stage reflection and orchestration cost, `status`/`shipped_at`, AGENTS.md's live-release
line (still 0.2.7), and the maintainer's clean-host `=0.3.0` build and docs.rs check
(Pre-Flight items 3 and 5).*

**Estimate.** About 65M to 90M and $47 to $65 for the stage with its orchestration: the
release with its orchestration as STAGE-032 (44.6M / $30.69), scaled for the larger notes,
plus PATCH-008.

## Later (planned after the release, not framed)

- **Negative weights, then a film-red preset.** The maintainer wants them, later, as their
  own stage after 0.3.0 (answer to Open Question 2, 2026-12-08). In order:
  - a DEC amending `DEC-083` that relaxes the weight check to admit negative weights,
    with its proofs (the fixed-point row's range, the fade near clip, monotone highlights)
    redone at the wider range;
  - onyx consulted first; it said in 2026-11 that v1 does not need negative weights;
  - a film-red style preset as a new `FilterPreset` variant, and a judging pass on the CC0
    files, as SPEC-124 did.

  It is additive: today's mixer refuses a negative weight, so admitting one changes no
  accepted call's output, and the five shipped presets keep their weights (`DEC-103`'s
  freeze). No DEC, spec or stage is written for it now.

## Design Notes

- **Placement.** The release is a stage of PROJ-006, as STAGE-032 was a stage of PROJ-005,
  because every feature stage of the project is closed. The project closes after it.
- **The offline semver baseline.** The published 0.2.7 is already in the local cargo
  registry cache. The `.crate` file and the unpacked source are both under
  `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/irradiance-0.2.7/`. So the check
  runs with no download:
  `CARGO_NET_OFFLINE=true cargo semver-checks --baseline-root <that directory>`, with
  default features and again with `--all-features`. SPEC-123's build and verify ran it this
  way and reported no semver update required. `just semver-check` is a bare
  `cargo semver-checks`, which resolves its baseline from crates.io. Signal
  `semver-check-recipe-does-not-name-the-offline-baseline` (N=2) asks for the recipe to
  name the offline form; PATCH-008 does it (Open Question 5 (a)).
- **Freezing.** Once 0.3.0 publishes `FilterPreset`, its weights never change (`DEC-103`).
  Open Question 2 (a) keeps all five as they are.
- **No PROJ-007 code in the cut.** Before Phase 2, the release spec checks
  `git diff v0.2.7..<prep> -- src/` for anything from PROJ-007. SPEC-102 is at design. If
  its build merged before the tag, the colour writer would ship unannounced. The maintainer
  sequences that merge, as PR 343 was held until `v0.2.7`.
- **Verify.** A cold verify, as 0.2.6 and 0.2.7 had. The release adds the most public
  surface since 0.2.0, and it includes output changes and new refusals.

## Licence and Provenance Findings (framing, 2026-12-08)

Read-only audit at framing. Nothing was changed, downloaded or run against a -PB file.

**What the published crate carries.** `Cargo.toml`'s `include` allow-list is
`src/**/*.rs`, `/Cargo.toml`, `/README.md` and the two licences. `tests/`, `examples/`,
`projects/` and `docs/` are not packaged.
- **In `src/`, so published by 0.3.0:** `src/warp.rs`'s test helper `leica_geometries()`
  holds the -PB Q3's and SL3's three `WarpRectilinear` coefficient sets, twelve `f64`
  each, copied from `tests/leica_colour.rs`'s `OPCODE_PINS`. It also holds their active
  area, 9536 by 6344. `git show v0.2.7:src/warp.rs` has none of them, because they arrived
  with SPEC-099 on 2026-11-28. **0.3.0 would be the first crates.io package to carry
  values read from a -PB file.**
- Rustdoc in `src/develop.rs`, `src/color.rs` and `src/warp.rs` quotes Q3 timings and
  memory figures as prose (for example "a 60 MP Leica Q3: about 122 MB"). These are
  measurements written as prose, which STAGE-043's rule allows ("recorded as prose").
  They are listed so the maintainer can judge them too.

**In the repository but not the package:**
- `tests/leica_colour.rs`:
  - `PINS`: the M11's four FNV-1a output digests and developed dimensions;
  - `OPCODE_PINS`: the Q3's and SL3's warp coefficient sets and Bayer phase;
  - `DEVELOPED_PINS`: the Q3's and SL3's developed colour and mix digests.
- `tests/develop_scratch.rs`: the Q3's and SL3's `scratch_len` values (60,496,384 and
  120,992,768), derived from their geometry.
- The following name -PB paths in skip-if-absent sweeps. They were not audited value by
  value at framing; PATCH-008 does that.
  - `tests/metadata_oracle.rs`
  - `tests/ifd_reader.rs`
  - `tests/plane_oracle.rs`
  - `tests/colour_sdk_stage3.rs`
  - `tests/develop_threaded.rs`
  - `tests/perf_bench.rs`
  - `examples/perf-bench.rs`
- The CHANGELOG, the brief, the spec files and the perf records quote Q3, SL3 and M11
  numbers as prose.

**Already public.** `jysf/irradiance` is a public GitHub repository, so every value above
is already in its public history. Removing them from the tree, or keeping them out of the
package, stops further publication. It does not withdraw what is already out. No history
rewrite is proposed.

## Risks

- **The -PB values ship in the crate** if the release spec builds before PATCH-008 merges.
  The order (PATCH-008 first) is the guard, and the release spec's package-list check is
  the backstop. It reports such content; it does not remove it.
- **A preset changes after publication.** That is a silent output change for every caller
  that resolves a name. Open Question 2 is answered (a): none moves. The later
  negative-weight stage adds a variant and never edits the five.
- **Parallel PRs land in the prep window.** PROJ-007's SPEC-102 build, or a hygiene PR,
  could put entries under `[0.3.0]`, as PR 343 did for 0.2.7. Signal
  `parallel-pr-changelog-entries-land-under-the-promoted-version` covers this: tag by SHA,
  and have parallel PRs rebase their CHANGELOG entries after the prep merges.
- **Under-counted changed inputs.** 0.2.6's cold verify added three. This release spans
  five stages, so the build diffs every `Fixed` and `Changed` entry against the source.

## Open Questions

**Answered by the maintainer on 2026-12-08** (binding; relayed by the PROJ-006
orchestrator):
1. **(c).** Every -PB-derived value moves out of `src/` and `tests/` into a local pin file
   outside the repository. Prose measurements stay. No history rewrite. PATCH-008 is
   definite.
2. **(a).** The Q2's mild Red sky is accepted for 0.3.0; the five presets ship frozen.
   Negative weights are wanted later, as their own stage after the release (see Later):
   a DEC amending `DEC-083`, onyx consulted, then a film-red style `FilterPreset` variant
   and a judging pass. The conditional preset-change spec is dropped.
3. **0.3.0.** semver-check runs offline against the cached 0.2.7, with default features
   and with all features. The seal batch is left out.
4. **(a).** 0.3.0 ships PROJ-006 only; SPEC-102's build merge is held until the tag.
5. **(a).** All three project-close signals go into PATCH-008.

The questions as framed, with their options and the frame's recommendations:

1. **The -PB-derived values (STAGE-043's Open Question 5).** What happens to them before
   0.3.0? See Licence and Provenance Findings: the Q3 and SL3 warp sets in `src/warp.rs`
   would be published for the first time. More pins are in `tests/`.
   - Options:
     - (a) Leave everything as it is. The tests skip when a file is absent, and the
       values are metadata coefficients and hash outputs, not pixels. 0.3.0 then
       publishes the `src/warp.rs` sets.
     - (b) Minimum before the release. Backlog item 1 removes the -PB-derived constants
       from `src/` only: the Q3 and SL3 sets in `src/warp.rs`'s tests, replaced with the
       CC0 Q2's and a synthetic set. The package then carries nothing derived from a -PB
       file. `tests/` is decided later.
     - (c) Clean tree before the release. Do (b), and also move every -PB-derived pin in
       `tests/` (`PINS`' M11 row, `OPCODE_PINS`' and `DEVELOPED_PINS`' Q3 and SL3 rows,
       the `develop_scratch.rs` lengths, and whatever the item's audit finds) into a local
       pin file outside the repository. Tier-B tests read that file when it is present
       and skip otherwise. Prose measurements stay. History is not rewritten.
     - (d) Hold the release until own-work or CC0 Q3, SL3 and M11 files can replace the
       -PB pins.
   - **Recommendation: (c).** It is the rule STAGE-043 followed ("never commit, fixture,
     digest or test anything derived from the -PB files"), applied to the code that came
     before it. A release is the natural point to make the published repository match
     it. The tier-B coverage on the -PB files is kept locally. (b) is the floor if you
     want the smallest change before 0.3.0: it at least keeps the values out of the
     crates.io package. (d) holds onyx on an unknown date.

2. **The Q2's mild Red sky.** Do you accept it for 0.3.0? SPEC-124's Judging Record found
   that the Q2's sky under `Red` is darker than under luminance but milder than a deep red
   film filter gives. `DEC-103` item 5 records this as the cost of non-negative weights.
   `Red` is already `[5315, 1788, 0] / 7103` with blue at zero. A darker sky needs less
   green or a negative blue, and `DEC-083` refuses negative weights. The judging called it
   expected, not a wrong value.
   - Options:
     - (a) Accept it. `Red` ships as frozen. A stronger look can come later as a new,
       additive variant.
     - (b) Before the freeze, add a stronger non-negative variant now. The limit is pure
       red, `[1, 0, 0]`. Or amend `DEC-103` to change `Red` while nothing is published.
       This is backlog item 2.
     - (c) Reopen `DEC-083` for negative weights. This is out of PROJ-006's scope, and
       onyx said v1 does not need them.
   - **Recommendation: (a).** The look does what its name says on all four colour Leicas.
     onyx stores resolved weights, so a later variant costs it nothing. A new variant is
     additive at any time, while an edit to `Red` is only possible now. Choose (b) only
     if you want a stronger red in 0.3.0 itself.

3. **The version, and how semver is checked.**
   - Facts:
     - SPEC-123's build and verify ran the offline check against 0.2.7 and reported no
       semver update required. A patch, 0.2.8, would pass the tool.
     - Since 0.2.7, `main` has also changed decoded pixels for some inputs, with
       `DEVELOP_VERSION` going from 8 to 9. No held file's output moved.
     - It added refusals for inputs that decoded `Ok` before.
     - It shrank `scratch_len` for three paths. A caller that stored an old length now
       gets `DevelopScratchWrongLength`.
     - The MSRV is unchanged at 1.90.
   - **(a) The number.**
     - (i) 0.3.0. Cargo treats 0.2 to 0.3 as incompatible, so a caller on `^0.2` does not
       silently get the pixel changes, the new refusals or the scratch refusal. It is the
       brief's number. It matches the intent of the draft rule in
       `docs/rust-ecosystem-and-semver-decisions.md`, "output changes never ship in a
       patch", which was never adopted as a DEC.
     - (ii) 0.2.8. The semver tool allows it, and 0.2.4 to 0.2.6 shipped new refusals as
       patches. But it would reach every `^0.2` caller with a `DEVELOP_VERSION` bump.
   - **(b) The check.** Run it offline against the held 0.2.7, with default features and
     with `--all-features` (Design Notes). The release spec records the commands and
     their output. The gate is "additions only", and 0.3.0 makes no use of the room a
     minor allows.
   - **(c) The draft "0.3.0 seal batch"** (§2.2 of that doc: `#[non_exhaustive]` on
     `Compression`, variant-level seals on `Error`'s struct-like variants). The doc
     planned it for "the next breaking minor". `Compression` is still exhaustive today.
     - (i) Leave it out. 0.3.0 stays additions only, as the brief and onyx's DEC-031/072
       expect.
     - (ii) Take it now, as its own spec before the release. It breaks exhaustive matches
       for every caller, onyx included.
   - **Recommendation: (a)(i) 0.3.0, (b) as described, (c)(i) leave it out.** The seal
     batch is a separate decision with its own consumer cost. It can go in a later minor
     once a DEC adopts it. Note that the doc's 1.0 gate 2 then still waits on it.

4. **PROJ-007 (read-only).** Does its work ship in 0.3.0?
   - What is on `main`:
     - PROJ-007's brief and four stage files, STAGE-035 to STAGE-038;
     - SPEC-102 at design, with DEC-090 and its build prompt (PR 384);
     - SPEC-103 to SPEC-106 as outlines.
   - What is not on `main`:
     - no PROJ-007 code: `src/dng/` holds only PROJ-005's mono writer, and no file in
       `src/`, `tests/` or `examples/` names SPEC-102 to 106 or DEC-090;
     - no CHANGELOG entry.
   - So nothing from PROJ-007 ships in 0.3.0. Its release stage, STAGE-038, says "0.2.x
     ... a patch is expected" and "settle the version number at design, because PROJ-006
     cuts releases in parallel". After 0.3.0 its release would be a 0.3.x. That is
     PROJ-007's own update to make; this frame does not touch its files.
   - Options:
     - (a) 0.3.0 ships PROJ-006 only. SPEC-102's build PR is held, or not merged, until
       `v0.3.0` is tagged. STAGE-038 later targets 0.3.x.
     - (b) Hold 0.3.0 for PROJ-007's writer. Three stages are still to run, about 395M
       tokens planned.
   - **Recommendation: (a).**

5. **The three project-close signals.** Where do they go? They are
   `semver-check-recipe-does-not-name-the-offline-baseline` (N=2),
   `no-fuzz-seed-reaches-the-mix-ca-arm` and
   `cost-audit-misreports-a-quoted-session-count`.
   - Options:
     - (a) Into backlog item 1's pre-release patch: the recipe names the offline
       baseline, a committed fuzz seed reaches `mix_strips_shifted`, and the cost-audit
       message is fixed.
     - (b) The semver recipe goes into the release spec (it runs the check anyway); the
       other two go after the release.
     - (c) All three wait until after the release; the project close carries them.
   - **Recommendation: (a)** if Question 1 creates the patch anyway. None of the three
     changes an output bit, and the fuzz seed adds coverage to a path the release
     publishes. Otherwise (b), so the release spec stays a release only.
   - SPEC-122 F-1 to F-3 (the padded-link harness patch) can join (a) if you want. The
     frame does not recommend it, because it is a benchmark-harness change with no
     consumer effect.

## Dependencies

### Depends on
- STAGE-031, STAGE-034, STAGE-041, STAGE-042, STAGE-043: shipped.
- The maintainer's answers to Open Questions 1 to 5: given 2026-12-08.
- PATCH-008 merged before the release spec builds.
- External: the maintainer's annotated tag by SHA and `cargo publish`.

### Enables
- onyx's Monochrom app developing colour Leica files through `=0.3.0`.
- The PROJ-006 close.
- PROJ-007's release, as a later 0.3.x.

## Stage-Level Reflection

*Filled in when status moves to shipped.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <N> — vs. plan of <M>
- **What changed between starting and shipping?** <...>
- **Lessons that should update AGENTS.md, templates, or constraints?** <...>
- **Signals dispositioned at this close?** <...>
- **Should any spec-level reflections be promoted to stage-level lessons?** <...>
