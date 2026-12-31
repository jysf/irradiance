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
  id: HANDOFF-267
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-30
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-129

project:
  id: PROJ-002
  stage: STAGE-046
repo:
  id: irradiance

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-6               # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript               # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 7543140               # REAL combined count — what cost-audit reads
  estimated_usd: 6.31              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 36
  branch: feat/spec-129-warp-kernel
  pr: https://github.com/jysf/irradiance/pull/533
  completed_at: 2026-12-30         # YYYY-MM-DD
  notes: "Floor: transcript summed while the session was live. Priced at list rates; cache reads at 0.20 per million, 1-hour cache writes at 8."               # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-30
---

# HANDOFF-267: Build SPEC-129, a Catmull-Rom option for the lens-correction warp

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `SPEC-129` to `claude-opus-5` (acting as `implementer`, a separate
Claude Code session in its own worktree) for the **build** cycle. The task is to add `DevelopOptions::warp_kernel`
and `warp::apply_warp_with_into`, in the shape `DEC-106` fixes. With default options, nothing that exists today may change by a bit.

**Start only when both are true:** the design PR (SPEC-129, DEC-106, this file) is merged to `main`, and the 0.3.2 release PR
(531) is merged and tagged. The option ships in the release after 0.3.2.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-002-bayer-colour-develop/brief.md`
- **Stage:** `./projects/PROJ-002-bayer-colour-develop/stages/STAGE-046-an-optional-sharper-lens-correction-kernel.md`
- **Spec:** `./projects/PROJ-002-bayer-colour-develop/specs/SPEC-129-a-catmull-rom-option-for-the-lens-correction-warp.md`. The contract is its design, the probe's expected values, AC1 to AC10, the
  failing tests, the rule-clause map, mutants M1 to M11 and the moved assertions.
- **Decision:** `./decisions/DEC-106-a-sharper-warp-kernel-is-an-opt-in-develop-option-and-bilinear-stays-the-default.md`
  (proposed; it is accepted at ship). The maintainer approved the names on 2026-12-30.
- **Build prompt:** `./projects/PROJ-002-bayer-colour-develop/specs/prompts/SPEC-129-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-106`: the exact arithmetic, where the kernel applies and where it does not.
- `DEC-058`: a default `DevelopOptions` equals `develop_into` forever, and a new field needs no version bump.
- `DEC-059`: `warp_alpha` and the `FullActiveArea` bounds rule, both unchanged.
- `DEC-084`, `DEC-095`, `DEC-101`: the developed mix, its parity rule, and the framed warp all callers share.
- `DEC-087`: the per-plane colour step, which stays bilinear.
- `DEC-102`: the same bytes at every thread count.

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: tests land first against a stub and are seen red.
- `no-panics-on-untrusted-input`: no indexing, no `unwrap`, no unchecked arithmetic in `src/`.
- `provenance-recorded-per-algorithm`: one ledger row, class 1. No RAW engine or image library source may be read.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `one-spec-per-pr`.

### Prior related work

- `SPEC-064` (`warp_alpha`, the last warp option), `SPEC-112` and `SPEC-120` (the framed warp and its threads).
- `docs/reviews/2026-12-30-ir-review-01/probe/src/bin/kerneldesign.rs`: the design prototype. It is our own code, so it may be
  read. Do not copy it into the test as the reference: AC3 asks for one written from `DEC-106`.

## Expected Deliverables

- Every test in SPEC-129's `## Failing Tests` passes, and only the listed assertions move.
- The enum, the field, `apply_warp_with_into`, the routing, the fuzz bit and its two seeds, the two benchmark entries, and the docs in the spec's §7.
- A PR against `main` from `feat/spec-129-warp-kernel`. Its description lists this handoff, the spec, stage, project and decisions, "new DEC:
  none (DEC-106 was proposed at design)", the provenance row, the red-proof counts and the AC9 table.
