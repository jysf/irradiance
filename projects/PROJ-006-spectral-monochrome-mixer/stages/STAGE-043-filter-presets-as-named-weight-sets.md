---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-043                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-006                      # parent project
repo:
  id: irradiance

created_at: 2026-12-07
shipped_at: 2026-12-08

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "the thesis's named filter looks: a colour Leica shooter picks Yellow, Green, Orange, Red or Ortho and gets the same mono on every body, through the weights-only mixer that already shipped"  # one sentence; which part of project.value.thesis
  delivers: ["five named weight sets in the public API, each a non-negative [Rational; 3] summing to exactly one, usable with every mixer entry and the developed mix", "a provenance-ledger row per preset recording it as an approximation, with its source and licence class", "an oracle that goes red if a preset's value, sum, sign or ordering moves", "a judgement of the five looks on colour Leica files, committed only where the file is CC0", "Confirmed at close (2026-12-08): two specs shipped; color::FilterPreset publishes Yellow, Green, Orange, Red and Ortho as frozen non-negative weights summing to one (DEC-103), ledgered class 1 as approximations, pinned and recomputed by tests/filter_presets.rs, judged on the CC0 M10 and Q2 by tier-B checks and by eye on all four colour Leicas with no finding; every existing output unchanged (DEVELOP_VERSION 9, MONO_MIX_VERSION 1)"]  # user-visible capabilities this stage delivers
  explicitly_does_not: ["change the mixer, its row, its fade, MONO_MIX_VERSION or any existing output bit", "add negative weights, a slider, or any parameter to the mixer", "claim any preset reproduces a real filter's spectral response", "commit, fixture, digest or test anything derived from the Photography Blog (-PB) files", "download any filter or colour-matching data without the maintainer's explicit OK", "release (the release stage publishes the presets in 0.3.0)", "touch PROJ-007 or PROJ-008 files"]  # what this stage is NOT trying to do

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
  sessions:
    - tokens_total: 5687021
      estimated_usd: 4.76
      recorded_at: 2026-12-08
      notes: "The STAGE-043 frame (PR 479), transcript 750a63b3-5d01-49a4-9c03-671c6bde26c8.jsonl, re-measured whole: 38 message.ids from 2026-12-07T23:19:27Z to 23:37:09Z, all claude-opus-5-5, no subagents. Deduped by message.id (largest output_tokens), priced at 5 / 25 USD per million with cache reads 0.1x and 1-hour writes 2x (no 5-minute writes): input 80 + cache-creation 128,889 (all 1-hour) + cache-read 5,530,002 + output 28,050. The earlier floor of about 4.26M and 3.89 USD was taken before the session ended."
    - tokens_total: 22437650
      estimated_usd: 14.70
      recorded_at: 2026-12-08
      notes: "FLOOR. The current PROJ-006 orchestrator session, transcript b87a17b3-7c98-4a1e-b918-395a6e50dc13.jsonl, from the maintainer's 'Merged, frame presets' at 2026-12-07T23:18:30Z to 2026-12-08T09:20:27Z, measured while it is still running (it waits on this close). Deduped by message.id (largest output_tokens), 126 message.ids, all claude-opus-5-5, no subagents, priced as above: input 318 + cache-creation 200,496 (all 1-hour) + cache-read 22,172,447 + output 64,389. Covers starting the frame, and dispatching and recording every cycle of SPEC-123 and SPEC-124, and starting this close. One context compaction falls in it (2026-12-08T05:06Z); its call is not in the transcript, so this is a floor, and its turns after this measurement (recording this close's merge) are not counted. Not counted anywhere, because it is PATCH-006 and PATCH-007 orchestration and patches have no orchestration field: 2026-12-07T08:43:03Z (where STAGE-041's close measured to) to 23:18:30Z, 89 message.ids, input 248 + cache-creation 272,645 + cache-read 14,996,737 + output 42,822 = 15,312,452 tokens, 11.30 USD, with one compaction (2026-12-07T18:59Z). Re-checked: the transcript up to 08:43:03Z re-sums to STAGE-041's 29,426,488 and 29.17 exactly, and the three windows add to the whole file's 67,176,590."
    - tokens_total: 5791119
      estimated_usd: 4.97
      recorded_at: 2026-12-08
      notes: "FLOOR. This close, transcript 5206b616-4584-4dec-a130-da1c8328a3d5.jsonl, taken before the commit (35 message.ids, deduped by message.id, claude-opus-5-5, no subagents, priced as above): input 70 + cache-creation 152,496 (all 1-hour) + cache-read 5,612,870 + output 25,683. The commit, push and CI watch come after it."
                                    # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-043: filter presets as named weight sets

