# SPEC-101 — ship cycle prompt

You run SPEC-101's **ship** cycle (PROJ-008, STAGE-039) as your own Claude Code session.
The build (PR 524) and the cold verify (PR 525, APPROVED at `88a97e2`, no ship-blockers,
FU-1 to FU-3 in HANDOFF-264) are merged on `main` (`58ad2a8`). Fetch, then check out the
remote branch `ship/spec-101-extended-reinhard-tone-map` (this prompt, on `58ad2a8`). Use
`/usr/bin/git` and `gh`, not `rtk git`. Copy the main checkout's gitignored `Cargo.lock` in and
prefer `--offline`.

Read: `AGENTS.md` section 15 "During ship" and "Where an unresolved follow-up goes"; the
spec; HANDOFF-263 and HANDOFF-264's handbacks; `docs/cost-tracking.md` ("Measuring a cycle",
"Pricing", "Stage-level orchestration_cost"); the SPEC-126 ship commit `4d71b39` for shape.

Work, in order:
1. **Fix FU-1 (the maintainer chose to fix it in this ship, 2026-12-28).** The claim that rule 2
   computed in `f32` differs from the library by at most 1 ulp is false: the verify measured up
   to **3 ulps** over every non-negative finite `f32` (8,325,378 inputs at the defaults; about
   6.8M at white point 11.2; 8.3M at exposure 2). Correct it, with those measured figures and
   a pointer to SPEC-101/FU-1, at: the `ToneMapCurve::ExtendedReinhard` rustdoc in
   `src/tone.rs` (about line 187), `docs/determinism.md` (about line 157), the comment in
   `tests/determinism.rs` (about line 1059), and the spec's M11 row (and the "within 1 ulp"
   wording in its design-probe text if present). Say plainly that a GPU `f32` port must choose
   a tolerance of at least 3 ulps, not that it matches within 1. Doc and comment text only: no
   code, constant or expected value changes. Then run `just test` (never add `--all-features`;
   `rustdoc_states_the_contract` reads that doc), `just lint-ci`, `just fmt-check`,
   `just doc-check`, stable 1.101 `RUSTDOCFLAGS="-D warnings" ~/.cargo/bin/cargo +stable doc
   --offline --no-deps --lib --all-features`, and `just validate`.
2. **Costs.** The orchestrator re-summed the delegated cycles after their sessions ended
   (rule 6 of "Measuring a cycle"; dedupe by message.id, max output, all `claude-opus-5-5`,
   priced per "Pricing" with 1-hour cache writes at 2x):
   - build, transcript `84e0c442-1113-41b2-964f-c19d89390d24`: **13,138,874** tokens,
     **$9.99** (the handback's 11,246,943 was a live floor);
   - verify, transcript `d6d8e1c7-5674-442f-aa12-65d4b011ced0`: **9,402,656** tokens,
     **$7.11** (the handback's 7,518,233 was a live floor).
   Update the spec's build and verify `cost.sessions` entries to these re-summed figures
   (note "re-summed after the session ended, 2026-12-28"; keep `basis: transcript`), add the
   design session as SPEC-126's ship did for its design (null-with-note if it was unmetered),
   and add your own ship session from your own transcript (anchor on your session UUID; a
   live floor, say so). Compute `cost.totals`.
   Append to STAGE-039's `orchestration_cost.sessions` the orchestrating session
   `1ca9c408-059b-411f-bf83-f77669c0f8ce`: **15,637,789** tokens, **$12.37**, a floor measured
   live on 2026-12-28 while it was still running, notes "SPEC-101 orchestration: activation,
   build and verify prompts and handoffs, the rustdoc 1.101 CI fix in PR 523, cycle checks".
3. **The ship bookkeeping.** `just advance-cycle SPEC-101 ship` with the verify verdict
   approved (one round), so `verify_verdict` and `verify_rounds` are stamped. Stamp
   `complexity_actual`. Append the `## Reflection` (three answers) and the `## Follow-ups`
   table: FU-1 fixed in this ship; FU-2 (a third determinism hash at a non-power-of-two white
   point such as 11.2, to pin `l / (w * w)` against `l / w / w`) and FU-3 (the source scan
   misses the call forms `f64::mul_add(` and `f64::powf(`) each get a disposition per
   AGENTS.md; the natural home is the Hable spec in STAGE-039's backlog, which will add a
   white point of 11.2 anyway. Set DEC-089 `status: accepted`, run `just decisions-index`
   and commit `decisions/INDEX.md`. Run `just archive-spec SPEC-101`, then tick STAGE-039's
   backlog line and its Count (1 shipped / 0 active / 2 pending). The stage is not complete:
   do not ship it. Confirm `docs/provenance-ledger.md` has the extended Reinhard row.
4. Tick the timeline's ship line. `just validate`, `just cost-audit`. Commit (plain-prose
   message bodies with no code tokens such as attribute syntax, arrows or double-dash flags;
   explicit paths), push, open the ship PR against `main`. Do not merge it.
5. **Brag**, after the PR is open: `brag_add` with a concise before-to-after impact (before: a
   caller holding irradiance's unclamped scene-linear `f32` plane could display it only by
   clipping at white; after: `tone::tone_map_f32_into` rolls highlights into `[0, 1]` with
   extended Reinhard, deterministic across arches, refusing non-finite input), the PR number
   and `cost.totals`. Always pass `agent` and `model` (model has no fallback).

The release of the tone mapper is STAGE-040's, not this ship's. Do not touch PROJ-007 files or
PR 507.
