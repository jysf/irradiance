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
  id: HANDOFF-223
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-30
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-111

project:
  id: PROJ-006
  stage: STAGE-041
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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 23377310               # REAL combined count — what cost-audit reads
  estimated_usd: 15.95              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 85
  branch: feat/spec-111-green-ring
  pr: null
  completed_at: 2026-11-30               # YYYY-MM-DD
  notes: "FLOOR measured live before the PR over transcript c3eac9a9-bf0d-423e-b2eb-9a6de79d2bd8.jsonl (110 unique message.ids, all claude-opus-5-5, no subagents): input 220 + cache-creation 234,984 (all 1-hour) + cache-read 23,059,509 + output 82,597, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI watch are not counted; the ship re-sums."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-223: Move every other colour caller onto the four-row green ring

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-111` to `claude-opus-5` (acting as
implementer) for the **build** cycle. Every colour caller keeps its finalised green in
`DEC-093`'s four-row ring instead of a `w·h` plane or a band's green rows (`DEC-094`), every
output byte unchanged. The developed mix's `scratch_len` shrinks to `T + R` with
`T = w·(min(h, 4) + 8)`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-111-move-every-other-colour-caller-onto-the-four-row-green-ring.md`
  (the caller list, "Interaction with the CA step", "Time, probed", the acceptance criteria,
  the failing tests, the rule-clause map, the mutants and the moved assertions are the
  contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe** (outside the repo, notes folder
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`):
  `spec-111-design-findings.md`; `spec-111-design-prototype.diff.txt` (part 1, the plain
  ring the design chose; part 2, the hoisted form it measured and did not choose; both
  against `main` `5be4531`, not lint-clean); `spec-111-design-sweep.rs.txt` (the corpus
  sweep binary, an example file); `spec-111-design-rounds.sh.txt` (the alternating rounds);
  `spec-111-design-rounds-output.txt`.

### Decisions that apply

- `DEC-094` (proposed by this design) — the rule: the ring for every caller, `min(h, 4)`
  rows, the mix's new `T`, the plane as a test oracle. Accepted at ship, with amendment lines
  in `DEC-093`, `DEC-042`, `DEC-084` item 6 and `DEC-088` item 4.
- `DEC-093` — the ring and the `GreenRows` type parameter; why four rows.
- `DEC-042` — the fused kernel: green row `y + 1` is final before row `y` is emitted.
- `DEC-044` — bands and their invariance in `threads`; the `_rows_` forms tile.
- `DEC-060` §2 — `scratch_len` is exact; the scratch form allocates nothing.
- `DEC-087` item 4, `DEC-088` items 3 and 4 — the CA delay ring (untouched) and the mix's
  scratch formula (amended).
- `DEC-091` — the measurement; AC8 is against named baseline rows.
- `DEC-009` — the panic-free lints.

### Constraints that apply

- `no-panics-on-untrusted-input` — the ring's work sizes and slicing must stay total for
  any width and height (including `h < 4` and zero).
- `oracle-must-be-shown-red` — each of the five mutants red, with the failing test named.
- `no-new-top-level-deps-without-decision`, `#![forbid(unsafe_code)]` — none.

### Prior related work

- SPEC-109 (PRs 397 to 400) — the ring, `develop_rows_banded_ring_in`,
  `green_ring_traversal_equals_the_plane`, `tests/colour_ring_alloc.rs`.
- SPEC-110 (PRs 401 to 405) — the CA step's speed-up; its verify's lesson that one sweep
  cannot judge a thin ceiling.
- SPEC-093 and SPEC-100 — the developed mix's strips and scratch formula.
- SPEC-107 — `just perf-bench` and the baseline.

### Facts the design probe measured (2026-11-30, this machine)

Mac16,8, M4 Pro, release, scratch worktrees of `main` `5be4531`; load 2 to 6 from Safari,
WindowServer and other apps.

- **Plain ring, full `perf-bench`** (547 s): exit 0 against the baseline, every digest
  equal. Peaks: about −121 MB on every 60 MP `srgb_plane_*` and `mix_plane` row and the
  M11's four `colour_*` rows, −95 MB on the Q2, −23 MB on the Pixel, −10 MB on the M11
  `developed_mix` rows; the warped `colour_*` and the warped `developed_mix` rows unchanged.
- **Plain ring, five alternating rounds** (median of the per-child best of 5, branch over
  main): Q3 `srgb_plane_u16` 1.001, `srgb_plane_f32` 1.016, `mix_plane` 1.006,
  `developed_mix` 1.003, scratch form 1.004; M11 `colour_u16` 0.992, threaded 0.990,
  `mix_plane` 1.013, `developed_mix` 1.009 and 1.008; Pixel `mix_plane` 1.010, `colour_u16`
  1.013, threaded 1.002; Q2 `mix_plane` 1.007.
- **Hoisted form, three rounds:** Q3 0.986 to 0.995; M11 `colour_u16` 1.016, `mix_plane`
  1.028; Pixel 1.016 to 1.020. Not chosen.
- **Corpus sweep, main against the plain ring:** 16 DNGs under the corpus, 651 lines a side (619 output lines: 373 digests and 248 identical refusals, plus 32 `SCRATCHLEN` lines), 494 s each, run side by side. Every output line identical. The 18 `SCRATCHLEN` lines that differ are the 9 files without an applied warp, under both framings, each smaller (the M11 5,025,472 to 114,432 samples; the 5D Mark III 3,119,840 to 71,040).

### Watch-outs found at design

- **Change only where the storage is chosen.** Four places: `develop_color_fused` (and its
  `_in`), `develop_rows_banded`, `develop_rows_banded_in`, and the two callers that allocate
  the plane (`develop_color_with`, `srgb_linear_plane_shifted`). Plus `GreenRing::rows` and
  `mix_strip_work_len`. Leave the kernel's per-pixel green indexing alone unless AC9 holds
  on the same statistic.
- **`GreenRing::rows(h) = min(h, 4)`** matters only for planes under four rows, but it is
  what makes the mix's new `scratch_len` never larger than today's (AC6). The warped band's
  `band_ring_work_len(w) = 12·w` stays; the traversal slices `work.get_mut(..needed)`.
- **Keep the oracles.** Copy today's plane-indexed whole-plane and band traversals into
  `#[cfg(test)]` before switching, so AC1 and AC2 compare against today's code, not a
  rewrite.
- **`scratch_len` changes.** Move exactly the assertions the spec lists; every relational one
  should hold as written. If another numeric pin of the mix's scratch turns up, it is a
  missed move: list it in the handback.
- **AC9 is judged on alternating rounds, not one sweep.** At least five rounds, median of
  the per-child best, ceiling 1.04×. Use two scratch worktrees (main at the merge base, the
  build head), each with its own `target/`. Time only with none of your own jobs running,
  and record the load. One full `just perf-bench` sweep still runs for AC4 and AC8 and is
  committed as `reports/perf/spec-111.toml`.
- **Pins first, measure second.** Run the tier-B tests and the corpus sweep before the
  rounds.
- The full sweep takes about 9 minutes; five rounds of the 14 target rows about 45 minutes
  (both binaries); the corpus sweep about 8 minutes a side.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/demosaic.rs`, `src/color.rs` and `src/develop.rs` change implementing `DEC-094`,
  with the doc text the spec lists moved.
- The failing tests in the spec passing, the moved assertions moved, and each of the five
  pre-registered mutants shown red by a temporary patch, with the failing test named in the
  handback.
- `reports/perf/spec-111.toml`: the full `just perf-bench` sweep at the defaults from a clean
  commit of the build branch, exiting 0 against the committed baseline. AC8's peaks from it.
- AC9's rounds: every row's median ratio and range, the round count, the load.
- The corpus sweep's line count and result, and the `SCRATCHLEN` lines that changed.
- One `CHANGELOG.md` `[Unreleased]` "Changed" entry (the spec gives its content).
- `just test` (with the corpus), `just lint-ci`, `just fmt-check`, `just doc-check`,
  `just lint-no-allow`, `just wasm-check`, `just validate` and `just cost-audit` green; the
  `demosaic` fuzz target for at least 10 minutes. A PR against `main` from
  `feat/spec-111-green-ring`, referencing HANDOFF-223, SPEC-111, STAGE-041, PROJ-006 and
  DEC-094.

## Out of Scope

- Dropping the developed mix's strips (`DEC-094` option D; the developed-mix-cost line).
- The warped colour develop, the CA step, `H`, `ca_ring_len`.
- Threaded sensor-geometry entries; the harness's slow-mode handling.
- Any output change, a public API change, a new dependency, `unsafe`, a CI time gate.
- Replacing `reports/perf/stage-041-baseline.toml`.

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

- **Branch / PR:** `feat/spec-111-green-ring`, PR __PR__ (https://github.com/jysf/irradiance/pull/__PR__)
- **Completed at:** 2026-11-30
- **All acceptance criteria met?** Yes, AC1 to AC10, with two deviations in how AC7 and mutant 1 are realised and two numeric pins the spec did not list (below).

**Pins first, on `main`.** In a scratch worktree of `main` at 33d8f64 (the design merge), `just test` with the corpus exited 0: 66 test binaries, every one `ok`, so every tier-A and tier-B pin was green before any change. AC1 cannot compile on `main` (`develop_color_fused` still takes `green`). AC7's new test, copied onto a scratch copy of `main`, fails there: `develop_color_into` allocates 32,768 B at h = 256 and 131,072 B at h = 1,024 (the green plane). AC6's literals and `scratch_len_never_grows` fail on `main`'s formula (shown by mutant 3, which restores it).

**The change (commits 836ce0c and 18d17c0).**
- `src/demosaic.rs`:
  - `develop_color_fused` takes no `green`. It allocates one work buffer of `(RING + GreenRing::rows(h))·w` samples, splits it into the row cache and the green ring, and runs the kernel over `GreenRing`.
  - `develop_rows_banded_in` is the ring form; `develop_rows_banded_ring_in` is folded into it (the warped band now calls `develop_rows_banded_in`).
  - `develop_rows_banded` allocates `band_work_len::<GreenRing>`, which is `(RING + min(local_rows, 4))·w`, at most `band_ring_work_len(w)`.
  - `band_work_len` is generic in the green storage.
  - `GreenRing::rows(h)` is `min(h, 4)`.
  - `mix_strip_work_len(w, h)` is `w·(min(h, 4) + RING)`. It drops the `halo` parameter, and `MIX_STRIP_LOCAL_ROWS` is gone.
  - `develop_color_fused_in` is gone. Its plane form survives as the `#[cfg(test)]` oracle `develop_color_fused_plane`, beside `develop_rows_banded_plane_in` and `GreenPlane` (both `#[cfg(test)]`).
  - The kernel's green indexing is unchanged (the plain ring, not the hoist).
- `src/color.rs`:
  - `develop_color_with` and `srgb_linear_plane_shifted` allocate no plane and lose their `expected_src` parameter.
  - `check_plane_buffers` now returns `()` and `check_color_buffers` returns only the crop map, since the green-plane size has no reader left.
  - The doc text the spec lists has moved.
- `src/develop.rs`: `mix_strip_and_ring` reads the new `T`. The module docs, `mix_needed_scratch` and the scratch-layout table say `T` (not `T_H`).
- `CHANGELOG.md`: one `[Unreleased]` "Changed" entry. Per the maintainer's option A, `scratch_len` returns the new, smaller number.

**Tests.**
- AC1 `whole_plane_ring_traversal_equals_the_plane`: four phases, three origins, heights 1, 2, 3, 4, 5, 6, 12 and 19 at width 13, plus 65 × 7. Ring and plane emit equal sequences.
- AC2 `green_ring_traversal_equals_the_plane` passes with the ring as the band form and the plane as the `#[cfg(test)]` oracle.
- `green_ring_rows_never_exceed_the_height`: `rows(h)` is `min(h, 4)` for h in 0 to 9. One-, two- and three-row planes develop with exactly `(RING + h)·w` of work (one sample less is refused) and equal the plane, band and whole-plane forms alike.
- AC6:
  - `ac9_scratch_len_under_the_mix_is_the_strip_formula` pins 240, 160, 39,456, 240 and the new 20 × 3 literal, 220.
  - `scratch_len_never_grows` sweeps widths 1 to 9 and 4,000, heights 1 to 9 and 600 to 1,200, warp on and off, and no CA step or `H` = 0 to 3. It calls `mix_needed_scratch` directly with the halo, against the old formula written in the test.
  - `tests/develop_scratch_alloc.rs` is unchanged and passes.
- AC7 `no_colour_entry_allocates_by_the_plane_height`: every entry's largest allocation is 1,536 B at both heights without a warp, and 2,304 B at both heights with the CA warp (bound 8,192 B). See deviation 1.
- Moved assertions:
  - `tests/support/developed_mix.rs` `strip_t` is `w·(min(h, 4) + 8)`. `STRIP_ROWS` stays (doc and strip naming), and `GREEN_RING_ROWS = 4` is added.
  - The CA strip formula in `tests/developed_mix.rs` takes the new `T`.
  - The relational assertions at `tests/developed_mix.rs` (`:269`, `:351`, `:406`, `:417`, `:427`) and `tests/leica_colour.rs:916` hold as written.
- **Two numeric pins the spec did not list (missed moves):**
  - `tests/developed_mix.rs` `ac3_strip_count_and_the_cap_of_t` pinned 4,160, 4,168, 4,216 and 4,216 (width 8 at heights 512, 513, 519 and 520). Each is now 96. The oracle-equality half is unchanged.
  - The tier-B held-file table in `tests/developed_mix.rs` (`Held::scratch`) pinned `527·w` for every file without an applied warp. Those values are now `12·w`: 5D Mark III 71,040; Pixel 3a 48,384 at `warp_alpha` 0; Pixel 4a 48,384; Pixel 7 Pro 46,584 at `warp_alpha` 0; D300S 52,224. The `2A` values are unchanged. The first branch `just test` caught it, and commit 18d17c0 moved it.

**Bit-identity.**
- AC3:
  - `just test` with the corpus on the branch head 18d17c0 exits 0: 66 test binaries `ok`, the same count as `main`.
  - The SDK and `dng_validate` cross-checks SKIP on both sides (their variables are unset).
  - `DEVELOP_VERSION` is `"8"` and `MONO_MIX_VERSION` is `"1"` (AC5).
- AC4 (main 33d8f64 against branch 836ce0c; `src/` is the same at 18d17c0):
  - The design's sweep binary covered all 16 DNGs under the corpus: 651 lines a side, 550 s and 548 s.
  - All 619 output lines are identical: 371 digests and 248 refusals.
  - 16 `SCRATCHLEN` lines differ: 8 files without an applied warp, under both framings, each smaller. The M11 goes from 5,025,472 to 114,432; the 5D Mark III from 3,119,840 to 71,040; the Pixel 4a from 2,124,864 to 48,384; the M Monochrom from 2,748,832 to 62,592; the Typ 246 and M10 from 3,153,568 to 71,808; the D300S from 2,293,504 to 52,224; and the K-3 III Mono from 3,322,208 to 75,648.
  - The design reported 18 such lines (9 files). The corpus has 8 files without an applied warp; the other 8 return `2A`, unchanged.
- `just perf-bench` at the defaults from 18d17c0 exits 0 against the baseline. Every digest equals the baseline's.

**Peaks (AC8, `reports/perf/spec-111.toml`; peak RSS over the baseline row).**
- Q2: `srgb_plane_u16` 566.3 to 471.8 MB, 0.833 (≤ 0.86); `srgb_plane_f32` 850.9 to 756.5, 0.889 (≤ 0.91); `mix_plane` 376.5 to 282.0, 0.749 (≤ 0.78).
- Q3: `srgb_plane_u16` 699.9 to 579.4, 0.828; `srgb_plane_f32` 1,062.8 to 942.4, 0.887; `mix_plane` 457.9 to 337.3, 0.737.
- SL3: `srgb_plane_u16` 687.6 to 567.0, 0.825; `srgb_plane_f32` 1,050.5 to 930.0, 0.885; `mix_plane` 445.6 to 325.0, 0.729.
- M11:
  - `srgb_plane_u16` 710.3 to 589.5, 0.830; `srgb_plane_f32` 1,072.7 to 952.0, 0.887; `mix_plane` 468.6 to 347.8, 0.742.
  - `colour_u16` 709.7 to 588.9, 0.830; `colour_u16_threaded` 711.7 to 591.1, 0.831 (≤ 0.86).
  - `colour_f32` 1,071.4 to 950.5, 0.887; `colour_f32_threaded` 1,073.4 to 953.5, 0.888 (≤ 0.91).
  - `developed_mix` 357.4 to 347.7, 0.973; `developed_mix_scratch` 357.4 to 347.5, 0.972 (≤ 0.985).
- Pixel 7 Pro:
  - `srgb_plane_u16` 129.4 to 106.7, 0.825; `srgb_plane_f32` 197.4 to 174.8, 0.886; `mix_plane` 84.0 to 61.3, 0.730.
  - `colour_u16` 128.8 to 106.2, 0.825; `colour_u16_threaded` 129.8 to 107.1, 0.825.
  - `colour_f32` 196.3 to 173.6, 0.885; `colour_f32_threaded` 197.2 to 174.6, 0.885.
- Every other row is at most 1.0008× its `spec-110-verify.toml` peak (the highest is Q3 `colour_u16_threaded`).
- Sanity bound: the slowest row against `spec-110-verify.toml` is Q3 `colour_f32_threaded`, untouched, at 1.066× (≤ 1.10). The sweep took 553 s, at load 5.5 at the start and 3.5 at the end.

**Time (AC9).**
- Five alternating rounds of `main` 33d8f64 and the branch (836ce0c; `src/` is the same at 18d17c0). Each binary ran from its own scratch worktree and `target/`, using the design's `rounds.sh` with `proto` renamed `br`.
- Round 1 ran `main` first, round 2 the branch first, and so on. Each round ran one `perf-bench` child per row (one warm-up, best of 5).
- Nothing else of mine ran during the rounds. Load was 2.3 to 6.2 (other apps and sessions), and there were no `ERROR` or `MISMATCH` lines.
- The statistic is the median of the five per-child best times, branch over `main`, with ranges in ms:
  - Q3:
    - `srgb_plane_u16` **1.008** [main 1,849 to 1,895; branch 1,859 to 1,909]
    - `srgb_plane_f32` **1.011** [1,750 to 1,802; 1,771 to 1,818]
    - `mix_plane` **1.000** [1,830 to 1,871; 1,824 to 1,864]
    - `developed_mix` **1.003** [2,828 to 2,919; 2,828 to 2,940]
    - `developed_mix_scratch` **0.996** [2,826 to 2,953; 2,821 to 2,919]
  - M11:
    - `colour_u16` **0.983** [1,016 to 1,037; 998 to 1,022]
    - `colour_u16_threaded` **1.006** [141 to 144; 140 to 152]
    - `mix_plane` **1.028** [988 to 1,007; 1,025 to 1,029]
    - `developed_mix` **0.992** [1,084 to 1,116; 1,099 to 1,111]
    - `developed_mix_scratch` **0.994** [1,085 to 1,123; 1,100 to 1,110]
  - Pixel 7 Pro:
    - `mix_plane` **1.010** [374 to 388; 386 to 395]
    - `colour_u16` **1.006** [378 to 391; 387 to 394]
    - `colour_u16_threaded` **1.005** [54 to 56; 54 to 59]
  - Q2 `mix_plane` **1.008** [1,451 to 1,485; 1,485 to 1,490].
- Every row is within the 1.04× ceiling, so no row needed the five more rounds. The worst is the M11 `mix_plane` at 1.028; the design measured 1.013 for it. Its branch range is tight (1,025 to 1,029), so it is a real cost of the ring on the unwarped body's mono store, not noise. It sits under the ceiling.

**Mutants.** Each ran in a scratch copy of the crate with its own target directory, applied and restored by a script, so none could be left in `src/`. Each ran the whole tier-A suite with `--no-fail-fast`.
1. Three-slot ring, the spec's form (`GREEN_RING_MASK = 2`, `rows = 3`): red, `whole_plane_ring_traversal_equals_the_plane` (AC1), `green_ring_traversal_equals_the_plane` (AC2), `green_ring_rows_never_exceed_the_height`, and the tier-A digest pins. See deviation 2 for the `% 3` form.
2. `GreenRing::rows` returning 4 for every `h`: red, `green_ring_rows_never_exceed_the_height`. It did **not** turn AC6's 20 × 3 literal red, because the scratch formula reads `GREEN_RING_ROWS` through `mix_strip_work_len`, not `GreenRing::rows` (that literal is mutant 3's).
3. `mix_strip_work_len` keeping `min(h, S + 7)`: red, `ac9_scratch_len_under_the_mix_is_the_strip_formula` and `scratch_len_never_grows`, plus `ac3_strip_count_and_the_cap_of_t`, `ac5_scratch_len_is_the_formula`, `ac6_the_mix_per_plane_refusals` and `ac8_the_sizing_entries_check_only_what_they_need`.
4. Emitted `g` from row `y − 1`'s slot: red, `green_ring_traversal_equals_the_plane` (AC2) and 43 digest and oracle tests (for example `colour_plane_hashes_match_committed`, `mono_mix_hashes_match_committed`, `fused_develop_color_is_byte_identical_to_the_reference`). AC1 stays green because the oracle runs the same kernel, so both sides read row `y − 1`. **4b**, the ring-only form AC2's text names ("reads the emitted `g` after the frontier moves": the frontier advanced to `y + 6` before emitting row `y`), is red on AC1 and AC2 and 79 more.
5. `develop_rows_banded` still allocating the band's rows: red, `no_colour_entry_allocates_by_the_plane_height` (AC7).

**Gates.**
- `just test` with the corpus.
- `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow` and `just wasm-check`.
- `just lint`, `just semver-check` ("no semver update required"), `just validate` and `just cost-audit`.
- The `demosaic` fuzz target ran 661 s, 20,302,379 runs, with no crash.

### Cost self-report

- **Tokens (total):** 23,377,310 (a floor; see notes)
- **Estimated USD:** 15.95
- **Duration (minutes):** 85
- **Source of the number:** harness transcript (`c3eac9a9-bf0d-423e-b2eb-9a6de79d2bd8.jsonl`), deduplicated by `message.id` per `docs/cost-tracking.md`; a floor taken before the PR and CI watch.

### Drift and new artifacts

- **New decisions emitted:** none (`DEC-094` stays proposed until the ship).
- **Deviations from spec:**
  1. **AC7's warped half.**
     - With the CA warp, the four colour-develop entries are SPEC-109's warped colour develop, not a SPEC-111 caller. Its per-crop-row bounds table (`ring_row_bounds`, 16 bytes a row) grows with the height (7,296 B at h = 256, 16,384 B at h = 1,024 on the fixture).
     - So AC7 runs those four only on the plain fixture. SPEC-109's own test covers them warped.
     - AC7's warped half also uses a CA warp whose reach stays under a pixel. With `warp_list`'s coefficients the CA halo grows from `H = 2` to `H = 3` between the two heights, and with it the CA ring (2,304 to 3,072 B), which is the warp's reach, not green.
     - The two tests in the binary share a mutex, since the counter is process-wide.
  2. **Mutant 1.** The `y % 3` form is not a defect: three slots hold rows `y − 1`, `y` and `y + 1`, and the frontier writes `y + 1` only after row `y − 1` is done. It passes AC1 and AC2 correctly, and only `green_ring_rows_never_exceed_the_height` catches it, on the row count. The spec's `GREEN_RING_MASK = 2` form is red as pre-registered. Four slots are a masking choice (`& 3`), not a correctness need.
  3. **Mutant 4** as written is caught by AC2 and the digest pins, not by AC1 (shared kernel). The ring-only variant 4b is red on both.
  4. `check_plane_buffers` and `check_color_buffers` lost the green-plane size they returned, since nothing reads it now. These are private and change no behaviour.
- **Follow-up work identified:**
  - The warped colour develop's `ring_row_bounds` holds 16 bytes per crop row (about 96 KB on a 60 MP frame). It is harmless, but it is the one colour allocation left that scales with the height. Not worth a spec on its own; worth a line in the developed-mix-cost or warped-band candidate if that is reopened.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — AC7 says every entry "plain and with the CA warp" must allocate the same at both heights. That cannot hold for the warped colour develop (its bounds table) or for the CA ring under a warp whose reach grows with the frame. Each needed a fixture decision.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The moved-assertion list missed two numeric pins of the mix's scratch (`ac3_strip_count_and_the_cap_of_t` and the tier-B `Held::scratch` table). A `grep` for the old literal (`527·w`, `10_540`) at design time would have found them.

3. **If you did this task again, what would you do differently?**
   — Run the full corpus `just test` before the corpus sweep and the mutants, since a missed tier-B pin stops `cargo test` at the first failing binary.
