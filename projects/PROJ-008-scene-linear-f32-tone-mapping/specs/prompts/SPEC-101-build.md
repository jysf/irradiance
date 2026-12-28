# SPEC-101 — build cycle prompt

You are the **implementer** for SPEC-101, running as your own Claude Code session in your own worktree, (PROJ-008, STAGE-039), build cycle: extended Reinhard
tone map on scene-linear `f32`. Everything you need is on `main` once the setup PR (this prompt,
HANDOFF-263, PROJ-008 and STAGE-039 set active) is merged. Cut your branch
(`feat/spec-101-extended-reinhard-tone-map`) from `origin/main` (fetch first). Use
`/usr/bin/git` and `gh`, not `rtk git`. Copy the main checkout's gitignored `Cargo.lock` in if
your worktree lacks one, and prefer `--offline`.

Read, in order:
1. `projects/PROJ-008-scene-linear-f32-tone-mapping/handoffs/HANDOFF-263-build-extended-reinhard-tone-map-on-scene-linear-f32.md`
   (context, watch-outs, the handback you fill).
2. `projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-101-extended-reinhard-tone-map-on-scene-linear-f32.md`
   (rule 2, the design probe, AC1 to AC12, the failing tests, the rule-clause map, M1 to M13,
   the moved assertions).
3. `DEC-089`, then `DEC-051`, `DEC-058`, `DEC-025`, `DEC-009`, `DEC-021`.
4. The code the spec cites (`src/tone.rs`, `src/lib.rs`'s `Error`, `Display` and `kind`,
   `tests/determinism.rs`, `tests/error_kind.rs`, `tests/tone_oracle.rs`), then `AGENTS.md`
   section 15 "During build" and `guidance/toolchain-brief.md`.

Order of work:
1. Stubs: the public items and the three `Error` variants with their `Display` and `kind`
   rows, `tone_map_f32_into` returning `Ok(())` and writing nothing. Then every test in the
   spec's `## Failing Tests`, including the widened source scan and its planted-string test.
   Run them; keep the red output (test names and the failure lines) for the handback. Commit
   the stubs and tests alone.
2. Implement rule 1 and rule 2 exactly as the spec writes them, in its operation order.
3. The rustdoc contract (AC11), the module-doc move, `docs/determinism.md`,
   `docs/provenance-ledger.md` (class 2, the per-channel deviation, the 4.0 default),
   `CHANGELOG.md` under Unreleased.
4. Record the two determinism hashes on this arm64 Mac and commit them; the x86_64 CI leg
   checks them.
5. Gates (HANDOFF-263 lists them). `just test` takes no extra flag.
6. `just advance-cycle SPEC-101 verify`, mark the timeline's build line done, fill the
   HANDOFF-263 handback, including a real `tokens_total` measured from your own session
   transcript per `docs/cost-tracking.md` "Measuring a cycle" (anchor on your session's
   scratchpad or session UUID, not a text grep; basis: transcript) and `estimated_usd` per
   its "Pricing", then `just handback-sync SPEC-101`. Push and open the PR. Do not merge it.

Cost: you are the only party that can meter this cycle; report the real number.
