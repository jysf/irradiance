# SPEC-128 — build cycle prompt

You are the **implementer** for SPEC-128 (PROJ-008, STAGE-039), build cycle: the sRGB16 and
sRGB8 encoders for display-linear `f32`. You run as your own Claude Code session in your own
worktree. Everything you need is on `main` once the design PR (SPEC-128, DEC-105, this prompt
and HANDOFF-265) is merged.

Cut your branch, `feat/spec-128-srgb-f32-encoders`, from `origin/main` after a fetch. Use
`/usr/bin/git` and `gh`, not `rtk git`. If your worktree has no `Cargo.lock`, copy in the main
checkout's gitignored one, and prefer `--offline`.

Read, in order:
1. `projects/PROJ-008-scene-linear-f32-tone-mapping/handoffs/HANDOFF-265-build-srgb16-and-srgb8-encoders-for-display-linear-f32.md`
   (context, watch-outs, and the handback you fill).
2. `projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-128-srgb16-and-srgb8-encoders-for-display-linear-f32.md`
   (the rule, the design probe, AC1 to AC10, the failing tests, the rule-clause map, M1 to
   M10, the moved assertions).
3. `DEC-105`, then `DEC-089`, `DEC-018`, `DEC-025`, `DEC-051`, `DEC-009` and `DEC-021`.
4. The code the spec cites: `src/tone.rs`, `src/lib.rs`'s `Error`, `Display` and `kind`,
   `tests/determinism.rs`'s tone-map section, `tests/support/tone_map_sweep.rs`,
   `tests/tone_map.rs` and `tests/tone_map_oracle.rs` as the shapes to copy, and
   `tests/error_kind.rs`. Then read `AGENTS.md` section 15, "During build", and
   `guidance/toolchain-brief.md`.

Order of work:
1. **Stubs and tests.** Write stubs: the two public functions returning `Ok(())` and writing
   nothing, a quantiser stub returning 0, and the `Error` variant with its `Display` and
   `kind` rows. Then write every test in the spec's `## Failing Tests`. Run them and keep the
   red output (the test names and the failure lines) for the handback. Commit the stubs and
   tests alone.
2. **The rule.** Implement rule 1, rule 2 and rule 3 exactly as the spec writes them.
3. **Docs.** Write the rustdoc contract (AC10), the module-doc and `TONE_MAP_VERSION` doc
   moves, `docs/determinism.md`, `docs/provenance-ledger.md` (class 1) and `CHANGELOG.md`
   under Unreleased.
4. **Hashes.** Record the four determinism hashes on this arm64 Mac and commit them. The
   x86_64 CI leg checks them.
5. **Gates.** HANDOFF-265 lists them. `just test` takes no extra flag.
6. **Hand back.**
   - Run `just advance-cycle SPEC-128 verify` and mark the timeline's build line done.
   - Fill the HANDOFF-265 handback. It needs a real `tokens_total`, measured from your own
     session transcript per `docs/cost-tracking.md` "Measuring a cycle": anchor on your
     session's scratchpad or session UUID, not a text grep, with `basis: transcript`. Work
     out `estimated_usd` per its "Pricing".
   - Run `just handback-sync SPEC-128`.
   - Push and open the PR. Do not merge it.

Cost: you are the only party that can meter this cycle, so report the real number.
