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
  id: HANDOFF-240
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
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
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 21293744           # REAL combined count — what cost-audit reads
  estimated_usd: 14.56             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: fix/spec-119-reshaped-ljpeg-strips
  pr: 451
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "A FLOOR measured just before the handback commit over transcript 61eefdc8-919a-4fea-9545-4eb64e5ccd30.jsonl (93 unique message.ids, all claude-opus-5-5, no subagents): input 193 + cache-creation 235,746 (all 1-hour) + cache-read 20,989,412 + output 68,393, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit, the push and the CI wait come after; the ship re-sums the whole transcript."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-240: a reshaped lossless-JPEG strip decodes in TIFF order

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-119` to `claude-opus-5` (acting as
implementer) for the **build** cycle. A `Compression = 7` strip binds its SOF-3 frame's
sample count, not its shape, so a frame coded with a different width, line count or
component count decodes in TIFF order, as DNG 1.7.1 and Adobe's reader do. A reshaped
tile stays refused, now as `Error::LjpegReshapedTileUnsupported` (`Unsupported`)
(`DEC-100`, amending `DEC-047` rule 1). No held file changes, and `DEVELOP_VERSION`
stays `"9"`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`.
  Read finding 6 and the Design Notes.
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-119-a-reshaped-lossless-jpeg-strip-decodes-in-tiff-order.md`.
  Its Context has the reproduction, the SDK evidence, the prototype, the corpus and the
  real-writer check. The open questions, ACs, Failing Tests, site map, rule-clause map,
  mutants and moved assertions are the contract.
- **Build prompt:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/prompts/SPEC-119-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-100`: the rule. Its status is proposed; set it to accepted at build. The
  maintainer answered Q1 to Q5 as recommended on 2026-12-04 (strips supported, tiles
  refused with the new `Unsupported` variant, the "strip or tile" message, no
  downloads). Tile support is follow-up FU-1, out of this build.
- `DEC-047`: rule 1 is amended (add an amended-by-`DEC-100` line under it). Rule 2,
  the `H = V = 1` check, is unchanged.
- `DEC-056` §3: a clipped-size edge tile frame is still refused as
  `LjpegPlaneShapeMismatch`. The tile shape check runs first, as today.
- `DEC-096`: restart intervals are whole JPEG rows. Nothing changes; R5 shows it holds
  for a reshaped frame.
- `DEC-051`: the `ErrorKind` table gains the new variant's row (`Unsupported`), as Q3
  was answered.
- `DEC-016`: no allocation in the decode. The change adds none.
- `DEC-009`: red-proofs run the unmutated control first.

### Constraints that apply

- `no-panics-on-untrusted-input`: the count check reads header fields; use `u64`
  products and no `as` casts.
- `oracle-must-be-shown-red`: the new tests are red on `main` where the spec says, and
  each mutant is shown red.
- `test-before-implementation`.
- `one-spec-per-pr`.
- `provenance-recorded-per-algorithm`: the ledger rows the spec's Outputs name.

### Prior related work

- SPEC-053 (`DEC-047`, the shape binding), SPEC-058 (`DEC-056`, tiles through a
  window), SPEC-046 (the `Nf = 2` interleave), SPEC-074 (one header parse per unit).
- SPEC-115 to SPEC-118 and PATCH-005 (PRs 427 to 449): this stage's earlier work.

### Facts the design probe measured (2026-12-03, `main` 9e059ab)

