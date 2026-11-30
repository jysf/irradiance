# SPEC-111 — build cycle prompt

You are the **implementer** for SPEC-111 (PROJ-006, STAGE-041), build cycle.
Everything is on `main` once the design PR is merged. Cut your branch from `origin/main`
(fetch first). Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch
state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-223-build-move-every-other-colour-caller-onto-the-four-row-green-ring.md`.
   It has your context, the probe's numbers, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-111-move-every-other-colour-caller-onto-the-four-row-green-ring.md`.
   The caller list, "Interaction with the CA step", "Time, probed", the Acceptance Criteria,
   the Failing Tests, the rule-clause map, the five mutants and the moved assertions are the
   contract.
3. `decisions/DEC-094-every-colour-caller-keeps-its-finalised-green-in-the-four-row-ring.md`,
   then `DEC-093`, `DEC-042`, `DEC-044`, `DEC-060` §2, `DEC-084` item 6, `DEC-088` items 3
   and 4, and `DEC-091`.
4. The STAGE-041 file's Design Notes and `## Baseline`, and the signal
   `single-perf-sweep-cannot-judge-a-thin-time-ceiling` in `guidance/signals.yaml`.
5. The code the spec cites (`src/demosaic.rs` traversals and `GreenRows`; `src/color.rs`
   callers; `src/develop.rs` scratch), then `AGENTS.md` and `guidance/toolchain-brief.md`.
6. The prototype diff in the notes folder the handoff names. Part 1 is the shape the design
   chose; part 2 is a measured alternative it did not choose. Neither is lint-clean.

## The change

- `src/demosaic.rs`: `GreenRing` in the whole-plane and band traversals;
  `develop_color_fused` allocates one `(RING + GREEN_RING_ROWS)·w` buffer and takes no
  `green`; `develop_rows_banded` allocates `band_ring_work_len(w)`; `GreenRing::rows(h)` is
  `min(h, 4)`; `mix_strip_work_len` is `w·(min(h, 4) + RING)`; `GreenPlane` and the plane
  band form kept as `#[cfg(test)]` oracles.
- `src/color.rs`: `develop_color_with` and `srgb_linear_plane_shifted` allocate no plane.
- `src/develop.rs`: the mix's `T`, its docs, and the moved unit-test literals.
- The tests the spec lists, the moved assertions it lists, and the doc text it lists.
- `CHANGELOG.md`: one `[Unreleased]` "Changed" entry.
- `reports/perf/spec-111.toml`: the full sweep.

Do NOT:
- change any output, `DEVELOP_VERSION` or `MONO_MIX_VERSION`;
- change the warped colour develop, the CA step, `H`, `ca_ring_len`, the strip height or
  the band extents;
- drop the developed mix's strips;
- add a public item, a dependency or `unsafe`;
- commit any `-PB` file or derived pixel. Only the TOML of scalars and digests is committed.

If a pre-registered number (AC8's peaks, AC9's 1.04× on the median of five alternating
rounds, the 1.10× sanity bound) fails, report it with its cause. Do not edit the number.

## Order of work

1. On `main`, copy today's plane-indexed whole-plane and band traversals into `#[cfg(test)]`
   oracles, and write AC1, AC6's new test and AC7. Record which fail on `main` and how
   (AC1 does not compile until `develop_color_fused` loses `green`).
2. Switch the storage, the work sizes and the mix's `T`; move the listed assertions; make
   every test pass.
3. Show each of the five mutants red with a temporary patch (in a scratch copy, or reverted
   in the same command so a crash cannot leave it applied), and name the failing test.
4. Run the tier-B tests with the corpus:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
5. Commit. Run the main-versus-branch corpus sweep (AC4; the design's binary is in the
   notes folder; drop it into `examples/` of two scratch worktrees, never this branch) in
   the background. Then, from that clean commit, the full sweep at the defaults, in the
   background too:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just perf-bench --out reports/perf/spec-111.toml`.
   It must exit 0. Check AC8 against it.
6. AC9: at least five alternating rounds of `main` and the build head over the 14 rows,
   with no other job of yours running (the design's `spec-111-design-rounds.sh.txt`).
   Report every row's median ratio, its range and the load.
7. Run the gates: `just test` takes the corpus variable above (never pass it
   `--all-features`), `just lint-ci`, `just fmt-check`, `just doc-check`,
   `just lint-no-allow`, `just wasm-check`, `just validate`, `just cost-audit`, and the
   `demosaic` fuzz target for at least 10 minutes.

## Hand back

Fill HANDOFF-223's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a PR
against `main` (SPEC-111 only) from `feat/spec-111-green-ring`, referencing HANDOFF-223,
SPEC-111, STAGE-041, PROJ-006 and DEC-094.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
