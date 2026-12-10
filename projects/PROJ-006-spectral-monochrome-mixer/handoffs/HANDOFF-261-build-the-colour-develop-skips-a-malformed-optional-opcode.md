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
  id: HANDOFF-261
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-09
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-126

project:
  id: PROJ-006
  stage: STAGE-045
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

# HANDOFF-261: Build SPEC-126, the colour develop skips a malformed optional opcode

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `SPEC-126` to `claude-opus-5` (acting as
`implementer`) for the **build** cycle: make `tests/colour_optional_opcode.rs` pass, in the
shape `DEC-104` fixes, with no change to any output that develops today.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-045-a-malformed-optional-opcode-no-longer-stops-the-colour-devel.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-126-the-colour-develop-skips-a-malformed-optional-opcode.md`
  (the ACs, the failing tests, the rule-clause map, the planned mutants and the moved
  assertions are the contract)
- **Decision:** `./decisions/DEC-104-the-colour-family-skips-an-optional-opcode-whose-parameters-cannot-be-read-and-never-reads-one-it-does-not-apply.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 5's measured
  toolchain table.
- **Notes folder** (outside the repo; the probe that measured the 0.2.7 and 0.3.0 answers):
  `/Users/jyashinsky/Library/Application Support/Claude/side-session-notes/local_3dcd014f-4ca4-4c0e-ad92-ea92b5e4e42b/spec-optional-opcode-design/`
  holds `zz_probe_gen.rs` (builds one DNG per opcode-list case), `zz_probe_run.rs` (runs
  each case through every colour-family entry and the mono develop and prints a hash or the
  error) and the two result tables (`probe-v0.2.7.txt`, `probe-head-0.3.0plus-main-ce79dba.txt`).
  They are prototypes for the test file, not code to commit: copy the case list, not the
  harness.

### Decisions that apply

- `DEC-104` (this repo's `/decisions/`) the rule: skippable means optional, recognised and
  `MalformedOpcodeParams` from the strict parse of the block; position decides which
  instance is the first; an unapplied optional opcode is never read; the mono develop,
  `OpcodeList2` and the public parsers stay strict; the accessor follows the entries; silent;
  `DEVELOP_VERSION` stays `"9"`.
- `DEC-086` item 7 and `DEC-088` item 5, the 0.3.0 refusals this amends; `DEC-087` item 1
  (`sensor_geometry_warp`); `DEC-069` section 3 (`GainMap` refusals, unchanged);
  `DEC-049` (the required-processing check, unchanged); `DEC-060` section 2 (the
  allocation-free walkers).

### Constraints that apply

- `no-panics-on-untrusted-input`: the new lookups read attacker bytes. No indexing, no
  `unwrap`, `checked_*` and `.get()`; the fuzz differential in AC12 is the mechanical proof.
- `oracle-must-be-shown-red`: the test file lands first, red on `main`, with its failure
  output in the handback; the planned mutants M1 to M8 are the verify's.
- `library-not-application`, `provenance-recorded-per-algorithm` (no new algorithm: no row).

### Prior related work

- `SPEC-098`, `SPEC-099`, `SPEC-100` (what made the colour family read these opcodes),
  `SPEC-054` (the required-processing check), `SPEC-065` (the walkers' differential).
- The signal `colour-develop-could-skip-a-malformed-optional-opcode`.

## Expected Deliverables

- The failing tests in `SPEC-126` passing, with the moved assertions edited as listed there
  and no other existing expected value changed (AC11).
- The two crate-private lookups, the five call-site changes, the doc updates, the fuzz hook,
  differential and seeds (AC12), the CHANGELOG entry, and the two amendment notes already in
  `DEC-086` and `DEC-088` left in place.
- A PR against `main` from branch `fix/spec-126-skip-optional-opcode`, whose description lists
  this handoff, the spec, the stage, the project, `DEC-104` and the decisions above, "new DEC:
  none", "provenance: none, no new algorithm", and the oracle layer and red-proof.
- Gates run and named in the handback: `just test` (not `just test --all-features`; the
  corpus set with `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`),
  `just lint`, `just lint-ci`, `just lint-no-allow`, `just doc-check`, `just fuzz-opcode`,
  `just fuzz-warp`, `just fuzz-demosaic` (60 seconds each), `just msrv`,
  `just semver-check-offline 0.3.0 patch` (needs the cached baseline; if it is not cached
  ask first, do not download).

### If `cycle: verify` — the verify contract

(Not this handoff; the verify handoff is written at the build's end.)

## Out of Scope

- The mono develop, `OpcodeList2`, the public parsers, any new public item or `Error` variant.
- A `DEVELOP_VERSION` or `MONO_MIX_VERSION` bump; cutting, tagging or publishing 0.3.1.
- Editing a pinned digest, a preset weight or a corpus fixture.
- Working around a failing existing test other than the listed moves: report it.

## Watch-outs (read before the first edit)

- Start with the test file alone and watch it fail on `main`; commit it first.
- Before the mono literals in `ac9` are pinned, re-derive them on `main`; stop if they differ
  from `SPEC-126`'s.
- `first_warp_planes_skipping` must refuse an unknown or newer mandatory id as
  `first_recognised` does, and walk the whole list for framing; a lookup that stops at the
  first match fails M7.
- Only `MalformedOpcodeParams` is skippable. Confirm by test that every params parse returns
  it (not `Truncated`) for a block that is too short, including a 0-byte block.
- Commit message bodies: plain prose, no code tokens, or the push is rejected. Use
  `/usr/bin/git`, not `rtk git`. Stage explicit paths. If the corpus is absent the tier-B tests
  skip loudly; do not report them green.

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
