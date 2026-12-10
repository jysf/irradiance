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
  id: HANDOFF-259
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-09
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-010

project:
  id: PROJ-006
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
  status: completed
  agent: claude-sonnet-5-5
  verdict: punch-list
  basis: transcript
  tokens_total: 6940743
  estimated_usd: 5.08
  duration_minutes: 90
  branch: claude/dazzling-borg-1af40f
  pr: 512
  completed_at: 2026-12-09
  notes: "FLOOR, measured before the handback commit, the push and the PR, from transcript 45d91a40-ce23-4cb5-b8d9-b00fcf50e79f.jsonl: 47 unique message.ids with the largest output_tokens each, all claude-sonnet-5-5, no subagents: input 96 + cache-creation 127,221 + cache-read 6,797,023 + output 16,403. The USD figure uses the Opus-class rates in docs/cost-tracking.md (5 and 25 per million, 1-hour writes 2x, reads 0.1x) because that file lists no Sonnet rate, so treat it as an upper estimate. Punch list at 2d5c41a: P-1 blocking (doc-check red), P-2 to P-4 low."
  synced_at: 2026-12-09

---

# HANDOFF-259: verify PATCH-010 review fixes (scratch sizing, radial warp planning, lossless-JPEG scan selectors, irr ifd layer 0)

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `PATCH-010` to `claude-sonnet-5-5`
(acting as `verifier`) for the **`verify`** cycle. The verifier did not write
the patch. Reviewed cold at `2d5c41a` (PR 510).

## Handback

### Verdict: PUNCH LIST (one blocking item, three low)

The four fixes are real and each reproduces red then green. One gate the patch
did not run is red on the PR itself, so it cannot merge as is.

- **P-1 (blocking): `just doc-check` fails, and so do the two CI docs jobs.**
  The patch put `#[cfg(test)]` on `warp_framed_into`, but five doc comments
  still link to it with an intra-doc link (src/develop.rs lines 2517, 2620,
  2746, 2888, 2987). rustdoc with warnings denied reports five unresolved
  links. On the PR, `rust / docs (rustdoc -D warnings)` and `rust / docs
  red-proof` are both failing (run 48379381904). Fix: plain backticks instead
  of links, or drop the `cfg(test)`. Nothing else is red on the PR.
- **P-2 (low): the radial refusal now precedes errors of the earlier passes.**
  Under a mandatory tangential warp the refusal is reported before anything the
  normalization or bad-pixel pass could report. That is the intent of finding 2
  and the scratch-length error still wins (tested), but PATCH-010's text does
  not say the order of the radial refusal against the pass errors moved.
- **P-3 (low): `warp_framed_planned` treats `None` as "no warp" and returns Ok
  without writing `dst`.** Unreachable today because `prepare_radial` returns
  `Some` exactly when the plan holds a warp, but a future caller breaking that
  would silently skip the warp. A debug assertion or an error would make the
  invariant visible.
- **P-4 (low): the irr layer-0 tests share one wording change.** Reverting
  `src/bin/irr.rs` to the old arithmetic fails all five tests, but the byte-
  aligned, compressed and tiled ones would also fail from the new text alone,
  so only the padded and wrong-strip tests prove the arithmetic.

### Per-finding evidence (mutation: revert only the fix, keep the new tests)

1. **Scratch sizing.** Removing the `isize::MAX / 2` cap in `scratch_samples`
   fails `mono_scratch_len_refuses_what_vec_cannot_allocate`,
   `mix_scratch_len_refuses_what_vec_cannot_allocate`,
   `scratch_samples_edge_is_the_vec_capacity_limit` (lib) and
   `scratch_len_on_a_hostile_header_is_checked` (tests/develop_scratch.rs);
   restored: all pass. The edge tests build no array. The 32-bit test
   `scratch_samples_edge_on_32_bit` is compiled only on a 32-bit target and was
   not executed here (the wasm32 job compiles the library only); the
   64-bit `scratch_samples_edge_is_the_vec_capacity_limit` pins the same
   formula from `isize::MAX` of the host width. Behaviour change worth knowing:
   `scratch_len` now returns the typed error where a 64-bit target used to
   return Ok for `u32::MAX` squared samples; documented and tested.
2. **Radial planning.** Swapping `prepare_radial` for the old late planning
   (plan inside the pass) fails `mono_radial_refusal_precedes_the_first_pass`
   with the sentinel scratch overwritten by the normalization (`4000` where
   `0xBEEF` stood), threads 1; restored: passes. The test's control writes the
   scratch, so the sentinel check can fail. The developed-mix path shares
   `prepare_radial`; its own tangential refusal at the row step is unchanged.
3. **Scan selectors.** Disabling the unknown/duplicate check fails the unknown
   and repeated tests; disabling the order check fails
   `scan_listing_components_out_of_frame_order_is_refused_not_swapped`;
   accepting any selector fails the unknown-selector test; the valid
   two-component frame with ids 0/1, 1/2 and 7/200 passes under every mutation
   and when restored (57 ljpeg tests ok). Valid shared-Huffman streams and the
   corpus camera digests are unchanged (full corpus run green).
4. **irr ifd layer 0.** Checking out the pre-patch `src/bin/irr.rs` fails all
   five tests in `tests/irr_ifd_layer0.rs` (see P-4); restored: all pass.

### Gates

- `just test` without corpus: green, 78 test binaries ok.
- `IRRADIANCE_CORPUS_DIR=.../images just test`: 17/17 fixtures present, local
  pins merged, exiftool and dnglab on PATH, nothing tier-B skipped. First run
  failed once in `develop_threaded_alloc` (6 allocations, 90,119 bytes against
  1 and 89,792 at one thread); that file is not in the patch, passed alone 3 of
  3, passed in a full rerun, and passed in PR CI. Judged flaky under load, the
  global allocation counter picking up other threads, not a failure of the
  patch. Not proved against origin/main.
- Skips named: `$IRRADIANCE_SDK_STAGE2_DIR`, `$IRRADIANCE_SDK_COLOUR_DIR`,
  `$IRRADIANCE_SDK_STAGE3_DIR` and `$IRRADIANCE_DNG_VALIDATE` unset, so the four
  SDK and dng_validate cross-checks skipped.
- `just lint-ci`, `just msrv`, `just wasm-check`, `just deny`,
  `just decisions-index` (working tree stayed clean): green.
  `just doc-check`: **red** (P-1).
- DEC-051: only the count paragraph changed (87 variants, Unsupported 31,
  Corrupt 35). Justified: two new error variants, matching
  `tests/error_kind.rs`. The decisions index needed no change.
- No smuggled output change: `DEVELOP_VERSION` and every determinism hash are
  untouched, the only non-test behaviour change is the new typed refusals, and
  the public API change is two `Error` variants on a `#[non_exhaustive]` enum.
- Other call sites: the other `vec![0u16; n]` allocations in the library are
  sized from already-validated plane lengths; none found with the same flaw.

### Cost self-report

- **Tokens (total):** 6,940,743 (floor, before the handback commit)
- **Estimated USD:** 5.08 (Opus-class rates, upper estimate)
- **Duration (minutes):** 90
- **Source of the number:** session transcript, see the front matter notes

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none beyond the P items above.
- **Follow-up work identified:** none beyond the punch list.

### Reflection

1. **What was unclear?** The patch lists its own red evidence but never names
   `just doc-check` among the gates it ran.
2. **Constraint or decision missing?** None.
3. **Do differently?** Run the full CI gate list first; the red one was
   knowable from the PR checks in a minute.
