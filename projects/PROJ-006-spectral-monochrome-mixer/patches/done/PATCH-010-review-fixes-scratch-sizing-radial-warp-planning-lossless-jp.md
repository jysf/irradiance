---
# A PATCH is a lightweight fix to ALREADY-SHIPPED behavior (a bug or UX
# papercut) that adds NO new feature/command and doesn't warrant a full
# spec + stage. See AGENTS.md "Patch lane" and docs/decisions/DEC-003.
#
# Collapsed cycle: patch -> verify -> ship (design+build fused into one
# test-first pass; the INDEPENDENT verify is KEPT). It uses the same task.*
# schema as a spec, so `just validate`, `just cost-audit`, and `just status`
# treat a patch as first-class.

task:
  id: PATCH-010
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: ship  # patch | verify | ship  (collapsed from a spec's 5)
  blocked: false
  priority: medium
  complexity: S                    # S | M  (an L fix is probably a spec, not a patch)

project:
  id: PROJ-006
  # No `stage:` — a patch attaches to the PROJECT, not a stage.
repo:
  id: irradiance

agents:
  implementer: claude-opus-5  # the patch pass (tier_map.build; DEC-005)
  verifier: claude-opus-5        # independent verify — KEPT (tier_map.verify; a separate session/agent)
  created_at: 2026-12-09

references:
  decisions: []                    # add a DEC only when there's a real decision

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions:
    - cycle: patch
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 9873886
      estimated_usd: null
      duration_minutes: 225
      recorded_at: 2026-12-09
      notes: "FLOOR from transcript fa39e47b-78b3-491f-8791-7446616b9d11.jsonl (one build session for both patches, 136 unique message.ids with the largest output_tokens each, all claude-sonnet-5-5), split at the PATCH-011 commit f95ae28 (2026-12-09T18:37:49Z): messages from that commit on, 45 of them: findings 1, 2, 3 and 6 (2d5c41a), the full corpus run, PR 510, and the fix-up of the punch list (6f92e2f). The split is by time, so it is approximate; estimated_usd is null because no per-model rate is recorded for this model."
    - cycle: verify
      handoff: HANDOFF-259
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 6940743
      estimated_usd: 5.08
      duration_minutes: 90
      recorded_at: 2026-12-09
      notes: "FLOOR, measured before the handback commit, the push and the PR, from transcript 45d91a40-ce23-4cb5-b8d9-b00fcf50e79f.jsonl: 47 unique message.ids with the largest output_tokens each, all claude-sonnet-5-5, no subagents: input 96 + cache-creation 127,221 + cache-read 6,797,023 + output 16,403. The USD figure uses the Opus-class rates in docs/cost-tracking.md (5 and 25 per million, 1-hour writes 2x, reads 0.1x) because that file lists no Sonnet rate, so treat it as an upper estimate. Punch list at 2d5c41a: P-1 blocking (doc-check red), P-2 to P-4 low."
    - cycle: verify
      handoff: HANDOFF-260
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 2643091
      estimated_usd: 2.26
      duration_minutes: 45
      recorded_at: 2026-12-09
      notes: "FLOOR, measured before the handback commit, the push and the PR, from transcript f0da56f7-28e5-4064-9f8a-5ca531ef52a3.jsonl: 22 unique message.ids with the largest output_tokens each, all claude-sonnet-5-5, no subagents: input 44 + cache-creation 77,234 + cache-read 2,557,402 + output 8,411. USD uses the Opus-class rates in docs/cost-tracking.md (5 and 25 per million, 1-hour writes 2x, reads 0.1x) because that file lists no Sonnet rate, so it is an upper estimate. Re-verify at 6f92e2f of PR 510."
    - cycle: ship
      agent: claude-sonnet-5-5
      interface: other
      basis: estimate
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-10
      notes: "Ship in the PROJ-006 orchestrator session: the verify costs synced by handback-sync, HANDOFF-259 restored to main from the closed PR 512, the patch-cycle sessions recorded, CHANGELOG Fixed entries, both patches archived. Main-loop work with no separate transcript, so null with this note."
  totals:
    tokens_total: 19457720
    estimated_usd: 7.34
    session_count: 4
---

# PATCH-010: review fixes: scratch sizing, radial warp planning, lossless-JPEG scan selectors, irr ifd layer 0

## Problem

