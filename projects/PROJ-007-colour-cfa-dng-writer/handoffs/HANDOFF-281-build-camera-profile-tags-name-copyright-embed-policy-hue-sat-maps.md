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
  id: HANDOFF-281
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2027-01-01
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-133

project:
  id: PROJ-007
  stage: STAGE-035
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

# HANDOFF-281: The camera profile as typed options in the DNG writer

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `SPEC-133` to a cold session (acting as
implementer) for the **`build`** cycle. The DNG writer gains the camera profile a source
carries: eight typed options, thirteen tags, two small public types and six error reasons. A
write that gives none of them stays byte-identical to `main`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-007-colour-cfa-dng-writer/brief.md`.
- **Stage:** `./projects/PROJ-007-colour-cfa-dng-writer/stages/STAGE-035-cfa-plane-core.md`.
- **Spec:** `./projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-133-camera-profile-tags-name-copyright-embed-policy-hue-sat-maps.md`.
  Design, Implementation Context, AC1 to AC10, Failing Tests and the rule-clause map are
  the contract.
- **Decision:** `./decisions/DEC-112-the-writer-takes-the-camera-profile-as-typed-tables-and-checks-what-dng-validate-does-not.md` (proposed).
- **The shipped sibling:** SPEC-104 in `specs/done/`, its build handback in HANDOFF-277 and its
  verify in HANDOFF-278. Its tests are the pattern to follow.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` §5 and §6.

### Decisions that apply

- `DEC-112`: the fields, the types, the checks, what is not checked, and what the docs say.
- `DEC-111` items 3 and 4, and `DEC-109` items 2 and 3: step 6b, step 4b, shape only.
- `DEC-110`: how `Sensor` reads `BaselineExposureOffset`.
- `DEC-090` item 6: the dng_validate bar.
- `DEC-081` §2 and §3: empty strings, and `BaselineExposure`'s rule.
- `DEC-073` and `DEC-075` §9: the framing table, and no allocation.

### Constraints that apply

- `no-panics-on-untrusted-input`: checked multiplication of a table's dimensions.
- `oracle-must-be-shown-red`: AC4's and AC7's red-proofs, negative controls first.
- `test-before-implementation`: see each Failing Test fail against `main` first.
- `provenance-recorded-per-algorithm`: one ledger row, class 1.

### Watch-outs found at design

- **dng_validate misses nearly every mistake here**: missing halves of a table, NaN, a curve that
  runs backwards, unknown codes. The types and the tier A refusals carry those.
- **A dimension is hue, saturation, value, but saturation runs fastest** in the data. F1's maps
  are 2, 2, 1 and its look table is 1, 2, 2, so a swap of two dimensions moves a pin.
- **`BaselineExposureOffset` is an SRATIONAL**, whatever the tag's entry in the DNG text says
  (DEC-112 item 5).
- **The two strings are not `is_ascii_field` strings.** They take UTF-8 and control characters,
  and the tag's type depends on the text.
- **`WriteInputError` derives `Eq`.** Do not put an `f32` in a reason.
- **New enum variants go last,** and run `just semver-check-offline 0.3.2 minor` early.
- **If a pin misses,** dump IFD0 entry by entry against DEC-112 item 1's table and report. Never
  edit a pin.
- **`-PB` files:** nothing read or derived from them goes into the repo (PATCH-008), which tags
  they carry included. Reach them through `Manifest::entry`, and run `just pb-guard`.
- **Long runs.** Keep one test per held file, and run independent test targets side by side, no
  more than four at a time.

## Expected Deliverables

- Code, docs and tests meeting SPEC-133's Acceptance Criteria.
- The rule-clause map's mutants, each with the test that turned red.
- AC7 to AC9 run locally with the corpus, dng_validate and exiftool. The handback gives the
  results per file and framing.
- `CHANGELOG.md` and one `docs/provenance-ledger.md` row.
- A PR against `main` from `feat/spec-133-camera-profile-tags`, referencing HANDOFF-281, SPEC-133,
  STAGE-035, PROJ-007, DEC-112, DEC-111, DEC-110, DEC-109, DEC-090, DEC-081, DEC-075 and
  DEC-073.

## Out of Scope

- DEC-112 item 8's tags, and a public builder from a parsed file (SPEC-105).
- Reading any profile tag into `Sensor`, or applying one.
- Any change to the develop or `DEVELOP_VERSION`.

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
