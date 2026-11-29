# SPEC-107 — build cycle prompt

You are the **implementer** for SPEC-107 (PROJ-006, STAGE-041), build cycle.
Everything is on `main`. Use `/usr/bin/git` and `gh` (not `rtk git`, which has served
stale branch state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-215-build-a-benchmark-harness-for-the-colour-warp-and-mixer-entries-wi.md`.
   It has your context, the probe's numbers, the watch-outs and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-107-a-benchmark-harness-for-the-colour-warp-and-mixer-entries-wi.md`.
   The entry table, "How it works", the flag table, the Acceptance Criteria, the Failing
   Tests and the rule-clause map are the contract.
3. `decisions/DEC-091-stage-041-measures-an-os-peak-per-child-process-best-of-five-and-gates-only-on-digests.md`.
4. The STAGE-041 file's Design Notes.
5. `examples/unpack-timing.rs`, then `AGENTS.md` and `guidance/toolchain-brief.md`.

## The change

- `tests/support/perf_bench.rs`: the pure logic. It parses the BSD and GNU
  `/usr/bin/time` output, computes best and median, the FNV-1a-64 digest (`u16` and `f32`
  bits), the child line format and parse, and the entry list for a CFA and a mono sensor.
  It writes the results TOML by hand and reads it back with the `toml` dev-dependency. It
  compares a run with a baseline, returning `New` or the list of mismatches, and it parses
  the arguments (the spec's flag table, with its defaults).
- `tests/perf_bench.rs`: the 12 tier-A tests the spec lists.
- `examples/perf-bench.rs`: the parent and child wiring, the machine lines (reuse
  `command_line` from `examples/unpack-timing.rs`), the table on stdout and the exit codes.
- `app.just`: `perf-bench *ARGS`, a release build, beside `unpack-timing`. Add one line for
  it in AGENTS.md §6.
- `reports/perf/stage-041-baseline.toml`: one full run at the defaults, from a clean commit
  of your branch.
- The STAGE-041 file: a `## Baseline` section after the Design Notes. It holds the machine
  line, the command, and per body a list of entries with best ms and peak MB (plus delta
  MB for the colour, warp and mix entries).

Do NOT:
- change anything under `src/`, or `Cargo.toml`;
- add a dependency, `unsafe` or an FFI;
- add a CI job, or gate time or memory anywhere;
- commit any `-PB` file, a crop, an image or any derived pixel. Only the TOML of scalars
  and digests is committed.

If a pre-registered number (the AC2 pins, the AC4 5 % attribution, the AC5 band) fails,
report it. Do not edit the number.

## Order of work

1. Write `tests/perf_bench.rs` and a stub support module, and see the tests fail. Record
   that in the handback.
2. Implement the support module and make the tests pass.
3. Implement the example, then run `just perf-bench --body Q2-MONO` and
   `just perf-bench --body LEICA-Q2/ --entry colour_u16` as smoke runs.
4. Commit, then run the full sweep at the defaults **in the background** (about 12 minutes),
   with `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images` and
   `--out reports/perf/stage-041-baseline.toml --no-baseline`. Check AC1, AC2, AC4 and
   AC5 against it.
5. Run the AC3 red-proof: change one digest in a temporary copy of the baseline (outside
   the repo), confirm exit 1 with the `DIGEST MISMATCH` line, and confirm the unmutated
   copy exits 0. Run AC6 with an empty temp corpus directory, and AC7.
6. Write the STAGE-041 `## Baseline` section from the TOML.
7. Run the gates. `just test` takes the corpus variable above; never pass it
   `--all-features`. Also run `just lint-ci`, `just fmt-check`, `just doc-check`,
   `just validate` and `just cost-audit`. `git diff origin/main -- src/ Cargo.toml` must be
   empty.

## Hand back

Fill HANDOFF-215's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a PR
against `main` (SPEC-107 only) from `feat/spec-107-perf-bench`, referencing HANDOFF-215,
SPEC-107, STAGE-041, PROJ-006 and DEC-091.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
End the PR description with:
🤖 Generated with [Claude Code](https://claude.com/claude-code)

Report back:
- the PR number;
- whether the AC2 digests equal the pins, and whether each threaded form and the scratch
  mix equal their partners;
- the Q3 colour row's attribution arithmetic (AC4) and the AC5 band check;
- the sweep's wall time;
- per body, the three largest best times and peaks;
- what the baseline suggests for the order of the stage backlog;
- the true token cost.
