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
  id: HANDOFF-236
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-117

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
  tokens_total: 11157703           # REAL combined count — what cost-audit reads
  estimated_usd: 8.17              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 15
  branch: verify/spec-117-category-16-pre-dng-1-1
  pr: null
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript e6b1dc5f-527b-4916-8c3a-46c8891de441.jsonl (62 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 127 + cache-creation 179,235 (all 1-hour) + cache-read 10,941,995 + output 36,346, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI wait come after." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-236: A pre-1.1 DNG's category-16 code decodes by its own convention

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-117`
to a cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 438 (`fix/spec-117-category-16-pre-dng-1-1` at 20c3ae5, HANDOFF-235's handback).

## Context the Receiving Agent Needs

### Primary

- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-117-a-pre-1-1-dng-s-category-16-code-decodes-by-its-own-conventi.md`
- **Build handoff:** HANDOFF-235 and its handback.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-098`: below DNGVersion 1.1.0.0 a category-16 code carries 16 extra bits; everything else follows T.81.
- `DEC-065`: amended by DEC-098 (`SSSS` 16 is never a `fast` entry).
- `DEC-077`, `DEC-012`: a malformed DNGVersion is `None`.

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`, `one-spec-per-pr`.

### Prior related work

- PR 437 (design), PR 438 (build), HANDOFF-234 (SPEC-116's verify, the bar).

## Expected Deliverables

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered honestly?
- Decision drift: `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Fixing the build. Any other STAGE-042 finding. Detecting a mislabelled T.81 stream (Q4).

## Return Criteria — how to hand back

Fill the `handback:` front-matter and the `## Handback` section, with a real
`tokens_total`, then return the verdict.

---

## Handback

### Execution notes

- **Branch / PR:** `verify/spec-117-category-16-pre-dng-1-1` (stacked on `fix/spec-117-category-16-pre-dng-1-1`), PR_LINK
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes, AC1 to AC12, each checked with my own evidence below
  (AC12's lint, fmt, doc, no-allow and wasm gates and the 10-minute fuzz runs are taken from
  the build's handback and CI, not re-run locally).
- **For `verify`:** ✅ APPROVED at build head `20c3ae5`, with notes N-1 to N-3 (none
  blocking). No `src/` change.

#### 1. The expected values, against the standard

- **My own encoder and decoder** (`spec-117-verify-t81.py.txt` in the notes folder): Huffman
  codes built per T.81 Annex C from each `BITS`/`HUFFVAL`, differences taken mod 2^16 into
  `-32767..=32768` (H.1.2.2), categories and ones'-complement extra bits per F.1.2.1, an
  integer bit accumulator with `0xFF 0x00` stuffing and 1-bit padding (F.1.2.3), and for
  the legacy form the SDK encoder's `int16(32768)`, payload `0x7FFF`. Nothing taken from
  the crate, `encode_scan` or the design's bit-string scripts.
  - **All six `const` streams in `tests/ljpeg_category16.rs`** (A-T81, A-LEGACY, B-T81,
    B-LEGACY, X, T) come out **byte for byte** from my encoder.
  - My T.81 / legacy decoder (Annex F `DECODE`, `RECEIVE`, `EXTEND` of F.2.2.1, predictor 1
    with `2^(P-1)` first and `Rb` at each row start, H.1.2.1) gives: C for every T.81 stream
    by T.81 and every legacy stream by the legacy rule; `X_SAMPLES` for X; B-LEGACY by
    T.81 = `B_LEGACY_READ_BY_T81`; A-LEGACY by T.81 hits the unused all-ones code after
    `0 3`; T by the legacy rule runs into `FF D9`; A-T81 by the legacy rule gives
    `5217 5210 17928` then `FF D9` (AC7's 5217 worked by hand is right). By T.81, X gives
    `0 32768 0 32768 / 32768 0 32768 0` and T gives `0`, `main`'s values.
  - AC8's unit values worked by hand: `EXTEND` of `0x0000`, `0x7FFF`, `0x8000`, `0xFFFF`
    at 16 is −65535, −32768, +32768, +65535; the long-code stream `FF 00 E0 00 0B` destuffs
    to `111111111110 0000000000000000 10 1 1` (legacy −65535 then +1) and
    `111111111110 0 …` (T.81 32768 then 0). All as the tests assert.
- **Adobe `dng_validate` 1.7.1 (local only, never in a test or CI)**, on my own minimal DNG
  wrapper: A-T81 labelled 1.4 gives C, labelled 1.0 gives `5217 5210 17928 5624 …` (the SDK
  pads); B-LEGACY labelled 1.0 gives C, labelled 1.4 gives `B_LEGACY_READ_BY_T81`; a file
  with no `DNGVersion` is refused ("Missing DNGVersion"). The SDK source gates on
  `fDNGVersion < dngVersion_1_1_0_0` (`dng_info.cpp:2774`) and clamps a version below 1.0
  to 1.0.0.0 (`dng_shared.cpp:3805`), so 0.9.0.0 is legacy there too, as AC5 has it. For
  a malformed `DNGVersion` it differs: see N-1.

#### 2. Red on `main`, green on the build

- `tests/ljpeg_category16.rs` copied into a scratch worktree of `main` e78123c: **6 red, 2
  green** (`category16_follows_t81_from_dng_1_1` and `versionless_category16_follows_t81`,
  the controls). The failures carry exactly my oracle's T.81 readings: B-LEGACY
  `0 16383 16388 49156 / 16383 16380 49148 65531`, X `0 32768 0 32768 / 32768 0 32768 0`,
  T `Ok([0])`, A-T81 labelled 1.0 `Ok` with C. On the build all 8 pass, plus the three AC8
  unit tests.

#### 3. The code

- **Version threading.** `ScanReader::new` gives `T81`; production readers come only from
  `open_scan`, which sets the convention it is passed. `decode_into` and
  `decode_window_into` (bare streams, `__fuzz_ljpeg`, the tests) pass `T81`. The only
  production callers of `decode_parsed_into` and `decode_parsed_window_into` are
  `plane.rs:1808` (strip) and `:1948` (tile), and both pass
  `Category16::for_dng_version(sensor.dng_version)`. A grep of `src/`, `examples/` and
  `fuzz/` finds no other route to either entropy decoder. The two-component path shares
  the reader, so it inherits the convention.
- **Both entropy paths.** `receive_and_extend(16)` under `Dng10` is `receive(16)` then
  `extend(v, 16)`; `receive` loops bit by bit (no width limit) and `pow2` covers 16 (its
  test runs 0..=16), so `extend` gives `-65535..=65535` in `i32`. `decode_buffered`'s
  `Dng10` arm consumes the code and `take(16)` only when 16 bits follow the code in the
  buffer (`take` is valid for `n <= 32`), otherwise returns `None` having consumed nothing,
  so the bit-at-a-time path decides.
- **Versionless and malformed.** `for_dng_version(None)` is `T81`; `Some(v)` is `Dng10`
  only for `v < [1, 1, 0, 0]` (array order, so byte-wise lexicographic: 1.0.255.255 and
  0.9.0.0 below, 1.1.0.0 not). `Sensor::dng_version` is `None` for a missing tag and for a
  wrong type or count, tested both ways.
- **Truncation.** A legacy payload cut by `EOI` falls back and `receive` hits the marker:
  `LjpegUnexpectedMarker { marker: 0xD9 }` on every entry point, never `Ok` (AC6, and V6
  below).
- **Fast table.** `build_lookahead` now `continue`s on `SSSS` 16, so no `fast` entry holds
  it under either convention; the `lookup` arm decides. `FAST_DIFF_BIAS`'s doc is updated.
- **Public API.** The diff adds no `pub` item outside `pub(crate)`: `Category16`,
  `for_dng_version` and the new parameters are crate-private; `Sensor::dng_version` was
  already public and only its doc changed. No `Error` variant.

#### 4. Corpus

- A scratch example (`spec-117-verify-digest.rs.txt`, SPEC-116's verify digest with the
  version added) hashed each of the 17 manifest files' `unpack_into` plane, the plane
  assembled from `PlaneDecoder` units at band 7 in reverse order (with the unit count),
  and `develop_into`'s output, on `main` e78123c and the build. **All 17 lines are
  identical.** The `unpack_into` digests equal the build's recorded ones.
- The design's header scan lists **nine** SOF-3 files (three Pixels, Typ 246, M10, K-3 III
  DNG and three `-PB`), not ten; the build's deviation is right. The one pre-1.1 file (M
  Monochrom, 1.0.0.0) is uncompressed and never reaches the entropy decoder.

#### 5. Mutants (scratch tree, restored after each; `src/` never edited in place)

- The build's M1 to M10 (its own script): **all 10 red**, each by its registered test.
- My own, against `tests/ljpeg_category16.rs` plus the `ljpeg` and `plane` lib tests:
  - V1 gate compares only the major byte: red, 6 tests.
  - V2 gate compares only the minor byte: red (`dng_version_compares_as_a_version`).
  - V3 gate compares the four bytes as a little-endian `u32`: red (the same test).
  - V5 the bit-at-a-time arm reads 15 bits: red, the three AC8 unit tests.
  - V6 the not-buffered fallback consumes the code and returns 32768: red (AC6 and the
    random agreement test).
  - V7 the strip path reads `DNGBackwardVersion`: red, 5 tests.
  - V8 `open_scan` drops the convention: red, 6 tests.
  - V9 every `Some` version is legacy: red (`category16_follows_t81_from_dng_1_1`).
  - V10 the buffered arm `EXTEND`s at 15: red, 5 tests.
  - **V4 the buffered guard `16 < after` (off by one): green, and equivalent.** With
    exactly 16 bits after the code it falls back to the bit-at-a-time path, which returns
    the same value; only speed differs.
- Scripts and output: `spec-117-verify-mutants.py.txt`, `spec-117-verify-mutants-output.txt`.

#### 6. Gates

- `just test` (bare, corpus set): **1,170 passed, 0 failed, 1 ignored** (the standing SB-1); the build reported the same 1,170. The optional SDK cross-checks skip because their variables are unset****. 17/17 corpus files present, no tier-B skip.
- `just validate`, `just decisions-index` (`INDEX.md` unchanged) and `just cost-audit`
  pass; `just decisions-audit` reports 0 structural errors (1,131 standing scope warnings).
- **Fuzz on the new arms:** the `ljpeg` target cannot reach them (`__fuzz_ljpeg` uses
  `decode_into`, T.81), and no `fuzz/seeds/plane` seed is a DNG before 1.1 with a SOF-3
  plane. I ran `plane` for 301 seconds from the 21 seeds plus five of my DNG 1.0
  legacy files: 6,767,114 runs, no crash. See N-2.

#### 7. Out-of-scope changes

None. The diff is the spec's outputs plus the spec, timeline and handoff. No PROJ-007 or
PROJ-008 file, no `-PB` file or derived value, no `dng_validate` in the repo or CI.

### Cost self-report

- **Tokens (total):** 11,157,703 (a floor, measured before the handback commit)
- **Estimated 8.17:** 8.17
- **Duration (minutes):** 15
- **Source of the number:** this session's transcript, per `docs/cost-tracking.md`
  "Measuring a cycle" (deduplicated by `message.id`, largest `output_tokens`).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none beyond the build's declared four, all sound: nine SOF-3
  files is the right count; DEC-098 accepted at build matches the orchestrator's brief and
  the recorded answers; the cycle was already `verify`, and this verify advances it to
  `ship`; the AC8 test additions (the `0x80` sentinel, the forced `SSSS` 16) strengthen the
  checks.
- **Follow-up work identified (notes for ship, none blocking):**
  - **N-1 (SDK divergence on a malformed `DNGVersion`, by design):** the SDK only warns on a
    `DNGVersion` of the wrong type or count and reads its four bytes anyway
    (`CheckTagType` and `CheckTagCount` results are ignored at `dng_shared.cpp:2072`).
    `dng_validate` reads B-LEGACY with a SHORT `DNGVersion` (`0x0100`) or a BYTE count-3
    `1 0 0` by the legacy rule and gets C, and reads A-T81 in the same shapes as
    `5217 5210 …`. irradiance follows T.81 for both, as Q2, DEC-098 §2 and AC4 require,
    because DEC-077 and DEC-012 make a malformed tag `None`. That is a defensible policy,
    but DEC-098's "nothing but a DNG version can say a stream used it" and its
    "as Adobe's SDK reads" framing do not mention that the SDK disagrees here. Ship may add
    one sentence to DEC-098 recording the divergence. No held file has a malformed
    `DNGVersion`.
  - **N-2 (fuzz reach):** the AC12 fuzz runs do not exercise the new arms on their own: the
    `ljpeg` target is T.81-only and the `plane` seeds hold no DNG before 1.1 with a SOF-3
    plane. Adding one hand-encoded legacy seed (B-LEGACY wrapped as DNG 1.0) to the
    `fuzz-seeds` example would let every future `plane` run reach them.
  - **N-3 (small coverage gaps, optional):** the DNG-level tests read a T.81 stream labelled
    1.0 only for table A (B-T81 labelled 1.0 would give the SDK's `21665 21538 30656`, then
    `EOI`), and no legacy fixture is two-component or has a restart interval. Both share the
    reader, so I expect no defect; a two-component legacy strip would pin it.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the rule. The spec's "the SDK's reading is set by `DNGVersion` alone" is true
   for a well-formed tag, but reading the SDK's tag parser showed it also takes a
   malformed one, which the spec did not say (N-1).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Seed the `plane` fuzz target with the legacy fixtures from the start; the arms that
   change are unreachable from the stock seeds.
