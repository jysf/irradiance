---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-103
  type: decision
  confidence: 0.8
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-006
repo:
  id: irradiance

created_at: 2026-12-07
supersedes: null
superseded_by: null
status: accepted                   # proposed by SPEC-123's design (2026-12-07); accepted at the SPEC-123 ship, 2026-12-07 (verify HANDOFF-251 approved it); jysf accepts by merging the ship PR
deciders: [jysf, claude]           # jysf chose the source, the API shape and the names (STAGE-043 Open Questions 1 to 3, answered 2026-12-07); claude derived the rule's numbers

affected_scope:
  - src/color.rs
  - tests/filter_presets.rs
  - docs/provenance-ledger.md
  - CHANGELOG.md

tags:
  - mono-mix
  - filter-presets
  - stage-043
  - api-contract
  - provenance
---

# DEC-103: filter presets are frozen weight sets from BT.709 luminance times an ideal filter's passed band

## Decision

Eight rules for STAGE-043's five filter presets. Items 1, 4 and 6 record the maintainer's
answers to the stage's Open Questions 1 to 3 (2026-12-07); items 2, 3 and 5 are the
numbers this design derived from them.

1. **The source is our own rule over the linear-sRGB primaries** (Open Question 1, answer
   (a)). Its only inputs are public specifications: the ITU-R BT.709 luminance row and the
   IEC 61966-2-1 linear-sRGB primaries, both already ledgered for `src/color.rs` and
   `src/tone.rs`. Nothing is downloaded. Provenance class 1. Each preset is recorded as an
   approximation, not a filter's measured response. The fallback, if judging on the CC0
   files (STAGE-043's second spec) finds the looks wanting, is answer (b): idealised filter
   shapes crossed with the CIE 1931 colour-matching functions. That needs the CIE table's
   licence read and a fetch the maintainer approves, and it is not taken now.

2. **The rule.** For each preset, each primary's weight is its BT.709 luminance weight
   times the fraction of that primary's nominal band an ideal filter passes, renormalised
   to sum to one:

   `w_i = Y_i·t_i / (Y_R·t_R + Y_G·t_G + Y_B·t_B)`, with
   - `Y = [2126/10000, 7152/10000, 722/10000]` (BT.709, on linear sRGB);
   - the nominal bands, our own convention: red `[600, 700)` nm, green `[500, 600)`,
     blue `[400, 500)`;
   - `t_i = |band_i ∩ window| / 100`, the length of the band the ideal filter's pass
     window covers, as a fraction of the band;
   - the windows: a long-pass filter at cut-on `c` passes `[c, ∞)`; a band-pass filter at
     centre `c` passes `[c − 50, c + 50)`.

   | Preset | Shape | Window (nm) | `t_R, t_G, t_B` |
   |---|---|---|---|
   | Yellow | long-pass, cut-on 495 | `[495, ∞)` | 1, 1, 1/20 |
   | Green | band-pass, centre 530 | `[480, 580)` | 0, 4/5, 1/5 |
   | Orange | long-pass, cut-on 550 | `[550, ∞)` | 1, 1/2, 0 |
   | Red | long-pass, cut-on 590 | `[590, ∞)` | 1, 1/10, 0 |
   | Ortho | band-pass, centre 470 | `[420, 520)` | 0, 1/5, 4/5 |

   The wavelengths are the nominal ones `docs/future-plans.md` lists. They are inputs to
   this rule only, and they appear in rustdoc, never in an identifier (item 6).

3. **The resulting weights, exact, and their written form.** Each set is written over its
   common denominator, the four numbers with no common factor:

   | Preset | `[R, G, B]` | Approximately |
   |---|---|---|
   | Yellow | `21260/93141, 71520/93141, 361/93141` | 0.2283, 0.7679, 0.0039 |
   | Green | `0/14665, 14304/14665, 361/14665` | 0, 0.9754, 0.0246 |
   | Orange | `1063/2851, 1788/2851, 0/2851` | 0.3729, 0.6271, 0 |
   | Red | `5315/7103, 1788/7103, 0/7103` | 0.7483, 0.2517, 0 |
   | Ortho | `0/1255, 894/1255, 361/1255` | 0, 0.7124, 0.2876 |

   Every value meets `DEC-083` item 1 as `src/color.rs`'s `mix_weights` checks it: a
   positive denominator, a non-negative numerator, and the three summing to exactly one by
   `i128` cross-multiplication. Every numerator and denominator fits an `i32`. The form
   (numerator and denominator, not only the value) is what is frozen and pinned.

4. **Frozen once published** (Open Question 2's freeze). After 0.3.0 publishes a preset,
   its weights never change, nor its name. A correction is a new variant, never an edit.
   An exact-pin test enforces this; a mismatch there is reported, never re-pinned. Before
   0.3.0, the second spec's judging may move a value, but only through this DEC (amended)
   and the first spec's oracle, rule test included. onyx stores resolved weights, never a
   preset name, so it is safe either way. Other callers are not, which is why the value is
   frozen.

5. **Each preset's shape, and the ordering it promises.** Yellow, Orange and Red are
   long-pass cut-ons: they take blue away first, then green, so red emphasis rises and blue
   falls through them. Green and Ortho are not long-pass and are modelled as band-passes
   one primary-band wide:
   - **Green** (centre 530) passes most of the green band and a fifth of the blue. It
     emphasises green (foliage lightens), drops red to nothing (red goes black) and keeps
     less blue than luminance.
   - **Ortho** (centre 470) passes most of the blue band and a fifth of the green. It is
     the orthochromatic look: red-blind, blue raised well above luminance, so a blue sky
     goes light and red goes black.

   The ordering claims the oracle enforces (SPEC-123 AC4 and AC5):
   - red rises strictly Yellow < Orange < Red, each above luminance's 0.2126, and Red's is
     the largest of the five;
   - blue falls from Yellow (above zero, below luminance's 0.0722) to exactly zero at
     Orange and Red;
   - Green's green is the largest of the five and above luminance's; Red's is the smallest
     and below it;
   - Ortho's blue is the largest of the five and above luminance's; Ortho and Green have
     no red;
   - the five sets are distinct, and none is luminance;
   - on synthetic linear-sRGB patches: grey is the same under every preset; a red patch
     brightens Yellow < Orange < Red and is black under Green and Ortho; a blue patch is
     brightest under Ortho and black under Orange and Red; a green patch is brightest
     under Green; a blue sky darkens Red < Orange < Yellow < luminance < Ortho; foliage is
     lighter than luminance under Green and darker under Red.

   **What non-negativity costs.** The rule multiplies non-negative factors, so it never
   asks for a negative weight. Four weights land exactly on the zero floor (Green's and
   Ortho's red, Orange's and Red's blue); that is the rule's value, not a clip. The
   strongest red look non-negative weights can give is the red channel alone, `[1, 0, 0]`,
   and Red (0.7483 red) is inside it; the strongest blue is `[0, 0, 1]`, and Ortho (0.2876
   blue) is inside it. So no preset is unreachable under `DEC-083`. What is out of reach is
   a look stronger than one channel alone, for example a blue sky rendered darker than its
   own red component, as a deep red or infrared filter can do on film. That would need a
   negative green or blue weight, which `DEC-083` refuses and onyx does not need. It is
   recorded here and not attempted.

6. **The API: a non-exhaustive enum** (Open Questions 2 and 3, answers (a) and (a)). In
   `irradiance::color`:
   - `#[non_exhaustive] pub enum FilterPreset { Yellow, Green, Orange, Red, Ortho }`,
     deriving `Debug, Clone, Copy, PartialEq, Eq, Hash`;
   - `pub const fn weights(self) -> [Rational; 3]`, the existing `ifd::Rational`, ready for
     `mono_mix_row`, `mono_mix_plane_into`, `mono_mix_plane_rows_into` and
     `DevelopOptions::mono_mix`;
   - `pub const fn name(self) -> &'static str`, the variant's spelling;
   - `pub const ALL: &'static [FilterPreset]`, in the order Yellow, Green, Orange, Red,
     Ortho. A slice, not `[FilterPreset; 5]`, so a later preset is appended without
     changing the item's type.

   Generic names only: no wavelength and no maker's trademark in an identifier. No `irr`
   subcommand and no example change (SPEC-092's design decided against an `irr` hook; the
   stage keeps that). No parsing from a name (`FromStr`): onyx stores weights, and a
   caller that wants names can match on `ALL`.

7. **Additions only.** The presets are values passed through the shipped mixer. No mixer
   arithmetic, signature, check or output bit changes, so neither `MONO_MIX_VERSION`
   (`"1"`) nor `DEVELOP_VERSION` (`"9"`) moves, and `cargo semver-checks` against 0.2.x
   reports additions only.

8. **Licence hygiene.** No preset value may be chosen or tuned while looking at a
   Photography Blog (`-PB`) file, which has no licence. The values above came from the
   rule alone, with no image looked at. Tuning, if any, uses only the CC0 LEICA-M10 and
   LEICA-Q2 files or synthetic patches. A `-PB` file may confirm a look by eye, recorded as
   prose, and never changes a value. Every committed fixture for the presets is synthetic.

## Context

STAGE-043 (PROJ-006) names the five filter looks the brief promises as weight sets for the
mixer `DEC-079`, `DEC-083` and `DEC-084` shipped. A DNG carries no spectral sensitivity,
so a preset can only be an approximation on the linear-sRGB primaries, one set for every
body (`DEC-079`). The stage's framing (PR 479) listed four sources and three API shapes;
the maintainer chose on 2026-12-07.

The design's probe (SPEC-123, `origin/main` 5550c97): a prototype of item 6 with the
table of item 3, and the failing tests, passed all ten tests and the lints (`lint-ci`,
`fmt --check`, `lint-no-allow`, `doc-check`). On a fixture whose camera to linear-sRGB
matrix is the identity to 1.8e-6, every preset's mono at every patch centre was within
one code of the exact value, through both the sensor-geometry mix and the developed mix.
Six mutants of the table, names and order were each caught by four to six tests.

## Alternatives Considered

- **(b) CIE 1931 colour-matching functions crossed with idealised filter shapes.** Closer
  to physics, but the table's licence (believed CC BY-SA 4.0, unconfirmed) needs reading
  before a derived table goes under MIT OR Apache-2.0, and it needs a download. Kept as the
  fallback (item 1).
- **(c) Manufacturer transmission curves** (Schott, Kodak Wratten). Copyrighted, with no
  open licence known. Rejected.
- **(d) Hand-chosen weights with no rule.** Class 1 too, but the oracle could only pin and
  order them; nothing could recompute them. Rejected: the rule test is the stronger guard.
- **A scale factor per filter chosen by eye, then renormalised**, instead of the passed
  band fraction. Also allowed by the maintainer's answer. The band fraction was preferred
  because every factor then follows from the stated wavelength, so the rule test
  recomputes the factors as well as the weights, and nothing in the table is a free
  choice.
- **Narrower or wider band-passes for Green and Ortho.** Any window ending below 600 nm
  gives Green no red, and any starting above 400 nm keeps the shape. One primary band
  wide (half-width 50 nm) is the simplest stated choice and keeps the factors in fifths.
- **Each weight in lowest terms on its own denominator.** Rejected for the written form:
  the common denominator shows the sum at a glance (numerators add to it).
- **`ALL: [FilterPreset; 5]`.** Rejected: adding a sixth preset would change the type of
  a public item, a breaking change.
- **Five `pub const` arrays** (Open Question 2 (b)). As safe, but harder to list and name.

## Consequences

- Callers get five named looks, usable wherever weights go today, identical on every body
  and in every later release.
- The rule's sensitivity is visible in its test: no window ends inside the red band, so
  the red band's lower edge alone does not move the table (SPEC-123's red-proof perturbs
  the green band's edge instead).
- On a real camera matrix a zero weight still folds into a row that can have small
  negative entries (`v = wᵀ·M`, `DEC-083` item 2), so the shipped fade of negative weights
  can engage near white for any preset. That is the mixer's existing behaviour, unchanged.
- Judging (STAGE-043's second spec) may still move a value before 0.3.0, through this DEC
  and SPEC-123's oracle. After 0.3.0, only a new variant can.
- `docs/provenance-ledger.md` gains a class-1 row marking the presets as an approximation.

## Accepted at the SPEC-123 ship (2026-12-07)

Design PR 480 (merged as `a5fc674`), build PR 481 (merged as `66c9c70`), verify PR 482
(approved at `1336504`, on `main` at `be3014d`).

- **The table stands as designed.** The build transcribed the prototype unchanged; the
  cold verify re-derived the five sets from items 2 and 3 alone in exact rationals
  (Python `fractions`, sharing nothing with the crate or the test), five of five field
  for field, and typed them by hand through every mixer entry and both develop entries,
  byte-identical.
- **Measured.** Six designed mutants red at design and at the build (M5 turned seven tests
  red at the build, written in a non-lowest form), eight more at the verify, none
  surviving. `cargo semver-checks` offline against the cached published 0.2.7: no semver
  update required (additions only, item 7). `MONO_MIX_VERSION` `"1"` and
  `DEVELOP_VERSION` `"9"` unchanged.
- **Rustdoc only, no value.** The verify wrote the four zero weights in the enum's table
  over their common denominator (V-1, as item 3's form has them); the ship reworded the
  Orange and Red variant lines, which described the passed fraction as if it were the
  weight (V-2). No value, rule, name, order or API moved in either.
- **Still open before 0.3.0.** Judging, STAGE-043's second spec, may move a value through
  this DEC and SPEC-123's oracle (Consequences); after 0.3.0 only a new variant can.
