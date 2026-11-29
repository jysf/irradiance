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
  id: HANDOFF-217
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-29
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-108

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

# HANDOFF-217: Thread the warped colour gather, bit-identical for any thread count

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-108` to `claude-opus-5` (acting as
implementer) for the **build** cycle: the threaded colour forms run the warped colour
develop in two banded phases (`DEC-092`) instead of falling back to one thread, with every
output unchanged, and the T = 8 sweep measured against the SPEC-107 baseline.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-108-thread-the-warped-colour-gather-bit-identical-for-any-thread.md`
  ("The design", the acceptance criteria and the failing tests are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The prototype the design measured:**
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/spec-108-design-prototype.diff.txt`
  (outside the repo; it applies to `df8a99e`; not lint-clean, see the spec's Notes)

### Decisions that apply

- `DEC-092` (new, proposed) — the two phases, why they are bit-identical, every orientation,
  the memory, and what the ring spec after this one must keep. Accepted at ship.
- `DEC-088` item 2 — the warped colour develop this spec threads; its last bullet (the
  fallback) is what changes.
- `DEC-087` item 4 — the CA delay ring and its rows form, which phase 1 copies.
- `DEC-044` — the threaded forms' banding and its transposing fallback, which stays for the
  unwarped body.
- `DEC-091` — the measurement rule; AC5 and AC6 are ratios against named baseline rows.
- `DEC-009` — the panic-free lints: checked or saturating arithmetic, no indexing.

### Constraints that apply

- `no-panics-on-untrusted-input` — no new panicking path; `run_row_bands` already re-raises
  only a kernel panic, and none of the kernels can panic.
- `no-new-top-level-deps-without-decision` and `no-copyleft-dependencies` — no new
  dependency; `std::thread::scope` only.
- `#![forbid(unsafe_code)]` — the disjoint bands come from `split_at_mut_checked`.

### Prior related work

- SPEC-051 (`develop_color_bands_with`, `run_row_bands`) — the threaded shape to follow.
- SPEC-099 (`srgb_linear_plane_rows_shifted`) — the CA rows form.
- SPEC-100 (PR 377) — the warped body and the tests that compare thread counts.
- SPEC-107 (PR 387, 389) — `just perf-bench` and `reports/perf/stage-041-baseline.toml`.

### Facts the design probe measured (2026-11-29, this machine)

Mac16,8, M4 Pro, 14 logical cores, rustc 1.99.1, release, `just perf-bench`, the prototype
on `df8a99e`. Every digest below equals `DEVELOPED_PINS` and its single-thread form, and
every run exited 0 against the committed baseline.

- At T = 8, best of 5: Q3 `colour_u16_threaded` 586 ms (0.14×), 1,070.6 MB;
  `colour_f32_threaded` 587 ms, 1,433.8 MB. SL3 592 / 596 ms, 1,058.2 / 1,419.7 MB.
  Q2 442 / 445 ms, 853.3 / 1,133.8 MB.
- The Q3 at T = 1 to 33 (13 values) gave `3a822d1812f19464` every time. T = 2 took 0.52×,
  T = 4 0.27×, T = 14 0.11×. The peak grows by about 1 MB per band.
- The tier-A tests `tests/threaded.rs` and `tests/colour_warp.rs` passed unchanged on the
  prototype, so they did not catch anything wrong in it; the spec's mutants say what they
  must catch.
- The Q3, SL3 are orientation 8 and the Q2 orientation 1; the CA halo is 3 rows on all three.
- Body names for `--body` are manifest paths (for example `LEICA-Q3-PB/leica_q3_01.dng`);
  a short name such as `q2` matches nothing and still exits 0.

### Watch-outs found at design

- Keep the single-thread warped body exactly as it is; `threads <= 1` stays a straight
  call to the single-thread entry.
- Run the checks once, on the calling thread, through the same function the single-thread
  entry uses, so the error order cannot drift.
- Phase 1 under the CA step must develop `H` rows each side of its band and keep only its
  own rows; without the halo the output differs at band edges.
- Phase 2 must visit orientations 5 to 8 in tiles (`ORIENT_TILE`, `src/develop.rs:1177`),
  or the transposed reads thrash the cache.
- The full sweep takes about 12 minutes. Run it in the background from a clean commit, on a
  quiet machine, and say in the handback what else was running.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/color.rs` change (and `src/develop.rs` if needed) implementing `DEC-092`, with
  the doc text the spec lists moved.
- The four failing tests in the spec passing, and each of the five pre-registered mutants
  shown red by a temporary patch, with the failing test named in the handback.
- `reports/perf/spec-108.toml`: the full `just perf-bench` sweep at the defaults from a
  clean commit of the build branch, exiting 0 against the committed baseline.
- In the handback: the AC5 and AC6 rows (time and peak as ratios against the baseline), the
  AC7 rows outside the noise band if any, and the sweep's wall time.
- One `CHANGELOG.md` `[Unreleased]` line.
- `just test`, `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
  `just wasm-check` and `just validate` green. A PR against `main` from
  `feat/spec-108-thread-warped-gather`, referencing HANDOFF-217, SPEC-108, STAGE-041,
  PROJ-006 and DEC-092.

## Out of Scope

- The camera-RGB ring (SPEC-100 FU-3), dropping the green plane, and any memory reduction.
- The unwarped colour develop's orientations 5 to 8, the sensor-geometry planes, the mixer,
  the developed mix and the CA step's own speed (SPEC-099 FU-8).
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