Four findings of the irradiance code review of `7f0b584..bdeb9d0 -- src` (the
other two are PATCH-011's tooling). None changes a decoded pixel of a valid
file, so this is a patch, not a spec.

1. **Scratch sizing.** `mix_needed_scratch` and `needed_scratch` only checked
   the sample count against `usize`. `vec![0u16; n]` also needs `n * 2 <=
   isize::MAX`, so a length of 2^62 passed the sizing API and then panicked in
   the allocating develop (capacity overflow).
2. **Radial warp refusal came too late.** Under the mono `StandardCrop`, a
   mandatory warp with tangential terms was refused by `warp_framed_into`,
   after the normalization workers had written the scratch.
   The refusal now comes after the scratch-length error and before any pass,
   so under a mandatory tangential warp it is reported ahead of anything the
   normalization or bad-pixel pass could report (the verify's P-2).
3. **Scan selectors.** The SOF parser dropped the component identifiers and
   the SOS parser dropped the selectors, so an unknown, repeated or reordered
   selector decoded silently (a reordered one with its columns swapped).
4. **`irr ifd` layer 0.** The line compared the whole plane's unpadded bit
   count with the first strip's bytes, printing "differs" for every padded or
   multi-strip plane that decodes (the held Pentax K-3 III DNG).

## Fix

1. One conversion, `scratch_samples`, with `MAX_SCRATCH_SAMPLES = isize::MAX /
   2`; both sizing functions return it, so `scratch_len`, the caller-scratch
   check and the allocating develop agree and refuse with
   `DevelopScratchWrongLength` before any allocation.
2. `prepare_radial` plans the framed warp once in `develop_core`, after the
   scratch-length check and before the allocation and the first pass;
   `run_passes` and `run_mix_passes` hand the plan to `warp_framed_planned`.
   `warp_framed_into` stays (test-only) as plan-then-run. The developed mix
   already refuses tangential terms of `W` at its row step (before the scratch
   check); it shares the same planning call.
3. `parse_headers` keeps the frame's `Ci` and checks the scan's `Cs`: unknown
   or repeated is the new `Error::LjpegInvalidScanComponent` (Corrupt); a scan
   in another order than the frame is the new
   `Error::LjpegUnsupportedScanComponentOrder` (Unsupported), refused rather
   than mapped, since the interleave has no defined meaning there. DEC-051
   records both. `Error` is `#[non_exhaustive]`, so this is additive.
4. `irr ifd` asks `plane::validate` (padded rows, every strip, a short final
   strip) and prints "not applicable" for compressed and tiled planes.

## Failing Tests

Each fails on the unfixed tree for the stated reason (evidence in the PR):

- `develop::tests::mono_scratch_len_refuses_what_vec_cannot_allocate`,
  `mix_scratch_len_refuses_what_vec_cannot_allocate`,
  `scratch_samples_edge_is_the_vec_capacity_limit`, and (32-bit only)
  `scratch_samples_edge_on_32_bit`.
- `develop::tests::mono_radial_refusal_precedes_the_first_pass` (a sentinel
  scratch is untouched; threads 1, 2, 3; a control writes it) and
  `scratch_length_error_still_precedes_the_radial_refusal`.
- `ljpeg::tests::valid_two_component_frame_with_other_ids_decodes_in_frame_order`,
  `scan_selector_naming_no_frame_component_is_refused`,
  `scan_selector_repeated_is_refused`,
  `scan_listing_components_out_of_frame_order_is_refused_not_swapped`;
  `tests/error_kind.rs` for the two variants.
- `tests/irr_ifd_layer0.rs`: padded multi-strip closes, a wrong later strip
  differs, byte-aligned planes close, compressed and tiled are not applicable.

## Verification (independent — KEPT)

Run in a SEPARATE session/agent from the patch pass. This is the one discipline
the framework retrospective proved catches real defects; it is non-negotiable
for a patch.

- Run the project's full gate suite (tests, lint/format, and any security/
  dependency gates the repo defines).
- Confirm the failing tests now pass and no existing test regressed.
- Output: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

**Verdict:** first verify HANDOFF-259 (head 2d5c41a): PUNCH LIST, one blocking item (P-1, `just doc-check` red: five intra-doc links to the test-only `warp_framed_into`) and three low items (P-2 to P-4). Fix-up 6f92e2f. Re-verify HANDOFF-260: ✅ APPROVED at 6f92e2f, all 28 CI checks green; the four fixes each fail when reverted and pass when restored.

## Patch Completion

- **Branch / PR:** claude/youthful-bartik-d04e6e, PR 510 (merged); verify PRs 512 (closed, superseded) and 513
- **Fix summary:** Four code-review findings: one scratch-sample conversion shared by the sizing and allocating APIs (refused before any allocation); the radial warp planned once before the first pass; the lossless-JPEG scan selectors validated against the frame, with two new typed errors; the `irr ifd` layer-0 line now uses the library strip arithmetic.
- **New decision emitted:** `DEC-051` amended for the two new error variants (a three-way classification entry, no new DEC).
- **Reflection (1 line):** Write the failing test for the one-line boundary first and in the same commit as the sizing fix: three of the four findings were boundary cases the review found by reading, not by running.
- **Defect-catch-stage:** `verify` (a code review of the 0.3.0 release range caught it; the library shipped it)

## Ship

- Add a CHANGELOG entry under `[Unreleased] → Fixed`.
- Append cost sessions (patch + verify metered; ship null-with-note), then
  compute `cost.totals`. `just handback-sync PATCH-NNN` transcribes the verify
  handoff's handback into `cost.sessions` and recomputes the totals;
  `just cost-audit` fails if the totals are not the sum of the sessions.
- `just advance-cycle PATCH-NNN ship`, then `just archive-patch PATCH-NNN`.
- **No stage bookkeeping** — a patch attaches to the project, not a stage.
