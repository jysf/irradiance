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
  id: HANDOFF-231
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-02
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-115

project:
  id: PROJ-006
  stage: STAGE-042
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

# HANDOFF-231: lossless-JPEG restart intervals predict from the interval's first row

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-115` to `claude-opus-5` (acting as
implementer) for the **build** cycle. The SOF-3 reconstruction predicts the first row of
each restart interval from the left, as T.81 H.1.2.1 says. `parse_headers` refuses an
interval that is not whole MCU-rows with a new typed error (`DEC-096`). The test
encoders, the test-local reference decoders and the fuzz-seed encoder get the same rule.
`DEVELOP_VERSION` goes to `"9"`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`.
  Read finding 1 and the Design Notes.
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-115-lossless-jpeg-restart-intervals-predict-from-the-interval-s.md`. Its Context has the fixtures' bytes and the evidence. The ACs,
  Failing Tests, rule-clause map, mutants and moved assertions are the contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-096`: whole-row intervals only, refused otherwise; the first row of an interval
  uses `Ra`; `DEVELOP_VERSION` `"9"`. Its status is proposed and is accepted at ship.
- `DEC-037`: the two-component column interleave. The restart is counted in MCUs.
- `DEC-056`: the clipped, strided window. Discarded samples count toward the interval.
- `DEC-047`: the frame shape binding at parse. The refusal follows its pattern: refuse
  at parse, before any write.
- `DEC-065`: the buffered scan reader. Not changed.
- `DEC-028`: `DEVELOP_VERSION` is a downstream cache key.

### Constraints that apply

- `no-panics-on-untrusted-input`: the new check uses `checked_rem` or an equivalent,
  never `%` on an unchecked zero.
- `oracle-must-be-shown-red`: the hand fixtures are red on `main`, and each mutant is
  shown red.
- `test-before-implementation`: the failing tests and the difference helpers come first.
- `one-spec-per-pr`.

### Prior related work

- SPEC-037 (PR 102): reconstruction and restarts. SPEC-046: two components. SPEC-058:
  windows. SPEC-070: the buffered reader and its reference.
- PR 422: STAGE-042's framing.

### Facts the design probe measured (2026-12-02, `main` 319051b)

- Fixture S on `main` gives `[100,110,120, 90,95,130, 50,105,140, 40,90,270]`; T gives
  `[…, 60,220,105,185, 64,216,97,187]`. Both match the absolute-row rule worked by hand.
- Adobe `dng_validate` 1.7.1 stage 1 gives the expected values for both. The SDK is
  local only.
- A 3 × 2 predictor-2 stream with `Ri = 2` (mid-row): `main` gives
  `Ok([138,139,130,141,132,135])`; the SDK gives `[138,139,139,137,138,138]` with no
  warning.
- Corpus: 9 of 17 files carry SOF-3, all predictor 1, all `Ri = 0`. No held output
  changes.
- Notes folder (outside the repo):
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`
  - `spec-115-design-handfix.py.txt`: the fixtures' bit strings.
  - `spec-115-design-wrapdng.py.txt` and `spec-115-design-readtif.py.txt`: the SDK
    wrapper and reader.
  - `spec-115-design-dri-scan.py.txt`: the corpus scan.
  - `spec-115-design-nonrow.py.txt` and `spec-115-design-nonrow2.py.txt`: the mid-row probes.
  - `spec-115-design-probe-output.txt`: every output above.

### Watch-outs found at design

- **Predictor 1 is blind.** Any new assertion on predictor 1 proves nothing. The fixtures
  use 2 and 7.
- **There are seven copies of the rule.** Two are production: `src/ljpeg.rs:1549` and
  `:1619`. Five are test-local: `:2441`, `:2568`, `:2659`, `:3211` and `:4667`. One is in
  `examples/fuzz-seeds.rs:1302`. Miss a test copy and a round trip or the SPEC-070
  equivalence test goes red. That is the M9 and M10 mutants' point.
- **Five existing tests use intervals that are not whole rows**, listed in the spec's
  "Moved assertions". They become refusals unless moved.
- **`predict_component`'s `row` parameter becomes `first_line: bool`.** The two call
  sites are at 1757 and 1767.
- **`Error` has no `PartialEq`.** Use `matches!`.
- **Regenerating the seeds** (`cargo run --example fuzz-seeds`) must add exactly two
  files. If any existing seed changes, stop and report it.
- **The fuzz targets:** `PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz
  run ljpeg …` (`guidance/toolchain-brief.md:64`). Run them in the background.

## Expected Deliverables

- Code changes implementing SPEC-115's ACs, with every failing test passing.
- The moved assertions, the two new seeds and the CHANGELOG entry.
- `DEC-096` left as `proposed` (ship accepts it). Add a build note to it only if the build
  departs from it.
- A PR against `main` from `fix/spec-115-restart-first-row`, referencing HANDOFF-231,
  SPEC-115, STAGE-042, PROJ-006 and DEC-096. The PR's Oracle line names the hand
  fixtures and the mutants. Its Provenance line reads: "none, no new algorithm; the ljpeg
  row's source, T.81, is unchanged".

## Out of Scope

- STAGE-042's other findings. Mid-row interval support. Any change to `ScanReader`.
  Performance work. PROJ-007 and PROJ-008 files.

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
