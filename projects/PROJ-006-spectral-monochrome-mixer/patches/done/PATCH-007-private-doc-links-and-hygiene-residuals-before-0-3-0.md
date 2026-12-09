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
  id: PATCH-007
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
  created_at: 2026-12-07

references:
  decisions: []                    # add a DEC only when there's a real decision

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions:
    - cycle: patch
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 30018581
      estimated_usd: 19.13
      duration_minutes: 75
      recorded_at: 2026-12-07
      notes: "Patch cycle in a side session started by the PROJ-006 orchestrator: the 26 private doc links and the doc gate's private builds with a red-proof, handback-sync's id check, cost-audit's session_count check, the colour mix fuzz seeds with planted-panic runs in scratch copies, the full suite with the corpus (1,224 passed, 0 failed, 1 ignored; 17/17), PATCH-007, HANDOFF-249, signals, PR 475. Recomputed at ship over the whole transcript b288c102-2e63-41ee-adcb-6f4248aa4f57.jsonl, the cost commit and CI wait included (140 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 284 + cache-creation 242,429 (all 1-hour) + cache-read 29,701,815 + output 74,053, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x; this matches the verify's re-derivation (PATCH-007/V-6). The patch pass recorded a floor of 26,024,888 tokens and 16.91 USD before its cost commit."
    - cycle: verify
      handoff: HANDOFF-249
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 13951598
      estimated_usd: 9.84
      duration_minutes: 38
      recorded_at: 2026-12-07
      notes: "Independent verify of PATCH-007 at dd835b8 in a side session started by the PROJ-006 orchestrator, verdict approved with fixes V-1 (handback-sync id check matched line by line) and V-2 (doc-check red-proof never proved the no-default private build), plus V-3 wording, and follow-ups V-4 to V-6. Synced from HANDOFF-249 by just handback-sync PATCH-007, then recomputed at ship over the whole transcript 8503a2a0-3f0d-48b4-bcf4-fd12b565b1a1.jsonl, the handback commit, push and CI wait included (83 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 183 + cache-creation 173,566 (all 1-hour) + cache-read 13,728,378 + output 49,471, same pricing; 38 minutes from first to last transcript line. The handback recorded a floor of 11,622,122 tokens and 8.44 USD."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4341689
      estimated_usd: 3.67
      duration_minutes: 11
      recorded_at: 2026-12-07
      notes: "Ship in a side session started by the PROJ-006 orchestrator: CHANGELOG Fixed entry, the verify cost synced by handback-sync, the patch and verify costs recomputed over their whole transcripts, follow-ups V-1 to V-6 dispositioned (four signal notes), archive, just test with the corpus (1,224 passed, 0 failed, 1 ignored; 17/17) and just doc-check (four builds, 0 warnings). A FLOOR measured before the ship commit over transcript bf7f0646-e7cc-422d-b8d4-6d7b1ace90dd.jsonl (30 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 64 + cache-creation 117,173 (all 1-hour) + cache-read 4,208,800 + output 15,652, same pricing. The commit, PR and CI wait come after."
  totals:
    tokens_total: 48311868
    estimated_usd: 32.64
    session_count: 3
---

# PATCH-007: private doc links and hygiene residuals before 0.3.0

The last hygiene patch before 0.3.0: the private-items rustdoc links PATCH-006 split
off, and three of its verify's residuals that `guidance/signals.yaml` marked for the
next hygiene patch (V-3, V-4, V-6). Tooling, a doc gate, doc comments and fuzz seeds.
No pixel output changes: no `src/` edit outside doc comments (`DEVELOP_VERSION` and
`MONO_MIX_VERSION` untouched), and no new command, flag or public API. PATCH-006/V-5
needs no change; its signal note stays as it is.

## Problem

1. **26 private-item doc links are broken** (signal
   `ljpeg-private-doc-links-break-the-private-items-doc-build`). Re-measured on
   `3410bce`: `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
   --document-private-items --all-features` fails on 26 unresolved intra-doc links,
   the same count as at `f6483cf`. 14 come from the `ljpeg` module docs, 3 from
   `color.rs`, 8 from `warp.rs` and 1 from `demosaic.rs`. `just doc-check` builds only
   the public docs, which never resolve a private item's links, so nothing gated them.
