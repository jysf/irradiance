# SPEC-112 — build cycle prompt

You are the **implementer** for SPEC-112 (PROJ-006, STAGE-041), build cycle.
Everything is on `main` once the design PR is merged. Cut your branch from `origin/main`
(fetch first). Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch
state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-225-build-cut-the-developed-mix-s-cost-output-identical.md`.
   It has your context, the probe's numbers, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-112-cut-the-developed-mix-s-cost-output-identical.md`.
   "Where the time goes", "The candidates, measured", the Acceptance Criteria, the Failing
   Tests, the rule-clause map, the mutants and the moved assertions are the contract.
3. `decisions/DEC-095-the-developed-mix-warps-straight-into-its-frame-through-a-hoisted-radial-map-in-one-strip.md`,
   then `DEC-084` items 5 to 7, `DEC-088` items 3 and 4, `DEC-094` item 4, `DEC-087`
   item 4, `DEC-060` §2, `DEC-043`, `DEC-044` and `DEC-091`.
4. The STAGE-041 file's Design Notes and `## Baseline`, and the signal
   `single-perf-sweep-cannot-judge-a-thin-time-ceiling` in `guidance/signals.yaml`.
5. The code the spec cites (`src/warp.rs` warp and CA geometry; `src/develop.rs` mix passes
   and scratch; `src/color.rs` strips and `CaDelay`; `src/demosaic.rs` `MIX_STRIP_ROWS`),
   then `AGENTS.md` and `guidance/toolchain-brief.md`.
6. The prototype diff in the notes folder the handoff names. It is env-switched and not
   lint-clean, and its column table is a `Vec`; the build puts it in the scratch.

## The change

- `src/warp.rs`: the hoisted radial map; `apply_warp_into` on it, the taps read by row
  offset, the `kt` refusal before the loop only for a non-empty plane.
- `src/develop.rs`: the mix's warp case writes the warp at each crop pixel straight into
  its oriented `dst` slot (no `A2`, no gather); `mix_strip_and_ring` and
  `mix_needed_scratch` take `C`; the moved unit-test literals and the docs.
- `src/color.rs`: one band per mix (no strip loop); the CA column table written into `C`
  and read by `CaDelay`.
- `src/demosaic.rs`: `MIX_STRIP_ROWS` goes.
- The tests the spec lists, the moved assertions it lists, and the doc text it lists.
- `CHANGELOG.md`: one `[Unreleased]` "Changed" entry.
- `reports/perf/spec-112.toml`: the full sweep.

Do NOT:
- change any output, `DEVELOP_VERSION` or `MONO_MIX_VERSION`;
- change `apply_warp_into`'s signature, errors or their order, the mono develop's passes or
  its `scratch_len`, the colour warp (`warp_sample3`), the CA arithmetic, `H`,
  `ca_ring_len` or the band traversal;
- add a threaded entry, a public item, a dependency or `unsafe`;
- commit any `-PB` file or derived pixel. Only the TOML of scalars and digests is committed.

If a pre-registered number (AC10's peaks, AC11's ceilings on the median of five
alternating rounds, its sanity bound) fails, report it with its cause. Do not edit the
number.

## Order of work

1. On `main`, copy today's per-pixel warp loop and today's warp-then-gather into
   `#[cfg(test)]` oracles, and write AC1 to AC6's tests. Record which fail on `main` and
   how.
2. Make the four changes; move the listed assertions; make every test pass.
3. Show each pre-registered mutant red with a temporary patch (in a scratch copy, or
   reverted in the same command so a crash cannot leave it applied), and name the failing
   test; say so for any that turns out equivalent.
4. Run the tier-B tests with the corpus:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
5. Commit. Run the main-versus-branch corpus sweep (AC8; the design's binary is in the
   notes folder; drop it into `examples/` of two scratch worktrees, never this branch) in
   the background. Then, from that clean commit, the full sweep at the defaults, in the
   background too:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just perf-bench --out reports/perf/spec-112.toml`.
   It must exit 0. Check AC10 against it.
6. AC11: at least five alternating rounds of `main` and the build head over the spec's
   rows, with no other job of yours running (the design's `spec-112-design-rounds.sh.txt`,
   minus its environment switches). Report every row's median ratio, its range and the
   load.
7. Run the gates: `just test` takes the corpus variable above (never pass it
   `--all-features`), `just lint-ci`, `just fmt-check`, `just doc-check`,
   `just lint-no-allow`, `just wasm-check`, `just validate`, `just cost-audit`,
   `just decisions-audit`, and the `develop` and `demosaic` fuzz targets for at least 10
   minutes each.

## Hand back

Fill HANDOFF-225's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a PR
against `main` (SPEC-112 only) from `feat/spec-112-developed-mix-cost`, referencing
HANDOFF-225, SPEC-112, STAGE-041, PROJ-006 and DEC-095.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
