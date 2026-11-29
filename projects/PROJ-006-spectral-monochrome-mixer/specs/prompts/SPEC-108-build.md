# SPEC-108 — build cycle prompt

You are the **implementer** for SPEC-108 (PROJ-006, STAGE-041), build cycle.
Everything is on `main` once the design PR is merged. Cut your branch from `origin/main`
(fetch first). Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch
state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-217-build-thread-the-warped-colour-gather-bit-identical-for-any-thread.md`.
   It has your context, the probe's numbers, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-108-thread-the-warped-colour-gather-bit-identical-for-any-thread.md`.
   "The design", the Acceptance Criteria, the Failing Tests, the rule-clause map and the
   five mutants are the contract.
3. `decisions/DEC-092-the-warped-colour-develop-threads-in-two-banded-phases-over-one-shared-read-only-camera-buffer.md`,
   then `DEC-088` item 2 and `DEC-087` item 4.
4. The STAGE-041 file's Design Notes and `## Baseline`.
5. The code the spec cites (`src/color.rs` `develop_color_warped`,
   `srgb_linear_plane_rows_shifted`, `CaDelay`, the threaded entries;
   `src/demosaic.rs` `develop_rows_banded` and `run_row_bands`), then `AGENTS.md` and
   `guidance/toolchain-brief.md`.

## The change

- `src/color.rs`: the warped body takes a thread count. With `threads >= 2`, phase 1 fills
  the camera buffer over `ActiveArea` row bands (the CA rows form when the step runs) and
  phase 2 gathers over output row bands from the read-only buffer, in tiles. The threaded
  entries route a warped sensor there instead of falling back. `threads <= 1` and the
  single-thread entries are unchanged.
- `src/develop.rs`: expose what phase 2 needs to map an output pixel to its `ActiveArea`
  position (`crop_source_coords` as `pub(crate)`, or a row-range form of
  `for_each_cropped_active_pixel`).
- The tests the spec lists, and the doc text it lists as moved.
- `CHANGELOG.md`: one `[Unreleased]` line.
- `reports/perf/spec-108.toml`: the full sweep.

Do NOT:
- change any output, `DEVELOP_VERSION` or `MONO_MIX_VERSION`;
- add a public item, a dependency or `unsafe`;
- touch the ring (FU-3), the unwarped orientation fallback, the mixer or the CA step's speed;
- commit any `-PB` file or derived pixel. Only the TOML of scalars and digests is committed.

If a pre-registered number (AC5's 0.20×, AC6's 1.02×) fails, report it with its cause. Do not
edit the number.

## Order of work

1. Extend the three test files' thread lists and write AC1's unit test. Run them on `main`:
   the output tests pass (they compare equal outputs) and AC1's test fails. Record that.
2. Implement the change and make every test pass.
3. Show each of the five mutants red with a temporary patch, and name the failing test.
4. Run the tier-B test with the corpus:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images cargo test --release --all-features --test leica_colour ac7_the_opcode_files_develop`.
5. Commit, then run the full sweep at the defaults **in the background** (about 12 minutes)
   from that clean commit:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just perf-bench --out reports/perf/spec-108.toml`.
   It compares with the committed baseline and must exit 0. Check AC5, AC6 and AC7 against
   it.
6. Run the gates. `just test` takes the corpus variable above; never pass it
   `--all-features`. Also run `just lint-ci`, `just fmt-check`, `just doc-check`,
   `just lint-no-allow`, `just wasm-check`, `just validate` and `just cost-audit`.

## Hand back

Fill HANDOFF-217's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a PR
against `main` (SPEC-108 only) from `feat/spec-108-thread-warped-gather`, referencing
HANDOFF-217, SPEC-108, STAGE-041, PROJ-006 and DEC-092.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
End the PR description with:
🤖 Generated with [Claude Code](https://claude.com/claude-code)

Report back:
- the PR number and CI state;
- AC1's unit test red on `main` and green after;
- the five mutants and the test that caught each;
- the AC5 and AC6 rows as ratios against the baseline, and any AC7 row outside its band;
- whether every digest held and every threaded form equalled its partner;
- the sweep's wall time and what else was running;
- the true token cost.
