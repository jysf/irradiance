# SPEC-115 — build cycle prompt

You are the **implementer** for SPEC-115 (PROJ-006, STAGE-042), build cycle. Everything
is on `main` once the design PR is merged. Fetch, then cut your branch
`fix/spec-115-restart-first-row` from `origin/main`. Use `/usr/bin/git` and `gh`, never
`rtk git`, which has served stale branch state in this repo.

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-231-build-lossless-jpeg-restart-intervals-predict-from-the-interval-s.md`. It has your context, the
   probe's facts, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-115-lossless-jpeg-restart-intervals-predict-from-the-interval-s.md`. The fixtures' bytes, the
   ACs, the Failing Tests, the rule-clause map, the mutants and the moved assertions are
   the contract.
3. `decisions/DEC-096-a-lossless-jpeg-restart-interval-is-whole-mcu-rows-and-its-first-row-predicts-from-the-left.md`,
   then DEC-037, DEC-056 and DEC-047.
4. STAGE-042's finding 1 and Design Notes.
5. `src/ljpeg.rs` (`parse_headers`, `reconstruct_window`, `predict_component`,
   `reconstruct_two_component_window`, the test module's encoders and reference
   decoders), `examples/fuzz-seeds.rs` `lj_encode`, then `AGENTS.md` and
   `guidance/toolchain-brief.md`.

## The change

- `src/ljpeg.rs`:
  - the refusal in `parse_headers` at SOS;
  - the interval's first row on both reconstruction paths;
  - `predict_component` takes `first_line: bool`;
  - the docs;
  - the five test-local copies of the rule, with whole-rows asserts in the encoders;
  - the difference helpers, the new tests and the moved assertions.
- `src/lib.rs`: `Error::LjpegRestartIntervalNotWholeRows { restart_interval, mcus_per_row }`,
  its `Display` and `ErrorKind::Corrupt`, and `DEVELOP_VERSION` `"9"` with its paragraph.
- `examples/fuzz-seeds.rs` and `fuzz/seeds/ljpeg/`: the rule and two new seeds.
- The five `DEVELOP_VERSION` pins in `tests/` and `docs/determinism.md:130`.
- `CHANGELOG.md`: one `[Unreleased]` "Fixed" entry. It names the output change for
  restart intervals with predictors 2 to 7, the refusal and the bump.

Do NOT:
- regenerate the hand fixtures with any encoder; copy their bytes from the spec;
- touch `ScanReader`, restart counting or marker checks;
- support mid-row intervals;
- change any other output, add a dependency or `unsafe`;
- touch PROJ-007 or PROJ-008 files;
- commit any `-PB` file or pixels derived from one.

## Order of work

1. On `main`, add the fixtures, the new tests and the difference helpers with the old
   rule. Record each red and how it fails. It should match the spec's "On `main`"
   values.
2. Make the fix, move the listed assertions, regenerate the seeds (exactly two new files)
   and bump `DEVELOP_VERSION`.
3. Show each mutant M1 to M10 red, in a scratch copy of the tree or with a patch reverted
   in the same command, so a crash cannot leave it applied. Name the failing test, and
   say so if any turns out to be equivalent.
4. Commit. Then run the gates, long ones in the background, each with a single blocking
   wait:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
     The recipe already passes `--all-features`, so never add it. State the tier-B
     count.
   - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
     `just wasm-check`, `just validate`, `just cost-audit` and `just decisions-audit`.
   - The `ljpeg` and `plane` fuzz targets, at least 10 minutes each.

## Hand back

Fill HANDOFF-231's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a
PR against `main` (SPEC-115 only), referencing HANDOFF-231, SPEC-115, STAGE-042,
PROJ-006 and DEC-096. Its subject says that it changes decoded pixel output.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
