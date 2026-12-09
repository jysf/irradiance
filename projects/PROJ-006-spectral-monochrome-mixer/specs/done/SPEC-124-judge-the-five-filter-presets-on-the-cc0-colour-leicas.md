---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-124
  type: story                      # epic | story | task | bug | chore
  cycle: ship                      # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved         # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]        # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-006
  stage: STAGE-043
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-opus-5          # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-07

references:
  decisions: [DEC-103, DEC-083, DEC-084, DEC-088, DEC-003]
  constraints: [oracle-must-be-shown-red, test-before-implementation, provenance-recorded-per-algorithm, library-not-application]
  related_specs: [SPEC-123, SPEC-093, SPEC-100]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-123]             # shipped 2026-12-07 (PR 483)

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-043's <capability>". Optional; null is acceptable.
value_link: "delivers STAGE-043's judgement of the five looks on colour Leica files: committed relationship checks on the CC0 M10 and Q2, and a prose record of the -PB Q3 and M11 viewed locally"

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
  tokens_estimate: 30000000       # design 13M + build 7M + verify 6M + ship 4M (S: the tests and the viewer are written and lint-clean at design, so build is transcription, the ledger row and the by-eye Judging Record; SPEC-123 S took 37M with a 15M design)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 18208250
      estimated_usd: 14.18
      duration_minutes: 35
      recorded_at: 2026-12-07
      notes: "FLOOR, measured before the design commit, PR and CI wait. Design in a side session started by the PROJ-006 orchestrator: a probe of the five presets on the CC0 M10 and Q2, the tier-B test file and the viewer's support module and example prototyped in the design worktree on main 7047c7c and then removed, the failing tests saved as a patch outside the repo (tier A red on main, tier B green on main by design), three mutants in a scratch worktree, this spec, HANDOFF-252 and the build prompt. Transcript 85a85dac-3864-40f6-8948-047009ad058a.jsonl, 55 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 110 + cache-creation 264,663 (all 1-hour) + cache-read 12,366,388 + output 89,933, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript span so far. Re-sum at the ship; counted here, so the STAGE-043 orchestration cost must not count this transcript again. RE-SUMMED AT THE SHIP over the whole transcript (72 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 150 + cache-creation 279,553 (all 1-hour) + cache-read 17,829,622 + output 98,925 = 18,208,250, so 14.18 USD at the same per-component prices. Duration is the whole transcript span."
    - cycle: build
      handoff: HANDOFF-252
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 8670116
      estimated_usd: 6.20
      duration_minutes: 54
      recorded_at: 2026-12-08
      notes: "FLOOR, measured before the handback commit, PR and CI wait. Transcript 94b04346-69ba-4507-8ae1-6948183096d4.jsonl, 39 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 78 + cache-creation 115,435 (all 1-hour) + cache-read 5,630,898 + output 18,539, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Re-sum at the ship. RE-SUMMED AT THE SHIP over the whole transcript (55 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 110 + cache-creation 128,152 (all 1-hour) + cache-read 8,515,351 + output 26,503 = 8,670,116, so 6.20 USD (verify note V-3); HANDOFF-252's handback carries the same figures. Duration is the whole transcript span."
    - cycle: verify
      handoff: HANDOFF-253
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 7983689
      estimated_usd: 6.21
      duration_minutes: 29
      recorded_at: 2026-12-08
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the verify commit, the PR and the CI wait over transcript 6d69d038-02ca-4d98-8946-7e3d47ef18d7.jsonl (35 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 70 + cache-creation 145,562 (all 1-hour) + cache-read 5,501,756 + output 25,074, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x). Verdict approved, no punch items; two nits left for the ship (V-2, V-3). PR 485 was already merged to main (be5b0d1) when this verify started, so the verify PR targets main, not the deleted build branch. RE-SUMMED AT THE SHIP over the whole transcript (46 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 96 + cache-creation 156,461 (all 1-hour) + cache-read 7,797,283 + output 29,849 = 7,983,689, so 6.21 USD at the same per-component prices; HANDOFF-253's handback carries the same figures. Duration is the whole transcript span."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4888003
      estimated_usd: 4.28
      duration_minutes: 13
      recorded_at: 2026-12-08
      notes: "Ship in a side session started by the PROJ-006 orchestrator: handback-sync, the design, build and verify transcripts re-summed (the build's and verify's handbacks updated to match), the V-2 fix in the viewer's support and example with a test (nothing in src), the follow-ups table, the reflection, the timeline, archive, the STAGE-043 backlog and count (ready to close), the brief, and signals. A FLOOR, measured from transcript 2434b7da-7c59-4833-a8ad-a0c5597c9655.jsonl (30 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents) after just test and the gates, before the commit, the PR and the CI watch: input 60 + cache-creation 135,606 (all 1-hour) + cache-read 4,730,099 + output 22,238 = 4,888,003, so 4.28 USD, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement."
  totals:
    tokens_total: 39750058
    estimated_usd: 30.87
    session_count: 4
shipped_at: 2026-12-08
---

# SPEC-124: Judge the five filter presets on the CC0 colour Leicas

## Context

STAGE-043 (PROJ-006) names five mixer weight sets. Its first spec, SPEC-123 (shipped
2026-12-07, PR 483), published them as `irradiance::color::FilterPreset` (Yellow, Green,
Orange, Red, Ortho; `src/color.rs:1148-1260`) with frozen rational weights. `DEC-103`
defines them as the BT.709 luminance weights times the fraction of each primary's nominal
100 nm band an ideal filter passes, renormalised. SPEC-123's oracle is synthetic only: an
identity-matrix fixture, so no real camera matrix and no negative entry in a preset's
folded row.

This spec is the stage's second and last backlog line: judge the five looks on colour
Leica files before 0.3.0 freezes them. The maintainer settled its shape (STAGE-043 Open
Question 4, answer (a), 2026-12-07, and the brief for this design):

- **Committed checks** are tier-B tests on the two CC0 files only,
  `LEICA-M10/f5381888.dng` and `LEICA-Q2/L1000750.DNG` (`tests/corpus/manifest.toml:680`,
  `:809`, both `CC0-1.0`). CI skips them (`DEC-003`). They assert relationships the frozen
  weights imply on real pixels, never digests that only freeze current output.
- **The Photography Blog files** for the Q3 and M11 (`LEICA-Q3-PB/leica_q3_01.dng`,
  `LEICA-M11-PB/leica_m11_01.dng`, manifest `:862`, `:732`, `personal-evaluation-only`)
  are looked at locally, by eye, and recorded as prose only. Nothing from them, or derived
  from their pixels, is committed, fixtured, digested or tested; no committed test may need
  them; the prose quotes no pixel value.
- **No weight is tuned.** If judging suggests a value change, it does not happen here. It
  is recorded as a finding that would go back through SPEC-123's oracle and `DEC-103`
  (item 4) before 0.3.0.
- **A local example program** renders the five presets for viewing. No `irr` subcommand.
  Its images stay out of git.
- **Out of scope:** any change to the mixer, its fade, its validation, `MONO_MIX_VERSION`
  or any existing output bit; downloads of filter or colour-matching data; the release; the
  existing `-PB`-derived digests in `tests/leica_colour.rs` (the release stage, STAGE-043
  Open Question 5); any PROJ-007 or PROJ-008 file.

No `DEC-*` is written: every choice here was the maintainer's (above) or is spec-level
(which relationships to check, and where the prose lives). `DEC-103` item 4 already says
how a judged value change would travel.

### What the mixer does on a real file (read at 7047c7c)

- The mixer folds the weights into the camera to linear-sRGB matrix `M` as a fixed-point
  row `q = wᵀM` (`mono_mix_row`, `src/color.rs:1044`; `mix_row_of`, `:1326`), then mixes each camera triple `x`:
  `F = clamp(⌊(P·8192 + N·u + 2^36)/2^37⌋, 0, 65535)`, `P` the positive-entry terms, `N` the
  negative, `u = min(65535 − max(x), 8192)` (`mono_mix_pixel`, `:1357`; documented on `mono_mix_plane_into`, `:1064-1068`). Below `MONO_MIX_FADE_START`
  (57343, `:958`) that is the plain fold rounded half up. The fade acts only where a row
  entry is negative and the camera triple is near white.
- `srgb_linear_plane_f32_into` writes the same pixel's linear sRGB `M·x` **unclamped**
  (`src/color.rs:133-135`, `:827`), so `65535·w·s` is the exact value the mixer rounds,
  wherever the fade is inactive.
- The developed mix is the mono develop of the CA-corrected mixed plane with green's warp
  set (`SPEC-100`, `DEC-088`; `tests/leica_colour.rs:731-826` composes the colour develop the
  same way).

### The design's probe (origin/main 7047c7c, 2026-12-07, Apple M4 Pro, corpus profile)

Run in this design's worktree; the test file and the viewer were then removed from the
tree and saved to the notes folder.

- **Rows.** Every preset's row has a negative entry on the Q2, and four of five on the
  M10 (Green's blue entry is 8861 there, Ortho's red is negative). M10 rows (R, G, B
  entries, 24 fraction bits): Yellow `[8552422, 14578267, -2419383]`, Green
  `[-6278266, 19814092, 8861]`, Orange `[17996823, 10984516, -3643375]`, Red
  `[42571730, 1352910, -6479912]`, Ortho `[-4873691, 11949297, 8932473]`; luminance
  `[7892435, 12937008, 16861]` has none. So, unlike SPEC-123's identity fixture, the presets
  reach the negative-weight fold and the fade on real files.
- **AC2's relation.** On every pixel whose largest linear-sRGB channel is at most 0.875,
  every preset's mixed plane is within one code of `clamp(round(65535·w·s))` on both files
  (zero pixels over one code). Every miss is above 0.875 (M10: 11,004 pixels in
  `(0.875, 1]`, the rest above 1; Q2: 608 and the rest above 1): the fade and the
  clipped highlights, as expected. The pre-registered region is the stricter 0.75: 89.4 %
  of the M10 and 99.6 % of the Q2.
- **AC1's composition.** On both files, for every preset, `develop_with_into` with
  `mono_mix` equals, at every sample, the mixed plane cut to the `ActiveArea`, warped with
  green's consumer set (Q2 only; the M10 has no opcode list), cut to the `DefaultCrop` and
  oriented. A 64-row `mono_mix_plane_rows_into` band equals the plane's rows bit for bit.
- **AC3 and AC4's classes** (sizes and the class means of the six looks, Yellow, Green,
  Orange, Red, Ortho, luminance, in codes; CC0 figures):
  - M10 (a brick factory wall, grass, a white sky). Sky 716,962 px (3.00 %): 9649, 10020,
    9432, 8891, 10554, 9810. Warm 7,170,967 (30.02 %): 8734, 6902, 9870, 12794, 6215, 8434.
    Foliage 173,846 (0.73 %): 13146, 13738, 12692, 11427, 11484, 12614. Neutral 210,807
    (0.88 %): 10168, 10170, 10168, 10165, 10163, 10167.
  - Q2 (a ferry on a river under a blue sky). Sky 32,549,971 (68.61 %): 7714, 8431, 7308,
    6305, 9782, 8107. Warm 723,278 (1.52 %): 3624, 2890, 4080, 5256, 2652, 3513. Foliage
    1,756,742 (3.70 %): 4032, 4226, 3880, 3451, 3381, 3831. Neutral 130,216 (0.27 %): 9218,
    9214, 9221, 9228, 9217, 9218.
  - Zero pixels out of order in any class, zero neutral pixels over the spread bound; the
    largest neutral spread is 0.030 of the pixel's tone on both files (the bound is 0.08).
