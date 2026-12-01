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
  id: HANDOFF-225
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-30
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-112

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

# HANDOFF-225: Cut the developed mix's cost, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-112` to `claude-opus-5` (acting as
implementer) for the **build** cycle. The developed mix with a warp evaluates its warp
through hoisted geometry straight into `dst` (no `A2`, no gather), mixes its rows in one
band, and reads the CA step's column geometry from its scratch (`DEC-095`); the mono
develop's `apply_warp_into` gets the same hoisting. Every output byte unchanged;
`scratch_len` with the mix becomes `A + T + R + C` with a warp and `T + R + C` without.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-112-cut-the-developed-mix-s-cost-output-identical.md`
  ("Where the time goes", "The candidates, measured", the acceptance criteria, the failing
  tests, the rule-clause map, the mutants and the moved assertions are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`):
  `spec-112-design-findings.md`; `spec-112-design-prototype.diff.txt` (against `main`
  `7ef6385`, switched by `IRR_FUSED`, `IRR_STRIP`, `IRR_ENC`, `IRR_WTAB`, `IRR_COLTAB`,
  `IRR_OLDWARP`, with `IRR_PROF` timers; not lint-clean, the column table a `Vec` standing
  in for the scratch); `spec-112-design-sweep.rs.txt` (the corpus sweep, an example file);
  `spec-112-design-rounds.sh.txt` and `spec-112-design-rounds-output.txt`.

### Decisions that apply

- `DEC-095` (proposed by this design) — the four changes and the new scratch. Accepted at
  ship, with amendment lines in `DEC-084` items 5 and 6, `DEC-088` item 4 and `DEC-094`
  item 4.
- `DEC-084` — the developed mix: the strips (item 5) and the scratch (item 6) this amends;
  the refusal order (item 7) it keeps.
- `DEC-088` — the CA step inside the mix (item 3) and its scratch (item 4).
- `DEC-094` — `T = w·(min(h, 4) + 8)`, independent of the strip height.
- `DEC-087` item 4 — the CA delay ring; `SPEC-110`'s column and row geometry.
- `DEC-060` §2 — `scratch_len` is exact; the scratch form allocates nothing.
- `DEC-043` — the crop scatter's affine map; `DEC-044` — bands tile.
- `DEC-091` — the measurement; AC10 is against named rows.
- `DEC-009` — the panic-free lints.

### Constraints that apply

- `no-panics-on-untrusted-input` — the hoisted warp, the framed write and the column table
  stay total for any geometry (zero rows or columns, a 1 × 1 plane, `m = 0`, a hostile
  halo).
- `oracle-must-be-shown-red` — each pre-registered mutant red, with the failing test named.
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]` — none. The column
  table is encoded with `to_bits` and `from_bits`, not a cast.

### Prior related work

- SPEC-093 (the developed mix, its strips and scratch) and SPEC-100 (the CA step in it).
- SPEC-110 (PRs 401 to 405) — `ChromaticShift::row` / `column`, the column table the
  sensor-geometry entries lend; the bilinear split.
- SPEC-111 (PRs 406 to 410) — `T` no longer depends on the strip height; its design's
  option D (drop the strips) is this spec's item 3.
- SPEC-107 — `just perf-bench` and the baseline.

### Facts the design probe measured (2026-11-30, this machine)

Mac16,8, M4 Pro, release, scratch worktrees of `main` `7ef6385`.

- **Profile on `main`:** Q3 `developed_mix` = strips 1,975 to 2,005 ms + warp 625 to 652 +
  gather 185 to 212; `mix_plane` 1,831 to 1,845. Q2, SL3, Pixel and M11 in the spec.
- **Each cut on the Q3:** hoisted warp 2,770 to 2,503 ms; then the framed write 2,344; one
  strip 2,332 (the Pixel 474 to 455); the column table in scratch 2,300 to 2,192; a warp
  column table 2,201 to 2,179 (not chosen). The mono `develop` 911 to 594 ms.
- **Full `perf-bench` of (a) to (d):** exit 0 against the baseline, every digest equal.
  `developed_mix` Q2 / Q3 / SL3 / Pixel at 0.64x / 0.64x / 0.64x / 0.81x of the baseline's
  time and 0.80x / 0.79x / 0.79x / 0.79x of its peak; M11 0.99x and 0.97x. The mono
  `develop` 0.64x to 0.71x on the warped bodies.
- **Corpus sweep, main against (a) to (d):** 16 DNGs, 1,984 lines a side, all identical
  (1,004 digests, 324 refusals, 656 `SCRATCHLEN` lines, which used `main`'s formula).
- **Five alternating rounds, prototype over `main`** (median of the per-child best of 5):
  `developed_mix` Q3 0.768, Q2 0.775, SL3 0.774, Pixel 0.811, M11 0.983 (scratch forms the
  same to 0.004); mono `develop` Q3 0.665, Q2 0.664, Q2 Monochrom 0.657, Pixel 0.842;
  untouched `mix_plane` Q3 1.005, M11 1.002. Load 3.0 to 6.1.

### Watch-outs found at design

- **The empty plane and `kt`.** Today `apply_warp_into` checks `kt` inside the pixel loop,
  so a 0-row or 0-column plane returns `Ok` whatever `kt` is. Hoisting the check must keep
  that (AC2).
- **`fx − cx` is computed twice in `source_coord`** (once into `dx`, once into `x'`); both
  give the same bits, so computing it once is the same value. Do not hoist a reciprocal of
  `m`, use FMA, or reorder `f` (mutants 2 and 3).