- **Today.** All six reshaped strips (R1 to R6; R3 is `DEC-047`'s own transpose) and all
  three reshaped tiles (T2, T3, E1) are refused with `LjpegPlaneShapeMismatch`. The two
  matching controls and X1 behave as the spec's table says. For tiles, the message
  still says "strip".
- **Adobe `dng_validate` 1.7.1**, local only: stage 1 places every equal-count frame
  in flat TIFF order, strips and tiles alike, and refuses X1 ("File format is
  invalid"). It also caught a restart bug in the first draft of the hand encoder, so
  the committed bytes are the corrected ones.
- **The prototype** (`spec-119-design-prototype.diff.txt`, one call site and one
  function) decodes R1 to R6 to the SDK's order through `unpack_into` and through
  `unpack_unit_into`, and leaves the tiles refused.
- **The tile mutant.** With the tile check also removed, E1 decodes `Ok` with the
  wrong samples (frame line `r` on plane row `r`). AC9 and M5 pin that.
- **The prototype's full suite** (corpus set, `--profile corpus --all-features`):
  1,156 passed, 4 failed, 1 ignored. The four failures are moved assertions 1 to 4,
  and nothing else. Every corpus checksum passed unchanged.
- **Corpus:** nine files carry SOF-3 raw planes (582 frames). Every frame matches its
  strip or tile; none is reshaped. No held output changes.
- **Notes folder** (outside the repo):
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`
  - `spec-119-design-handframes.py.txt`: the hand T.81 encoder and DNG wrapper;
  - `spec-119-design-fixtures-hex.txt`: every frame's bytes, to paste as literals;
  - `spec-119-design-readstage1.py.txt` and `spec-119-design-sdk.txt`: the SDK
    cross-check and its results;
  - `spec-119-design-probe.rs.txt` and `spec-119-design-repro-output.txt`: the probe
    and its output on `main`, the prototype and the tile mutant;
  - `spec-119-design-corpus-scan.py.txt` and `spec-119-design-corpus.txt`: the corpus
    walk;
  - `spec-119-design-prototype.diff.txt` and `spec-119-design-prototype-suite.txt`:
    the prototype and its suite run. The diff is a guide, not the answer: it has no
    docs, no tile error and no new variant;
  - `spec-119-design-findings.md`: the summary.

### Watch-outs found at design

- **The fixtures are the oracle's input.** Paste the hex from the notes as literal
  `[u8; N]` arrays. Wrap them with `tests/support/tiff.rs`'s strip and tile builders
  (check that the builder writes `BitsPerSample` 16 and `Compression` 7, and accepts
  several strips for R6). The expected plane is `1000 + 100 × row + col`, written as a
  formula with a comment, never a decoder output.
- **E1's samples are in TILE coordinates** (`1000 + 100 × r + c` for the 16 × 16
  tile), and the visible 6 × 4 corner of the plane is the expected output of the
  matching control. E1 itself is refused.
- **R6's units.** `units` gives one unit per Compression-7 strip; the third strip has
  one row and a 3 × 2 frame. Check that `unpack_unit_into` sizes it as 6 samples.
- **Order in the tile arm.** Shape check first; only on its failure compare counts to
  choose the variant. A clipped-size edge frame (a count mismatch) must stay
  `LjpegPlaneShapeMismatch`, or the existing `clipped_size_edge_frame_is_refused` moves,
  which is not on the list.
- **The red-proof's needle.** `tests/ljpeg_shape_binding.rs`'s staged-copy red-proof
  finds its guard by an exact source string. The strip guard moves to
  `check_strip_samples`; point the shape red-proof at the tile guard and use E1 (AC9).
  Keep the control-first structure.
- **The fuzz hook.** `__fuzz_ljpeg` returns `false` on a broken invariant. Its
  transpose arm becomes the AC7 pair; do not delete the `Ok implies same frame`
  check.

## Expected Deliverables

- Code and docs implementing SPEC-119's Acceptance Criteria, per the build prompt.
- `tests/ljpeg_reshaped_frames.rs`, red on `main` where the spec says, green after.
- The seven moved assertions, exactly as listed, and nothing else moved.
- Mutants M1 to M6 shown red.
- A PR against `main` from `fix/spec-119-reshaped-ljpeg-strips`, referencing this
  handoff, SPEC-119, STAGE-042, PROJ-006, DEC-100 and DEC-047.

## Out of Scope

- Supporting reshaped tiles, subsampled components, `Nf` above 2 or `SubTileBlockSize`.
- Any decoder inner loop, `Window`, or matching-frame decode change.
- Any other STAGE-042 finding, the release, and PROJ-007 or PROJ-008 files.
- `dng_validate` in any test or CI job.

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

- **Branch / PR:** `fix/spec-119-reshaped-ljpeg-strips`, https://github.com/jysf/irradiance/pull/451, cut from `origin/main` 4012a91.
- **Completed at:** 2026-12-03 (the system date; the spec records the maintainer's answers as 2026-12-04).
- **All acceptance criteria met?** Yes, AC1 to AC9.
  - **Red on `main`.** Pure `main` does not compile the new test file (`LjpegReshapedTileUnsupported` is missing): that is the recorded red for `reshaped_tile_display_says_unsupported` and AC5. With only the variant declared (no S1 to S3), the failures match the spec's notes:
    - R1 to R6 fail with `LjpegPlaneShapeMismatch` (R1 6x4 vs 12x2; R6 at strip 0, 12x1 vs 6x2), through both routes.
    - T2 gives `LjpegPlaneShapeMismatch`.
    - `shape_mismatch_display_names_both_shapes` fails on "strip or tile".
    - `tile_guard_red_proof`'s honest control fails.
    - Moved items 1, 2, 4 and 5 fail. Item 6 fails on the new count.
    - The controls (`a_sample_count_mismatch_is_still_refused`, `matching_frames_are_unchanged`) pass.
    - Evidence: `spec-119-build-red-on-main.txt` in the notes folder.
  - **Green after.**
  - **The seven moves, as listed.** Item 6 also moves the `Unsupported` bucket count from 29 to 30, which the new row implies.
  - **Mutants.** M1 to M6 are all red in scratch copies, with the unmutated control green first (`spec-119-build-mutants.py.txt`, `spec-119-build-mutants-output.txt`):
    - M1: the four R tests and moved items 1 and 2;
    - M2: the R tests and the matching controls;
    - M3: the R tests and the tile tests;
    - M4: `a_short_final_strip_may_be_reshaped` only;
    - M5 and M6: `a_reshaped_tile_is_refused_as_unsupported`, `tile_guard_red_proof` and `tile_frame_shape_is_bound_to_the_tile`.
    - None is equivalent.
  - **AC9.** The mutant probe output is exactly `1000 + 200 × r + c`: frame line r lands on plane row r.
  - **Gates.**
    - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`: 1,191 passed, 0 failed, 1 ignored. The corpus is 17/17, with no tier-B skip. Every pinned SOF-3 checksum passed unchanged (`corpus_comp7_files_still_bit_exact`, the Pixel tile checksums and every `plane_md5_matches_the_pinned_raw_checksum`). The optional SDK cross-checks skipped because their environment variables are unset.
    - `fmt-check`, `lint-ci`, `doc-check`, `lint-no-allow`, `wasm-check`, `validate`, `cost-audit` and `decisions-audit` are clean.
    - `just fuzz-ljpeg 600`: 13.9M runs, no crash; the 16 hand frames were added to the untracked ljpeg corpus.
    - `just fuzz-plane 600`: 15.2M runs, no crash.
  - `DEVELOP_VERSION` stays `"9"`.

### Cost self-report

- **Tokens (total):** 21,293,744 (a floor; see `handback.notes`).
- **Estimated USD:** 14.56
- **Duration (minutes):** about 75
- **Source of the number:** the session transcript, `61eefdc8-919a-4fea-9545-4eb64e5ccd30.jsonl`, deduplicated by `message.id`.

### Drift and new artifacts

- **New decisions emitted:** none. `DEC-100` is accepted (deciders now include jysf), and `decisions/INDEX.md` is regenerated.
- **Deviations from spec:**
  - The tests wrap the frames with the SPEC-057 test writer (`tests/support/dng_writer.rs`, a strips-and-tiles builder), not `tiff.rs`'s single-strip builder, because R6 has three strips and the T cases are tiles.
  - The staged-copy red-proof's E1 is built with `lj92_strip_components`, like the rest of `tests/ljpeg_shape_binding.rs`. The hand-encoded E1 bytes (identical to T2's) are exercised in `tests/ljpeg_reshaped_frames.rs`.
  - S3 is a small `check_tile_shape` wrapper around `check_strip_shape`, so the fuzz hook and the tile arm share it. `check_strip_shape`'s condition, the red-proof needle, is unchanged.
  - Two now-false doc comments were fixed beyond the D lines: `decode_parsed_into`'s doc in `src/ljpeg.rs`, and `LjpegPlaneShapeMismatch`'s field docs.
  - The verify handoff is not written here: the SPEC-118 build did not write one either.
- **Follow-up work identified:** none new. FU-1 (reshaped tile support) stays deferred.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. "Wrap them with `tests/support/tiff.rs`'s strip and tile builders" named a builder that has no multi-strip or tile form. `dng_writer.rs` was the right tool.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The `error_kind` per-bucket count could have been named in moved item 6.

3. **If you did this task again, what would you do differently?**
   — Run the red with only the new variant declared from the start. It is the only way to show per-test runtime reds when a test names a new `Error` variant.
