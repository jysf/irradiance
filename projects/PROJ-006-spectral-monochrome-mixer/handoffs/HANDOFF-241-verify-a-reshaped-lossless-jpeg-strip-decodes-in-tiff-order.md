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
  id: HANDOFF-241
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-119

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
  tokens_total: 10690769           # REAL combined count — what cost-audit reads
  estimated_usd: 7.94              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 55
  branch: verify/spec-119-reshaped-ljpeg-strips
  pr: 452
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 00215345-e358-4392-95a5-7e47cc385378.jsonl plus its one web-fetch subagent (62 unique message.ids, largest output_tokens each; claude-opus-5-5, the subagent claude-haiku-5-5, priced at Opus rates, a slight over-count): input 134 + cache-creation 185,758 (176,915 1-hour, 8,843 5-minute) + cache-read 10,469,875 + output 35,002, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x, 5-minute writes 1.25x. The commit, PR and CI wait come after; the ship re-sums the whole transcript."
  synced_at: 2026-12-04
---

# HANDOFF-241: a reshaped lossless-JPEG strip decodes in TIFF order

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-119`
to a cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 451 (`fix/spec-119-reshaped-ljpeg-strips` at 9e5247b, HANDOFF-240's handback).

## Context the Receiving Agent Needs

### Primary

- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-119-a-reshaped-lossless-jpeg-strip-decodes-in-tiff-order.md`
- **Build prompt and handoff:** `specs/prompts/SPEC-119-build.md`, HANDOFF-240 and its handback.

### Decisions that apply

- `DEC-100`: a strip binds its frame's sample count and decodes in TIFF order; a reshaped tile is refused as `LjpegReshapedTileUnsupported` (`Unsupported`).
- `DEC-047` (rule 1 amended by DEC-100), `DEC-051` (error kinds; the 85th variant), `DEC-056` §3, `DEC-096`, `DEC-009`.

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`, `one-spec-per-pr`, `provenance-recorded-per-algorithm`.

## Expected Deliverables

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered honestly?
- Decision drift: `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Fixing the build. Reshaped tile support (FU-1). Any other STAGE-042 finding. Any
  PROJ-007 or PROJ-008 file.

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

- **Branch / PR:** `verify/spec-119-reshaped-ljpeg-strips`, stacked on `fix/spec-119-reshaped-ljpeg-strips` (PR 451), https://github.com/jysf/irradiance/pull/452
- **Completed at:** 2026-12-04
- **Build head checked:** `9e5247b`, equal to `origin/fix/spec-119-reshaped-ljpeg-strips` (read with `/usr/bin/git`).
- **All acceptance criteria met?** Yes, AC1 to AC9, each checked with my own evidence below. The lint, fmt, doc, no-allow, wasm and fuzz gates are taken from the build's handback and CI, not re-run here.
- **For `verify`:** ✅ APPROVED at `9e5247b`, with notes N-1 to N-5 (none blocking). No `src/` change.

#### 1. The fixtures, against T.81 and TIFF order (my own oracle)

- I wrote a fresh T.81 lossless-JPEG **decoder** in Python (`spec-119-verify-t81dec.py.txt` in the notes folder). It shares no code with the crate, with `encode_scan`, or with the design's hand encoder (which was an encoder; mine decodes). It implements Annex C canonical codes, F.1.2.1 difference decoding with byte stuffing, Annex H predictors with the H.1.2.1 first-line and first-column rules, `2^(P-Pt-1)` at the start of the scan and of each restart interval, and RSTm handling.
- It decodes the 14 literal frames read straight out of `tests/ljpeg_reshaped_frames.rs` (C1, C2, R1 to R5, the three R6 strips, T1, T2, T3, X1). For each, the decoded JPEG raster order, flattened (each line is `X` MCUs of `Nf` interleaved samples), equals the unit's TIFF raster samples `1000 + 100 × row + col`, in plane coordinates for R6's strips (rows 0-1, 2-3, 4) and tile coordinates for the tiles. **14/14 agree; 0 mismatches** (`spec-119-verify-t81dec-output.txt`). X1 decodes to 20 samples, the first 20 of the 24, so its refusal is a real count mismatch.
- R5 carries DRI 6 with one RST0; my decoder resets the prediction at that JPEG line, so the restart counts JPEG lines, not TIFF rows (`DEC-096`).
- The two fuzz seeds' frames in `examples/fuzz-seeds.rs` (`R2_FRAME`, `T2_FRAME`) are byte-identical to the test file's R2 and T2.
- `tile_guard_red_proof`'s expected mutant output `1000 + 200r + c` is what flat placement predicts: frame line r of a 32 × 8 frame holds tile rows 2r and 2r+1, so with the guard off plane row r receives tile row 2r.