- The gates, run and named in the handback:
  - `just test` (it already passes the all-features flag);
  - `just lint`, `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`, `just fmt-check`;
  - `just doc-check`, plus `rustup run stable cargo doc` with warnings denied, because CI's rustdoc is newer;
  - `just wasm-check`, `just msrv`, `just validate`, `just decisions-index --check`;
  - `just semver-check-offline` against the newest released baseline that is cached, `minor`. Name the baseline used. If 0.3.2 is not cached, say so and do not download it;
  - `just fuzz-seeds`, then the develop target for 60 seconds.

## Out of Scope

- Lanczos3, a strength control, or a change of default.
- Options on the colour develop, or any change to the per-plane chromatic-aberration step.
- Onyx, and cutting a release.
- Speed work beyond what AC9 needs. If AC9 fails, stop and report the figures; do not widen the bound.

## Watch-outs (read before the first edit)

- **The argument limit.** `warp_framed_planned` already takes seven arguments, clippy's default maximum. Prefer carrying the kernel with
  the radial plan or map (as `with_stride` does) to an eighth argument and a new `allow`.
  Choose the sampler once, outside the pixel loop.
- **The clamp area.** Clamp the taps to the `ActiveArea`, not to the wider plane `stride` walks. M8 is the only test that sees this, and only with
  the bad-pixel fix, the 65535 border and a crop that reaches the edge.
- **What tests cannot see.** Rows before columns, a fused multiply-add and Horner weights gave no difference on F1 or F2. Write the
  arithmetic exactly as `DEC-106` item 3 does. Verify checks it by reading.
- **The pins come from outside the library.** If a digest or a mutant count differs, stop and report it. Do not re-record it. The same goes for a difference on the x86_64 CI leg.
- **The citation.** Keys 1981 was not opened at design. Confirm it from the paper or its abstract page, or leave it out.
- **AC9 timing.** Measure on an idle machine and record the load. The `main` binary for `--against` does not know the new entries; that is
  expected, since only `develop` and `develop_threaded` are compared with it.
- **Line numbers.** The spec's were read at `a43449e`, and the 0.3.2 release may have moved them. Find the code by name.
- **Corpus files are read only.** Put no path, name or location of a photograph in the repo or the PR.
- Commit bodies are plain prose with no code tokens, or the push is rejected. Use `/usr/bin/git` and stage explicit paths.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `feat/spec-129-warp-kernel`, https://github.com/jysf/irradiance/pull/533
- **Completed at:** 2026-12-30
- **All acceptance criteria met?** Yes, on arm64. The x86_64 leg is CI's; if a digest or a mutant count differs there, it is a finding and must not be re-recorded.

**Red first.** The first commit is the stub, in which `CatmullRom` runs bilinear, with the tests. Against it 8 of the 11 tests in `tests/warp_kernel.rs`
failed: pins, reference, mutants, overshoot, noise, mono develop, developed mix, and threads and scratch. The three guards passed: default unchanged, constant
planes, no effect without a warp. Of the unit tests, `catmull_rom_weights_are_exact` failed.

**Pins.** The F1 and F2 digests, the F3 and F4 rows and every mutant count equal the spec's.

| Mutant | Samples that differ |
|---|---|
| none (control), F1 and F2 | 0 of 2,867 each |
| M1 bilinear, F1 | 2,816 of 2,867 |
| M2 a = -0.75, F1 | 2,835 of 2,867 |
| M3 outer weights swapped, F1 | 2,852 of 2,867 |
| M4 bilinear down, F1 | 2,789 of 2,867 |
| M5 truncated, F1 | 1,411 of 2,867 |
| M6 outside is zero, F2 | 205 of 2,867 |
| M7 outside is mirrored, F2 | 209 of 2,867 |
| M8 taps clamped to the raw plane | 136 of 1,200 |
| M9 result wrapped, F1 | 30 of 2,867 |
| M10 negative weights dropped, F1 | 2,866 of 2,867 |

