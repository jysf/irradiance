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
  id: HANDOFF-237
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-118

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

# HANDOFF-237: the writer's versions cover every mandatory opcode

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-118` to `claude-opus-5` (acting as
implementer) for the **build** cycle. The public writer walks the opcode headers of
all three lists at every framing. It raises `DNGBackwardVersion` to the highest
mandatory opcode version, above `DEC-075`'s floors, and `DNGVersion` to at least that.
It refuses a mandatory opcode newer than 1.7.1.0 with the existing
`Error::UnsupportedOpcodeVersion` (`DEC-099`). No sample changes, no public item is
added, and `DEVELOP_VERSION` stays `"9"`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`.
  Read finding 4 and the Design Notes.
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-118-the-writer-s-versions-cover-every-mandatory-opcode.md`.
  Its Context has the reproduction, the SDK evidence, the corpus result and the PROJ-007
  coordination. The open questions, ACs, Failing Tests, site map, rule-clause map,
  mutants and moved assertions are the contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-099`: the rule, the 1.7.1.0 ceiling, the check order and the reused error. Its
  status is proposed, and it is accepted at build on the maintainer's answers.
- `DEC-075`: item 3 is amended (add an amended-by-`DEC-099` line under it). Items 5
  (the list-1 walk and its allow-list), 9 (no allocation) and the onyx agreement (the
  size query runs every check `write_into` runs, in the same order) still bind.
- `DEC-073`: opcode lists are copied verbatim, never edited.
- `DEC-051`: the `ErrorKind` table. No new variant, so it does not change, unless Q3 is
  answered "new variant".
- `DEC-090` item 4 (PROJ-007's, read only): it empties list 1's allow-list on an
  odd-origin CFA write. Keep the allow-list an argument of the walk so that item is one
  argument at one call site later.

### Constraints that apply

- `no-panics-on-untrusted-input`: the walk reads caller bytes; use checked arithmetic
  and `get` throughout, as `walk_list_1` does.
- `oracle-must-be-shown-red`: the new tests are red on `main` where the spec says, and
  each mutant is shown red.
- `test-before-implementation`.
- `one-spec-per-pr`.

### Prior related work

- SPEC-061 (the writer, `DEC-075`), SPEC-081 (metadata and the oracle-2 pins), SPEC-094
  (the empty-list refusal), HANDOFF-196 (the short-list mutant M6, whose assertion
  moves).
- SPEC-115 to SPEC-117 (PRs 427 to 441): this stage's earlier specs.

### Facts the design probe measured (2026-12-03, `main` 20c99f5)

- **Today's tags.** Every opcode-list case is written as `DNGVersion` 1.4.0.0 and
  backward 1.3.0.0. That includes a mandatory `WarpRectilinear2` (1.6.0.0) and a
  mandatory opcode declaring 1.8.0.0. The table is in the spec, R1 to R10.
- **Adobe `dng_validate` 1.7.1**, local only:
  - it rejects the 1.8 case at apply time ("File format is invalid");
  - it accepts the hand-patched versions with no warning, and their stage-3 renders are
    byte-identical to the unpatched renders;
  - it warns "DNGBackwardVersion > DNGVersion" when only the backward version is raised.
- **The prototype** (`spec-118-design-prototype.diff.txt`) gives the spec's expected
  values on R1 to R10. Its full suite with the corpus and `dng_validate` set has
  exactly the six pre-approved moves and nothing else
  (`spec-118-design-prototype-suite.txt`).
- **The oracle-2 "three lists" output on the prototype** hashes to `c8346b20…`. With
  the 50707 value byte at offset 175 set back to 3, it hashes to SPEC-081's
  `e5081b7d…`.
- **Corpus:**
  - only the three Q2 Monochrom re-writes change, at every framing, in exactly one byte
    (offset 176, 3 → 4);
  - the M Monochrom, Typ 246 and K-3 III re-writes are byte-identical;
  - no held colour file has a mandatory opcode above 1.3.0.0.
- **Notes folder** (outside the repo):
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`
  - `spec-118-design-repro.rs.txt`, `-corpus.rs.txt`, `-rewrite.rs.txt`: the probes;
  - `spec-118-design-repro-output.txt`, `-corpus.txt`, `-rewrite-compare.txt`,
    `-sdk.txt`: their outputs;
  - `spec-118-design-prototype.diff.txt`: the prototype. It is a guide, not the answer:
    its docs are not done, and its walk ignores the allow-list argument the site map
    asks for;
  - `spec-118-design-prototype-suite.txt`: the suite run;
  - `spec-118-design-findings.md`: the summary.

### Watch-outs found at design

- **The 4 GiB `OutputTooLarge` fixture** (moved assertion 4) must stay lazy. Build
  `vec![0u8; u32::MAX as usize]` and write only its first 20 bytes:
  - the count, 1;
  - ID 99, version `0x0103_0000`, flags 1;
  - size `u32::MAX − 20`.

  The walk then reads 20 bytes and checks `pos == len`.
- **Order inside step 7.** Walk all three lists to completion first, then check the
  ceiling, then the allow-list. A ceiling check inside the walk, before a later
  opcode's bounds are checked, reports the wrong error for O1 (mutant M11).
- **"Optional" is flags bit 0 only.** Use the meaning of `FLAG_OPTIONAL`; bit 1
  (skip-if-preview) does not make an opcode optional (V5, M2).
- **Compare versions as big-endian `u32`s**, all four bytes. `0x0104_0001` is above
  `0x0104_0000` (V4, M14).
- **Expected values are literals.** Write each expected tag as `[1, 6, 0, 0]` with a
  comment citing Appendix A. Do not compute them with a helper that mirrors the rule:
  that would test the rule against itself. Fuzz property 5 is the one place where an
  independent walk is right, because it checks the writer against the DEC on random
  input.
- **The fuzz target:** `PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz
  run dng_write …` (`just fuzz-dng-write`). Run it in the background, at least 10
  minutes.
- **`just test` logs:** redirect into `target/`, not the scratchpad.

## Expected Deliverables

- Code changes implementing SPEC-118's ACs, with every failing test passing and the
  six moved assertions moved exactly as listed.
- The docs D1 to D4, `DEC-075`'s amended-by line, and the CHANGELOG entry.
- `DEC-099` set to `accepted` at build on the answers, or revised and accepted if an
  answer differs.
- A PR against `main` from `fix/spec-118-writer-versions-cover-mandatory-opcodes`,
  referencing HANDOFF-237, SPEC-118, STAGE-042, PROJ-006, DEC-099 and DEC-075.
  - Its subject says that it changes the written `DNGBackwardVersion` and `DNGVersion`,
    not pixels.
  - Its Oracle line names the hand-built lists, the one-byte pin check and the mutants.
  - Its Provenance line reads: "none, no new algorithm; the rule is DNG 1.7.1.0
    Appendix A issues 7 and 16, cross-checked against Adobe's SDK writer locally, not
    copied".

## Out of Scope

- STAGE-042's other findings.
- Any Appendix A feature other than opcodes.
- PROJ-007 and PROJ-008 files. SPEC-102's pins are Q5, the orchestrator's.
- Performance work. The walk is a header scan over at most three short lists.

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
