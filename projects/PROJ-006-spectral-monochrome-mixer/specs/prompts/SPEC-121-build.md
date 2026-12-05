# SPEC-121 — build cycle prompt

You are the **implementer** for SPEC-121 (PROJ-006, STAGE-041), build cycle.
Everything is on `main` once the design PR is merged. Cut your branch
(`feat/spec-121-threaded-develop`) from `origin/main` (fetch first). Use `/usr/bin/git` and
`gh` (not `rtk git`, which has served stale branch state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-244-build-thread-the-developed-mix-and-the-mono-develop-bit-identical.md`.
   It has your context, the probe's numbers, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-121-thread-the-developed-mix-and-the-mono-develop-bit-identical.md`.
   The prototype's numbers, the acceptance criteria, the failing tests, the rule-clause
   map, the mutants and the moved assertion are the contract.
3. `decisions/DEC-102-the-develop-threads-over-caller-passed-scoped-threads-by-bands-of-rows-and-its-scratch-grows-by-one-band-region-per-band.md`,
   then `DEC-101` (and its acceptance section), `DEC-095` items 2 to 4, `DEC-093` item 3,
   `DEC-092`, `DEC-044`, `DEC-060` §1 and §2, `DEC-091`.
4. The STAGE-041 file's Design Notes, and the signals
   `single-perf-sweep-cannot-judge-a-thin-time-ceiling` and
   `worktree-path-length-biases-a-cross-binary-timing` in `guidance/signals.yaml`.
5. The code the spec cites (`src/develop.rs` `develop_core`, `run_passes`,
   `run_mix_passes`, the normalise and gather loops, `warp_framed_into`, `framed_walk`;
   `src/color.rs` `developed_mix_strips` and its band bodies, `carve_ring_segments`;
   `src/demosaic.rs` `run_row_bands`, `run_bands`, `band_count`, `band_edge`), then
   `AGENTS.md` and `guidance/toolchain-brief.md`.
6. The notes-folder files the handoff names: the failing-tests diff (apply it first) and
   the prototype diff (not lint-clean, `PROTOTYPE` comments).

## The change

- `src/develop.rs`: the three public entries; `develop_core`, `plan_scratch`,
  `mix_needed_scratch`, `run_passes` and `run_mix_passes` take the thread count (the
  single-thread entries pass 1); the normalise, in-place normalise and unwarped gather run
  over row bands; the framed warp is planned once and walked over output-row bands;
  `warp_framed_into` without `out_height`; the docs the spec lists.
- `src/color.rs`: the mix's strip pass over `B` bands, each on its own `T + R + C` region.
- `examples/perf-bench.rs`, `tests/support/perf_bench.rs`: the `develop_threaded` and
  `developed_mix_threaded` rows and their partners.
- `app.just:60`: the new alloc binary in the debug re-run.
- The failing tests (the diff) and the one moved assertion it carries, nothing else moved.
- `CHANGELOG.md`: one `[Unreleased]` "Added" entry, as the spec's Outputs words it.
- `reports/perf/spec-121.toml`: the full sweep.

Do NOT:
- change any output, `DEVELOP_VERSION` (`"9"`) or `MONO_MIX_VERSION` (`"1"`), or any
  single-thread entry's scratch, allocations or behaviour;
- band the bad-pixel fix, or run the warp's bands in the normalise's scope;
- add a dependency, a pool, or `unsafe`;
- touch PROJ-007 or PROJ-008 files;
- commit any `-PB` file or bytes derived from one; commit the sweep example.

## Order of work

1. On your branch, `git apply` the failing-tests diff. Record each red (the two new test
   binaries do not compile; `entries_for_cfa_and_mono` fails).
2. Make the change. Then the docs and the CHANGELOG.
3. Show each mutant in the spec red, in a scratch copy of the tree or with a patch
   reverted in the same command, never left in `src/`. Name the failing test.
4. Commit. Then the gates, long ones in the background, each with one blocking wait:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
     The recipe already passes `--all-features`; never add it. Redirect its log into
     `target/`.
   - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
     `just wasm-check`, `just validate`, `just cost-audit`, `just decisions-audit`.
   - the `develop` fuzz target for at least 600 seconds.
   - the corpus sweep (AC7) from a scratch worktree of the branch.
   - the full `just perf-bench` (AC9), then the rounds (AC8) on a quiet machine: for each
     body the spec names, `just perf-bench --rounds 5 --body <S> --entry develop` (the
     threaded rows within the branch's binary), then the same with
     `--against <main's perf-bench>` (the single-thread guard rows).

## Hand back

Fill HANDOFF-244's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md` "Measuring a cycle", and `estimated_usd` per
component per its "Pricing" (cache reads 0.1x, 1-hour cache writes 2x), and its
`## Handback` section. Then open a PR against `main` (SPEC-121 only), referencing
HANDOFF-244, SPEC-121, STAGE-041, PROJ-006, DEC-102, DEC-101, DEC-095, DEC-093 and
DEC-060. Its subject says the develop and the developed mix are threaded, output
unchanged.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
