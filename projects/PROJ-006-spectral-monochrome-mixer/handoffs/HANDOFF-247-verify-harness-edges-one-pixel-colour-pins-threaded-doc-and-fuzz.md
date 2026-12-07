---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md


handoff:
  id: HANDOFF-247
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-06
  status: completed                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-122

project:
  id: PROJ-006
  stage: STAGE-041
repo:
  id: irradiance

handback:
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 14336517           # REAL combined count — what cost-audit reads
  estimated_usd: 9.79             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 32
  branch: claude/spec-122-verify-0cda24
  pr: __PR__
  completed_at: 2026-12-06         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the final commit and the CI wait over transcript f74e216b-c063-4e58-b61a-68411fd2eeb4.jsonl (81 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 174 + cache-creation 165,682 (all 1-hour) + cache-read 14,127,966 + output 42,695, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x). Verdict approved with no source change; F-1 start-path window as a harness follow-up, F-2 and F-3 nits."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-247: Verify harness edges, one-pixel colour pins, threaded doc and fuzz

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-122` to a cold
`claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the build in
PR 466 (`feat/spec-122-harness-edges`, head `d95af86`, HANDOFF-246's handback).

## Context the Receiving Agent Needs

### Primary

- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-122-harness-edges-one-pixel-colour-pins-threaded-doc-and-fuzz.md`
- **Build handback:** HANDOFF-246; build evidence in the notes folder
  (`spec-122-build-evidence.md`, the design's `spec-122-design-*`).

### Decisions that apply

- `DEC-091` items 7 to 9, `DEC-102`, `DEC-095` item 1, `DEC-093`, `DEC-060`.

### Constraints that apply

- `oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`.
- STAGE-041: output-identical; `DEVELOP_VERSION` `"9"` and `MONO_MIX_VERSION` `"1"` do not
  move.

## Expected Deliverables

A verdict on PR 466: every acceptance criterion checked independently; the `--against`
check against more than the build's modes (directory, symlinks, a non-perf-bench
executable); the pairing rule and its quirk; the single-binary rounds row; the colour pins
against the `m = 0` mutant and `main`'s bytes; the rustdoc's figures; the fuzz block; the
start-path finding confirmed or refuted with a severity; mutants beyond M1 to M7. The
verify PR targets `feat/spec-122-harness-edges`.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Output exactly ONE of:
✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any source change beyond a minimal in-scope fix; the start-path harness fix (a
  follow-up); PROJ-007 and PROJ-008 files; merging.

## Return Criteria — how to hand back

Fill the `handback:` front matter and the `## Handback` section; set both statuses to
`completed`; return the verdict.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/spec-122-verify-0cda24`, PR __PR__ (https://github.com/jysf/irradiance/pull/__PR__), base `feat/spec-122-harness-edges`.
- **Completed at:** 2026-12-06
- **All acceptance criteria met?** yes, each re-checked here (Mac16,8, M4 Pro, 14 cores;
  corpus at `~/PSeven/experiments/crustimg_redo_plus/images`). Raw output in the notes
  folder as `spec-122-verify-evidence.md`.
- **For `verify`:** ✅ APPROVED at `d95af86`. No source change. This branch adds this
  handback and the timeline line.

**The code, read cold** (the diff against `b5af2b3`). Under `src/`, only the `src/color.rs`
tests module (one hunk, after `mod tests` at line 4796) and `src/develop.rs` lines that
start with `///` change. `tests/perf_bench.rs` loses exactly the three pre-approved
assertions. `print_rounds` now delegates every row to `rounds_row`. The parent filters
bodies with `selects_body` and rows with `selects`. `check_against` checks `is_file`
(which follows symlinks) and then `mode & 0o111`. The fuzz block sits after the SPEC-066
collapse and has no early return, so the SPEC-065 scratch block still runs on every
input. It indexes nothing, and the seeds are untouched.

**AC by AC (independent results).**

- **AC1:** test green. By hand, with the branch's release `perf-bench`, each of these exits
  2 with the usage line and no child line: `--against Cargo.toml`, a 644 copy of
  `perf-bench` itself, and a symlink to a 644 file (`is not executable`); a directory, a
  dangling symlink and a missing path (`is not an existing file`). A symlink to the
  executable `perf-bench` passes, and a 2-round run ratio is 1.004. `/bin/echo` (executable,
  not a perf-bench) passes the pre-check as the spec intends. Its children exit 1, the row
  reads `no children` for it with this binary's 1,425.7 ms, and the run exits 1, which is
  the unchanged rule for failed `against` children.
- **AC2:** test green; the `/bin/echo` run above is a real single-binary row:
  `| LEICA-M11-PB/leica_m11_01.dng | mix_plane | 1425.7 | no children | n/a | 1425.7-1425.7 |  | n/a |  |  |`, 11 pipes, exit 1.
- **AC3:** tests green. `--rounds 2 --runs 1 --against <main's perf-bench> --body Q3
  --entry develop_threaded --body M11 --entry mix_plane` swept exactly those two rows,
  exit 0. The documented quirk is in the module doc and `parse_args`.
  `--body A --entry x --entry y` gives `(A, x), (any, y)`, and the new test asserts it.
  Matching is by substring (`--entry colour_u16` also sweeps `colour_u16_threaded`, as the
  build saw); that is the maintainer's choice and is documented.
- **AC4:** the default `--runs 1 --no-baseline` sweep of the branch and of `main`
  (`b5af2b3`, built in a scratch worktree) each gave 78 `[[result]]` records, and their
  `body`, `entry` and `digest` lines are identical in order (`diff` clean). Reversing the
  one pair (`--entry colour --body Q2` on the branch, `--body Q2 --entry colour` on `main`)
  gave the same 8 records on both.
- **AC5:** both tests green on the branch. To check the pins on `main`, I applied only the
  `src/color.rs` hunk to a `main` (`b5af2b3`) worktree, and both tests passed there. The
  fixtures are synthetic (the 24 x 20 `ca_sensor`) and need no corpus file.
- **AC6:** M6 (V6) red on both AC5 tests; the three older colour tests stay green under it
  (the gap closed). M5 red on `spec122_one_run…`.
- **AC7:** the figures were recomputed on `main` with a scratch example calling
  `scratch_len_threaded` on the Q3 luma mix: 121.76 MB at 1 thread, 883.87 MB at 1,000 and
  4,960.70 MB at `usize::MAX`, so the doc's 122 MB, 884 MB and 4.96 GB are right. The mono
  develop stays at 120.99 MB for every thread count, as the doc says. At 14 threads the
  mix needs 131.67 MB. `just doc-check` exit 0; every changed `src/develop.rs` line starts
  with `///`. One nit (F-2 below).
- **AC8:** my own `just fuzz-develop 600` run: `Done 14615597 runs in 601 second(s)`, exit 0, no crash. `just lint-fuzz` exit 0. Mutants M8
  and M9 (below) crash the target on the new block's messages.
- **AC9:** `DEVELOP_VERSION` `"9"` (`src/lib.rs:220`), `MONO_MIX_VERSION` `"1"`
  (`src/color.rs:1002`); every pin passes.
- **AC10:** `just test` (corpus set) 1,223 passed, 0 failed, 1 ignored; `lint-ci`,
  `fmt-check`, `doc-check`, `lint-no-allow`, `lint-fuzz`, `wasm-check`, `validate`,
  `cost-audit`, `decisions-audit` all exit 0.

**Mutants** (scratch worktree, each restored before the next; this tree's `src/` untouched):

- The build's M1 to M6 re-run, plus M3 and M4 written fresh here: all red on their named
  tests.
- Execute mask: owner-only `0o100` (M2), group-only `0o010`, other-only `0o001`,
  group-or-other `0o011`, all three required (`== 0o111`), and any permission bit
  (`0o777`) are all red on `spec122_an_against…`. The fixture now distinguishes every class.
- Pairs: `selects_body` with a missing body half matching nothing; `selects` with an empty
  list matching nothing; a missing entry half matching nothing; exact instead of substring
  entry match; `--body` filling a pair whose entry is empty; `--entry` overwriting the last
  pair's entry. All are red on `spec122_one_run…`.
- Rounds row: inverted ratio; swapped slow columns; a no-`--against` child count of 1 when
  there is none; `n/a` printed even when both binaries ran. All are red on
  `spec122_a_rounds_row…`.
- Colour: `RadialMap` `m` from `mx` only is red on all five colour pin tests. The CA step
  without its own `m = 0` return survives the five colour tests, but the existing
  `ca_fold_boundary_refuses` and `verify_the_mix_on_tiny_active_areas` catch it, so there is
  no gap. `source_coord` (the reference) without `m = 0` survives the five colour tests; it
  is not on the colour path, which is outside this spec.
- Fuzz M8: `develop_with_scratch_into_threaded` flips the first output sample at T >= 2.
  It crashed with `develop_with_scratch_into_threaded's output differs at 8 threads`.
- Fuzz M9: `develop_with_into_threaded` writes `dst[0]` before returning `Err` at T >= 2.
  It crashed with `develop_with_into_threaded wrote to dst before refusing at 4 threads`.
  Both crashed within 120 s from the seeds, so the scratch form and the refusal arm (which
  M7 does not exercise) are reached too.

**The start-path finding: confirmed, sharper than the build saw.** I copied one
`perf-bench` binary into scratch directories whose names differ only in length, and ran
M11 `mix_plane` (no rounds, `--runs 3`) from each, on 16 lengths for each binary. Results:

- The branch binary ran at 1,034 to 1,041 ms except at paths of 99, 103 and 107 characters,
  where it took 1,639 to 1,656 ms (1.59x).
- `main`'s binary ran at 1,023 to 1,040 ms except at 95 and 99 characters, where it took
  1,635 to 1,642 ms.
- So the same bytes have a slow window about 8 to 12 characters wide, and the window sits
  at a different length for each binary.
- `link_both`'s equal-length links remove only the difference between the two children's
  path lengths. Both children share the absolute length, which depends on the parent's
  build directory and on the parent's PID digits (`perf-bench-rounds-<pid>`). This
  session saw it happen: the same branch binary in the same tree read 1,425.7 ms in one
  rounds run and 1,031.2 ms in the next.
- Two byte-different binaries can therefore read about 1.6x or 0.63x on this row, or 1.0,
  from where and as which PID the parent ran.

Severity:

- **For STAGE-041's shipped measurements: low.** Every recorded `mix_plane` rounds ratio
  (SPEC-111 0.983 to 1.021, SPEC-112 0.977 and 1.002, SPEC-121 0.982 to 1.022) sits near
  1.0. The stage's real wins were seen on warped bodies by rounds, by the sweep and by the
  baseline together, so no shipped claim rests on a reading inside a slow window.
- **For future readings: medium.** One rounds run can report a false 1.4x to 1.6x
  regression, or a false gain, on a sensitive row; the baseline sweep shares the risk.
- Recommend a follow-up [XS] harness spec (F-1). Not fixed here: it is outside SPEC-122's
  Outputs.

**Findings** (no ship-blocker):

- **F-1 (follow-up, medium; harness).** The start-path window above. Suggested fix:
  - Spawn each round through link directories padded to a different length per round
    (the same set for both binaries, say 0 to 63 extra bytes), so the median spans offsets
    instead of sitting on one.
  - Or at least print the link path's length, and flag any row whose two binaries'
    per-round times split into two clusters.
  - A fixed short directory alone does not fix it: it moves the offset, it does not
    average over it.
- **F-2 (nit; rustdoc).** `develop_with_into_threaded`'s new paragraph says the call
  "spawns one thread per band". `run_bands` spawns `bands − 1` threads and the calling
  thread drains the queue too, as the paragraph above it says. "Runs one thread per band"
  would be exact. Documentation only; for the ship to take or leave.
- **F-3 (nit; fuzz).** On `Err`, the scratch-threaded call's `dst` is not checked for
  being untouched; the allocating one's is. The spec asked only for the same result, so
  this is not a deviation.

### Cost self-report

- **Tokens (total):** 14,336,517 (a floor: measured before the final commit and the CI wait)
- **Estimated USD:** 9.79 per component under `docs/cost-tracking.md` "Pricing" (5 and 25 USD
  per million, cache reads 0.1x, 1-hour cache writes 2x)
- **Duration (minutes):** 32 (first to last transcript line at measurement)
- **Source of the number:** this session's own transcript, deduplicated by `message.id`,
  largest `output_tokens` per message, input + cache creation + cache read + output.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:** F-1 (an [XS] harness line or a signal at the STAGE-041
  close); F-2 and F-3 for the ship to take or leave.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the contract. The build's start-path note gave one data point; a length
   sweep was needed to see that it is a window rather than "long path is slow".

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — `SPAWN_LINKS`' doc claims equal lengths remove the bias. They remove only the
   difference; the absolute length still matters per binary. A rounds reading should name
   that limit until F-1 lands.

3. **If you did this task again, what would you do differently?**
   — Run the length sweep first, on a quiet machine, before the CPU-heavy mutants and fuzz.
