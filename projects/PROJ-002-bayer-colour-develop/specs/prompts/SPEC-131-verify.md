# SPEC-131 — verify cycle prompt

You are the **verifier** for SPEC-131 (PROJ-002, STAGE-048). You run as your own Claude Code session in your own worktree, and you did
not build it. The build is PR 559, branch `test/spec-131-image-quality`, head `61e3168c8bff95024efca5771f2e131ca66c49e6`, open and not merged.
If the head has moved, verify the new head and name it in the verdict.

Fetch, and cut `verify/spec-131-image-quality` from `origin/test/spec-131-image-quality`. Use `/usr/bin/git` and `gh`. Copy in the main
checkout's gitignored `Cargo.lock`, prefer `--offline`, and set `IRRADIANCE_CORPUS_DIR` for the Tier-B corpus.

Read, in order:
1. `AGENTS.md` section 15, "During verify". Its checks 9 to 12 are hard requirements.
2. The spec and the STAGE-048 file, then `tests/image_quality.rs`.
3. HANDOFF-279 (the contract, and the handback you fill).
4. HANDOFF-275's handback, last.

Order of work:
1. **Gates.** `just test` with the corpus and no extra flag, then every gate HANDOFF-275 lists, on the final head.
2. **Library faults (AC6).** Your own ten from the spec's table, in a scratch copy outside the worktree, with each replacement checked to have
   matched, and the unchanged control. Compare with the build's table only afterwards.
3. **Independent oracle.** The warp figures from the kernel weights, and a sample of the demosaic, mix, fringe and noise figures, with your own code.
4. **Attacks.** The ones in HANDOFF-279.
5. **x86_64.** Read CI's `rust / test` result on the verified head once, near the end. Do not poll it.
6. **Findings and verdict.** Record `SB-N` / `FU-N` and the verdict, naming the commit. Fill the handback with a real `tokens_total` from your own
   transcript (`docs/cost-tracking.md`, "Measuring a cycle"), then run `just handback-sync SPEC-131`. Leave `task.cycle`, `verify_verdict` and
   `verify_rounds` alone: the ship stamps them.
7. **PR.** Tick the timeline's verify line, commit with plain-prose messages and explicit paths, and open the verify PR against
   `test/spec-131-image-quality`, saying that PR 559 merges first. Do not merge anything.

Do not edit `tests/image_quality.rs` or anything under `src/`, widen a band, re-record a value, or read the source of any RAW engine or image library.
