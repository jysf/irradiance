# SPEC-113 — build cycle prompt

You are the **implementer** for SPEC-113 (PROJ-006, STAGE-041), build cycle. It is built
**before** SPEC-114, which judges its time ceilings with this spec's mode.
Everything is on `main` once the design PR is merged. Cut your branch from `origin/main`
(fetch first). Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch
state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-227-build-perf-harness-alternating-rounds-and-slow-child-re-runs.md`.
   It has your context, the design's numbers, the watch-outs and the handback you must
   fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-113-perf-harness-alternating-rounds-and-slow-child-re-runs.md`.
   The Acceptance Criteria, the Failing Tests, the rule-clause map and the mutants are the
   contract.
3. `decisions/DEC-091-stage-041-measures-an-os-peak-per-child-process-best-of-five-and-gates-only-on-digests.md`,
   items 1 to 6 and the proposed items 7 to 9.
4. The STAGE-041 file's Design Notes, and the signal
   `single-perf-sweep-cannot-judge-a-thin-time-ceiling` in `guidance/signals.yaml`.
5. `examples/perf-bench.rs`, `tests/support/perf_bench.rs`, `tests/perf_bench.rs`,
   `app.just:468`, then `AGENTS.md` and `guidance/toolchain-brief.md`.
6. The by-hand rounds script and output in the notes folder the handoff names.

## The change

- `tests/support/perf_bench.rs`: `--rounds` and `--against` in `Options`, `parse_args` and
  `USAGE`; pure helpers for the round plan, the slow-child rule, the replacements, the row
  statistic, the versus row, the cross-binary digest check, and the writer and reader of
  the new keys and `[[versus]]` tables.
- `examples/perf-bench.rs`: run the plan, spawn the `--against` binary's children with the
  same `--child` arguments under the same `/usr/bin/time`, apply the rule, run the
  replacements after the last round, check the digests, print the versus section and the
  `SLOW-CHILD` lines, write the new keys.
- `tests/perf_bench.rs`: the spec's tests.
- The STAGE-041 Design Notes' "Measure before and after" bullet: one sentence naming the
  mode.

Do NOT:
- touch `src/` (AC10 checks `git diff --stat origin/main -- src/` is empty);
- change a default sweep's children, order, table or file (AC1 is byte for byte);
- change the child protocol, the digest scheme or the baseline;
- add a dependency, `unsafe` or a CI time gate;
- commit any report made from the `-PB` bodies.

If a pre-registered number fails (AC9's [0.97, 1.03]), report it with its cause and the
load. Do not edit the number.

## Order of work

1. Write the failing tests first (they do not compile on `main`), with AC1's literal taken
   from today's `write_results`.
2. Implement the helpers, then the example; make every test pass.
3. Show each pre-registered mutant red with a temporary patch (in a scratch copy, or
   reverted in the same command), and name the failing test.
4. Commit. Build `main` in a scratch worktree with its own `target/`, then run AC9 on a
   quiet machine with none of your own jobs running, recording the load; then its red
   proof with a perturbed copy in another scratch worktree.
5. Run the gates: `just test` with
   `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images` (never pass it
   `--all-features`), `just lint-ci`, `just fmt-check`, `just doc-check`,
   `just lint-no-allow`, `just validate`, `just cost-audit`, `just decisions-audit`. Locally,
   `just perf-bench` at the defaults exits 0 against the baseline (AC1); do not commit its
   output.

## Hand back

Fill HANDOFF-227's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too (AC9's tables as
text). Then open a PR against `main` (SPEC-113 only) from `feat/spec-113-perf-rounds`,
referencing HANDOFF-227, SPEC-113, STAGE-041, PROJ-006 and DEC-091.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
