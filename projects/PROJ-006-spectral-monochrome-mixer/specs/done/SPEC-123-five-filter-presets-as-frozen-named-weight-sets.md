---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-123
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
  decisions: [DEC-103, DEC-079, DEC-083, DEC-084, DEC-018]
  constraints: [oracle-must-be-shown-red, test-before-implementation, no-panics-on-untrusted-input]
  related_specs: [SPEC-092, SPEC-093]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-043's <capability>". Optional; null is acceptable.
value_link: "delivers STAGE-043's five named weight sets in the public API, frozen and recorded as approximations, with an oracle that goes red if a value, sum, sign or ordering moves"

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
  tokens_estimate: 42000000       # design 16M + build 10M + verify 11M + ship 5M (S: the prototype is complete and lint-clean at design, so build is transcription plus the ledger, CHANGELOG and semver-check; the stage listed this line as [M] before the rule existed; SPEC-122 S est. 40M)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 15076732
      estimated_usd: 11.67
      duration_minutes: 26
      recorded_at: 2026-12-07
      notes: "FLOOR, measured before the design commit. Design in a side session started by the PROJ-006 orchestrator: a prototype of FilterPreset in the design worktree on main 5550c97, then reverted; the failing tests written as a patch outside the repo and shown red on main (E0432); six mutants in a scratch worktree; DEC-103, this spec, HANDOFF-250 and the build prompt. Transcript dff89b85-f13b-4a1b-87b1-1d164bfba0a7.jsonl, unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 108 + cache-creation 216938 (all 1-hour) + cache-read 10570244 + output 72876, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript span so far. Re-sum at the ship; counted here, so the STAGE-043 orchestration cost must not count this transcript again. RE-SUMMED AT THE SHIP over the whole transcript (69 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 144 + cache-creation 227,350 (all 1-hour) + cache-read 14,768,929 + output 80,309 = 15,076,732, so 11.67 USD at the same per-component prices. Duration is the whole transcript span."
    - cycle: build
      handoff: HANDOFF-250
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 6295191
      estimated_usd: 4.73
      duration_minutes: 35
      recorded_at: 2026-12-07
      notes: "FLOOR, measured before the handback commit. Transcript 7a079208-90ea-4235-873b-c093f3ff840c.jsonl, 30 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents: input 62 + cache-creation 108398 (all 1-hour) + cache-read 4271473 + output 11643, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript span to that point. Re-sum at the ship. RE-SUMMED AT THE SHIP over the whole transcript (41 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 86 + cache-creation 118,826 (all 1-hour) + cache-read 6,157,942 + output 18,337 = 6,295,191, so 4.73 USD, the same figure the verify measured (HANDOFF-251 V-3). Duration is the whole transcript span."
    - cycle: verify
      handoff: HANDOFF-251
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 9944924
      estimated_usd: 7.05
      duration_minutes: 31
      recorded_at: 2026-12-07
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the PR-number commit and the CI wait over transcript 07c8b0c7-35cb-4457-8d19-c2463d805d11.jsonl (50 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 100 + cache-creation 129,472 (all 1-hour) + cache-read 7,675,954 + output 26,468, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x). Verdict approved; V-1 rustdoc nit fixed; V-2 nit and V-3 build-cost re-measure left for the ship. RE-SUMMED AT THE SHIP over the whole transcript (61 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 126 + cache-creation 137,501 (all 1-hour) + cache-read 9,775,877 + output 31,420 = 9,944,924, so 7.05 USD at the same per-component prices. Duration is the whole transcript span."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 5708918
      estimated_usd: 4.48
      duration_minutes: 4
      recorded_at: 2026-12-07
      notes: "Ship in a side session started by the PROJ-006 orchestrator: handback-sync, the design, build and verify transcripts re-summed, DEC-103 accepted with the decisions index, the V-2 rustdoc reword (doc only), the follow-ups table, the reflection, the timeline, archive, the STAGE-043 backlog and count, the brief, and signals. A FLOOR, measured from transcript 5c146a9a-0cae-40c3-9f09-bc50e14292da.jsonl (38 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents) before the gates finished, the commit, the PR and the CI watch: input 76 + cache-creation 124,434 (all 1-hour) + cache-read 5,566,329 + output 18,079 = 5,708,918, so 4.48 USD, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement."
  totals:
    tokens_total: 37025765
    estimated_usd: 27.93
    session_count: 4
shipped_at: 2026-12-07
---

# SPEC-123: five filter presets as frozen named weight sets

## Context

STAGE-043 (PROJ-006) is the project's last feature stage before the 0.3.0 release. The
mixer takes three non-negative rational weights on linear sRGB that sum to exactly one
(`DEC-079`, `DEC-083`), on `mono_mix_row`, `mono_mix_plane_into` and
`mono_mix_plane_rows_into` (`src/color.rs:1042`, `:1086`, `:1127`) and on the developed mix
(`DevelopOptions::mono_mix`, `src/develop.rs:436`, `DEC-084`). This spec is the stage's
first backlog line, the [M] one: name five weight sets, the looks `docs/future-plans.md`
lists as Yellow 495, Green 530, Orange 550, Red 590 and Ortho Blue 470, and publish them
frozen. The second line (judging on colour Leica files) follows it.

The maintainer answered the stage's Open Questions 1 to 4 on 2026-12-07; they bind this
design and `DEC-103` records them:
1. **Source:** our own rule over the sRGB primaries: the BT.709 luminance row scaled per
   filter, renormalised to one. Public specifications only, class 1, nothing fetched; a
   test recomputes the whole table. The CIE 1931 route is a recorded fallback only.
2. **API:** a non-exhaustive enum with `weights()` (the existing `[Rational; 3]`),
   `name()` and an `ALL` list; values frozen once published (a correction is a new
   variant); additions only.
3. **Names:** generic (Yellow, Green, Orange, Red, Ortho); the wavelengths only in
   rustdoc, worded as an approximation; no trademark in an identifier.
4. **Judging** belongs to the second spec. Carried here: no value may be chosen or tuned
   while looking at a Photography Blog (`-PB`) file.

Question 5 (the existing `-PB`-derived digests in `tests/leica_colour.rs`) is deferred to
the release stage and not touched.

**What the mixer actually validates** (`mix_weights`, `src/color.rs:1163`): every
denominator positive and every numerator non-negative, in channel order, then
`n0·d1·d2 + n1·d0·d2 + n2·d0·d1 == d0·d1·d2` in `i128`; each weight becomes `f64` by one
division (`:1190`). `Rational` is `{ num: i32, den: i32 }` with
`Debug, Clone, Copy, PartialEq, Eq` (`src/ifd.rs:662-670`) and no normalisation, so
equality is field for field. There is no further constraint on the "DEC-083 fixed-point
row": the row is `⌊(wᵀ·M)_i·2^24 + 0.5⌋` (`:1016-1041`), which any weights in `[0, 1]`
fit for a real colour matrix.

### The rule and the table (`DEC-103` items 2 and 3)

`w_i = Y_i·t_i / Σ_j Y_j·t_j`, with `Y` the BT.709 row `[2126, 7152, 722]/10000`, and
`t_i` the fraction of primary `i`'s nominal band (red `[600, 700)` nm, green `[500, 600)`,
blue `[400, 500)`) that an ideal filter passes. A long-pass at cut-on `c` passes `[c, ∞)`;
a band-pass at centre `c` passes `[c − 50, c + 50)`.

