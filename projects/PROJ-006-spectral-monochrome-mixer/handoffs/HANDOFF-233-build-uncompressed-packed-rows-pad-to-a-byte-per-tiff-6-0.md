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
  id: HANDOFF-233
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-02
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-116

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

# HANDOFF-233: uncompressed packed rows pad to a byte per TIFF 6.0

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-116` to `claude-opus-5` (acting as
implementer) for the **build** cycle. An uncompressed 12- or 14-bit strip starts every
row on a byte, as TIFF 6.0 says, in the size check and in every decode path. The
continuous strip form is never valid (`DEC-097`). `PackedSizeMismatch` reports the
padded size. `DEVELOP_VERSION` stays `"9"`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`.
  Read finding 2 and the Design Notes.
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-116-uncompressed-packed-rows-pad-to-a-byte-per-tiff-6-0.md`.
  Its Context has the fixtures' bytes and the evidence. The open questions, ACs,
  Failing Tests, site map, rule-clause map, mutants and moved assertions are the
  contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-097`: each row starts on a byte; the continuous form is never valid (refused
  when its size differs, read by TIFF's rule when equal); `PackedSizeMismatch` with a
  padded `expected_bits`; tiles unchanged; `DEVELOP_VERSION` stays `"9"`. Its status is
  proposed and is accepted at ship.
- `DEC-008`: the two paths (byte-aligned and MSB-first). They stand; the MSB-first
  stream is now one row long.
- `DEC-063`: units are row bands. Every uncompressed strip now yields bands.
- `DEC-064`: byte groups first, `BitReader` for the tail. Unchanged; called per row.
- `DEC-056`: tiles. Unchanged, including `UnsupportedTileRowBits`.
- `DEC-096`: STAGE-042's `DEVELOP_VERSION` bump to `"9"`, which this spec rides.
- `DEC-051`: the `ErrorKind` table. No new variant, so no change, unless the maintainer
  answers Q1 the other way.

### Constraints that apply

- `no-panics-on-untrusted-input`: the per-row loop and the new size arithmetic use
  `checked_*`, `div_ceil` or `saturating_*`, never an unchecked index or `%`.
- `oracle-must-be-shown-red`: the hand fixtures are red on `main`, and each mutant is
  shown red.
- `test-before-implementation`: the failing tests come first.
- `one-spec-per-pr`.

### Prior related work

- SPEC-012 (the unpacker), SPEC-028 (multi-strip, the continuous choice), SPEC-057 (the
  probe that left this unsettled), SPEC-068 (units), SPEC-069 (byte groups).
- SPEC-115 (PRs 427 to 431): the stage's first spec and the model for this one.

### Facts the design probe measured (2026-12-02, `main` e7d8fbd)

- P (14-bit 5 × 2) on `main`: `Ok`, row 1 `4095 14336 1365 4778 8256` (expected `16383
  8192 5461 2730 256`). P4: both strips and every unit wrong the same way.
- Q (12-bit 3 × 4, 20 bytes): `PackedSizeMismatch { 144, 160 }`. R (3 × 5, strips 10,
  10, 5): `{ 72, 80 }`. U (R's first two strips under `ImageLength` 5): `{ 72, 80 }` at
  strip 0.
- Adobe `dng_validate` 1.7.1 stage 1 gives the expected samples for every padded
  fixture. It refuses continuous Q and reads continuous P, P4 and R row-padded. The SDK
  is local only.
- The silent case is exactly 14-bit, `width ≡ 1 (mod 4)`, a strip of 2 or 3 rows.
- A scratch prototype (S1, S3 and S4) decodes every padded fixture right and failed
  exactly the eight moved tests (1,123 passed). With S1 fixed but S2 not, U gives
  `{ 180, 144 }`; the spec wants `{ 200, 160 }`.
- Corpus: 7 of 17 files are uncompressed, all with whole-byte rows. Their `unpack_into`
  digests are identical on `main` and the prototype. No held output changes.
- Notes folder (outside the repo):
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`
  - `spec-116-design-handpack.py.txt`: the fixtures' bit strings and DNG wrapper.
  - `spec-116-design-probe.rs.txt` and `spec-116-design-corpus.rs.txt`: the probes.
  - `spec-116-design-prototype.diff.txt`: the prototype (a guide, not the answer; it
    lacks S2, S5, S6 and the docs).
  - `spec-116-design-corpus-digests.txt`: the seven digests AC9 compares against.
  - `spec-116-design-probe-output.txt`: every output above.

### Watch-outs found at design

- **The test packers are right; what they pack is wrong.** `pack_msb` and `pack` are
  per-sample MSB packers. T1 to T3 and F1 call them once per strip; call them once per
  row and concatenate.
- **Keep the whole-byte path one call.** Every held file has whole-byte rows. Decode a
  band of them with one `unpack_packed`, as today, and loop per row only when a row is
  not whole bytes.
- **The error field moves.** `expected_bits` becomes the padded size, in S1 and in S2.
  Without that, the error reads "N bits, but StripByteCounts x 8 is N bits" (the
  prototype did exactly this).
- **`Units::new` counts bands from `whole_byte_rows`.** Once S3 makes every uncompressed
  strip banded, its `len()` must agree with the iterator; `units_assemble_in_any_order_*`
  and the alloc test will catch a mismatch.
- **Regenerating the seeds** (`cargo run --example fuzz-seeds`) must remove exactly
  `units-whole-strips-12bit-odd-width.tiff` and add
  `units-strip-bands-12bit-odd-width.tiff`. If any other seed changes, stop and report
  it.
- **The fuzz target:** `PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz
  run plane …` (`guidance/toolchain-brief.md`). Run it in the background.
- **`just test` logs:** redirect into `target/`, not the scratchpad (an rtk-hook gotcha
  from SPEC-115's ship).

## Expected Deliverables

- Code changes implementing SPEC-116's ACs, with every failing test passing.
- The moved assertions, the renamed seed and the CHANGELOG entry.
- `DEC-097` left as `proposed` (ship accepts it). Add a build note to it only if the build
  departs from it.
- A PR against `main` from `fix/spec-116-packed-row-padding`, referencing HANDOFF-233,
  SPEC-116, STAGE-042, PROJ-006 and DEC-097. The PR's Oracle line names the hand
  fixtures and the mutants. Its Provenance line reads: "none, no new algorithm; the
  plane row's source, TIFF 6.0, is unchanged".

## Out of Scope

- STAGE-042's other findings. The continuous form behind a flag. Tile rows that are not
  whole bytes, and the test-only writer's refusal (Q4). Compression 7, and the 8- and
  16-bit paths. Performance work. PROJ-007 and PROJ-008 files.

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
