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
  id: HANDOFF-269
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-30
  status: completed                  # pending | accepted | completed | rejected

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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-6                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 5407359               # REAL combined count — what cost-audit reads
  estimated_usd: 3.80              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 29
  branch: verify/spec-129-warp-kernel
  pr: https://github.com/jysf/irradiance/pull/537
  completed_at: 2026-12-30               # YYYY-MM-DD
  notes: "A floor, taken before the handback commit. 25 messages, no subagents: input 52, cache writes 236,893 (236,893 of them 1-hour), cache reads 5,126,479, output 43,935. List rates per million, read from the pricing page: 4 in, 8 for 1-hour and 5 for 5-minute cache writes, 0.20 cache reads, 20 out. Verdict approved at 8327ded with FU-1 to FU-3."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-30
---

# HANDOFF-269: Verify SPEC-129, a Catmull-Rom option for the lens-correction warp

## Delegation Summary

The STAGE-046 orchestrating session (acting as `architect`) hands `SPEC-129` to a cold session (acting as `verifier`) for the
**verify** cycle. The build merged in PR 533 (head `84d0e70`) as `8327ded` on `main`; its handback is in HANDOFF-267.
Re-derive every check from the spec, `DEC-106` and the code. The builder's report is a claim, not evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-bayer-colour-develop/specs/SPEC-129-a-catmull-rom-option-for-the-lens-correction-warp.md`
- **Stage:** `./projects/PROJ-002-bayer-colour-develop/stages/STAGE-046-an-optional-sharper-lens-correction-kernel.md`
- **Decision:** `./decisions/DEC-106-a-sharper-warp-kernel-is-an-opt-in-develop-option-and-bilinear-stays-the-default.md` (proposed; the ship accepts it)
- **Build handback:** HANDOFF-267
- **Verify prompt:** `./projects/PROJ-002-bayer-colour-develop/specs/prompts/SPEC-129-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During verify"

### Decisions that apply

`DEC-106`, `DEC-024`, `DEC-058`, `DEC-059`, `DEC-084`, `DEC-087`, `DEC-095`, `DEC-101`, `DEC-102`.

### Constraints that apply

`oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`, `provenance-recorded-per-algorithm`,
`no-new-top-level-deps-without-decision`, `one-spec-per-pr`.

## Expected Deliverables

- A verdict, with findings labelled `SB-N` (ship-blocking) or `FU-N` (follow-up), in this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-129`.
- A verify PR against `main` that holds only paperwork.

### The verify contract

1. Every acceptance criterion with the verifier's own evidence, `just test` as one complete run, and every gate HANDOFF-267 lists.
2. The default is unchanged: `Bilinear` byte for byte against `v0.3.2`, on both raw paths, framed and unframed, at several thread counts.
3. The sampler against `DEC-106` item 3 with an oracle the verifier writes: clamped edges, the fast path's boundary, whole pixels,
   overshoot, and non-finite or extreme coefficients.
4. The designed mutants go red on a scratch copy of the crate, never in the tracked tree.
5. The builder's deviations: the narrower allocation test, `tests/readme_examples.rs`, and the provenance row without Keys 1981.
6. AC9 re-measured, with the load average.
7. CI on `main` at `8327ded`, both determinism jobs included. No digest is re-recorded.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything found, or any change to `src/` or `tests/`.
- Merging, tagging, publishing, or starting the ship cycle.
- `SPEC-127`.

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

- **Branch / PR:** `verify/spec-129-warp-kernel`, https://github.com/jysf/irradiance/pull/537
- **Completed at:** 2026-12-30
- **All acceptance criteria met?** yes, AC1 to AC10. Three follow-ups below, none ship-blocking.
- **For `verify`:** ✅ **APPROVED at `8327ded`** (the PR 533 merge on `main`), with follow-ups.

#### Gates (run by this session, macOS arm64, all exit 0)

- `just test`: **one complete run**, 1,346 passed, 0 failed, 1 ignored, with the Tier-B corpus present. The only SKIP lines were the four optional Adobe SDK
  cross-checks, whose environment variables are not set here.
