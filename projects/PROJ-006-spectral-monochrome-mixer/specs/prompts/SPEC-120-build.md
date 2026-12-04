# SPEC-120 — build cycle prompt

You are the **implementer** for SPEC-120 (PROJ-006, STAGE-041), build cycle.
Everything is on `main` once the design PR is merged. Cut your branch
(`feat/spec-120-mono-fused-warp`) from `origin/main` (fetch first). Use `/usr/bin/git` and
`gh` (not `rtk git`, which has served stale branch state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-242-build-fuse-the-mono-develop-s-warp-into-its-gather-output-identica.md`.
   It has your context, the probe's numbers, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-120-fuse-the-mono-develop-s-warp-into-its-gather-output-identica.md`.
   The probe table, the prototype's numbers, the acceptance criteria, the failing tests,
   the rule-clause map, the mutants and the moved assertions are the contract.
3. `decisions/DEC-101-the-mono-develop-warps-straight-into-its-frame-from-a-plane-normalised-in-place-and-its-scratch-stays-exact.md`
   (check item 4's status: the maintainer confirms the scratch contract on the design PR;
   build what the merged design says), then `DEC-095` items 1 and 2, `DEC-060`, `DEC-061`
   §4, `DEC-069` §1, `DEC-043` and `DEC-091`.
4. The STAGE-041 file's Design Notes and `## Baseline`, and the signal
   `single-perf-sweep-cannot-judge-a-thin-time-ceiling` in `guidance/signals.yaml`.
5. The code the spec cites (`src/develop.rs` `run_passes`, `layout_len`,
   `warp_framed_into`, the normalise loops; `src/warp.rs` `RadialMap`), then `AGENTS.md`
   and `guidance/toolchain-brief.md`.
6. The notes-folder files the handoff names: the failing-tests diff (apply it first) and
   the prototype diff (env-free, not lint-clean, `PROTO` comments).

## The change

- `src/warp.rs`: a crate-private row stride for `RadialMap` other than its width.
- `src/develop.rs`: `warp_framed_into` takes a stride (the mix passes `aw`), its identity
  arm copies from the strided view; an in-place normalise of a plane-shaped buffer's
  `ActiveArea` with the same four closures; `run_passes`' two warp arms on them (no
  `apply_warp_into`, no `crop_and_orient_from_active_into`); `layout_len` at `A` and `P`;
  the doc text the spec lists.
- The failing tests (the diff), the moved assertions it carries, nothing else moved.
- `CHANGELOG.md`: one `[Unreleased]` "Changed" entry, as the spec's Outputs words it.
- `reports/perf/spec-120.toml`: the full sweep.

Do NOT:
- change any output, `DEVELOP_VERSION` (`"9"`) or `MONO_MIX_VERSION` (`"1"`);
- change `apply_warp_into`, the developed mix's scratch, the colour develop;
- copy only the `ActiveArea` for the fix, or compact it in row order (not tileable);
- add a dependency, an allocation in the scratch form, or `unsafe`;
- touch PROJ-007 or PROJ-008 files;
- commit any `-PB` file or bytes derived from one; commit the sweep example.

## Order of work

1. On your branch, `git apply` the failing-tests diff. Record each red (the lib's unit
   tests fail to compile until the stride argument exists; eight integration tests fail;
   the pins test is green).
2. Make the change. Then the docs and the CHANGELOG.
3. Show each mutant in the spec red, in a scratch copy of the tree or with a patch
   reverted in the same command, never left in `src/`. Name the failing test; say so if
   one turns out equivalent (the spec expects M4 and M7 to be output-equivalent).
4. Commit. Then the gates, long ones in the background, each with one blocking wait:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
     The recipe already passes `--all-features`; never add it. Redirect its log into
     `target/`.
   - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
     `just wasm-check`, `just validate`, `just cost-audit`, `just decisions-audit`.
   - the `develop` fuzz target for at least 600 seconds.
   - the corpus sweep (AC6), main against the branch, from two scratch worktrees.
   - the full `just perf-bench` (AC7), then the rounds (AC8) on a quiet machine:
     `just perf-bench --rounds 5 --against <main's perf-bench> --body <S> --entry develop`
     for each body the spec names.

## Hand back

Fill HANDOFF-242's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`, and its `## Handback` section. Then open a PR
against `main` (SPEC-120 only), referencing HANDOFF-242, SPEC-120, STAGE-041, PROJ-006,
DEC-101, DEC-095 and DEC-060. Its subject says the mono develop's warp is fused into its
framing, output unchanged.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