#### 2. DEC-100 against the standard

- **The rule.** I could not re-read the DNG 1.7.1.0 PDF here (Adobe's server refuses automated fetches), so the `Compression` 7 wording rests on the design's quote; see N-3. I checked the behaviour independently in Adobe's SDK 1.7.1 source (local, nothing copied): `dng_read_image::ReadLosslessJPEG` passes `tileArea.W() × tileArea.H() × planes × 2` as both the minimum and maximum decoded size; `DecodeLosslessJPEG` compares only `X × Y × Nf × 2` against that and checks nothing else about the shape; `dng_image_spooler::Spool` copies the decoded bytes into a buffer `tileArea.W()` wide, flushing whole rows as they fill. So the SDK places any equal-count frame in flat TIFF raster order, strip or tile alike, edge tile padding included, and its restart interval counts JPEG lines (`restartInRows = restartInterval / imageWidth`).
- **Strips.** Sample-count-only binding (`X × Nf × Y == ImageWidth × rows_in_strip`, the final strip's rows the remainder) and TIFF-order placement match that reader and the quoted text. The strip arm decodes densely into the strip's own contiguous band, so JPEG raster order is the strip's TIFF order. `DEC-100` items 1 and 2 are correct.
- **Tiles.** Keeping the shape binding is a deliberate restriction below what DNG allows (the SDK decodes reshaped tiles); `DEC-100` item 3 says so and records it as unsupported, with FU-1. Correct as a decision.
- **DEC-047's amendment line** says exactly this and leaves rule 2 alone. **DEC-051's** paragraph adds the variant as `Unsupported`, making `Unsupported` 30 and the enum 85.

#### 3. Tile refusal, counts and messages

- The build's tests: T2, T3 and E1 (an edge tile) return `LjpegReshapedTileUnsupported {16, 16, 32, 8}`, `Unsupported`, with `dst` untouched, through both `unpack_into` and the unit API, both byte orders; T1 decodes, including as an edge tile.
- **My probes** (`spec-119-verify-probes.rs.txt`, appended to the test file in a scratch copy only), all green on the build:
  - a reshaped SECOND tile in a 32 × 16 plane ([T1, T2] and [T1, T3]): refused as unsupported, unit API identical;
  - partial final tiles: a 20 × 5 plane [T1, T2] and [T1, T3] (the second tile shows 4 × 5 of 16 × 16), a 20 × 20 grid whose bottom-right partial tile is reshaped, and one whose top-right partial tile is reshaped: all refused as unsupported, never `Ok`;
  - matching tile grids (32 × 16, 20 × 5, 20 × 20, all T1) decode to the tile-coordinate hand plane;
  - a wrong sample count in a tile (R1's 24 samples as a 16 × 16 tile, alone and as a partial final tile): `LjpegPlaneShapeMismatch {16, 16, 12, 2}`, `Corrupt`, `Display` containing "strip or tile", "12x2", "16x16";
  - strips: too many samples (R1 in a 6 × 3 strip) and too few (X1) are `LjpegPlaneShapeMismatch` with the "strip or tile" wording; R1 and R3 decode as the two strips of a 6 × 8 plane with `RowsPerStrip` 4, and the same frames are refused as the strips of a 6 × 6 plane with `RowsPerStrip` 3.
- **Counts.** I parsed `src/lib.rs` myself: 85 `Error` variants; `kind()` arms give `CallerError` 21, `Unsupported` 30, `Corrupt` 34. `tests/error_kind.rs` pins 85 and 30.

#### 4. Red on the old rule, green on the build

- In a scratch copy, both arms reverted to `check_strip_shape` (the variant kept so the tests compile; on pure `main` the new test file cannot compile, as the build reported): 10 build tests go red (all four R tests, AC5, AC9's red-proof, moved items 1, 2, 4 and 5), and the controls `a_sample_count_mismatch_is_still_refused` and `matching_frames_are_unchanged` stay green. The same copy unreverted is green.

#### 5. My own mutants (scratch copies only; `spec-119-verify-mutants.py.txt`, output alongside)

Control green first. Each run: the lib tests and `ljpeg_reshaped_frames`, `ljpeg_shape_binding`, `plane_tiles`, `plane_validate`, `error_kind`, `plane_units`, with `--no-fail-fast`.

- V1 tile classification inverted (count-equal is shape mismatch, count-different is unsupported): **caught** (AC5, clipped-size edge, moved item 5, red-proof).
- V2 `check_tile_shape` swaps width and length: **caught** (5 tile tests).
- V3 the new variant classified `Corrupt`: **caught** (`every_variant_classified`, AC5).
- V4 the new `Display` swaps the frame and tile shapes: **caught**, but only by the red-proof's honest prefix (N-2).
- V5 the strip count check accepts MORE samples: **caught** (the in-crate `compression7_frame_dimension_mismatch_is_typed_error`).
- V6 the strip count check accepts FEWER samples: **caught** (AC3, `line_count_mismatch_is_a_shape_mismatch`).
- V7 the tile arm passes length and width swapped: **caught** (5 tile tests).
- V8 every tile mismatch reported as reshaped-unsupported: **caught** (`clipped_size_edge_frame_is_refused`).
- V9 the unsupported error swaps decoded width and height: **caught** (AC5, moved item 5, red-proof).
- V10 the strip arm passes rows and width swapped: **caught** (AC3's exact fields).
- V11 the strip count check removed (the decoder's length check only): **caught** (AC3 and the in-crate test: the error becomes `LjpegPlaneWrongLength`).
- 11/11 caught by the build's own tests; none equivalent. I did not re-run the build's M1 to M6.

#### 6. Corpus and suite

- `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test` on the worktree at `9e5247b`: **corpus 17/17**, exiftool and dnglab present, no tier-B skip (the four optional SDK cross-checks skip, their variables unset). **1,191 passed, 0 failed, 1 ignored** over 69 test binaries, exit 0. `corpus_comp7_files_still_bit_exact`, `plane_md5_matches_the_pinned_raw_checksum` and all 40 Pixel tests pass, and the branch changes no pinned checksum file, so every pinned checksum is unchanged. No `-PB` file or derived byte was committed or copied.

#### 7. The build's deviations

- **The SPEC-057 test writer (`dng_writer.rs`) instead of `tiff.rs`'s builder:** acceptable. `tiff.rs` has no multi-strip or tiled form and R6 and the T cases need both; the frames stay literal bytes and the expected planes stay the formula.
- **The staged red-proof's E1 built with `lj92_strip_components`:** acceptable. The staged probe crate needs a self-contained fixture like the rest of the file; the hand-encoded E1 bytes (T2's) are refused in `a_reshaped_tile_is_refused_as_unsupported`, and my decoder confirms T2 is the hand tile. The red-proof's expected wrong output is the hand formula `1000 + 200r + c`, not a decode.
- **The `check_tile_shape` wrapper:** acceptable and better than inlining. The tile arm and the fuzz hook share one rule, and `check_strip_shape`'s condition (the red-proof needle) is unchanged; V1, V2, V8 and V9 show the wrapper is pinned.
- **Two extra stale doc comments fixed:** acceptable; both were false after the change and neither touches behaviour.
- **The Unsupported bucket count 29 to 30:** acceptable; it follows from moved item 6 and matches my own count.
- **No verify handoff written by build:** fine; this is it.

#### 8. Gates

- `just validate`: clean (one standing advisory about SPEC-061's `depends_on`).
- `just decisions-audit`: 0 structural errors (1,220 standing scope warnings).
- `just cost-audit`: clean. `just gate-audit`: clean (16 gate scripts).
- No DEC changed by verify, so no index regeneration.

### Notes

- **N-1 (approval).** The strip change is correct against the SDK's reader and my decoder; the tile refusal holds for full, edge, partial final and later tiles; the counts are right. Nothing blocks ship.
- **N-2 (nit, for ship).** `reshaped_tile_display_says_unsupported` checks that "32x8" and "16x16" both appear but not which is which: V4 (the shapes swapped in the message) survives that test and is caught only by `tile_guard_red_proof`'s honest prefix. A needle such as "decodes to 32x8" would pin it in the fast test.
- **N-3 (provenance).** This verify did not re-read the DNG 1.7.1.0 PDF (Adobe refuses automated fetches). The quoted `Compression` 7 text is the design's; the behaviour was checked independently in the SDK 1.7.1 reader source. If ship wants the quote re-checked, it needs a local copy of the PDF.
- **N-4 (optional coverage, for ship).** No build test puts a reshaped tile anywhere but the only tile. My probes (a reshaped second tile and reshaped partial final tiles) pass and every mutant was caught without them, so this is optional; `spec-119-verify-probes.rs.txt` has them ready to paste.
- **N-5 (info).** The fuzz hook's new invariant was not re-fuzzed here; the build's 600 s runs and CI are the evidence.

### Cost self-report

- **Tokens (total):** 10,690,769 (a floor; see `handback.notes`).
- **Estimated USD:** 7.94
- **Duration (minutes):** about 55
- **Source of the number:** the session transcript `00215345-e358-4392-95a5-7e47cc385378.jsonl` and its one subagent, deduplicated by `message.id`.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the spec. The staged red-proof rebuilds a crate twice per run, which made each mutant run slow.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Exclude `tile_guard_red_proof` from the mutant runs that do not touch the tile arm, to cut the sweep time.
