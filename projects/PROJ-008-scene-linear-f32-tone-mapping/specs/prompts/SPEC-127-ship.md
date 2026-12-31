# SPEC-127 — ship cycle prompt

You run SPEC-127's **ship** cycle (PROJ-008, STAGE-039), Hable as a second tone-map curve, as
your own Claude Code session. Both of these are merged on `main` (`f4abf7a`):
- the build, PR 536, merged as `55b89cd`;
- the cold verify, PR 539: APPROVED at `55b89cd`, with no ship-blockers and FU-1 to FU-3 in
  HANDOFF-270.

Fetch, then check out the remote branch `ship/spec-127-hable`. It holds this prompt and was cut
from `f4abf7a`. Use `/usr/bin/git` and `gh`, not `rtk git`. Copy in the main checkout's
gitignored `Cargo.lock`, and prefer `--offline`.

Read:
- `AGENTS.md` section 15, "During ship" and "Where an unresolved follow-up goes";
- `FIRST_SESSION_PROMPTS.md`, "Prompt 1d — STAGE SHIP" (this ship completes STAGE-039's
  backlog);
- the spec, `DEC-107`, and HANDOFF-268's and HANDOFF-270's handbacks;
- `docs/cost-tracking.md`: "Measuring a cycle", "Pricing" and "Stage-level orchestration_cost";
- SPEC-128's ship, squashed in `a43449e`, for the shape of a ship.

Work, in order. The maintainer chose to fix all three follow-ups in this ship.