- `just lint`, `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`, `just fmt-check`, `just doc-check`, stable `cargo doc` with warnings denied,
  `just wasm-check`, `just msrv`, `just validate`, `just decisions-index --check`, `just cost-audit`, `just pb-guard`, `just name-length-check`.
- `just semver-check-offline 0.3.2 minor`: 202 checks passed, no update required. `Cargo.toml` is unchanged since `v0.3.2`, so `[dependencies]` is still empty.
- `just fuzz-seeds` reproduces the committed seeds with no diff. `just fuzz-develop 60`: 302,829 runs in 61 seconds, clean.
- `just decisions-audit --changed c83d02a`: advisory, exit 0.
- **CI on `8327ded`** (run 52918550563): every job green. Both determinism jobs passed (arm64 and x86_64, 18 tests each in debug and release). Those jobs run
  only `tests/determinism.rs`; the new kernel's pins are checked on x86_64 by `rust / test`, whose log shows all 11 `warp_kernel` tests `ok`.

#### 1. The default is unchanged

The same dump program was built in a copy of `v0.3.2` (`c83d02a`) and a copy of `8327ded`, and the outputs compared with `cmp`.

- **Synthetic:** 34,232 cases (32,276 developed, the rest refused, with equal errors), 338 MB, **identical**. They cover the mono develop with and without the
  bad-pixel fix, no warp and four warps, both framings, orientations 1 to 8 applied or not, three `warp_alpha` values, 1, 2, 3, 5, 8 and 13 threads, the
  allocating and scratch entries and scratch lengths; the developed mix with and without the per-plane step; the colour develop; and `apply_warp_into`
  on 4,000 random planes, huge and non-finite coefficients included.
- **Held frames:** four (two Q2 Monochrom, two colour through the developed mix), both framings, `warp_alpha` 0.5 and 1, at 1, 3 and 8 threads: 48 digests, all equal.

#### 2. The sampler against an independent oracle

The oracle is in Python, written from `DEC-106` item 3 (its floats are IEEE doubles with no fused multiply-add). The library's private sampler was exposed only in the
scratch copy.

| Input | Samples | Mismatches |
|---|---|---|
| Sampler at chosen positions, planes 1x1 to 11x11, stride up to 7 wider with a 0 or 65535 border | 260,000 | **0** |
| `apply_warp_with_into`, 1,461 random warps up to 17x17, coefficients up to 1.7e308 | 118,965 | **0** |

- The positions include whole pixels (6,148, each equal to the source sample), the last interior and first clamped columns and rows, one step of `f64` either side of a whole
  pixel, positions outside the plane, infinities and 12,788 NaN positions. 21,493 took the interior path; 9,254 sums fell below 0 and 9,558 above 65535.
- `DEC-106` does not define a NaN position, which finite but huge coefficients can produce. The sampler returns 0 and does not panic.
- All 39 warps with a non-finite coefficient were refused with `dst` untouched.
- Against exact rational arithmetic, 30 of the 238,839 finite positions differ, each by 1 and with the exact sum within 1e-11 of a half. That is expected: the contract is the `f64` form.
- Read against the code, the weights, column-first order, sum order, clamp and rounding are `DEC-106` item 3 as written, with no `mul_add`.

#### 3. Mutants, in the library, on scratch copies

The unmutated control passed. Each mutant ran `--lib` and `warp_kernel` with `--no-fail-fast`.

| Mutant | Tests that failed |
|---|---|
| M1 bilinear returned | 8, pins and reference among them |
| M2 a = -0.75 | 7 |
| M3 outer weights swapped | 5 |
| M4 bilinear down | 6 |
| M5 truncated | 5 |
| M6 outside tap reads 0 | 4 |
| M7 outside tap mirrored | 3 |
| M8 taps clamped past the `ActiveArea` | 1, `mono_develop_honours_the_kernel` |
| M9 wrapped | 4 |
| M10 negative weights dropped | 7 |
| M11 ignored in the developed mix | 2 |
| Ignored with the bad-pixel fix (mine) | 2 |
| Interior path one column too wide / one row too tall (mine) | 4 / 1 |
| Rows before columns; fused multiply-add | **0, 0**, as the spec says; see FU-3 |

