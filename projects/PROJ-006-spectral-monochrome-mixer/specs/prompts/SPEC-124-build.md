# SPEC-124 — build cycle prompt

You are the **implementer** for SPEC-124 (PROJ-006, STAGE-043), build cycle: judge the five
filter presets on the CC0 colour Leicas. Everything is on `main` once the design PR is
merged. Cut your branch (`feat/spec-124-judge-filter-presets`) from `origin/main` (fetch
first). Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch state in
this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-252-build-judge-the-five-filter-presets-on-the-cc0-colour-leicas.md`.
   It has your context, the probe, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-124-judge-the-five-filter-presets-on-the-cc0-colour-leicas.md`.
   The ACs, the pre-registered thresholds, the class derivations, the failing tests, the
   drafted ledger row and the Judging Record's shape are the contract.
3. `DEC-103` (items 3 to 5); the STAGE-043 file's licence rule and Open Question 4.
4. The code the spec cites (`src/color.rs`'s mixer and `FilterPreset`,
   `tests/leica_colour.rs`'s loader and composition, `tests/support/corpus.rs`), then
   `AGENTS.md` and `guidance/toolchain-brief.md`.
5. The notes-folder files the handoff names:
   `/Users/jyashinsky/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/spec-124-failing-tests.patch`
   (apply it first) and `spec-124-design-prototype.diff.txt` (lint-clean; may be applied).

## The change

- `tests/filter_presets_leica.rs` and `tests/preset_sheet.rs`: the patch, unedited.
- `tests/support/preset_sheet.rs` and `examples/filter-presets.rs`: per the spec's Outputs.
- `docs/provenance-ledger.md`: the drafted dev-only class-1 row.
- The spec's `## Judging Record`, per AC8.

Do NOT:
- change anything in `src/`, an output bit, `DEVELOP_VERSION` (`"9"`) or
  `MONO_MIX_VERSION` (`"1"`), or any existing test or pin;
- tune or change a preset, `TABLE` or a threshold; a look that seems wrong is a `J-N`
  finding;
- put a Photography Blog (`-PB`) path in any test, or anything rendered from or measured
  on a `-PB` file anywhere in the repository; the `-PB` prose quotes no number from their
  pixels;
- add a dependency, `unsafe`, a `just` recipe, a CHANGELOG entry or an `irr` subcommand;
- download anything;
- touch PROJ-007 or PROJ-008 files.

## Order of work

1. On your branch, `git apply` the patch. Record the red (`tests/preset_sheet.rs` does not
   compile).
2. Add the support module and the example; the ledger row.
3. Show MT1 to MT3 red in a scratch copy of the tree (a second worktree), never in this
   tree's `src/`, naming the failing tests.
4. AC7: run the viewer on the M10 and Q2 by manifest path, outside the repository; run it
   with an `--out` inside the repository (a path under `target/` that does not exist) and
   record exit 2 and that nothing was created; `git status` shows no image.
5. Judge: the CC0 files first (`ac4`'s printed figures and the sheets), then the Q3-PB and
   M11-PB rendered outside the repository and viewed. Write the Judging Record. Delete the
   `-PB` renders.
6. Commit. Then the gates, long ones in the background, each with one blocking wait:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
     The recipe already passes `--all-features`; never add it. Redirect its log into
     `target/`. Run nothing heavy beside it (the tier-B binary peaks near 2.3 GB).
   - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
     `just validate`, `just cost-audit`, `just decisions-audit`.
   - `git diff origin/main -- src/` is empty (AC9).

## Hand back

Fill HANDOFF-252's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md` "Measuring a cycle", and `estimated_usd` per
component per its "Pricing" (cache reads 0.1x, 1-hour cache writes 2x), and its
`## Handback` section. Then open a PR against `main` (SPEC-124 only), referencing
HANDOFF-252, SPEC-124, STAGE-043, PROJ-006, DEC-103, DEC-083, DEC-088 and DEC-003. Its
subject says the five filter presets are judged on the CC0 colour Leicas, output unchanged.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
