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
  id: HANDOFF-238
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 13201180           # REAL combined count — what cost-audit reads
  estimated_usd: 9.47              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 22
  branch: verify/spec-118-writer-versions-cover-mandatory-opcodes
  pr: 444
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 9f136f5c-3e5a-49de-81c2-5e263942bb71.jsonl (72 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 150 + cache-creation 184,260 (all 1-hour) + cache-read 12,970,979 + output 45,791, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI wait come after." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-03
---

# HANDOFF-238: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-118`
to a cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 443 (`fix/spec-118-writer-versions-cover-mandatory-opcodes` at 9dd159f,
HANDOFF-237's handback).

## Context the Receiving Agent Needs

### Primary

- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-118-the-writer-s-versions-cover-every-mandatory-opcode.md`
- **Build handoff:** HANDOFF-237 and its handback.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-099`: `DNGBackwardVersion` covers every mandatory opcode in all three lists, `DNGVersion` is at least that and 1.4.0.0, a mandatory opcode above 1.7.1.0 is refused.
- `DEC-075`: item 3 amended by DEC-099; items 5 and 9 (verbatim lists, the list-1 allow-list, no allocation) still hold.
- `DEC-073` (lists copied verbatim), `DEC-051` (error kinds; no new variant).

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`, `one-spec-per-pr`.

### Prior related work

- PR 442 (design), PR 443 (build), HANDOFF-236 (SPEC-117's verify, the bar).

## Expected Deliverables

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered honestly?
- Decision drift: `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Fixing the build. Any other STAGE-042 finding. Any PROJ-007 or PROJ-008 file (Q5's
  SPEC-102 re-wording is a ship signal).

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

### Execution notes

- **Branch / PR:** `verify/spec-118-writer-versions-cover-mandatory-opcodes` (stacked on `fix/spec-118-writer-versions-cover-mandatory-opcodes`), https://github.com/jysf/irradiance/pull/444
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes, AC1 to AC15, each checked with my own evidence below
  (the lint, fmt, doc, no-allow and wasm gates are taken from the build's handback and CI,
  not re-run locally).
- **For `verify`:** ✅ APPROVED at build head `9dd159f`, with notes N-1 to N-5 (none
  blocking). No `src/` change.

#### 1. The expected values, against the standard

- **My own oracle** (`spec-118-verify-oracle.py.txt` in the notes folder), written from DNG
  1.7.1.0 ch. 7 (big-endian count, then per opcode ID, version, flags, size, parameters) and
  Appendix A issue 7 (backward at least every opcode not marked optional), with DEC-075's
  1.3/1.1 floors, `DNGVersion` at least 1.4.0.0 and at least backward, the 1.7.1.0 ceiling
  and DEC-099 §5's order (empty, malformed in list order, too new in list order, the
  cut's list-1 allow-list of ID 4). It parses the written TIFF itself; nothing comes from
  the crate.
- **My probe** (`spec-118-verify-probe.rs.txt`) drives only the public API: 3,000 random
  list triples (IDs 1, 3, 4, 5, 9, 14, 99; versions from 0.1.0.0 to 255.255.255.255,
  including 1.4.0.1, 1.7.0.255, 1.7.1.0, 1.7.1.1; flags 0, 1, 2, 3, 0x80000000,
  0xFFFFFFFE, 0xFFFFFFFF; truncations, trailing bytes, count+1, short and count-0 lists),
  each at all three framings: 9,000 writes. **0 mismatches**: 2,429 written with the
  oracle's tags (every backward from 1.1.0.0 to 1.7.1.0 represented), 6,571 refused with
  the oracle's exact error (138 empty, 4,389 malformed, 1,344 too new, 700 cut). Every
  written list (962, 1,247 and 1,281 of lists 1, 2, 3) is byte-identical to the input, with
  type UNDEFINED, and `written_len` agreed with `write_to_vec` on every case, value and
  error.
- **The new tests' literals** (R1 to R10, V1 to V11, O1 to O4, AC9, AC10's two MD5s) agree
  with that reading; none is computed by a helper.
- **Adobe `dng_validate` 1.7.1 (local only):** 300 writes built from real, well-formed
  opcodes (FixBadPixelsConstant, WarpRectilinear and WarpRectilinear2 N = 1 identity, mixed
  flags 0 to 3 and versions 1.3.0.0 to 1.7.1.0) are all clean with no warning, and the
  oracle agrees on all 300. See N-3 for what this does and does not show.

#### 2. Red on `main`, green on the build

- The branch's `tests/` copied onto a scratch worktree of `main` b297418: all 10 new
  `dng_write` tests red and `the_version_floors_stay` green (the AC4 control). R1 read
  `[1, 3, 0, 0]` against `[1, 6, 0, 0]`. AC5 stops at V8 (1.4/1.3 against 1.7.1.0), as the
  build said. The six moved tests and the seed count are red too, and the tier-B
  `held_mono_rewrites_declare_their_opcode_versions` is red (1.4.0.0 / 1.3.0.0). Summary:
  `spec-118-verify-red-on-main.txt`. On the build every one passes (section 6).

#### 3. The code (`src/dng/write.rs`, `src/opcode.rs`, `src/lib.rs`, `src/write_types.rs`)

- **Every list at every framing.** Step 7 walks lists 1, 2 and 3 in order, unconditionally
  of framing, after the unchanged empty check. `walk_list` uses checked adds and `get` for
  every read, and allocates nothing (`ListWalk` is `Copy`, fixed-size).
- **Optional is bit 0 only.** `flags & FLAG_OPTIONAL == 0`, with the reader's constant.
- **Order.** Malformed is returned from inside the walk, before any walk result is read;
  then the first `first_too_new` in list order; then, under a cut only, `walks[0]`'s
  unlisted ID. Lists 2 and 3 pass an empty allow-list whose result is never read.
- **Versions.** The fold starts at the floor (1.3.0.0 with any list, including count-0) and
  takes `u32::max` over big-endian words, so all four tiers count; `DNGVersion` is
  `max(1.4.0.0, backward)`. The ceiling is exclusive and mandatory-only.
- **Verbatim.** The list bytes are emitted from `options` unchanged (my probe, above).
- **Public API.** The only visibility changes are two `pub(crate)` constants. No `pub`
  item, no `Error` variant. `Display` now says "newer than irradiance supports"; no test
  asserts the text. The reader's version gate (DEC-077) refuses above 1.7.1.0, so the
  writer's ceiling and the reader's agree.

#### 4. The pre-approved moves

- The six moves are exactly the spec's list: the 50707 row and the list-3 case become
  1.4.0.0; the third oracle-2 pin becomes `c8346b20…`; the 4 GiB list is now a lazy,
  well-formed one-opcode list (ID 99, 1.3.0.0, flags 1, size `u32::MAX − 20`) still
  expecting `OutputTooLarge`; the two garbage-list blocks now expect
  `MalformedOpcodeList { list: 2 }`, and the M6 count-0 half is unchanged.
- The seed-count test is purely additive: 33 to 37 for the four seeds AC12 requires, two
  new reason strings, and a version check on the two written seeds. No existing
  expectation changed. Sound.

#### 5. Corpus (the build's offset question)

- My own re-write harness (the tier-B `options_from_sensor`) on `main` b297418 and on the
  build, all 16 DNGs × 3 framings (the harness also takes the colour files' planes): **the
  9 Q2 Monochrom outputs differ in exactly one byte each, offset 175, 3 → 4; the other 39
  are byte-identical.** No sample changes. `spec-118-verify-corpus-compare.txt`.
- **Which byte, and why 175.** My parser puts IFD0 at 8 and the 50707 entry at index 13,
  so its inline value starts at 8 + 2 + 12 × 13 + 8 = 174 and 175 is the minor. The design
  reported 176 because it used `cmp -l`, which numbers bytes from 1; `cmp -l` on my files
  prints `176 3 4` for the same byte. See N-1.
- `dng_validate` on all 48 branch re-writes: 39 clean, every Q2 Monochrom output included.
  The 9 failures are the colour Q2, Q3 and SL3 planes forced through the mono writer with
  their colour opcode lists, and those files are byte-identical to `main`'s, so not a
  regression (`spec-118-verify-corpus-sdk.txt`, N-5).

#### 6. Gates

- `just test` (bare; corpus and `IRRADIANCE_DNG_VALIDATE` set): **1,182 passed, 0 failed,
  1 ignored** (the standing SB-1), the build's count. 17/17 corpus files present, no tier-B
  skip; `dng_write_corpus` 24/24, `dng_validate` test included.
- `just decisions-audit --changed`: no drift reported. `just validate` and
  `just cost-audit`: see the PR's CI.
- **Fuzz on the build:** `just fuzz-dng-write 300` on a scratch copy of the build ran 12,561,183 runs in 301 s with no crash, property 5 included. The build's 661 s run is in HANDOFF-237.

#### 7. Mutants (scratch copy, restored after each; `src/` never edited in place)

- The build's M1 to M17 are shown red in its handback; I did not re-run them.
- My own V1 to V12 against `tests/dng_write.rs` (`spec-118-verify-mutants.py.txt`, output
  beside it): **10 red.** V1 version and flags read from swapped offsets; V2 optional is
  bit 1; V3 ceiling at 1.7.0.0; V4 too-new reported from the last list first; V5 no 1.4
  floor on `DNGVersion`; V7 the cut reads any list's unlisted ID; V8 trailing bytes
  allowed; V10 list 1 walked only under a cut; V11 optional opcodes hit the ceiling; V12
  the 1.3 floor dropped.
- **V6 green, equivalent:** giving lists 2 and 3 list 1's allow-list changes a result that
  is never read.
- **V9 green, a real gap (N-2):** comparing versions byte-swapped (as little-endian words)
  survives every test and 120 s of the `dng_write` fuzz target (4,774,510 runs). My oracle
  kills it at once (for example 1.4.0.1 written where 1.6.0.0 is due).

#### 8. Out-of-scope changes

None. The diff is the spec's outputs plus the spec, timeline and handoffs. No PROJ-007 or
PROJ-008 file (checked by `git diff --name-only`), no `-PB` file or derived value, no
`dng_validate` in the repo or CI.

### Cost self-report

- **Tokens (total):** 13,201,180 (a floor, measured before the handback commit)
- **Estimated USD:** 9.47
- **Duration (minutes):** 22
- **Source of the number:** this session's transcript, per `docs/cost-tracking.md`
  "Measuring a cycle" (deduplicated by `message.id`, largest `output_tokens`, no
  subagents).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** the build's four, all sound: `FLAG_OPTIONAL` crate-private
  reuse, the additive seed count, AC5 red first at V8, and the offset (175 is right; the
  build's explanation is not, N-1).
- **Follow-up work identified (notes for ship, none blocking):**
  - **N-1 (the offset):** 175 and the design's 176 are the same byte: `cmp -l` counts from
    1. The build's handback says the design's thinner options moved IFD0's entries one
    byte, which cannot happen (entries move in steps of 12, and every tag before 50707 is
    written under both option sets). Ship may correct AC11's "offset 176" and the build's
    deviation text to "offset 175 (0-based), the 50707 value's minor".
  - **N-2 (test gap, V9):** no deterministic case has two mandatory opcodes in one list
    whose versions differ in more than one tier in opposite directions, so a byte-order
    slip in the compare survives the suite and a 2-minute fuzz run. One case in
    `the_highest_mandatory_version_wins`, say list 3 [m 1.4.0.1, m 1.5.0.0] giving
    1.5.0.0 / 1.5.0.0, or a fuzz seed of that shape, would kill it. The code is correct
    today (my 9,000-case oracle run).
  - **N-3 (what the SDK shows):** below the ceiling `dng_validate` does not check the
    backward version against the opcodes (`main`'s 1.4/1.3 outputs pass too, per the
    design), so its clean runs show the written files are valid, not that the rule is
    right. The rule rests on Appendix A and the oracle above.
  - **N-4 (wording, optional):** two reader-side doc comments still say "this reader"
    (`src/opcode.rs:871`, `:1711`). They describe the develop path, so they are accurate.
  - **N-5 (for PROJ-007, information):** the writer copies parameters unread, so a colour
    file's opcode lists over a mono plane give a file the SDK rejects (for example a
    three-plane WarpRectilinear over one plane). That is unchanged by this spec. PROJ-007's
    CFA writer will write those lists over a CFA plane, where they are valid.
  - Carried from the build: Q5's SPEC-102 signal at ship, and the onyx note.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only the offset: the spec gave 176 with no base, and the build guessed a cause. A
   pinned byte offset should say 0-based or 1-based.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-077, the reader's own 1.7.1.0 gate on `DNGBackwardVersion`: the writer's ceiling
   only makes sense because it matches. It does, but the spec does not cite it.

3. **If you did this task again, what would you do differently?**
   — Write the byte-order mutant first. The pre-registered list had "top two bytes only"
   but not "wrong byte order", and only an independent random oracle caught it.