## What This Stage Is

PROJ-006's last feature stage before the release. The mixer (STAGE-031) takes three
non-negative rational weights on linear sRGB that sum to exactly one (DEC-079,
DEC-083), and the developed mix takes the same weights on `develop_with_into`
(DEC-084). This stage names five weight sets, the filter looks
`docs/future-plans.md` lists as Yellow 495, Green 530, Orange 550, Red 590 and
Ortho Blue 470, and ships them as public constants. Each is recorded in
`docs/provenance-ledger.md` as an approximation, because a DNG carries no spectral
sensitivity. When the stage ships, a caller can write the Red preset where it
writes weights today, and gets the same mono on every body. onyx keeps storing the
resolved weights, never a preset name.

Older documents (DEC-079, DEC-084, STAGE-031) call this stage "STAGE-032". That id
went to another stage; this is STAGE-043.

## Why Now

- It is the last unframed item before the 0.3.0 release in the brief's Stage Plan.
- The brief's dependency is met. It said the presets should be judged only once a
  colour Leica file is in the corpus. Five are now held, and since STAGE-034 every
  one reaches every colour and mixer entry, the developed mix included.
- The mixer's contract is settled and shipped, with onyx's acceptance. The presets
  are values passed through that contract. No mixer arithmetic is reopened.

## Success Criteria

- Five presets are public, each a `[Rational; 3]` the existing mixer accepts, with
  non-negative weights summing to exactly one (DEC-083 item 1). The values come from
  the source the maintainer picks (Open Question 1), and that source is stated.
- Each preset has a row in `docs/provenance-ledger.md` that says it is an
  approximation and gives its source, the source's licence and its provenance class.
  It is class 1, or an openly licensed source the ledger can carry.
- An oracle goes red, with a red-proof recorded, if any of these happens:
  - a preset's value changes;
  - a preset stops summing to one, or a weight goes negative;
  - the ordering the presets promise breaks (see Design Notes);
  - a preset stops producing its analytic result on synthetic fixtures.
- Every existing output is unchanged, including `MONO_MIX_VERSION` and
  `DEVELOP_VERSION`. `cargo semver-checks` against 0.2.x reports additions only.
- The five looks have been judged on colour Leica files. Any committed check uses only
  the CC0 M10 and Q2. The -PB files are looked at locally, and the look is recorded as
  prose.

## Scope

### In scope
- Deciding, with the maintainer, where the weights come from (Open Question 1) and
  the public shape (Open Question 2). One DEC records both, written at the first
  spec's design.
- The five presets in the public API, rustdoc that says they are approximations, a
  CHANGELOG "Added" entry, and the ledger rows.
- Synthetic fixtures only for every committed test that needs pixels.
- A judging pass on colour Leica files:
  - committed tier-B checks on the CC0 M10 and Q2 only, which CI skips (DEC-003);
  - local, by-eye judging on the -PB Q3 and M11, recorded as prose.

### Explicitly out of scope
- Any change to the mixer, its fade or its validation. That includes negative weights:
  DEC-083 refuses them, and onyx said v1 does not need them.
- Measured or per-camera spectral sensitivities (the brief excludes them).
- A slider or any per-image tuning; onyx owns its UI.
- An `irr` subcommand. SPEC-092's design decided against an `irr` hook. A local
  example program that renders the five presets is enough for judging.
- The release, which the release stage handles.
- The existing committed digests that already come from -PB pixels (see Risks). This
  stage only flags them.

### On the Stage Plan's "Q3 and M11 colour fixtures"

