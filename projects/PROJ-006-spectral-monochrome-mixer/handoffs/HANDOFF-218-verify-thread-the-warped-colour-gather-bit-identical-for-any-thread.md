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
  id: HANDOFF-218
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-11-29
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 15181545           # REAL combined count — what cost-audit reads
  estimated_usd: 10.50             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 105
  branch: verify/spec-108-thread-warped-gather
  pr: 392
  completed_at: 2026-11-29         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 78b4cd9b-1385-414c-8e30-f9d831bc4612.jsonl (86 unique message.ids, claude-opus-5-5, no subagents): input 171 + cache-creation 182,055 (all 1-hour) + cache-read 14,950,999 + output 48,320, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The duration includes a machine crash and reboot mid-run. The commit, PR and CI wait come after."
  synced_at: 2026-11-29
---

# HANDOFF-218: Thread the warped colour gather, bit-identical for any thread count

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-108` to a
cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 391 (`feat/spec-108-thread-warped-gather`, HANDOFF-217's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-108-thread-the-warped-colour-gather-bit-identical-for-any-thread.md`, judged as designed (PR 390).
- **Build handback:** `HANDOFF-217` (five mutants, the sweep, four deviations).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-092` (proposed) — the two banded phases this spec implements.
- `DEC-088` item 2 — the warped colour develop the phases thread.
- `DEC-087` item 4 — the CA rows form phase 1 reuses.
- `DEC-044` — the band traversal and `run_row_bands`.
- `DEC-091` — the measurement rule the targets are written against.

### Constraints that apply

- `no-panics-on-untrusted-input` — the band arithmetic is checked or saturating.
- `no-new-top-level-deps-without-decision`, `no-copyleft-dependencies` — none added.
- The `-PB` Q3, M11 and SL3 carry no licence: only digests and timings may be committed.

### Prior related work

- `HANDOFF-217` — the build.
- `PR 391` — https://github.com/jysf/irradiance/pull/391

## Expected Deliverables

### The verify contract

You are **not** the agent that implemented this. Review it cold.

- Every acceptance criterion and DEC-092 item, clause by clause; thread-safety of the
  banding; bit-identity on the corpus at many thread counts; the perf targets; mutants;
  test-oracle gaps; the build's deviations.
- Fix what you find with tests on `verify/spec-108-thread-warped-gather`, and open the
  verify PR against the build branch.
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any optimisation beyond SPEC-108, the ring (SPEC-100 FU-3), a new baseline.
- PROJ-007 and PROJ-008 files.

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

- **Branch / PR:** `verify/spec-108-thread-warped-gather`, PR: https://github.com/jysf/irradiance/pull/392 (against `feat/spec-108-thread-warped-gather`)
- **Completed at:** 2026-11-29
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED, with two test-only gap fixes on this branch. No
  ship-blocker, no follow-up filed.

**Reading the code (DEC-092, clause by clause).**

- Phase 1: `run_row_bands` over `ActiveArea` rows of the `3·A` buffer; band `a0..a1` is
  sensor rows `top + a0..top + a1`; each pixel lands at its `ActiveWindow` slot less
  `a0·aw`, in the band's own slice (`split_at_mut_checked`, so disjoint by
  construction). With the CA step the band develops `H` rows each side, clamped to
  `0..height`, through its own ring and `CaDelay` keeping `s0..s1`, exactly the rows
  form. `ActiveWindow` is per band, and its row cache starts empty, so a band starting
  mid-plane is fine.
- Phase 2: after the join the buffer is a shared `&[u16]`; output bands are disjoint
  `&mut` slices of `dst`'s triples; each pixel goes through the single-thread map
  (`for_each_cropped_active_pixel_in_rows`, which the whole-range walk now also calls),
  the identity copy or `warp_sample3`, and the entry's `store`, at `out − oy0·ow`.
  Every orientation is the shared map.
- No `unsafe`, no interior mutability (`store` and the normalizer are `Fn + Sync`), no
  cross-thread reduction. Errors: every check runs on the calling thread first; the only
  in-body error (`warp_sample3`'s tangential refusal) is pixel-independent and already
  refused by `resolve_colour_warp`.
- `threads <= 1` is a straight call to the single-thread entry; the unwarped path and
  its 5 to 8 fallback are untouched apart from `.map(|()| None)`. `DEVELOP_VERSION` is
  `"8"`, `MONO_MIX_VERSION` `"1"`; no `pub` item added or changed.
- Band edges: `band_count = max(min(T, rows), 1)`, edges `⌊rows·i/bands⌋` in `u128`, so
  T above the rows gives one-row bands and `usize::MAX` is safe (now tested).

**Bit-identity, my own runs.**

- Corpus sweep, `origin/main` (`02389ea`) against the build (`0b8b96c`), a throwaway
  example (not committed): all 16 DNGs, `colour_u16`, `colour_f32` and both threaded
  forms at T = 1, 2, 3, 4, 5, 7, 8, 13, 16, 20 (above the 14 cores) and 64. 400 lines
  each, identical; on the branch all 352 threaded lines equal their single-thread form;
  the Q2, Q3 and SL3 single-thread digests are the `DEVELOPED_PINS`. The monochrome
  bodies refuse identically (`NotAColorFilterArray`).
- `just test` with the corpus: 1,078 passed, 0 failed, 1 ignored, including
  `leica_colour::ac7_the_opcode_files_develop` (AC3, T = 2 to 16).
- `just perf-bench` (below): exit 0 against the committed baseline.

**Performance** (`just perf-bench` at the defaults on `58d711f`, M4 Pro, best of 5,
T = 8; 9 min 49 s; fresh after a reboot, nothing else of mine running; Safari and the
desktop app open; `mediaanalysisd` held about one core; load average 2.3 to 6.1 over
the run):

- Q2 `colour_u16_threaded` 478.0 ms (0.14x, bound 0.20x), peak 852.9 MB (1.01x, bound
  1.02x); `colour_f32_threaded` 482.6 ms (0.15x), 1,133.3 MB (1.01x).
- Q3 `colour_u16_threaded` 608.1 ms (0.14x), 1,070.5 MB (1.01x); `colour_f32_threaded`
  602.1 ms (0.14x), 1,432.5 MB (1.01x).
- SL3 `colour_u16_threaded` 629.3 ms (0.15x), 1,058.2 MB (1.01x); `colour_f32_threaded`
  620.1 ms (0.14x), 1,420.6 MB (1.01x).
- AC7: every other measured row is within 1.05x time and 1.01x peak. The Pixel 7 Pro
  `colour_f32_threaded` the build saw at 1.07x to 1.11x is 55.0 ms, 1.00x time, 1.00x
  peak here: load noise on the build's busier machine (load 5 to 12), as expected for
  a path whose only change is a wrapper returning `None`.

**Mutants** (temporary patches, each reverted; the lib tests, `tests/threaded.rs` and
`tests/colour_warp.rs`):

- The build's five, re-run: fallback kept, no halo, no `− a0`, no `− oy0`: all killed
  (the fallback only by the AC1 unit test, as designed). Mutant 4 is covered by the
  orientation flips below.
- Mine, killed: halo on one side only (top, bottom), phase 1 without `top`, the no-CA
  branch skipped, the no-CA band's last row dropped, the CA clamp at `height − 1`, the
  gather band one row short, the gather with orientation 1's dimensions, a horizontal
  flip injected into phase 2 for each orientation 1 to 8 separately (eight mutants),
  tiles starting at row 0, and the walk one row past the band.
- Two survived the build's tests and are now killed (gaps below): the tiles from row 0
  and one row past the end (output-invisible, since out-of-band stores are dropped), and
  the halo `H − 2`.
- One stays alive, equivalent by construction: the halo `H − 1`. `H = ⌈B⌉ + 1` and a
  bilinear read lies at most `⌊B⌋ + 1` rows away, so `H − 1` suffices unless `B` is an
  exact integer, where the extra row is read with weight 0.

**Test-oracle gaps found and fixed (commits `a36fc54`, `58d711f`).**

1. AC1's unit test saw the banded path for orientations 1 and 8 with the CA step only.
   A fallback kept for any other orientation, or for a warp without a CA step (the
   no-CA phase-1 branch), passed every test, since the outputs are equal either way. It
   now runs all eight orientations, with `N = 3` differing sets and with `N = 1`, at
   T = 2, 4, 7, 22 and `usize::MAX`.
2. No test checked that a band of the gather walks only its own rows. A band walking
   rows outside its range is invisible in the output (its stores are dropped) and only
   costs time. `develop::tests::a_row_range_walk_visits_exactly_its_rows_with_the_whole_walks_map`
   checks, for every orientation, frames below and above `ORIENT_TILE` and splits that
   do and do not divide the height (T = 1, 2, 3, 7, 13, the height, more), that each
   band visits each pixel of its rows once, nothing else, with the whole walk's map.
3. The fixtures' real CA reach sat two or more rows under `H`, because `B` uses the
   half-diagonal while the vertical reach uses the half-height, so a band developing
   `H − 2` rows each side still gave the same bytes. The AC1 test adds a red set pulling
   red up to 40 % toward the centre on a two-column `ActiveArea`, where `B` is close to
   the real reach; `H − 2` now fails it.

None of these is a defect in the build's code; each is a fault the build's tests could
not see. All new tests are tier A and platform-independent (no timing, no thread
scheduling enters them), so they run on CI's Linux leg as here.

**Gates on this branch** (macOS): `just test` (corpus set), `just lint-ci`,
`just fmt-check`, `just doc-check`, `just lint-no-allow`, `just wasm-check`,
`just validate` exit 0. CI is the Linux leg.

### Cost self-report

- **Tokens (total):** 15,181,545 (floor)
- **Estimated USD:** 10.50
- **Duration (minutes):** 105, including a machine crash and reboot mid-run
- **Source of the number:** the session transcript, deduplicated by `message.id`
  (docs/cost-tracking.md "Measuring a cycle"); a floor taken before the handback commit,
  the PR and the CI wait.

### Drift and new artifacts

- **New decisions emitted:**
  - none (`DEC-092` stays proposed until ship)
- **Deviations from spec:**
  - The build's four, judged acceptable: AC1's observation point is one of the options
    the spec offered; the row-range walk reuses `ORIENT_TILE` and keeps 1 to 4
    row-major, as the spec asked; `allow(clippy::too_many_arguments)` matches the
    neighbours; mutant 4's patch is the same class (and is now covered for all eight
    orientations).
  - Unlisted in the spec's Outputs but reported in the handback: `src/demosaic.rs`
    gains `band_count`, which `run_row_bands` now calls (same expression, no change in
    behaviour). No other unlisted file.
  - Verify-side: the two test commits above, and the branch is named
    `verify/spec-108-thread-warped-gather` per the SPEC-107 verify's convention.
- **Follow-up work identified:**
  - none. The ring (SPEC-100 FU-3) stays next on the stage backlog; its spec should
    carry the narrow strong-CA case, since its bands will need the same halo.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the spec. The halo mutants took three fixture attempts: the halo bound
   is loose by the ratio of the half-diagonal to the half-height, and a red set that
   pushes outward has its edge reads clamped, so neither shows a short halo.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Keep the mutant script outside the scratchpad: the reboot wiped it with one
   mutant applied in the tree.
