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
  id: HANDOFF-221
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-30
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-110

project:
  id: PROJ-006
  stage: STAGE-041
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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-221: Speed up the sensor-geometry CA step, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-110` to `claude-opus-5` (acting as
implementer) for the **build** cycle: the sensor-geometry CA step (`DEC-087` items 3 and 4)
computes the same floating-point operations in the same order with less repeated work
(per-row and per-column geometry, one σ for red and blue, an inlined bilinear over ring rows
found without division), every output byte unchanged, measured against the SPEC-107
baseline.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-110-speed-up-the-sensor-geometry-ca-step-output-identical.md`
  ("Which changes keep every byte", "The design", the acceptance criteria, the failing tests
  and the eight mutants are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`):
  `spec-110-design-findings.md`, the prototype as two diffs against `main` `b236929`
  (`spec-110-design-prototype-warp.diff.txt`, `spec-110-design-prototype-color.diff.txt`;
  not lint-clean, with temporary switches and a column table built for every caller, which
  the design does not keep), the corpus sweep binary `spec-110-design-sweep.rs.txt`, the
  threading probe `spec-110-design-threads.rs.txt`, and the standalone loop
  `spec-110-design-micro.rs.txt`.

### Decisions that apply

- `DEC-087` — item 3 is the rule, kept operation for operation; item 4, the delay ring, gets
  an amendment line at ship (the spec's "The design" is its text). No new DEC: the rule, the
  ring's size and every output are unchanged, so this is an implementation note on item 4.
- `DEC-024` — the bilinear kernel; `bilinear_sample_with` stays the one kernel the warp and
  the CA step share, now through two helpers it calls.
- `DEC-088` item 3 — the borrowed ring and the developed mix's allocation-free scratch: the
  developed mix lends no column table and computes the values per pixel.
- `DEC-093` — the warped colour band's `CaDelay`, its allocation guard, and its stable-root
  lesson (fixtures at ill-conditioned coefficients).
- `DEC-091` — the measurement rule; AC6 to AC8 are against named baseline rows.
- `DEC-009` — the panic-free lints: checked or saturating arithmetic, no indexing.

### Constraints that apply

- `no-panics-on-untrusted-input` — the window arithmetic and the cold path must be total for
  any `H` (including a capped `H = ah`) and any row.
- `oracle-must-be-shown-red` — each of the eight mutants red, with the failing test named.
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]` — none.

### Prior related work

- SPEC-099 (PRs 372 to 375) — the CA step, `CaDelay`, the reference
  `tests/support/ca_reference.rs` and the plane pins; its verify (HANDOFF-211) first split the
  time and closed FU-8.
- SPEC-109 (PRs 397 to 400) — the warped colour band that also drives `CaDelay`, and its
  `colour_ring_alloc.rs` guard.
- SPEC-107 — `just perf-bench` and `reports/perf/stage-041-baseline.toml`.

### Facts the design probe measured (2026-11-30, this machine)

Mac16,8, M4 Pro, release, `perf-bench` best of 5 (3 where stated), `main` `b236929`.

- **Split of the Q3 `srgb_plane_u16`** (2,330 ms): 953 ms with no CA step, +151 ms for the
  ring passing rows through, +1,226 ms for the resample.
- **Profile:** `CaDelay::finish` and callees 61 % of the entry; `ChromaticShift::value`, out
  of line and called twice a pixel, 72 % of that. Eight `checked_rem` divisions a pixel in
  the tap reads, one for the triple, three in `push`.
- **Prototype, every digest unchanged** (the three Q3 plane pins after each step):
  Q3 `srgb_plane_u16` 2,330 (main), 2,273 (row hoist, shared σ, windowed ring rows),
  2,101 (bilinear inlined), 2,020 (taps and blend split, cold modulo, planes unrolled), 1,902
  ms (column table). Full `perf-bench` on the last: the nine target rows 0.78× to 0.84× of
  the baseline, peaks 1.00×, every other row 0.93× to 1.04×, exit 0.
- **The sweep:** 16 DNGs × 17 entries and tilings, 272 lines, `main` against the prototype, identical.
- **Threading** (public `_rows_` forms on eight scoped threads, not built): Q3 `srgb_linear_plane_into` 2,396 ms whole against 318 ms in eight strips (0.13×), `mono_mix_plane_into` 2,413 against 340 ms (0.14×); M11 956 against 140 ms (0.15×). Every tiled digest equals the whole plane's.

### Watch-outs found at design

- **Inlining is the win, and it is fragile.** The same arithmetic ran at 2,020 ms as an
  `#[inline(always)]` method and 2,334 ms as a closure the compiler kept out of line. Write
  the per-pixel path as `#[inline(always)]` functions taking plain arguments. Check with
  `objdump -d` that the `CaDelay::finish` instance for `srgb_linear_plane_shifted` with
  `store_u16` has no `bl` and no `udiv` in its per-pixel loop. Report what you found.
- **The compiler made the window test branchless** in the first prototype: it computed
  `r % R` for every tap and selected. The modulo must sit in a `#[cold]` `#[inline(never)]`
  function so the common path has no division.
- **Copy statements, do not rewrite them.** `dx = (fx − cx) / m`, not `fx·(1/m) − …`;
  `σ = dx·dx + dy·dy` with the column term first; `k = t0 + (t1 − t0)·frac`; the blend's
  three lerps as they are. No `mul_add`, no reassociation, no new compiler flag.
- **AC1 is the real guard.** A one-ulp change moves a `u16` code with probability about
  `10^-8` a sample, so no tier-A byte test sees a reordering; the Q3 pins and the sweep do,
  but only locally. AC1 compares the intermediates by `to_bits()` against today's `value`,
  kept verbatim as the reference. Write it first, on `main`'s statements, and watch it fail
  to compile, then pass.
- **Who lends the column table.** Only `srgb_linear_plane_shifted` and
  `srgb_linear_plane_rows_shifted`. The developed mix's strips and the warped colour band
  lend none (their allocation tests and `scratch_len` must not move).
- **Pins first, measure second.** Run the tier-B tests and the main-versus-branch sweep
  before the perf sweep; a faster wrong answer is not a result.
- The full `just perf-bench` sweep takes about 12 minutes and the main-versus-branch sweep
  about 4 minutes a side (240 s on `main`, 212 s on the prototype). Run both in the background on a
  quiet machine and say in the handback what else was running (`mediaanalysisd`,
  `spindump`).
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/warp.rs` and `src/color.rs` change implementing the design, with the doc text the
  spec lists moved.
- The failing tests in the spec passing (AC1's bit comparison, AC2's extreme fixtures, the
  window and kernel-split tests, AC3's new `tests/plane_warp.rs` fixtures), and each of the
  eight pre-registered mutants shown red by a temporary patch, with the failing test named in
  the handback.
- `reports/perf/spec-110.toml`: the full `just perf-bench` sweep at the defaults from a clean
  commit of the build branch, exiting 0 against the committed baseline. The main-versus-branch
  corpus sweep's line count and result.
- In the handback: the nine AC6 rows (time as ms and ratio), AC7's peaks, AC8 rows outside
  their band if any, what `objdump` showed, and the sweep's wall time.
- One `CHANGELOG.md` `[Unreleased]` line.
- `just test` (with the corpus), `just lint-ci`, `just fmt-check`, `just doc-check`,
  `just lint-no-allow`, `just wasm-check`, `just validate` and `just cost-audit` green, and the
  warp fuzz target for at least 10 minutes. A PR against `main` from `feat/spec-110-ca-step`,
  referencing HANDOFF-221, SPEC-110, STAGE-041, PROJ-006 and DEC-087.

## Out of Scope

- A threaded form of the sensor-geometry planes (a STAGE-041 candidate line).
- The green ring for any caller (SPEC-109 FU-1).
- A two-pass or vectorised row; the column table in the developed mix or the colour band.
- Changing the ring's `2H + 2` rows, `H`, `ca_ring_len` or `scratch_len`.
- Any output change, a public API change, a new dependency, `unsafe`, or a CI time gate.
- Replacing `reports/perf/stage-041-baseline.toml`.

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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