- **Yellow**, long-pass 495: `t = 1, 1, 1/20`; `[21260, 71520, 361] / 93141`
  (0.2283, 0.7679, 0.0039).
- **Green**, band-pass 480 to 580: `t = 0, 4/5, 1/5`; `[0, 14304, 361] / 14665`
  (0, 0.9754, 0.0246).
- **Orange**, long-pass 550: `t = 1, 1/2, 0`; `[1063, 1788, 0] / 2851`
  (0.3729, 0.6271, 0).
- **Red**, long-pass 590: `t = 1, 1/10, 0`; `[5315, 1788, 0] / 7103`
  (0.7483, 0.2517, 0).
- **Ortho**, band-pass 420 to 520: `t = 0, 1/5, 4/5`; `[0, 894, 361] / 1255`
  (0, 0.7124, 0.2876).

Each set is written over its common denominator, the four numbers with no common factor;
that form, not only the value, is pinned. Yellow, Orange and Red are long-pass cut-ons:
red rises and blue falls through them. Green is a band-pass on the green primary: it
lightens foliage, turns red black and keeps less blue than luminance. Ortho is a band-pass
on the blue primary, the orthochromatic look: red-blind, blue well above luminance.

**Non-negativity.** The rule multiplies non-negative factors and never asks for a negative
weight. Four weights sit exactly on the zero floor by the rule's own value (Green's and
Ortho's red, Orange's and Red's blue). The strongest red non-negative weights allow is the
red channel alone, `[1, 0, 0]`, and Red (0.7483) is inside it; the strongest blue is
`[0, 0, 1]`, and Ortho (0.2876) is inside it. No target is unreachable. A look stronger
than one channel alone (a sky darker than its own red component, as a deep red or infrared
filter can give on film) would need a negative weight, which `DEC-083` refuses; it is
recorded in `DEC-103` item 5 and not attempted.