2. **PATCH-006/V-4.** `just handback-sync "PATCH-00*"` exits 0 with "no handoffs
   found for PATCH-00*": the id goes straight into `find -name`, so a glob is matched
   as a wildcard. The same for `SPEC-` globs.
3. **PATCH-006/V-6.** cost-audit's totals check compares tokens and USD with the sum of
   the sessions but not `totals.session_count` with the number of session entries.
4. **PATCH-006/V-3.** Neither 60 s CI fuzz smoke (`develop`, `demosaic`) reaches the
   single-thread developed mix: a panic planted at the top of
   `color::developed_mix_strips` survived both. The cause is the seeds, not the
   targets: both targets already run the mono-mix develop (develop on option bit 6,
   demosaic on every input), but the mix refuses before its strips unless the sensor
   carries a colour calibration, and no develop or demosaic seed has a colour matrix
   (and no develop seed sets bit 6).

## Fix

1. **Doc comments.** Each broken link was looked up:
   - **ljpeg (14).** Nothing in `ljpeg.rs` was wrong: every target exists. The outer
     `///` doc on `mod ljpeg;` in `src/lib.rs` merged with the module's own `//!`
     docs, and rustdoc then resolved the whole merged doc from the crate root, where
     `parse_headers`, `HuffTable`, `ScanReader`, `Frame`, `reconstruct`, `decode_into`
     and `Category16` are not in scope. That outer doc is now a plain `//` comment
     (same words, plus why); the module's `//!` docs are unchanged.
   - **The other 12** link items that exist only under `#[cfg(test)]`:
     `ChromaticShift::resample` (6), `ChromaticShift::value` (3), `bilinear_sample`
     (2), `GreenPlane` (1). Where production code replaced the item, the link now
     names it: `ChromaticShift::resample_column` (the call the CA delay and the
     developed mix make, `color.rs` 3 and `warp.rs` 2), `bilinear_sample_with` (the
     kernel, `warp.rs`), `CaColumnSource` and `ChromaticShift::column` (the lookup).
     Where the sentence is about the test reference itself, it names it as code
     without a link: "the tests' per-pixel reference `ChromaticShift::value`", "the
     tests' `bilinear_sample`", `GreenPlane` (as line 988 of `demosaic.rs` already
     wrote it).
   - **The gate.** `scripts/doc-check.sh` (run by `just doc-check` and the `docs` CI
     job) builds the same two feature surfaces again with `--document-private-items`,
     after the public builds, and asserts both private builds ran. After, because
     `--document-private-items` turns `private_intra_doc_links` off: a public doc
     linking a private item still fails on the public build first. No new recipe or
     job; the comments in the script, `app.just` and `ci.yml` say so.
2. **`scripts/handback-sync.sh`** refuses, exit 1, any id that is not `SPEC-` or
   `PATCH-` followed by digits ("Not a spec or patch id: …"), before any lookup.
3. **`cost_totals_mismatch`** (`scripts/_lib.sh`) also reads `totals.session_count`
   (missing or null reads as 0, as for the other totals) and compares it with
   `count_cost_sessions`; the message names all three figures. The comment in
   `scripts/cost-audit.sh` says so. Every shipped spec and patch passes: no record
   needed fixing.
4. **A synthetic colour-calibrated seed.** `examples/fuzz-seeds.rs` gains
   `colour_mix_seed()`: an 8×6 RGGB 16-bit CFA with an `ActiveArea`, `BlackLevel`
   512, and the two colour matrices, forward matrices, illuminants and
   `AsShotNeutral` that `tests/determinism.rs` uses, written with
   `tests/support/dng_writer.rs`. No corpus file, no Leica pixel. Written as
   `fuzz/seeds/demosaic/colour-cfa-calibrated.tiff` (followed by 13 zero bytes and a
   6, which the demosaic target reads from the end as valid weights, exact buffers,
   rows 0..6 and option byte 0) and, with option byte `0x40`
   (bit 6, mono mix) and `0x43` (plus `FullActiveArea` and no orientation),
   `fuzz/seeds/develop/mono-mix-colour-default.tiff` and
   `mono-mix-colour-full-unoriented.tiff`. Running `cargo run --example fuzz-seeds`
   rewrites every seed directory; only these three files are new, the rest are
   byte-identical. No fuzz target changed.

