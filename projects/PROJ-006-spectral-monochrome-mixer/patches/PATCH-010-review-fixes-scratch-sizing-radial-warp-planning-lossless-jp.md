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
  cycle: patch                     # patch | verify | ship  (collapsed from a spec's 5)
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
  sessions: []
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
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

## Patch Completion

*Filled at the end of the patch pass, before verify.*

- **Branch / PR:**
- **Fix summary:** <one or two lines>
- **New decision emitted:** `DEC-NNN` (only if a real decision was made)
- **Reflection (1 line):** what would make this class of fix faster next time?
- **Defect-catch-stage:** where the bug this patch fixes was caught —
  `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) —
  one word, for the cross-project defect-escape distribution. (A patch usually
  fixes an `escaped` defect; that's the signal a behavioral pre-flight was missed.)

## Ship

- Add a CHANGELOG entry under `[Unreleased] → Fixed`.
- Append cost sessions (patch + verify metered; ship null-with-note), then
  compute `cost.totals`. `just handback-sync PATCH-NNN` transcribes the verify
  handoff's handback into `cost.sessions` and recomputes the totals;
  `just cost-audit` fails if the totals are not the sum of the sessions.
- `just advance-cycle PATCH-NNN ship`, then `just archive-patch PATCH-NNN`.
- **No stage bookkeeping** — a patch attaches to the project, not a stage.