- **Cost.** `tests/filter_presets_leica.rs` runs in 31 s with both files present, peak
  resident memory 2.3 GB (each file's planes are measured once per test binary). With
  `IRRADIANCE_CORPUS_DIR` unset all six tests pass and AC1 prints `0/2 CC0 file(s)
  present`.
- **The viewer.** The prototype rendered both CC0 files (7 PNGs each, outside the repo);
  the contact sheets show the expected looks (the Q2's sky darkest under Red and lightest
  under Ortho; the M10's brick lightest under Red). It refused `--out ./target/y/z` with
  exit 2 and created nothing.
- **Mutants** (scratch worktree at 7047c7c, never this tree's `src/`;
  `spec-124-design-mutants.txt`): see Failing Tests.

## Goal

Judge the five frozen presets on colour Leica files: committed tier-B checks that each
preset's look on the CC0 M10 and Q2 is its weights applied to the real colour develop, keeps
neutrals neutral and orders measured sky, warm and foliage regions as `DEC-103` promises;
a local viewer that renders the five looks; and a prose judging record, numbers only for
the CC0 files, with any suggested value change recorded as a finding and not applied.

## Inputs

- **Files to read:** `src/color.rs:917-1260` and `:1326-1380` (the mixer, its fade and `FilterPreset`);
  `src/develop.rs:1899` (`develop_with_into`); `src/tone.rs:116` (`encode_srgb8_into`);
  `tests/leica_colour.rs:140-161` and `:731-826` (the tier-B loader and the composition
  shape); `tests/support/corpus.rs` (the manifest reader, `licence` at `:139`);
  `tests/corpus/manifest.toml:680-694`, `:809` (the two CC0 entries).
- **Decisions:** `DEC-103` (items 4 and 5), `DEC-083` (the fold and fade), `DEC-084` and
  `DEC-088` (the developed mix), `DEC-003` (tier B).
- **Notes folder**
  (`~/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`):
  `spec-124-failing-tests.patch` (apply first), `spec-124-design-prototype.diff.txt`
  (lint-clean; may be applied), `spec-124-design-red-on-main.txt`,
  `spec-124-design-mutants.txt`.
- **External APIs:** none. Nothing is downloaded.

## Outputs

- **Files created:**
  - `tests/filter_presets_leica.rs` (tier B; the patch, unchanged).
  - `tests/preset_sheet.rs` (tier A; the patch, unchanged).
  - `tests/support/preset_sheet.rs`: the viewer's pure parts, shared by `#[path]` with the
    example and the tier-A test: `factor_for(w, h, max_side) -> usize`,
    `downscale(src: &[u16], w, h, factor) -> (Vec<u16>, usize, usize)` (box mean, rounded
    half up, partial edge blocks), `sheet(tiles: &[(&[u8], usize, usize)], columns,
    gutter, background: u8) -> (Vec<u8>, usize, usize)`, `png_grey8(pixels: &[u8], w, h)
    -> Vec<u8>` (8-bit grey, filter 0, stored deflate blocks of at most 65535 bytes, no
    dependency), `out_dir_allowed(repo: &Path, out: &Path) -> bool`.
  - `examples/filter-presets.rs`: the viewer.
    `cargo run --release --all-features --example filter-presets -- [--out DIR]
    [--max-side N] FILE...`. `FILE` is a path, or a path under `$IRRADIANCE_CORPUS_DIR`.
    `--out` defaults to `$TMPDIR/irradiance-filter-presets`; `--max-side` defaults to
    1600. Per file it writes `DIR/<stem>/` `luminance.png`, `yellow.png`, `green.png`,
    `orange.png`, `red.png`, `ortho.png` (the developed mix through `develop_with_into`,
    box-downscaled so the longest side is at most `N`, `encode_srgb8_into`) and `sheet.png`
    (the six in a 3 × 2 grid in that order, gutter 16, background 128). It resolves `DIR`
    without creating it (the nearest existing ancestor canonicalised, then the rest) and
    refuses, exit 2, creating nothing, a `DIR` that is the repository
    (`CARGO_MANIFEST_DIR`) or inside it. Exit 1 if a file is missing or fails, else 0.
- **Files modified:**
  - `docs/provenance-ledger.md`: one dev-only row for `tests/support/preset_sheet.rs`,
    drafted below.
  - This spec: `## Judging Record`, filled at build.
- **Nothing in `src/`.** No public item, flag, option, error, `irr` subcommand, `just`
  recipe or dependency; `MONO_MIX_VERSION` stays `"1"` and `DEVELOP_VERSION` `"9"`. No
  CHANGELOG entry (nothing a library user sees).
- **Provenance row** (draft, after the `tests/support/dng_writer.rs` row):
  `| tests/support/preset_sheet.rs — the filter-preset viewer's support (SPEC-124): an integer box downscale, a contact-sheet layout, and an 8-bit greyscale PNG writer (signature, IHDR, one IDAT of zlib-wrapped stored deflate blocks, IEND; CRC-32 and Adler-32) | W3C PNG Specification (Second Edition) / ISO/IEC 15948:2004 §§5, 11.2.2, 12 (signature, chunk layout and CRC, IHDR, filter type 0); RFC 1950 (zlib header, Adler-32); RFC 1951 §3.2.4 (stored blocks); the box mean is our own | public specifications; our own arithmetic | 1 — specification | SPEC-124. Dev-only support for examples/filter-presets.rs; not in the library, no dependency. Written from the specifications; no PNG or zlib implementation was read. Checked by tests/preset_sheet.rs, whose own decoder (a separate implementation in the test) round-trips three sizes, one over 65535 bytes of rows, with a red-proof on a corrupted file. No fuzz target: it reads no untrusted input. |`
  (code spans in backticks as the ledger's other rows have them).

## Acceptance Criteria

Every threshold here is pre-registered from the design probe; a result outside one is
reported, never re-bounded.

- [ ] **AC0 (licence).** `tests/filter_presets_leica.rs` reads only `FILES`, the M10 and
  the Q2; neither path contains `-PB` and the manifest gives each `licence = "CC0-1.0"`.
  Test: `ac0_only_cc0_files_are_read` (tier A: it reads only the manifest).
- [ ] **AC1 (every entry takes every preset).** On each present CC0 file, for each preset
  in `FilterPreset::ALL`: `mono_mix_row` is `Ok`; `mono_mix_plane_into` is `Ok`; a
  `mono_mix_plane_rows_into` band of rows 1000 to 1064 equals the plane's rows bit for bit;
  `develop_with_into` with `mono_mix` set to the preset is `Ok` and equals, **at every
  sample**, the composition: the `ActiveArea` of the mixed plane, green's consumer warp
  (`sensor_geometry_warp(..).consumer()`) over it where the file has one, the
  `DefaultCrop`, the TIFF Orientation table. Test:
  `ac1_every_entry_takes_every_preset_on_the_cc0_leicas`.
- [ ] **AC2 (each look is its weights on the real colour develop).** With `s` the file's
  `srgb_linear_plane_f32_into` output and `w` the weights from the test's own literal copy
  of `DEC-103` item 3 (`TABLE`, never `weights()`), every pixel whose largest channel of `s`
  is at most **0.75** has each preset's mixed value within **one code** of
  `clamp(round(65535·w·s), 0, 65535)`; luminance is checked the same way as a control.
  The region covers at least **0.5** of the plane. Test:
  `ac2_each_look_is_its_weights_on_the_colour_develop`.
- [ ] **AC3 (neutrals keep their tone).** The neutral class: every channel of `s` in
  `(0, 0.75]`, channel mean at least 0.02, largest channel at most **1.04** times the
  smallest. It holds at least **100,000** pixels per file, and on every one the spread of
  the five presets' values is at most `0.08·65535·m + 2` codes, `m` the channel mean. The
  bound is implied by the sum to one: `(w_P − w_Q)·s = (w_P − w_Q)·(s − m)`, at most
  `‖w_P − w_Q‖₁·0.04·m ≤ 0.08·m`, plus two codes of rounding. Test:
  `ac3_neutrals_keep_their_tone_under_every_preset`.
- [ ] **AC4 (the looks order on measured regions).** Pixels with every channel of `s` in
  `(0, 0.75]` and a channel mean of at least 0.02 are classed, first match wins:
  - **sky:** `B ≥ 1.1·G` and `G > R`: Red ≤ Orange ≤ Yellow ≤ luminance ≤ Ortho;
  - **warm:** `R ≥ 1.5·G` and `G ≥ B`: Yellow ≤ Orange ≤ Red, Green ≤ luminance,
    Ortho ≤ luminance;
  - **foliage:** `G ≥ 1.2·R` and `G ≥ 1.2·B`: Red ≤ luminance ≤ Green.

  Each class holds at least **100,000** pixels per file; **every** pixel of a class meets
  its ordering within **one code** per comparison; and the class means meet it
  **strictly**. Each ordering follows from the class's definition and the weights alone (the
  differences of weight rows, exact from `DEC-103`): sky, `O − R = 0.3754(G − R)`,
  `Y − O = 0.1407(G − R) + 0.0039(B − R)`, `L − Y = 0.0683B − 0.0527G − 0.0157R ≥
  0.0225G − 0.0157R`, `T − L = 0.2155B − 0.2126R − 0.0029G`, each positive; warm,
  `R − O = 0.3754(R − G)`, `O − Y = 0.1446R − 0.1407G − 0.0039B ≥ 0.0723G`,
  `L − G = 0.2126R − 0.2602G + 0.0476B ≥ 0.0587G`, `L − T = 0.2126R + 0.0029G − 0.2155B
  ≥ 0.1034B`; foliage, `G − L = 0.2602G − 0.2126R − 0.0476B ≥ 0.0434G`,
  `L − R = 0.4635G + 0.0722B − 0.5357R ≥ 0.0171G`. So with AC2 true a class can only fail
  if a look stops being its weights; the floors keep the claim from being empty. This is
  `DEC-103` item 5's patch ordering (SPEC-123 P2, P4, P5, P6) on real scenes. Test:
  `ac4_the_looks_order_on_measured_regions` (it prints each class's size and means, the
  figures the Judging Record quotes).
- [ ] **AC5 (red-proof, `oracle-must-be-shown-red`).** In process, on the M10, the honest
  data passes AC1 to AC4's checks (the control), and: (a) Red's weights in the belief moved
  to `5316/7103, 1787/7103` (still summing to one) fail AC2; (b) Orange's and Red's planes
  exchanged fail AC2 and AC4; (c) Green's plane replaced by luminance's fails AC4 (foliage's
  strict mean); (d) Yellow's plane brightened by a tenth fails AC3; (e) a class one pixel
  under the floor fails AC4; (f) Red's mixed plane composed fails against Orange's
  developed mix (AC1). Test: `ac5_red_proof_each_check_fails_on_a_perturbation`. At build,
  mutants MT1 to MT3 (Failing Tests) are shown red in a scratch worktree, never in this
  tree's `src/`.
- [ ] **AC6 (the viewer's pure parts).** `png_grey8` round-trips 3 × 2, 1 × 1 and
  301 × 250 (75,250 bytes of rows, two stored blocks) through the test's own decoder;
  `factor_for` and `downscale` match hand-computed values (partial edge blocks, half up);
  `sheet` places tiles at their cells' top-left with gutters and background;
  `out_dir_allowed` refuses the repository and paths inside it and allows a sibling whose
  name starts with the repository's. Red-proof: the decoder rejects a flipped pixel byte
  (CRC), a flipped `NLEN`, a row filter of 1 with both checksums fixed, and a truncated file.
  Tests: `ac6_png_round_trips`, `ac6_downscale_is_the_block_mean`,
  `ac6_sheet_lays_out_the_tiles`, `ac6_output_stays_out_of_the_repository`,
  `ac6_red_proof_the_decoder_rejects_a_corrupted_png`.
- [ ] **AC7 (the viewer runs, and its output stays out of git).** At build, with the
  corpus set: the example renders the M10 and the Q2 by their manifest paths into a
  directory outside the repository, seven PNGs each; `--out` inside the repository (a path
  that does not yet exist under `target/`) exits 2 and creates nothing; `git status`
  afterwards lists no image. Recorded in the handback (commands and exit codes).
- [ ] **AC8 (the Judging Record).** `## Judging Record` below is filled at build:
  - one entry per file (M10, Q2, Q3-PB, M11-PB), each saying for every preset, against
    luminance, whether the look does what its name and `DEC-103` item 5 say, in prose;
  - the CC0 entries may quote AC4's printed class sizes and means;
  - the `-PB` entries quote **no number derived from their pixels** (no value, mean,
    percentage, count or digest) and name no region by a measured figure;
  - a line stating that no weight was changed or tuned, that the `-PB` images were viewed
    only from a directory outside the repository and deleted afterwards, and that nothing
    from them was committed;
  - findings, if any, as `J-N` lines under **Findings** at the end of the record, each with
    the disposition "would go back through SPEC-123's oracle and `DEC-103` item 4 before
    0.3.0; not applied here" (the ship copies them into the spec's Follow-ups table).
- [ ] **AC9 (nothing else moves).** `git diff origin/main -- src/` is empty;
  `tests/leica_colour.rs` and every other existing test are unchanged; `just test` passes
  (SPEC-123's `ac8_no_existing_output_moves` keeps `MONO_MIX_VERSION` `"1"` and
  `DEVELOP_VERSION` `"9"`); the ledger row is added as drafted.

## Judging Record

*Filled at build (AC8), 2026-12-07, on `feat/spec-124-build-judge-filter-presets` (base
`origin/main` ed38328). Prose; numbers only for the CC0 M10 and Q2. Sheets viewed from
`examples/filter-presets.rs` output in a scratch directory outside the repository, the
six looks in the sheet's order: luminance, Yellow, Green (top row); Orange, Red, Ortho
(bottom row). The figures are `ac4`'s printed class sizes and means, in codes, in the
order Yellow, Green, Orange, Red, Ortho, luminance; they equal the design's probe to the
code.*

- **M10 (`f5381888`, CC0).** A brick factory wall over grass under a white sky; the
  colour is muted, so the looks part gently. **Yellow** sits just above luminance on the
  brick (warm 8734 against 8434) and just below it in the little blue sky there is (9649
  against 9810): a mild yellow filter, as named. **Orange** lifts the brick further (9870)
  and darkens the sky further (9432); **Red** lifts the brick most (12794, a little over
  half a stop above luminance), fading the red disc on the grille towards the wall, and
  darkens the sky most (8891). Yellow, Orange and Red step in that order on both classes, as `DEC-103` item 5 promises. **Green** lightens the
  grass (foliage 13738 against 12614) and darkens the brick (6902); the red disc goes
  dark with its white cross standing out. **Ortho** darkens the brick most (6215), turns
  the red disc nearly black and raises the sky above every other look (10554); it also
  darkens the grass below luminance (11484), as a red-blind, blue-heavy band would.
  Neutrals (210,807 px) hold their tone under every look: the five means sit within 7
  codes of each other around 10167. Every look does what its name says.
- **Q2 (`L1000750`, CC0).** A ferry on a river under a clear blue sky that fills most of
  the frame (sky 68.61 %). The sky is the clearest judge: **Red** renders it darkest
  (6305 against luminance's 8107, about a third of a stop), **Orange** (7308) and
  **Yellow** (7714) step back towards luminance, and **Ortho** renders it lightest
  (9782), pale and close to the clouds. The river follows the sky. The ferry's red parts
  go black under **Green** and **Ortho** and lighten through Yellow, Orange and Red (warm
  3624, 4080, 5256 against 2890 and 2652). The bank's vegetation is lightest under
  **Green** (foliage 4226 against 3831) and darkest under Red and Ortho (3451, 3381).
  Neutrals (130,216 px) span 14 codes around 9218. Every look does what its name says.
  Red's sky is darker than luminance's but not the near-black sky a deep red film filter
  gives; that is the limit `DEC-103` item 5 already records ("what non-negativity costs":
  the strongest non-negative red look is the red channel alone, and a sky darker than its
  own red component needs a negative weight `DEC-083` refuses). Judged as the expected
  result of the rule, not as a wrong value.
- **Q3-PB (`leica_q3_01`, viewed locally only).** A large bare tree against a bright,
  partly clouded sky, with a dark evergreen beside the trunk and leaf litter below.
  **Yellow**, **Orange** and **Red** darken the blue gaps of the sky in turn, so the
  clouds behind the branches gain separation, most under Red; the bright overcast parts
  barely change, as a grey should not. **Ortho** pales the sky and flattens the clouds
  into it, the opposite of Red, and **Green** keeps the sky near luminance while lifting
  the evergreen slightly. The trunk, bark and ground are near-neutral and look the same
  under every preset. Every look does what its name says.
- **M11-PB (`leica_m11_01`, viewed locally only).** A brick railway bridge over a street,
  low sun on the brickwork, blue sky with cloud at the upper right, bare trees. **Red**
  lightens the sunlit brick and darkens the blue sky so the clouds stand out; **Orange**
  and **Yellow** do the same less strongly, in that order. **Ortho** darkens the brick and
  pales the sky; **Green** darkens the brick less than Ortho does and keeps the sky close
  to luminance. The white balustrade and the shadowed road stay the same across the six,
  as neutrals should. Every look does what its name says.
- **Attestation.** No weight, `TABLE` entry or threshold was changed or tuned; nothing in
  `src/` changed. The Q3-PB and M11-PB were rendered with `examples/filter-presets.rs`
  only into a scratch directory outside the repository, viewed there as downscaled contact
  sheets, and deleted afterwards. Nothing from them (no image, value, statistic or digest)
  was committed, and no committed test reads them; the two entries above quote no number
  from their pixels.
- **Findings.** None. No look contradicts its name or `DEC-103` item 5 on any of the four
  files, so no value change is suggested. The one observation, Red's sky on the Q2 being
  mild beside a film red filter, is the documented cost of non-negative weights
  (`DEC-103` item 5), not a value finding.

## Failing Tests

Written at design: `spec-124-failing-tests.patch` in the notes folder (968 lines, two new
files). It applies cleanly to `main` at 7047c7c.

- **`tests/preset_sheet.rs`** (tier A). **Red on `main`:** it does not compile
  (`couldn't find file tests/support/preset_sheet.rs`); green on the prototype, 5 passed.
  - `ac6_png_round_trips`, `ac6_downscale_is_the_block_mean`,
    `ac6_sheet_lays_out_the_tiles`, `ac6_output_stays_out_of_the_repository`,
    `ac6_red_proof_the_decoder_rejects_a_corrupted_png`: AC6.
- **`tests/filter_presets_leica.rs`** (tier B, with tier-A `ac0`). **Green on `main` by
  design:** it checks shipped code on real files and needs no `src/` change, so its teeth
  are shown by AC5's in-process red-proof and by the scratch mutants below, not by a red on
  `main`. 6 passed in 31 s with the corpus set; 6 passed (every file skipped by name) with it
  unset.
  - `ac0_only_cc0_files_are_read`: AC0.
  - `ac1_every_entry_takes_every_preset_on_the_cc0_leicas`: AC1.
  - `ac2_each_look_is_its_weights_on_the_colour_develop`: AC2.
  - `ac3_neutrals_keep_their_tone_under_every_preset`: AC3.
  - `ac4_the_looks_order_on_measured_regions`: AC4.
  - `ac5_red_proof_each_check_fails_on_a_perturbation`: AC5.

**Mutants** (design, scratch worktree at 7047c7c with the tier-B file copied in; each a
change to `FilterPreset::weights()` in the scratch `src/color.rs`; `spec-124-design-mutants.txt`):
- **MT1**, Red `5316, 1787, 0 / 7103` (a numerator moved by one, still summing to one):
  2 red, `ac2` (on real pixels) and `ac5` (its control, which uses the honest belief).
- **MT2**, Green replaced by luminance `2126, 7152, 722 / 10000`: 3 red, `ac2`, `ac4`
  (foliage's strict mean), `ac5`.
- **MT3**, Orange's and Red's weights exchanged: 3 red, `ac2`, `ac4`, `ac5`.

Every mutant red. `ac1` stays green under all three, correctly: the developed mix and the
mixed plane move together, and AC1 checks their composition, not the weights.

**Rule-clause map** (`DEC-103`):
- Item 3, the values: AC2 against `TABLE` (MT1, AC5 (a)).
- Item 5, the ordering on scenes: AC4 sky (P5), warm (P2), foliage (P4, P6); AC3 for
  P1 (grey is the same under every preset). AC5 (b), (c), MT2, MT3.
- Item 6, `ALL`'s order and `name()`: `weight_sets()` asserts `ALL` is `TABLE`'s names in
  order before any plane is indexed (MT3 moves values, not names, so AC2 catches it).
- Items 4 and 8 (freeze, licence hygiene): AC0, AC8, AC9; no test reads a `-PB` file.
- The entries (`DEC-083`, `DEC-084`, `DEC-088`): AC1 per preset, and AC5 (f).

**Distinguishing fixtures.** MT1 moves Red's red weight by `1/7103`: `65535·s_R/7103` is
over one code wherever `s_R > 0.11`, which millions of the M10's warm pixels are (class
mean of Red 12794 codes). MT2 (Green as luminance) changes Green's value on every
non-neutral pixel by `(w_L − w_G)·s`, over one code across the sky and foliage, and leaves
foliage's mean equal to luminance's (strict order fails). MT3 exchanges Orange and Red, by
`0.3754·|R − G|`, over one code on every warm pixel. AC5 (d)'s tenth lifts a neutral at the
class's lowest tone (`m = 0.02`, 1311 codes) by 131 codes, past its 107-code bound.

**Moved assertions.** None. No behaviour changes and no existing test is edited.

**Claims about existing code.** Cited inline with `file:line`, read at 7047c7c.

## Non-Goals

- Any change in `src/`: the mixer, its fade, its validation, `FilterPreset`,
  `MONO_MIX_VERSION`, `DEVELOP_VERSION` or any output bit.
- Changing or tuning a preset's value. A judged change is a finding (AC8), and would be
  its own change through SPEC-123's oracle and `DEC-103` before 0.3.0.
- Any committed file, fixture, digest, statistic or test from a `-PB` file; any image of
  any file in the repository.
- An `irr` subcommand, a `just` recipe, a dependency, or a CHANGELOG entry.
- Downloads (filter curves, colour-matching functions, the CIE fallback).
- `tests/leica_colour.rs`'s `-PB`-derived digests (the release stage); the release itself.
- PROJ-007 and PROJ-008 files.

## Notes for the Implementer

- **Apply the patch first** and record the red (`tests/preset_sheet.rs` does not compile).
  Then apply or retype the prototype diff, checking it against this spec.
- **Judge in this order:** the CC0 M10 and Q2 first (their AC4 figures from
  `just test`'s output, or the test run alone with `--nocapture`), then the `-PB` Q3 and
  M11 with the viewer into a directory outside the repository (the default is fine). Look
  at the sheets; write prose; then delete the `-PB` renders.
- **Never tune.** If a look seems wrong, write a `J-N` finding. Do not edit
  `src/color.rs`, `TABLE` or a threshold. A test that disagrees with this spec is reported.
- **The ledger row is drafted above;** put the code spans back in backticks and keep the
  five columns.
- Run `just test` bare with
  `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`.
- **Commit-message bodies are plain prose**: no backticks, arrows, flags or attributes.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Write the viewer's out-of-repository guard against the checkout that holds the
   worktree, not just `CARGO_MANIFEST_DIR`: every cycle here ran in a
   `.claude/worktrees/` worktree, inside the main checkout, so the guard as designed let
   `--out` write into the checkout above it (V-2, fixed at this ship). And size the
   estimate's design share from the last spec's actual design, not below it: SPEC-123's
   design took 15.1M and this one was guessed at 13M; it took 18.2M.

2. **Does any template, constraint, or decision need updating?**
   — No `DEC-*` and no constraint change; no weight moved, so `DEC-103` stands as accepted.
   Two signals: the new process-debt `verify-handoff-assumes-the-build-pr-is-still-open`
   (V-1: PR 485 was merged before the verify started, so the verify's requested base was
   gone), and the new lesson `out-dir-guard-misses-the-checkout-around-a-worktree` (V-2,
   fixed here, N=1). Estimate evidence on `token-estimate-undershoots-corpus-probing-specs`.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. This was STAGE-043's last backlog line; the stage is ready to close. The build's
   note that the Q2's Red sky is milder than a film red filter's is `DEC-103` item 5's
   recorded cost of non-negative weights, not a value finding; whether that is acceptable
   for 0.3.0 is for the maintainer at the STAGE-043 close.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)* The viewer's guard gap (V-2), a local
   example's nit, found by the verify and fixed at this ship. No library, value or test
   defect in any cycle; nothing in `src/` changed.

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — Before, the five presets were checked only on a synthetic identity-matrix fixture;
   now they are checked on real colour Leica files (the CC0 M10 and Q2: every look within
   one code of its weights on 89.4 % and 99.6 % of the plane, neutrals within 0.030 of
   their tone, sky, warm and foliage ordered on every measured pixel), and a local viewer
   renders all five for judging by eye; no library output changed.

## Follow-ups

Raised in the Judging Record (`J-N`, none), HANDOFF-252 (build) and HANDOFF-253 (verify,
`V-N` ids). The design raised none. Nothing in the shipped weights, rule or API is open.

| id | finding | disposition |
|---|---|---|
| `J-*` | The Judging Record's findings: none. No look contradicts its name or `DEC-103` item 5 on the M10, Q2, Q3-PB or M11-PB | none to carry; no value change suggested |
| `V-1` | PR 485 was merged to `main` before the verify started, so the verify PR targeted `main` and its requested base (the build branch) no longer existed | `signal: verify-handoff-assumes-the-build-pr-is-still-open` — new, N=1, process-debt |
| `V-2` | `out_dir_allowed` guards `CARGO_MANIFEST_DIR` only; run from a `.claude/worktrees/` worktree, that is the worktree, so `--out` into the main checkout above it was allowed | `fixed` — at this ship, in `tests/support/preset_sheet.rs` (`guarded_root`: a manifest path with `.claude/worktrees` guards the checkout before it) and `examples/filter-presets.rs` (the guard uses it); test `v2_a_worktree_guards_its_main_checkout` in `tests/preset_sheet.rs`, red with `guarded_root` mutated to return the manifest path; the example run from this ship's worktree with `--out` under the main checkout's `target/` exits 2 and creates nothing. Nothing in `src/`. Also recorded as the lesson `out-dir-guard-misses-the-checkout-around-a-worktree` |
| `V-3` | The build's handback cost (5,764,950 / 4.43) was a floor | `fixed` — re-summed at this ship over the whole transcript, 8,670,116 / 6.20, in the build session and HANDOFF-252's handback; the design and verify floors re-summed the same way |
| build handback note | The Q2's Red sky is darker than luminance's but milder than a film red filter's; the maintainer may want to confirm this is acceptable for 0.3.0 | `DEC-103` item 5's recorded cost of non-negative weights, judged expected in the Judging Record; for the maintainer at the STAGE-043 close, no spec |