## Failing Tests

Each item was shown red before its fix and green after. Logs are in the
orchestrator's notes folder, `patch-007-patch-evidence.txt`.

- **Item 1, the doc gate.** With the gate change and no link fix,
  `scripts/doc-check.sh` on the tree: both public surfaces pass, then
  `cargo doc --no-deps --lib --all-features --document-private-items` fails, exit 101,
  **26** "unresolved link" errors. After the fixes: exit 0, all four builds, **0**.
  `scripts/doc-check-red-proof.sh` gains a fifth step: on a fresh copy of `src/` it
  plants one private item in `ljpeg.rs` whose doc links a missing item, and the gate
  must fail with exactly one `unresolved link to` naming it, under
  `rustdoc::broken_intra_doc_links`, after both public surfaces passed. Against main's
  `doc-check.sh` (scratch copy, branch `src/` and red-proof): exit 1, "the gate did
  NOT go red on a private doc with a broken link — private items are not documented".
  Against the new gate: exit 0, the public injection and the private plant each
  rejected (1 of 1 diagnostics).
- **Item 2, `scripts/handback-sync-red-proof.sh` scenario 5** — `PATCH-00*`,
  `SPEC-1?2`, `PATCH-`, `SPEC-12a`, `PATCH-005-x` must each exit non-zero, and no file
  under `projects/` may change. Red on main's script, exit 1:

  ```
  ✗ bad id: handback-sync 'PATCH-00*' exited 0:   (no handoffs found for PATCH-00*)
  ✗ bad id: handback-sync 'SPEC-1?2' exited 0:   (no handoffs found for SPEC-1?2)
  ✗ handback-sync red-proof: 2 scenario check(s) failed (see above)
  ```

  Green after, exit 0, scenarios 1 to 5.
