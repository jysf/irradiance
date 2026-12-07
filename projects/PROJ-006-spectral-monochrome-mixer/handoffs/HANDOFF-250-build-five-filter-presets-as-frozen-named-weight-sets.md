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
  id: HANDOFF-250
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-123

project:
  id: PROJ-006
  stage: STAGE-043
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

# HANDOFF-250: five filter presets as frozen named weight sets

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-123` to `claude-opus-5` (acting as
implementer) for the **build** cycle: STAGE-043's first spec. Publish
`irradiance::color::FilterPreset` (Yellow, Green, Orange, Red, Ortho), five frozen
linear-sRGB weight sets derived by `DEC-103`'s rule from the BT.709 luminance row, with
`weights()`, `name()` and `ALL`; a provenance-ledger row and a CHANGELOG entry that call
them approximations. No mixer change and no output change.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-043-filter-presets-as-named-weight-sets.md`
  (the maintainer's answers to Open Questions 1 to 4, the licence rule, the freeze)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-123-five-filter-presets-as-frozen-named-weight-sets.md`
  (the table, the ACs, the failing tests, the rule-clause map, the drafted ledger row and
  CHANGELOG entry are the contract)
- **Decision:** `./decisions/DEC-103-filter-presets-are-frozen-weight-sets-from-bt709-luminance-times-an-ideal-filter-s-passed-band.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe**, outside the repo, in
  `/Users/jyashinsky/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`:
  - **`spec-123-failing-tests.patch`**: apply it first (`git apply`) on `main` (5550c97
    or later); it adds `tests/filter_presets.rs`, rustfmt- and clippy-clean with the
    prototype.
  - `spec-123-design-prototype.diff.txt`: the enum, its rustdoc and the table in
    `src/color.rs`, lint-clean (`lint-ci`, `fmt --check`, `lint-no-allow`, `doc-check`
    exit 0). It may be applied as it stands; check it against the spec.
  - `spec-123-design-red-on-main.txt`: the red on `main` (`E0432`).
  - `spec-123-design-mutants.txt`: M1 to M6 in a scratch worktree, each red.

### Decisions that apply

- `DEC-103` (proposed by this spec's design): the source, the rule, the table, the freeze,
  the ordering, the API and the licence rule. Accepted at this spec's ship.
- `DEC-083` item 1: the weight check the presets must pass (`mix_weights`,
  `src/color.rs:1163`). Unchanged.
- `DEC-079`: weights live on linear sRGB, one set for every body. `DEC-084`: the developed
  mix takes the same weights. `DEC-018`: full scale.

### Constraints that apply

- `test-before-implementation`: apply the patch, record the red, then build.
- `oracle-must-be-shown-red`: AC7 is in-process; also show M1 to M6 red in a scratch
  worktree (never in this tree's `src/`), naming the failing tests.
- `no-panics-on-untrusted-input`: the new items take no input; nothing to index.
- `no-new-top-level-deps-without-decision`: none needed.

### Prior related work

- SPEC-092 (the mixer, `DEC-083`) and SPEC-093 (the developed mix, `DEC-084`):
  `tests/mono_mix.rs` and `tests/support/developed_mix.rs` are the shapes the new test
  reuses.
- PR 479: STAGE-043's framing, with the source and API options the maintainer chose from.

### The design's probe, in brief

Apple M4 Pro, `main` 5550c97.

- Red on `main`: `tests/filter_presets.rs` does not compile (`E0432`).
- Green on the prototype: 10 passed (8 new, 2 from the support module), the rustdoc
  example passes, and the four lints exit 0.
- The patch fixture's camera matrix is the identity to 1.8e-6, so every preset's patch
  centres sit within one code of the exact rational value on both mixer paths.
- Mutants M1 to M6 each turn four to six tests red.
- Moving the red band's lower edge cannot change the table (no window ends inside it);
  the red-proof perturbs the green band's edge instead.

### Watch-outs

- **The table is the contract.** If a pin or the rule test disagrees, report it; never
  re-pin, never tune. Do not open a Photography Blog (`-PB`) file for this spec.
- **`ALL` is a slice** (`&'static [FilterPreset]`), not an array, so a sixth preset is not
  a type change. Keep `#[non_exhaustive]`.
- **`just semver-check`** (AC8) may fetch the published crate. If it needs a download, ask
  the maintainer before running it and record the answer.
- **Ledger row and CHANGELOG** are drafted in the spec's Outputs without backticks; put
  the code spans back in backticks and keep the word "approximation".
- **Commit-message bodies are plain prose** (no backticks, arrows, flags, attributes); the
  push ruleset rejects code tokens. Reword, do not retry.

## Expected Deliverables

- The failing-tests patch applied and passing unedited; `FilterPreset` in `src/color.rs`
  with the rustdoc the spec's Outputs describe and one sentence in the module doc; the
  ledger row; the CHANGELOG "Added" entry.
- The handback with AC1 to AC9's evidence: the red, the green run, each mutant's failing
  tests, the `just test` summary, the semver-check output (or the maintainer's answer on
  the fetch), the lint results.
- A PR against `main` from `feat/spec-123-filter-presets`, its description per AGENTS.md
  §13: this handoff, SPEC-123, STAGE-043, PROJ-006, `DEC-103`, `DEC-083`, `DEC-079`;
  provenance class 1 (the ledger row); oracle: the rule recomputed and the analytic
  patches, shown red in-process and by M1 to M6.

## Out of Scope

- Any change to the mixer, its check, row or fade, an existing signature, an output bit,
  `MONO_MIX_VERSION` or `DEVELOP_VERSION`.
- Judging on Leica files, any tier-B test, an example program, an `irr` subcommand.
- `FromStr`, serde or `Display` for the presets.
- Any download; the CIE route; manufacturer curves.
- `tests/leica_colour.rs` and its `-PB` digests; PROJ-007 and PROJ-008 files.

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
