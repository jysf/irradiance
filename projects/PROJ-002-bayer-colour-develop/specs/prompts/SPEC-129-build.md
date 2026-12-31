# SPEC-129 — build cycle prompt

You are the **implementer** for SPEC-129 (PROJ-002, STAGE-046), build cycle: an optional Catmull-Rom resampler for the
lens-correction warp. You run as your own Claude Code session in your own worktree.

**Check first, and stop if either is false:** SPEC-129, DEC-106, HANDOFF-267 and this prompt are on `origin/main`, and
`git ls-remote --tags origin` lists `v0.3.2`.

Cut your branch, `feat/spec-129-warp-kernel`, from `origin/main` after a fetch. Use `/usr/bin/git` and `gh`, not `rtk git`. If your
worktree has no `Cargo.lock`, copy in the main checkout's gitignored one, and prefer `--offline`.

Read, in order:
1. `projects/PROJ-002-bayer-colour-develop/handoffs/HANDOFF-267-build-a-catmull-rom-option-for-the-lens-correction-warp.md`
   (context, watch-outs, and the handback you fill).
2. `projects/PROJ-002-bayer-colour-develop/specs/SPEC-129-a-catmull-rom-option-for-the-lens-correction-warp.md`.
3. `DEC-106`, then `DEC-058`, `DEC-059`, `DEC-084`, `DEC-087`, `DEC-095`, `DEC-101` and `DEC-102`.
4. The code the spec cites: `src/warp.rs`, `src/develop.rs` from `Plan` to `framed_bands`, `tests/develop_threaded.rs`,
   `tests/mono_fused_warp.rs` and `tests/developed_mix.rs`. Then `AGENTS.md` section 15, "During build", and `guidance/toolchain-brief.md`.

**Clean room.** Do not open the source of any RAW engine or image library for this work. `DEC-106` has all the arithmetic you need.

Order of work:
1. **Baseline.** Before editing, build `perf-bench` from `origin/main` in release and keep the binary in your scratchpad. AC9 needs it.
2. **Stub and tests.** Add the enum, the field and `apply_warp_with_into`, with `CatmullRom` running bilinear. Write every test in the
   spec's `## Failing Tests`. Run them, keep the red output for the handback, and commit the stub and tests alone. The spec says which are green by design.
3. **The sampler.** Implement `DEC-106` item 3 exactly, the clamped path first. Add the interior fast path only once the tests are green.
4. **The routing.** Mono develop on both raw paths, then the developed mix. Choose the kernel outside the pixel loop.
5. **Fuzz bit, seeds, benchmark entries and docs** (spec §5 to §7).
6. **AC9.** Measure on an idle machine, at 1 and 8 threads, for `CatmullRom` against the default, and for the default against the
   baseline binary. If either limit fails, stop and report the figures.
7. **Gates.** HANDOFF-267 lists them.
8. **Hand back.**
   - Run `just advance-cycle SPEC-129 verify` and mark the timeline's build line done.
   - Fill the HANDOFF-267 handback, with a real `tokens_total` from your own session transcript per `docs/cost-tracking.md` "Measuring a
     cycle": anchor on your session UUID, not a text grep, with `basis: transcript`.
   - Run `just handback-sync SPEC-129`.
   - Push and open the PR. Do not merge it.