### The design's probe (`origin/main` 5550c97, 2026-12-07, Apple M4 Pro)

A prototype (the enum, its rustdoc and the table, inserted in `src/color.rs` before
`mix_row_build`'s doc at `:1146`) and the failing tests, in this design's worktree, then
reverted. Mutants ran in a scratch worktree only.

- **Red on `main`:** the patch applies cleanly; `tests/filter_presets.rs` does not compile
  (`E0432`, unresolved import `irradiance::color::FilterPreset`).
- **Green on the prototype:** 10 passed (8 new tests and SPEC-093's two support tests
  pulled in by `#[path]`), and the rustdoc example passes. `just lint-ci`,
  `cargo fmt --check`, `just lint-no-allow` and `just doc-check` exit 0.
- **The patch fixture.** `ForwardMatrix1 = (S·B)⁻¹` to six decimals (`S`, `B` the committed
  `SRGB_FROM_XYZ_D65` and `BRADFORD_D50_TO_D65`, `src/color.rs:228`, `:240`) and
  `AsShotNeutral` 1, 1, 1 make the camera to linear-sRGB matrix the identity to 1.8e-6 per
  entry (computed at design), so a flat patch's camera triple is its linear-sRGB colour.
  Every preset's mono at every patch centre was within one code of the exact rational
  value, on both paths. Measured centres (Yellow, Green, Orange, Red, Ortho) over grey,
  red, green, blue, sky, foliage, skin:
  `[39321, 8975, 30193, 152, 19969, 14433, 29189]`,
  `[39321, 0, 38353, 968, 22598, 17153, 26106]`,
  `[39321, 14661, 24660, 0, 18587, 12589, 31101]`,
  `[39321, 29423, 9898, 0, 15307, 7668, 36022]`,
  `[39321, 0, 28010, 11311, 30642, 13706, 24957]`.
- **Mutants** (scratch worktree; `spec-123-design-mutants.txt`): M1 Red's red numerator +1
  (6 tests red); M2 Ortho in a non-lowest form of the same value (4); M3 Yellow's name spelt
  Orange (4); M4 `ALL` lists Red before Orange (5); M5 Green replaced by luminance (6); M6
  Orange's and Red's weights exchanged (6). Every mutant red.
- **A finding the red-proof turned up:** moving the red band's lower edge (600 to 610 nm)
  does not change the table, because no window ends inside the red band. The red-proof
  perturbs the green band's edge instead (500 to 510 nm, which moves Orange and Red).

## Goal

Publish `irradiance::color::FilterPreset`, five frozen named weight sets that every mixer
entry and the developed mix accept, derived by `DEC-103`'s stated rule and recorded as
approximations. An oracle recomputes, pins and orders them and checks them analytically on
synthetic patches, and goes red if any value, form, sum, sign or ordering moves.

## Inputs

- **Files to read:** `src/color.rs` (the mixer section, `:917-1270`: `mono_mix_row`,
  `mix_weights`, `weight_to_f64`, the `MONO_MIX_*` constants); `src/ifd.rs:655-670`
  (`Rational`); `src/develop.rs:380-450` (`DevelopOptions::mono_mix`);
  `tests/mono_mix.rs` and `tests/support/developed_mix.rs` (the fixture and oracle shapes
  the new test reuses); `docs/provenance-ledger.md:68` (the mixer's row);
  `CHANGELOG.md:9-31` (`[Unreleased]` "Added").
- **Decisions:** `DEC-103` (this spec's), `DEC-079` (weights on linear sRGB), `DEC-083`
  item 1 (the weight check), `DEC-084` (the developed mix), `DEC-018` (full scale).
- **Notes folder** (`~/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`):
  `spec-123-failing-tests.patch` (apply first), `spec-123-design-prototype.diff.txt`
  (lint-clean, may be applied), `spec-123-design-red-on-main.txt`,
  `spec-123-design-mutants.txt`.
- **External APIs:** none. Nothing is downloaded.

## Outputs

- **Files created:** `tests/filter_presets.rs` (the failing-tests patch, unchanged).
- **Files modified:**
  - `src/color.rs`: `FilterPreset` and its `impl`, after `mono_mix_plane_rows_into` and
    before `mix_row_build` (the prototype's place); the module doc's mixer paragraph
    (`:132-165`) gains one sentence pointing at the presets.
  - `docs/provenance-ledger.md`: one new row after the mixer's row (`:68`), drafted below.
  - `CHANGELOG.md`: one `[Unreleased]` "Added" entry, drafted below.
- **New public items** (`irradiance::color`), additions only:
  - `#[non_exhaustive] pub enum FilterPreset { Yellow, Green, Orange, Red, Ortho }`,
    `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]`;
  - `pub const ALL: &'static [FilterPreset]`, order Yellow, Green, Orange, Red, Ortho;
  - `pub const fn weights(self) -> [Rational; 3]`, `#[must_use]`, the table above;
  - `pub const fn name(self) -> &'static str`, `#[must_use]`: `"Yellow"`, `"Green"`,
    `"Orange"`, `"Red"`, `"Ortho"`.
- **No** new flag, option, error, `irr` subcommand or example; no change to any existing
  item, so no `MONO_MIX_VERSION` or `DEVELOP_VERSION` bump.
- **Rustdoc** (in the prototype): the enum's first paragraph says "approximation, not a
  real filter's response"; it states the rule, the bands, each preset's window, factors and
  weights in one table, the freeze and the advice to store resolved weights; each variant's
  doc gives its nominal wavelength "in the spirit of" a filter type, what it emphasises,
  and ends "An approximation, not a real filter's response." A runnable example uses
  `FilterPreset::Red`.
- **Provenance row** (draft; `docs/provenance-ledger.md`, after `:68`):
  `| src/color.rs — the filter presets (FilterPreset: five frozen linear-sRGB weight sets for the mono mixer, an approximation of filter looks, not a filter's measured response) | ITU-R BT.709 (the luminance row 0.2126, 0.7152, 0.0722) on the IEC 61966-2-1 linear-sRGB primaries, already ledgered for src/color.rs and src/tone.rs; the rule (passed fraction of each primary's nominal 100 nm band under an ideal long-pass or 100 nm band-pass window at the nominal wavelength, renormalised) and the band edges are our own (DEC-103) | public specifications; our own arithmetic | 1 — specification | SPEC-123, DEC-103. An approximation: three weights on sRGB primaries cannot reproduce a spectral cut, and a DNG carries no spectral sensitivity. No filter datasheet, colour-matching-function table or image was read or fetched; no value was chosen or tuned on a Photography Blog (-PB) file. tests/filter_presets.rs recomputes the whole table from the rule in exact rational arithmetic, pins each numerator and denominator, checks the ordering and checks synthetic patches through both mixer paths; red-proof in-process (perturbed table, rule and weights each fail). No fuzz target: no new input surface. |`
  (with the code spans in backticks as the ledger's other rows have them).
- **CHANGELOG** (draft, `[Unreleased]` "Added", first entry):
  `- **Filter presets** (SPEC-123, STAGE-043, PROJ-006, DEC-103): color::FilterPreset, five named, frozen linear-sRGB weight sets for the mono mixer and the developed mix (Yellow, Green, Orange, Red and Ortho), with weights(), name() and ALL. Each is an approximation of a filter look, not a real filter's response, derived by a stated rule from the BT.709 luminance row and recorded in the provenance ledger. A preset's weights never change once published; a correction will be a new variant. Additive; no existing output, MONO_MIX_VERSION or DEVELOP_VERSION changes.`
  (code spans in backticks).

## Acceptance Criteria

Every threshold here is pre-registered; a result outside one is reported, not re-bounded.

- [ ] **AC1 (pins).** `FilterPreset::ALL` is exactly Yellow, Green, Orange, Red, Ortho;
  each preset's `name()` is its variant's spelling; each `weights()` equals the table in
  Context **field for field** (numerator and denominator); `weights()` and `name()` are
  `const`. Test: `ac1_the_table_is_pinned_exactly`. A mismatch is reported, never re-pinned
  (`DEC-103` item 4).
- [ ] **AC2 (form, and every entry takes it).** Each set has positive denominators,
  non-negative numerators, one common denominator equal to the numerators' sum, and no
  common factor of all four numbers. On the patch fixture, `mono_mix_row`,
  `mono_mix_plane_into`, `mono_mix_plane_rows_into` (a band equal to the plane's rows) and
  the developed mix (both develop entries, through `developed`) accept every preset; a zero
  weight folds to a row entry of at most 64 in magnitude (the fixture's matrix is 1.8e-6
  off the identity). Test: `ac2_every_preset_is_well_formed_and_every_entry_takes_it`.
- [ ] **AC3 (the rule recomputes the table).** From `DEC-103` item 2's inputs alone (the
  BT.709 row, the three bands, the five windows), exact rational arithmetic in the test
  gives the passed fractions in Context and the whole table, in the frozen form. Test:
  `ac3_the_rule_recomputes_the_table`.
- [ ] **AC4 (weight ordering, O1 to O7).** O1 red rises strictly Yellow < Orange < Red,
  Yellow's above luminance's; O2 Yellow's blue is above zero and below luminance's, Orange's
  and Red's are zero; O3 Green's green is the largest of the five and above luminance's,
  Red's the smallest and below luminance's; O4 Ortho's blue is the largest of the five and
  above luminance's, and Ortho has no red; O5 Red's red is the largest of the five; O6 Green
  has no red and less blue than luminance; O7 the five sets are distinct and none is
  luminance. Exact comparisons. Test: `ac4_the_weights_keep_their_ordering`.
- [ ] **AC5 (patches, sensor geometry).** On the synthetic patch fixture (seven 12 x 12
  flat linear-sRGB patches, values in fifths and fifteenths so `65535·t` is an integer,
  all at most 4/5 so no channel reaches the fade band), `mono_mix_plane_into`'s value at
  every patch centre is within **one code** of `Σ w_i·65535·t_i` computed exactly
  (design bound 0.82: matrix 2e-6, row 2^-24, the final half code). And P1 to P6 hold on
  the measured centres: P1 grey is 39321 ± 1 under every preset; P2 the red patch is
  Yellow < Orange < Red and at most 1 under Green and Ortho; P3 the blue patch is brightest
  under Ortho and at most 1 under Orange and Red; P4 the green patch is brightest under
  Green; P5 the sky is Red < Orange < Yellow < luminance < Ortho; P6 foliage is lighter
  than luminance under Green and darker under Red. Test:
  `ac5_patches_through_the_sensor_geometry_mix`.
- [ ] **AC6 (patches, developed mix).** On the patch fixture with default options (no
  `ActiveArea`, no crop, Orientation 1, no warp), every preset's developed mix equals its
  mixed plane pixel for pixel, so AC5's one-code check and P1 to P6 hold on it too. On
  SPEC-093's fixture (ii) (`odd_warped`: odd `ActiveArea`, crop, `WarpRectilinear`) at
  Orientations 1 and 6, both framings, every preset's developed mix equals SPEC-093's
  oracle (the mono develop of the mixed plane). Test:
  `ac6_patches_through_the_developed_mix`.
- [ ] **AC7 (red-proof, `oracle-must-be-shown-red`).** In-process, the honest table the
  green control: (a) a numerator moved by one fails the pins, the sum and the rule; (b) the
  same value in a non-lowest form fails the pins and the form; (c) a negative weight fails
  the form; (d) Orange and Red exchanged fail the pins and the ordering; (e) the rule with
  Yellow's cut-on at 500, with the green band starting at 510, or with an equal-weight row
  in place of BT.709 derives a different table; (f) Red's red and green exchanged (still
  summing to one) fails the analytic patches, and the measured ordering fails when Orange's
  and Red's centres are swapped. Test: `ac7_red_proof_each_check_fails_on_a_perturbation`.
  At build, mutants M1 to M6 (Context) are shown red in a scratch worktree, never in this
  tree's `src/`, naming the failing tests.
- [ ] **AC8 (additions only).** `MONO_MIX_VERSION` is `"1"` and `DEVELOP_VERSION` `"9"`
  (`ac8_no_existing_output_moves`); `just test` passes with no other test changed;
  `just semver-check` against the published 0.2.x reports only added items (run at build;
  record its output in the handback; if the recipe needs a fetch from crates.io, ask the
  maintainer first).
- [ ] **AC9 (documentation and records).** The rustdoc says "approximation, not a real
  filter's response" on the enum and on every variant, carries the rule and the table, and
  names no maker or trademark; `just doc-check` exits 0. The provenance row and the
  CHANGELOG entry are added as drafted. No identifier contains a wavelength.

## Failing Tests

Written at design: `spec-123-failing-tests.patch` in the notes folder (858 lines, one new
file). It applies cleanly to `main` at 5550c97 and fails to compile there (`E0432`). The
build makes it pass without editing it.

- **`tests/filter_presets.rs`** (tier A only; no corpus, no `-PB` file)
  - `ac1_the_table_is_pinned_exactly`: AC1, against the literal `PINS`.
  - `ac2_every_preset_is_well_formed_and_every_entry_takes_it`: AC2.
  - `ac3_the_rule_recomputes_the_table`: AC3, through `decided_rule`, `passed` and
    `rule_table`, written with an `i128` rational type in the test, sharing no code with the
    crate.
  - `ac4_the_weights_keep_their_ordering`: AC4, `ordering_holds`.
  - `ac5_patches_through_the_sensor_geometry_mix`: AC5, `patches_hold` and
    `patch_ordering_holds`.
  - `ac6_patches_through_the_developed_mix`: AC6, through `tests/support/developed_mix.rs`'s
    `developed`, `mixed_plane`, `oracle_of_mixed` and `odd_warped`.
  - `ac7_red_proof_each_check_fails_on_a_perturbation`: AC7.
  - `ac8_no_existing_output_moves`: AC8's constants.
- **The rustdoc example** on `FilterPreset` (in the prototype): `Red`'s first weight,
  `name()` and `ALL.len()`.

**Rule-clause map** (`DEC-103`):
- Item 2, the luminance row, each band and each window: AC3 (a changed input derives a
  different table; AC7 (e) shows three). The red band's lower edge is the one input that
  cannot move the table (no window ends inside it); that is a property of the rule,
  recorded in the DEC's Consequences, not a gap.
- Item 3, the common-denominator lowest-terms form: AC1 (field-for-field pins), AC2 (form),
  AC7 (b) and mutant M2.
- Item 4, the freeze: AC1's pins, M1.
- Item 5, the ordering claims: AC4 (O1 to O7) and AC5 (P1 to P6), AC7 (d) and (f), M5, M6.
- Item 6, `ALL`'s order and type, `name()`, `const`: AC1, M3, M4; `ALL` as a slice is
  checked by its type in AC1's comparison with a slice literal.
- Item 7, additions only: AC8.
- Item 8, licence hygiene: every fixture is synthetic; no test reads the corpus.

**Distinguishing fixtures.** M1, M2 and M6 change values or forms that AC1 compares
directly. M3 changes a name AC1 compares and AC4 looks up. M4 changes `ALL`'s order, which
AC1 compares and AC5 and AC6 index by position. M5 (Green as luminance) breaks O3 and P4
(the green patch is no longer brightest under Green: luminance's green 0.7152 is below
Yellow's 0.7679). In AC5, Red with red and green exchanged moves the red patch from 29423
to about 9898, far past one code. The swap test of `patch_ordering_holds` exchanges Orange's
and Red's centres, which breaks P2 and P5.

**Moved assertions.** None. No existing behaviour changes; no existing test is edited.

**Claims about existing code.** Cited inline above with `file:line`, read at 5550c97.

## Non-Goals

- Any change to the mixer, its check, its row, its fade, `MONO_MIX_VERSION` or
  `DEVELOP_VERSION`; negative weights; a slider or per-image parameter.
- Judging the looks on colour Leica files (the stage's second spec), and any tier-B test.
- Parsing a preset from a name (`FromStr`), serde, or a `Display` impl.
- An `irr` subcommand or an example program (the second spec may add a local example for
  judging).
- Any download, the CIE route, or any manufacturer data.
- `tests/leica_colour.rs`'s `-PB`-derived digests (Open Question 5, the release stage).
- PROJ-007 and PROJ-008 files.

## Notes for the Implementer

- **Apply the patch first** and record the red (`E0432`), then apply or retype the
  prototype diff. Check it against this spec rather than trusting it.
- **Do not tune.** If a test disagrees with the table, the table in the spec and `DEC-103`
  is the contract: report it. Never look at a `-PB` file for this spec.
- **The ledger and CHANGELOG lines are drafted above;** put the code spans back in
  backticks, keep the ledger table's five columns, and keep the "approximation" word in
  both.
- **`just semver-check`** may need the published crate; if that means a download, ask the
  maintainer before running it (stage rule: download nothing without the OK) and say so in
  the handback.
- **Commit-message bodies are plain prose**: no backticks, arrows, flags or attributes.
- Use `just test` bare (the recipe passes `--all-features`) with
  `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Write the variant rustdoc in terms of the final weight, not the rule's passed
   fraction: Orange's "halves green" and Red's "keeps a tenth of green" read as weights
   while they were `t`, and Red's green weight is about a third of luminance's, not a
   tenth (V-2, reworded at this ship). And pre-register a mutant's expected red count from
   the form it will actually be written in (M5 in a non-lowest form turned seven tests red,
   not the designed six).

2. **Does any template, constraint, or decision need updating?**
   — `DEC-103` is accepted at this ship, with an acceptance note. No template or
   constraint change now. Both the build and the verify ran `cargo semver-checks` offline
   against the published crate already in the local cargo registry cache
   (`--baseline-root`, `CARGO_NET_OFFLINE=true`) and asked for that form in
   `just semver-check`'s comment; recorded as the new signal
   `semver-check-recipe-does-not-name-the-offline-baseline` for the next hygiene patch or
   the 0.3.0 release stage. Estimate evidence on `token-estimate-undershoots-corpus-probing-specs`.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. STAGE-043's second spec, judging the presets on the CC0 colour Leica
   files, is already in the stage backlog and is next; if judging moves a value, the
   change goes back through `DEC-103` and this spec's oracle before 0.3.0 freezes it.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)* Two rustdoc nits only (V-1 the zero
   weights' written form, V-2 the passed fraction worded as a weight). No value, rule,
   API or output defect was found in any cycle.

## Follow-ups

Raised in HANDOFF-250 (build, none of its own) and HANDOFF-251 (verify, `V-N` ids). The
design raised none. Nothing in the shipped values, rule or API is open.

| id | finding | disposition |
|---|---|---|
| `V-1` | The enum's rustdoc table wrote the four zero weights as a bare `0`, while `DEC-103` item 3 and the code write them over the common denominator | `fixed` — in the verify, PR 482 (`0/14665`, `0/2851`, `0/7103`, `0/1255` in `src/color.rs`'s `FilterPreset` table) |
| `V-2` | Orange's and Red's variant docs ("halves green against red", "keeps a tenth of green") describe the passed fraction `t`, not the final weight (Red's green weight is 0.2517, about a third of luminance's 0.7152) | `fixed` — at this ship, doc only: the two variant lines in `src/color.rs` now say the filter passes half (a tenth) of green's band and give the resulting weights (Orange green 0.63 below luminance's, red 0.37 above; Red red 0.75, green 0.25 about a third of luminance's). No value, rule, name or API changed |
| `V-3` | The build's handback cost (4,391,576 / 3.51) was a floor; the verify measured 6,295,191 / 4.73 | `fixed` — re-summed at this ship over the whole transcript, 6,295,191 / 4.73, recorded in the build session |
| build and verify reflections | `just semver-check` resolves its baseline from crates.io; both cycles ran it offline with `--baseline-root` on the cached published crate and asked for that form in the recipe's comment | `signal: semver-check-recipe-does-not-name-the-offline-baseline` — new, N=2 (build and verify), for the next hygiene patch or the 0.3.0 release stage |