- **Item 3, `scripts/cost-audit-red-proof.sh` section 3d** — SPEC-122's
  `session_count` one high, PATCH-005's one low, SPEC-122's null: each must fail
  naming the file and "totals". Red on main's `_lib.sh`, exit 1: `✗ cost-audit
  red-proof: spec session_count one high: totals that are not the sum of the sessions
  passed the gate` (the red-proof stops at its first failure; each of the three
  mutations run by hand against main's `cost-audit.sh` exits 0). Green after, exit 0.
- **Item 4, the fuzz smoke jobs.** A scratch copy of the tree with
  `panic!("PATCH-007 planted panic: developed_mix_strips reached")` as the first
  statement of `developed_mix_strips`, each CI command (`cargo +nightly fuzz run <t>
  fuzz/corpus/<t> fuzz/seeds/<t> -- -max_total_time=60`, the corpus emptied first, as
  CI starts):
  - main's seeds (red): `develop` exit 0, 1,474,180 runs in 61 s, the panic not
    reached; `demosaic` exit 0, 1,447,549 runs in 61 s, not reached.
  - the branch's seeds (green): `develop` exit 1, "panicked at src/color.rs:1356" (the
    plant) while loading the seeds, before libFuzzer's INITED line: the new
    `mono-mix-colour-*` seeds reach it with no mutation. `demosaic` with the bare
    colour seed: exit 1 after 25,419 runs (a few seconds), because the target reads
    its weights, buffer sizes and options from the input's last 14 bytes and the
    TIFF's own tail picked a refused set; with the seed ending in 13 zeros and a 6
    (valid weights, exact buffers, option byte 0): exit 1 while loading the seeds,
    before INITED.
  - the real tree, no plant, the branch's seeds: `develop` exit 0, 1,446,977 runs in
    61 s; `demosaic` exit 0, 964,974 runs in 61 s (load average 17 to 28 from other
    sessions). No crash, no assertion.

## Callers checked

- `just doc-check`, `just doc-check-red-proof`, CI `docs` and `docs-red-proof` run the
  two scripts; nothing else calls them.
- `just handback-sync`, `scripts/new-handoff.sh`'s closing hint and the ship sessions
  pass ids of the accepted shape; `scripts/handback-sync-red-proof.sh` scenarios 1 to
  4 still pass.
- `cost_totals_mismatch` is called only by `scripts/cost-audit.sh`; `just cost-audit`
  passes on today's tree, and CI `cost-data` runs both red-proofs.
- `fuzz/seeds/*` are read by the `just fuzz-*` recipes and the CI fuzz jobs; only the
  `develop` and `demosaic` directories gain files.

## What this does NOT fix

- PATCH-006/V-5 (the 62-round bound on perf-bench's paddings): no run uses more than 9
  rounds; its note stays as it is.
- The new seed has no `WarpRectilinear`, so it reaches the developed mix's plain strips,
  not its chromatic-aberration arm (`MixCa`); the fuzzer may still mutate its way
  there, but nothing in the seed set guarantees it in 60 s.
- The design-prompt line `fuzz-ac-does-not-reach-the-new-entries` asks for (a spec
  says whether its fuzz run must reach its new code) is still unwritten.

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

- **Branch / PR:** `patch/patch-007-private-doc-links` → PR (see the handoff)
- **Fix summary:** the 26 private doc links fixed (14 by moving one outer doc, 12 by
  naming the production items) and doc-check builds private items; handback-sync
  refuses a non-id; cost-audit checks session_count; a colour-calibrated seed takes
  both fuzz smokes into the developed mix.
- **Gates:** `just test` with the corpus 1,224 passed, 0 failed, 1 ignored, corpus
  17/17; `just lint-ci`, `just lint-fuzz`, `cargo fmt --check`, `just doc-check` (four
  builds), `just validate`, `just cost-audit`, `just gate-audit` and the three
  red-proofs (doc-check, handback-sync, cost-audit) green.
- **New decision emitted:** none.
- **Reflection (1 line):** before rewording a doc whose links "no longer resolve", check
  whether the targets exist and are merely out of scope: 14 of the 26 were one outer
  doc comment, not 14 stale names.
- **Defect-catch-stage:** `escaped` (each was found after its code shipped: the links
  at SPEC-094's design and PATCH-006, the three residuals by PATCH-006's verify).

## Follow-ups

Raised by the verify (HANDOFF-249); each gets one disposition at this ship (AGENTS.md
"Where an unresolved follow-up goes").

| id | finding | disposition |
|---|---|---|
| `V-1` | `handback-sync.sh` checked the id line by line, so an id with a newline in it passed the check and was stopped only by "not found" | `fixed` — PR 476, a whole-string match; red-proof scenario 5 requires the refusal by name |
| `V-2` | `doc-check-red-proof.sh` never proved the no-default private build: its plant failed the all-features private build first | `fixed` — PR 476, a step that plants a link resolving only with the `write` feature |
| `V-3` | Two doc-comment wordings (`CaDelay::finish` left out the computed column; `bilinear_sample_with` had a broken first sentence) | `fixed` — PR 476, reworded, no link added |
| `V-4` | No seed reaches the developed mix's chromatic-aberration arm (`mix_strips_shifted`): a panic planted there survived both 60 s smokes (develop 955,603 runs, demosaic 1,655,285) | `signal: fuzz-ac-does-not-reach-the-new-entries` — residual noted there; a seed with the colour calibration and a `WarpRectilinear` would close it, for the next hygiene patch or the 0.3.0 release stage |
| `V-5` | cost-audit refuses a quoted `session_count: "4"` correctly, but its message reports "0 sessions" | `signal: spec-cost-totals-not-checked-against-sessions` — residual noted there; wording only, for the next hygiene patch |
| `V-6` | The patch cycle's cost was a floor (26.02M, 16.91 USD); the whole transcript reads 30.02M, 19.13 USD | `fixed` — this ship, the patch session recomputed over the whole transcript |
| SPEC-102 | The verify's cross-check found PROJ-007's unshipped SPEC-102 with `session_count: 0` and one session; the new check will refuse it at its ship | `signal: spec-cost-totals-not-checked-against-sessions` — noted there; no PROJ-007 file edited, its ship corrects it |

## Ship

- Add a CHANGELOG entry under `[Unreleased] → Fixed`.
- Append cost sessions (patch + verify metered; ship null-with-note), then
  compute `cost.totals`. `just handback-sync PATCH-007` transcribes the verify
  handoff's handback.
- `just advance-cycle PATCH-007 ship`, then `just archive-patch PATCH-007`.
- **No stage bookkeeping** — a patch attaches to the project, not a stage.
