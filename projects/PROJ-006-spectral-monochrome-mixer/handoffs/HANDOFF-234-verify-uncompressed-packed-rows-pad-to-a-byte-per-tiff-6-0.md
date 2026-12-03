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
  id: HANDOFF-234
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-02
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 11971379           # REAL combined count — what cost-audit reads
  estimated_usd: 8.92              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 33
  branch: verify/spec-116-packed-row-padding
  pr: 434
  completed_at: 2026-12-02         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 3a7cb6cc-12dd-480f-8c49-47f5b1f360d5.jsonl (65 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 129 + cache-creation 184,583 (all 1-hour) + cache-read 11,738,532 + output 48,135, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp plus the commit. The PR and CI wait come after." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-234: Uncompressed packed rows pad to a byte per TIFF 6.0

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-116`
to a cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 433 (`fix/spec-116-packed-row-padding` at c91df45, HANDOFF-233's handback).

## Context the Receiving Agent Needs

### Primary

- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-116-uncompressed-packed-rows-pad-to-a-byte-per-tiff-6-0.md`
- **Build handoff:** HANDOFF-233 and its handback.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-097`: every uncompressed row starts on a byte; the continuous strip form is never valid.
- `DEC-008`, `DEC-063` §1, `DEC-064` §1: amended by DEC-097 (the stream is one row, not one strip).
- `DEC-056`: tiles, whose sub-byte rows stay refused (Q4).

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`, `one-spec-per-pr`.

### Prior related work

- PR 432 (design), PR 433 (build), HANDOFF-232 (SPEC-115's verify, the bar).

## Expected Deliverables

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered honestly?
- Decision drift: `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Fixing the build. Any other STAGE-042 finding. Tile rows and the test writer's refusal (Q4).

## Return Criteria — how to hand back

Fill the `handback:` front-matter and the `## Handback` section, with a real
`tokens_total`, then return the verdict.

---

## Handback

### Execution notes

- **Branch / PR:** `verify/spec-116-packed-row-padding` (stacked on `fix/spec-116-packed-row-padding`), https://github.com/jysf/irradiance/pull/434
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** yes, AC1 to AC12, each checked with my own evidence below
  (AC8's 10-minute fuzz run and AC12's lint, fmt, doc, no-allow and wasm gates are taken
  from the build's handback and CI, not re-run locally).
- **For `verify`:** ✅ APPROVED at build head `c91df45`, with notes N-1 to N-3 (none
  blocking). No `src/` change.

#### 1. The bug and the fix

- **Fixtures re-derived from TIFF 6.0 Compression 1** with my own packer
  (`spec-116-verify-vpack.py.txt`: an integer bit accumulator, MSB-first, each row padded
  to a byte; no bit strings, nothing shared with the crate or the design's handpack). P,
  P4, Q and R padded, and P, Q and R continuous, come out byte for byte as the spec's
  Context and the `const` arrays in `tests/plane_row_padding.rs`. My continuous reader
  gives `main`'s values for padded P (`4095 14336 1365 4778 8256`) and P4 row 3
  (`1024 0 7168 0 15018`), and my per-row reader gives continuous P as
  `16382 1 5460 10920 1024`.
- **Red on `main`, green on the build.** `tests/plane_row_padding.rs` copied into a scratch
  worktree of `main` 4cddccf: 0 of 5 pass, with exactly the spec's "On `main`" values
  (P index 5 is 4095, Q `{144, 160}`, R `{72, 80}`, continuous Q `Ok(12)`, no error to
  inspect). On the build, 5 of 5 pass.
- **Random planes, my own oracle.** `spec-116-verify-gen.py.txt` wrote 2,795 DNGs (two
  seeds: 400 and 1,500 base planes) over bits 8, 12, 14 and 16 (the crate's
  `SUPPORTED_BITS`), widths 1 to 399 with whole-byte and non-whole-byte rows, heights 1 to
  13, `RowsPerStrip` 1 to height + 3 (so partial final strips and single strips), both
  byte orders. Each base plane is written padded; every non-whole-byte multi-row one also
  in the continuous form (837 files); every 17th with two or more strips also with its last strip dropped (58
  undershoot files). Every 10th plane is forced into the silent shape. A Rust probe
  (`spec-116-verify-probe.rs.txt`) runs each file through `validate`, `unpack_into`
  (sentinel buffer), `units` at bands 1, 2, 3 and `u32::MAX` with `unpack_unit_into` in
  reverse order, and `PlaneDecoder` at band 1; it records the unit lists, the samples or
  the exact error, and whether a refused `dst` stayed untouched.
  - **Build against my TIFF-rule model: 2,795 of 2,795 identical** on every path, unit
    lists and errors included. `Units::len()` equals the yielded count on every file.
  - **`main` against my old-rule model: 2,795 of 2,795 identical.** The old rule differs
    from TIFF on 1,704 files: 232 padded planes silently wrong, 605 padded planes falsely
    refused, 837 continuous files accepted, and 30 undershoots with different fields.
  - The silent set is exactly the predicate `ceil(rows·w·b/8) = rows·ceil(w·b/8)` for
    every strip with a non-whole-byte row: 1,900 of 1,900 padded planes agree, and every
    silent one is 14-bit, `width ≡ 1 (mod 4)`, in strips of 2 or 3 rows.
- **Adobe `dng_validate` 1.7.1 (`-1`, local only):** 29 of 29 sampled padded non-whole-byte
  multi-row planes decode to exactly the build's samples, and 7 of 7 sampled continuous
  planes of equal size decode to the build's per-row reading. On 40 of 40 sampled
  continuous planes the build refuses, the SDK returns the per-row reading of the bytes
  at each `StripOffset`, overrunning the declared `StripByteCounts` into the next bytes:
  it reads rows padded and ignores the count. See N-2.

#### 2. Every site

- S1 to S6 are as the spec maps them: `row_bytes` is `div_ceil(8)` of one row and feeds S1
  (the strip's own `rows`), S2 (both sides padded) and S4 (`at` and `len`); `Plan::new`
  bands every uncompressed strip (`banded: true`), `yields` refuses an uncompressed
  `Strip` unit, and the uncompressed whole-strip arm of `decode_unit` is gone. The per-row
  loop is only taken when a row is not whole bytes, so held files keep one
  `unpack_packed` per band.
- T1 to T4 and F1 pack per row; the seed is renamed. A grep of `src/`, `tests/`,
  `examples/` and `fuzz/` for the continuous rule (`checked_add(7)`, `+ 7) / 8`,
  `div_ceil(8)`, "continuous", "whole strip", "padded once", "straddle") finds no live
  copy: the hits are the new docs, `groups_keep_bitreader_errors_and_partial_writes` (a
  kernel test on one stream, correct), and the doc comments in N-1.
- `tests/plane_unpack.rs:671` `pack_msb` (one row per strip), `tests/determinism.rs`
  (whole-byte rows) and `tests/support/dng_writer.rs` (refuses such rows) are unchanged
  and need no change.

#### 3. The maintainer's answers

- **Q1:** `PackedSizeMismatch` has the same two fields and no new variant; `expected_bits`
  is `rows × row_bytes × 8` per strip and `height × row_bytes × 8` for the undershoot, as
  every random refusal confirms. `Display` says "each row padded to a byte".
- **Q2:** continuous files whose size differs are refused before any write on every path
  (the probe's sentinel check), and equal-size ones are read per row. `units()` yields one
  unit per band for such planes; all unit lists match the model at bands 1, 2, 3 and MAX.
- **Q3:** `DEVELOP_VERSION` is `"9"` (`src/lib.rs:217`); its `"9"` paragraph gains the
  SPEC-116 sentence, and the CHANGELOG `[Unreleased]` "Fixed" entry says output changes
  under `"9"`, which is not bumped again.
- **Q4:** the diff does not touch `check_tile_rows`, `UnsupportedTileRowBits` or
  `tests/support/dng_writer.rs`; `plane_tiles` and the writer tests pass.

#### 4. The unlisted assertion

- `layer0_arithmetic_is_enforced` is a single 14-bit strip, `width` 5, `height` 2, 14
  declared bytes. A single strip is the whole plane, so `rows` = 2; each row is 70 bits
  and pads to 9 bytes, so the padded size is 2 × 9 × 8 = **144** bits, against 112
  declared. 144 is right per TIFF and Q1.
- The other literal `expected_bits` pins are 32 (`plane_unpack.rs:936`, 16-bit), 256
  (`error_kind.rs`, a constructed value) and 1024 (`plane_tiles.rs`, a tile): none
  depends on the padding. Doc comments that still state the unpadded size are in N-1.

#### 5. Corpus

- A scratch example (`spec-116-verify-digest.rs.txt`) hashed each of the 17 manifest
  files' `unpack_into` plane, the same plane assembled from `PlaneDecoder` units at band 7
  in reverse order (with the unit count), and `develop_into`'s output, on `main` and the
  build. **All 17 lines are identical**, unit counts included. The seven uncompressed
  digests equal the design's, and the develop digests equal SPEC-115's verify.

#### 6. Mutants (scratch copy of the tree, restored after each; `src/` never edited in place)

- The build's M1 to M9 (its own script): **all 9 red**, each with the failure its
  handback reports.
- My own, run against all seven plane test binaries plus the lib tests:
  - V1 band start offset floored (stride): red, 5 tests.
  - V2 per-row loop chunked by the floor (stride): red, 11.
  - V3 per-row loop pairs rows with `width + 1` samples: red, 10.
  - V4 `strip_rows` ignores the partial final strip: red, 18.
  - V5 a band may cross a strip (unit boundary): red, 13.
  - V7 `row_bytes` rounds to the nearest byte, not up (validator rounding): red, 3
    (`plane_groups`, `plane_validate`). The hand fixtures alone do not catch it (P's 6
    spare bits and Q's 4 round the same either way); the every-residue round trips do.
  - V8 `row_bytes` always adds a byte (validator rounding): red, 25.
  - **V6 `yields` accepts a band one row past its strip: green.** Not equivalent: a
    `rows_per_strip` 4 plane's first unit handed to a `rows_per_strip` 3 decoder gives
    `Truncated { at: 8, len: 15 }` under the mutant and `PlaneUnitMismatch` on the
    build, nothing written either way. `yields` is unchanged by this build, so this is a
    pre-existing test gap. See N-3.
- Script and output: `spec-116-verify-mutants.py.txt`, `spec-116-verify-mutants-output.txt`.

#### 7. Gates

- `just test` (bare, corpus set): **1,159 passed, 0 failed, 1 ignored** (the standing
  SB-1). 17/17 corpus files present, no tier-B skip; the optional SDK cross-checks skip
  because their variables are unset.
- `just validate`, `just decisions-index` (`INDEX.md` unchanged) and `just cost-audit`
  pass. `just decisions-audit` reports 0 structural errors (1,085 standing scope warnings).
- **Seeds:** in a clean copy with `fuzz/seeds/` deleted, `cargo run --example fuzz-seeds`
  regenerates a tree byte-identical to the build's. Against `main` the only change is the
  rename, and the renamed seed decodes to its ramp `0 3004 1913 …`.
- A 121-second `plane` fuzz run on the build (seeded from `fuzz/seeds/plane`): 2,982,491 runs, no crash. The build's 621-second run
  (12.3M executions, no crash) is taken from its handback.

#### 8. Out-of-scope changes

None. The 17 files in the diff are the spec's outputs plus the spec, timeline and
handoff. No PROJ-007 or PROJ-008 file, no `-PB` file or derived value, no `dng_validate`
in the repo or CI.

### Cost self-report

- **Tokens (total):** 11,971,379 (a floor, measured before the handback commit)
- **Estimated USD:** 8.92
- **Duration (minutes):** 33
- **Source of the number:** this session's transcript, per `docs/cost-tracking.md`
  "Measuring a cycle" (deduplicated by `message.id`, largest `output_tokens`).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none beyond the build's declared three, all sound (the
  144-bit assertion is checked in §4).
- **Follow-up work identified (notes for ship, none blocking):**
  - **N-1 (stale doc comments, test-only):**
    - `tests/support/dng_writer.rs:277-281`, `RowNotWholeBytes`, still says irradiance's
      reader uses "one continuous stream per strip" and that the rule is unsettled.
      DEC-097 settles it; the refusal stays (Q4), but its reason should say the writer
      simply does not encode padded rows.
    - `tests/plane_unpack.rs:45` and the `:250` heading still say "width x height x
      bits" for the layer-0 check.
    - `docs/provenance-ledger.md`'s SPEC-028 row states the per-strip formula; ship may
      add an amended-by-DEC-097 line.
    - Ship can fix all of these in one doc commit.
  - **N-2 (wording):** `docs/oracle-contract.md` says `dng_validate` "reads the continuous
    form by the row-padded rule or refuses it". The SDK reads every strip by the
    row-padded rule from its offset and ignores `StripByteCounts`. The design's refusal of
    continuous Q happened because that strip was the file's last bytes, so the reading ran
    past the end. The build's stricter refusal is DEC-097's choice and is fine; the
    sentence could say "ignores the byte count and reads rows padded".
  - **N-3 (test gap, pre-existing):** nothing pins `Plan::yields`'s band upper bound
    (mutant V6). A two-line case in `foreign_unit_is_a_typed_mismatch_before_any_write`
    (a 4-row strip's unit on a 3-row-strip plane must be `PlaneUnitMismatch`) would close
    it.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the rule. The design's "the SDK refuses the continuous form" was
   misleading. The SDK ignores the byte count, and its refusal was an end-of-file
   overrun; I found that only by placing strips before the IFD.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The single-strip rule (one strip is the whole plane, `RowsPerStrip` unread)
   is worth a line in any future packed-size spec: my first old-rule model missed it.

3. **If you did this task again, what would you do differently?**
   — Run the random-plane probe against a mutated scratch build too, to tell which
   mutants the unit tests alone would let through. V7 showed the hand fixtures cannot
   see a rounding bug that the residue sweeps can.