1. **Fix FU-1 (doc text).** `DEC-107` (Alternatives, option A) and the spec's design-probe
   table say the post's literal form is more than 1 ulp off on "every input below about
   6.0e-10". That is wrong: 6.077954e-10 is the *largest* such input, and 19,849,071 inputs
   below it are still within 1 ulp (the verify's measurement). Reword both to say the literal
   form is more than 1 ulp off on 787,882,244 inputs at (1, 11.2), the largest of them about
   6.08e-10. Keep the `x = 1e-30` example. Do this before accepting `DEC-107`. Check that no
   rustdoc or doc makes the old claim.

2. **Fix FU-2 (test code).** The source scan's banned-name list in `src/tone.rs`'s test module
   misses `sin_cos`, `asin`, `acos`, `asinh`, `acosh` and `atanh`. Add all six. Extend
   `the_source_scan_catches_every_banned_call` so each is caught in all three forms, alone,
   and add the new shadowing pairs (`asinh` against `asin`, `acosh` against `acos`,
   `sin_cos` against `sin`). Confirm that `src/tone.rs` and `src/tone_table.rs` still scan
   clean. Show it can fail: plant `a.asin()` in the shipped part of a scratch copy outside
   the worktree and watch `no_transcendental_on_the_encode_path` go red. No library code
   changes.

3. **Fix FU-3 (doc text).** `tone_map_f32_into`'s rustdoc and the `Hable` variant say the
   output stays below 1.0 below `w` (`src/tone.rs` about lines 367 and 385). That holds before
   the cast, but the `f32` output can round to exactly 1.0 just below `w` (Hable's `11.2f32`
   gives 1.0). Reword both, for Reinhard and Hable, so they are true after the cast. Give no
   number you have not measured.

4. **Gates.**
   - `just test` (never add `--all-features`);
   - `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
   - `just doc-check`, plus stable `cargo doc` with `-D warnings`, `--offline --no-deps --lib
     --all-features` (`rustup run stable` works on this machine);
   - `just validate`.

5. **Costs.** The orchestrator re-summed the delegated cycles on 2026-12-31, after their
   sessions ended: deduped by message.id with the largest output each, all `claude-opus-5-5`,
   no subagents, priced per "Pricing" with 1-hour cache writes at 2x.
   - **Build**, transcript `85f7f1c5-c918-4015-90d0-c83917631aa1`: **14,005,077** tokens,
     **$10.10** (74 messages; input 152, cache-creation 187,150 all 1-hour, cache-read
     13,763,811, output 53,964). The handback's 11,081,247 was a live floor.
   - **Verify**, transcript `6296caf6-af01-41ea-8335-a201a9df7bed`: **9,828,347** tokens,
     **$7.47** (58 messages; input 118, cache-creation 162,486 all 1-hour, cache-read
     9,624,457, output 41,286). The handback's 6,919,093 was a live floor.

   Then:
   - Update the spec's build and verify `cost.sessions` entries to these figures, with the
     note "re-summed after the session ended, 2026-12-31", keeping the handback's original
     note after it; keep `basis: transcript`.
   - The design entry stays null-with-note: its spend is in the stage orchestration entry.
   - Add your own ship session from your own transcript, anchored on your session UUID. It is
     a live floor; say so.
   - Compute `cost.totals`.
   - Append to STAGE-039's `orchestration_cost.sessions` the SPEC-127 orchestrating
     session's spend. Measure transcript `371830e2-6d53-4f44-9e0b-afc447193241.jsonl` (in
     `~/.claude/projects/*spec-127-orchestrator*`, plus its `subagents/` folder) the same way
     when you run. It was 20,699,317 tokens, about $15.10, on 2026-12-31, before this ship
     started. It holds one small `claude-haiku-5-5` web-fetch subagent: price that part at
     Haiku's rates if `docs/cost-tracking.md` lists them, and say how you priced it. The
     session is still running, so the figure is a floor; say so. Notes: "SPEC-127
     orchestration and design: the Hable probe, SPEC-127, DEC-107, HANDOFF-268/270, the
     build/verify/ship prompts and cycle checks."

6. **The ship bookkeeping.**
   - Run `just advance-cycle SPEC-127 ship` with the verify verdict approved (one round), so
     `verify_verdict` and `verify_rounds` are stamped. Stamp `complexity_actual`.
   - Append the `## Reflection` (answer every question in the template) and the
     `## Follow-ups` table. Its rows:
     - FU-1 to FU-3 from HANDOFF-270, each `fixed` at this ship, naming files;
     - the build's deviation (the default-white-point test started green against the
       prescribed stub), as a note, not a finding: the verify found the 11.2 default pinned
       three other ways.
   - Set `DEC-107` to `status: accepted`, with the comment "proposed at SPEC-127's design,
     2026-12-30; accepted at its ship". Run `just decisions-index` and commit
     `decisions/INDEX.md`.
   - Run `just archive-spec SPEC-127`. `archive-spec` miscounts stages, so set STAGE-039's
     backlog line to shipped and its Count to **3 shipped / 0 active / 0 pending** by hand.
   - Confirm `docs/provenance-ledger.md` has the Hable row and `docs/conformance-matrix.md`
     needs nothing.

7. **Ship STAGE-039.** Its backlog is now complete. Follow Prompt 1d:
   - set `status: shipped` and `shipped_at`;
   - write the Stage-Level Reflection, including how many framed outlines survived unchanged;
   - make sure every orchestration entry is present, so `just cost-audit` passes for a
     shipped stage.

   Do not ship PROJ-008: Hable is not yet released, and the next item belongs to it.

8. **Frame the tunable-Hable-constants spec** (the maintainer's request, 2026-12-30). STAGE-039
   is shipped, so it gets a new stage.
   - **Mint fresh.** Fetch `main` and check open PRs (`gh pr list`) for any SPEC or STAGE ID
     another session has taken, then run `just new-stage "Tunable Hable constants" PROJ-008`
     (status proposed) and `just new-spec "Tunable Hable constants" STAGE-NNN`.
   - **The spec stays at `cycle: frame`.** Fill only `## Context`, `## Goal`, `depends_on`
     (SPEC-127) and `value_link`, scope not approach. The idea:
     - an option carrying Hable's A to F, defaulting to the 2010 post's values, so the
       existing Hable output is unchanged at the defaults;
     - range checks that keep the curve increasing and finite;
     - the general cancellation-free form, `t((F − E)A·t + (FC − E)B) / (F(t(At + B) + DF))`,
       with today's integer form as the default fast path;
     - a determinism and version story for non-default constants.
   - **The stage file** gets a short What/Why and the one backlog line.
   - **The brief.** In PROJ-008's non-goals, the line "Exposing Hable's shoulder and toe
     constants, or any other tuning surface" gains a note: moved to the new stage at the
     maintainer's request on 2026-12-30.

9. **PR.** Tick the timeline's ship line, then run `just validate` and `just cost-audit`.
   Commit with plain-prose message bodies (no code tokens such as attribute syntax, arrows,
   `::` paths or double-dash flags) and explicit paths. Push, and open the ship PR against
   `main`. Do not merge it.

10. **Brag**, after the PR is open: call `brag_add` with a concise before-to-after impact, the
    PR number and `cost.totals`.
    - Before: `tone_map_f32_into` had one curve, extended Reinhard, and its source scan
      missed the path-call forms.
    - After: callers can pick Hable's filmic curve, computed in an exact cancellation-free
      form, checked by a 1-ulp independent oracle and cross-arch hashes. The scan catches
      path-call and missing transcendentals.
    - Always pass `agent` and `model`; `model` has no fallback.

No release prep: SPEC-127 goes in a later 0.3.x release. Do not touch SPEC-129's files or the
open PRs 535 and 538.