Mutating the library itself, in a scratch copy with an unmutated control that passed 13 of 13: M8 fails 5 tests, among them `mono_develop_honours_the_kernel`;
M11 fails `developed_mix_honours_the_kernel` and `threads_and_scratch_agree`; an interior fast path that is one column too wide fails 4 tests.

**AC9.** One held Q2 Monochrom frame, Apple M4 Pro, 5 rounds, each binary's median of the children's bests, all from the same run. Load average 3.5 before the
first run and 5.8 after the second: a desktop with nothing else of ours running, not a fully idle machine.

| Threads | Entry | ms | Against `develop` in its form | Default against `main` |
|---|---|---|---|---|
| 1 | `develop` | 311.8 | | 0.986 |
| 1 | `develop_threaded` | 313.0 | | 0.990 |
| 1 | `develop_catmull` | 567.5 | 1.82x | |
| 1 | `develop_catmull_threaded` | 569.5 | 1.82x | |
| 8 | `develop` | 315.8 | | 1.007 |
| 8 | `develop_threaded` | 55.8 | | 1.015 |
| 8 | `develop_catmull` | 573.0 | 1.81x | |
| 8 | `develop_catmull_threaded` | 90.0 | 1.61x | |

The limits are 2.0x and 1.05x. Peak memory is the same for both kernels (372 MB). The threaded and single-thread digests agree for each kernel. The benchmark exits
1 with `--against` because the `main` binary does not know the two new entries, as the watch-out expected.

**Gates.** All passed: `just test` (in parts, see below), `just lint`, `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`, `just fmt-check`, `just doc-check`,
`rustup run stable cargo doc` with warnings denied, `just wasm-check`, `just msrv`, `just validate`, `just decisions-index --check`, `just fuzz-seeds`.
`just semver-check-offline 0.3.2 minor` used the cached 0.3.2: 202 checks passed, no update required. The develop fuzz target ran 248,050 inputs in 61 seconds, clean.

`just test` was not one clean run. The single run passed 1,153 tests and stopped at `every_readme_rust_block_is_compiled_here`, because the README example had changed and its
compiled copy in `tests/readme_examples.rs` had not. After updating that copy (no library change), these ran with the recipe's flags and passed: `readme_examples`, the 11 test
files the stop had skipped, the doctests, and the recipe's six allocation tests. CI runs the whole suite.

### Cost self-report

- **Tokens (total):** 7,543,140 (floor)
- **Estimated USD:** 6.31
- **Duration (minutes):** 36
- **Source of the number:** this session's transcript, one count per message id, taken while the session was live. Priced at the list rates for `claude-opus-5-6`,
  read from the pricing page on 2026-12-30: 4 in, 8 for 1-hour cache writes, 0.20 for cache reads, 20 out, per million.

### Drift and new artifacts

- **New decisions emitted:** none. `DEC-106` was proposed at design.
- **Deviations from spec:**
  - `threads_and_scratch_agree` compares exact allocation counts for the unthreaded entries and at one thread. At 2, 3 and 8 threads it counts only allocations at
    least as large as the scratch buffer, and asserts exactly one. Spawning threads makes small allocations whose number varied from run to run (31 to 33 at three threads),
    under `Bilinear` too. Scratch lengths are still compared at every thread count.
  - The ledger row cites no paper. Keys 1981 was found only through a search summary, which confirms the volume and pages but not the a = -0.5 kernel, and neither the paper nor
    its abstract page was opened. The row rests on the Hermite derivation in `DEC-106`.
- **Moved assertions:** only the listed ones, in `entries_for_cfa_and_mono`. `tests/readme_examples.rs` is not on the list: it holds a verbatim compiled copy of the README
  examples, so its copy of the options example changed with the README. No assertion in it moved.
- **Follow-up work identified:** none.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — That allocation counts must match "at every thread count" is not testable exactly with threads, because spawning them allocates a varying amount.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Read how the benchmark's filters pair before the first timing run. `--body` binds only to the next `--entry`, so my first run timed every body and was stopped.