The brief's line asks for "Q3 and M11 colour fixtures". Both held files come from
Photography Blog's review galleries and have no stated licence
(`tests/corpus/manifest.toml`: `personal-evaluation-only`, "never committed or
redistributed"). So in this stage that phrase means two things only:
1. **Synthetic fixtures** built in the tests, with known linear-sRGB patches. They can
   carry a Q3-like or M11-like CFA phase, bit depth, black and white level from the
   manifest's metadata, but no pixel, statistic or digest of either file.
2. **Local-only checks** on the Q3 and M11, by eye or by measurement written up as
   prose in the handback. No committed test may read their pixels or anything derived
   from them.

## Spec Backlog

Specs are minted at design, as STAGE-042's were. `just frame-stage` was not run.
Order: 1, then 2.

- [x] SPEC-123 (shipped on 2026-12-07, PR 483; 37.0M / $27.93, est. 42M) — [S] Five filter presets as frozen named weight sets (the [M] line, sized S at design because the prototype is complete; `DEC-103` accepted at the ship; design PR 480, build PR 481, verify PR 482, approved with one rustdoc nit fixed, V-2 reworded at the ship): `color::FilterPreset` (non-exhaustive: Yellow, Green, Orange, Red, Ortho) with `const fn weights() -> [Rational; 3]`, `const fn name()` and `ALL: &'static [FilterPreset]`. The rule: each primary's BT.709 luminance weight times the fraction of its nominal 100 nm band (blue 400, green 500, red 600 to 700) an ideal filter passes (long-pass at 495, 550, 590; band-pass 480 to 580 for Green and 420 to 520 for Ortho), renormalised. Frozen weights: Yellow 21260, 71520, 361 over 93141; Green 0, 14304, 361 over 14665; Orange 1063, 1788, 0 over 2851; Red 5315, 1788, 0 over 7103; Ortho 0, 894, 361 over 1255. Four weights sit exactly at zero by the rule; no look needs a negative weight. Oracle in `tests/filter_presets.rs`, synthetic only: exact pins, form and sum, the rule recomputed, ordering O1 to O7 and patch ordering P1 to P6, seven linear-sRGB patches within one code through both mixer paths on an identity-matrix fixture, in-process red-proof. Design probe: red on `main` (does not compile), 10 green on the prototype, lint clean, six mutants red. Class-1 ledger row and CHANGELOG line drafted for the build. No `irr` or example change
- [x] SPEC-124 (shipped on 2026-12-08, PR 487; 39.8M / $30.87, est. 30M) — [S] Judge the five filter presets on the CC0 colour Leicas: tier-B checks on the CC0 M10 and Q2 only, relationships the frozen weights imply and no digest (every entry and the developed mix take every preset, the developed mix the composition of the mixed plane at every sample; each look within one code of its weights on the colour develop's unclamped linear sRGB below 0.75; neutrals keep their tone; measured sky, warm and foliage regions ordered as `DEC-103` item 5 promises, every pixel within one code and the means strictly; in-process red-proof; MT1 to MT3 red in a scratch worktree); a local viewer, `examples/filter-presets.rs`, rendering the five looks and luminance to PNGs outside the repository, with tier-A tests of its pure parts; a Judging Record in the spec, prose by eye, numbers only for the CC0 files, the -PB Q3 and M11 viewed locally only. No `src/` change, no DEC, no tuning: a suggested value change is a `J-N` finding for `DEC-103` and SPEC-123's oracle before 0.3.0. Design PR 484, build PR 485 (HANDOFF-252), verify PR 486 (HANDOFF-253), approved with no punch items. Judging Record findings: none; every look does what its name says on the M10, Q2, Q3-PB and M11-PB, the Q2's mild Red sky being `DEC-103` item 5's cost of non-negative weights. V-2 (the viewer's guard let `--out` into the main checkout around a `.claude/worktrees/` worktree) fixed at the ship in the viewer's support and example, nothing in `src/`

**Count:** 2 shipped / 0 active / 0 pending. **Closed 2026-12-08** (this close PR; the maintainer merges it).

*At the stage close (2026-12-08): shipped. Two specs, every existing output unchanged; the costs are rolled up in the Stage-Level Reflection. Open Question 5 (the -PB-derived digests already in `tests/leica_colour.rs`) is still open and goes to the release stage untouched. Whether the Q2's mild Red sky (`DEC-103` item 5's cost of non-negative weights) is acceptable for 0.3.0 is the maintainer's call; the judging found it expected, not a wrong value. Next for PROJ-006: frame the release stage (0.3.0).*

*At the SPEC-123 design (2026-12-07): the maintainer answered Open Questions 1 to 4; the first spec is at design with `DEC-103` proposed. Next: its build, verify and ship, then the judging spec. The stage is active.*

*At the SPEC-124 design (2026-12-07): the judging spec is written and at design, with no new DEC; its tier-B checks pass on `main` on both CC0 files and every class and threshold is pre-registered from the probe. One shipped, one active, none pending. Next: its build (HANDOFF-252), which also writes the by-eye Judging Record.*

*At the SPEC-123 ship (2026-12-07): `color::FilterPreset` is published with five frozen weight sets and `DEC-103` is accepted; every existing output unchanged. One shipped, none active, one pending. Next: design the judging spec (the CC0 M10 and Q2 tier-B checks, the local by-eye example, the prose record of the -PB Q3 and M11); a value it moves goes back through `DEC-103` and SPEC-123's oracle before 0.3.0. The stage stays active.*

*At the SPEC-124 ship (2026-12-08): the five presets are judged on the CC0 M10 and Q2 by committed tier-B checks and by eye on all four colour Leicas, with no finding and no weight moved; the local viewer renders them outside the repository. Two shipped, none active, none pending. **SPEC-124 was the stage's last spec: the stage is ready to close.** Next: the STAGE-043 close (its own cycle), then the release stage (0.3.0).*

## Design Notes

- **The weights live in linear sRGB** (DEC-079). A preset is one weight set for every
  body, so the derivation works on sRGB primaries, not on any camera's channels.
- **Constraints the values must meet** (DEC-083 item 1): each is a `Rational` with a
  positive denominator and a non-negative numerator, and the three sum to exactly one.
  Small denominators keep the table readable and the pins exact. DEC-079 asks for a
  revisit if a preset cannot be expressed on linear-sRGB primaries; non-negative
  weights limit how strong a red or blue look can be. The first spec's design says
  whether any of the five hits that limit.
- **Ordering that can go red.** This is the stage's property oracle. Design fixes the
  exact list once the values are chosen. Expected:
  - `w_R` rises and `w_B` falls through Yellow, Orange and Red (cut-on 495, 550 and
    590 nm);
  - Green has the largest `w_G` of the five;
  - Ortho has the largest `w_B` and the smallest `w_R` of the five;
  - each preset differs from the BT.709 luminance row `[0.2126, 0.7152, 0.0722]` in the
    direction its filter implies. For example, Yellow has less blue than luminance.
- **Analytic fixtures.** Synthetic CFA DNGs, with an identity or a known matrix,
  carrying flat linear-sRGB patches: the three primaries, white, and a "sky" and a
  "foliage" patch. The expected mono is computed from DEC-083's row arithmetic,
  independently of `mono_mix_row`. These run through `mono_mix_plane_into` and the
  developed mix. The fixtures already in `tests/mono_mix.rs` show how to build them.
- **Freezing.** Once 0.3.0 publishes a preset, its value never changes. A correction
  is a new preset. A caller that resolves `Red` today must get the same weights in
  every later release. onyx stores resolved weights, so it is safe either way. Other
  callers are not, and a silent change would alter their output. The exact-value pin
  test enforces this.
- **Licence hygiene for judging.** A preset's value must not be tuned on the -PB files.
  Tuning, if any, uses the CC0 M10 and Q2 or synthetic patches. The -PB files can
  confirm a look but never change a value. A value chosen by looking at an unlicensed
  file is, arguably, derived from it.

## Licence and Provenance Findings (framing, 2026-12-07)

Nothing was downloaded at framing. What is stated about a third-party source below
comes from memory and must be confirmed by reading its terms, with the maintainer's
OK, before anyone relies on it.

**Candidate weight sources:**
- **An own rule over the sRGB primaries.** For example, the BT.709 luminance row
  scaled per primary by a stated transmission factor for each filter's nominal band,
  then renormalised to sum to one, every number a small rational.
  - Sources: ITU-R BT.709 and IEC 61966-2-1 for the primaries and the luminance row,
    both already ledgered for `src/color.rs` and `src/tone.rs`.
  - Licence: public specifications, plus our own arithmetic.
  - Class: 1.
  - Nothing to fetch.
- **Idealised filter shapes crossed with the CIE 1931 colour-matching functions.**
  This means step or band transmissions at the nominal wavelengths, integrated
  against the CIE tables and mapped to linear sRGB.
  - The CIE tables are published data. The CIE now publishes its datasets openly. My
    recollection is CC BY-SA 4.0, and that is unconfirmed.
  - If it is CC BY-SA, the ShareAlike term needs reading before a derived table is
    committed under MIT OR Apache-2.0. The class would be 2, a published standard's
    data, with that licence recorded.
  - To fetch: the CIE 1931 2° CMF table from the CIE's own site. Needs the
    maintainer's OK.
- **Manufacturer transmission curves:**
  - Schott's optical-glass datasheets (GG495, OG550, OG590 and the like). Schott's
    data is copyrighted, and its website terms are not an open licence. As a German
    publisher's database it may also carry the EU sui generis database right.
  - Kodak's Wratten handbook. Copyrighted, all rights reserved; Wratten 2 is now
    Tiffen's.
  - No open licence for either is known. Neither is proposed. Using either would need
    the terms read, and probably permission.
  - Also, "Green 530" and "Ortho Blue 470" are not long-pass glasses the way 495, 550
    and 590 are. A cut-on rule does not describe them, so design must state each
    preset's intended shape whichever source is chosen.
- **Hand-chosen weights with no stated rule.** Class 1 (our own choice). This gives
  the weakest oracle: only pins and ordering, because there is no derivation to
  recompute.

**Corpus files** (from `tests/corpus/manifest.toml`):
- `LEICA-M10/f5381888.dng`:
  - Licence: `CC0-1.0`, from raw.pixls.us.
  - Committed checks allowed: tier-B tests, which CI skips, and digests or measured
    values.
  - Limits: 32 MB, so it is never committed itself (DEC-003). It has no opcode lists.
- `LEICA-Q2/L1000750.DNG`:
  - Licence: `CC0-1.0`, from raw.pixls.us.
  - Committed checks allowed: the same as the M10.
  - It carries a mandatory `FixBadPixelsConstant` and an `N = 3` `WarpRectilinear`.
    Both have been handled since STAGE-034.
- `LEICA-M11-PB`, `LEICA-Q3-PB` and `LEICA-SL3-PB`:
  - Licence: `personal-evaluation-only`. They come from Photography Blog's galleries
    with no stated licence.
  - Use: local judging only, recorded as prose. No committed file, fixture, digest or
    test may use their pixels.
- Of these, only the M10 and Q2 can back a committed check, so the stage is judged on
  those two. The Q3 and M11, onyx's first-priority bodies, are judged by eye.

## Risks

- **The names promise more than the weights can deliver** (the brief's
  risks_to_thesis). "Red 590" suggests a real filter, but three weights on sRGB
  primaries cannot reproduce a spectral cut. Mitigations:
  - the rustdoc and the ledger say "approximation" in the first line;
  - the names may drop the wavelengths and makers' names (Open Question 3).
- **Licence drift in judging.** A value tuned while looking at a -PB file would carry
  an unlicensed derivation into a published constant. The Design Notes rule (tune only
  on CC0 or synthetic files) is the guard, and the second spec's handback states it was
  followed.
- **Earlier commits already hold -PB-derived digests.** `tests/leica_colour.rs` pins
  output digests of the Q3, SL3 and M11 (its `DevelopedPins`, for example), and other
  tier-B tests may too; framing did not audit them all. The tests skip when a file is
  absent, but the digests are derived from those files' pixels. That is looser than the rule this stage follows. The stage does not touch
  them (out of scope); it is raised for the maintainer as Open Question 5.
- **A preset may need a negative weight to look right.** A strong red, for example,
  might want blue below zero. DEC-083 refuses negative weights. If the first spec's
  design finds that, it records the closest non-negative value rather than reopening
  the mixer.
- **Freezing too early.** If the second spec's judging moves a value, the change must
  land before 0.3.0. After publication a correction is a new preset (Design Notes).

## Open Questions

Questions 1 to 3 block the first spec's design. Question 4 blocks the second spec.
Question 5 blocks nothing in this stage.

**Answered by the maintainer on 2026-12-07** (binding; recorded in `DEC-103`):
1. **(a), our own rule over the sRGB primaries.** The BT.709 luminance row scaled per
   filter, renormalised to sum to exactly one; public specifications only (ITU-R BT.709,
   IEC 61966-2-1), class 1, nothing downloaded; a test recomputes the whole table from the
   rule. (b), the CIE 1931 route, is only a recorded fallback; nothing is fetched. SPEC-123's
   design fixed the factor as the fraction of each primary's nominal band an ideal filter
   passes (`DEC-103` item 2).
2. **(a), an extensible enum**: a non-exhaustive `FilterPreset` with `weights()` returning
   the existing `[Rational; 3]`, `name()` and an `ALL` list. Values frozen once published:
   a test pins the exact rationals, and a later correction is a new variant, never an
   edit. Additions only.
3. **(a), generic names**: Yellow, Green, Orange, Red, Ortho. The nominal wavelengths (495,
   530, 550, 590, 470) only in rustdoc, worded as an approximation, not a real filter's
   response. No trademarks in identifiers.
4. **(a)**, for the second spec: committed tier-B checks on the CC0 LEICA-M10 and LEICA-Q2,
   plus by-eye viewing of the -PB Q3 and M11 written up as prose. Carried into SPEC-123: no
   preset value may be chosen or tuned while looking at a -PB file.
5. **Deferred to the release stage**, as recommended; untouched here.

1. **Where do the weights come from?**
   - Options:
     - (a) an own rule over the sRGB primaries, class 1, nothing to fetch;
     - (b) idealised filter shapes crossed with the CIE 1931 colour-matching
       functions, which needs the CIE table's licence confirmed and a fetch you
       approve;
     - (c) manufacturer curves (Schott, Kodak), which need permission;
     - (d) hand-chosen with no rule.
   - **Recommendation: (a).** It is class 1 and needs no download. It is honest about
     being an approximation, and it lets the test recompute the table from the stated
     rule, a stronger oracle than pins alone. (b) is the fallback if (a)'s looks
     disappoint on the CC0 files.
2. **What shape is the public API?**
   - Options:
     - (a) a `#[non_exhaustive]` enum, for example `MonoMixPreset { Yellow, Green,
       Orange, Red, Ortho }`, with a `const fn weights(self) -> [Rational; 3]`, a
       `name()` and an `ALL` list;
     - (b) five `pub const` `[Rational; 3]` values;
     - (c) documentation only, with no API.
   - **Recommendation: (a), frozen on publish.** It is additive. `non_exhaustive` lets
     a corrected or new preset arrive without a breaking change. `weights()` gives onyx
     the resolved values it stores. The exact-value pin test enforces "never changes
     once published". (b) is just as safe but harder to list; (c) has nothing to test.
3. **What are the presets called?** The plan names "Schott Yellow 495" and so on.
   - Options:
     - (a) generic names (Yellow, Green, Orange, Red, Ortho), with the nominal
       wavelength only in the rustdoc as "in the spirit of";
     - (b) names with the wavelength (Yellow495);
     - (c) the makers' names.
   - **Recommendation: (a).** It does not imply a real filter's response, and it keeps
     makers' trademarks out of identifiers.
4. **How is the stage judged?**
   - Options:
     - (a) committed tier-B checks on the CC0 M10 and Q2, plus by-eye judging on the
       -PB Q3 and M11 recorded as prose;
     - (b) by eye only, on every file, as prose;
     - (c) wait for an own-work or CC0 Q3 and M11.
   - **Recommendation: (a).** The M10 and Q2 are onyx's second-priority bodies and are
     CC0. Waiting for clean Q3 and M11 files would hold the release on an unknown
     date.
5. **The existing -PB-derived digests** (Risks).
   - Options:
     - (a) leave them, since tier-B tests skip when the file is absent;
     - (b) a separate patch that moves -PB pins out of committed files, into a local
       file outside the repo;
     - (c) decide at the release stage.
   - **Recommendation: (c).** It is not this stage's work. The release stage is the
     natural point to settle what a published crate's repository may contain.

## Dependencies

### Depends on
- STAGE-031 (the mixer, DEC-079, DEC-083 and DEC-084) and STAGE-034 (Leica colour
  bodies through every entry): shipped.
- Colour Leica files in the tier-B corpus: held. The CC0 M10 and Q2 can back
  committed checks.
- The maintainer's answers to Open Questions 1 to 4.

### Enables
- The PROJ-006 release stage (0.3.0) publishes the presets with the mixer.
- onyx offers the five looks by resolving a preset to weights and storing those.

## Stage-Level Reflection

*Filled in at the close, 2026-12-08, from the two specs' reflections, SPEC-124's Judging
Record and the signals ledger.*

- **Did we deliver the outcome in "What This Stage Is"?** Yes. A caller can pass a named
  look where it passes weights today and gets the same mono on every body.
  - Against the Success Criteria:
    - Five presets are public: `color::FilterPreset` (non-exhaustive: Yellow, Green,
      Orange, Red, Ortho), `weights()` returning the `[Rational; 3]` the mixer already
      takes, `name()` and `ALL`. Every weight is non-negative and each set sums to exactly
      one. The source is stated in `DEC-103`: BT.709 luminance times the fraction of each
      primary's nominal band an ideal filter passes, renormalised (Open Question 1 (a)).
    - Each preset has a class-1 row in `docs/provenance-ledger.md` that says it is an
      approximation, from public specifications only. Nothing was downloaded.
    - The oracle, `tests/filter_presets.rs`, goes red on a moved value, a broken sum or
      sign, a broken ordering (O1 to O7, P1 to P6) or a wrong analytic patch result, with
      an in-process red-proof (SPEC-123).
    - Every existing output is unchanged: `DEVELOP_VERSION` 9, `MONO_MIX_VERSION` 1.
      `cargo semver-checks` against the published 0.2.7 reported no semver update
      required (run offline at SPEC-123's build and verify).
    - The looks were judged on colour Leica files (SPEC-124). The committed tier-B checks
      use only the CC0 M10 and Q2; the -PB Q3 and M11 were viewed locally and recorded as
      prose. The Judging Record has no finding, and no weight moved.
  - Nothing in `explicitly_does_not` shipped: no mixer change, no negative weight or
    slider, no claim of a real filter's response, nothing from the -PB files committed,
    nothing downloaded, no release, no PROJ-007 or PROJ-008 file touched.
  - Left for the maintainer, not a defect: the Q2's Red sky is darker than luminance's
    but milder than a deep red film filter gives. `DEC-103` item 5 records this as the
    cost of non-negative weights (a darker sky needs a negative weight, which `DEC-083`
    refuses). The build flagged it and the Judging Record judged it expected. Whether it
    is acceptable for 0.3.0 is the maintainer's call; a change would be a new preset or a
    `DEC-103` amendment before 0.3.0 freezes the values.
- **How many specs did it actually take?** Two, as framed.
  - Specs: 76,775,823 tokens and $58.80 against 72M estimated (1.07x).
    - SPEC-123 37.0M/$27.93 (est. 42M, 0.88x)
    - SPEC-124 39.8M/$30.87 (est. 30M, 1.33x)
  - Orchestration: 33,915,790 tokens and $24.43, from the three entries above:
    - The frame (PR 479), re-measured whole: 5.7M/$4.76.
    - The current orchestrator's STAGE-043 window: 22.4M/$14.70, a floor (one compaction).
    - This close: 5.8M/$4.97, a floor.
  - Stage total: 110,691,613 tokens and $83.23 (specs 76,775,823 / $58.80 plus
    orchestration 33,915,790 / $24.43; checked to add up).
  - Not counted anywhere: the orchestrator's PATCH-006 and PATCH-007 stretch between
    STAGE-041's cut-off and the maintainer's "Merged, frame presets", 15.3M/$11.30. Patches
    have no orchestration field; their own cost blocks count their cycles.
  - Orchestration was about three tenths of the stage's tokens and USD, against about a
    seventh of the tokens and a fifth of the USD on STAGE-041. A two-spec stage pays the
    frame and the close once, over little spec work.
- **How many outlines survived unchanged?** 2 of 2. The frame (PR 479) wrote two prose
  outlines in this file, not with `just frame-stage`.
  - The presets line shipped within its framed scope. It was resized from M to S at its
    design because the prototype was complete.
  - The judging line shipped within its framed scope, the maintainer's answer (a) to Open
    Question 4. It added a local viewer, `examples/filter-presets.rs`, that the frame had
    allowed ("a local example program").
  - The framing's licence findings held. The maintainer picked the class-1 rule, so the CIE
    tables and the manufacturer curves were never needed.
- **What changed between starting and shipping?** Little. The frame's Open Questions were
  answered the day it merged, and both specs built what their designs said. The one
  surprise was a tooling one: the viewer's out-of-repository guard did not cover the main
  checkout around a `.claude/worktrees/` worktree (SPEC-124 V-2, fixed at its ship).
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - No AGENTS.md, template, constraint or DEC change landed at this close. Proposed for the
    maintainer, none applied:
    - The verify prompt or handoff template: check the build PR's state with `gh` before
      cutting the verify commit; if it is merged, cut the verify from `main` and target
      `main` (`verify-handoff-assumes-the-build-pr-is-still-open`, N=1). Or the
      orchestrator holds the build PR open until the verify is in.
    - The `just semver-check` recipe's comment, or a `semver-check-offline` recipe: the
      offline form, `CARGO_NET_OFFLINE=true` and `--baseline-root` on the registry cache's
      last published irradiance
      (`semver-check-recipe-does-not-name-the-offline-baseline`, N=2). The release stage
      runs this check anyway.
    - The STAGE-041 close's four perf-AC lines and three design-template lines are still
      the maintainer's, unchanged; no STAGE-043 spec had a time ceiling.
  - For the release stage (0.3.0), carried open:
    - Open Question 5: the -PB-derived digests already in `tests/leica_colour.rs` (its
      `DevelopedPins`, for example) and any other tier-B test that pins a -PB file. This
      stage did not touch them. The release decides what a published crate's repository
      may contain.
    - No fuzz seed reaches the developed mix's chromatic-aberration arm,
      `mix_strips_shifted` (PATCH-007/V-4; new signal
      `no-fuzz-seed-reaches-the-mix-ca-arm`).
    - `just cost-audit` refuses a quoted `session_count` such as `"4"` but reports it as
      "0 sessions" (PATCH-007/V-5; new signal
      `cost-audit-misreports-a-quoted-session-count`).
    - The semver-check offline baseline, above.
- **Signals dispositioned at this close?** Every open or `watch` signal with
  `disposition_at: stage-close` was walked, and `last_touched` was bumped to 2026-12-08.
  - Accepted and moved to project-close, scheduled for the release stage or the next
    hygiene patch: `semver-check-recipe-does-not-name-the-offline-baseline` (N=2).
  - Added, open, project-close, for the release stage or the next hygiene patch:
    `no-fuzz-seed-reaches-the-mix-ca-arm` and
    `cost-audit-misreports-a-quoted-session-count`. Both were residuals recorded only in
    the notes of other signals (one of them `done`), so a close could carry them past
    unread.
  - Stays `watch` at N=1, from SPEC-124: `verify-handoff-assumes-the-build-pr-is-still-open`
    (process-debt) and `out-dir-guard-misses-the-checkout-around-a-worktree` (lesson).
  - Stays `watch` at N=2 several-fold undershoots: `token-estimate-undershoots-corpus-probing-specs`.
    SPEC-123 ran at 0.88x of its estimate and SPEC-124 at 1.33x, neither several-fold.
  - Stays `watch` at N=1: `fuzz-ac-does-not-reach-the-new-entries` (STAGE-043 added no
    entry a fuzz target must call; its V-4 residual is now its own signal) and
    `design-failing-tests-not-rustfmt-clean`.
  - Still `watch`, no new instance in SPEC-123 or SPEC-124 (15):
    - `a-fix-inherits-the-precondition-of-the-thing-it-fixes`
    - `probe-the-hard-assumption-at-frame-time`
    - `patent-check-named-algorithms-at-frame`
    - `saturating-as-cast-masks-explicit-clamp-in-quantize-tests`
    - `confirm-pr-head-advanced-before-treating-pushed-commit-as-merged`
    - `hostile-fixture-shadowed-by-an-earlier-guard`
    - `closed-form-numeric-needs-extreme-magnitude-fixtures`
    - `analytic-oracle-premise-must-survive-rounding`
    - `parallel-tests-share-a-global-counter`
    - `spec-must-carry-what-the-probe-number-depended-on`
    - `a-faster-test-lane-can-blind-tests-that-measure-the-compiler`
    - `red-first-covers-only-the-integration-suite`
    - `preflight-tool-lists-are-hand-written`
    - `fuzz-red-proof-copies-files-a-target-includes`
    - `dng-validate-does-not-check-backward-version-against-opcodes`
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - SPEC-123's "write a variant's rustdoc in terms of the final weight, not the rule's
    intermediate" is N=1 and local to this enum. Not promoted.
  - SPEC-123's "pre-register a mutant's expected red count from the form it will be written
    in" is one more instance of the codified
    `a-designed-mutant-must-be-able-to-fail-on-its-fixture` family. No new signal.
  - SPEC-124's "size the design share of an estimate from the last spec's actual design"
    is recorded on the token-estimate signal and not codified.
  - SPEC-124's worktree guard lesson is recorded as its own `watch` signal; a second guard
    keyed on `CARGO_MANIFEST_DIR` decides it.