- **The framed write evaluates the warp over the whole `ActiveArea`'s geometry** (`width`,
  `height` and the optical centre of the `ActiveArea`, as today), only at the crop's
  pixels. Do not rebuild the map over the crop.
- **The column table is per `ActiveArea` column** (`ChromaticShift`'s width), not per plane
  column; `C = 4·aw`. The masked border passes through unresampled, as today.
- **One band with the CA step** develops `start − H .. end + H` clamped; the `CaDelay`
  keeps `start..end`. With `H` at the `ActiveArea` height that is the plane once.
- **`scratch_len` changes.** Move exactly the assertions the spec lists. If another numeric
  pin of the mix's scratch turns up, it is a missed move: list it in the handback.
- **AC11 is judged on alternating rounds, not one sweep.** At least five rounds, median of
  the per-child best. Use two scratch worktrees (`main` at the merge base, the build head),
  each with its own `target/`. Time only with none of your own jobs running, and record the
  load. One full `just perf-bench` sweep still runs for AC8 and AC10 and is committed as
  `reports/perf/spec-112.toml`.
- **Pins first, measure second.** Run the tier-B tests and the corpus sweep before the
  rounds.
- The full sweep takes about 9 minutes; the design's rounds (12 rows, five rounds, both
  binaries) about 25 minutes; the corpus sweep about 6 minutes a side.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/warp.rs`, `src/develop.rs`, `src/color.rs` and `src/demosaic.rs` change
  implementing `DEC-095`, with the doc text the spec lists moved.
- The failing tests in the spec passing, the moved assertions moved, and each
  pre-registered mutant shown red by a temporary patch (or shown equivalent, with why), the
  failing test named in the handback.
- `reports/perf/spec-112.toml`: the full `just perf-bench` sweep at the defaults from a clean
  commit of the build branch, exiting 0 against the committed baseline. AC10's peaks from it.
- AC11's rounds: every row's median ratio and range, the round count, the load.
- The corpus sweep's line count and result, and the `SCRATCHLEN` lines that changed.
- One `CHANGELOG.md` `[Unreleased]` "Changed" entry (the spec gives its content).
- `just test` (with the corpus), `just lint-ci`, `just fmt-check`, `just doc-check`,
  `just lint-no-allow`, `just wasm-check`, `just validate`, `just cost-audit` and
  `just decisions-audit` green; the `develop` and `demosaic` fuzz targets for at least 10
  minutes each. A PR against `main` from `feat/spec-112-developed-mix-cost`, referencing
  HANDOFF-225, SPEC-112, STAGE-041, PROJ-006 and DEC-095.

## Out of Scope

- A threaded developed mix (new public API; a candidate line only if onyx asks).
- Fusing the mono develop's warp and gather (its released `scratch_len`).
- Hoisting the colour warp (`warp_sample3`); the warp's own column table unless within AC11.
- The CA arithmetic, `H`, `ca_ring_len`, the mix kernel, the band traversal.
- Any output change, a public API change, a new dependency, `unsafe`, a CI time gate.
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
