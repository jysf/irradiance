# SPEC-128 — ship cycle prompt

You run SPEC-128's **ship** cycle (PROJ-008, STAGE-039) as your own Claude Code session. Both
of these are merged on `main` (`f63c787`):
- the build, PR 528, merged as `22f9f18`;
- the cold verify, PR 529: APPROVED at `22f9f18`, with no ship-blockers and FU-1 and FU-2 in
  HANDOFF-266.

Fetch, then check out the remote branch `ship/spec-128-srgb-f32-encoders`. It holds this
prompt and was cut from `f63c787`. Use `/usr/bin/git` and `gh`, not `rtk git`. Copy in the main
checkout's gitignored `Cargo.lock`, and prefer `--offline`.

Read:
- `AGENTS.md` section 15, "During ship" and "Where an unresolved follow-up goes";
- the spec;
- HANDOFF-265's and HANDOFF-266's handbacks;
- `docs/cost-tracking.md`: "Measuring a cycle", "Pricing" and "Stage-level orchestration_cost";
- SPEC-101's ship commit, squashed in `18d0a71`, for the shape of a ship.

Work, in order:

1. **Fix FU-1.** On 2026-12-29 the maintainer chose to fix both follow-ups in this ship.
   - Two doc comments still say the length is the only thing an encoder checks before
     writing: the module docs' "Caller-owned buffers" section in `src/tone.rs` (about lines
     58–62) and the `require_matching_length` doc (about line 69). That is no longer true: the
     `f32` encoders and `tone_map_f32_into` also refuse non-finite input (and the tone map
     refuses bad options) before writing.
   - Reword both so they are true for every encoder in the module, with a pointer to
     `SPEC-128/FU-1`.
   - Change doc text only: no code changes.

2. **Fix FU-2.**
   - The problem: `srgb_f32_encode_determinism_red_proof` in `tests/determinism.rs` shows only
     that the two 16-bit hashes can move. The two 8-bit hashes and the new `hash_u8` helper
     have no red-proof, so a `hash_u8` that ignored its input would still match its constant.
   - Extend the red-proof so that each of the four hashes is shown to move. For the 8-bit
     pair, flip one LSB in the true 8-bit output, and apply the truncation mutant through
     `SRGB_ENCODE_8`.
   - Then confirm `hash_u8` actually reads its input: compare two different inputs, or a
     reference vector as `fnv1a_matches_reference_vectors` does for the others.
   - This is test code only. No committed constant, library code or existing expected value
     changes.
   - Show the new red-proof can fail: break `hash_u8` on a scratch copy outside the worktree
     and watch it go red.

3. **Gates.**
   - `just test` (never add `--all-features`);
   - `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
   - `just doc-check`, plus stable 1.101 `cargo doc` with `-D warnings`, `--offline --no-deps
     --lib --all-features` (`rustup run stable` works on this machine);
   - `just validate`.

4. **Costs.** The orchestrator re-summed the delegated cycles after their sessions ended. It
   deduped by message.id and took the largest output for each, all `claude-opus-5-5`, priced
   per "Pricing" with 1-hour cache writes at 2x.
   - **Build**, transcript `81eda359-4e3e-48de-b956-55bf7d191d64`: **10,099,510** tokens,
     **$7.77**. The handback's 8,043,727 was a live floor.
   - **Verify**, transcript `718b28f5-b4bf-4067-88e7-49e58d54c364`: **11,372,816** tokens,
     **$8.11**. The handback's 8,948,735 was a live floor.

   Then:
   - Update the spec's build and verify `cost.sessions` entries to these figures, with the
     note "re-summed after the session ended, 2026-12-29"; keep `basis: transcript`.
   - The design entry stays null-with-note, because its spend is in the stage orchestration
     entry.
   - Add your own ship session from your own transcript, anchored on your session UUID. It is
     a live floor; say so.
   - Compute `cost.totals`.
   - Append to STAGE-039's `orchestration_cost.sessions`: **16,902,531** tokens, **$16.41**,
     `recorded_at: 2026-12-29`, with these notes: "SPEC-128 orchestration and design: the
     quantiser probe, SPEC-128, DEC-105, HANDOFF-265/266, the build/verify/ship prompts and
     cycle checks. A FLOOR: the orchestrating session 1ca9c408-059b-411f-bf83-f77669c0f8ce
     measured live on 2026-12-29 at 32,540,320 tokens / 28.78 USD, minus its SPEC-101 entry
     above (15,637,789 / 12.37), so the two entries do not double-count."

5. **The ship bookkeeping.**
   - Run `just advance-cycle SPEC-128 ship` with the verify verdict approved (one round), so
     `verify_verdict` and `verify_rounds` are stamped. Stamp `complexity_actual`.
   - Append the `## Reflection` (answer every question in the template) and the
     `## Follow-ups` table, with FU-1 and FU-2 both `fixed` at this ship, each naming its
     files.
   - Record the verify's note, which is not a finding: none of the four hashes catches M3,
     the `f32` rule, but the oracle and the anchors do.
   - Set DEC-105 to `status: accepted`, with the comment "proposed at SPEC-128's design,
     2026-12-29; accepted at its ship". Run `just decisions-index` and commit
     `decisions/INDEX.md`.
   - Run `just archive-spec SPEC-128`. Then tick STAGE-039's backlog line and set its Count
     to 2 shipped / 0 active / 1 pending. The stage is not complete, because SPEC-127
     (Hable) remains, so do not ship it.
   - Confirm `docs/provenance-ledger.md` has the quantiser row.

6. **PR.** Tick the timeline's ship line, then run `just validate` and `just cost-audit`.
   Commit with plain-prose message bodies (no code tokens such as attribute syntax, arrows or
   double-dash flags) and explicit paths. Push, and open the ship PR against `main`. Do not
   merge it.

7. **Brag**, after the PR is open: call `brag_add` with a concise before-to-after impact, the
   PR number and `cost.totals`.
   - Before: `tone_map_f32_into`'s `[0, 1]` output could not be displayed without the caller
     writing their own quantiser.
   - After: `tone::encode_srgb16_from_f32_into` and `encode_srgb8_from_f32_into` encode it to
     sRGB through the committed tables, with an exact round-half-up quantiser proven over
     every `f32` in `[0, 1]`, deterministic across arches and refusing non-finite input.
   - Always pass `agent` and `model`; `model` has no fallback.

The release of the tone mapper belongs to STAGE-040, not this ship. Do not touch PROJ-007
files, and do not change SPEC-127.
