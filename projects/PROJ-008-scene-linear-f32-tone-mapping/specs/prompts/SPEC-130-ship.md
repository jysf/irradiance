# SPEC-130 — ship cycle prompt

You run SPEC-130's **ship** cycle (PROJ-008, STAGE-047), tunable Hable constants, as your own
Claude Code session. All of these are merged on `main` (`5e29655`, then SPEC-102's ship in `f56fb15`):
- the design, PR 547 (`DEC-108`, proposed), merged as `aaa4291`;
- the build, PR 548, merged as `80926d4`;
- the cold verify, PR 549: APPROVED at `80926d4`, with no ship-blockers and FU-1 to FU-4 in
  HANDOFF-273.

Fetch, then check out the remote branch `ship/spec-130-tunable-hable`. It holds this prompt and
was cut from `f56fb15`. Use `/usr/bin/git` and `gh`, not `rtk git`. Copy in the main checkout's
gitignored `Cargo.lock`, and prefer `--offline`.

Read:
- `AGENTS.md` section 15, "During ship" and "Where an unresolved follow-up goes";
- `FIRST_SESSION_PROMPTS.md`, "Prompt 1d — STAGE SHIP" (this ship completes STAGE-047's
  backlog);
- the spec, `DEC-108`, and HANDOFF-272's and HANDOFF-273's handbacks;
- `docs/cost-tracking.md`: "Measuring a cycle", "Pricing" and "Stage-level orchestration_cost";
- SPEC-127's ship, squashed in `64a2423`, for the shape of a ship.

Work, in order. The maintainer chose to fix all four follow-ups in this ship.

1. **Fix FU-1 (test code only).** `tests/tone_map_oracle.rs` rounds the double-double
   `(hi, lo)` to `f32` with `hi as f32`. When `hi` is exactly an `f32` midpoint and `lo` is
   not zero, that ties to even and can round the wrong way. Round correctly instead: when
   `hi` is an exact midpoint between two `f32`s, pick the neighbour on the side of `lo`'s
   sign. Use basic operations only, no `mul_add`.
   - Show the fix is real: find one input where the old and new roundings differ (HANDOFF-273
     has counts and sets), and add it as a test with its exact expected bits, checked in exact
     arithmetic (Python's `fractions` is fine).
   - Re-run the green run and the red-proof. The green run must stay at 0 disagreements.
   - If any AC4 count changes, do not overwrite it. In the spec's AC4, record the new count
     next to the old one with the note "re-measured at ship after FU-1's rounding fix", and
     update the test's expected number. Say in the Follow-ups table which counts moved.
   - No library code changes, and no committed hash moves.

2. **Fix FU-2 (rustdoc).** `tone_map_f32_into`'s rustdoc says that below `w` the `f64` ratio
   stays below 1.0 and reaches it at or just below `w`. That holds only at the default
   constants; at an accepted flat-topped set the ratio is exactly 1.0 below `w` on many
   inputs. Reword it so it is true for every accepted set. Give no number you have not
   measured.

3. **Fix FU-3 (rustdoc).** `HableConstants`'s rustdoc says a set one ulp from the defaults
   differs from the default output by 1 ulp "on a few inputs". The verify measured up to
   192,028 inputs. Reword it to "on some inputs", or give a measured figure.

4. **Fix FU-4 (`DEC-108` §2).** The sentence saying both `C ≤ 1` and `E < F·C` are needed for
   the curve to increase overstates it. At `E = F·C` exactly, `q = 0` and the curve is still
   strictly increasing. Reword it: `C ≤ 1` and `E ≤ F·C` are what monotonicity needs, and the
   strict `E < F·C` is kept for a positive slope at 0 and for the magnitude bound (`q > 0`).
   The rule itself does not change. Do this before accepting `DEC-108`.

5. **Gates.**
   - `just test` (never add `--all-features`);
   - `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
   - `just doc-check`, plus stable `cargo doc` with `-D warnings`, `--offline --no-deps --lib
     --all-features` (`rustup run stable` works on this machine);
   - `just semver-check-offline 0.3.2 patch`;
   - `just validate`.

6. **Costs.** The orchestrator re-summed the delegated cycles on 2026-12-31, after their
   sessions ended: deduped by message.id with the largest output each, all `claude-opus-5-5`,
   no subagents, priced per "Pricing" with 1-hour cache writes at 2x.
   - **Build**, transcript `c4f603f5-0cf5-4b05-b773-f2e01ec44e19`: **14,504,649** tokens,
     **$11.02** (71 messages; input 144, cache-creation 215,569 all 1-hour, cache-read
     14,218,618, output 70,318). The handback's 11,472,677 was a live floor.
   - **Verify**, transcript `84edd793-8f8e-4923-9bcd-eb5b4550ee07`: **13,482,435** tokens,
     **$10.69** (70 messages; input 142, cache-creation 206,778 all 1-hour, cache-read
     13,194,392, output 81,123). The handback's 8,747,275 was a live floor.

   Then:
   - Update the spec's build and verify `cost.sessions` entries to these figures, with the
     note "re-summed after the session ended, 2026-12-31", keeping the handback's original
     note after it; keep `basis: transcript`.
   - The design entry stays null-with-note: its spend is in the stage orchestration entry.
   - Add your own ship session from your own transcript, anchored on your session UUID. It is
     a live floor; say so.
   - Compute `cost.totals`.
   - Append to STAGE-047's `orchestration_cost.sessions` the SPEC-130 orchestrating
     session's spend. Measure transcript `35fea371-e5d0-42e0-9030-4948a64f686a.jsonl` (in
     `~/.claude/projects/*spec-127-orchestrator-877b68*`, plus any `subagents/` folder) the
     same way when you run. It was 27,673,239 tokens, $20.83, all `claude-opus-5-5`, on
     2026-12-31, before this ship started. The session is still running, so the figure is a
     floor; say so. Notes: "SPEC-130 orchestration and design: the tunable-Hable probe,
     SPEC-130, DEC-108, HANDOFF-272/273, the build/verify/ship prompts and cycle checks."

7. **The ship bookkeeping.**
   - Run `just advance-cycle SPEC-130 ship` with the verify verdict approved (one round), so
     `verify_verdict` and `verify_rounds` are stamped. Stamp `complexity_actual`.
   - Append the `## Reflection` (answer every question in the template) and the
     `## Follow-ups` table. Its rows:
     - FU-1 to FU-4 from HANDOFF-273, each `fixed` at this ship, naming files;
     - the build's deviations from HANDOFF-272, as notes, not findings: AC4's "moved 2 ulps"
       label (the count is for every output inside (0, 1) moved, not one; reword the label in
       the spec's AC4 and the test's message if they still say "one"); the two dropped AC10
       rows pinned by equality asserts; the rustdoc test that skips attribute lines.
   - Set `DEC-108` to `status: accepted`, with the comment "proposed at SPEC-130's design,
     2026-12-31; accepted at its ship". Run `just decisions-index` and commit
     `decisions/INDEX.md`.
   - Run `just archive-spec SPEC-130`. `archive-spec` miscounts stages, so set STAGE-047's
     backlog line to shipped and its Count to **1 shipped / 0 active / 0 pending** by hand.
   - Confirm `docs/provenance-ledger.md` has the tunable-Hable addition with the Dekker
     citation, and that `docs/conformance-matrix.md` needs nothing.

8. **Ship STAGE-047.** Its backlog is now complete. Follow Prompt 1d:
   - set `status: shipped` and `shipped_at`;
   - write the Stage-Level Reflection, including how many framed outlines survived unchanged;
   - make sure every orchestration entry is present, so `just cost-audit` passes for a
     shipped stage.

   Do not ship PROJ-008: Hable and its constants are not yet released.

9. **The brief.** In PROJ-008's `brief.md`:
   - the line "Hable's shoulder constants are not exposed (its white point is, through the
     shared field)" (about line 131) now says they are, from SPEC-130, as a checked option;
   - the STAGE-047 line in the stage list becomes shipped, with the date;
   - the project's stage count matches.

10. **PR.** Tick the timeline's ship line, then run `just validate` and `just cost-audit`.
    Before pushing, fetch and run `gh pr list`. If `main` has moved, rebase onto a fresh
    `origin/main`. SPEC-102's ship (PR 546) already merged, in `f56fb15`. Commit
    with plain-prose message bodies (no code tokens such as attribute syntax, arrows, `::`
    paths or double-dash flags) and explicit paths. Push, and open the ship PR against
    `main`. Do not merge it.

11. **Brag**, after the PR is open: call `brag_add` with a concise before-to-after impact, the
    PR number and `cost.totals`.
    - Before: Hable's six constants were fixed to the 2010 post's values.
    - After: callers can tune A to F as a checked option. Every accepted set stays strictly
      increasing and within 1 ulp of the exact curve over every `f32` input, thanks to an
      exact product of F and C. The default output is unchanged, and the result is pinned by a
      double-double oracle and cross-arch hashes.
    - Always pass `agent` and `model`; `model` has no fallback.

No release prep: 0.3.3 is held until SPEC-102 ships. Do not touch SPEC-102, `src/dng/`, or the
open PR 544.