The stub commit `d357ccd` was also run: 8 of the 11 integration tests and the weights unit test fail there, as the builder reported.

#### 4. The builder's deviations

- **The allocation test: acceptable for what it asserts, but it does miss a real regression (FU-1).** Its counter is per thread, so it sees only the calling thread. With threads it
  also ignores anything smaller than the scratch. I added two regressions to the Catmull-Rom path, for thread counts above 1 only: a row-sized buffer per row, and a whole scratch-sized buffer per row on
  the spawned threads. **Both passed** `warp_kernel`, `develop_threaded_alloc`, `develop_scratch_alloc` and `develop_threaded`. The code as merged allocates nothing there, by reading and by the check below.
- **`tests/readme_examples.rs`: acceptable.** It is the compiled copy of the README, and changed by the same two lines. No assertion moved.
- **The provenance row without Keys 1981: acceptable.** The spec says to confirm the citation or leave it out. The derivation is textbook mathematics, and class 1 is honest.

#### 5. AC9

One held Q2 Monochrom frame, Apple M4 Pro, release, 5 alternated rounds against a `v0.3.2` build, median of the children's bests. Load average 4.8 before and 4.4 between the runs, and
17.1 after the second: other work on the machine started during its last round. The benchmark flagged and replaced those slow children, and they are not in the medians.

| Threads | Default | `CatmullRom` | Ratio (limit 2.0) | Default against `v0.3.2` (limit 1.05) |
|---|---|---|---|---|
| 1, plain entry | 319.1 ms | 577.6 ms | **1.81** | 0.997 |
| 1, threaded entry | 318.6 ms | 578.1 ms | **1.81** | 0.996 |
| 8, threaded entry | 55.0 ms | 88.2 ms | **1.60** | 1.023 |

Peak memory is about 372 MB for both kernels. At each thread count the threaded digest equals the plain one.

#### Findings

- **FU-1 (test gap).** No committed test sees an allocation made on a worker thread by the Catmull-Rom path; section 4 has the reproduction. `tests/develop_threaded_alloc.rs` already counts every
  thread but runs only the default kernel. Repeating its `calls()` with `CatmullRom` closes the gap: in scratch, the merged code passes that version, and both of its tests fail on both regressions.
- **FU-2 (doc).** The rustdoc of `WarpKernel::CatmullRom` gives the overshoot as up to about 7.4% at a straight edge and 15.4% at a corner. Both are right (I measured 7.41% and 15.37%), but they are not the worst case: a
  two-pixel line overshoots by 12.5% and a two-by-two dot by 26.6%, which matters for wires and stars. `DEC-106`'s Consequences has the same two figures.
- **FU-3 (test gap, small).** The order of the sums is part of the contract, and nothing pins it. The spec found no difference on F1 or F2, but differences exist: 3 of my 238,839 finite positions give another sample with rows first, for example
  position (7.999999999999999, 2.5) in a 10x8 plane. A pin at such a position would catch a reordering in a later speed change.

### Cost self-report

- **Tokens (total):** 5,407,359 (a floor)
- **Estimated USD:** 3.80
- **Duration (minutes):** about 29
- **Source of the number:** this session's transcript, one count per message id at its largest output, taken before the handback commit.
  25 messages, no subagents: input 52, cache writes 236,893 (236,893 of them 1-hour), cache reads 5,126,479, output 43,935. List rates per million, read from the pricing page: 4 in, 8 for 1-hour and 5 for 5-minute cache writes, 0.20 cache reads, 20 out.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by this verify. The build's three are judged in section 4.
- **Follow-up work identified:** FU-1 to FU-3, for the ship to disposition. FU-1 and FU-3 are one small test change; FU-2 is a doc change.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — AC8 asks for the same allocation count as `Bilinear`'s without saying on which threads. That is how a per-thread counter came to look sufficient.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — `DEC-102` item 5 and `tests/develop_threaded_alloc.rs` should have been named under AC8. The right counter already existed.

3. **If you did this task again, what would you do differently?**
   — Refresh file times after extracting an old commit over a built copy. Cargo reused the newer build, and my first run of the stub looked wrongly green.
