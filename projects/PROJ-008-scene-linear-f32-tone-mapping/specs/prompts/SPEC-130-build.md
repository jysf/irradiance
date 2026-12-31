# SPEC-130 — build cycle prompt

You are the **implementer** for SPEC-130 (PROJ-008, STAGE-047), build cycle: tunable Hable
constants. You run as your own Claude Code session in your own worktree.

**Check first, and stop if it is false:** SPEC-130 at `cycle: build`, DEC-108, HANDOFF-272 and
this prompt are on `origin/main` (the design PR is merged).

Cut your branch, `feat/spec-130-tunable-hable`, from `origin/main` after a fetch. Use
`/usr/bin/git` and `gh`, not `rtk git`. If your worktree has no `Cargo.lock`, copy in the main
checkout's gitignored one, and prefer `--offline`.

Read, in order:
1. `projects/PROJ-008-scene-linear-f32-tone-mapping/handoffs/HANDOFF-272-build-tunable-hable-constants.md`
   (context, watch-outs, and the handback you fill).
2. `projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-130-tunable-hable-constants.md`
   (the rule, the design probe, AC1 to AC12, the failing tests with the oracle and mutant
   definitions, the rule-clause map, the distinguishing fixtures, the moved assertions, the
   provenance draft).
3. `DEC-108`, then `DEC-107`, `DEC-089`, `DEC-058`, `DEC-051`, `DEC-033`, `DEC-009` and
   `DEC-021`.
4. The code the spec cites: `src/tone.rs`, the tone-map parts of `src/lib.rs`,
   `tests/tone_map.rs`, `tests/tone_map_oracle.rs`, `tests/determinism.rs`'s tone-map section,
   `tests/error_kind.rs` and `tests/support/tone_map_sweep.rs`. Then `AGENTS.md` section 15,
   "During build", and `guidance/toolchain-brief.md`.

Order of work:
1. **Stub and tests.** Add `HableConstants` with its default, the `hable` field,
   `InvalidHableConstant` with its `Display` and kind, and a `two_product` returning
   `(a * b, 0.0)`; check no constant, and leave the Hable arm on the integer form for every
   set. Then write every test in the spec's `## Failing Tests`, including the moved assertions.
   Run them and keep the red output (test names and failure lines) for the handback, and name
   the new tests that pass against the stub. Commit the stub and tests alone.
2. **The rule.** Implement `DEC-108`'s checks, `two_product`, the general form and the switch
   exactly as the spec writes them.
3. **Docs.** The `HableConstants` and `ToneMapOptions::hable` rustdoc, `tone_map_f32_into`'s
   (AC12), the module docs, `docs/determinism.md`, the provenance row's addition, the
   `DEC-051` sentence and `CHANGELOG.md` under Unreleased.
4. **Hashes.** Record the two new determinism hashes on this arm64 Mac and commit them, with
   the conditional red-proof rows of AC10 decided by the counts you measure. The x86_64 CI leg
   checks them.
5. **Gates.** HANDOFF-272 lists them. `just test` takes no extra flag.
6. **Hand back.**
   - Run `just advance-cycle SPEC-130 verify` and mark the timeline's build line done.
   - Fill the HANDOFF-272 handback. It needs a real `tokens_total`, measured from your own
     session transcript per `docs/cost-tracking.md` "Measuring a cycle": anchor on your
     session's scratchpad or session UUID, not a text grep, with `basis: transcript`. Work
     out `estimated_usd` per its "Pricing".
   - Run `just handback-sync SPEC-130`.
   - Check open PRs first (`gh pr list`): SPEC-102's workstream may be touching
     `CHANGELOG.md` and `docs/provenance-ledger.md`. Rebase onto fresh `origin/main` if it
     merged first.
   - Push and open the PR. Do not merge it.

Cost: you are the only party that can meter this cycle, so report the real number.
