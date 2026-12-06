# SPEC-122 — build cycle prompt

You are the **implementer** for SPEC-122 (PROJ-006, STAGE-041), build cycle: the stage's
last candidate. Everything is on `main` once the design PR is merged. Cut your branch
(`feat/spec-122-harness-edges`) from `origin/main` (fetch first). Use `/usr/bin/git` and
`gh` (not `rtk git`, which has served stale branch state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-246-build-harness-edges-one-pixel-colour-pins-threaded-doc-and-fuzz.md`.
   It has your context, the probe, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-122-harness-edges-one-pixel-colour-pins-threaded-doc-and-fuzz.md`.
   The flag rule, the table wording, the ACs, the failing tests, the moved assertions and
   the mutants are the contract.
3. `DEC-091` items 7 to 9 and `DEC-102` rule 4; the STAGE-041 file's Design Notes.
4. The code the spec cites (`examples/perf-bench.rs`, `tests/support/perf_bench.rs`,
   `tests/perf_bench.rs`, `src/warp.rs` `RadialMap`, the `src/color.rs` ring tests,
   `src/develop.rs`'s three threaded entries, `fuzz/fuzz_targets/develop.rs`), then
   `AGENTS.md` and `guidance/toolchain-brief.md`.
5. The notes-folder files the handoff names:
   `/Users/jyashinsky/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/spec-122-design-failing-tests.diff.txt`
   (apply it first) and `spec-122-design-prototype.diff.txt` (lint-clean; may be applied).

## The change

- `tests/support/perf_bench.rs`: `check_against`'s execute check; `RowFilter`, `selects`,
  `selects_body`, `rounds_row`; `Options.filters`; `parse_args`; `USAGE`.
- `examples/perf-bench.rs`: the filters, `print_rounds` through `rounds_row`, the module
  doc's word on pairs and on the refused row.
- `src/develop.rs`: rustdoc only, on the three threaded entries.
- `fuzz/fuzz_targets/develop.rs`: the threaded differential and its doc paragraph.
- The failing tests (the diff), with its three moved assertions, nothing else moved.

Do NOT:
- change any output, `DEVELOP_VERSION` (`"9"`) or `MONO_MIX_VERSION` (`"1"`), a pinned
  digest, or any library behaviour (no thread cap);
- add a dependency, `unsafe`, a `reports/perf/` file or a CHANGELOG entry;
- touch PROJ-007 or PROJ-008 files;
- commit any `-PB` file or bytes derived from one, or a fuzz corpus directory.

## Order of work

1. On your branch, `git apply` the failing-tests diff. Record the reds
   (`tests/perf_bench.rs` does not compile; the two colour tests pass, as guards).
2. Make the change.
3. Show M1 to M5 red in a scratch copy of the tree (a second worktree), never in this
   tree's `src/`, naming the failing test; re-run M6 and M7 if cheap.
4. Commit. Then the gates, long ones in the background, each with one blocking wait:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
     The recipe already passes `--all-features`; never add it. Redirect its log into
     `target/`.
   - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
     `just lint-fuzz`, `just wasm-check`, `just validate`, `just cost-audit`,
     `just decisions-audit`.
   - `just fuzz-develop 600` (AC8).
   - the exit-2 check, one two-pair rounds run against `main`'s binary (AC2, AC3) and the
     default-sweep row comparison against `main`'s binary (AC4).

## Hand back

Fill HANDOFF-246's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md` "Measuring a cycle", and `estimated_usd` per
component per its "Pricing" (cache reads 0.1x, 1-hour cache writes 2x), and its
`## Handback` section. Then open a PR against `main` (SPEC-122 only), referencing
HANDOFF-246, SPEC-122, STAGE-041, PROJ-006, DEC-091, DEC-102 and DEC-095. Its subject
says the harness takes several rows a run and refuses a bad against binary, with the
one-pixel colour pins and the threaded develop's doc and fuzz, output unchanged.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
