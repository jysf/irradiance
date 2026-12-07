# SPEC-123 — build cycle prompt

You are the **implementer** for SPEC-123 (PROJ-006, STAGE-043), build cycle: the five
filter presets as frozen named weight sets. Everything is on `main` once the design PR is
merged. Cut your branch (`feat/spec-123-filter-presets`) from `origin/main` (fetch first).
Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch state in this
repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-250-build-five-filter-presets-as-frozen-named-weight-sets.md`.
   It has your context, the probe, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-123-five-filter-presets-as-frozen-named-weight-sets.md`.
   The table, the ACs, the failing tests, the rule-clause map and the drafted ledger row
   and CHANGELOG entry are the contract.
3. `DEC-103`, then `DEC-083` item 1; the STAGE-043 file's Design Notes and Open Questions.
4. The code the spec cites (`src/color.rs`'s mixer section, `src/ifd.rs`'s `Rational`,
   `src/develop.rs`'s `DevelopOptions::mono_mix`, `tests/support/developed_mix.rs`), then
   `AGENTS.md` and `guidance/toolchain-brief.md`.
5. The notes-folder files the handoff names:
   `/Users/jyashinsky/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/spec-123-failing-tests.patch`
   (apply it first) and `spec-123-design-prototype.diff.txt` (lint-clean; may be applied).

## The change

- `src/color.rs`: `FilterPreset` (non-exhaustive, five variants), `ALL`, `weights()`,
  `name()`, with the rustdoc the spec describes; one sentence in the module doc.
- `docs/provenance-ledger.md`: the drafted class-1 row, after the mixer's row.
- `CHANGELOG.md`: the drafted `[Unreleased]` "Added" entry.
- The failing tests (the patch), unedited.

Do NOT:
- change the mixer, any existing signature or output, `DEVELOP_VERSION` (`"9"`) or
  `MONO_MIX_VERSION` (`"1"`), or any pinned digest;
- tune or re-pin a preset, or open a Photography Blog (`-PB`) file;
- add a dependency, `unsafe`, an example or an `irr` subcommand;
- download anything without the maintainer's OK (this includes a crates.io fetch for
  `just semver-check`: ask first);
- touch PROJ-007 or PROJ-008 files.

## Order of work

1. On your branch, `git apply` the patch. Record the red (`E0432`).
2. Make the change.
3. Show M1 to M6 red in a scratch copy of the tree (a second worktree), never in this
   tree's `src/`, naming the failing tests.
4. Commit. Then the gates, long ones in the background, each with one blocking wait:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
     The recipe already passes `--all-features`; never add it. Redirect its log into
     `target/`.
   - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
     `just wasm-check`, `just validate`, `just cost-audit`, `just decisions-audit`.
   - `just semver-check` (AC8), after asking if it needs a fetch.

## Hand back

Fill HANDOFF-250's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md` "Measuring a cycle", and `estimated_usd` per
component per its "Pricing" (cache reads 0.1x, 1-hour cache writes 2x), and its
`## Handback` section. Then open a PR against `main` (SPEC-123 only), referencing
HANDOFF-250, SPEC-123, STAGE-043, PROJ-006, DEC-103, DEC-083 and DEC-079. Its subject
says five filter presets are published as frozen named weight sets, output unchanged.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
