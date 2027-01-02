# SPEC-131 — build cycle prompt

You are the **implementer** for SPEC-131 (PROJ-002, STAGE-048), build cycle: tests that measure the quality of a developed picture. You run
as your own Claude Code session in your own worktree.

**Check first, and stop if it is false:** SPEC-131, HANDOFF-275 and this prompt are on `origin/main`.

Cut your branch, `test/spec-131-image-quality`, from `origin/main` after a fetch. Use `/usr/bin/git` and `gh`, not `rtk git`. If your
worktree has no `Cargo.lock`, copy in the main checkout's gitignored one, and prefer `--offline`.

Read, in order:
1. `projects/PROJ-002-bayer-colour-develop/handoffs/HANDOFF-275-build-image-quality-tests-sharpness-demosaic-detail-and-noise.md`
   (context, watch-outs, and the handback you fill).
2. `projects/PROJ-002-bayer-colour-develop/specs/SPEC-131-image-quality-tests-sharpness-demosaic-detail-and-noise.md`.
3. `SPEC-031` for the demosaic formula and `DEC-106` for the cubic weights.
4. `tests/warp_kernel.rs`, `tests/demosaic_oracle.rs` and `tests/support/developed_mix.rs`. Then `AGENTS.md` section 15, "During build", and
   `guidance/toolchain-brief.md`.

**Clean room.** Do not open the source of any RAW engine or image library for this work.

Order of work:
1. **Measure and go red.** Write the pictures, the figures and the eight tests, with every expected value set to 0. Run them, keep the red output for the
   handback, and commit that state alone.
2. **Put in the spec's values and bands.** Compute the warp's from the weights. All tests should pass. If one does not, stop and report the figure.
3. **The rewrites and their faults** (AC5). First show that each rewrite equals the library, then plant the faults.
4. **The real library** (AC6). Put each of the ten faults into a scratch copy, run the file there, and record which tests went red. Run the unchanged copy too.
5. **Time it** in a debug build (AC8).
6. **Gates.** HANDOFF-275 lists them.
7. **Hand back.**
   - Run `just advance-cycle SPEC-131 verify` and mark the timeline's build line done.
   - Fill the HANDOFF-275 handback, with a real `tokens_total` from your own session transcript per `docs/cost-tracking.md` "Measuring a
     cycle": anchor on your session UUID, not a text grep, with `basis: transcript`.
   - Run `just handback-sync SPEC-131`.
   - Push and open the PR. Do not merge it.
