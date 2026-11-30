# SPEC-110 — build cycle prompt

You are the **implementer** for SPEC-110 (PROJ-006, STAGE-041), build cycle.
Everything is on `main` once the design PR is merged. Cut your branch from `origin/main`
(fetch first). Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch
state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-221-build-speed-up-the-sensor-geometry-ca-step-output-identical.md`.
   It has your context, the probe's numbers, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-110-speed-up-the-sensor-geometry-ca-step-output-identical.md`.
   "Which changes keep every byte", "The design", the Acceptance Criteria, the Failing Tests,
   the rule-clause map and the eight mutants are the contract.
3. `decisions/DEC-087-the-sensor-geometry-planes-resample-red-and-blue-to-green-geometry-and-leave-green-warp-to-the-consumer.md`
   items 3 and 4, then `DEC-024`, `DEC-088` item 3, `DEC-093` and `DEC-091`.
4. The STAGE-041 file's Design Notes and `## Baseline`.
5. The code the spec cites (`src/warp.rs` `bilinear_sample_with`, `ratio`, `ChromaticShift`;
   `src/color.rs` `CaDelay` and its four users), `tests/support/ca_reference.rs`, then
   `AGENTS.md` and `guidance/toolchain-brief.md`.
6. The prototype diffs in the notes folder the handoff names. They show the shape that
   measured 1,902 ms; they are not lint-clean, carry temporary switches, and build the column
   table for every caller, which the design does not keep.

## The change

- `src/warp.rs`: `bilinear_sample_with` through two `#[inline(always)]` helpers (taps,
  blend; the same statements); `ChromaticShift` gains the per-row geometry, the column table
  (built with today's expressions) and the per-pixel resample of red and blue sharing σ,
  all `#[inline(always)]` and free of closures in the per-pixel path; `value` kept verbatim
  as the AC1 reference.
- `src/color.rs`: `CaDelay::finish` resamples through them and finds ring rows by window
  offset, with the modulo in a `#[cold]` `#[inline(never)]` function; `CaDelay::new` takes an
  optional column table; only the two sensor-geometry users allocate and lend it.
- The tests the spec lists, and the doc text it lists as moved.
- `CHANGELOG.md`: one `[Unreleased]` line.
- `reports/perf/spec-110.toml`: the full sweep.

Do NOT:
- change any output, `DEVELOP_VERSION` or `MONO_MIX_VERSION`;
- change any floating-point operation, operand or order (no reciprocal of `m`, no `mul_add`,
  no reassociation, no `f32`, no new compiler flag);
- lend the column table to the developed mix or the warped colour band, or change
  `scratch_len`, `ca_ring_len` or `H`;
- add a threaded entry, a public item, a dependency or `unsafe`;
- commit any `-PB` file or derived pixel. Only the TOML of scalars and digests is committed.

If a pre-registered number (AC6's 0.88×, AC7's 1.02×, AC8's 1.10× and 1.02×) fails, report it
with its cause. Do not edit the number.

## Order of work

1. On `main`, write AC1's bit comparison and AC2's fixtures against today's statements
   (copied verbatim from `value` and `bilinear_sample_with` at `b236929` into the tests as
   the reference), and AC3's new `tests/plane_warp.rs` fixtures. AC3's pass on `main`; AC1's
   and AC2's cannot compile until the helpers exist. Record that.
2. The kernel split (`bilinear_taps`, `bilinear_blend`) with `bilinear_sample_with` calling
   them; `bilinear_split_equals_the_kernel` green; the gates green.
3. The per-row, per-column and per-pixel resample, the window ring index, the optional
   column table. Make every test pass. Check the hot loop with `objdump -d` (the handoff says
   how) and record what it shows.
4. Show each of the eight mutants red with a temporary patch (in a scratch copy, or reverted
   in the same command so a crash cannot leave it applied), and name the failing test.
5. Run the tier-B tests with the corpus:
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images cargo test --release --all-features --test leica_colour`.
6. Commit. Run the throwaway main-versus-branch corpus sweep (AC5; the design's binary is in
   the notes folder, about 4 minutes a side) **in the background**. Then, from that clean
   commit, the full sweep at the defaults, in the background too (about 12 minutes):
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just perf-bench --out reports/perf/spec-110.toml`.
   It compares with the committed baseline and must exit 0. Check AC6 to AC8 against it.
7. Run the gates. `just test` takes the corpus variable above; never pass it
   `--all-features`. Also run `just lint-ci`, `just fmt-check`, `just doc-check`,
   `just lint-no-allow`, `just wasm-check`, `just validate`, `just cost-audit`, and the
   `warp_opcode` fuzz target for at least 10 minutes.

## Hand back

Fill HANDOFF-221's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a PR
against `main` (SPEC-110 only) from `feat/spec-110-ca-step`, referencing HANDOFF-221,
SPEC-110, STAGE-041, PROJ-006 and DEC-087.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
