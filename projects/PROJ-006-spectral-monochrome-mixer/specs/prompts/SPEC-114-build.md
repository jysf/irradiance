# SPEC-114 — build cycle prompt

You are the **implementer** for SPEC-114 (PROJ-006, STAGE-041), build cycle. Build it
**after SPEC-113 has shipped**, and judge AC7 with its rounds mode; if SPEC-113 has not
shipped, use the design's rounds script instead.
Everything is on `main` once the design PR is merged. Cut your branch from `origin/main`
(fetch first). Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch
state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-228-build-hoist-the-colour-warp-s-geometry-output-identical.md`.
   It has your context, the probe's numbers, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-114-hoist-the-colour-warp-s-geometry-output-identical.md`.
   "What the per-pixel geometry costs", "The prototype, measured whole", the Acceptance
   Criteria, the Failing Tests, the rule-clause map and the mutants are the contract.
3. `decisions/DEC-095-the-developed-mix-warps-straight-into-its-frame-through-a-hoisted-radial-map-in-one-strip.md`
   item 1 and its proposed amendment, then `DEC-088` item 2, `DEC-093` and `DEC-091`
   (with items 7 to 9).
4. The STAGE-041 file's Design Notes and `## Baseline`, and the signals
   `closed-form-numeric-needs-extreme-magnitude-fixtures` and
   `single-perf-sweep-cannot-judge-a-thin-time-ceiling` in `guidance/signals.yaml`.
5. The code the spec cites (`src/warp.rs` `RadialMap`, `radial_plan`, `warp_sample3`,
   `source_coord` and their tests; `src/color.rs` `develop_color_warped`, `RingStream`,
   `gather_next` and the ring tests), then `AGENTS.md` and `guidance/toolchain-brief.md`.
6. The prototype diff in the notes folder the handoff names. It is env-switched and not
   lint-clean; the spec takes its variant 1.

## The change

- `src/color.rs`: `develop_color_warped` builds the `RadialMap` once over the `ActiveArea`
  (from `radial_plan`), `RingStream` carries it, and the gather samples through it; the
  docs that cite `warp_sample3` move.
- `src/warp.rs`: a three-plane sample on `RadialMap` (the source once, the bilinear kernel
  per plane, in `warp_sample3`'s order); `warp_sample3` becomes a `#[cfg(test)]` oracle; its
  and `read_row_bounds`' docs follow.
- The tests the spec lists.
- `CHANGELOG.md`: one `[Unreleased]` "Changed" entry.
- `reports/perf/spec-114.toml`: the full sweep.

Do NOT:
- change any output or `DEVELOP_VERSION`;
- change `RadialMap`'s statements, `source_coord`, `read_row_bounds`, the CA arithmetic,
  the ring or the band plan, the mono develop or the mix;
- add a public item, a dependency or `unsafe`;
- commit any `-PB` file or derived pixel. Only the TOML of scalars and digests is committed.

If a pre-registered number (AC6's peaks, AC7's ceilings on the median of five alternating
rounds, its sanity bound) fails, report it with its cause. Do not edit the number.

## Order of work

1. On `main`, write AC1, AC2 and AC4's tests against `warp_sample3` (AC1 and AC2 cannot
   compile until the new sample exists; write them against a stub that calls
   `warp_sample3` if that helps you see them pass on `main` first).
2. Make the change; make every test pass; `warped_colour_is_main_s_bytes` must pass
   untouched.
3. Show each pre-registered mutant red with a temporary patch (in a scratch copy, or
   reverted in the same command so a crash cannot leave it applied), and name the failing
   test; say so for any that turns out equivalent.
4. Run the tier-B tests with the corpus:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
5. Commit. Run the main-versus-branch corpus sweep (AC5; the design's binary is in the
   notes folder; drop it into `examples/` of two scratch worktrees, never this branch) in
   the background. Then, from that clean commit, the full sweep at the defaults, in the
   background too:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just perf-bench --out reports/perf/spec-114.toml`.
   It must exit 0. Check AC6 against it.
6. AC7: from the build head's scratch worktree, with none of your own jobs running,
   `just perf-bench --rounds 5 --against <main's perf-bench> --no-baseline` over the
   spec's rows (or the design's rounds script). Report every row's median ratio, both
   ranges, any slow child and the load.
7. Run the gates: `just test` takes the corpus variable above (never pass it
   `--all-features`), `just lint-ci`, `just fmt-check`, `just doc-check`,
   `just lint-no-allow`, `just wasm-check`, `just validate`, `just cost-audit`,
   `just decisions-audit`, and the `demosaic` fuzz target for at least 10 minutes.

## Hand back

Fill HANDOFF-228's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a PR
against `main` (SPEC-114 only) from `feat/spec-114-colour-warp-hoist`, referencing
HANDOFF-228, SPEC-114, STAGE-041, PROJ-006 and DEC-095.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
