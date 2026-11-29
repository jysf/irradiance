# SPEC-109 — build cycle prompt

You are the **implementer** for SPEC-109 (PROJ-006, STAGE-041), build cycle.
Everything is on `main` once the design PR is merged. Cut your branch from `origin/main`
(fetch first). Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch
state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-219-build-stream-the-warped-colour-develop-through-a-camera-row-ring-p.md`.
   It has your context, the probe's numbers, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-109-stream-the-warped-colour-develop-through-a-camera-row-ring-p.md`.
   "The design", the Acceptance Criteria, the Failing Tests, the rule-clause map and the
   eight mutants are the contract.
3. `decisions/DEC-093-the-warped-colour-develop-streams-each-band-of-crop-rows-through-its-own-camera-row-ring-and-a-four-row-green-ring.md`,
   then `DEC-092`, `DEC-088` item 2, `DEC-087` item 4, `DEC-044` and `DEC-042`.
4. The STAGE-041 file's Design Notes and `## Baseline`, and SPEC-108's verify numbers in its
   backlog line.
5. The code the spec cites (`src/color.rs` `develop_color_warped`, `fill_camera_banded`,
   `gather_warped_banded`, `srgb_linear_plane_rows_shifted`, `CaDelay`, the threaded entries
   and their `_bands` reports; `src/demosaic.rs` `develop_color_fused_in`,
   `develop_rows_banded_in`, `cache_rgb_interior`, `green_plane_sample`, `run_row_bands`;
   `src/warp.rs` `source_coord`, `bilinear_sample_with`, `warp_sample3`), then `AGENTS.md`
   and `guidance/toolchain-brief.md`.

## The change

- `src/demosaic.rs`: the fused kernel's green storage becomes a type parameter (the plane,
  today's code, for every existing caller; a four-row ring for the new path); the band
  traversal accepts the ring; `run_row_bands`' queue takes a payload per band.
- `src/warp.rs`: a crate-private per-row bound of `W`'s read rows (DEC-093 item 1).
- `src/color.rs`: the warped body becomes the band driver for every thread count (plan,
  hostile cap, `dst` segments, a streamed band with its camera ring, the miss count); the two
  SPEC-108 phase functions go; the `_bands` report carries the band count, ring rows and
  misses, for the single-thread entry too.
- The tests the spec lists, and the doc text it lists as moved.
- `CHANGELOG.md`: one `[Unreleased]` line.
- `reports/perf/spec-109.toml`: the full sweep.

Do NOT:
- change any output, `DEVELOP_VERSION` or `MONO_MIX_VERSION`;
- give any other colour caller the green ring (FU-1), or change any scratch size;
- add a public item, a dependency or `unsafe`;
- commit any `-PB` file or derived pixel. Only the TOML of scalars and digests is committed.

If a pre-registered number (AC5's 0.70× and 0.78×, AC6's 1.10× of SPEC-108, AC7's 1.10×)
fails, report it with its cause. Do not edit the number.

## Order of work

1. On `main`, compute AC2's tier-A digests (every warped fixture, orientation, `u16` and
   `f32`) and write `warped_colour_is_main_s_bytes` with them. Write
   `tests/colour_ring_alloc.rs` and the AC1 report test. Run them on `main`: the pins pass,
   the alloc guard and the report test fail. Record that.
2. The kernel's green parameter with the plane everywhere. Run the gates and
   `just perf-bench --body LEICA-M11-PB/leica_m11_01.dng` (manifest path) to see the unwarped
   rows unchanged.
3. The bound, the plan, the carving and the band driver. Make every test pass.
4. Show each of the eight mutants red with a temporary patch (in a scratch copy, or reverted
   in the same command so a crash cannot leave it applied), and name the failing test.
   Mutant 2 may be equivalent; argue it if it survives.
5. Run the tier-B test with the corpus:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images cargo test --release --all-features --test leica_colour ac7_the_opcode_files_develop`.
6. Commit, then run the full sweep at the defaults **in the background** (about 12 minutes)
   from that clean commit:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just perf-bench --out reports/perf/spec-109.toml`.
   It compares with the committed baseline and must exit 0. Check AC5 to AC8 against it.
   Then the throwaway main-versus-branch corpus sweep (AC4), in the background too.
7. Run the gates. `just test` takes the corpus variable above; never pass it
   `--all-features`. Also run `just lint-ci`, `just fmt-check`, `just doc-check`,
   `just lint-no-allow`, `just wasm-check`, `just validate` and `just cost-audit`.

## Hand back

Fill HANDOFF-219's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a PR
against `main` (SPEC-109 only) from `feat/spec-109-camera-ring`, referencing HANDOFF-219,
SPEC-109, STAGE-041, PROJ-006 and DEC-093.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
End the PR description with:
🤖 Generated with [Claude Code](https://claude.com/claude-code)

Report back:
- the PR number and CI state;
- the pins passing on `main`, and the alloc guard and report test red on `main`, green after;
- the eight mutants and the test that caught each (or the equivalence argument);
- the AC5 to AC7 rows as ratios and in MB and ms, and any AC8 row outside its band;
- the chosen tile height `K`;
- whether every digest held, every threaded form equalled its partner, and the
  main-versus-branch sweep's line count;
- the sweep's wall time and what else was running;
- the true token cost.
