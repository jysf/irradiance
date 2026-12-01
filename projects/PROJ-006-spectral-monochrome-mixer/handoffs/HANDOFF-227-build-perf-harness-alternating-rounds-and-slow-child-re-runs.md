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
  id: HANDOFF-227
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-01
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-113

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

# HANDOFF-227: Perf harness alternating rounds and slow-child re-runs

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-113` to `claude-opus-5` (acting as
implementer) for the **build** cycle. `just perf-bench` gains `--rounds N` and
`--against PATH`: N children per row, alternating with another `perf-bench` binary, a
slow-mode child (best above 1.20x its row's fastest) flagged, excluded from the median and
re-run, and a versus table of median ratios, ranges and disjointness, with a digest gate
across both binaries (the `DEC-091` amendment, items 7 to 9). Tooling only: no `src/`
change, and a default sweep is byte for byte as today.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-113-perf-harness-alternating-rounds-and-slow-child-re-runs.md`
  (the acceptance criteria, the failing tests, the rule-clause map and the mutants are the
  contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The by-hand protocol it replaces** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`):
  `spec-112-verify-rounds.sh.txt`, `spec-112-verify-rounds-output.txt`,
  `spec-110-verify-findings.md` (the slow mode).

### Decisions that apply

- `DEC-091` — the harness: one child per measurement, best of 5, the OS peak, the digest
  gate, time never fails. Its items 7 to 9 (proposed by this design, accepted at ship) are
  what this spec builds.
- `DEC-010`, `DEC-023` — no new dependency (the `toml` dev-dependency is already there).
- `DEC-009` — the panic-free lints apply to `tests/support/` and the example too.

### Constraints that apply

- `oracle-must-be-shown-red` — the rule's mutants red on named fixtures; the digest gate
  across binaries shown red live (AC9).
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]` — none.

### Prior related work

- SPEC-107 (PRs 386 to 389) — the harness and the baseline.
- SPEC-111 and SPEC-112 — the alternating rounds this builds in.

### Facts the design measured (2026-12-01)

- In the 1,064 children of the six rounds outputs in the notes folder (SPEC-111 design,
  build, verify; SPEC-112 design, verify; SPEC-114 design), the ratio of each child's best
  to its (binary, body, entry)'s fastest: above 1.02x 211, above 1.04x 34, above 1.06x 14,
  above 1.08x 8, above 1.10x 5, above 1.15x none (max 1.127x, a threaded row in a round
  that started at load 11.9). SPEC-110's verify saw the slow mode at 1.25x to 1.35x.
  Hence the 1.20x rule.
- `parse_results` (`tests/support/perf_bench.rs:372`) ignores unknown keys and tables, so
  the new fields keep every committed report readable and a new report readable by an old
  reader.
- The child line and `--child` arguments have not changed since SPEC-107, so `main`'s
  binary at any later commit works as `--against`.

### Watch-outs found at design

- **AC1 is byte for byte.** Gate every new key on `rounds > 1 || against.is_some()`. Keep
  the default path's spawn order exactly as today (the load child first per body).
- **The rule is integer** (`u128`), strictly greater, against the fastest child of the same
  binary and row, never the median and never the other binary's children.
- **Replacements run after the last round**, at most two per binary and row; apply the rule
  again over all children.
- **The digest gate spans both binaries and every child,** replacements included.
- **AC9 needs a quiet machine** and `main` built in its own scratch worktree with its own
  `target/`; record the load. Its red proof uses a perturbed copy of the binary in a scratch
  worktree; never commit it.
- The `-PB` bodies have no licence. Commit no report from them in this spec.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `tests/support/perf_bench.rs` and `examples/perf-bench.rs` change implementing the
  `DEC-091` amendment; `USAGE` naming the two flags.
- The failing tests in the spec passing; each pre-registered mutant shown red by a
  temporary patch (the failing test named in the handback).
- AC9's live check: the versus tables, the load, any slow child, and the red proof's
  mismatch line, pasted into the handback as text.
- The STAGE-041 Design Notes line "Measure before and after" naming the mode (one
  sentence).
- `just test` (with the corpus), `just lint-ci`, `just fmt-check`, `just doc-check`,
  `just lint-no-allow`, `just validate`, `just cost-audit` and `just decisions-audit` green;
  `git diff --stat origin/main -- src/` empty. A PR against `main` from
  `feat/spec-113-perf-rounds`, referencing HANDOFF-227, SPEC-113, STAGE-041, PROJ-006 and
  DEC-091.

## Out of Scope

- Any `src/` change, any change to a default sweep's numbers, children or file.
- Detecting slow mode in a single sweep; diagnosing its cause.
- Building the `--against` binary for the caller.
- A CI time gate, statistics beyond median, range and disjointness, a new dependency.
- SPEC-114 (the colour warp's hoist), which is built after this ships and uses its mode.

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
