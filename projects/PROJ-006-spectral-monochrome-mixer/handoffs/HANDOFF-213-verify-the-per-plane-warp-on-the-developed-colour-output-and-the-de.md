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
  id: HANDOFF-213
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-11-28
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-100

project:
  id: PROJ-006
  stage: STAGE-034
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
  tokens_total: 22710169           # REAL combined count — what cost-audit reads
  estimated_usd: 15.53             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 59
  branch: verify/spec-100-developed-warp
  pr: null
  completed_at: 2026-11-28         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured just before the commit over transcript 2180f04f-c3e0-4e75-86ae-23ce4c1454d3.jsonl (99 unique message.ids, all claude-opus-5-5, no subagents): input 197 + cache-creation 272,990 (all 1-hour) + cache-read 22,372,342 + output 64,640, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, PR and CI wait come after."
  synced_at: 2026-11-28
---

# HANDOFF-213: The per-plane warp on the developed colour output and the developed mix

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-100` to a
cold `claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the
build in PR 377 (`feat/spec-100-developed-warp`, tip `7f9f802`, HANDOFF-212's handback).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-034-leica-colour-bodies-reach-the-colour-path.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-100-the-per-plane-warp-on-the-developed-colour-output-and-the-de.md`, judged as designed (PR 376).
- **Build handback:** `HANDOFF-212` (28 mutants, three claimed equivalent, three deviations, timing).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-088` (proposed): the one rule, the colour develop (DNG order, mandatory only, no options, threaded fallback), the developed mix (`W` whatever the flags, the CA ring per strip, no allocation), scratch, refusals and order, versions, amendments.
- `DEC-087` (the CA step), `DEC-084` (rule 1, the oracle), `DEC-086` item 6 (replaced), `DEC-059`, `DEC-060` §2, `DEC-044`, `DEC-024`, `DEC-058` §5.

### Constraints that apply

- `no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `test-before-implementation`, `provenance-recorded-per-algorithm`.

### Prior related work

- `HANDOFF-212`, PR 377 (build); PR 376 (design); `HANDOFF-211`, PR 374 (SPEC-099 verify).

## Expected Deliverables

### The verify contract

You are **not** the agent that implemented this. Review it cold.

- Every AC and DEC-088 item with evidence; the corpus swept main against the branch; the 21 digests, the `dng_validate -3` bounds and the mutants re-run.
- Judge the three claimed-equivalent survivors; look for fixture gaps; rule on the deviations; measure the Q3.
- Tests and docs only on the verify branch.
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any production `src/` change; optimisation; the follow-ups (a ring for the colour camera buffer, threading the warped gather).
- `N = 2` and `N ≥ 4` refused as malformed on the mix: settled by the maintainer.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `verify/spec-100-developed-warp`, stacked on PR 377 (base `feat/spec-100-developed-warp`); the PR is linked in its own description. Tests and docs only: `tests/colour_warp.rs`, `tests/developed_mix.rs`, a stale module-doc line in `tests/leica_colour.rs`, one CHANGELOG sentence.
- **Completed at:** 2026-11-28
- **All acceptance criteria met?** yes.
- **For `verify`:** ✅ APPROVED at `7f9f802` (the code, unchanged). Four oracle gaps found and closed by tests on this branch; no code bug.

**Evidence by AC and DEC-088 item** (judged against the spec as designed):
- AC1 / item 7: `DevelopPath::Colour` and `MonoMix` now take `Applied::First` for list 3; `FirstSinglePlane` is gone; the stage primitives still take `Nothing`. The unit tests cover `N` 1, 2 and 3 and a second mandatory warp (also behind an optional one).
- Item 2, the colour order: read in `develop_color_warped`. The fused traversal emits the camera triple through `CaDelay` (when the step runs) into a `3·A` camera buffer via `ActiveWindow`. The gather walks `for_each_out_pixel`'s order through `crop_source_coords` plus the crop origin, and makes one `source_coord` call per pixel and one `bilinear_sample_with` per plane (`warp_sample3`, the same two functions `apply_warp_into` calls). An identity `W` copies, and the matrix is applied last by the entry's own store. So the CA step comes first, then `W` on the camera planes before the matrix, then the crop and orientation. AC3 ties this to the public composition at every sample under all 8 orientations and now four geometry variants.
- Item 2, mandatory only: `resolve_colour_warp` returns `None` unless `first_warp_is_mandatory` is `Some(true)`, which reads the framing only, so an optional malformed warp is skipped unread. AC2 covers this, and the sweep shows the Pixels unchanged.
- Item 2, threads: both threaded forms fall back to the single-thread entry when `colour_warp_applies`. AC8 covers 1, 2, 3 and 8 threads, and the sweep shows the threaded form at 4 threads (`u16`) and at 3 (`f32`) equal to the single-thread digest on all three files.
- Item 3, the mix: `develop_warp` under the mix is `sensor_geometry_warp(..).consumer().lerp(alpha)` whatever the flags, with the identity dropped. `warp_alpha` lerps `W` only, and the CA shift is resolved independently in `developed_mix_row`, so it is unaffected at `warp_alpha = 0`. `Framing` reaches the mix unchanged: AC4's grid covers both framings, `apply_orientation` both ways and `warp_alpha` 0, ½ and 1, plus the new verify strip test.
- Item 3, `N = 2` and `N ≥ 4`: `parse_warp_planes_params` refuses them as `MalformedOpcodeParams { id: 1, .. }` (AC6 on both mix entries and `scratch_len`).
- Item 4, scratch: `mix_strip_work_len(w, h, H)` is `w·(min(h, S + 2H + 7) + 8)` and `R` is `3·(2H + 2)·w`. The layout is `[0, T_H) [T_H, T_H + R)` without a warp, and `A1 [0, A)`, then the work and the ring, with `A2` reusing `[A, 2A)` with one. The scratch form allocates nothing: the `ChromaticShift` tables are now `[f64; 4097]` and `CaDelay` borrows its ring. AC5's allocation counts are 0 and 1.
- Item 5, the refusal order: on the colour develop the code order is: required processing, the buffers (source length, geometry, `dst`), the levels, the `GainMap`s, `OpcodeList1`, then `resolve_colour_warp` (CFA, per-plane parse, tangential scan, fold, `W`'s `kt`), then the calibration. The new verify tests now pin the ranks before the CFA and the scan's order. The mix matches item 5 (but see FU-1).
- Item 6: `DEVELOP_VERSION` "8" and `MONO_MIX_VERSION` "1"; the bump mutants are red.
- Item 7 amendments: the dated lines are present in DEC-084 items 1, 3, 6 and 7, DEC-086 item 6 and DEC-087 item 6, and they match the code.
- AC10: see the corpus sweep below; SPEC-099's sensor-geometry and mono pins are unchanged on every file.

**Corpus sweep (main against this branch):** I built a sweep binary against `origin/main` and against the branch. It ran 16 DNGs through 14 entries each: the four colour entries (threaded at 4 and 3), `srgb_linear_plane_into`, `mono_mix_plane_into`, `develop_into`, and the mix under five options. Only the Q2, Q3 and SL3 change (refusal to output), and their 21 outputs equal the 21 pre-registered digests. The three Q2 Monochrom files change only their colour-entry refusal, from `UnsupportedRequiredOpcode { list: 3, id: 1 }` to `NotAColorFilterArray`. That follows from the warp now being applied; it is now named in the CHANGELOG. Every other line, the Pixels' optional `N = 1` included, is byte-identical.

**Pre-registered checks, re-run here:**
- `just test` with the corpus: 63 binaries, 1,054 passed, 0 failed, 1 ignored (on the build as received; AC7 3/3 files).
- I regenerated the SDK references with `scripts/sdk-stage3.sh` in this session's scratchpad. All six TIFFs are byte-identical to the build's. AC9 then reproduced the design's table exactly:
  - colour red/blue: Q2 0.042/0.022, Q3 0.018/0.016, SL3 0.032/0.036;
  - green: 0.000;
  - smallest without the CA step: 0.406;
  - mix: 0.056/0.012/0.010.
- Red-proof watched failing: with the CA step dropped from the oracle's triple, AC9 fails (`Q2 red patch (-0.85, -0.85): 0.675 px > 0.1`).

**Mutants:**
- The build's 28 re-run with its harness, my new tests included: 25 red, the same 3 survive.
- My own 17 (V1 to V17): all red. Four of them survived the build's tests and are killed only by the new verify tests: V1 and V1b (the per-plane checks before the levels, `GainMap`s and `OpcodeList1`, on each entry), V16 (the fold before the tangential scan) and V17 (the scan from the last set).
- The other thirteen were red on the build's tests: no flush (colour or mix strip), the halo rows kept, the top or bottom halo dropped, `scratch_len` with `H + 1`, the identity `W` not dropped on the mix, crop origins swapped, the `f32` store via `u16`, `T_H` with `H` not `2H`, the shift dropped on the develop, the CFA check removed, the scan of the first set only.

**The three claimed-equivalent survivors, judged equivalent:**
- **Identity `W` resampled instead of copied.** For `kr = [1, 0, 0, 0]` `source_coord` gives `f = 1` exactly, so the source is `cx + (fx − cx)`, within an ulp of `fx`. The bilinear weight on the neighbour is then below 1e‑12, and `v·(1 − ε) + v'·ε` cannot cross a half-up rounding boundary. So it is the same `u16`, and no test can see it.
- **Strip halo `H − 1`.** `B` bounds `|sy − y|` rigorously (`|k − 1|·|fy − cy| ≤ m·reach·√σ_(j+1)`). So every read with a non-zero weight lies within `⌈B⌉ = H − 1` rows, and the mutant's band still holds them. A read at `y + ⌈B⌉ + 1` can only carry weight 0 (integer `B`), times a stale ring value.
  - Also run at tier B (the Q3's and SL3's twelve strip edges at `H = 3`): all digests are unchanged under the mutant.
- **One delay across strips.** The rows re-pushed in each strip's top halo are the band traversal's output-invariant values (DEC-044), so they overwrite the ring with identical samples, and `next` only advances. Also run at tier B: digests unchanged.

**Oracle gaps found and closed (tests on this branch):**
1. `ac6_colour_per_plane_refusals_rank_after_the_earlier_checks` (`tests/colour_warp.rs`). For each per-plane fault (`N = 2`, blue's `kt`, a folding green, `N = 1` with `kt`), each earlier-rank fault gives exactly the no-list-3 error on all four entries with nothing written. The earlier faults: the source length, the geometry, the levels, a malformed mandatory `FixBadPixelsConstant`, and no CFA. The build's AC6 checked only the CFA rank, so moving the per-plane checks ahead of the levels and `OpcodeList1` survived (V1, V1b).
2. `ac6_colour_tangential_scan_is_first_in_plane_order_and_beats_the_fold`. It covers red and blue `kt` (red's is reported), blue's `kt` with a folding green, and a folding green with its own `kt` (the `kt` wins). The scan's direction and its place before the fold were untested (V16, V17).
3. A `Skewed` geometry variant in `tests/colour_warp.rs` (`ActiveArea` top 1, left 3, bottom 37, right 45, a `DefaultCrop` (2, 1) 38×33). The only `ActiveArea` variant had equal (2, 2) offsets, so a `left`/`top` swap or an odd-phase slip in the gather could hide. It runs through AC3's 8 orientations and AC8's thread counts.
4. `ac4_ca_strips_tile_with_an_offset_frame_and_orientation_8` (`tests/developed_mix.rs`). This is the 8 × 1100 strip-edge scene with an `ActiveArea` and a `DefaultCrop` on odd rows and Orientation 8, under six option sets (both framings, `warp_alpha` 0, ½ and 1, `apply_orientation` false). It also kills V6, alongside AC4.

**Deviations, judged:**
- `clippy::large_enum_variant` allowed on `Stage`: accepted. Boxing the 64 KB tables would allocate in the scratch form, which `DEC-060` §2 forbids.
- F10 inserted by rank and the ranked table renumbered (102 and 88 pairs): accepted.
- `scratch_len` reads no tangential term: accepted, as DEC-088 item 5 is written.
- `tests/plane_warp.rs`'s SPEC-099 AC6 tail rewritten: accepted.
- The diff's file list (5 `src`, 9 test files incl. one support file, CHANGELOG, the ledger, the spec, HANDOFF-212) is within the spec's Outputs; no unlisted change.

**Other gates:** `just fuzz-develop 180` (6,710,370 runs) and `just fuzz-opcode 120` (2,951,784 runs), no crash; provenance row present (class 1, DNG stage order); no new dependency.

**Performance (release, Q3, single thread, best of 3, `/usr/bin/time -l`):** `develop_color_into` 4.44 s, peak RSS 1.06 GB; the default developed mix 3.44 s, 0.58 GB (build: 4.21 s / 1.06 GB, 3.37 s / 0.58 GB). Memory is as designed (green plane + `3·A` camera buffer + output); not optimised.

### Cost self-report

- **Tokens (total):** 22,710,169 (a floor measured before the commit; input 197, cache creation 272,990, all 1-hour, cache read 22,372,342, output 64,640; 99 messages, all claude-opus-5-5, no subagents)
- **Estimated USD:** 15.53 (5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x)
- **Duration (minutes):** 59 (the transcript's first-to-last timestamp at measurement)
- **Source of the number:** this session's transcript (`2180f04f-c3e0-4e75-86ae-23ce4c1454d3.jsonl`), per `docs/cost-tracking.md` "Measuring a cycle".

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the code.
- **Follow-up work identified:**
  - **FU-1 (follow-up, doc, for the ship).** Under the mix, `develop_warp` reads `CFAPlaneColor` at the `OpcodeList3` rank for `N = 3` (`describe_warp_planes`). So `UnsupportedCfaPlaneColor` there outranks a coexisting unsupported CFA pattern or layout, which the CFA rank would report first. DEC-088 item 5 lists this read for `scratch_len` but not for the develop. It is observable only with two CFA faults at once; one line in item 5 at ship, or an explicit choice to move it.
  - **FU-2 (informational).** On a hostile file whose `B` is near the `ActiveArea` height, `H` caps at the height and every strip develops the whole plane (about `h / 512` times the work). Bounded, no panic; noted only.
  - The build's two follow-ups stand (a ring for the colour camera buffer; threading the warped gather).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. AC6 named the refusal order in full but asked only for the CFA and calibration neighbours to be tested, which is where the gap sat.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. DEC-088 item 5 could name the mix's `CFAPlaneColor` read at the `OpcodeList3` rank (FU-1).

3. **If you did this task again, what would you do differently?**
   — Write the order mutants against every earlier rank, not only the adjacent ones, before reading the tests; that found the gap fastest.
