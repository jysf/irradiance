# SPEC-127 — build cycle prompt

You are the **implementer** for SPEC-127 (PROJ-008, STAGE-039), build cycle: Hable as a second
tone-map curve, plus `SPEC-101/FU-2` (a non-dyadic hash) and `FU-3` (the source scan's path
forms). You run as your own Claude Code session in your own worktree.

**Check first, and stop if it is false:** SPEC-127 at `cycle: build`, DEC-107, HANDOFF-268 and
this prompt are on `origin/main` (the design PR is merged).

Cut your branch, `feat/spec-127-hable`, from `origin/main` after a fetch. Use `/usr/bin/git`
and `gh`, not `rtk git`. If your worktree has no `Cargo.lock`, copy in the main checkout's
gitignored one, and prefer `--offline`.

Read, in order:
1. `projects/PROJ-008-scene-linear-f32-tone-mapping/handoffs/HANDOFF-268-build-hable-as-a-second-tone-map-curve.md`
   (context, watch-outs, and the handback you fill).
2. `projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-127-hable-as-a-second-tone-map-curve.md`
   (the rule, the design probe, AC1 to AC13, the failing tests, the rule-clause map, the
   distinguishing fixtures, the moved assertions, the provenance row).
3. `DEC-107`, then `DEC-089`, `DEC-033`, `DEC-009` and `DEC-021`.
4. The code the spec cites: `src/tone.rs`, `tests/tone_map.rs`, `tests/tone_map_oracle.rs`,
   `tests/determinism.rs`'s tone-map section and `tests/support/tone_map_sweep.rs`. Then
   `AGENTS.md` section 15, "During build", and `guidance/toolchain-brief.md`.

Order of work:
1. **Stub and tests.** Add the `Hable` variant, its 11.2 default, a `match` arm that runs
   Reinhard's formula, and a `hable_h` that returns 0. Then write every test in the spec's
   `## Failing Tests`, including the moved assertions and the widened scan test (against the
   old scan). Run them and keep the red output (test names and failure lines) for the
   handback. Commit the stub and tests alone.
2. **The rule.** Implement `DEC-107`'s rule exactly as the spec writes it, and widen the scan
   (AC11).
3. **Docs.** The `Hable` rustdoc and `tone_map_f32_into`'s (AC13), the module docs,
   `docs/determinism.md`, `docs/provenance-ledger.md` (the spec's draft row, class 2) and
   `CHANGELOG.md` under Unreleased.
4. **Hashes.** Record the three new determinism hashes on this arm64 Mac and commit them. The
   x86_64 CI leg checks them.
5. **Gates.** HANDOFF-268 lists them. `just test` takes no extra flag.
6. **Hand back.**
   - Run `just advance-cycle SPEC-127 verify` and mark the timeline's build line done.
   - Fill the HANDOFF-268 handback. It needs a real `tokens_total`, measured from your own
     session transcript per `docs/cost-tracking.md` "Measuring a cycle": anchor on your
     session's scratchpad or session UUID, not a text grep, with `basis: transcript`. Work
     out `estimated_usd` per its "Pricing".
   - Run `just handback-sync SPEC-127`.
   - Push and open the PR. Do not merge it.

Cost: you are the only party that can meter this cycle, so report the real number.
